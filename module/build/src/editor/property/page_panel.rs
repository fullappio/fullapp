//! The properties panel of a page (its Scaffold selected in the Widget Tree), as FlutterFlow Studio 7.2.44 draws it
//! (evidence/parite/proprietes/flutterflow/01-page): the Page Parameters / Route Settings / Page Imports cards above
//! the panel, each unfolding in place; the head (« Scaffold » and its ID, the page's name with its checks, Duplicate,
//! Delete and its dialog, the description); and the properties: Visibility (Opacity), Page (Scaffold) Properties,
//! Nav Bar Item Properties and Additional Flutter Properties, with the search that keeps the rows it finds.
use crate::studio::{Editing, FlowApp};
use fullapp_ui::control::{glyph, regular, text, FIELD_BORDER, MENU_HIGHLIGHT as HOVER, MUTED, TEXT as BRIGHT};
use crate::core::model::*;
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Rect, Response, Sense, Stroke, StrokeKind, Ui};
use crate::editor::Editor;

/// The cards' fill above the panel and the dark fill of its buttons and fields (sampled on 102-page-parameters).
pub const HEAD_FILL: Color32 = Color32::from_rgb(0x23, 0x28, 0x2E);
pub const DARK: Color32 = Color32::from_rgb(0x15, 0x18, 0x1B);
pub const CARD_EDGE: Color32 = Color32::from_rgb(0x2D, 0x33, 0x3A);
pub const RULE: Color32 = Color32::from_rgb(0x1A, 0x1D, 0x22);
/// A focused field's edge in the panel.
pub const FOCUS_EDGE: Color32 = Color32::from_rgb(0x5F, 0x54, 0xF0);
pub const RED: Color32 = Color32::from_rgb(0xE0, 0x4F, 0x3F);
pub const ORANGE: Color32 = Color32::from_rgb(0xEC, 0x8E, 0x2C);
/// The text found by the search (96-recherche-color: « Color » in orange).
pub const FOUND: Color32 = Color32::from_rgb(0xEE, 0x8B, 0x60);
pub const VARIABLE: Color32 = Color32::from_rgb(221, 151, 109);
pub const ACCENT: Color32 = Color32::from_rgb(0x4B, 0x39, 0xEF);
/// Row labels (13, muted) and the panel's own text.
pub const LABEL: f32 = 13.0;

fn bold(size: f32) -> FontId { FontId::new(size, crate::render::bold_family()) }
fn light(size: f32) -> FontId { FontId::new(size, egui::FontFamily::Name("lucide-light".into())) }
fn ff_icon(size: f32) -> FontId { FontId::new(size, egui::FontFamily::Name("flutterflow-icons".into())) }
fn mono(size: f32) -> FontId { FontId::monospace(size) }

const PENCIL: char = '\u{e1f9}';
const MINUS: char = '\u{e11c}';
const PLUS: char = '\u{e13d}';
const TRASH: char = '\u{e18e}';
const CHEVRON_DOWN: char = '\u{e06d}';
const CHEVRON_UP: char = '\u{e070}';
const COPY: char = '\u{e09e}';
pub(crate) const COPY_PLUS: char = '\u{e3fd}';
const X: char = '\u{e1b2}';
const MAXIMIZE: char = '\u{e113}';
const CHECK: char = '\u{e06c}';

// ---------------------------------------------------------------- shared bits

/// The panel's tooltip (13, white, wrapped at 280, 6 round) placed by `align` at `at`, kept inside the window.
fn tip_box(ctx: &egui::Context, at: egui::Pos2, align: Align2, id: impl std::hash::Hash, s: &str) {
    let mut job = egui::text::LayoutJob::simple(s.to_string(), regular(13.0), BRIGHT, 280.0);
    for sec in &mut job.sections { sec.format.line_height = Some(16.0); }
    let galley = ctx.fonts_mut(|f| f.layout_job(job));
    let size = vec2(galley.size().x + 16.0, galley.size().y + 8.0);
    let rect = align.anchor_size(at, size);
    let screen = ctx.content_rect();
    let rect = rect.translate(vec2((screen.right() - 11.0 - rect.right()).min(0.0) + (screen.left() + 4.0 - rect.left()).max(0.0), 0.0));
    let rect = Rect::from_min_size(rect.min.round(), rect.size());
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::new(("page_tip", id))));
    painter.rect(rect, 6, crate::editor::left::CARD_FILL, Stroke::new(1.0, Color32::from_rgb(0x28, 0x2C, 0x32)), StrokeKind::Inside);
    painter.galley(rect.min + vec2(8.0, 4.0), galley, BRIGHT);
}

/// A tooltip under `anchor`, centred on `center_x` (the original centres some under their row, not their icon).
fn tip_under_at(ui: &Ui, anchor: Rect, center_x: f32, id: impl std::hash::Hash, s: &str) {
    tip_box(ui.ctx(), pos2(center_x, anchor.bottom() + 6.0), Align2::CENTER_TOP, id, s);
}

/// A tooltip under `anchor`, centred on it.
fn tip_under(ui: &Ui, anchor: Rect, id: impl std::hash::Hash, s: &str) { tip_under_at(ui, anchor, anchor.center().x, id, s); }

/// A tooltip above a label, centred on it (33-hover-safe-area, 36…39-hover-*).
fn tip_above(ui: &Ui, anchor: Rect, id: impl std::hash::Hash, s: &str) {
    tip_box(ui.ctx(), pos2(anchor.center().x, anchor.top() - 9.0), Align2::CENTER_BOTTOM, id, s);
}

/// Shown once the pointer has rested on `response`.
fn rested(ui: &Ui, response: &Response) -> bool {
    if !response.hovered() { return false; }
    let still = ui.input(|i| i.pointer.time_since_last_movement());
    if still < 0.35 { ui.ctx().request_repaint_after(std::time::Duration::from_millis(60)); return false; }
    true
}

/// A label, the part the search found in orange and bold (96-recherche-color).
fn label_text(ui: &Ui, pos: egui::Pos2, align: Align2, s: &str, q: &str, size: f32, color: Color32) -> Rect {
    let found = (!q.is_empty()).then(|| s.to_lowercase().find(&q.to_lowercase())).flatten();
    let Some(start) = found else { return text(ui, pos, align, s, regular(size), color) };
    let end = start + q.len();
    let mut job = egui::text::LayoutJob::default();
    for (part, font, c) in [(&s[..start], regular(size), color), (&s[start..end], bold(size), FOUND), (&s[end..], regular(size), color)] {
        if !part.is_empty() { job.append(part, 0.0, egui::TextFormat { font_id: font, color: c, ..Default::default() }); }
    }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let rect = align.anchor_size(pos, galley.size());
    ui.painter().galley(rect.min, galley, color);
    rect
}

/// Whether a row labelled `label` shows for the search `q`.
fn shows(q: &str, label: &str) -> bool { q.is_empty() || label.to_lowercase().contains(&q.to_lowercase()) }

/// A field with the panel's look (dark fill, 1-point edge, the accent while focused, red on an error) and a frameless
/// text edit inside; its response.
#[allow(clippy::too_many_arguments)]
fn field(ui: &mut Ui, rect: Rect, id: Id, value: &mut String, hint: &str, error: bool, font: FontId, pad: f32) -> Response {
    let focused = ui.memory(|m| m.has_focus(id));
    let edge = if error { RED } else if focused { FOCUS_EDGE } else { FIELD_BORDER };
    ui.painter().rect(rect, 8, DARK, Stroke::new(1.0, edge), StrokeKind::Inside);
    let inner = Rect::from_min_max(pos2(rect.left() + pad, rect.top() + 1.0), pos2(rect.right() - pad, rect.bottom() - 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.add_sized(inner.size(), egui::TextEdit::singleline(value).id(id).frame(false).font(font.clone()).text_color(BRIGHT)
        .hint_text(egui::RichText::new(hint).font(font).color(MUTED)).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center))
}

/// The 30 × 18 switch at the right of a row.
fn switch(ui: &mut Ui, right: f32, cy: f32, on: bool, id: Id) -> Response {
    let rect = Rect::from_min_size(pos2(right - 30.0, cy - 9.0), vec2(30.0, 18.0));
    let response = ui.interact(rect, id, Sense::click());
    fullapp_ui::control::switch_fit(ui, rect, on);
    response
}

/// A row of the panel 40 high: its label (wrapped on two lines when long), the switch at its right; the label's
/// tooltip above it once the pointer rests on it. Returns whether it was toggled.
fn switch_row(ui: &mut Ui, label: &str, on: &mut bool, tip_text: &str, q: &str) -> bool {
    let width = ui.available_width();
    let (row, _) = ui.allocate_exact_size(vec2(width, 40.0), Sense::hover());
    let room = width - 46.0;
    let galley = ui.fonts_mut(|f| f.layout(label.to_string(), regular(LABEL), MUTED, room));
    let label_rect = if galley.rows.len() > 1 || q.is_empty() {
        let r = Rect::from_min_size(pos2(row.left(), row.center().y - galley.size().y / 2.0), galley.size());
        if q.is_empty() { ui.painter().galley(r.min, galley, MUTED); r }
        else { label_text(ui, pos2(row.left(), row.center().y), Align2::LEFT_CENTER, label, q, LABEL, MUTED) }
    } else { label_text(ui, pos2(row.left(), row.center().y), Align2::LEFT_CENTER, label, q, LABEL, MUTED) };
    let lr = ui.interact(label_rect, ui.id().with(("switch-label", label)), Sense::click());
    if !tip_text.is_empty() && rested(ui, &lr) { tip_above(ui, label_rect, ("switch-tip", label), tip_text); }
    let sw = switch(ui, row.right(), row.center().y, *on, ui.id().with(("switch", label)));
    sw.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, *on, label));
    if sw.clicked() || lr.clicked() { *on = !*on; return true; }
    false
}

/// A label row (20 high), the label at the left; its rect.
fn label_row(ui: &mut Ui, label: &str, q: &str) -> Rect {
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::hover());
    label_text(ui, pos2(row.left(), row.center().y), Align2::LEFT_CENTER, label, q, LABEL, MUTED)
}

/// A filled dark button with a « + » before its label (« Add Parameter », « Add Import »).
fn add_button(ui: &mut Ui, rect: Rect, label: &str, id: Id, strong: bool) -> Response {
    let response = ui.interact(rect, id, Sense::click());
    ui.painter().rect_filled(rect, 8, if response.hovered() { Color32::from_rgb(0x1C, 0x1F, 0x24) } else { DARK });
    let font = if strong { bold(13.0) } else { regular(13.0) };
    let w = fullapp_ui::control::width(ui, label, font.clone()) + 22.0;
    let x = rect.center().x - w / 2.0;
    glyph(ui, pos2(x + 6.0, rect.center().y), PLUS, 14.0, BRIGHT);
    text(ui, pos2(x + 22.0, rect.center().y), Align2::LEFT_CENTER, label, font, BRIGHT);
    response
}

