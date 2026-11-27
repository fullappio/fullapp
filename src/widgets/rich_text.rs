//! RichText and its spans in the widget registry (PLAN_MIGRATION.md, phase 4, family 2): a RichText is made of
//! RichTextSpan children (FFRichTextClass / FFRichTextSpanClass), each with its own text, style and On Tap actions.
//! The RichText's code writes its spans (RichTextCodeGen.textWidgetCode 0x46e078, textSpanCodeBuild 0x46e2b4); a
//! span has no code of its own outside a RichText.
//!
//! The span is a child kind: its panel replaces the whole properties panel ("Back to RichText", its text, Text Style,
//! Testing), and the RichText's panel starts with the list of its spans ("Rich Text Content"), above Visibility.
//! Both need the editor (selection, insertion with undo): `spans_editor` and `span_panel`, called by right.rs.

use super::panel::{Cell, Editor, PanelCtx, Row, Section};
use super::text::{BOLD, COLOR, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, TEXT, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{from, PropSpec, PropType, WidgetSpec};
use crate::app::{ACCENT_HI, LUCIDE_TRASH, MUTED, TEXT as TEXT_COLOR};
use crate::codegen::{app_text_selection, focus_border_props, style, Gen};
use crate::dart::Call;
use crate::model::{Action, ColorRef, Kind, Node, WidgetProps, TextAlignment, Trigger, VarType};
use crate::right::{color_chip, color_field, dropdown, font_weight_label, lucide_text, number_box, row, section, seg_bar, style_combo, value_box};
use egui::{vec2, Color32, RichText, Ui};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::RichText,
    label: "RichText",
    new: new_rich_text_props,
    children: new_rich_text_children,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &["options", "color", "style"],
    description: "A text made of RichTextSpan children, each with its own style and On Tap actions, over the RichText's theme text style.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e9ae}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_rich_text_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // FFRichTextClass default proto (0xee9eb4): Body Medium; its spans come from default_children.
    *p.style_mut() = "Body Medium".into();
}

fn new_rich_text_children() -> Vec<crate::model::Node> {
    #[allow(unused_imports)]
    use crate::model::*;
    super::rich_text::DEFAULT_SPANS.iter().map(|(t, b, i, u)| super::rich_text::span(t, *b, *i, *u)).collect()
}

