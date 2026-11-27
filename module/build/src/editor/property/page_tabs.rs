//! The pieces of the panel's tabs other than Properties, as FlutterFlow 7.2.44 draws them on a page and on a widget
//! (evidence/parite/proprietes/flutterflow/02-onglets-page, 05-text/41-44): the « Actions | Action Blocks » bar (31
//! high), the « Open Action Flow Editor » card (56), the accent buttons (« + Add Action », « Add Query », « + Add
//! Field », 32), the « Animations not allowed for Scaffold » banner (40). Content from x = 1303 on a page.

use egui::{pos2, vec2, Align2, Color32, FontId, Id, Rect, Response, Sense, Stroke, StrokeKind, Ui};

const TEXT: Color32 = fullapp_ui::control::TEXT;
const MUTED: Color32 = fullapp_ui::control::MUTED;
/// The bar's fill and its chosen half (#23272E, the panel's #15181C).
const BAR: Color32 = Color32::from_rgb(0x23, 0x27, 0x2E);
const CHOSEN: Color32 = Color32::from_rgb(0x15, 0x18, 0x1C);
/// The card's edge and its fill under the pointer (06-hover-flow-editor).
const CARD_EDGE: Color32 = Color32::from_rgb(0x2A, 0x2E, 0x34);
const CARD_HOVER: Color32 = Color32::from_rgb(0x23, 0x28, 0x2F);
/// The banner's fill, edge and triangle (03-onglet-animations).
const WARN_FILL: Color32 = Color32::from_rgb(0x21, 0x1E, 0x19);
const WARN_EDGE: Color32 = Color32::from_rgb(0x46, 0x33, 0x18);
const WARN: Color32 = Color32::from_rgb(0xF5, 0x9E, 0x0B);

fn family(name: &str) -> egui::FontFamily { egui::FontFamily::Name(name.into()) }

/// « Actions | Action Blocks » (and « On Page Load | On Action Trigger »): the half chosen.
pub fn seg(ui: &mut Ui, id: impl std::hash::Hash, labels: [(Option<(char, &str)>, &str); 2], selected: usize) -> usize {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 31.0), Sense::hover());
    ui.painter().rect_filled(r, 8, BAR);
    let half = r.width() / 2.0;
    let mut out = selected;
    for (i, (glyph, text)) in labels.iter().enumerate() {
        let cell = Rect::from_min_size(pos2(r.left() + half * i as f32, r.top()), vec2(half, r.height()));
        let resp = ui.interact(cell, Id::new(("page-tabs-seg", &id, i)), Sense::click());
        let on = i == selected;
        if on { ui.painter().rect(cell.shrink(3.0), 6, CHOSEN, Stroke::new(1.0, Color32::from_rgb(0x1E, 0x22, 0x27)), StrokeKind::Inside); }
        let color = if on || resp.hovered() { TEXT } else { MUTED };
        let font = FontId::new(13.0, crate::render::bold_family());
        let w = ui.painter().layout_no_wrap(text.to_string(), font.clone(), color).size().x;
        let icon_w = if glyph.is_some() { 22.0 } else { 0.0 };
        let left = cell.center().x - (w + icon_w) / 2.0;
        if let Some((g, fam)) = glyph {
            ui.painter().text(pos2(left + 7.0, cell.center().y), Align2::CENTER_CENTER, g.to_string(), FontId::new(15.0, family(fam)), color);
        }
        ui.painter().text(pos2(left + icon_w, cell.center().y), Align2::LEFT_CENTER, *text, font, color);
        if resp.clicked() { out = i; }
    }
    out
}

/// « Open Action Flow Editor » and its line under it (« Multiple actions, conditions, and loops »), ↗ at the end.
pub fn flow_card(ui: &mut Ui, id: impl std::hash::Hash, title: &str, sub: &str) -> Response {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 57.0), Sense::hover());
    let resp = ui.interact(r, Id::new(("page-tabs-card", id)), Sense::click());
    ui.painter().rect(r, 10, if resp.hovered() { CARD_HOVER } else { Color32::TRANSPARENT }, Stroke::new(1.0, CARD_EDGE), StrokeKind::Inside);
    ui.painter().text(pos2(r.left() + 13.0, r.top() + 19.5), Align2::LEFT_CENTER, title, FontId::new(13.0, crate::render::bold_family()), TEXT);
    ui.painter().text(pos2(r.left() + 13.0, r.top() + 39.5), Align2::LEFT_CENTER, sub, FontId::proportional(12.0), MUTED);
    ui.painter().text(pos2(r.right() - 20.0, r.center().y), Align2::CENTER_CENTER, '\u{e04d}'.to_string(), FontId::new(12.0, family("lucide-light")), MUTED);
    resp
}