/// Discard (dark) and Save (accent) at the right of a row.
fn discard_save(ui: &mut Ui, right: f32, top: f32, id: Id, strong: bool) -> (bool, bool) {
    let font = if strong { bold(13.0) } else { regular(13.0) };
    let save = Rect::from_min_size(pos2(right - 70.0, top), vec2(70.0, 30.0));
    let discard = Rect::from_min_size(pos2(save.left() - 95.0, top), vec2(86.0, 30.0));
    let d = ui.interact(discard, id.with("discard"), Sense::click());
    let s = ui.interact(save, id.with("save"), Sense::click());
    ui.painter().rect_filled(discard, 8, if d.hovered() { Color32::from_rgb(0x1C, 0x1F, 0x24) } else { DARK });
    text(ui, discard.center(), Align2::CENTER_CENTER, "Discard", font.clone(), BRIGHT);
    ui.painter().rect_filled(save, 8, if s.hovered() { Color32::from_rgb(0x5C, 0x52, 0xE9) } else { ACCENT });
    text(ui, save.center(), Align2::CENTER_CENTER, "Save", font, Color32::WHITE);
    (d.clicked(), s.clicked())
}

/// A 16 × 16 checkbox and its label; whether it was clicked.
fn checkbox(ui: &mut Ui, left: f32, cy: f32, on: bool, label: &str, id: Id) -> (bool, f32) {
    let bx = Rect::from_min_size(pos2(left, cy - 8.0), vec2(16.0, 16.0));
    let label_rect = text(ui, pos2(bx.right() + 8.0, cy), Align2::LEFT_CENTER, label, regular(LABEL), MUTED);
    let response = ui.interact(bx.union(label_rect), id, Sense::click());
    if on {
        ui.painter().rect_filled(bx, 4, Color32::from_rgb(0x42, 0x36, 0xE6));
        glyph(ui, bx.center(), CHECK, 12.0, Color32::WHITE);
    } else {
        ui.painter().rect(bx, 4, Color32::TRANSPARENT, Stroke::new(1.0, Color32::from_rgb(0x4F, 0x54, 0x5B)), StrokeKind::Inside);
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, label));
    (response.clicked(), label_rect.right())
}

// ---------------------------------------------------------------- the cards above the panel

/// What the cards above the panel hold while they are open: which are, the parameters and imports being edited.
#[derive(Clone, Default)]
struct Cards {
    open: [bool; 3],
    /// The parameters being edited (None: none changed) and which of their cards are folded.
    params: Option<Vec<Variable>>,
    folded: Vec<bool>,
    /// The imports being added (None: none).
    imports: Option<Vec<String>>,
    focus_param: bool,
    focus_import: bool,
}

fn cards_id(page: u64) -> Id { Id::new(("page_cards", page)) }

/// Whether one of the cards above the panel is open (the head then shows « Maximize properties »).
pub fn any_card_open(ctx: &egui::Context, page: u64) -> bool {
    ctx.data(|d| d.get_temp::<Cards>(cards_id(page))).is_some_and(|c| c.open.iter().any(|o| *o))
}

/// The page's imports as the original lists them (114-page-imports): its own, then the packages it uses.
pub fn default_imports() -> Vec<String> {
    let n = &crate::export::codegen::Names::STANDARD;
    [n.theme_file, n.util_file, n.widgets_file].iter().map(|f| format!("import '{}';", n.support_import(f)))
        .chain(["import 'dart:ui';", "import 'package:flutter/material.dart';", "import 'package:google_fonts/google_fonts.dart';",
            "import 'package:provider/provider.dart';"].map(String::from)).collect()
}

/// An import line as the original checks it: « import '…'; » or « import "…"; » with an optional « as x ».
pub fn import_error(line: &str) -> Option<&'static str> {
    let s = line.trim();
    if s.is_empty() { return Some("Import statement cannot be empty"); }
    let Some(rest) = s.strip_prefix("import ") else { return Some("Invalid Dart import syntax") };
    let rest = rest.trim();
    let quote = rest.chars().next().filter(|c| *c == '\'' || *c == '"');
    let Some(q) = quote else { return Some("Invalid Dart import syntax") };
    let Some(end) = rest[1..].find(q) else { return Some("Invalid Dart import syntax") };
    let uri = &rest[1..1 + end];
    let tail = rest[2 + end..].trim();
    let tail_ok = tail == ";" || tail.strip_prefix("as ").and_then(|t| t.strip_suffix(';')).is_some_and(|a| {
        let a = a.trim(); !a.is_empty() && a.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    });
    if uri.is_empty() || !tail_ok { return Some("Invalid Dart import syntax"); }
    None
}

/// A route as the original keeps it: letters, digits, « _ » and « - » only (« second page! » → « secondpage »).
pub fn clean_route(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-' || *c == '/').collect()
}

/// The three cards above the panel: Page Parameters, Route Settings and Page Imports, each with its pencil that
/// unfolds it in place (« − » folds it back).
pub fn header_cards(editor: &mut Editor, ui: &mut Ui) {
    let Some(page) = editor.page().cloned() else { return };
    let id = cards_id(page.id);
    let mut cards: Cards = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    // « + Create New Page Parameter » of Set from Variable opens Page Parameters with a new one; « + Create New
    // Function », the custom code.
    if ui.ctx().data_mut(|d| d.remove_temp::<bool>(Id::new("variable_create_page_parameter"))).unwrap_or(false) {
        cards.open[0] = true;
        let mut params = cards.params.clone().unwrap_or_else(|| page.params.clone());
        params.push(new_parameter());
        cards.folded.resize(params.len() - 1, false);
        cards.folded.push(false);
        cards.params = Some(params);
        cards.focus_param = true;
    }
    if ui.ctx().data_mut(|d| d.remove_temp::<bool>(Id::new("variable_create_function"))).unwrap_or(false) {
        editor.left = crate::studio::LeftTab::CustomCode;
    }
    let right = ui.max_rect().right() - 6.0;
    let left = right - 288.0;
    let top = ui.cursor().top() - 1.0;
    let mut y = top;
    // The card is painted under its rows once their height is known.
    let bg = ui.painter().add(egui::Shape::Noop);
    for i in 0..3 {
        let row = Rect::from_min_max(pos2(left, y), pos2(right, y + 41.0));
        let title = ["Page Parameters", "Route Settings", "Page Imports"][i];
        let response = ui.interact(row, id.with(("row", i)), Sense::click());
        // A hovered row darkens (10-hover-route-settings: #1B1E22 across the card).
        if !cards.open[i] && ui.rect_contains_pointer(row) {
            let corners = if i == 0 { egui::CornerRadius { nw: 12, ne: 12, sw: 0, se: 0 } } else { egui::CornerRadius::ZERO };
            ui.painter().rect_filled(row, corners, Color32::from_rgb(0x1B, 0x1E, 0x22));
        }
        text(ui, pos2(row.left() + 12.0, row.center().y), Align2::LEFT_CENTER, title, bold(12.7), BRIGHT);
        let icon = Rect::from_center_size(pos2(row.right() - 20.0, row.center().y), vec2(22.0, 22.0));
        let icon_response = ui.interact(icon, id.with(("icon", i)), Sense::click());
        let open = cards.open[i];
        if open {
            glyph(ui, icon.center(), MINUS, 15.0, BRIGHT);
            if rested(ui, &icon_response) { tip_under(ui, icon, id.with(("tip", i)), "Minimize"); }
        } else {
            if i == 1 { text(ui, pos2(row.right() - 33.0, row.center().y), Align2::RIGHT_CENTER, &page.route, regular(12.0), MUTED); }
            let lit = response.hovered() || icon_response.hovered();
            ui.painter().text(icon.center(), Align2::CENTER_CENTER, PENCIL.to_string(), light(15.0), if lit { BRIGHT } else { MUTED });
            if rested(ui, &icon_response) { tip_under(ui, icon, id.with(("tip", i)), "Edit"); }
        }
        if icon_response.clicked() || (!open && response.clicked()) {
            cards.open[i] = !open;
            if cards.open[i] && i == 0 && page.params.is_empty() { cards.params = None; }
        }
        y = row.bottom();
        if cards.open[i] {
            let body_top = y;
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(left + 13.0, body_top), pos2(right - 12.0, body_top + 2000.0)))
                .layout(egui::Layout::top_down(egui::Align::Min)));
            child.spacing_mut().item_spacing = vec2(0.0, 0.0);
            match i {
                0 => parameters_body(editor, &mut child, &page, &mut cards),
                1 => route_body(editor, &mut child, &page),
                _ => imports_body(editor, &mut child, &page, &mut cards),
            }
            y = child.min_rect().bottom().max(body_top);
        }
    }
    let card = Rect::from_min_max(pos2(left, top), pos2(right, y + 1.0));
    ui.painter().set(bg, egui::Shape::rect_filled(card.with_max_y(y + 14.0), egui::CornerRadius { nw: 12, ne: 12, sw: 0, se: 0 }, HEAD_FILL));
    ui.allocate_rect(Rect::from_min_max(pos2(ui.max_rect().left(), top - 6.0), pos2(right, y + 1.0)), Sense::hover());
    ui.data_mut(|d| d.insert_temp(id, cards));
    // The panel's card covers the foot of this one.
    ui.add_space(-ui.spacing().item_spacing.y);
}