pub static SPAN: WidgetSpec = WidgetSpec {
    kind: Kind::RichTextSpan,
    label: "RichTextSpan",
    new: new_rich_text_span_props,
    children: Vec::new,
    dropped: |_| {},
    code: |_, _, _| super::Code::Line("const SizedBox(),".into()),
    rows: &[],
    title: None,
    packages: &[],
    // Its Text Style rows' font family, weight, line height, letter spacing and strikethrough (text_rows, read by
    // `span_style`); the span panel's Font Family, Font Weight, Styling, Line Height and Letter Spacing (24-richtext/08).
    stored: &["button"],
    description: "One span of a RichText (only as its child): a text with its theme text style, colour, size, bold, italic and underline; On Tap actions make it tappable.",
    props: &SPAN_PROPS,
    rules: super::no_rules,
    panel: &SPAN_PANEL,
    sections: &SPAN_SECTIONS,
    build: None,
    icon: super::WidgetIcon::new("material", '\u{e59d}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_rich_text_span_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // FFRichTextSpanClass default proto (0xeea608).
    *p.text_mut() = "Hello World ".into();
    *p.style_mut() = "Body Medium".into();
}

/// The RichText's own style rows: the style under every span (its TextSpan's `style:`, the theme text style with
/// these over it).
static PROPS: [PropSpec; 10] = [
    PropSpec { help: "the theme text style under every span; empty for Body Medium", ..THEME_STYLE },
    PropSpec { name: "fontFamily", label: "Font Family", ty: PropType::Text, optional: false,
        help: "empty keeps the theme style's (shown as the theme's Secondary Family), \"Primary Family\" or \"Secondary Family\" for the theme's, or a font's name", binding: None, fields: &["button.font_family"],
        get: |p| json!(p.button().font_family), set: |p, v| { p.button_mut().font_family = from("fontFamily", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { help: "100 to 900, 0 (shown as 400) keeps the theme style's", ..FONT_WEIGHT },
    PropSpec { help: "Font Weight 600", ..BOLD },
    PropSpec { help: "0 keeps the theme style's size", ..FONT_SIZE },
    // The ⚙ of Text Color is "text_color" (the span's colour is `color`).
    PropSpec { help: "null keeps the theme style's (shown as Primary Text)", binding: Some("text_color"), ..COLOR },
    LINE_HEIGHT,
    LETTER_SPACING,
    TEXT_ALIGN,
    PropSpec { name: "maxLines", label: "Max Lines", ty: PropType::Integer, optional: false, help: "0 for no limit", binding: Some("max_lines"), fields: &["max_lines"],
        get: |p| json!(p.max_lines()), set: |p, v| { *p.max_lines_mut() = from("maxLines", v)?; Ok(()) }, ff: None, dart: None },
];

static SPAN_PROPS: [PropSpec; 7] = [
    PropSpec { help: "the span's text", ..TEXT },
    THEME_STYLE,
    PropSpec { label: "Color", help: "null keeps the theme style's colour", ..COLOR }.with_ff("richTextSpan.textSpan.colorValue"),
    FONT_SIZE.with_ff("richTextSpan.textSpan.fontSizeValue"),
    PropSpec { help: "FontWeight.w700", ..BOLD },
    ITALIC.with_ff("richTextSpan.textSpan.italicValue"),
    UNDERLINE.with_ff("richTextSpan.textSpan.underline"),
];

/// The RichText Properties block, without a title, after Value Key (FFRichTextClass.internalPropertyEditors 0xd7dd00,
/// 24-richtext/04-panneau-defile): Theme Text Style, Font Family, Font Weight, Font Size ⚙ | Text Color ⚙, Line
/// Height ⚙ | Letter Spacing ⚙, Text Align | Max Lines ⚙ (the spans hold the rest), the first box 27 under the rule.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(rich_rows))];

fn rich_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::text_rows::{self as tr, Rows};
    let top = ui.cursor().top();
    let (x, w) = (ui.max_rect().left(), ui.available_width());
    let t = top + 27.0;
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(egui::pos2(x, top), vec2(w, 2000.0))));
    // Body Medium while unset (shown, written only when chosen).
    let unset = ctx.props.style().is_empty();
    let mut q = ctx.props.clone();
    if unset { *q.style_mut() = "Body Medium".into(); }
    let rows = Rows { styling: false, align: true, max_lines: true, shadows: false, overflow: false, color: "Primary Text",
        keys: [Some("font_size"), Some("text_color"), Some("line_height"), Some("letter_spacing"), Some("max_lines")] };
    let bottom = tr::draw(&mut child, x, w, t, ctx.id, 0, &mut q, ctx.theme, ctx.bindings, ctx.choices, rows);
    if unset && q.style() == "Body Medium" { q.style_mut().clear(); }
    if q != *ctx.props { *ctx.props = q; }
    // The rule 11 under Text Align (the section's own spacing and rule after it: right::section).
    ui.allocate_exact_size(vec2(w, bottom - 1.0 - top), egui::Sense::hover());
}

/// The span's panel is drawn whole by `span_panel` (24-richtext/08-clic-style-span-selectionne).
static SPAN_PANEL: [Row; 0] = [];
static SPAN_SECTIONS: [Section; 0] = [];

const SPAN_DELETE_RED: Color32 = Color32::from_rgb(0xFF, 0x59, 0x63);

fn material_text(glyph: char, size: f32) -> RichText {
    RichText::new(glyph.to_string()).family(egui::FontFamily::Name("material".into())).size(size)
}

/// The orange of « Add TextSpan » (24-richtext/01-ajout).
const ADD_ORANGE: Color32 = Color32::from_rgb(0xEE, 0x8B, 0x5A);
/// The trash's red (#EE645A).
const TRASH_RED: Color32 = Color32::from_rgb(0xEE, 0x64, 0x5A);

/// FFRichTextClass.priorityPropertyEditors (0xe43f54), above Visibility (24-richtext/01-ajout): for each span
/// « TextSpan n ⚙ » 32 in, its field under it (191 wide, its text wrapped on lines of 16, × in its middle) with the
/// drag handle before it and the style « A » and the red trash after it; then « Add TextSpan » in orange.
pub fn spans_editor(editor: &mut crate::editor::Editor, ui: &mut Ui) {
    use crate::text_panel as tp;
    let Some(rich) = editor.selected_node() else { return };
    let rich_id = rich.id;
    let spans: Vec<u64> = rich.children.iter().filter(|c| c.kind == Kind::RichTextSpan).map(|c| c.id).collect();
    let q = editor.prop_query.clone();
    let choices = crate::inspector::scoped_choices(editor);
    let mut select = None;
    let mut delete = None;
    let mut add = false;
    let mut moved: Option<(u64, u64)> = None;
    section(ui, &q, "Rich Text Content", "text span spans add textspan", |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let top = ui.cursor().top();
        let (x, w) = (ui.max_rect().left(), ui.available_width());
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(egui::pos2(x, top), vec2(w, 20000.0))));
        let height = { let ui = &mut child;
        let fx = x + 32.0;
        let field_w = 191.0;
        let mut cap = top + 7.0;
        for (i, span_id) in spans.iter().enumerate() {
            let Some(mut span_part) = editor.find_widget_mut(*span_id) else { continue };
            let span = &mut *span_part;
            let name = format!("TextSpan {}", i + 1);
            let l = tp::label(ui, fx, cap - 3.0, &name);
            let mut bindings = span.props.bindings.clone();
            tp::variable(ui, l, &name, *span_id, "text", VarType::String, &mut bindings, &choices);
            if bindings != span.props.bindings { span.props.bindings = bindings.clone(); }
            let field_top = cap + 18.0;
            // The text wraps inside the field (10 in, the × 32 from its end), lines of 16.
            let wrap = field_w - 42.0;
            let galley = ui.painter().layout(span.props.text().clone(), egui::FontId::proportional(13.0), TEXT_COLOR, wrap);
            let lines = galley.rows.len().max(1) as f32;
            let h = (16.0 * lines + 8.0).max(32.0);
            let field = egui::Rect::from_min_size(egui::pos2(fx, field_top), vec2(field_w, h));
            if !tp::bound_chip(ui, field, (*span_id, "text"), &mut bindings, "text") {
                let edit_id = egui::Id::new(("rich-span-text", *span_id));
                let focused = ui.memory(|m| m.has_focus(edit_id));
                tp::frame(ui, field, Color32::TRANSPARENT, focused);
                let inner = egui::Rect::from_min_max(egui::pos2(field.left() + 10.0, field.top() + if lines > 1.0 { 4.0 } else { 8.0 }), egui::pos2(field.left() + 10.0 + wrap, field.bottom() - 4.0));
                let mut text = span.props.text().clone();
                ui.put(inner, egui::TextEdit::multiline(&mut text).id(edit_id).frame(false).font(egui::FontId::proportional(13.0)).text_color(TEXT_COLOR)
                    .margin(egui::Margin::ZERO).desired_rows(1).desired_width(wrap).hint_text("Type something..."));
                if text != *span.props.text() { *span.props.text_mut() = text.replace(['\n', '\r'], ""); }
                let clear = egui::Rect::from_center_size(egui::pos2(field.right() - 17.0, field.center().y), vec2(20.0, 20.0));
                let cr = ui.interact(clear, egui::Id::new(("rich-span-clear", *span_id)), egui::Sense::click());
                ui.painter().text(clear.center(), egui::Align2::CENTER_CENTER, crate::setup_kit::icon::X.to_string(), crate::setup_kit::lucide(14.0), if cr.hovered() { TEXT_COLOR } else { MUTED });
                if cr.clicked() { span.props.text_mut().clear(); }
            }
            // The handle (six dots), the « A » and the trash on the field's first line.
            let row_y = field_top + 14.0;
            let handle = egui::Rect::from_center_size(egui::pos2(x + 12.5, row_y), vec2(16.0, 22.0));
            let drag = ui.interact(handle, egui::Id::new(("rich-span-drag", *span_id)), egui::Sense::drag()).on_hover_cursor(egui::CursorIcon::Grab);
            if drag.drag_started() { egui::DragAndDrop::set_payload(ui.ctx(), *span_id); }
            for (dx, dy) in [(-3.0, -5.5), (3.0, -5.5), (-3.0, 0.0), (3.0, 0.0), (-3.0, 5.5), (3.0, 5.5)] {
                ui.painter().circle_filled(handle.center() + vec2(dx, dy), 1.7, MUTED);
            }
            let row_rect = egui::Rect::from_min_max(egui::pos2(x, field_top), egui::pos2(x + w, field_top + h));
            if let Some(source) = ui.interact(row_rect, egui::Id::new(("rich-span-row", *span_id)), egui::Sense::hover()).dnd_release_payload::<u64>() {
                moved = Some((*source, *span_id));
            }
            let a = egui::Rect::from_center_size(egui::pos2(x + 241.5, row_y), vec2(22.0, 22.0));
            let ar = ui.interact(a, egui::Id::new(("rich-span-style", *span_id)), egui::Sense::click());
            ui.painter().text(a.center(), egui::Align2::CENTER_CENTER, '\u{e64a}'.to_string(), egui::FontId::new(18.0, egui::FontFamily::Name("material".into())), TEXT_COLOR);
            if ar.clicked() { select = Some(*span_id); }
            let t = egui::Rect::from_center_size(egui::pos2(x + 268.0, row_y), vec2(22.0, 22.0));
            let trash = ui.interact(t, egui::Id::new(("rich-span-delete", *span_id)), egui::Sense::click());
            ui.painter().text(t.center(), egui::Align2::CENTER_CENTER, LUCIDE_TRASH.to_string(), crate::setup_kit::lucide(16.0), TRASH_RED);
            if trash.clicked() { delete = Some(*span_id); }
            cap = field.bottom() + 9.0;
        }
        // « Add TextSpan » 22 under the last field, the rule 28 under its capitals.
        let add_cap = cap + 12.0;
        let g = ui.painter().text(egui::pos2(fx, add_cap - 3.0), egui::Align2::LEFT_TOP, "Add TextSpan", crate::setup_kit::semibold(13.0), ADD_ORANGE);
        if ui.interact(g.expand(3.0), egui::Id::new(("rich-add-span", rich_id)), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() { add = true; }
        add_cap + 28.0 - top };
        ui.allocate_exact_size(vec2(w, height), egui::Sense::hover());
    });
    if let Some(rich) = editor.selected_node_mut().as_deref_mut() {
        if let Some((from, to)) = moved {
            if let (Some(a), Some(b)) = (rich.children.iter().position(|c| c.id == from), rich.children.iter().position(|c| c.id == to)) {
                let span = rich.children.remove(a);
                rich.children.insert(b, span);
            }
        }
        if let Some(id) = delete {
            rich.children.retain(|c| c.id != id);
        }
    }
    if add {
        let mut span = Node::new(Kind::RichTextSpan);
        crate::theme::apply_widget_defaults(&editor.project, &mut span);
        let at = editor.selected_node().map(|n| n.children.len()).unwrap_or(0);
        editor.insert_node(span, Some((rich_id, at)));
        editor.selected = Some(rich_id);
    }
    if let Some(id) = select {
        editor.selected = Some(id);
        // Its TextSpan field takes the focus (08-clic-style-span-selectionne).
        ui.data_mut(|d| d.insert_temp(egui::Id::new("rich-span-focus"), id));
    }
}

