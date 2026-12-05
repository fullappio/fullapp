use crate::core::model::Project;
use crate::core::project_setting::{self as setting, Key};

pub fn environments(p: &Project) -> Vec<String> {
    let mut names = vec!["Production".into(), "Development".into()];
    for row in setting::env::MANAGE.rows(p) {
        if let Some(name) = row.first().map(|s| s.trim()).filter(|s| !s.is_empty()) {
            if !names.iter().any(|n| n == name) {
                names.push(name.into());
            }
        }
    }
    names
}

pub fn remove_environment(p: &mut Project, name: &str) {
    let names = environments(p);
    let Some(index) = names.iter().position(|n| n == name).filter(|n| *n >= 2) else {
        return;
    };
    for value in &mut p.env_values {
        if index < value.values.len() {
            value.values.remove(index);
        }
    }
    let mut managed = setting::env::MANAGE.rows(p);
    managed.retain(|row| row.first().is_none_or(|n| n != name));
    setting::env::MANAGE.set_rows(p, &managed);
    let prefix = setting::environment::prefix(name);
    p.settings.retain(|key, _| !key.starts_with(&prefix));
    if p.current_env == name {
        p.current_env = "Production".into();
    }
}

pub fn connection(p: &Project, key: &Key) -> Key {
    let name = crate::editor::data::schema::env_name(&p.current_env);
    if name == "Production" {
        key.clone()
    } else {
        setting::environment::scoped(name, key)
    }
}

pub fn connection_value(p: &Project, key: &Key) -> String {
    connection(p, key).or(p, "")
}

/// La valeur de l'environnement courant, ou celle de Production quand
/// l'environnement n'en a pas : un backend réglé une fois en Production sert
/// aussi en Development tant qu'on ne lui donne pas d'autre valeur.
pub fn inherited_value(p: &Project, key: &Key) -> String {
    let own = connection_value(p, key);
    if own.trim().is_empty() { key.or(p, "") } else { own }
}

pub fn visible_environments(p: &Project) -> Vec<String> {
    environments(p).into_iter().filter(|name| name != "Development"
        || p.current_env == "Development"
        || setting::env::MANAGE.rows(p).iter().any(|r| r.first().is_some_and(|n| n == name))
        || p.env_values.iter().any(|v| v.values.get(1).is_some_and(|v| !v.is_empty()))
        || p.settings.keys().any(|k| k.starts_with(&setting::environment::prefix("Development")))).collect()
}
pub fn add_environment(p: &mut Project, name: &str) -> bool {
    let name = name.trim();
    if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || " _-".contains(c))
        || visible_environments(p).iter().any(|n| n.eq_ignore_ascii_case(name)) { return false; }
    let mut managed = setting::env::MANAGE.rows(p);
    managed.push(vec![name.into(), String::new()]);
    setting::env::MANAGE.set_rows(p, &managed);
    let count = environments(p).len();
    for value in &mut p.env_values { if value.values.len() < count { value.values.resize(count, String::new()); } }
    p.current_env = name.into();
    true
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn environments_follow_value_columns_and_keep_private_values_out_of_code() {
        let mut p = Project::blank("Environments");
        setting::env::MANAGE.set_rows(&mut p, &[vec!["Staging".into()], vec!["QA".into()]]);
        p.env_values.push(crate::editor::data::schema::EnvValue {
            name: "apiBase".into(),
            values: vec!["prod".into(), "dev".into(), "stage".into(), "qa".into()],
            ..Default::default()
        });
        p.env_values.push(crate::editor::data::schema::EnvValue {
            name: "secretKey".into(),
            private: true,
            values: vec![
                "hidden-production".into(),
                "hidden-development".into(),
                "hidden-stage".into(),
                "hidden-qa".into(),
            ],
            ..Default::default()
        });
        p.current_env = "QA".into();
        remove_environment(&mut p, "Staging");
        assert_eq!(p.env_values[0].values, vec!["prod", "dev", "qa"]);
        let code = crate::editor::data::schema::env_file(&p).unwrap().text;
        assert!(code.contains("'qa'"));
        assert!(!code.contains("hidden-"));
        assert_eq!(
            crate::editor::code::custom::value_dart("{{env.apiBase}}", &Default::default(), &p),
            "EnvironmentValues().apiBase"
        );
        setting::supabase::URL.set(&mut p, "https://production.example");
        assert_eq!(connection_value(&p, &setting::supabase::URL), "");
    }

    #[test]
    fn environment_switching_and_removal_keep_legacy_columns_and_secrets() {
        let mut p = Project::blank("Environments");
        assert_eq!(visible_environments(&p), ["Production"]);
        p.env_values.push(crate::editor::data::schema::EnvValue { name: "apiKey".into(), private: true, values: vec!["prod-secret".into(), String::new()], ..Default::default() });
        assert!(add_environment(&mut p, "Development"));
        p.env_values[0].values[1] = "dev-secret".into();
        assert!(add_environment(&mut p, "Staging"));
        p.env_values[0].values[2] = "stage-secret".into();
        assert!(add_environment(&mut p, "QA"));
        p.env_values[0].values[3] = "qa-secret".into();
        assert!(!add_environment(&mut p, " staging "));
        remove_environment(&mut p, "Staging");
        assert_eq!(p.env_values[0].values, ["prod-secret", "dev-secret", "qa-secret"]);
        assert_eq!(visible_environments(&p), ["Production", "Development", "QA"]);
        let reloaded: Project = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(reloaded.env_values, p.env_values);
        assert!(!crate::editor::data::schema::env_file(&reloaded).unwrap().text.contains("qa-secret"));
    }

    #[test]
    fn deployment_configuration_is_isolated_by_environment() {
        let mut p = Project::blank("Deployment");
        setting::deploy::ASC_ISSUER.set(&mut p, "production-issuer");
        setting::web::DOMAIN.set(&mut p, "production.example.com");
        add_environment(&mut p, "Staging");
        assert!(connection_value(&p, &setting::deploy::ASC_ISSUER).is_empty());
        assert!(connection_value(&p, &setting::web::DOMAIN).is_empty());
        connection(&p, &setting::web::DOMAIN).set(&mut p, "staging.example.com");
        assert_eq!(connection_value(&p, &setting::web::DOMAIN), "staging.example.com");
        p.current_env = "Production".into();
        assert_eq!(connection_value(&p, &setting::web::DOMAIN), "production.example.com");
    }

    #[test]
    fn an_empty_environment_value_falls_back_to_production() {
        let mut p = Project::blank("Inherited");
        setting::supabase::URL.set(&mut p, "https://prod.example");
        add_environment(&mut p, "Staging");
        assert_eq!(connection_value(&p, &setting::supabase::URL), "");
        assert_eq!(inherited_value(&p, &setting::supabase::URL), "https://prod.example");
        connection(&p, &setting::supabase::URL).set(&mut p, "https://staging.example");
        assert_eq!(inherited_value(&p, &setting::supabase::URL), "https://staging.example");
    }
}
