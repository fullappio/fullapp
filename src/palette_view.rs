//! Installed 7.2.41 palette view: key 0x1f5bfe4, load 0x1f5c0b8,
//! save 0x1f5bf7c, change callback 0x1f5be78. See MECHANICS.md.
//! Local file paths stand in for the original cloud project identifiers.

use std::{collections::{BTreeMap, BTreeSet}, path::Path};

pub const PREFERENCE_PREFIX: &str = "__builder_v2_palette_view__";
const GRID: &str = "grid";
const LIST: &str = "list";

/// The original interpolates prefix, underscore and projectId ?? "".
pub fn preference_key(project_id: Option<&str>) -> String {
    format!("{PREFERENCE_PREFIX}_{}", project_id.unwrap_or(""))
}

pub fn local_key(path: Option<&Path>) -> String {
    let id = path.map(|path| path.canonicalize().unwrap_or_else(|_| {
        if path.is_absolute() { path.to_path_buf() }
        else { std::env::current_dir().unwrap_or_default().join(path) }
    }));
    preference_key(id.as_ref().map(|path| path.to_string_lossy()).as_deref())
}

/// 0x1f5c0b8: exact String equality with "list"; every other value is grid.
fn is_list(value: Option<&str>) -> bool {
    value == Some(LIST)
}

#[derive(Default)]
pub struct Preferences {
    views: BTreeMap<String, bool>,
    pending: BTreeSet<String>,
}

impl Preferences {
    pub fn cached(&self, path: Option<&Path>) -> bool {
        self.views.get(&local_key(path)).copied().unwrap_or(false)
    }

    pub fn restore(&mut self, storage: &dyn eframe::Storage, path: Option<&Path>) -> bool {
        *self.views.entry(local_key(path)).or_insert_with_key(|key|
            is_list(storage.get_string(key).as_deref()))
    }

    pub fn select(&mut self, path: Option<&Path>, list: bool) {
        let key = local_key(path);
        self.views.insert(key.clone(), list);
        self.pending.insert(key);
    }

    /// A newly saved local file acquires its path identity. Preserve an
    /// choice made before that file existed, without modifying project data.
    pub fn bind_new_file(&mut self, path: &Path) {
        if let Some(list) = self.views.get(&preference_key(None)).copied() {
            self.select(Some(path), list);
        }
    }

    pub fn flush(&mut self, storage: &mut dyn eframe::Storage) {
        if self.pending.is_empty() { return; }
        for key in std::mem::take(&mut self.pending) {
            storage.set_string(&key, if self.views[&key] { LIST } else { GRID }.into());
        }
        storage.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct MemoryStorage(BTreeMap<String, String>);
    impl eframe::Storage for MemoryStorage {
        fn get_string(&self, key: &str) -> Option<String> { self.0.get(key).cloned() }
        fn set_string(&mut self, key: &str, value: String) { self.0.insert(key.into(), value); }
        fn flush(&mut self) {}
    }

    #[test]
    fn original_key_and_exact_fallback_are_preserved() {
        assert_eq!(preference_key(None), "__builder_v2_palette_view___");
        assert_eq!(preference_key(Some("p_123")), "__builder_v2_palette_view___p_123");
        for value in [None, Some("grid"), Some("List"), Some(" list "), Some("true"), Some("")] {
            assert!(!is_list(value));
        }
        assert!(is_list(Some("list")));
    }

    #[test]
    fn real_editor_selection_survives_save_restart_and_project_switches() {
        let ctx = egui::Context::default();
        let a = Path::new("/private/tmp/flowcraft-palette-project-a.json");
        let b = Path::new("/private/tmp/flowcraft-palette-project-b.json");
        let project = crate::model::Project::blank("Palette preference fixture");
        let mut storage = MemoryStorage::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.open_project(project.clone(), Some(a.into()));
        app.sync_palette_view(&mut storage);
        assert!(!app.palette_list);
        app.select_palette_view(true);
        eframe::App::save(&mut app, &mut storage);
        assert_eq!(storage.0.get(&local_key(Some(a))).map(String::as_str), Some("list"));
        app.open_project(project.clone(), Some(b.into()));
        app.sync_palette_view(&mut storage);
        assert!(!app.palette_list);
        app.select_palette_view(false);
        eframe::App::save(&mut app, &mut storage);
        app.open_project(project.clone(), Some(a.into()));
        app.sync_palette_view(&mut storage);
        assert!(app.palette_list);
        assert_eq!(app.project, project);
        assert!(app.undo.is_empty());
        let mut reopened = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        reopened.screenshot = None;
        reopened.open_project(project.clone(), Some(a.into()));
        reopened.sync_palette_view(&mut storage);
        assert!(reopened.palette_list);
        reopened.open_project(project.clone(), Some(b.into()));
        reopened.sync_palette_view(&mut storage);
        assert!(!reopened.palette_list);
        assert_eq!(reopened.project, project);
        assert_eq!(storage.0.get(&local_key(Some(b))).map(String::as_str), Some("grid"));
    }

    #[test]
    fn saving_an_unsaved_project_retains_its_choice() {
        let mut preferences = Preferences::default();
        let mut storage = MemoryStorage::default();
        let path = Path::new("/private/tmp/new-palette-project.json");
        preferences.select(None, true);
        preferences.bind_new_file(path);
        preferences.flush(&mut storage);
        assert!(Preferences::default().restore(&storage, Some(path)));
        assert_eq!(storage.0.get(&preference_key(None)).map(String::as_str), Some("list"));
    }
}