/// The whole properties panel of a span (24-richtext/08): « ← Back to RichText » 21 under the panel's top, a rule;
/// « TextSpan ⚙ » and its field; a rule; Text Style (Theme Text Style, Font Family, Font Weight | Styling, Font Size ⚙ |
/// Text Color ⚙, Line Height ⚙ | Letter Spacing ⚙); Additional Flutter Properties.
pub fn span_panel(editor: &mut crate::editor::Editor, ui: &mut Ui) {
    use crate::text_panel as tp;
    let parent = editor.selected.and_then(|id| editor.root().and_then(|r| r.parent_of(id))).map(|(p, _)| p);
    let theme = editor.project.theme.clone();
    let q = editor.prop_query.clone();
    let mut choices = crate::inspector::scoped_choices(editor);
    if editor.page().is_none() {
        crate::variable_sources::extend_widget_choices(editor.root(), &mut choices);
    }
    ui.spacing_mut().item_spacing.y = 0.0;
    let top = ui.cursor().top();
    let (x, w) = (ui.max_rect().left(), ui.available_width());
    let mut back = false;
    {
        let row = egui::Rect::from_min_size(egui::pos2(x, top + 9.0), vec2(w, 24.0));
        ui.allocate_exact_size(vec2(w, 41.0), egui::Sense::hover());
        let arrow = ui.painter().text(egui::pos2(x + 9.0, row.center().y), egui::Align2::CENTER_CENTER, '\u{e048}'.to_string(), crate::setup_kit::lucide(16.0), TEXT_COLOR);
        let label = ui.painter().text(egui::pos2(x + 24.0, row.center().y), egui::Align2::LEFT_CENTER, "Back to RichText", crate::setup_kit::semibold(13.0), TEXT_COLOR);
        if parent.is_some() && ui.interact(arrow.union(label).expand(4.0), egui::Id::new("rich-span-back"), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() { back = true; }
        crate::right::section_rule(ui);
    }
    if back { editor.selected = parent; return; }
    let focus = ui.data_mut(|d| d.remove_temp::<u64>(egui::Id::new("rich-span-focus")));
    let Some(mut n_part) = editor.selected_node_mut() else { return };
    let n = &mut *n_part;
    let id = n.id;
    let mut bindings = n.props.bindings.clone();
    // TextSpan ⚙ and its field (17 under the rule), the rule 11 under the field.
    {
        let (r, _) = ui.allocate_exact_size(vec2(w, 75.0), egui::Sense::hover());
        let l = tp::label(ui, x, r.top() + 11.0, "TextSpan");
        tp::variable(ui, l, "TextSpan", id, "text", VarType::String, &mut bindings, &choices);
        let field = egui::Rect::from_min_size(egui::pos2(x, r.top() + 33.0), vec2(w, 32.0));
        if !tp::bound_chip(ui, field, (id, "text"), &mut bindings, "text") {
            let edit_id = egui::Id::new(("rich-span-field", id));
            if focus == Some(id) { ui.memory_mut(|m| m.request_focus(edit_id)); }
            let mut text = n.props.text().clone();
            if tp::line(ui, field, edit_id, &mut text, "Type something...").changed() { *n.props.text_mut() = text; }
        }
        // The rule 11 under the field (24-richtext/08: at 315), wherever the field left the cursor.
        let gap = field.bottom() + 11.0 - ui.cursor().top();
        ui.add_space(gap);
        crate::right::section_rule(ui);
    }
    // Text Style: the rows 25 under the section's body top; the span's Bold is Font Weight 700.
    let mut sp = n.props.clone();
    if sp.bold() { *sp.bold_mut() = false; sp.button_mut().font_weight = 700; }
    if sp.style().is_empty() { *sp.style_mut() = "Body Medium".into(); }
    crate::right::section(ui, &q, "Text Style", "text style font color size bold italic underline", |ui| {
        use super::text_rows::{self as tr, Rows};
        ui.spacing_mut().item_spacing.y = 0.0;
        let top = ui.cursor().top();
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(egui::pos2(x, top), vec2(w, 2000.0))));
        let rows = Rows { styling: true, align: false, max_lines: false, shadows: false, overflow: false, color: "Primary Text",
            keys: [Some("font_size"), Some("color"), Some("line_height"), Some("letter_spacing"), None] };
        let bottom = tr::draw(&mut child, x, w, top + 25.0, id, 0, &mut sp, &theme, &mut bindings, &choices, rows);
        ui.allocate_exact_size(vec2(w, bottom + 11.0 - top), egui::Sense::hover());
    });
    let weight = sp.button().font_weight;
    // A bold span keeps its stored weight: only showing the panel changes nothing (24-richtext/08).
    let (bold, weight) = if weight == 700 { (true, if n.props.bold() { n.props.button().font_weight } else { 0 }) } else { (false, weight) };
    *sp.bold_mut() = bold;
    sp.button_mut().font_weight = weight;
    if n.props.style().is_empty() && sp.style() == "Body Medium" { sp.style_mut().clear(); }
    sp.bindings = bindings;
    if sp != n.props { n.props = sp; }
    crate::right::section(ui, &q, "Additional Flutter Properties", "additional flutter properties", |ui| { let _ = ui; });
}

