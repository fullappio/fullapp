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
use crate::app::{FlowApp, ACCENT_HI, LUCIDE_TRASH, MUTED, TEXT as TEXT_COLOR};
use crate::codegen::{app_text_selection, focus_border_props, style, Gen};
use crate::dart::Call;
use crate::model::{Action, ColorRef, Kind, Node, WidgetProps, TextAlignment, Trigger, VarType};
use crate::right::{color_chip, color_field, dropdown, font_weight_label, lucide_text, number_box, row, section, seg_bar, style_combo, value_box};
use egui::{vec2, Color32, RichText, Ui};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::RichText,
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
};

pub static SPAN: WidgetSpec = WidgetSpec {
    kind: Kind::RichTextSpan,
    code: |_, _, _| super::Code::Line("const SizedBox(),".into()),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "One span of a RichText (only as its child): a text with its theme text style, colour, size, bold, italic and underline; On Tap actions make it tappable.",
    props: &SPAN_PROPS,
    rules: super::no_rules,
    panel: &SPAN_PANEL,
    sections: &SPAN_SECTIONS,
    build: None,
};

/// The RichText's own style rows: the style under every span (its TextSpan's `style:`, the theme text style with
/// these over it).
static PROPS: [PropSpec; 10] = [
    PropSpec { help: "the theme text style under every span; empty for Body Medium", ..THEME_STYLE },
    PropSpec { name: "fontFamily", label: "Font Family", ty: PropType::Text, optional: false,
        help: "empty keeps the theme style's (shown as the theme's Secondary Family), \"Primary Family\" or \"Secondary Family\" for the theme's, or a font's name", binding: None, fields: &["button.font_family"],
        get: |p| json!(p.button().font_family), set: |p, v| { p.button_mut().font_family = from("fontFamily", v)?; Ok(()) } },
    PropSpec { help: "100 to 900, 0 (shown as 400) keeps the theme style's", ..FONT_WEIGHT },
    PropSpec { help: "Font Weight 600", ..BOLD },
    PropSpec { help: "0 keeps the theme style's size", ..FONT_SIZE },
    // The ⚙ of Text Color is "text_color" (the span's colour is `color`).
    PropSpec { help: "null keeps the theme style's (shown as Primary Text)", binding: Some("text_color"), ..COLOR },
    LINE_HEIGHT,
    LETTER_SPACING,
    TEXT_ALIGN,
    PropSpec { name: "maxLines", label: "Max Lines", ty: PropType::Integer, optional: false, help: "0 for no limit", binding: Some("max_lines"), fields: &["max_lines"],
        get: |p| json!(p.max_lines()), set: |p, v| { *p.max_lines_mut() = from("maxLines", v)?; Ok(()) } },
];

static SPAN_PROPS: [PropSpec; 7] = [
    PropSpec { help: "the span's text", ..TEXT },
    THEME_STYLE,
    PropSpec { label: "Color", help: "null keeps the theme style's colour", ..COLOR },
    FONT_SIZE,
    PropSpec { help: "FontWeight.w700", ..BOLD },
    ITALIC,
    UNDERLINE,
];

/// The RichText Properties block, without a title, after Value Key (FFRichTextClass.internalPropertyEditors 0xd7dd00,
/// right/strips/richtext): Theme Text Style, Font Family, Font Weight, Font Size ⚙ | Text Color ⚙, Line Height ⚙ |
/// Letter Spacing ⚙, Text Align, Max Lines ⚙ (the spans hold the rest).
static PANEL: [Row; 7] = [
    Row::Editor(Editor::Custom(theme_style)),
    Row::Labeled("Font Family", "", Editor::Custom(font_family)),
    Row::Labeled("Font Weight", "", Editor::Custom(font_weight)),
    Row::Editor(Editor::Custom(size_and_color)),
    Row::Columns([
        Cell::bound("Line Height", "line_height", VarType::Double, Editor::Number("lineHeight", "rt-lh")),
        Cell::bound("Letter Spacing", "letter_spacing", VarType::Double, Editor::Number("letterSpacing", "rt-ls")),
    ]),
    Row::Labeled("Text Align", "", Editor::Custom(text_align)),
    Row::Editor(Editor::Custom(max_lines)),
];

