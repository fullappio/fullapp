use crate::core::model::Project;
use crate::core::project_setting as setting;
use serde_json::Value;
use std::collections::BTreeMap;
use fullapp_i18n::t;

fn branch_state(p: &Project) -> Project {
    let mut snapshot = p.clone();
    snapshot.updated=0;
    snapshot.settings.retain(|k, _| !k.starts_with(setting::collab::PREFIX));
    snapshot
}
fn branch_snapshot(p: &Project) -> String {
    serde_json::to_string(&crate::core::model::project_to_value(&branch_state(p))).unwrap()
}
fn branch_value(snapshot: &str) -> Result<Value, String> {
    serde_json::to_value(crate::core::model::project_from_json(snapshot)?).map_err(|e| e.to_string())
}
fn branch_map(p: &Project, key: &setting::Json) -> BTreeMap<String, String> {
    key.load(p)
}

pub fn branch_names(p: &Project) -> Vec<String> { branch_map(p, &setting::collab::SNAPSHOTS).into_keys().collect() }

pub fn create_branch(p: &mut Project, name: &str) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(t!("build-setting-collab-enter-a-branch-name"));
    }
    let active = setting::collab::CURRENT_BRANCH.get(p);
    let mut branches = branch_map(p, &setting::collab::SNAPSHOTS);
    if name == active || name == "main" || branches.contains_key(name) {
        return Err(t!("build-setting-collab-a-branch-with-that-name-already-exists"));
    }
    let snapshot = branch_snapshot(p);
    branches.insert(active, snapshot.clone());
    branches.insert(name.into(), snapshot.clone());
    let mut bases = branch_map(p, &setting::collab::BASES);
    bases.insert(name.into(), snapshot);
    setting::collab::SNAPSHOTS.store(p, &branches);
    setting::collab::BASES.store(p, &bases);
    setting::collab::CURRENT_BRANCH.set(p, name);
    Ok(())
}
pub fn switch_branch(p: &mut Project, name: &str) -> Result<(), String> {
    let active = setting::collab::CURRENT_BRANCH.get(p);
    let mut branches = branch_map(p, &setting::collab::SNAPSHOTS);
    let target = branches.get(name).ok_or_else(|| t!("build-setting-collab-branch-not-found"))?.clone();
    let mut next: Project = crate::core::model::project_from_json(&target)?;
    branches.insert(active, branch_snapshot(p));
    for (k, v) in &p.settings {
        if k.starts_with(setting::collab::PREFIX) {
            next.settings.insert(k.clone(), v.clone());
        }
    }
    setting::collab::SNAPSHOTS.store(&mut next, &branches);
    setting::collab::CURRENT_BRANCH.set(&mut next, name);
    crate::core::model::bump_ids(&next);
    *p = next;
    Ok(())
}

fn merge_value(
    base: &Value,
    current: &Value,
    incoming: &Value,
    path: &str,
) -> Result<Value, String> {
    merge_json(base, current, incoming, path).map_err(|path| t!("build-setting-collab-merge-conflict-at", path = path))
}

pub(crate) fn merge_json(
    base: &Value,
    current: &Value,
    incoming: &Value,
    path: &str,
) -> Result<Value, String> {
    if current == incoming || incoming == base {
        return Ok(current.clone());
    }
    if current == base {
        return Ok(incoming.clone());
    }
    if let (Some(b), Some(c), Some(i)) =
        (base.as_object(), current.as_object(), incoming.as_object())
    {
        let mut keys: Vec<_> = b.keys().chain(c.keys()).chain(i.keys()).cloned().collect();
        keys.sort();
        keys.dedup();
        let mut out = serde_json::Map::new();
        for key in keys {
            let value = merge_json(
                b.get(&key).unwrap_or(&Value::Null),
                c.get(&key).unwrap_or(&Value::Null),
                i.get(&key).unwrap_or(&Value::Null),
                &format!("{path}/{key}"),
            )?;
            if !value.is_null() {
                out.insert(key, value);
            }
        }
        return Ok(Value::Object(out));
    }
    if let (Some(b), Some(c), Some(i)) = (base.as_array(), current.as_array(), incoming.as_array())
    {
        if b.iter().chain(c).chain(i).all(|v| v.get("id").is_some()) {
            let map = |a: &Vec<Value>| -> Value {
                Value::Object(a.iter().map(|v| (v["id"].to_string(), v.clone())).collect())
            };
            let merged = merge_json(&map(b), &map(c), &map(i), path)?;
            let mut order: Vec<_> = c.iter().chain(i).map(|v| v["id"].to_string()).collect();
            let mut seen = std::collections::BTreeSet::new();
            order.retain(|v| seen.insert(v.clone()));
            return Ok(Value::Array(
                order
                    .iter()
                    .filter_map(|id| merged.get(id).cloned())
                    .collect(),
            ));
        }
    }
    Err(path.to_string())
}