/// A span's text style: its theme style, overridden by what the span changes (the default "bold" span is
/// FontWeight.w700, 0xee9eb4).
fn span_style(g: &Gen, sp: &WidgetProps) -> String {
    let mut extra = Vec::new();
    if *sp.color() != ColorRef::None || sp.bindings.contains_key("color") {
        extra.push(format!("color: {}", g.bound_color(sp, "color", sp.color())));
    }
    if sp.font_size() > 0.0 || sp.bindings.contains_key("font_size") {
        extra.push(format!("fontSize: {:.1}", g.number(sp, "font_size", sp.font_size())));
    }
    let b = sp.button();
    let theme = &g.project.theme;
    let family = match b.font_family.as_str() { "Primary Family" => theme.heading_font.as_str(), "Secondary Family" => theme.body_font.as_str(), f => f };
    if !family.is_empty() {
        extra.push(format!("fontFamily: '{}'", family.replace('\'', "")));
    }
    if sp.bold() {
        extra.push("fontWeight: FontWeight.w700".into());
    } else if b.font_weight != 0 && b.font_weight != 400 {
        extra.push(format!("fontWeight: FontWeight.w{}", b.font_weight));
    } else if sp.spec.contains_key("weight_regular") {
        // A regular weight written on the span (an import's w400).
        extra.push("fontWeight: FontWeight.w400".into());
    }
    if b.letter_spacing != 0.0 || sp.bindings.contains_key("letter_spacing") {
        extra.push(format!("letterSpacing: {}", g.number(sp, "letter_spacing", crate::codegen::dart_f32(b.letter_spacing))));
    }
    if sp.italic() {
        extra.push("fontStyle: FontStyle.italic".into());
    }
    match (sp.underline(), b.strikethrough) {
        (true, true) => extra.push("decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough])".into()),
        (true, false) => extra.push("decoration: TextDecoration.underline".into()),
        (false, true) => extra.push("decoration: TextDecoration.lineThrough".into()),
        _ => {}
    }
    if b.line_height > 0.0 || sp.bindings.contains_key("line_height") {
        extra.push(format!("lineHeight: {:.2}", g.number(sp, "line_height", b.line_height)));
    }
    if extra.is_empty() { style(sp.style()) } else { format!("{}.override({})", style(sp.style()), extra.join(", ")) }
}

