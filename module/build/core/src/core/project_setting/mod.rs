use crate::core::model::Project;
use serde::{de::DeserializeOwned, Serialize};
use std::borrow::Cow;
use std::ops::Deref;
use std::str::FromStr;

pub mod app_setting;
pub mod cloud_backup;
pub mod general;
pub mod integration;
pub mod payment;
pub mod project_setup;

pub use app_setting::*;
pub use general::*;
pub use integration::*;
pub use payment::*;
pub use project_setup::*;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    name: Cow<'static, str>,
    default: &'static str,
}

pub type Text = Key;

impl Key {
    pub const fn new(name: &'static str, default: &'static str) -> Key {
        Key { name: Cow::Borrowed(name), default }
    }

    pub fn of(name: String, default: &'static str) -> Key {
        Key { name: Cow::Owned(name), default }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn raw<'a>(&self, p: &'a Project) -> Option<&'a String> {
        p.settings.get(self.name())
    }

    pub fn str<'a>(&self, p: &'a Project) -> &'a str {
        self.raw(p).map_or(self.default, String::as_str)
    }

    pub fn get(&self, p: &Project) -> String {
        self.str(p).to_string()
    }

    pub fn or(&self, p: &Project, default: &str) -> String {
        self.raw(p).map_or_else(|| default.to_string(), String::clone)
    }

    pub fn is_set(&self, p: &Project) -> bool {
        p.settings.contains_key(self.name())
    }

    pub fn is_blank(&self, p: &Project) -> bool {
        self.str(p).trim().is_empty()
    }

    pub fn set(&self, p: &mut Project, value: impl Into<String>) {
        p.settings.insert(self.name().to_string(), value.into());
    }

    pub fn clear(&self, p: &mut Project) -> Option<String> {
        p.settings.remove(self.name())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Flag(Key);

impl Flag {
    pub const fn new(name: &'static str, default: bool) -> Flag {
        Flag(Key::new(name, if default { "true" } else { "false" }))
    }

    pub fn of(name: String, default: bool) -> Flag {
        Flag(Key::of(name, if default { "true" } else { "false" }))
    }

    pub fn key(&self) -> &Key {
        &self.0
    }

    pub fn on(&self, p: &Project) -> bool {
        self.0.str(p) == "true"
    }

    pub fn on_or(&self, p: &Project, default: bool) -> bool {
        self.0.raw(p).map_or(default, |v| v == "true")
    }

    pub fn set(&self, p: &mut Project, on: bool) {
        self.0.set(p, on.to_string());
    }
}

impl Deref for Flag {
    type Target = Key;
    fn deref(&self) -> &Key {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Number(Key);

impl Number {
    pub const fn new(name: &'static str, default: &'static str) -> Number {
        Number(Key::new(name, default))
    }

    pub fn key(&self) -> &Key {
        &self.0
    }

    pub fn parse<T: FromStr>(&self, p: &Project) -> Option<T> {
        self.0.str(p).trim().parse().ok()
    }

    pub fn num<T: FromStr + Default>(&self, p: &Project) -> T {
        self.parse(p).or_else(|| self.0.default.parse().ok()).unwrap_or_default()
    }
}

impl Deref for Number {
    type Target = Key;
    fn deref(&self) -> &Key {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Rows(Key);

impl Rows {
    pub const fn new(name: &'static str) -> Rows {
        Rows(Key::new(name, ""))
    }

    pub fn rows(&self, p: &Project) -> Vec<Vec<String>> {
        self.0.raw(p).and_then(|s| serde_json::from_str(s).ok()).unwrap_or_default()
    }

    pub fn set_rows(&self, p: &mut Project, rows: &[Vec<String>]) {
        self.0.set(p, serde_json::to_string(rows).unwrap_or_default());
    }
}

impl Deref for Rows {
    type Target = Key;
    fn deref(&self) -> &Key {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Json(Key);

impl Json {
    pub const fn new(name: &'static str, default: &'static str) -> Json {
        Json(Key::new(name, default))
    }

    pub fn of(name: String, default: &'static str) -> Json {
        Json(Key::of(name, default))
    }

    pub fn key(&self) -> &Key {
        &self.0
    }

    pub fn parse<T: DeserializeOwned>(&self, p: &Project) -> Option<T> {
        self.0.raw(p).and_then(|s| serde_json::from_str(s).ok())
    }

    pub fn load<T: DeserializeOwned + Default>(&self, p: &Project) -> T {
        serde_json::from_str(self.0.str(p)).unwrap_or_default()
    }

    pub fn store<T: Serialize + ?Sized>(&self, p: &mut Project, value: &T) {
        self.0.set(p, serde_json::to_string(value).unwrap_or_default());
    }
}

impl Deref for Json {
    type Target = Key;
    fn deref(&self) -> &Key {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_keys_read_and_write_the_same_text() {
        let mut p = Project::blank("Keys");
        assert!(!stripe::ENABLED.on(&p));
        assert!(!stripe::ENABLED.is_set(&p));
        stripe::ENABLED.set(&mut p, true);
        assert_eq!(p.settings.get("stripe.enabled").map(String::as_str), Some("true"));
        assert!(auth::PERSIST.on(&p));
        assert!(!auth::PERSIST.on_or(&p, false));
        assert_eq!(navbar::HEIGHT.num::<f32>(&p), 60.0);
        navbar::HEIGHT.set(&mut p, "72");
        assert_eq!(navbar::HEIGHT.num::<f32>(&p), 72.0);
        assert_eq!(auth::TYPE.get(&p), "Firebase Auth");
        assert_eq!(auth::TYPE.or(&p, ""), "");
        deps::CUSTOM.set_rows(&mut p, &[vec!["intl".into(), "^0.19.0".into()]]);
        assert_eq!(p.settings.get("deps.custom").map(String::as_str), Some(r#"[["intl","^0.19.0"]]"#));
        assert_eq!(deps::CUSTOM.rows(&p)[0][0], "intl");
        perm::on("Camera").set(&mut p, true);
        assert_eq!(p.settings.get("perm.Camera").map(String::as_str), Some("true"));
        assert_eq!(perm::message("Camera").name(), "perm.Camera.message");
        assert_eq!(stripe::ENABLED.clear(&mut p).as_deref(), Some("true"));
        let ids: Vec<u64> = navbar::ORDER.load(&p);
        assert!(ids.is_empty());
    }

    #[test]
    fn golden_projects_keep_their_settings_through_open_and_save() {
        let dir = crate::repo::root().join("golden/project");
        let mut seen = 0;
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|x| x != "json") { continue; }
            let text = std::fs::read_to_string(&path).unwrap();
            let raw: serde_json::Value = serde_json::from_str(&text).unwrap();
            let mut stored: std::collections::BTreeMap<String, String> = raw.get("settings").cloned().map(|s| serde_json::from_value(s).unwrap()).unwrap_or_default();
            stored.remove(crate::export::codegen::OLD_CODE_STYLE_SETTING);
            let opened = crate::core::model::project_from_json(&text).unwrap();
            assert_eq!(opened.settings, stored, "{}", path.display());
            let saved = crate::core::model::project_to_json(&opened);
            let reopened = crate::core::model::project_from_json(&saved).unwrap();
            assert_eq!(reopened.settings, stored, "{}", path.display());
            assert_eq!(crate::core::model::project_to_json(&reopened), saved, "{}", path.display());
            seen += 1;
        }
        assert!(seen >= 5);
    }
}