/// The card « Parameter N » of a parameter being edited: name, description, type, Is List and Required.
fn parameter_card(ui: &mut Ui, v: &mut Variable, n: usize, folded: &mut bool, focus: bool, id: Id, types: &[(String, VarType, &'static str)]) -> bool {
    let left = ui.max_rect().left();
    let width = ui.available_width();
    let top = ui.cursor().top();
    let head = Rect::from_min_size(pos2(left, top), vec2(width, 42.0));
    let mut remove = false;
    // Painted first so the fields draw over it.
    let bg = ui.painter().add(egui::Shape::Noop);
    let title = if v.name.trim().is_empty() { format!("Parameter {n}") } else { v.name.clone() };
    text(ui, pos2(head.left() + 13.0, head.center().y), Align2::LEFT_CENTER, &title, fullapp_ui::control::semibold(13.0), BRIGHT);
    let trash = Rect::from_center_size(pos2(head.right() - 46.0, head.center().y), vec2(24.0, 24.0));
    let tr = ui.interact(trash, id.with("trash"), Sense::click());
    if tr.hovered() { ui.painter().rect_filled(trash, 5, Color32::from_rgb(0x3A, 0x1F, 0x22)); }
    glyph(ui, trash.center(), TRASH, 14.0, if tr.hovered() { RED } else { MUTED });
    if rested(ui, &tr) { tip_under(ui, trash, id.with("trash-tip"), "Remove"); }
    if tr.clicked() { remove = true; }
    let chevron = Rect::from_center_size(pos2(head.right() - 20.0, head.center().y), vec2(22.0, 22.0));
    let cr = ui.interact(chevron, id.with("fold"), Sense::click());
    glyph(ui, chevron.center(), if *folded { CHEVRON_UP } else { CHEVRON_DOWN }, 14.0, if cr.hovered() { BRIGHT } else { MUTED });
    if cr.clicked() { *folded = !*folded; }
    let mut bottom = head.bottom();
    if !*folded {
        ui.painter().hline(head.x_range(), head.bottom(), Stroke::new(1.0, RULE));
        let x = left + 12.0;
        let w = width - 24.0;
        let mut y = head.bottom();
        text(ui, pos2(x, y + 21.0), Align2::LEFT_CENTER, "Parameter Name", regular(LABEL), MUTED);
        let name_id = id.with("name");
        let r = field(ui, Rect::from_min_size(pos2(x, y + 34.0), vec2(w, 31.0)), name_id, &mut v.name, "", false, regular(LABEL), 10.0);
        if focus { r.request_focus(); }
        y += 65.0;
        text(ui, pos2(x, y + 21.0), Align2::LEFT_CENTER, "Description", regular(LABEL), MUTED);
        field(ui, Rect::from_min_size(pos2(x, y + 34.0), vec2(w, 34.0)), id.with("description"), &mut v.description, "", false, regular(LABEL), 10.0);
        y += 68.0;
        text(ui, pos2(x, y + 21.0), Align2::LEFT_CENTER, "Type", regular(LABEL), MUTED);
        let select = Rect::from_min_size(pos2(x, y + 34.0), vec2(w, 31.0));
        type_select(ui, select, v, id.with("type"), types);
        y += 65.0;
        let (list_clicked, list_right) = checkbox(ui, x, y + 21.0, v.is_list, "Is List", id.with("list"));
        if list_clicked { v.is_list = !v.is_list; }
        let (req_clicked, _) = checkbox(ui, list_right + 14.0, y + 21.0, v.required, "Required", id.with("required"));
        if req_clicked { v.required = !v.required; }
        bottom = y + 57.0;
    }
    let card = Rect::from_min_max(pos2(left, top), pos2(left + width, bottom));
    ui.painter().set(bg, egui::Shape::Rect(egui::epaint::RectShape::new(card, 8, DARK, Stroke::new(1.0, CARD_EDGE), StrokeKind::Inside)));
    ui.allocate_rect(card, Sense::hover());
    remove
}

/// The page parameters' types in the original's order (105-parametre-type-liste), with their glyphs.
pub fn parameter_types(project: &Project) -> Vec<(String, VarType, &'static str)> {
    use VarType::*;
    let mut out: Vec<(std::string::String, VarType, &'static str)> = [
        ("Integer", Integer, "#"), ("Double", Double, "%"), ("String", String, "T"), ("ImagePath", ImagePath, "\u{e0f6}"),
        ("VideoPath", VideoPath, "\u{e1a5}"), ("AudioPath", AudioPath, "\u{e55a}"), ("Boolean", Boolean, "\u{e18b}"), ("Color", Color, "\u{e1dd}"),
        ("DocumentReference", DocumentReference, "\u{e0ad}"), ("Document", Document, "\u{e0ad}"), ("DateTime", DateTime, "\u{e087}"),
        ("JSON", Json, "{}"), ("TimestampRange", TimestampRange, "\u{e2bd}"), ("LatLng", LatLng, "\u{e111}"), ("GooglePlace", GooglePlace, "\u{e468}"),
        ("Enum", Enum, "{}"), ("Data Type", DataType, "{}"), ("Uploaded File (Bytes)", UploadedFile, "\u{e32a}"),
        ("Custom Class", CustomClass, "<>"), ("Custom Enum", CustomEnum, "<>"),
    ].into_iter().map(|(n, t, g): (&str, VarType, &'static str)| (n.to_string(), t, g)).collect();
    let _ = project;
    out.dedup_by(|a, b| a.0 == b.0);
    out
}

fn type_label(v: &Variable, types: &[(String, VarType, &'static str)]) -> Option<String> {
    types.iter().find(|(_, t, _)| *t == v.ty).map(|(n, _, _)| n.clone())
}

/// « Select » until a type is chosen (a parameter's type is only set once picked: `data_type` « unset »).
fn type_select(ui: &mut Ui, rect: Rect, v: &mut Variable, id: Id, types: &[(String, VarType, &'static str)]) {
    let response = ui.interact(rect, id, Sense::click());
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    if response.clicked() { open = !open; }
    let chosen = v.data_type != "__unset";
    ui.painter().rect(rect, 8, DARK, Stroke::new(1.0, if open { FOCUS_EDGE } else { FIELD_BORDER }), StrokeKind::Inside);
    let shown = if chosen { type_label(v, types).unwrap_or_else(|| v.ty.label().to_string()) } else { "Select".into() };
    text(ui, pos2(rect.left() + 10.0, rect.center().y), Align2::LEFT_CENTER, &shown, regular(LABEL), if chosen { BRIGHT } else { MUTED });
    glyph(ui, pos2(rect.right() - 14.0, rect.center().y), CHEVRON_DOWN, 13.0, MUTED);
    if open {
        let list = Rect::from_min_size(pos2(rect.left(), rect.bottom() + 6.0), vec2(rect.width(), 12.0 + 30.0 * types.len() as f32));
        let area = egui::Area::new(id.with("list")).order(egui::Order::Foreground).fixed_pos(list.min).show(ui.ctx(), |ui| {
            let (r, _) = ui.allocate_exact_size(list.size(), Sense::hover());
            ui.painter().rect(r, 8, DARK, Stroke::new(1.0, CARD_EDGE), StrokeKind::Inside);
            for (i, (name, ty, g)) in types.iter().enumerate() {
                let row = Rect::from_min_size(pos2(r.left() + 4.0, r.top() + 6.0 + 30.0 * i as f32), vec2(r.width() - 8.0, 30.0));
                let rr = ui.interact(row, id.with(("item", i)), Sense::click());
                if rr.hovered() { ui.painter().rect_filled(row, 5, HOVER); }
                let gc = pos2(row.left() + 20.0, row.center().y);
                if g.chars().count() == 1 && (*g as &str).chars().next().is_some_and(|c| c as u32 >= 0xe000) {
                    glyph(ui, gc, g.chars().next().unwrap_or(' '), 14.0, MUTED);
                } else {
                    text(ui, gc, Align2::CENTER_CENTER, g, regular(13.0), MUTED);
                }
                text(ui, pos2(row.left() + 38.0, row.center().y), Align2::LEFT_CENTER, name, regular(LABEL), BRIGHT);
                if rr.clicked() { v.ty = *ty; v.data_type.clear(); open = false; }
            }
        });
        let outside = ui.input(|i| i.pointer.any_pressed()) && !response.hovered()
            && !area.response.rect.contains(ui.input(|i| i.pointer.interact_pos().unwrap_or_default()));
        if outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) { open = false; }
    }
    ui.data_mut(|d| d.insert_temp(open_id, open));
}

/// A new page parameter: no name, its type to choose (`data_type` « __unset »), required.
fn new_parameter() -> Variable {
    Variable { name: String::new(), ty: VarType::String, is_list: false, default: String::new(), persisted: false,
        data_type: "__unset".into(), required: true, description: String::new(), action_args: vec![] }
}

/// Whether the parameters can be saved: each named as a Dart identifier, once, with a type.
pub fn parameters_valid(params: &[Variable]) -> bool {
    let mut seen = std::collections::HashSet::new();
    params.iter().all(|v| {
        let n = v.name.trim();
        !n.is_empty() && n.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && v.data_type != "__unset" && seen.insert(n.to_string())
    })
}

fn parameters_body(editor: &mut Editor, ui: &mut Ui, page: &Page, cards: &mut Cards) {
    let types = parameter_types(&editor.project);
    let id = cards_id(page.id).with("params");
    let mut params = cards.params.clone().unwrap_or_else(|| page.params.clone());
    cards.folded.resize(params.len(), false);
    if !params.is_empty() { ui.add_space(1.0); }
    let mut remove = None;
    for (i, v) in params.iter_mut().enumerate() {
        let focus = cards.focus_param && i + 1 == cards.folded.len();
        let mut folded = cards.folded[i];
        if parameter_card(ui, v, i + 1, &mut folded, focus, id.with(i), &types) { remove = Some(i); }
        cards.folded[i] = folded;
        ui.add_space(13.0);
    }
    cards.focus_param = false;
    if let Some(i) = remove { params.remove(i); cards.folded.remove(i); }
    let (button, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
    if add_button(ui, button, "Add Parameter", id.with("add"), true).clicked() {
        params.push(new_parameter());
        cards.folded.push(false);
        cards.focus_param = true;
    }
    let changed = params != page.params;
    if changed {
        ui.add_space(14.0);
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
        let (discard, save) = discard_save(ui, row.right() + 1.0, row.top(), id, true);
        if discard { params = page.params.clone(); cards.folded = vec![false; params.len()]; }
        if save {
            if parameters_valid(&params) {
                let saved: Vec<Variable> = params.iter().cloned().map(|mut v| { v.name = v.name.trim().to_string(); v }).collect();
                if let Some(pg) = editor.page_mut() { pg.params = saved.clone(); }
                params = saved;
            } else {
                fullapp_ui::control::show_toast_kind(ui.ctx(), "Current parameters are not properly set.", true);
            }
        }
    }
    ui.add_space(13.0);
    let current = editor.page().map(|p| p.params.clone()).unwrap_or_default();
    cards.params = (params != current).then_some(params);
}

fn route_body(editor: &mut Editor, ui: &mut Ui, page: &Page) {
    let left = ui.max_rect().left();
    let right = ui.max_rect().right();
    ui.add_space(1.0);
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 31.0), Sense::hover());
    text(ui, pos2(left - 1.0, row.center().y), Align2::LEFT_CENTER, "Route:", regular(LABEL), MUTED);
    text(ui, pos2(left + 45.0, row.center().y), Align2::LEFT_CENTER, "/", bold(14.0), MUTED);
    let id = Id::new(("page_route_field", page.id));
    let draft_id = id.with("draft");
    let current = page.route.trim_start_matches('/').to_string();
    let mut draft = ui.data(|d| d.get_temp::<(String, String)>(draft_id)).filter(|(s, _)| *s == current).map(|(_, d)| d).unwrap_or_else(|| current.clone());
    let rect = Rect::from_min_max(pos2(left + 61.0, row.top()), pos2(right + 1.0, row.bottom()));
    let focused = ui.memory(|m| m.has_focus(id));
    ui.painter().rect(rect, 8, DARK, Stroke::new(1.0, if focused { FOCUS_EDGE } else { DARK }), StrokeKind::Inside);
    let inner = rect.shrink2(vec2(10.0, 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let out = egui::TextEdit::singleline(&mut draft).id(id).frame(false).font(regular(LABEL)).text_color(BRIGHT)
        .margin(egui::Margin::ZERO).vertical_align(egui::Align::Center).desired_width(inner.width()).show(&mut child);
    // A click selects the whole route (111-route-focus).
    if out.response.gained_focus() {
        let mut state = out.state.clone();
        state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(draft.chars().count()))));
        state.store(ui.ctx(), id);
    }
    if out.response.changed() { draft = clean_route(&draft).trim_start_matches('/').to_string(); }
    let commit = out.response.lost_focus() || (out.response.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
    if commit && !draft.is_empty() && draft != current {
        let route = format!("/{draft}");
        let taken = editor.project.pages.iter().any(|p| p.id != page.id && p.route == route);
        if !taken { if let Some(pg) = editor.page_mut() { pg.route = route; } }
        let saved = editor.page().map(|p| p.route.trim_start_matches('/').to_string()).unwrap_or_default();
        ui.data_mut(|d| d.insert_temp(draft_id, (saved.clone(), saved)));
    } else if commit && draft.is_empty() {
        ui.data_mut(|d| d.remove::<(String, String)>(draft_id));
    } else {
        ui.data_mut(|d| d.insert_temp(draft_id, (current, draft)));
    }
    ui.add_space(12.0);
}

fn imports_body(editor: &mut Editor, ui: &mut Ui, page: &Page, cards: &mut Cards) {
    let left = ui.max_rect().left();
    let width = ui.available_width();
    let id = cards_id(page.id).with("imports");
    let lines: Vec<String> = default_imports().into_iter().chain(page.imports.iter().cloned()).collect();
    // 129–287 for the seven lines, 19 apart from 22 under its top (114-page-imports).
    ui.add_space(1.0);
    let height = 19.0 * lines.len() as f32 + 25.0;
    let (bx, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    ui.painter().rect(bx, 8, Color32::from_rgb(0x1B, 0x1F, 0x24), Stroke::new(1.0, Color32::from_rgb(0x2A, 0x2F, 0x36)), StrokeKind::Inside);
    let clip = ui.painter().with_clip_rect(bx.shrink2(vec2(1.0, 1.0)));
    for (i, line) in lines.iter().enumerate() {
        clip.text(pos2(bx.left() + 12.0, bx.top() + 22.5 + 19.0 * i as f32), Align2::LEFT_CENTER, line, mono(12.0), Color32::from_rgb(0xAE, 0xB4, 0xBA));
    }
    let mut imports = cards.imports.clone().unwrap_or_default();
    let mut remove = None;
    let mut any_error = false;
    for (i, line) in imports.iter_mut().enumerate() {
        ui.add_space(12.0);
        let (r, _) = ui.allocate_exact_size(vec2(width, 31.0), Sense::hover());
        let fid = id.with(("field", i));
        let touched_id = fid.with("touched");
        let touched = ui.data(|d| d.get_temp::<bool>(touched_id).unwrap_or(false));
        let error = touched.then(|| import_error(line)).flatten();
        any_error |= import_error(line).is_some();
        let response = field(ui, Rect::from_min_max(r.min, r.max), fid, line, "", error.is_some(), regular(LABEL), 10.0);
        // A new import's field waits for its click (115-ajout-import: no focus).
        if response.changed() { ui.data_mut(|d| d.insert_temp(touched_id, true)); }
        if !line.is_empty() {
            let x = Rect::from_center_size(pos2(r.right() - 17.0, r.center().y), vec2(20.0, 20.0));
            let xr = ui.interact(x, fid.with("x"), Sense::click());
            glyph(ui, x.center(), X, 13.0, if xr.hovered() { BRIGHT } else { MUTED });
            if xr.clicked() { remove = Some(i); }
        }
        if let Some(e) = error {
            let (er, _) = ui.allocate_exact_size(vec2(width, 27.0), Sense::hover());
            text(ui, pos2(left + 10.0, er.top() + 17.0), Align2::LEFT_CENTER, e, regular(12.0), RED);
        }
    }
    cards.focus_import = false;
    if let Some(i) = remove { imports.remove(i); }
    ui.add_space(12.0);
    let (button, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
    if add_button(ui, button, "Add Import", id.with("add"), false).clicked() {
        imports.push(String::new());
        cards.focus_import = true;
    }
    if !imports.is_empty() {
        ui.add_space(14.0);
        let (row, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
        let (discard, save) = discard_save(ui, row.right() + 1.0, row.top(), id, false);
        if discard { imports.clear(); }
        if save {
            if any_error {
                for i in 0..imports.len() { ui.data_mut(|d| d.insert_temp(id.with(("field", i)).with("touched"), true)); }
                fullapp_ui::control::show_toast_kind(ui.ctx(), "Please fix the invalid imports before saving.", true);
            } else {
                if let Some(pg) = editor.page_mut() { pg.imports.extend(imports.iter().map(|s| s.trim().to_string())); }
                imports.clear();
            }
        }
    }
    ui.add_space(16.0);
    cards.imports = (!imports.is_empty()).then_some(imports);
}

// ---------------------------------------------------------------- the head of the panel

/// The name a page's field keeps of what is typed: letters, digits and « _ » (« 1 page » → « 1page »).
pub fn clean_name(s: &str) -> String { s.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect() }

/// The original's check of a page name (122-…124-): empty, a digit first, a name another page or component has.
pub fn name_error(project: &Project, name: &str, page: u64) -> Option<String> {
    if name.is_empty() { return Some("Name cannot be empty".into()); }
    if name.starts_with(|c: char| c.is_ascii_digit()) { return Some("First character can't be number".into()); }
    let taken = project.pages.iter().any(|p| p.id != page && p.name.eq_ignore_ascii_case(name))
        || project.components.iter().any(|c| c.name.eq_ignore_ascii_case(name));
    if taken { return Some(format!("Name \"{name}\" already in use")); }
    crate::core::document_names::rename_error(project, name, Editing::Page(page))
}

/// « Scaffold » with its ID tooltip (and « Maximize properties » while a card above is open), the name with
/// Duplicate and Delete, the description. The title, the name's frame and the buttons are the panel's
/// (right::head_title, name_field, head_button).
pub fn head(editor: &mut Editor, ui: &mut Ui) {
    let Some(page) = editor.page().cloned() else { return };
    let ctx = ui.ctx().clone();
    let width = ui.available_width();
    let top = ui.cursor().top();
    let maximize = any_card_open(&ctx, page.id);
    let max_rect = Rect::from_center_size(pos2(ui.max_rect().right() - 7.0, top + 8.5), vec2(22.0, 22.0));
    let max_response = maximize.then(|| ui.interact(max_rect, Id::new(("page_maximize", page.id)), Sense::click()));
    let dim = max_response.as_ref().is_some_and(|r| r.hovered());
    // While « Maximize properties » is hovered the title dims (103-hover-agrandir-scaffold).
    let scope = ui.scope(|ui| {
        if dim { ui.multiply_opacity(0.55); }
        crate::editor::property::head_title(ui, crate::render::widget_icons::SCAFFOLD, "Scaffold", Some(&format!("Scaffold_{}", crate::export::project_yaml::key(page.id))));
    });
    let _ = scope;
    if let Some(r) = max_response {
        glyph(ui, max_rect.center(), MAXIMIZE, 14.0, if r.hovered() { BRIGHT } else { MUTED });
        if rested(ui, &r) { tip_under_at(ui, max_rect.translate(vec2(0.0, 4.0)), top.max(0.0) * 0.0 + ui.max_rect().center().x, ("page_maximize_tip", page.id), "Maximize properties"); }
        if r.clicked() {
            let id = cards_id(page.id);
            let mut cards: Cards = ui.data(|d| d.get_temp(id)).unwrap_or_default();
            cards.open = [false; 3];
            ui.data_mut(|d| d.insert_temp(id, cards));
        }
    }
    ui.add_space(1.0);
    // The name, Duplicate and Delete.
    let fid = Id::new(("document_name", true, page.id));
    let draft_id = fid.with("draft");
    let mut draft = ui.data(|d| d.get_temp::<(String, String)>(draft_id)).filter(|(s, _)| *s == page.name).map(|(_, d)| d).unwrap_or_else(|| page.name.clone());
    let mut name_rect = Rect::NOTHING;
    let mut focused = false;
    let mut response = None;
    let pages = editor.project.pages.len();
    let (mut duplicate, mut delete) = (false, false);
    fullapp_ui::control::horizontal(ui, 32.0, |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let w = (ui.available_width() - 2.0 * 38.0).max(80.0);
        let r = crate::editor::property::name_field(ui, w, |ui, w| ui.add(egui::TextEdit::singleline(&mut draft).id(fid).frame(false).desired_width(w)
            .hint_text(egui::RichText::new("Name your widget").color(MUTED))));
        name_rect = Rect::from_min_size(pos2(ui.max_rect().left(), ui.max_rect().top()), vec2(w, 32.0));
        focused = r.has_focus();
        response = Some(r);
        duplicate = crate::editor::property::head_button(ui, COPY_PLUS, "", "Duplicate this page.").clicked();
        delete = crate::editor::property::head_button(ui, TRASH, "", "Delete this page.").clicked();
    });
    let Some(response) = response else { return };
    if response.changed() { draft = clean_name(&draft); }
    let error = name_error(&editor.project, &draft, page.id).filter(|_| draft != page.name);
    // Focused, the accent edge; a name the original refuses, the red one and its message under it.
    if error.is_some() { ui.painter().rect_stroke(name_rect, 8, Stroke::new(1.0, RED), StrokeKind::Inside); }
    else if focused { ui.painter().rect_stroke(name_rect, 8, Stroke::new(1.0, FOCUS_EDGE), StrokeKind::Inside); }
    let commit = response.lost_focus() || (response.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
    if commit && error.is_none() && draft != page.name {
        if let Some(pg) = editor.page_mut() {
            if pg.route == route_for(&pg.name) { pg.route = route_for(&draft); }
            pg.name = draft.clone();
        }
        ui.data_mut(|d| d.insert_temp(draft_id, (draft.clone(), draft.clone())));
    } else {
        ui.data_mut(|d| d.insert_temp(draft_id, (page.name.clone(), draft.clone())));
    }
    if duplicate { editor.duplicate_page(page.id); }
    let dialog_id = Id::new(("page_delete_dialog", page.id));
    if delete { ui.data_mut(|d| d.insert_temp(dialog_id, true)); }
    if let Some(e) = &error {
        // 16 under the field, cut with « ... » at the field's width (123-nom-invalide: « First character can't be numb... »).
        let (er, _) = ui.allocate_exact_size(vec2(width, 23.0 - ui.spacing().item_spacing.y), Sense::hover());
        let mut shown = e.clone();
        let room = name_rect.width() - 20.0;
        let font = regular(12.5);
        if fullapp_ui::control::width(ui, &shown, font.clone()) > room {
            while shown.chars().count() > 1 && fullapp_ui::control::width(ui, &format!("{shown}..."), font.clone()) > room { shown.pop(); }
            shown = format!("{shown}...");
        }
        text(ui, pos2(er.left() + 10.0, name_rect.bottom() + 16.0), Align2::LEFT_CENTER, &shown, font, RED);
    }
    ui.add_space(4.0);
    // The description.
    let (drow, _) = ui.allocate_exact_size(vec2(width, 32.0), Sense::hover());
    let mut description = page.description.clone();
    if field(ui, drow, Id::new(("page_description", page.id)), &mut description, "Describe your page here...", false, regular(LABEL), 10.0).changed() {
        if let Some(pg) = editor.page_mut() { pg.description = description; }
    }
    if ui.data(|d| d.get_temp::<bool>(dialog_id).unwrap_or(false)) {
        match delete_dialog(&ctx, &page.name, pages > 1) {
            Some(true) => { ui.data_mut(|d| d.remove::<bool>(dialog_id)); editor.delete_page(page.id); }
            Some(false) => ui.data_mut(|d| d.remove::<bool>(dialog_id)),
            None => {}
        }
    }
}

/// « Delete SecondPage? » with No and Yes (red) over the dimmed window (120-supprimer-page-dialogue). Some(answer)
/// once answered.
fn delete_dialog(ctx: &egui::Context, name: &str, allowed: bool) -> Option<bool> {
    let screen = ctx.content_rect();
    let mut answer = None;
    egui::Area::new(Id::new("page_delete_dim")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        let (r, response) = ui.allocate_exact_size(screen.size(), Sense::click());
        ui.painter().rect_filled(r, 0, Color32::from_black_alpha(156));
        if response.clicked() { answer = Some(false); }
    });
    // 400 × 120 in the window's middle, the title 23 in and 35 down, No and Yes 65 down at its right.
    let size = vec2(400.0, 120.0);
    let rect = Rect::from_center_size(screen.center(), size);
    egui::Area::new(Id::new("page_delete_dialog")).order(egui::Order::Tooltip).fixed_pos(rect.min).show(ctx, |ui| {
        let (r, _) = ui.allocate_exact_size(size, Sense::hover());
        ui.painter().rect(r, 12, fullapp_ui::control::PANEL, Stroke::new(1.0, Color32::from_rgb(0x23, 0x27, 0x2D)), StrokeKind::Inside);
        text(ui, pos2(r.left() + 23.0, r.top() + 35.0), Align2::LEFT_CENTER, &format!("Delete {name}?"), bold(14.0), BRIGHT);
        let no = Rect::from_min_size(pos2(r.left() + 262.0, r.top() + 65.0), vec2(55.0, 31.0));
        let yes = Rect::from_min_size(pos2(r.left() + 321.0, r.top() + 65.0), vec2(55.0, 31.0));
        let nr = ui.interact(no, Id::new("page_delete_no"), Sense::click());
        let yr = ui.interact(yes, Id::new("page_delete_yes"), Sense::click());
        ui.painter().rect(no, 6, if nr.hovered() { HOVER } else { DARK }, Stroke::new(1.0, Color32::from_rgb(0x23, 0x27, 0x2D)), StrokeKind::Inside);
        text(ui, no.center(), Align2::CENTER_CENTER, "No", regular(LABEL), BRIGHT);
        ui.painter().rect_filled(yes, 6, if yr.hovered() { Color32::from_rgb(0xC0, 0x3B, 0x2E) } else { Color32::from_rgb(0xD5, 0x4A, 0x36) });
        text(ui, yes.center(), Align2::CENTER_CENTER, "Yes", regular(LABEL), Color32::WHITE);
        if nr.clicked() { answer = Some(false); }
        if yr.clicked() { answer = Some(allowed); }
    });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { answer = Some(false); }
    answer
}

// ---------------------------------------------------------------- the properties

/// The rows of the page's properties, for the search (a section shows when its title or one of its rows matches).
const VISIBILITY_ROWS: &str = "Opacity\nAdd Animated Opacity";
const SCAFFOLD_ROWS: &str = "Background Color\nSafe Area\nHide Keyboard on Tap\nExclude Background Dismiss from Accessibility\nDisable Android Back Button\nDisable Resize To Avoid Bottom Inset";
const NAV_ROWS: &str = "Show on Nav Bar\nLabel\nNav Bar Icon\nIcon Size\nDifferent Active Icon\nActive Icon";

/// The tooltips of the page's switches (App strings; 33-…39-hover-*).
pub const TIP_SAFE_AREA: &str = "Whether to add indentation on the page to avoid intrusions on a screen. For example, it will indent by enough to avoid the status bar at the top of the screen, if it exists.";
pub const TIP_HIDE_KEYBOARD: &str = "If checked, tapping anywhere on the page will hide the keyboard.";
pub const TIP_EXCLUDE: &str = "Removes the invisible background tap area used to dismiss the keyboard from the accessibility tree. Enable this if VoiceOver or TalkBack announces a generic container or barrier around the page.";
pub const TIP_ANDROID_BACK: &str = "Disable Android Back Button on this page.";
pub const TIP_RESIZE: &str = "If checked, this helps to avoid the onscreen keyboard from changing the size of the Scaffold when it appears.";
pub const TIP_FLUTTER: &str = "Pass parameters to the underlying Flutter widget that are not available in this panel. Write them as named arguments on the highlighted lines, one per line, as \"name: value,\". The ... line stands for the properties FullApp already sets on the widget.\n\nAdditional Flutter properties are applied in generated code and Test Mode, but are not shown on the canvas.";

/// Whether a section titled `title` with `rows` shows for the search `q`, and the query its rows filter on (none when
/// the title matched).
fn section_query(q: &str, title: &str, rows: &str) -> Option<String> {
    if q.is_empty() || shows(q, title) { return Some(String::new()); }
    rows.lines().any(|r| shows(q, r)).then(|| q.to_string())
}

pub fn props(app: &mut FlowApp, ui: &mut Ui) {
    let q = app.prop_query.trim().to_string();
    let choices = crate::editor::property::inspector::scoped_choices(app);
    // Visibility.
    if let Some(rq) = section_query(&q, "Visibility", VISIBILITY_ROWS) {
        let _ = rq;
        crate::editor::property::section(ui, &q, "Visibility", "opacity add animated opacity", |ui| visibility(app, ui, &choices));
        visibility_summary(app, ui);
    }
    if let Some(rq) = section_query(&q, "Page (Scaffold) Properties", SCAFFOLD_ROWS) {
        crate::editor::property::section(ui, &q, "Page (Scaffold) Properties", &SCAFFOLD_ROWS.replace('\n', " "), |ui| scaffold(app, ui, &rq, &choices));
    }
    if let Some(rq) = section_query(&q, "Nav Bar Item Properties", NAV_ROWS) {
        crate::editor::property::section(ui, &q, "Nav Bar Item Properties", &NAV_ROWS.replace('\n', " "), |ui| nav_bar(app, ui, &rq));
    }
    if q.is_empty() || shows(&q, "Additional Flutter Properties") {
        crate::editor::property::section(ui, &q, "Additional Flutter Properties", "", |ui| additional_flutter(app, ui));
    }
    // The panel scrolls on past its last section (50-icone-actif-different-bas: 260 under it).
    ui.add_space(300.0);
    fullapp_ui::control::toasts(ui.ctx());
}

/// Folded, Visibility shows the opacity at the right of its title (98-visibility-repliee: an orange square, « 100% »).
fn visibility_summary(editor: &mut Editor, ui: &mut Ui) {
    let open_id = ui.make_persistent_id(("sec", "Visibility"));
    let open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(true);
    if open || !editor.prop_query.is_empty() { return; }
    let Some((head, _)) = ui.data(|d| d.get_temp::<(Rect, f32)>(Id::new("section_head"))) else { return };
    let Some(pg) = editor.page() else { return };
    let chip = Rect::from_min_max(pos2(head.left() + 91.0, head.center().y - 15.5), pos2(head.right() - 22.0, head.center().y + 15.5));
    ui.painter().rect(chip, 8, Color32::TRANSPARENT, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
    let sw = Rect::from_center_size(pos2(chip.left() + 16.0, chip.center().y), vec2(15.0, 15.0));
    ui.painter().rect_filled(sw, 4, Color32::from_rgb(0xE0, 0x8C, 0x5F));
    let value = if pg.opacity.value.variable.is_some() { "Custom".to_string() } else {
        format!("{}%", (pg.opacity.value.value.parse::<f64>().unwrap_or(1.0) * 100.0).round() as i64)
    };
    text(ui, pos2(chip.left() + 32.0, chip.center().y), Align2::LEFT_CENTER, &value, regular(LABEL), BRIGHT);
    glyph(ui, pos2(chip.right() - 15.0, chip.center().y), CHEVRON_DOWN, 12.0, MUTED);
    if ui.interact(chip, Id::new(("visibility_summary", pg.id)), Sense::click()).clicked() {
        ui.data_mut(|d| d.insert_temp(open_id, true));
    }
}

/// The orange « Set from Variable » glyph at `center`; its response.
fn variable_glyph(ui: &mut Ui, center: egui::Pos2, id: Id) -> Response {
    let rect = Rect::from_center_size(center, vec2(18.0, 18.0));
    let response = ui.interact(rect, id, Sense::click());
    ui.painter().text(center, Align2::CENTER_CENTER, "\u{e986}", ff_icon(14.0), VARIABLE);
    response
}

/// « Set from Variable » beside the panel for `key` (77-opacite-set-from-variable: its top 42 above the glyph, 6 left
/// of the panel). Returns the binding chosen.
pub(crate) fn variable_popup(ui: &mut Ui, opener: &Response, anchor: egui::Pos2, popup: Id, expected: VarType, key: &str,
    bindings: &mut crate::core::bindings::Bindings, choices: &[crate::core::bindings::Choice]) {
    let mut open = ui.data(|d| d.get_temp::<bool>(popup).unwrap_or(false));
    if opener.clicked() {
        open = !open;
        if open { ui.data_mut(|d| d.insert_temp(popup.with("focus"), 3u8)); }
    }
    if !open { return; }
    // The search takes the focus as the menu opens (77-opacite-set-from-variable: its accent edge), a few frames long
    // so the click that opened it does not take it back.
    let frames: u8 = ui.data(|d| d.get_temp(popup.with("focus")).unwrap_or(0));
    if frames > 0 {
        ui.ctx().data_mut(|d| d.insert_temp(Id::new("variable_search_autofocus"), true));
        ui.data_mut(|d| d.insert_temp(popup.with("focus"), frames - 1));
    }
    let panel_left = ui.clip_rect().left() - 12.0;
    let size = vec2(308.0, 478.0);
    let screen = ui.ctx().content_rect();
    let top = (anchor.y - 50.0).min(screen.bottom() - size.y - 8.0).max(screen.top() + 8.0);
    let at = pos2(panel_left + 3.0 - size.x, top);
    let before = bindings.get(key).cloned();
    let area = egui::Area::new(popup.with("area")).order(egui::Order::Foreground).fixed_pos(at).show(ui.ctx(), |ui| {
        egui::Frame::new().fill(fullapp_ui::control::PANEL).stroke(Stroke::new(1.0, CARD_EDGE)).corner_radius(10).inner_margin(egui::Margin { left: 11, right: 11, top: 7, bottom: 8 }).show(ui, |ui| {
            ui.set_width(size.x - 22.0);
            ui.set_height(size.y - 18.0);
            crate::editor::data::variable_sources::picker(ui, expected, key, bindings, choices, "Set from Variable");
        });
    });
    let closed = ui.ctx().data(|d| d.get_temp::<bool>(Id::new("variable_popup_closed"))).unwrap_or(false);
    let pressed_outside = ui.input(|i| i.pointer.any_pressed()) && !opener.hovered()
        && !area.response.rect.contains(ui.input(|i| i.pointer.interact_pos().unwrap_or_default()));
    if pressed_outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) || bindings.get(key) != before.as_ref() || closed { open = false; }
    ui.data_mut(|d| d.insert_temp(popup, open));
}

fn visibility(editor: &mut Editor, ui: &mut Ui, choices: &[crate::core::bindings::Choice]) {
    let Some(mut opacity) = editor.page().map(|p| p.opacity.clone()) else { return };
    // The row's look is the widgets' (crate::editor::property::opacity); its menu is page_panel::opacity_variable.
    crate::editor::property::opacity::ui(ui, &mut opacity, choices);
    if let Some(pg) = editor.page_mut() { if pg.opacity != opacity { pg.opacity = opacity; } }
}

/// The Opacity's « Set from Variable » (Type: Double), opened from its label or its glyph (77-opacite-set-from-variable).
pub(crate) fn opacity_variable(ui: &mut Ui, opener: &Response, anchor: egui::Pos2, opacity: &mut crate::editor::property::opacity::Opacity, choices: &[crate::core::bindings::Choice]) {
    let mut bindings = crate::core::bindings::Bindings::new();
    if let Some(b) = &opacity.value.variable { bindings.insert("opacity".into(), (**b).clone()); }
    let popup = ui.make_persistent_id("opacity_variable_popup");
    variable_popup(ui, opener, anchor, popup, VarType::Double, "opacity", &mut bindings, choices);
    let bound = bindings.get("opacity").cloned().map(Box::new);
    if bound != opacity.value.variable { opacity.value.variable = bound; }
}

/// A colour row's adapter: the page's colour as a settings value of the colour field (setting_control).
fn color_value(c: &ColorRef) -> String {
    match c {
        ColorRef::Theme(n) => n.clone(),
        ColorRef::Custom(v) => fullapp_ui::control::hex8(Color32::from_rgba_unmultiplied(v[0], v[1], v[2], v[3])),
        ColorRef::None => String::new(),
    }
}

fn color_ref(project: &Project, value: &str) -> ColorRef {
    let v = value.trim();
    if v.is_empty() { return ColorRef::None; }
    if project.theme.colors.iter().any(|c| c.name == v) { return ColorRef::Theme(v.to_string()); }
    fullapp_ui::control::parse_hex(v).map(|c| ColorRef::Custom(c.to_srgba_unmultiplied())).unwrap_or(ColorRef::None)
}

/// The colour field of a page (Background Color): the theme colour's name, a click on the swatch opens Theme /
/// Custom, a click on the name types a hex, × unsets it.
pub fn color_row(app: &mut FlowApp, ui: &mut Ui, rect: Rect, color: &mut ColorRef, key: &str) {
    let draft = crate::core::project_setting::draft::page_color(key);
    let mut settings = app.project.settings.clone();
    settings.insert(draft.name().to_string(), color_value(color));
    app.project.swap_settings(&mut settings);
    ui.data_mut(|d| d.insert_temp(Id::new("color_field_panel"), true));
    crate::setting::control::color_field_at(app, ui, &draft, rect, "", "Unset", true, ui.clip_rect().left() - 3.0);
    ui.data_mut(|d| d.remove::<bool>(Id::new("color_field_panel")));
    app.project.swap_settings(&mut settings);
    let value = settings.remove(draft.name()).unwrap_or_default();
    *color = color_ref(&app.project, &value);
}

fn scaffold(app: &mut FlowApp, ui: &mut Ui, q: &str, choices: &[crate::core::bindings::Choice]) {
    let Some(mut pg) = app.page().cloned() else { return };
    let before = pg.clone();
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.add_space(2.0);
    let width = ui.available_width();
    if shows(q, "Background Color") {
        let label = label_row(ui, "Background Color", q);
        let vg = variable_glyph(ui, pos2(label.right() + 12.0, label.center().y), Id::new(("page_background_var", pg.id)));
        variable_popup(ui, &vg, vg.rect.center(), Id::new(("page_background_popup", pg.id)), VarType::Color, "background", &mut pg.bindings, choices);
        ui.add_space(4.0);
        let (row, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
        if let Some(binding) = pg.bindings.get("background").cloned() {
            let chip = crate::core::bindings::chip(ui, "background", crate::core::bindings::type_glyph(binding.ty.unwrap_or(VarType::Color), false), &crate::core::bindings::describe(&binding), false);
            if chip.removed { pg.bindings.remove("background"); }
        } else {
            let rect = Rect::from_min_size(row.min, vec2(132.0, 30.0));
            let mut background = pg.background.clone();
            color_row(app, ui, rect, &mut background, "background");
            pg.background = background;
        }
    }
    if shows(q, "Safe Area") {
        ui.add_space(5.0);
        safe_area(ui, &mut pg, q);
    }
    if shows(q, "Hide Keyboard on Tap") { switch_row(ui, "Hide Keyboard on Tap", &mut pg.hide_keyboard_on_tap, TIP_HIDE_KEYBOARD, q); }
    // Only a page that hides the keyboard has a tap area to leave out (58-hide-keyboard-off).
    if pg.hide_keyboard_on_tap && shows(q, "Exclude Background Dismiss from Accessibility") {
        switch_row(ui, "Exclude Background Dismiss from Accessibility", &mut pg.exclude_background_dismiss_from_accessibility, TIP_EXCLUDE, q);
    }
    if shows(q, "Disable Android Back Button") { switch_row(ui, "Disable Android Back Button", &mut pg.disable_android_back_button, TIP_ANDROID_BACK, q); }
    if shows(q, "Disable Resize To Avoid Bottom Inset") { switch_row(ui, "Disable Resize To Avoid Bottom Inset", &mut pg.disable_resize_to_avoid_bottom_inset, TIP_RESIZE, q); }
    ui.add_space(6.0);
    if pg != before {
        let background = pg.background.clone();
        if let Some(p) = app.page_mut() {
            p.background = background;
            p.bindings = pg.bindings;
            p.safe_area = pg.safe_area;
            p.safe_area_edges = pg.safe_area_edges;
            p.hide_keyboard_on_tap = pg.hide_keyboard_on_tap;
            p.exclude_background_dismiss_from_accessibility = pg.exclude_background_dismiss_from_accessibility;
            p.disable_android_back_button = pg.disable_android_back_button;
            p.disable_resize_to_avoid_bottom_inset = pg.disable_resize_to_avoid_bottom_inset;
        }
    }
}

/// Safe Area: its label, [independent | uniform] and the switch; independent, the frame with its four edges.
fn safe_area(ui: &mut Ui, pg: &mut Page, q: &str) {
    let width = ui.available_width();
    let (row, _) = ui.allocate_exact_size(vec2(width, 40.0), Sense::hover());
    let label = label_text(ui, pos2(row.left(), row.center().y), Align2::LEFT_CENTER, "Safe Area", q, LABEL, MUTED);
    let lr = ui.interact(label, Id::new(("page_safe_label", pg.id)), Sense::click());
    if rested(ui, &lr) { tip_above(ui, label, "page-safe-tip", TIP_SAFE_AREA); }
    let mut on = pg.effective_safe_area_edges().any();
    let sw = switch(ui, row.right(), row.center().y, on, Id::new(("page_safe_switch", pg.id)));
    sw.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, "Safe Area"));
    if sw.clicked() || lr.clicked() { on = !on; pg.set_safe_area_enabled(on); }
    // [independent | uniform], 64 × 32, 8 left of the switch.
    let group = Rect::from_min_size(pos2(row.right() - 102.0, row.center().y - 16.0), vec2(64.0, 32.0));
    ui.painter().rect_filled(group, 8, HEAD_FILL);
    let independent = pg.safe_area_edges.is_some();
    for (i, (glyph_char, tip_text, mode)) in [(crate::studio::LUCIDE_SCAN, "Independent Safe Area", true), (crate::studio::LUCIDE_SQUARE, "Uniform Safe Area", false)].into_iter().enumerate() {
        let cell = Rect::from_min_size(pos2(group.left() + 2.0 + 30.0 * i as f32, group.top() + 2.0), vec2(30.0, 28.0));
        let r = ui.interact(cell, Id::new(("page_safe_mode", pg.id, i)), Sense::click());
        let selected = independent == mode;
        if selected { ui.painter().rect_filled(cell, 6, DARK); }
        ui.painter().text(cell.center(), Align2::CENTER_CENTER, glyph_char.to_string(), light(15.0), if selected || r.hovered() { BRIGHT } else { MUTED });
        if rested(ui, &r) { tip_under(ui, cell.with_max_y(group.bottom() + 5.0), ("page-safe-mode-tip", i), tip_text); }
        r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, selected, tip_text));
        if r.clicked() && !selected { pg.select_safe_area_mode(mode); }
    }
    let Some(edges) = pg.safe_area_edges.as_mut() else { return };
    ui.add_space(1.0);
    let (bx, _) = ui.allocate_exact_size(vec2(width, 106.0), Sense::hover());
    ui.painter().rect_stroke(bx, 8, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
    let cx = bx.center().x;
    let spots = [(0usize, pos2(cx, bx.top() + 22.0)), (1, pos2(bx.left() + 14.0, bx.top() + 53.0)), (2, pos2(bx.right() - 10.0, bx.top() + 53.0)), (3, pos2(cx, bx.top() + 84.0))];
    for (edge, c) in spots {
        let on = match edge { 0 => edges.top, 1 => edges.left, 2 => edges.right, _ => edges.bottom };
        let hit = Rect::from_center_size(c, vec2(22.0, 22.0));
        let r = ui.interact(hit, Id::new(("page_safe_edge", edge)), Sense::click());
        if r.hovered() { ui.painter().rect_filled(hit, 4, Color32::from_rgb(0x2E, 0x33, 0x3A)); }
        let color = if r.hovered() { Color32::from_rgb(0xC9, 0xCE, 0xD4) } else if on { Color32::from_rgb(0x4B, 0x39, 0xEF) } else { MUTED };
        edge_mark(ui, c, edge, color);
        if rested(ui, &r) {
            tip_box(ui.ctx(), pos2(cx, bx.center().y + 10.0), Align2::CENTER_CENTER, ("page-safe-edge-tip", edge),
                if on { "Safe area on for this edge" } else { "Safe area off for this edge" });
        }
        if r.clicked() {
            match edge { 0 => edges.top = !on, 1 => edges.left = !on, 2 => edges.right = !on, _ => edges.bottom = !on }
        }
    }
    ui.add_space(5.0);
}

/// An edge's mark in the Safe Area frame: a long line on the edge's side and a short one inside it.
fn edge_mark(ui: &Ui, c: egui::Pos2, edge: usize, color: Color32) {
    let p = ui.painter();
    let s = Stroke::new(1.3, color);
    match edge {
        0 => { p.line_segment([pos2(c.x - 5.5, c.y - 2.0), pos2(c.x + 5.5, c.y - 2.0)], s); p.line_segment([pos2(c.x - 3.5, c.y + 1.0), pos2(c.x + 3.5, c.y + 1.0)], s); }
        3 => { p.line_segment([pos2(c.x - 3.5, c.y - 1.0), pos2(c.x + 3.5, c.y - 1.0)], s); p.line_segment([pos2(c.x - 5.5, c.y + 2.0), pos2(c.x + 5.5, c.y + 2.0)], s); }
        1 => { p.line_segment([pos2(c.x - 2.0, c.y - 5.5), pos2(c.x - 2.0, c.y + 5.5)], s); p.line_segment([pos2(c.x + 1.0, c.y - 3.5), pos2(c.x + 1.0, c.y + 3.5)], s); }
        _ => { p.line_segment([pos2(c.x - 1.0, c.y - 3.5), pos2(c.x - 1.0, c.y + 3.5)], s); p.line_segment([pos2(c.x + 2.0, c.y - 5.5), pos2(c.x + 2.0, c.y + 5.5)], s); }
    }
}

/// A head inside a section (« Nav Bar Icon », « Active Icon »): bold, its chevron; whether it is open.
fn sub_head(ui: &mut Ui, title: &str, info: &str, id: Id) -> bool {
    let (row, response) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
    let mut open = ui.data(|d| d.get_temp::<bool>(id).unwrap_or(true));
    let t = text(ui, pos2(row.left(), row.center().y), Align2::LEFT_CENTER, title, bold(13.0), Color32::from_rgb(0xC9, 0xCE, 0xD4));
    glyph(ui, pos2(row.right() - 8.0, row.center().y), if open { CHEVRON_DOWN } else { fullapp_ui::control::icon::CHEVRON_RIGHT }, 13.0, if response.hovered() { BRIGHT } else { MUTED });
    if response.hovered() && !info.is_empty() {
        let c = pos2(t.right() + 10.0, row.center().y);
        let r = fullapp_ui::control::info(ui, c, id.with("info"), info);
        let _ = r;
    }
    if response.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(id, open)); }
    if open { ui.add_space(1.0); }
    open
}

/// A number field 132 wide (Icon Size); the value typed once it is left.
fn size_field(ui: &mut Ui, id: Id, value: &mut Option<f32>, default: f32) {
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 31.0), Sense::hover());
    let rect = Rect::from_min_size(row.min, vec2(132.0, 31.0));
    let shown = format!("{:.1}", value.unwrap_or(default));
    let draft_id = id.with("draft");
    let mut draft = ui.data(|d| d.get_temp::<(String, String)>(draft_id)).filter(|(s, _)| *s == shown).map(|(_, d)| d).unwrap_or_else(|| shown.clone());
    let response = field(ui, rect, id, &mut draft, "", false, regular(LABEL), 10.0);
    if response.changed() { draft = crate::editor::property::number_text(&draft); }
    if response.lost_focus() {
        if let Ok(v) = draft.trim().parse::<f32>() { if v.is_finite() && v > 0.0 { *value = Some(v); } }
        ui.data_mut(|d| d.remove::<(String, String)>(draft_id));
    } else {
        ui.data_mut(|d| d.insert_temp(draft_id, (shown, draft)));
    }
}

fn nav_bar(editor: &mut Editor, ui: &mut Ui, q: &str) {
    let Some(mut pg) = editor.page().cloned() else { return };
    let before = pg.clone();
    let nav_on = editor.project.show_nav_bar;
    let custom = crate::editor::property::icon_picker::custom_icons(&editor.project);
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.add_space(-2.0);
    let width = ui.available_width();
    let mut on = pg.nav_item.is_some();
    if shows(q, "Show on Nav Bar") && switch_row(ui, "Show on Nav Bar", &mut on, "", q) {
        pg.nav_item = on.then(|| NavItem { label: "Home".into(), icon: "home_outlined".into() });
        if on && pg.nav_style.active_icon.is_empty() { pg.nav_style.active_icon = "home".into(); }
    }
    if let Some(item) = pg.nav_item.as_mut() {
        let style = &mut pg.nav_style;
        if !nav_on && q.is_empty() {
            // The bar is off in App Settings: the orange note (44-show-nav-bar-on), dark while hovered.
            ui.add_space(4.0);
            let (note, response) = ui.allocate_exact_size(vec2(width - 12.0, 48.0), Sense::hover());
            let hovered = response.hovered();
            ui.painter().rect(note, 8, if hovered { Color32::from_rgb(0x23, 0x27, 0x2D) } else { ORANGE },
                Stroke::new(1.0, if hovered { CARD_EDGE } else { Color32::from_rgb(0xC7, 0x74, 0x1F) }), StrokeKind::Inside);
            text(ui, note.center(), Align2::CENTER_CENTER, "Nav Bar is currently off in app settings.", fullapp_ui::control::semibold(12.3), Color32::WHITE);
        }
        if shows(q, "Label") {
            ui.add_space(8.0);
            label_row(ui, "Label", q);
            ui.add_space(4.0);
            let (row, _) = ui.allocate_exact_size(vec2(width, 31.0), Sense::hover());
            field(ui, row, Id::new(("page_nav_label", pg.id)), &mut item.label, "", false, regular(LABEL), 10.0);
        }
        if shows(q, "Nav Bar Icon") || shows(q, "Icon Size") || shows(q, "Different Active Icon") || shows(q, "Active Icon") {
            ui.add_space(5.0);
            if sub_head(ui, "Nav Bar Icon", "The icon shown for this page in the Nav Bar.", Id::new(("page_nav_icon_open", pg.id))) {
                ui.allocate_ui(vec2(132.0, 31.0), |ui| crate::editor::property::icon_picker::button(ui, ("navico", pg.id), &mut item.icon, &custom));
                ui.add_space(8.0);
                label_row(ui, "Icon Size", q);
                ui.add_space(4.0);
                size_field(ui, Id::new(("page_nav_icon_size", pg.id)), &mut style.icon_size, 24.0);
                ui.add_space(5.0);
                switch_row(ui, "Different Active Icon", &mut style.different_active_icon, "", q);
                if style.different_active_icon {
                    if style.active_icon.is_empty() { style.active_icon = "home".into(); }
                    if sub_head(ui, "Active Icon", "The icon shown for this page while it is the page shown.", Id::new(("page_nav_active_open", pg.id))) {
                        ui.allocate_ui(vec2(132.0, 31.0), |ui| crate::editor::property::icon_picker::button(ui, ("navactive", pg.id), &mut style.active_icon, &custom));
                        ui.add_space(8.0);
                        label_row(ui, "Icon Size", q);
                        ui.add_space(4.0);
                        size_field(ui, Id::new(("page_nav_active_size", pg.id)), &mut style.active_icon_size, 24.0);
                    }
                }
            }
        }
        ui.add_space(6.0);
    } else {
        ui.add_space(6.0);
    }
    if pg != before {
        if let Some(p) = editor.page_mut() { p.nav_item = pg.nav_item; p.nav_style = pg.nav_style; }
    }
}

/// Additional Flutter Properties: the Scaffold's code with the page's own arguments on the highlighted lines.
fn additional_flutter(editor: &mut Editor, ui: &mut Ui) {
    let Some(page_id) = editor.page().map(|p| p.id) else { return };
    let mut extra = editor.page().map(|p| p.extra_properties.clone()).unwrap_or_default();
    ui.spacing_mut().item_spacing.y = 0.0;
    let width = ui.available_width();
    let lines = extra.lines().count().max(1) + usize::from(extra.ends_with('\n'));
    // 03-flutter-additionnel-ouvert: « Scaffold( » 14 under the box's top, « ... » 35, the highlighted lines (18 each)
    // from 41, « ) » 9 under them, the box 22 under that.
    let band_h = 18.0 * lines as f32;
    let (bx, _) = ui.allocate_exact_size(vec2(width, 63.0 + band_h), Sense::hover());
    ui.painter().rect(bx, 8, DARK, Stroke::new(1.0, Color32::from_rgb(0x23, 0x27, 0x2C)), StrokeKind::Inside);
    let code = Color32::from_rgb(0x4E, 0x9E, 0x7E);
    let gutter = bx.left() + 40.0;
    let band = Rect::from_min_size(pos2(gutter, bx.top() + 41.0), vec2(bx.right() - 1.0 - gutter, band_h));
    ui.painter().rect_filled(band, 0, Color32::from_rgb(0x1E, 0x22, 0x27));
    ui.painter().vline(gutter, (bx.top() + 23.0)..=band.bottom(), Stroke::new(1.0, Color32::from_rgb(0x3A, 0x3F, 0x46)));
    text(ui, pos2(gutter, bx.top() + 14.0), Align2::LEFT_CENTER, "Scaffold(", mono(12.0), code);
    text(ui, pos2(gutter + 15.0, bx.top() + 33.0), Align2::LEFT_CENTER, "...", mono(12.0), MUTED);
    for i in 0..lines { text(ui, pos2(bx.left() + 31.0, band.top() + 9.0 + 18.0 * i as f32), Align2::RIGHT_CENTER, &format!("{}", i + 1), mono(12.0), Color32::from_rgb(0xC9, 0xCE, 0xD4)); }
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(band.with_min_x(gutter + 6.0).with_min_y(band.top() + 1.0)).layout(egui::Layout::top_down(egui::Align::Min)));
    child.spacing_mut().item_spacing.y = 0.0;
    let mut job_font = mono(12.0);
    job_font.size = 12.0;
    let response = child.add(egui::TextEdit::multiline(&mut extra).id(Id::new(("page_extra_properties", page_id))).frame(false).font(job_font)
        .text_color(BRIGHT).margin(egui::Margin::ZERO).desired_width(band.width() - 10.0).desired_rows(lines));
    text(ui, pos2(gutter + 1.0, band.bottom() + 9.0), Align2::LEFT_CENTER, ")", mono(12.0), MUTED);
    let (note, _) = ui.allocate_exact_size(vec2(width, 48.0), Sense::hover());
    let note_color = Color32::from_rgb(0xB4, 0xBA, 0xC0);
    text(ui, pos2(note.left() + 1.0, note.top() + 21.0), Align2::LEFT_CENTER, "... stands for the properties set in FullApp.", regular(11.6), note_color);
    text(ui, pos2(note.left() + 1.0, note.top() + 37.0), Align2::LEFT_CENTER, "Add extra properties on the highlighted lines.", regular(11.6), note_color);
    ui.add_space(14.0);
    if response.changed() { if let Some(pg) = editor.page_mut() { pg.extra_properties = extra; } }
}

/// The page's extra Scaffold arguments as they go into its code: each non-empty line, ended by a comma.
pub fn extra_arguments(extra: &str) -> Vec<String> {
    extra.lines().map(str::trim).filter(|l| !l.is_empty()).map(|l| if l.ends_with(',') { l.to_string() } else { format!("{l},") }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_are_checked_as_the_original_checks_them() {
        assert_eq!(import_error(""), Some("Import statement cannot be empty"));
        assert_eq!(import_error("package:foo"), Some("Invalid Dart import syntax"));
        assert_eq!(import_error("import 'package:foo/foo.dart'"), Some("Invalid Dart import syntax"));
        assert_eq!(import_error("import 'package:foo/foo.dart';"), None);
        assert_eq!(import_error("import \"package:foo/foo.dart\" as foo;"), None);
        assert_eq!(default_imports().len(), 7);
    }

    #[test]
    fn routes_and_names_keep_what_the_original_keeps() {
        assert_eq!(clean_route("second page!"), "secondpage");
        assert_eq!(clean_name("1 page"), "1page");
        let mut project = Project::blank("mytesta");
        project.pages.push(Page::new("SecondPage"));
        let id = project.pages[1].id;
        assert_eq!(name_error(&project, "", id).as_deref(), Some("Name cannot be empty"));
        assert_eq!(name_error(&project, "1page", id).as_deref(), Some("First character can't be number"));
        assert_eq!(name_error(&project, "HomePage", id).as_deref(), Some("Name \"HomePage\" already in use"));
        assert_eq!(name_error(&project, "ThirdPage", id), None);
    }

    #[test]
    fn parameters_need_a_name_and_a_type() {
        let v = |name: &str, unset: bool| Variable { name: name.into(), ty: VarType::String, is_list: false, default: String::new(), persisted: false,
            data_type: if unset { "__unset".into() } else { String::new() }, required: true, description: String::new(), action_args: vec![] };
        assert!(!parameters_valid(&[v("", false)]));
        assert!(!parameters_valid(&[v("name", true)]));
        assert!(!parameters_valid(&[v("name", false), v("name", false)]));
        assert!(parameters_valid(&[v("name", false)]));
        assert_eq!(extra_arguments("extendBody: true\n\n  primary: false,"), vec!["extendBody: true,", "primary: false,"]);
    }

    /// The page SecondPage of a blank project, selected, then `steps` played (as golden/settings_parity/proprietes-01-page).
    fn play(steps: &str) -> (Box<dyn crate::studio::window::Window>, Vec<String>) {
        let json = format!(r#"{{"capture": "x/page-panel-test", "panel": "explorer", "select": "page", "project": {{"pages": ["SecondPage"], "page_title": "Page Title", "folders": [{{"name": "pages", "pages": ["HomePage"], "open": false}}], "open": "SecondPage"}}, "steps": {steps}}}"#);
        let (app, shown) = crate::gate::settings_parity::play_json(&json);
        (app, shown.into_iter().map(|(_, t)| t).collect())
    }
    fn page(app: &FlowApp) -> &Page { app.project.pages.iter().find(|p| p.name == "SecondPage" || p.name == "ThirdPage").unwrap() }

    #[test]
    fn the_route_keeps_letters_and_is_saved_on_enter() {
        let (app, _) = play(r#"[{"click_at": [1564, 106]}, {"click_at": [1500, 143]}, {"key": "Cmd+A"}, {"type": "second page!"}, {"key": "Enter"}]"#);
        assert_eq!(page(&app).route, "/secondpage");
        let saved: Project = serde_json::from_str(&serde_json::to_string(&app.project).unwrap()).unwrap();
        assert!(saved.pages.iter().any(|p| p.route == "/secondpage"));
        assert!(crate::export::codegen::page_file(&app.project, page(&app)).text.contains("routePath = '/secondpage'"));
    }

    #[test]
    fn a_name_is_checked_and_kept_only_when_valid() {
        let (app, shown) = play(r#"[{"click_at": [1480, 220]}, {"key": "Cmd+A"}, {"type": "1 page"}]"#);
        assert!(shown.iter().any(|t| t.starts_with("First character can't be")), "{shown:?}");
        assert_eq!(page(&app).name, "SecondPage");
        let (_, shown) = play(r#"[{"click_at": [1480, 220]}, {"key": "Cmd+A"}, {"key": "Backspace"}]"#);
        assert!(shown.iter().any(|t| t == "Name cannot be empty"), "{shown:?}");
        let (app, _) = play(r#"[{"click_at": [1480, 220]}, {"key": "Cmd+A"}, {"type": "ThirdPage"}, {"key": "Enter"}]"#);
        assert_eq!(page(&app).name, "ThirdPage");
        assert_eq!(page(&app).route, "/thirdPage");
    }

    #[test]
    fn parameters_are_saved_only_when_set() {
        let (app, _) = play(r#"[{"click_at": [1564, 65]}, {"click": "Add Parameter"}, {"click": "Save"}]"#);
        assert!(page(&app).params.is_empty());
        let (app, _) = play(r#"[{"click_at": [1564, 65]}, {"click": "Add Parameter"}, {"type": "count"}, {"click": "Select"}, {"click": "Integer"}, {"click": "Is List"}, {"click": "Save"}]"#);
        let p = &page(&app).params;
        assert_eq!(p.len(), 1);
        assert_eq!((p[0].name.as_str(), p[0].ty, p[0].is_list, p[0].required), ("count", VarType::Integer, true, true));
        let code = crate::export::codegen::page_file(&app.project, page(&app)).text;
        assert!(code.contains("final List<int>? count;"), "{code}");
    }

    #[test]
    fn imports_are_checked_then_saved_into_the_code() {
        let (app, shown) = play(r#"[{"click_at": [1564, 147]}, {"click": "Add Import"}, {"click": "Add Import", "dy": -43}, {"type": "package:foo"}, {"click": "Save"}]"#);
        assert!(shown.iter().any(|t| t == "Invalid Dart import syntax"), "{shown:?}");
        assert!(page(&app).imports.is_empty());
        let (app, _) = play(r#"[{"click_at": [1564, 147]}, {"click": "Add Import"}, {"click": "Add Import", "dy": -43}, {"type": "import 'package:collection/collection.dart';"}, {"click": "Save"}]"#);
        assert_eq!(page(&app).imports, vec!["import 'package:collection/collection.dart';".to_string()]);
        assert!(crate::export::codegen::page_file(&app.project, page(&app)).text.contains("import 'package:collection/collection.dart';"));
    }

    #[test]
    fn hide_keyboard_off_hides_exclude_and_switches_reach_the_code() {
        let (app, shown) = play(r#"[{"click_at": [1562, 680]}]"#);
        assert!(!page(&app).hide_keyboard_on_tap);
        assert!(!shown.iter().any(|t| t.starts_with("Exclude Background")), "{shown:?}");
        let (app, _) = play(r#"[{"click_at": [1562, 760]}]"#);
        assert!(page(&app).disable_android_back_button);
        assert!(crate::export::codegen::page_file(&app.project, page(&app)).text.contains("canPop: false"));
    }

    #[test]
    fn independent_safe_area_edges_toggle_one_by_one() {
        let (app, shown) = play(r#"[{"click_at": [1491, 640]}, {"click_at": [1440, 683]}]"#);
        assert_eq!(page(&app).safe_area_edges, Some(SafeAreaEdges { left: true, top: false, right: true, bottom: true }));
        let _ = shown;
        let (app, _) = play(r#"[{"click_at": [1491, 640]}, {"click_at": [1440, 683]}, {"click_at": [1522, 640]}]"#);
        assert_eq!(page(&app).safe_area_edges, None);
        assert!(page(&app).safe_area);
    }

    #[test]
    fn show_on_nav_bar_gives_the_originals_item_and_warns_while_the_bar_is_off() {
        let (app, shown) = play(r#"[{"click_at": [1562, 889]}]"#);
        let item = page(&app).nav_item.clone().unwrap();
        assert_eq!((item.label.as_str(), item.icon.as_str()), ("Home", "home_outlined"));
        assert!(shown.iter().any(|t| t == "Nav Bar is currently off in app settings."), "{shown:?}");
    }

    #[test]
    fn the_delete_dialog_deletes_on_yes_only() {
        let (app, shown) = play(r#"[{"click_at": [1561, 220]}]"#);
        assert!(shown.iter().any(|t| t == "Delete SecondPage?"), "{shown:?}");
        assert_eq!(app.project.pages.len(), 2);
        let (app, _) = play(r#"[{"click_at": [1561, 220]}, {"click": "No"}]"#);
        assert_eq!(app.project.pages.len(), 2);
        let (app, _) = play(r#"[{"click_at": [1561, 220]}, {"click": "Yes"}]"#);
        assert_eq!(app.project.pages.len(), 1);
    }

    #[test]
    fn opacity_and_the_scaffolds_own_arguments_reach_the_code() {
        let (mut app, _) = play(r#"[{"click_at": [1528, 448]}, {"key": "Cmd+A"}, {"type": "0.5"}, {"key": "Enter"}]"#);
        assert_eq!(page(&app).opacity.value.value.parse::<f64>().unwrap(), 0.5);
        let id = page(&app).id;
        app.project.setup().pages.iter_mut().find(|p| p.id == id).unwrap().extra_properties = "extendBody: true".into();
        let code = crate::export::codegen::page_file(&app.project, page(&app)).text;
        assert!(code.contains("Opacity(opacity: 0.5"), "{code}");
        assert!(code.contains("        extendBody: true,\n"), "{code}");
        let saved: Project = serde_json::from_str(&serde_json::to_string(&app.project).unwrap()).unwrap();
        assert_eq!(saved.pages.iter().find(|p| p.id == id).unwrap().extra_properties, "extendBody: true");
    }

    #[test]
    fn the_background_is_unset_by_its_cross() {
        let (app, shown) = play(r#"[{"click_at": [1418, 600]}]"#);
        assert_eq!(page(&app).background, ColorRef::None);
        assert!(shown.iter().any(|t| t == "Unset"), "{shown:?}");
    }

    #[test]
    fn the_search_keeps_the_rows_it_finds() {
        let (_, shown) = play(r#"[{"click": "Search properties..."}, {"type": "color"}, {"key": "Escape"}]"#);
        assert!(shown.iter().any(|t| t == "Page (Scaffold) Properties"));
        assert!(!shown.iter().any(|t| t == "Safe Area" || t == "Nav Bar Item Properties"), "{shown:?}");
        let (_, shown) = play(r#"[{"click": "Search properties..."}, {"type": "zzz"}]"#);
        assert!(!shown.iter().any(|t| t == "Visibility" || t.contains("Scaffold) Properties")), "{shown:?}");
    }
}