/// "Theme Text Style", Body Medium while unset (shown, written only when chosen).
fn theme_style(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    let mut chosen = if p.style().is_empty() { "Body Medium".to_string() } else { p.style().clone() };
    let shown = chosen.clone();
    ui.label(RichText::new("Theme Text Style").color(MUTED).size(12.5));
    style_combo(ui, ("rt-style", ctx.id), &mut chosen, ctx.theme);
    if chosen != shown { *p.style_mut() = chosen; }
}

/// Secondary Family while unset; choosing it unsets the family again.
fn font_family(ui: &mut Ui, ctx: &mut PanelCtx) {
    let b = ctx.props.button_mut();
    let family = if b.font_family.is_empty() { "Secondary Family".to_string() } else { b.font_family.clone() };
    dropdown(ui, &family, |ui| {
        for name in ["Primary Family", "Secondary Family"] { if ui.selectable_label(family == name, name).clicked() { b.font_family = if name == "Secondary Family" { String::new() } else { name.into() }; ui.close(); } }
        for name in crate::left::FONTS { if ui.selectable_label(b.font_family == *name, *name).clicked() { b.font_family = name.to_string(); ui.close(); } }
    });
}

/// 600 while bold, 400 while unset; choosing a weight turns bold off.
fn font_weight(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    let weight = if p.bold() { 600 } else if p.button().font_weight == 0 { 400 } else { p.button().font_weight };
    dropdown(ui, &font_weight_label(weight), |ui| {
        for w in [100u16, 200, 300, 400, 500, 600, 700, 800, 900] { if ui.selectable_label(weight == w, font_weight_label(w)).clicked() { *p.bold_mut() = false; p.button_mut().font_weight = w; ui.close(); } }
    });
}

/// Font Size ⚙ (the style's size while unset) | Text Color ⚙ (Primary Text while unset, on "text_color").
fn size_and_color(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    let def_size = theme.styles.iter().find(|s| s.name == *p.style()).map(|s| s.size).unwrap_or(14.0);
    ui.columns(2, |cols| {
        crate::bindings::row_keyed(&mut cols[0], "Font Size", id, "font_size", VarType::Double, bindings, choices, |ui| {
            let mut size = if p.font_size() > 0.0 { p.font_size() } else { def_size };
            if value_box(ui, ("rt-size", id), &mut size) { *p.font_size_mut() = size; }
        });
        crate::bindings::row_keyed(&mut cols[1], "Text Color", id, "text_color", VarType::Color, bindings, choices, |ui| {
            ui.data_mut(|d| d.insert_temp(egui::Id::new("color_chip_inherit"), true));
            let default = ColorRef::theme("Primary Text");
            let mut colour = if *p.color() == ColorRef::None { default.clone() } else { p.color().clone() };
            color_chip(ui, ("rt-color", id), &mut colour, theme, default.clone());
            if colour != default || *p.color() != ColorRef::None { *p.color_mut() = colour; }
            ui.data_mut(|d| d.remove::<bool>(egui::Id::new("color_chip_inherit")));
        });
    });
}

fn text_align(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, p) = (ctx.id, &mut *ctx.props);
    ui.allocate_ui(vec2(132.0, 32.0), |ui| {
        let aligns = [(TextAlignment::Start, '\u{e185}', "Left"), (TextAlignment::Center, '\u{e182}', "Center"), (TextAlignment::End, '\u{e183}', "Right"), (TextAlignment::Justify, '\u{e184}', "Justify")];
        let options: Vec<(char, &str)> = aligns.iter().map(|(_, g, t)| (*g, *t)).collect();
        let at = aligns.iter().position(|(a, _, _)| *a == p.text_align()).unwrap_or(0);
        if let Some(i) = seg_bar(ui, ("rt-align", id), &options, at) { *p.text_align_mut() = aligns[i].0; }
    });
}

