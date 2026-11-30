//! Ordre des backends dans l'onglet Backend et dans Réglages › Backend.
//!
//! Sans choix de l'utilisateur, le backend d'authentification actif passe en
//! premier ; dès qu'il réordonne les onglets, son ordre est gardé et prime sur
//! la règle automatique. L'ordre est enregistré dans les préférences.

use crate::core::model::Project;
use crate::setting::integration::admin::{self, Kind};

pub const KEY: &str = "build_backend_order";

#[derive(Clone, Default)]
pub struct BackendOrder {
    order: Vec<Kind>,
    manual: bool,
    pending: bool,
}

impl BackendOrder {
    pub fn restore(&mut self, storage: &dyn eframe::Storage) {
        let Some(text) = storage.get_string(KEY) else { return };
        let order: Vec<Kind> = text.split(',').filter_map(Kind::of).collect();
        if !order.is_empty() {
            self.order = order;
            self.manual = true;
        }
    }

    pub fn is_manual(&self) -> bool { self.manual }

    pub fn automatic(project: &Project) -> Vec<Kind> {
        let mut order = Kind::ALL.to_vec();
        if let Some(kind) = auth_priority(project) {
            order.retain(|k| *k != kind);
            order.insert(0, kind);
        }
        order
    }

    pub fn ordered(&self, project: &Project) -> Vec<Kind> {
        let mut order = if self.manual { self.order.clone() } else { Self::automatic(project) };
        order.retain(|k| Kind::ALL.contains(k));
        let mut seen = vec![];
        order.retain(|k| if seen.contains(k) { false } else { seen.push(*k); true });
        for kind in Kind::ALL { if !order.contains(&kind) { order.push(kind); } }
        order
    }

    /// Déplace un backend dans l'ordre affiché ; c'est ce nouvel ordre qui est
    /// enregistré, donc il prime ensuite sur la priorité d'authentification.
    pub fn move_to(&mut self, project: &Project, from: Kind, to: Kind) {
        let mut order = self.ordered(project);
        let (Some(from), Some(to)) = (order.iter().position(|k| *k == from), order.iter().position(|k| *k == to)) else { return };
        if from == to { return; }
        let moved = order.remove(from);
        order.insert(to, moved);
        self.order = order;
        self.manual = true;
        self.pending = true;
    }

    pub fn reset_automatic(&mut self) {
        self.order.clear();
        self.manual = false;
        self.pending = true;
    }

    pub fn flush(&mut self, storage: &mut dyn eframe::Storage) {
        if !self.pending { return; }
        storage.set_string(KEY, self.order.iter().map(|k| k.name()).collect::<Vec<_>>().join(","));
        storage.flush();
        self.pending = false;
    }
}

/// Le backend dont le type d'authentification est actif, s'il est lui-même
/// activé.
pub fn auth_priority(project: &Project) -> Option<Kind> {
    if !crate::setting::app_setting::auth::enabled(project) { return None; }
    let kind = match crate::setting::app_setting::auth::auth_type(project).as_str() {
        "Firebase Auth" => Kind::Firebase,
        "Supabase" => Kind::Supabase,
        "Appwrite" => Kind::Appwrite,
        _ => return None,
    };
    admin::enabled(project, kind).then_some(kind)
}

pub fn enabled_ordered(project: &Project, order: &BackendOrder) -> Vec<Kind> {
    order.ordered(project).into_iter().filter(|kind| admin::enabled(project, *kind)).collect()
}

/// Les entrées de la page Réglages › Backend : les backends dans le même ordre
/// que l'onglet Backend, puis SQLite (qui n'a pas d'onglet).
pub fn settings_order(project: &Project, order: &BackendOrder) -> Vec<&'static str> {
    let mut names: Vec<&'static str> = order.ordered(project).into_iter().map(|kind| kind.name()).collect();
    names.push("SQLite");
    names
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[derive(Default)]
    struct MemoryStorage(BTreeMap<String, String>);

    impl eframe::Storage for MemoryStorage {
        fn get_string(&self, key: &str) -> Option<String> { self.0.get(key).cloned() }
        fn set_string(&mut self, key: &str, value: String) { self.0.insert(key.into(), value); }
        fn flush(&mut self) {}
    }

    fn project() -> Project { crate::core::model::project_from_template("Blank", "mytesta") }

    #[test]
    fn the_authentication_backend_goes_first_until_the_user_reorders() {
        let mut p = project();
        let order = BackendOrder::default();
        assert_eq!(order.ordered(&p), [Kind::Firebase, Kind::Supabase, Kind::Appwrite]);
        crate::core::project_setting::appwrite::ENABLED.set(&mut p, true);
        crate::core::project_setting::auth::ENABLED.set(&mut p, true);
        crate::core::project_setting::auth::TYPE.set(&mut p, "Appwrite");
        assert_eq!(order.ordered(&p), [Kind::Appwrite, Kind::Firebase, Kind::Supabase]);

        let mut chosen = BackendOrder::default();
        chosen.move_to(&p, Kind::Supabase, Kind::Firebase);
        assert_eq!(chosen.ordered(&p), [Kind::Appwrite, Kind::Supabase, Kind::Firebase]);
        chosen.reset_automatic();
        assert_eq!(chosen.ordered(&p), [Kind::Appwrite, Kind::Firebase, Kind::Supabase]);
    }

    #[test]
    fn the_choice_and_the_settings_list_share_the_same_order() {
        let mut p = project();
        let mut order = BackendOrder::default();
        order.move_to(&p, Kind::Appwrite, Kind::Firebase);
        assert_eq!(settings_order(&p, &order), ["Appwrite", "Firebase", "Supabase", "SQLite"]);
        crate::core::project_setting::firebase::ENABLED.set(&mut p, true);
        assert_eq!(enabled_ordered(&p, &order), [Kind::Firebase]);
    }

    #[test]
    fn a_saved_order_is_read_back_after_a_restart() {
        let mut storage = MemoryStorage::default();
        let mut order = BackendOrder::default();
        order.move_to(&project(), Kind::Appwrite, Kind::Firebase);
        order.flush(&mut storage);
        assert_eq!(storage.0.get(KEY).map(String::as_str), Some("Appwrite,Firebase,Supabase"));
        let mut reopened = BackendOrder::default();
        reopened.restore(&storage);
        assert!(reopened.is_manual());
        assert_eq!(reopened.ordered(&project()), [Kind::Appwrite, Kind::Firebase, Kind::Supabase]);
    }
}