/// A span written at `ind` (textSpanCodeBuild 0x46e2b4): a TextSpan, tappable with On Tap actions (a
/// TapGestureRecognizer); with a focus border, a WidgetSpan holding a Text in a FullFocusIndicator
/// (wrapWithFocusIndicator 0x1fb460).
fn span_code(g: &mut Gen, span: &Node, ind: usize) -> Call {
    let sp = &span.props;
    let acts: Vec<Action> = span.flows.iter().filter(|f| f.trigger == Trigger::OnTap).flat_map(|f| f.actions.clone()).collect();
    if let Some(focus) = crate::inspector::shows_focus_border(span).then(|| span.inspector.focus_border.clone()).flatten() {
        let mut indicator = Call::new(g.names.focus_indicator);
        if !acts.is_empty() {
            indicator = indicator.arg_block(g.block(ind + 2, |g, at| {
                g.line(at, "onTap: () async {");
                g.actions(at + 1, &acts);
                g.line(at, "},");
            }));
        }
        // `border: …,`, `borderRadius: …,` and `padding: …,`, as the other focus borders write them.
        for line in focus_border_props(g.names, &focus) {
            let (name, value) = line.split_once(": ").unwrap_or((&line, ""));
            indicator = indicator.arg(name, value.strip_suffix(',').unwrap_or(value));
        }
        indicator = indicator.arg("child", format!("Text({}, style: {},)", g.bound_text(sp, "text", sp.text()), span_style(g, sp)));
        return Call::new("WidgetSpan").arg("alignment", "PlaceholderAlignment.baseline").arg("baseline", "TextBaseline.alphabetic").arg_call("child", indicator);
    }
    let mut c = Call::new("TextSpan").arg("text", g.bound_text(sp, "text", sp.text())).arg("style", span_style(g, sp));
    if !acts.is_empty() {
        c = c.arg("mouseCursor", "SystemMouseCursors.click");
        c = c.arg_block(g.block(ind + 1, |g, at| {
            g.line(at, "recognizer: TapGestureRecognizer()..onTap = () async {");
            g.actions(at + 1, &acts);
            g.line(at, "},");
        }));
    }
    c
}