/// Max Lines ⚙, half the width.
fn max_lines(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, choices) = (ctx.id, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    ui.allocate_ui(vec2(ui.available_width() / 2.0, 52.0), |ui| {
        crate::bindings::row_keyed(ui, "Max Lines", id, "max_lines", VarType::Integer, bindings, choices, |ui| {
            let mut v = p.max_lines() as f32;
            if number_box(ui, ("rt-max", id), &mut v) { *p.max_lines_mut() = v.max(0.0) as _; }
        });
    });
}

/// The span's panel, after "Back to RichText" (FFRichTextSpanClass.priorityPropertyEditors 0xe45090): "TextSpan" and
/// its text.
static SPAN_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(span_text))];

/// Text Style, then Testing (internalPropertyEditors 0xd7e40c).
static SPAN_SECTIONS: [Section; 2] = [
    Section::Titled("Text Style", "text style font color size bold italic underline", &[
        Row::Editor(Editor::Custom(|ui, _| { ui.label(RichText::new("Change the text style for this text span.").color(MUTED).size(12.0)); })),
        Row::Editor(Editor::Custom(|ui, ctx| row(ui, "Theme Text Style", |ui| style_combo(ui, ("span-style", ctx.id), ctx.props.style_mut(), ctx.theme)))),
        Row::Editor(Editor::Custom(|ui, ctx| {
            let (id, theme, color) = (ctx.id, ctx.theme, ctx.props.color_mut());
            crate::bindings::row_keyed(ui, "Color", id, "color", VarType::Color, ctx.bindings, ctx.choices, |ui| color_field(ui, ("span-color", id), color, theme, true));
        })),
        Row::Editor(Editor::Custom(span_font_size)),
        Row::Editor(Editor::Custom(|ui, ctx| row(ui, "Bold", |ui| { ui.checkbox(ctx.props.bold_mut(), ""); }))),
        Row::Editor(Editor::Custom(|ui, ctx| row(ui, "Italic", |ui| { ui.checkbox(ctx.props.italic_mut(), ""); }))),
        Row::Editor(Editor::Custom(|ui, ctx| row(ui, "Underline", |ui| { ui.checkbox(ctx.props.underline_mut(), ""); }))),
    ]),
    Section::Titled("Testing", "key identifier", &[Row::Editor(Editor::Custom(value_key))]),
];

/// "TextSpan" ⚙ and its text, or the variable it comes from.
fn span_text(ui: &mut Ui, ctx: &mut PanelCtx) {
    ui.label(RichText::new("TextSpan").strong().color(TEXT_COLOR));
    let text = ctx.props.text_mut();
    crate::bindings::row_keyed(ui, "Text", ctx.id, "text", VarType::String, ctx.bindings, ctx.choices, |ui| {
        ui.add(egui::TextEdit::multiline(text).hint_text("Type something...").desired_rows(2).desired_width(f32::INFINITY));
    });
    ui.add_space(6.0);
}

/// Font Size ⚙: 0 to 120 px; 0 keeps the theme style's size.
fn span_font_size(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    crate::bindings::row_keyed(ui, "Font Size", ctx.id, "font_size", VarType::Double, ctx.bindings, ctx.choices, |ui| {
        ui.add(egui::DragValue::new(p.font_size_mut()).range(0.0..=120.0).suffix(" px"));
        ui.label(RichText::new("0 = style").color(MUTED).size(11.0));
    });
}

fn value_key(ui: &mut Ui, ctx: &mut PanelCtx) {
    ui.label(RichText::new("Value Key").color(MUTED).size(12.0))
        .on_hover_text("A key that uniquely identifies this widget. This is primarily used for testing but will be present in the generated application code.");
    ui.add(egui::TextEdit::singleline(&mut *ctx.testing_key).desired_width(f32::INFINITY));
}

const SPAN_DELETE_RED: Color32 = Color32::from_rgb(0xFF, 0x59, 0x63);

fn material_text(glyph: char, size: f32) -> RichText {
    RichText::new(glyph.to_string()).family(egui::FontFamily::Name("material".into())).size(size)
}

