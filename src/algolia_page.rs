//! INTEGRATIONS › Algolia as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/
//! 06-integrations/04-algolia): without a Firestore collection, the empty card and Configure Firestore; with one,
//! « Enable Algolia », Application ID and Search API Key (in clear, with their « × »), and the folding « Indexed
//! Collections » card with a box per collection.
//!
//! The settings are `algolia.enabled`, `algolia.app_id`, `algolia.search_key` and `algolia.indexes` (the collections
//! checked); turning Algolia off keeps them, as the original. The exported app searches with them (the Algolia
//! search action and backend query, action_exports / inspector_export).
use crate::app::{FlowApp, LeftTab};
use crate::model::Project;
use crate::setup_kit::flow::{self as kit, body, glyph, semibold, space, text, FieldOptions, BODY, MUTED, NOTE, TEXT};
use crate::setup_kit::integration::labeled_field;
use egui::{pos2, vec2, Align2, Id, Rect, Ui};

pub const DOCS: &str = "https://docs.flutterflow.io/integrations/search/algolia-search/";
pub const TUTORIAL: &str = "https://www.youtube.com/watch?v=4IW6R6ON4kQ";

pub fn indexed(p: &Project) -> Vec<String> {
    crate::settings::rows(p, "algolia.indexes").into_iter().filter_map(|r| r.first().cloned()).filter(|n| p.collections.iter().any(|c| c.name == *n)).collect()
}

/// The Issues panel's « Algolia Config » errors: a collection checked needs both keys.
pub fn issues(p: &Project) -> Vec<(u8, String)> {
    let mut v = vec![];
    if !kit::on(p, "algolia.enabled", false) || indexed(p).is_empty() { return v; }
    if crate::settings::get(p, "algolia.app_id", "").trim().is_empty() { v.push((2, "Algolia Config: Algolia has indexed collections configured but no Application ID.".into())); }
    if crate::settings::get(p, "algolia.search_key", "").trim().is_empty() { v.push((2, "Algolia Config: Algolia has indexed collections configured but no Search API Key.".into())); }
    v
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let mut configure = false;
    kit::page(ui, "algolia-scroll", |ui, _card, x| {
        let o = ui.cursor().top() - 48.5;
        kit::header_chips(ui, x, "Algolia", &[(glyph::PLAY, "Tutorial", TUTORIAL), (glyph::BOOK_OPEN, "Docs", DOCS)], &[("Add search to your app with Algolia.", None)]);
        let right = x + crate::setup_kit::flow::WIDE;
        let p = app.project.scope();
        if p.collections.is_empty() {
            kit::goto(ui, o + 140.5);
            let r = kit::row(ui, 235.0);
            let card = Rect::from_min_max(pos2(x, r.top()), pos2(right, r.bottom()));
            kit::card_frame(ui, card);
            let cx = card.center().x;
            text(ui, pos2(cx, card.top() + 66.5), Align2::CENTER_CENTER, &glyph::DATABASE.to_string(), kit::lucide(24.0), MUTED);
            text(ui, pos2(cx, card.top() + 102.5), Align2::CENTER_CENTER, "No Collections Created", semibold(14.5), TEXT);
            text(ui, pos2(cx, card.top() + 129.5), Align2::CENTER_CENTER, "Create a Firestore collection to index it with Algolia.", body(BODY), MUTED);
            let b = Rect::from_center_size(pos2(cx, card.top() + 171.5), vec2(160.0, 31.0));
            if kit::button(ui, b, '\0', "Configure Firestore", Id::new("algolia-configure-firestore")) { configure = true; }
            space(ui, 30.0);
            return;
        }
        // The original's clearNonExistentCollections: a collection deleted leaves the indexed ones.
        let mut rows = crate::settings::rows(p, "algolia.indexes");
        let n = rows.len();
        rows.retain(|r| r.first().is_some_and(|name| p.collections.iter().any(|c| c.name == *name)));
        if rows.len() != n { crate::settings::set_rows(p, "algolia.indexes", &rows); }
        let enabled = kit::on(p, "algolia.enabled", false);
        if let (_, Some(nv)) = kit::switch_label(ui, x, o + 150.0, Id::new("algolia-enable"), "Enable Algolia", enabled, 42.0) { kit::set(p, "algolia.enabled", nv.to_string()); }
        if !enabled { kit::goto(ui, o + 175.0); return; }
        let half = (right - 64.0 - x - 16.0) / 2.0;
        labeled_field(p, ui, x, o + 193.0, o + 206.5, half, "algolia.app_id", "Application ID", None, false, FieldOptions { clear: true, ..Default::default() });
        labeled_field(p, ui, x + half + 16.0, o + 193.0, o + 206.5, half, "algolia.search_key", "Search API Key", None, false, FieldOptions { clear: true, ..Default::default() });
        kit::goto(ui, o + 262.5);
        kit::fold_card(ui, Id::new("algolia-indexed"), x, right, "Indexed Collections", Some("The Firestore collections your app can search."), |ui, top| {
            let names: Vec<String> = p.collections.iter().map(|c| c.name.clone()).collect();
            let mut rows = crate::settings::rows(p, "algolia.indexes");
            let before = rows.clone();
            for (i, name) in names.iter().enumerate() {
                let cy = top + 98.5 + i as f32 * 30.0;
                let checked = rows.iter().any(|r| r.first() == Some(name));
                // The row lights under the pointer, as the original's.
                let w = ui.fonts_mut(|f| f.layout_no_wrap(name.clone(), body(BODY), TEXT)).size().x;
                let hit = Rect::from_min_max(pos2(x + 31.0, cy - 16.0), pos2(x + 31.0 + 31.0 + w + 9.0, cy + 16.0));
                if ui.rect_contains_pointer(hit) { ui.painter().rect_filled(hit, 6, kit::MENU_HIGHLIGHT); }
                if let (_, Some(nv)) = kit::checkbox(ui, x + 35.0, cy, Id::new(("algolia-index", name.as_str())), name, body(BODY), TEXT, checked) {
                    if nv { rows.push(vec![name.clone(), name.clone()]); } else { rows.retain(|r| r.first() != Some(name)); }
                }
            }
            if rows != before { crate::settings::set_rows(p, "algolia.indexes", &rows); }
            kit::goto(ui, top + 133.0 + names.len().saturating_sub(1) as f32 * 30.0);
        });
        space(ui, 30.0);
        let _ = NOTE;
    });
    // Configure Firestore leaves the settings for the Firestore panel, as the original's.
    if configure { app.left = LeftTab::Firestore; }
    let _ = MUTED;
}