pub fn merge_branch(p: &mut Project, name: &str) -> Result<(), String> {
    let branches = branch_map(p, &setting::collab::SNAPSHOTS);
    let bases = branch_map(p, &setting::collab::BASES);
    let incoming = branch_value(branches.get(name).ok_or_else(|| t!("build-setting-collab-branch-not-found"))?)?;
    let base = branch_value(
        bases
            .get(name)
            .ok_or_else(|| t!("build-setting-collab-this-branch-has-no-common-base"))?,
    )?;
    let current = serde_json::to_value(branch_state(p)).map_err(|e| e.to_string())?;
    let merged = merge_value(&base, &current, &incoming, "")?;
    let mut next: Project = crate::core::model::project_from_full_value(merged)?;
    for (k, v) in &p.settings {
        if k.starts_with(setting::collab::PREFIX) {
            next.settings.insert(k.clone(), v.clone());
        }
    }
    crate::core::model::bump_ids(&next);
    *p = next;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn branch_switch_and_three_way_merge_preserve_independent_edits_and_reject_conflicts() {
        let mut p = Project::blank("Branches");
        let original = p.pages[0].name.clone();
        create_branch(&mut p, "feature").unwrap();
        p.pages[0].name = "FeatureHome".into();
        switch_branch(&mut p, "main").unwrap();
        assert_eq!(p.pages[0].name, original);
        setting::app::DESCRIPTION.set(&mut p, "Main branch description");
        merge_branch(&mut p, "feature").unwrap();
        assert_eq!(p.pages[0].name, "FeatureHome");
        assert_eq!(setting::app::DESCRIPTION.get(&p), "Main branch description");
        switch_branch(&mut p, "feature").unwrap();
        p.pages[0].name = "DifferentFeatureHome".into();
        switch_branch(&mut p, "main").unwrap();
        p.pages[0].name = "MainHome".into();
        let before = p.clone();
        assert!(merge_branch(&mut p, "feature")
            .unwrap_err()
            .contains("conflict"));
        assert_eq!(p, before);
        let reloaded: Project = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(reloaded, p);
    }

    #[test]
    fn branches_with_compact_and_older_whole_snapshots_switch_and_merge_alike() {
        let sink = crate::export::codegen::kitchen_sink();
        let run = |older: bool| {
            let mut p = sink.clone();
            create_branch(&mut p, "feature").unwrap();
            let snapshots = branch_map(&p, &setting::collab::SNAPSHOTS);
            assert!(snapshots["feature"].contains(&format!("\"format_version\":{}", crate::core::model::PROJECT_FORMAT)));
            assert!(snapshots["feature"].len() * 5 < serde_json::to_string(&branch_state(&p)).unwrap().len());
            if older {
                let whole = |text: &String| {
                    let mut v = serde_json::to_value(crate::core::model::project_from_json(text).unwrap()).unwrap();
                    v["format_version"] = 1.into();
                    v.to_string()
                };
                for key in [setting::collab::SNAPSHOTS, setting::collab::BASES] {
                    let map: BTreeMap<String, String> = branch_map(&p, &key).iter().map(|(k, v)| (k.clone(), whole(v))).collect();
                    key.store(&mut p, &map);
                }
            }
            let (first, second) = (p.pages[0].root.children[0].id, p.pages[0].root.children[0].children[1].id);
            p.pages[0].root.find_mut(first).unwrap().name = "FeatureName".into();
            switch_branch(&mut p, "main").unwrap();
            assert_eq!(p.pages[0].root.find(first).unwrap().name, sink.pages[0].root.children[0].name);
            p.pages[0].root.find_mut(second).unwrap().props.padding = [3.0; 4];
            merge_branch(&mut p, "feature").unwrap();
            assert_eq!(p.pages[0].root.find(first).unwrap().name, "FeatureName");
            assert_eq!(p.pages[0].root.find(second).unwrap().props.padding, [3.0; 4]);
            p.settings.retain(|k, _| !k.starts_with(setting::collab::PREFIX));
            p
        };
        assert!(run(false) == run(true));
    }
}