/// FFRichTextClass.priorityPropertyEditors (0xe43f54), above Visibility: one row per span with a drag handle, its
/// text, a style button that selects it and a delete button; then "Add TextSpan".
pub fn spans_editor(app: &mut FlowApp, ui: &mut Ui) {
    let Some(rich) = app.selected_node() else { return };
    let rich_id = rich.id;
    let spans: Vec<u64> = rich.children.iter().filter(|c| c.kind == Kind::RichTextSpan).map(|c| c.id).collect();
    let q = app.prop_query.clone();
    let mut select = None;
    let mut delete = None;
    let mut add = false;
    let mut moved: Option<(u64, u64)> = None;
    section(ui, &q, "Rich Text Content", "text span spans add textspan", |ui| {
        ui.label(RichText::new("Define the text spans of the rich text. Each text span can have its own styling and actions.").color(MUTED).size(12.0));
        ui.add_space(4.0);
        let field_w = (ui.available_width() - 84.0).max(60.0);
        for (i, span_id) in spans.iter().enumerate() {
            let Some(span) = app.selected_node_mut().and_then(|n| n.children.iter_mut().find(|c| c.id == *span_id)) else { continue };
            ui.label(RichText::new(format!("TextSpan {}", i + 1)).color(MUTED).size(12.0));
            let row = ui.horizontal(|ui| {
                ui.dnd_drag_source(egui::Id::new(("rich-span-drag", *span_id)), *span_id, |ui| {
                    ui.label(material_text('\u{e904}', 18.0).color(MUTED));
                })
                .response
                .on_hover_cursor(egui::CursorIcon::Grab);
                ui.add_sized([field_w, 22.0], egui::TextEdit::singleline(span.props.text_mut()).hint_text("Type something..."));
                if ui.add(egui::Button::new(material_text('\u{e64a}', 18.0).color(MUTED)).frame(false)).on_hover_text("Text Style").clicked() {
                    select = Some(*span_id);
                }
                if ui.add(egui::Button::new(lucide_text(LUCIDE_TRASH, 16.0).color(SPAN_DELETE_RED)).frame(false)).on_hover_text("Delete").clicked() {
                    delete = Some(*span_id);
                }
            });
            if let Some(source) = row.response.dnd_release_payload::<u64>() {
                moved = Some((*source, *span_id));
            }
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.add_space(24.0);
            if ui.button(RichText::new("Add TextSpan").color(ACCENT_HI)).clicked() {
                add = true;
            }
        });
    });
    if let Some(rich) = app.selected_node_mut() {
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
        crate::theme::apply_widget_defaults(&app.project, &mut span);
        let at = app.selected_node().map(|n| n.children.len()).unwrap_or(0);
        app.insert_node(span, Some((rich_id, at)));
        app.selected = Some(rich_id);
    }
    if let Some(id) = select {
        app.selected = Some(id);
    }
    ui.add_space(6.0);
}