/// The style under the spans: the theme text style (Body Medium while unset) with the RichText's Text Color, Font
/// Size, Font Weight (Bold: 600), Font Family (the theme's Primary / Secondary Family named so), Letter Spacing and
/// Line Height, each from its ⚙ when one is set, in a Text's order.
fn rich_style(g: &Gen, p: &WidgetProps) -> String {
    let b = p.button();
    let mut extra: Vec<String> = vec![];
    if *p.color() != ColorRef::None || p.bindings.contains_key("text_color") {
        extra.push(format!("color: {}", g.bound_color(p, "text_color", p.color())));
    }
    if p.font_size() > 0.0 || p.bindings.contains_key("font_size") {
        extra.push(format!("fontSize: {:.1}", g.number(p, "font_size", p.font_size())));
    }
    if p.bold() {
        extra.push("fontWeight: FontWeight.w600".into());
    } else if b.font_weight != 400 && b.font_weight != 0 {
        extra.push(format!("fontWeight: FontWeight.w{}", b.font_weight));
    }
    let theme = &g.project.theme;
    let family = match b.font_family.as_str() { "Primary Family" => theme.heading_font.as_str(), "Secondary Family" => theme.body_font.as_str(), f => f };
    if !family.is_empty() {
        extra.push(format!("fontFamily: '{}'", family.replace('\'', "")));
    }
    if b.letter_spacing != 0.0 || p.bindings.contains_key("letter_spacing") {
        extra.push(format!("letterSpacing: {}", g.number(p, "letter_spacing", crate::codegen::dart_f32(b.letter_spacing))));
    }
    if b.line_height > 0.0 || p.bindings.contains_key("line_height") {
        extra.push(format!("lineHeight: {:.2}", g.number(p, "line_height", b.line_height)));
    }
    let base = style(if p.style().is_empty() { "Body Medium" } else { p.style() });
    if extra.is_empty() { base } else { format!("{base}.override({})", extra.join(", ")) }
}

/// The import a RichText needs (requiredImportsInternal 0x409edc): TapGestureRecognizer. A page or component holding a
/// RichText gets it (crate::codegen::page_file, component_file).
pub const GESTURES_IMPORT: &str = "package:flutter/gestures.dart";

/// `RichText(…)` for a call written at `ind`: its spans in `text: TextSpan(children: […])` over the theme text style.
/// With the app's Enable Text Selection (0x46df44, projectHasAppWideTextSelection 0x41d0a4) the RichText joins the
/// page's SelectionArea through a Builder.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let selectable = app_text_selection(g.project);
    // Where the RichText is written: the Builder's body when selectable; its spans three levels in.
    let at = if selectable { ind + 1 } else { ind };
    let spans: Vec<Call> = n.children.iter().filter(|c| c.kind == Kind::RichTextSpan).map(|s| span_code(g, s, at + 3)).collect();
    let mut rich = Call::new("RichText").arg("textScaler", "MediaQuery.of(context).textScaler");
    if selectable {
        rich = rich.arg("selectionRegistrar", "selectionRegistrar")
            .arg("selectionColor", "DefaultSelectionStyle.of(context).selectionColor ?? DefaultSelectionStyle.defaultColor");
    }
    rich = rich.arg_call("text", Call::new("TextSpan").arg_list("children", spans).arg("style", rich_style(g, p)))
        .arg_if(p.text_align() != TextAlignment::Start, "textAlign", || format!("TextAlign.{}", match p.text_align() { TextAlignment::Center => "center", TextAlignment::Justify => "justify", _ => "end" }))
        .arg_if(p.max_lines() > 0 || p.bindings.contains_key("max_lines"), "maxLines", || g.integer(p, "max_lines", p.max_lines()));
    if !selectable {
        return rich;
    }
    let body = g.block(at, |g, at| {
        g.line(at, "final selectionRegistrar = SelectionContainer.maybeOf(context);");
        g.call(&rich.statement("final richText = "), at);
        g.line(at, "if (selectionRegistrar == null) {");
        g.line(at + 1, "return richText;");
        g.line(at, "}");
        let region = Call::new("MouseRegion").arg("cursor", "DefaultSelectionStyle.of(context).mouseCursor ?? SystemMouseCursors.text").arg("child", "richText");
        g.call(&region.statement("return "), at);
    });
    Call::new("Builder").function("builder: (context)", body)
}