/// An accent button the width of the panel, 32 high: its glyph and label centred, white.
pub fn accent(ui: &mut Ui, id: impl std::hash::Hash, glyph: Option<(char, &str)>, label: &str) -> Response {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    let resp = ui.interact(r, Id::new(("page-tabs-accent", id)), Sense::click());
    let fill = if resp.hovered() { fullapp_ui::control::ACCENT_HOVER } else { crate::studio::ACCENT };
    ui.painter().rect_filled(r, 8, fill);
    let font = FontId::proportional(13.5);
    let w = ui.painter().layout_no_wrap(label.to_string(), font.clone(), Color32::WHITE).size().x;
    let icon_w = if glyph.is_some() { 20.0 } else { 0.0 };
    let left = r.center().x - (w + icon_w) / 2.0;
    if let Some((g, fam)) = glyph {
        ui.painter().text(pos2(left + 6.0, r.center().y), Align2::CENTER_CENTER, g.to_string(), FontId::new(14.0, family(fam)), Color32::WHITE);
    }
    ui.painter().text(pos2(left + icon_w, r.center().y), Align2::LEFT_CENTER, label, font, Color32::WHITE);
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp
}

/// « ⚠ Animations not allowed for Scaffold »: the orange banner of a page's (or component's) Animations tab.
pub fn banner(ui: &mut Ui, text: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
    ui.painter().rect(r, 8, WARN_FILL, Stroke::new(1.0, WARN_EDGE), StrokeKind::Inside);
    ui.painter().text(pos2(r.left() + 20.0, r.center().y), Align2::CENTER_CENTER, crate::studio::LUCIDE_TRIANGLE_ALERT.to_string(), FontId::new(15.0, family("lucide-light")), WARN);
    ui.painter().text(pos2(r.left() + 39.0, r.center().y), Align2::LEFT_CENTER, text, FontId::proportional(13.0), TEXT);
}

/// A 32-high button `width` wide: the accent's (Confirm) or outlined (Cancel), its label centred.
pub fn button(ui: &mut Ui, id: impl std::hash::Hash, label: &str, primary: bool, width: f32) -> Response {
    let (r, _) = ui.allocate_exact_size(vec2(width, 32.0), Sense::hover());
    let resp = ui.interact(r, Id::new(("page-tabs-button", id)), Sense::click());
    if primary {
        ui.painter().rect_filled(r, 8, if resp.hovered() { fullapp_ui::control::ACCENT_HOVER } else { crate::studio::ACCENT });
    } else {
        ui.painter().rect(r, 8, if resp.hovered() { CARD_HOVER } else { Color32::TRANSPARENT }, Stroke::new(1.0, CARD_EDGE), StrokeKind::Inside);
    }
    ui.painter().text(r.center(), Align2::CENTER_CENTER, label, FontId::proportional(13.5), if primary { Color32::WHITE } else { TEXT });
    resp
}

#[cfg(test)]
mod tests {
    const PROJECT: &str = r#""panel": "explorer", "project": {"pages": ["SecondPage"], "page_title": "Page Title", "folders": [{"name": "pages", "pages": ["HomePage"], "open": false}], "open": "SecondPage"}"#;

    fn play(tab: &str, steps: &str) -> (Box<dyn crate::studio::window::Window>, Vec<String>) {
        let json = format!(r#"{{"capture": "x/page-tabs-test", "select": "page", "tab": "{tab}", {PROJECT}, "steps": {steps}}}"#);
        let (app, shown) = crate::gate::settings_parity::play_json(&json);
        (app, shown.into_iter().map(|(_, t)| t).collect())
    }

    /// Confirm with a field not set: the original's toast, nothing saved.
    #[test]
    fn confirm_with_an_empty_field_says_it_is_not_properly_set() {
        let (app, shown) = play("State Management", r#"[{"click": "Add Field"}, {"click": "Confirm"}]"#);
        assert!(shown.iter().any(|t| t == "Current state variable fields not properly set."), "{shown:?}");
        assert!(app.project.pages.iter().all(|p| p.state.is_empty()));
    }

    /// Add Query opens the window with its type box closed; a click lists the five types of a project without SQLite.
    #[test]
    fn the_backend_query_window_lists_its_types_on_a_click() {
        let (_, shown) = play("Backend Query", r#"[{"click": "Add Query"}]"#);
        assert!(shown.iter().any(|t| t == "Backend Query") && !shown.iter().any(|t| t == "Query Collection"), "{shown:?}");
        let (_, shown) = play("Backend Query", r#"[{"click": "Add Query"}, {"click_at": [1145, 352]}]"#);
        for t in ["Query Collection", "Document from Reference", "API Call", "Algolia Search", "Custom Class Query"] { assert!(shown.iter().any(|s| s == t), "{t}: {shown:?}"); }
        assert!(!shown.iter().any(|s| s == "SQLite Query"));
    }

    /// Action Blocks › Scope: App Level ✓ and Page Level; Page Level picked.
    #[test]
    fn the_scope_lists_app_and_page_level() {
        let (_, shown) = play("Actions", r#"[{"click": "Action Blocks"}, {"click": "App Level"}]"#);
        assert!(shown.iter().any(|t| t == "Page Level"), "{shown:?}");
        let (_, shown) = play("Actions", r#"[{"click": "Action Blocks"}, {"click": "App Level"}, {"click": "Page Level"}]"#);
        assert!(shown.iter().any(|t| t == "Page Level") && !shown.iter().any(|t| t == "App Level"), "{shown:?}");
    }

    #[test]
    fn a_page_has_no_animations() {
        let (_, shown) = play("Animations", "[]");
        assert!(shown.iter().any(|t| t == "Animations not allowed for Scaffold"), "{shown:?}");
    }
}
