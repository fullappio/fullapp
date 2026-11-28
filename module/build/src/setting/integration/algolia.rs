pub use fullapp_build_core::setting::integration::algolia::*;
use crate::studio::{FlowApp, LeftTab};
use crate::core::project_setting::algolia;
use fullapp_ui::control::{self as kit, regular, icon, semibold, space, text, FieldOptions, BODY, NOTE};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use crate::setting::control::labeled_field;
use egui::{pos2, vec2, Align2, Id, Rect, Ui};

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let mut configure = false;
    kit::page(ui, "algolia-scroll", |ui, _card, x| {
        let o = ui.cursor().top() - 48.5;
        let (tutorial, docs) = (t!("build-setting-integration-tutorial"), t!("build-setting-integration-docs"));
        let subtitle = t!("build-setting-algolia-add-search-to-your-app");
        kit::header_chips(ui, x, "Algolia", &[(icon::PLAY, tutorial.as_str(), TUTORIAL), (icon::BOOK_OPEN, docs.as_str(), DOCS)], &[(subtitle.as_str(), None)]);
        let right = x + fullapp_ui::control::WIDE;
        let p = app.project.scope();
        if p.collections.is_empty() {
            kit::goto(ui, o + 140.5);
            let r = kit::row(ui, 235.0);
            let card = Rect::from_min_max(pos2(x, r.top()), pos2(right, r.bottom()));
            kit::card_frame(ui, card);
            let cx = card.center().x;
            text(ui, pos2(cx, card.top() + 66.5), Align2::CENTER_CENTER, &icon::DATABASE.to_string(), kit::lucide(24.0), color(ui, Role::FormTextMuted));
            text(ui, pos2(cx, card.top() + 102.5), Align2::CENTER_CENTER, &t!("build-setting-algolia-no-collections-created"), semibold(14.5), color(ui, Role::FormText));
            text(ui, pos2(cx, card.top() + 129.5), Align2::CENTER_CENTER, &t!("build-setting-algolia-create-a-firestore-collection"), regular(BODY), color(ui, Role::FormTextMuted));
            let b = Rect::from_center_size(pos2(cx, card.top() + 171.5), vec2(160.0, 31.0));
            if kit::button(ui, b, '\0', &t!("build-setting-algolia-configure-firestore"), Id::new("algolia-configure-firestore")) { configure = true; }
            space(ui, 30.0);
            return;
        }
        let mut rows = algolia::INDEXES.rows(p);
        let n = rows.len();
        rows.retain(|r| r.first().is_some_and(|name| p.collections.iter().any(|c| c.name == *name)));
        if rows.len() != n { algolia::INDEXES.set_rows(p, &rows); }
        let enabled = algolia::ENABLED.on(p);
        if let (_, Some(nv)) = kit::switch_label(ui, x, o + 150.0, Id::new("algolia-enable"), &t!("build-setting-algolia-enable-algolia"), enabled, 42.0) { algolia::ENABLED.set(p, nv); }
        if !enabled { kit::goto(ui, o + 175.0); return; }
        let half = (right - 64.0 - x - 16.0) / 2.0;
        labeled_field(p, ui, x, o + 193.0, o + 206.5, half, &algolia::APP_ID, &t!("build-setting-algolia-application-id"), None, false, FieldOptions { clear: true, ..Default::default() });
        labeled_field(p, ui, x + half + 16.0, o + 193.0, o + 206.5, half, &algolia::SEARCH_KEY, &t!("build-setting-algolia-search-api-key"), None, false, FieldOptions { clear: true, ..Default::default() });
        kit::goto(ui, o + 262.5);
        kit::fold_card(ui, Id::new("algolia-indexed"), x, right, &t!("build-setting-algolia-indexed-collections"), Some(t!("build-setting-algolia-the-firestore-collections").as_str()), |ui, top| {
            let names: Vec<String> = p.collections.iter().map(|c| c.name.clone()).collect();
            let mut rows = algolia::INDEXES.rows(p);
            let before = rows.clone();
            for (i, name) in names.iter().enumerate() {
                let cy = top + 98.5 + i as f32 * 30.0;
                let checked = rows.iter().any(|r| r.first() == Some(name));
                let w = ui.fonts_mut(|f| f.layout_no_wrap(name.clone(), regular(BODY), color(ui, Role::FormText))).size().x;
                let hit = Rect::from_min_max(pos2(x + 31.0, cy - 16.0), pos2(x + 31.0 + 31.0 + w + 9.0, cy + 16.0));
                if ui.rect_contains_pointer(hit) { ui.painter().rect_filled(hit, 6, color(ui, Role::FormHover)); }
                let ink = color(ui, Role::FormText);
                if let (_, Some(nv)) = kit::checkbox(ui, x + 35.0, cy, Id::new(("algolia-index", name.as_str())), name, regular(BODY), ink, checked) {
                    if nv { rows.push(vec![name.clone(), name.clone()]); } else { rows.retain(|r| r.first() != Some(name)); }
                }
            }
            if rows != before { algolia::INDEXES.set_rows(p, &rows); }
            kit::goto(ui, top + 133.0 + names.len().saturating_sub(1) as f32 * 30.0);
        });
        space(ui, 30.0);
        let _ = NOTE;
    });
    if configure { app.left = LeftTab::Firestore; }
}