/// `RichText(textScaler, text: TextSpan(children: spans, style: <the RichText's style>), textAlign, maxLines)`
/// (`RenderParagraph`, soft wrap, clip). A `RichText` doesn't merge the `DefaultTextStyle`: no Material 3 height
/// or letter spacing; each span's theme style sets its family, size, weight and colour, and inherits the
/// RichText's letter spacing and line height when they are set (the engine's style stack). A span with a focus
/// border is a `WidgetSpan` in the export; it is laid out as its text here (same text and style, without the
/// indicator's padding). With app-wide text selection: `Builder` › `MouseRegion` (proxy).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    use crate::layout::prim::{ParagraphBox, TextOverflow, TextWidthBasis};
    use crate::layout::style::{span_in, NOTHING};
    use crate::layout::text::{ParagraphSpec, TextAlign};
    let p = &n.props;
    let b = p.button();
    let parent_letter_spacing = (b.letter_spacing != 0.0).then_some(b.letter_spacing as f64);
    let parent_height = (b.line_height > 0.0).then_some(b.line_height as f64);
    let spans = n.children.iter().filter(|c| c.kind == Kind::RichTextSpan).map(|c| {
        let c = cx.resolved(c);
        let sp = &c.props;
        let text = crate::render::resolve_text(cx.project, cx.rt, sp.text());
        let mut span = span_in(cx, sp, sp.style(), text, NOTHING);
        // `fontWeight: FontWeight.w700` for a bold span, else its theme style's.
        span.font_weight = if sp.bold() { 700 } else if sp.button().font_weight != 0 && sp.button().font_weight != 400 { sp.button().font_weight }
            else if sp.spec.contains_key("weight_regular") { 400 } else if cx.project.theme.style(sp.style()).bold { 600 } else { 400 };
        span.gradient = None;
        span.letter_spacing = span.letter_spacing.or(parent_letter_spacing);
        span.height = span.height.or(parent_height);
        span
    }).collect();
    let mut spec = ParagraphSpec::new(spans);
    spec.text_scale = cx.media.text_scale;
    spec.align = match p.text_align() {
        TextAlignment::Start => TextAlign::Start,
        TextAlignment::Center => TextAlign::Center,
        TextAlignment::End => TextAlign::End,
        TextAlignment::Justify => TextAlign::Justify,
    };
    spec.max_lines = (p.max_lines() > 0).then_some(p.max_lines() as u32);
    let mut out = compose::paragraph(&mut cx.tree, ParagraphBox::new(cx.text, spec, true, TextOverflow::Clip, TextWidthBasis::Parent));
    if app_text_selection(cx.project) {
        out = compose::proxy(&mut cx.tree, crate::layout::tree::Paint::None, Some(out), "MouseRegion");
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::model::{Action, ColorRef, Kind, Node, Project, TextAlignment};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::RichText).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["themeStyle"]["default"], json!("Body Medium"));
        assert_eq!(props["textAlign"]["choices"], json!(["start", "center", "end", "justify"]));
        assert_eq!(props["color"]["bindable"], json!("text_color"));
        assert_eq!(props["maxLines"]["bindable"], json!("max_lines"));
        assert_eq!(props["fontFamily"]["default"], json!(""));
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::RichTextSpan).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPAN.props.len());
        assert_eq!(props["text"]["default"], json!("Hello World "));
        assert_eq!(props["text"]["bindable"], json!("text"));
        assert_eq!(props["color"]["label"], json!("Color"));
        assert_eq!(props["color"]["default"], serde_json::Value::Null);
        assert_eq!(props["fontSize"]["bindable"], json!("font_size"));
        assert_eq!(props["bold"]["default"], json!(false));
    }

    /// The RichText's props and its spans' under their Flutter names, through the agent's set_props.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Rich");
        let mut rich = Node::new(Kind::RichText);
        rich.children.truncate(2);
        let (id, first, second) = (rich.id, rich.children[0].id, rich.children[1].id);
        rich.children[1] = rich.children[1].clone().on_tap(Action::NavigateBack);
        p.pages[0].root.children.push(rich);
        let set = |p: &mut Project, widget_id: u64, props: serde_json::Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id, props });
        set(&mut p, id, json!({ "themeStyle": "Title Large", "textAlign": "center", "maxLines": 3, "fontSize": 20, "color": "Primary", "fontFamily": "Inter" })).unwrap();
        set(&mut p, first, json!({ "text": "Hi ", "themeStyle": "Body Large", "color": "#FF5722", "fontSize": 18, "italic": true, "underline": true })).unwrap();
        set(&mut p, second, json!({ "text": "there", "bold": false, "color": "Secondary" })).unwrap();
        let rich = p.pages[0].root.find(id).unwrap();
        assert_eq!((rich.props.style().as_str(), rich.props.text_align(), rich.props.max_lines(), rich.props.button().font_family.as_str()), ("Title Large", TextAlignment::Center, 3, "Inter"));
        assert_eq!(*rich.children[0].props.color(), ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = "            RichText(
              textScaler: MediaQuery.of(context).textScaler,
              text: TextSpan(
                children: [
                  TextSpan(
                    text: 'Hi ',
                    style: context.appTextStyles.bodyLarge.override(color: Color(0xFFFF5722), fontSize: 18.0, fontStyle: FontStyle.italic, decoration: TextDecoration.underline),
                  ),
                  TextSpan(
                    text: 'there',
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.secondary),
                    mouseCursor: SystemMouseCursors.click,
                    recognizer: TapGestureRecognizer()..onTap = () async {
                      context.safePop();
                    },
                  ),
                ],
                style: context.appTextStyles.titleLarge.override(color: context.appColors.primary, fontSize: 20.0, fontFamily: 'Inter'),
              ),
              textAlign: TextAlign.center,
              maxLines: 3,
            ),
