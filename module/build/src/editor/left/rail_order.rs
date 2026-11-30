//! Ordre modifiable des onglets du rail, gardé dans les préférences.

use crate::studio::LeftTab;

pub const KEY: &str = "build_left_rail_order";

#[derive(Clone, Default)]
pub struct RailOrder {
    order: Vec<LeftTab>,
    pending: bool,
}

impl RailOrder {
    pub fn restore(&mut self, storage: &dyn eframe::Storage) {
        let Some(text) = storage.get_string(KEY) else { return };
        let order: Vec<LeftTab> = text.split(',').filter_map(LeftTab::from_key).collect();
        if !order.is_empty() { self.order = order; }
    }

    /// L'ordre enregistré, complété par les onglets nouveaux ou absents.
    pub fn ordered(&self, canonical: &[LeftTab]) -> Vec<LeftTab> {
        let mut order: Vec<LeftTab> = self.order.iter().copied().filter(|tab| canonical.contains(tab)).collect();
        let mut seen = vec![];
        order.retain(|tab| if seen.contains(tab) { false } else { seen.push(*tab); true });
        for tab in canonical { if !order.contains(tab) { order.push(*tab); } }
        order
    }

    pub fn move_to(&mut self, canonical: &[LeftTab], from: usize, to: usize) {
        let mut order = self.ordered(canonical);
        if from >= order.len() || to >= order.len() || from == to { return; }
        let moved = order.remove(from);
        order.insert(to, moved);
        self.order = order;
        self.pending = true;
    }

    pub fn flush(&mut self, storage: &mut dyn eframe::Storage) {
        if !self.pending { return; }
        storage.set_string(KEY, self.order.iter().map(|tab| tab.key()).collect::<Vec<_>>().join(","));
        storage.flush();
        self.pending = false;
    }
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

    const CANONICAL: [LeftTab; 5] = [LeftTab::Palette, LeftTab::Pages, LeftTab::Search, LeftTab::Backend, LeftTab::Media];

    #[test]
    fn a_drag_reorders_the_rail_and_the_order_survives_a_restart() {
        let mut order = RailOrder::default();
        assert_eq!(order.ordered(&CANONICAL), CANONICAL);
        order.move_to(&CANONICAL, 3, 0);
        assert_eq!(order.ordered(&CANONICAL), [LeftTab::Backend, LeftTab::Palette, LeftTab::Pages, LeftTab::Search, LeftTab::Media]);
        let mut storage = MemoryStorage::default();
        order.flush(&mut storage);
        assert_eq!(storage.0.get(KEY).map(String::as_str), Some("backend,palette,pages,search,media"));
        let mut reopened = RailOrder::default();
        reopened.restore(&storage);
        assert_eq!(reopened.ordered(&CANONICAL), [LeftTab::Backend, LeftTab::Palette, LeftTab::Pages, LeftTab::Search, LeftTab::Media]);
    }

    #[test]
    fn missing_new_tabs_are_appended_and_unknown_keys_ignored() {
        let mut storage = MemoryStorage::default();
        storage.0.insert(KEY.into(), "search,disparu,palette".into());
        let mut order = RailOrder::default();
        order.restore(&storage);
        assert_eq!(order.ordered(&CANONICAL), [LeftTab::Search, LeftTab::Palette, LeftTab::Pages, LeftTab::Backend, LeftTab::Media]);
    }
}