/// The whole properties panel of a span: "Back to RichText" (to its parent), then the registry's panel and sections.
pub fn span_panel(app: &mut FlowApp, ui: &mut Ui) {
    let parent = app.selected.and_then(|id| app.root().and_then(|r| r.parent_of(id))).map(|(p, _)| p);
    if let Some(parent) = parent {
        let back = ui.horizontal(|ui| {
            let icon = ui.add(egui::Button::new(material_text('\u{e092}', 16.0).color(TEXT_COLOR)).frame(false)).clicked();
            icon | ui.add(egui::Button::new(RichText::new("Back to RichText").color(TEXT_COLOR)).frame(false)).clicked()
        });
        if back.inner {
            app.selected = Some(parent);
            return;
        }
        ui.add_space(4.0);
    }
    let theme = app.project.theme.clone();
    let q = app.prop_query.clone();
    // The variables its Text, Color and Font Size ⚙ offer, as any widget's.
    let mut choices = crate::inspector::scoped_choices(app);
    if app.page().is_none() {
        crate::variable_sources::extend_widget_choices(app.root(), &mut choices);
    }
    let Some(n) = app.selected_node_mut() else { return };
    let mut bindings = n.props.bindings.clone();
    let mut ctx = PanelCtx { kind: Kind::RichTextSpan, id: n.id, props: &mut n.props, theme: &theme, bindings: &mut bindings, choices: &choices, assets: &[], custom_icons: &[],
        spacing_tokens: &[], fields: &mut n.inspector.widget_fields, children: &n.children, media_directory: std::path::Path::new(""), imported: None, undone: false,
        testing_key: &mut n.inspector.testing_key, query: &q, components: &[], paginated: false, index_host: None, name: "", columns: None, select_parent: false, vars: &[],
        custom_code: &[], component_definitions: &[], component_arguments: &mut n.inspector.component_arguments, open_custom: None, open_flow: None };
    super::panel::draw(ui, SPAN.panel, &mut ctx);
    super::panel::draw_sections(ui, &q, SPAN.sections, &mut ctx);
    if n.props.bindings != bindings {
        n.props.bindings = bindings;
    }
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
    if sp.bold() {
        extra.push("fontWeight: FontWeight.w700".into());
    }
    if sp.italic() {
        extra.push("fontStyle: FontStyle.italic".into());
    }
    if sp.underline() {
        extra.push("decoration: TextDecoration.underline".into());
    }
    if extra.is_empty() { style(g.names, sp.style()) } else { format!("{}.override({})", style(g.names, sp.style()), extra.join(", ")) }
}

/// A span written at `ind` (textSpanCodeBuild 0x46e2b4): a TextSpan, tappable with On Tap actions (a
/// TapGestureRecognizer); with a focus border, a WidgetSpan holding a Text in an FFFocusIndicator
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
        extra.push(format!("letterSpacing: {:.1}", g.number(p, "letter_spacing", b.letter_spacing)));
    }
    if b.line_height > 0.0 || p.bindings.contains_key("line_height") {
        extra.push(format!("lineHeight: {:.2}", g.number(p, "line_height", b.line_height)));
    }
    let base = style(g.names, if p.style().is_empty() { "Body Medium" } else { p.style() });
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
        span.font_weight = if sp.bold() { 700 } else if cx.project.theme.style(sp.style()).bold { 600 } else { 400 };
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
        let schema = crate::widgets::schema(&crate::codegen::Names::FLUTTERFLOW, Kind::RichText).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["themeStyle"]["default"], json!("Body Medium"));
        assert_eq!(props["textAlign"]["choices"], json!(["start", "center", "end", "justify"]));
        assert_eq!(props["color"]["bindable"], json!("text_color"));
        assert_eq!(props["maxLines"]["bindable"], json!("max_lines"));
        assert_eq!(props["fontFamily"]["default"], json!(""));
        let schema = crate::widgets::schema(&crate::codegen::Names::FLUTTERFLOW, Kind::RichTextSpan).unwrap();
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
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let expected = "            RichText(
              textScaler: MediaQuery.of(context).textScaler,
              text: TextSpan(
                children: [
                  TextSpan(
                    text: 'Hi ',
                    style: FlutterFlowTheme.of(context).bodyLarge.override(color: Color(0xFFFF5722), fontSize: 18.0, fontStyle: FontStyle.italic, decoration: TextDecoration.underline),
                  ),
                  TextSpan(
                    text: 'there',
                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).secondary),
                    mouseCursor: SystemMouseCursors.click,
                    recognizer: TapGestureRecognizer()..onTap = () async {
                      context.safePop();
                    },
                  ),
                ],
                style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primary, fontSize: 20.0, fontFamily: 'Inter'),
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
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let style = format!("style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primary, fontSize: (FFAppState().size).toDouble(), fontWeight: FontWeight.w300, fontFamily: '{heading}', letterSpacing: 0.5, lineHeight: 1.50),");
        assert!(code.contains(&style), "{code}");
        assert!(code.contains("maxLines: (FFAppState().lines).toInt(),"), "{code}");
    }
}