";
        assert!(code.contains(expected), "{code}");
        assert!(code.contains("import 'package:flutter/gestures.dart';"));
        // The agent reads back what it wrote, without the stored fields the props hold.
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((view["props"]["themeStyle"].clone(), view["props"]["textAlign"].clone(), view["props"]["color"].clone()), (json!("Title Large"), json!("center"), json!("Primary")));
        assert_eq!(view["children"][0]["props"]["color"], json!("#FF5722"));
        assert_eq!(view["children"][0]["props"]["fontSize"], json!(18.0));
        assert_eq!(view["children"][0]["props"]["text"], json!("Hi "));
        for props in [&view["props"], &view["children"][0]["props"]] {
            let o = props.as_object().unwrap();
            assert!(!o.contains_key("style") && !o.contains_key("font_size") && !o.contains_key("button"), "{props}");
        }
        let e = set(&mut p, id, json!({ "textAlign": "middle" })).unwrap_err();
        assert!(e.contains("\"textAlign\" is one of start, center, end, justify"), "{e}");
        let e = set(&mut p, first, json!({ "fontSize": "big" })).unwrap_err();
        assert!(e.contains("\"fontSize\" can't be \"big\""), "{e}");
    }

    /// The RichText's own Font Size, Text Color, Font Family (the theme's Primary Family by name), Font Weight, Line
    /// Height and Letter Spacing, and their ⚙, are the style under its spans; Max Lines' ⚙ is its maxLines; an empty
    /// theme style is Body Medium.
    #[test]
    fn the_rich_text_style_is_exported() {
        let mut p = Project::blank("Rich");
        p.app_state.push(crate::model::Variable::new("size", crate::model::VarType::Double, "20"));
        p.app_state.push(crate::model::Variable::new("lines", crate::model::VarType::Integer, "2"));
        let mut rich = Node::new(Kind::RichText);
        *rich.props.style_mut() = String::new();
        *rich.props.color_mut() = ColorRef::theme("Primary");
        rich.props.button_mut().font_family = "Primary Family".into();
        rich.props.button_mut().font_weight = 300;
        rich.props.button_mut().line_height = 1.5;
        rich.props.button_mut().letter_spacing = 0.5;
        for (key, name, ty) in [("font_size", "size", "Double"), ("max_lines", "lines", "Integer")] {
            rich.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        p.pages[0].root.children.push(rich);
        let heading = p.theme.heading_font.clone();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let style = format!("style: context.appTextStyles.bodyMedium.override(color: context.appColors.primary, fontSize: (size).toDouble(), fontWeight: FontWeight.w300, fontFamily: '{heading}', letterSpacing: 0.5, lineHeight: 1.50),");
        assert!(code.contains(&style), "{code}");
        assert!(code.contains("maxLines: (lines).toInt(),"), "{code}");
    }
}

/// Sample content a container comes with when dropped, so it shows something at once.
/// The seven spans of a new RichText (0xee9eb4, each made by _createFFText 0xeea46c):
/// text, then whether it is bold (FontWeight.w700), italic and underlined.
pub const DEFAULT_SPANS: [(&str, bool, bool, bool); 7] = [
    ("RichText allows for various styles and features to be customized within one set of text, such as ", false, false, false),
    ("bold", true, false, false),
    (", ", false, false, false),
    ("italics", false, true, false),
    (", and ", false, false, false),
    ("underline", false, false, true),
    (", unlike plain text.", false, false, false),
];

pub fn span(text: &str, bold: bool, italic: bool, underline: bool) -> Node {
    Node::new(Kind::RichTextSpan).with(|p| {
        *p.text_mut() = text.into();
        *p.bold_mut() = bold;
        *p.italic_mut() = italic;
        *p.underline_mut() = underline;
    })
}

/// Projects saved before spans were widgets kept them as a list of texts, every second
/// one highlighted; they become RichTextSpan children with the same look.
pub fn upgrade_spans(project: &mut crate::model::Project) {
    fn visit(n: &mut Node) {
        if n.kind == Kind::RichText && n.children.is_empty() && !n.props.options().is_empty() {
            let accent = n.props.color().clone();
            let style = n.props.style().clone();
            n.children = std::mem::take(n.props.options_mut())
                .iter()
                .enumerate()
                .map(|(i, t)| {
                    let mut span = span(t, i % 2 == 1, false, false);
                    *span.props.style_mut() = style.clone();
                    if i % 2 == 1 {
                        *span.props.color_mut() = accent.clone();
                    }
                    span
                })
                .collect();
            *n.props.color_mut() = ColorRef::None;
        }
        for c in &mut n.children {
            visit(c);
        }
    }
    for page in &mut project.pages {
        visit(&mut page.root);
    }
    for comp in &mut project.components {
        visit(&mut comp.root);
    }
}
