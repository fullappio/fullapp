//! PlacePicker in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): its button, FullButton with
//! FullButtonOptions (size or its ⚙, colours, elevation, border, radius, the icon's padding, Max Lines, Text Align, Text
//! Overflow Replacement), its text in the text block (props of crate::widgets::text, editor right::text_block without
//! Styling, Max Lines beside Text Align) and its icon (the Material icon's name, "" for none, its size and colour). As
//! the original's FlutterFlowPlacePicker (round19/code/PlacePicker.dart): FFPlacePicker (widgets::dart_helpers::
//! PLACE_PICKER_HELPER, with http) takes the project's Google Maps API keys (`maps.*`), the button's text, icon and
//! options; a tap searches Google's Places API (New) from the app, the place chosen (an Place) is kept in `_values`
//! (the widget's value, a GooglePlace) and its name becomes the button's text. Without a key, no issue (`rules`, as the original) and,
//! in the app, a message on a tap. Its rows are spec rows (`ROWS`); Width and Height are the rows' own "w" / "h"
//! (`spec_size_prop!`, an emptied one is the row's default), not the stored `width` / `height` of a new picker (200 × 40,
//! no row, never exported).
//!
//! Decided 17/11, as the original (its panel has no Styling row): italic, underline and strikethrough aren't props of the
//! agent nor exported; a project that has them keeps them stored. An icon from a String variable keeps the icon set (it
//! was written as it is, `Icon(name, …)`, which Dart refuses).

use super::panel::{Editor, PanelCtx, Row, Section};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, LETTER_SPACING, LINE_HEIGHT, OVERFLOW, SHADOWS, TEXT, TEXT_ALIGN, THEME_STYLE};
use super::{spec_prop, spec_size_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::{color, edge, Gen};
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node, Project, WidgetProps, TextAlignment, VarType};
use crate::widget_specs::{h, head, head_var, r, F, R};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::PlacePicker,
    label: "PlacePicker",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: Some("Button Default Style"),
    packages: &["http"],
    stored: &["spec.radii"],
    description: "A place picker's button («place_picker», its button with «button_options»): its size, colours, elevation, border and radius, its text and text style, and its icon (a Material icon \
        name, its size, colour and padding). A tap searches Google's places with the project's Google Maps API keys; the place chosen is the widget's value \
        (a GooglePlace) and its name the button's text.",
    props: &PROPS,
    rules,
    panel: &PANEL,
    sections: &SECTIONS,
    build: Some(build),
    icon: super::WidgetIcon::new("material", '\u{e4c9}'),
    value: Some(super::WidgetValue { ty: crate::model::VarType::GooglePlace, initial: None, focus: false }),
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // WidgetsTest capture: 200 x 40.
    // Its size is its rows' (Width « w », Height « h »: 200 × 40), not the stored one: no handles on the canvas
    // (82-placepicker/01).
    *p.text_mut() = super::place_picker::NEW_TEXT.into();
    *p.fill_mut() = ColorRef::theme("Primary");
    // right/strips/placepicker, round19/code/PlacePicker.dart: Title Small in Info; size and
    // weight follow the style.
    *p.style_mut() = "Title Small".into();
    *p.color_mut() = ColorRef::theme("Info");
    p.button_mut().font_weight = 0;
    *p.radius_mut() = 8.0;
}

// right/strips/placepicker: "Button Default Style" is the panel's own section (widget_specs::title).
pub(crate) static ROWS: &[R] = &[
    h("Width", "w", F::Num(200.0)), h("Height", "h", F::Num(40.0)),
    h("Fill Color", "fill", F::Color("Primary")), h("Elevation", "elevation", F::Num(0.0)),
    h("Border Color", "border", F::Color("#00000000")), h("Border Width", "border_w", F::Num(1.0)),
    r("Border Radius", "radius", F::Num(8.0)),
    head("Button Text"),
    r("Text", "", F::MainText),
    r("", "", F::TextBlock),
    // right/strips/placepicker: "Icon ⚙" with the icon (Place ×), its size and colour and its
    // padding (Max Lines sits beside Text Align in the text block).
    head_var("Icon", "icon"),
    r("", "icon", F::Icon("place")),
    h("Icon Size", "icon_size", F::Num(16.0)), h("Icon Color", "icon_color", F::Color("Info")),
    r("Icon Padding", "btn_pad", F::Pad(0.0, 0.0, 0.0, 0.0)),
];

static PROPS: [PropSpec; 24] = [
    spec_size_prop!("buttonWidth", "Width", "w", "«button_options»' width: a number, \"<n>%\" of the screen or \"inf\"; null or \"\": 200"),
    spec_size_prop!("buttonHeight", "Height", "h", "«button_options»' height: a number, \"<n>%\" of the screen or \"inf\"; null or \"\": 40"),
    // Not `color` (the stored one is the text's) nor `elevation`, `radius` (other stored fields).
    spec_prop!("fillColor", "Fill Color", PropType::Color, SpecValue::Color, "fill", Some("fill"), "the button's colour; null: Primary; \"\": transparent").with_ff("placePicker.buttonOptions.fillColorValue"),
    spec_prop!("buttonElevation", "Elevation", PropType::Number, SpecValue::Number, "elevation", Some("elevation"), "«button_options»' elevation; null: 0").with_ff("placePicker.buttonOptions.elevationValue"),
    spec_prop!("borderColor", "Border Color", PropType::Color, SpecValue::Color, "border", Some("border"), "null: transparent (#00000000); \"\": transparent").with_ff("placePicker.buttonOptions.borderColorValue"),
    spec_prop!("borderWidth", "Border Width", PropType::Number, SpecValue::Number, "border_w", Some("border_w"), "null: 1").with_ff("placePicker.buttonOptions.borderWidthValue"),
    spec_prop!("borderRadius", "Border Radius", PropType::Number, SpecValue::Number, "radius", Some("radius"), "the button's corners; null: 8"),
    PropSpec { help: "the button's text (the panel has no ⚙ for it; the export reads one)", ..TEXT },
    PropSpec { help: "the text's theme text style; empty for Title Small", ..THEME_STYLE },
    FONT_FAMILY,
    FONT_WEIGHT,
    BOLD,
    FONT_SIZE,
    COLOR,
    LINE_HEIGHT,
    LETTER_SPACING,
    PropSpec { help: "«button_options»' textAlign", ..TEXT_ALIGN },
    SHADOWS,
    PropSpec { help: "«button_options»' textOverflow", ..OVERFLOW },
    spec_prop!("maxLines", "Max Lines", PropType::Integer, SpecValue::Number, "max_lines", Some("max_lines"), "the text's lines at most; null, \"\" or below 1: no limit"),
    // Not `icon` nor `iconSize`'s stored field: the stored ones are a Button's.
    spec_prop!("buttonIcon", "Icon", PropType::Text, SpecValue::Text, "icon", Some("icon"), "a Material icon's name; \"\": no icon; null: place"),
    spec_prop!("iconSize", "Icon Size", PropType::Number, SpecValue::Number, "icon_size", Some("icon_size"), "null: 16"),
    spec_prop!("iconColor", "Icon Color", PropType::Color, SpecValue::Color, "icon_color", Some("icon_color"), "null or \"\": Info"),
    spec_prop!("iconPadding", "Icon Padding", PropType::Object, SpecValue::Padding, "btn_pad", None, "[start, top, end, bottom] around the icon; null: none"),
];

/// The Button Default Style section (82-placepicker/02, 03), then Button Text (03…05) and Icon ⚙ (05, 06).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
static SECTIONS: [Section; 2] = [
    Section::Titled("Button Text", "text style font max lines", &[Row::Editor(Editor::Custom(button_text))]),
    Section::Titled("Icon", "icon size color padding", &[Row::TitleBinding("Icon", "icon", VarType::String), Row::Editor(Editor::Custom(icon_section))]),
];

/// Width ⚙ | Height ⚙ (PX | %, ∞), Fill Color ⚙ | Elevation ⚙, Border Color ⚙ | Border Width ⚙, Border Radius.
fn panel(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, HALF, ROW};
    use super::form_b as b;
    use crate::widget_specs as ws;
    let k = Kind::PlacePicker;
    fine::body(ui, |ui, lay| {
        let r = b::right(lay);
        for (x, label, key) in [(lay.x, "Width", "w"), (r, "Height", "h")] {
            let raw = ws::raw(ctx.props, k, key);
            let mut value = if raw.trim() == "inf" { Some(f32::INFINITY) } else { raw.trim().trim_end_matches('%').parse::<f32>().ok() };
            let unit_key = format!("{key}_unit");
            let mut percent = ctx.props.spec.get(&unit_key).is_some_and(|u| u == "%");
            if fine::size_cell(ui, ctx, x, HALF, lay.y, label, Some((key, VarType::Double)), &mut value, &mut percent, true) {
                ctx.props.spec.insert(key.into(), match value { Some(v) if v.is_infinite() => "inf".into(), Some(v) => v.to_string(), None => String::new() });
                if percent { ctx.props.spec.insert(unit_key, "%".into()); } else { ctx.props.spec.remove(&unit_key); }
            }
        }
        lay.next(ROW);
        color_cell(ui, lay, ctx, lay.x, "Fill Color", "fill");
        number_cell(ui, lay, ctx, r, "Elevation", "elevation");
        lay.next(ROW);
        color_cell(ui, lay, ctx, lay.x, "Border Color", "border");
        number_cell(ui, lay, ctx, r, "Border Width", "border_w");
        lay.next(ROW);
        // 82-placepicker/03: the Button's Border Radius, its row ending 12 before the content's end.
        lay.space(-1.0);
        let v = ws::opt(ctx.props, k, "radius");
        let right = lay.x + lay.w - 12.0;
        if let Some(v) = fine::radius_row(ui, lay, ctx, "radius", v, right) { ctx.props.spec.insert("radius".into(), v.map(|v| v.to_string()).unwrap_or_default()); }
        // Button Text's title 60 under the value's field.
        lay.space(9.0);
    });
}

/// Text (no ⚙), then the text block with Max Lines ⚙ beside Text Align (82-placepicker/03…05).
fn button_text(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, HALF, ROW, UNDER};
    use super::form_b as b;
    fine::body(ui, |ui, lay| {
        crate::text_panel::label(ui, lay.x, lay.y, "Text");
        let r = b::field(lay, lay.x, lay.w);
        if !crate::text_panel::bound_chip(ui, r, (ctx.id, "text"), ctx.bindings, "text") {
            let current = ctx.props.text().clone();
            if let Some(t) = fine::text_field(ui, r, egui::Id::new(("place-picker-text", ctx.id)), &current, "") { *ctx.props.text_mut() = t; }
        }
        lay.next(ROW);
        let top = lay.y;
        fine::text_block(ui, lay, ctx, fine::TextBlock { styling: false, color: "Info" });
        // Max Lines ⚙ beside Text Align (the block's Text Align field is 321 under its first field).
        let mut at = fine::Lay::new(ui);
        at.x = lay.x;
        at.w = lay.w;
        at.y = top + UNDER + 321.0 - UNDER;
        let v = crate::widget_specs::opt(ctx.props, Kind::PlacePicker, "max_lines");
        let x = b::right(&at);
        if let Some(v) = b::number(ui, &at, ctx, x, HALF, "Max Lines", Some(("max_lines", VarType::Integer)), v, true) {
            ctx.props.spec.insert("max_lines".into(), v.map(|v| (v as i64).to_string()).unwrap_or_default());
        }
    });
}

/// Icon ⚙ (82-placepicker/05, 06): the icon (Place ×), Icon Size ⚙ | Icon Color ⚙, Icon Padding.
fn icon_section(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, HALF, ROW};
    use super::form_b as b;
    use crate::widget_specs as ws;
    let k = Kind::PlacePicker;
    fine::body(ui, |ui, lay| {
        lay.y -= 27.0;
        let mut glyph = ws::text(ctx.props, k, "icon");
        if b::icon(ui, b::field(lay, lay.x, HALF), ("place-picker-icon", ctx.id), &mut glyph, ctx.custom_icons, true) { ctx.props.spec.insert("icon".into(), glyph); }
        lay.next(ROW + 3.0);
        let r = b::right(lay);
        number_cell(ui, lay, ctx, lay.x, "Icon Size", "icon_size");
        color_cell(ui, lay, ctx, r, "Icon Color", "icon_color");
        lay.next(ROW);
        lay.space(2.0);
        let mut pad = ws::pad(ctx.props, k, "btn_pad");
        if b::padding(ui, lay, ctx, &["Icon", "Padding"], "place-picker-icon-padding", &mut pad) {
            ctx.props.spec.insert("btn_pad".into(), pad.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(","));
        }
    });
}

/// A half colour cell of a spec key at `x`.
fn color_cell(ui: &mut egui::Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx, x: f32, label: &str, key: &'static str) {
    let mut c = crate::widget_specs::color(ctx.props, Kind::PlacePicker, key);
    if super::form_b::color(ui, lay, ctx, x, label, Some((key, VarType::Color)), &mut c) { ctx.props.spec.insert(key.into(), crate::widget_specs::encode_color(&c)); }
}

/// A half number cell of a spec key at `x`.
fn number_cell(ui: &mut egui::Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx, x: f32, label: &str, key: &'static str) {
    let value = crate::widget_specs::opt(ctx.props, Kind::PlacePicker, key);
    if let Some(v) = super::form_b::number(ui, lay, ctx, x, super::fine::HALF, label, Some((key, VarType::Double)), value, false) {
        ctx.props.spec.insert(key.into(), v.map(|v| v.to_string()).unwrap_or_default());
    }
}

/// A size row of a widget's spec (Width "w", Height "h"…) as Dart: its variable (⚙) as a double, the row's default once
/// emptied, else `widget_specs::dim` (a number, a share of the screen, double.infinity).
/// The button's own corners (`spec.radii`, top left, top right, bottom left, bottom right, from an imported
/// FF_BORDER_RADIUS_ONLY), while Border Radius is still their largest (a radius typed in the panel since replaces them)
/// and has no variable.
fn radii(p: &WidgetProps, k: Kind) -> Option<Vec<f32>> {
    let c: Vec<f32> = p.spec.get("radii")?.split(',').map(|x| x.trim().parse().unwrap_or(0.0)).collect();
    let largest = c.iter().copied().fold(0.0, f32::max);
    (c.len() == 4 && !p.bindings.contains_key("radius") && (crate::widget_specs::num(p, k, "radius") - largest).abs() < 1e-3).then_some(c)
}

pub(crate) fn spec_dim(g: &Gen, p: &WidgetProps, k: Kind, key: &str) -> String {
    use crate::widget_specs as ws;
    if let Some(v) = crate::bindings::dart_value(g.project, p, key) { return format!("({v}).toDouble()"); }
    if ws::raw(p, k, key).trim().is_empty() {
        let mut unset = p.clone();
        unset.spec.remove(key);
        return ws::dim(&unset, k, key);
    }
    ws::dim(p, k, key)
}

/// `FullPlacePicker(iOSGoogleMapsApiKey: …, androidGoogleMapsApiKey: …, webGoogleMapsApiKey: …, onSelect: …,
/// defaultText: …, icon: …, buttonOptions: FullButtonOptions(…))` on one line: Max Lines (or its variable) last in the
/// options when set.
pub fn code(g: &Gen, n: &Node) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let fill = g.spec_color(p, k, "fill").unwrap_or_else(|| "Colors.transparent".into());
    let border = g.spec_color(p, k, "border").unwrap_or_else(|| "Colors.transparent".into());
    // No Styling row (as the original's): italic, underline and strikethrough stored on the picker aren't written.
    let mut unstyled = p.clone();
    *unstyled.italic_mut() = false;
    *unstyled.underline_mut() = false;
    unstyled.button_mut().strikethrough = false;
    let text_style = g.text_style_code(&unstyled, if p.style().is_empty() { "Title Small" } else { p.style() });
    // Max Lines beside Text Align (right/strips/placepicker), or its variable.
    let max_lines = crate::bindings::dart_value(g.project, p, "max_lines").or_else(|| ws::opt(p, k, "max_lines").filter(|v| *v >= 1.0).map(|v| format!("{}", v as i64)));
    // The icon can be cleared (Place ×) or come from a variable; a String variable can't be IconData: the icon set
    // stays (Gen::bound_icon), none once cleared.
    let chosen = Some(ws::text(p, k, "icon")).filter(|g| !g.is_empty());
    let from_string = p.bindings.get("icon").is_some_and(|b| b.ty == Some(VarType::String));
    let glyph = crate::bindings::dart_value(g.project, p, "icon").filter(|_| !from_string).or_else(|| chosen.map(|c| g.bound_icon(p, "icon", &c)));
    let icon_arg = match glyph {
        Some(glyph) => format!("Icon({glyph}, color: {}, size: {:.1})", g.spec_color(p, k, "icon_color").unwrap_or_else(|| color(&ColorRef::theme("Info"))),
            g.number(p, "icon_size", ws::num(p, k, "icon_size"))),
        None => "null".into(),
    };
    let mut options = Call::new(g.names.button_options)
        .arg("width", spec_dim(g, p, k, "w"))
        .arg("height", spec_dim(g, p, k, "h"))
        .arg("color", fill)
        .arg("textStyle", text_style)
        .arg("elevation", format!("{:.1}", g.number(p, "elevation", ws::num(p, k, "elevation"))))
        .arg("borderSide", format!("BorderSide(color: {border}, width: {:.1})", g.number(p, "border_w", ws::num(p, k, "border_w"))))
        .arg("borderRadius", match radii(p, k) {
            // Corners of their own (FlutterFlow's FF_BORDER_RADIUS_ONLY): top left, top right, bottom left, bottom right.
            Some(c) => {
                let at = |i: usize| c.get(i).copied().unwrap_or(0.0);
                format!("BorderRadius.only(topLeft: Radius.circular({:.1}), topRight: Radius.circular({:.1}), bottomLeft: Radius.circular({:.1}), bottomRight: Radius.circular({:.1}))", at(0), at(1), at(2), at(3))
            }
            None => format!("BorderRadius.circular({:.1})", g.number(p, "radius", ws::num(p, k, "radius"))),
        })
        .arg("iconPadding", edge(&ws::pad(p, k, "btn_pad")));
    if let Some(v) = max_lines { options = options.arg("maxLines", v); }
    // Text Align and Text Overflow Replacement of the text block (FullButtonOptions' textAlign, textOverflow).
    if p.text_align() != TextAlignment::Start {
        options = options.arg("textAlign", format!("TextAlign.{}", match p.text_align() { TextAlignment::Center => "center", TextAlignment::Justify => "justify", _ => "end" }));
    }
    if let Some(mode) = p.text_overflow() { options = options.arg("textOverflow", mode.dart()); }
    // The project's Google Maps API keys (Settings › Google Maps), as the original's FlutterFlowPlacePicker takes them.
    let key = |name: &crate::project_setting::Key| crate::codegen::state_literal(VarType::String, name.str(g.project).trim());
    Call::new(g.names.place_picker)
        .one_line()
        .arg("iOSGoogleMapsApiKey", key(&crate::project_setting::maps::IOS))
        .arg("androidGoogleMapsApiKey", key(&crate::project_setting::maps::ANDROID))
        .arg("webGoogleMapsApiKey", key(&crate::project_setting::maps::WEB))
        // The place chosen is the widget's value (Widget State, a GooglePlace).
        .arg("onSelect", format!("(place) async {{ safeSetState(() => _values['{}'] = place); }}", n.id))
        .arg("defaultText", g.bound_text(p, "text", p.text()))
        .arg("icon", icon_arg)
        .arg_call("buttonOptions", options)
}

/// No issue of the project for a Place Picker without a Google Maps API key, as the original (82-placepicker/01: « No
/// issues »): the app's button says so on a tap (FullPlacePicker's message).
fn rules(_: &Project, _: &Node) -> Vec<(u8, String)> {
    vec![]
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): the `FullButton` that `code()` writes,
/// built as a Button's (`button::build`): its options' width and height (always written), colour, border, radius,
/// elevation, text style, icon (its own colour and size) and icon padding, the padding unset (`ElevatedButton.icon`'s
/// Material 3 default, start 16 and end 24; 24 each side without an icon).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::reserved;
    use crate::model::SizeMode;
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let (w, h) = (reserved::sheet_dim_or_default(cx, p, k, "w"), reserved::sheet_dim_or_default(cx, p, k, "h"));
    let mut b = Node::new(Kind::Button);
    b.id = n.id;
    b.children.clear();
    let bp = &mut b.props;
    *bp = p.clone();
    // No Styling row: italic, underline and strikethrough aren't written.
    *bp.italic_mut() = false;
    *bp.underline_mut() = false;
    bp.button_mut().strikethrough = false;
    // A place picked in the preview: its name is the button's text.
    if let Some(name) = crate::layout::forms::rt_val(cx, n).map(|v| v.text.clone()).filter(|t| cx.preview() && !t.is_empty()) {
        *bp.text_mut() = name;
        bp.bindings.remove("text");
    }
    if bp.style().is_empty() {
        *bp.style_mut() = "Title Small".into();
    }
    (bp.width_mode, bp.width) = if w.is_infinite() { (SizeMode::Fill, 0.0) } else { (SizeMode::Fixed, w as f32) };
    bp.height = h as f32;
    *bp.fill_mut() = ws::color(p, k, "fill");
    *bp.border_color_mut() = ws::color(p, k, "border");
    *bp.border_width_mut() = ws::num(p, k, "border_w");
    *bp.radius_mut() = ws::num(p, k, "radius");
    bp.spec.remove("radii");
    *bp.elevation_mut() = ws::num(p, k, "elevation");
    let icon = ws::text(p, k, "icon");
    let from_string = p.bindings.get("icon").is_some_and(|b| b.ty == Some(VarType::String));
    *bp.icon_mut() = if from_string { String::new() } else { icon };
    *bp.icon_size_mut() = ws::num(p, k, "icon_size");
    bp.button_mut().icon_color = match ws::color(p, k, "icon_color") {
        ColorRef::None => ColorRef::theme("Info"),
        c => c,
    };
    bp.button_mut().icon_padding = ws::pad(p, k, "btn_pad");
    bp.button_mut().icon_trailing = false;
    bp.button_mut().disable_options = false;
    bp.button_mut().disable_preview = false;
    bp.padding = if bp.icon().is_empty() { [24.0, 0.0, 24.0, 0.0] } else { [16.0, 0.0, 24.0, 0.0] };
    super::button::build(cx, &b)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    /// A place picked in the preview (a tap: `RtVal.text`) is the button's text, as the app writes the place's name
    /// there; the editor keeps the stored text.
    #[test]
    fn a_place_picked_in_the_preview_names_the_button() {
        let mut p = Project::blank("Places");
        let picker = Node::new(Kind::PlacePicker);
        let (id, stored) = (picker.id, picker.props.text().clone());
        p.pages[0].root.children.push(picker);
        let mut rt = crate::canvas::editor_runtime(&p);
        rt.vals.entry(id).or_default().text = "Location picked".into();
        let texts = |mode| crate::layout::built_texts_and_icons(&p, &rt, mode).0;
        assert!(texts(crate::layout::Mode::Exact).iter().any(|t| t == "Location picked"));
        assert!(texts(crate::layout::Mode::Builder).contains(&stored), "{stored}");
    }

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::PlacePicker).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["buttonWidth"]["bindable"], &props["text"]["default"], &props["maxLines"]["type"]), (&json!("w"), &json!("Select Location"), &json!("integer")));
    }

    /// The agent's size, colours, text, Max Lines and icon reach FullPlacePicker's button; null gives the rows' defaults
    /// back.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Picker");
        let picker = Node::new(Kind::PlacePicker);
        let id = picker.id;
        p.pages[0].root.children.push(picker);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "buttonWidth": "50%", "buttonHeight": 44, "fillColor": "Secondary", "buttonElevation": 2, "borderColor": "#FF5722", "borderWidth": 2,
            "borderRadius": 12, "text": "Where?", "themeStyle": "Body Medium", "maxLines": 1, "buttonIcon": "map", "iconSize": 20, "iconColor": "Primary",
            "iconPadding": [4, 0, 8, 0] })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("FullPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async {{ \
            safeSetState(() => _values['{id}'] = place); }}, defaultText: 'Where?', icon: Icon(Icons.map, color: context.appColors.primary, size: 20.0), \
            buttonOptions: FullButtonOptions(width: MediaQuery.sizeOf(context).width * 0.50, height: 44.0, color: context.appColors.secondary, \
            textStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.info), elevation: 2.0, borderSide: BorderSide(color: Color(0xFFFF5722), \
            width: 2.0), borderRadius: BorderRadius.circular(12.0), iconPadding: EdgeInsetsDirectional.fromSTEB(4.0, 0.0, 8.0, 0.0), maxLines: 1)),")), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["buttonWidth"], &view["props"]["buttonIcon"]), (&json!("50%"), &json!("map")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "buttonIcon": "" })).unwrap();
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("defaultText: 'Where?', icon: null, buttonOptions:"));
        set(&mut p, json!({ "buttonWidth": null, "buttonHeight": null, "fillColor": null, "buttonElevation": null, "borderColor": null, "borderWidth": null, "borderRadius": null,
            "maxLines": null, "buttonIcon": null, "iconSize": null, "iconColor": null, "iconPadding": null })).unwrap();
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("icon: Icon(Icons.place, color: context.appColors.info, size: 16.0), buttonOptions: \
            FullButtonOptions(width: 200.0, height: 40.0, color: context.appColors.primary, textStyle: context.appTextStyles.bodyMedium.override(color: \
            context.appColors.info), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), \
            iconPadding: EdgeInsets.all(0.0))),"));
        let e = set(&mut p, json!({ "iconPadding": "wide" })).unwrap_err();
        assert!(e.contains("\"iconPadding\" can't be \"wide\""), "{e}");
    }

    /// As the original's FlutterFlowPlacePicker (round19/code/PlacePicker.dart): the button picks a place. FullPlacePicker
    /// takes the project's Google Maps API keys, keeps the place chosen as the widget's value (Widget State, a
    /// GooglePlace) and shows its name; it searches Google's Places API (New) over http. Without a key: no issue.
    #[test]
    fn the_button_picks_a_place_with_the_projects_keys() {
        use crate::bindings::{Binding, Source};
        let mut p = Project::blank("Picker");
        let picker = Node::new(Kind::PlacePicker);
        let id = picker.id;
        let mut text = Node::new(Kind::Text);
        let mut value = Binding::new(Source::WidgetState, id.to_string());
        value.page = Some(id);
        text.props.bindings.insert("text".into(), value);
        p.pages[0].root.children = vec![picker, text];
        let rules = |p: &Project| super::rules(p, &p.pages[0].root.children[0]);
        // No issue without a key, as the original (82-placepicker/01: « No issues »).
        assert!(rules(&p).is_empty());
        for (key, value) in [(crate::project_setting::maps::IOS, "ios-key"), (crate::project_setting::maps::ANDROID, " android-key "), (crate::project_setting::maps::WEB, "web-'key")] { key.set(&mut p, value); }
        assert!(rules(&p).is_empty());
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("FullPlacePicker(iOSGoogleMapsApiKey: 'ios-key', androidGoogleMapsApiKey: 'android-key', webGoogleMapsApiKey: 'web-\\'key', \
            onSelect: (place) async {{ safeSetState(() => _values['{id}'] = place); }}, defaultText: 'Select Location', icon: Icon(Icons.place, color: \
            context.appColors.info, size: 16.0), buttonOptions: FullButtonOptions(width: 200.0, height: 40.0, color: context.appColors.primary, ")), "{code}");
        assert!(!code.contains("onPressed: () async {}"), "{code}");
        // The place is the widget's value: a GooglePlace read from `_values`.
        assert_eq!(crate::variable_sources::value_type(Kind::PlacePicker), Some(crate::model::VarType::GooglePlace));
        assert!(code.contains(&format!("(_values['{id}'] ?? null)")), "{code}");
        let widgets = crate::codegen::widgets_file(&p).text;
        assert!(widgets.contains("class FullPlacePicker extends StatefulWidget") && widgets.contains("class Place {"), "{widgets}");
        assert!(widgets.contains("Uri.https('places.googleapis.com', '/v1/places:autocomplete')") && widgets.contains("'X-Goog-Api-Key': widget.apiKey"));
        assert!(widgets.contains("text: _selected ?? widget.defaultText, icon: widget.icon, options: widget.buttonOptions"));
        assert!(widgets.contains("import 'package:http/http.dart' as http;\n") && widgets.contains("import '/core/lat_lng.dart';\n"), "{widgets}");
        // http without the API Call helper.
        assert!(!widgets.contains("class ApiClient "), "{widgets}");
        assert!(crate::codegen::pubspec(&p).text.contains("  http: ^1.2.2\n"));
    }

    /// The ⚙ of Width and Height reach FullButtonOptions as doubles; an emptied Width is the row's 200; Text Align and Text
    /// Overflow Replacement are FullButtonOptions' textAlign and textOverflow.
    #[test]
    fn size_variables_align_and_overflow_are_exported() {
        let mut p = Project::blank("Picker");
        p.app_state.push(crate::model::Variable::new("value", crate::model::VarType::Integer, "4"));
        let mut picker = Node::new(Kind::PlacePicker);
        picker.props.bindings.insert("h".into(), serde_json::from_value(json!({ "source": "AppState", "name": "value" })).unwrap());
        picker.props.spec.insert("w".into(), String::new());
        *picker.props.text_align_mut() = crate::model::TextAlignment::Center;
        *picker.props.text_overflow_mut() = Some(crate::model::TextOverflowMode::Ellipsis);
        p.pages[0].root.children.push(picker);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("buttonOptions: FullButtonOptions(width: 200.0, height: (value).toDouble(), color:"), "{code}");
        assert!(code.contains("iconPadding: EdgeInsets.all(0.0), textAlign: TextAlign.center, textOverflow: TextOverflow.ellipsis)),"), "{code}");
    }

    /// Decided 17/11, as the original (its panel has no Styling row): italic, underline and strikethrough aren't
    /// exported nor props of the agent; a picker that has them keeps them stored.
    #[test]
    fn italic_underline_and_strikethrough_are_neither_exported_nor_props() {
        let mut p = Project::blank("Picker");
        let mut picker = Node::new(Kind::PlacePicker);
        let id = picker.id;
        *picker.props.italic_mut() = true;
        *picker.props.underline_mut() = true;
        picker.props.button_mut().strikethrough = true;
        p.pages[0].root.children.push(picker);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("textStyle: context.appTextStyles.titleSmall.override(color: context.appColors.info), elevation:"), "{code}");
        assert!(!code.contains("FontStyle.italic") && !code.contains("TextDecoration"), "{code}");
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::PlacePicker).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert!(["italic", "underline", "lineThrough"].iter().all(|k| !props.contains_key(*k)), "{props:?}");
        let names = crate::widgets::agent_names(Kind::PlacePicker);
        assert!(["italic", "underline", "lineThrough"].iter().all(|k| !names.iter().any(|n| n == k)), "{names:?}");
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "text": "Where?" })).unwrap();
        let kept = &p.pages[0].root.find(id).unwrap().props;
        assert!(kept.italic() && kept.underline() && kept.button().strikethrough);
    }
}

/// Place picker label when nothing is picked (template 0x45128e5: `defaultText ?? 'Search places'`).
/// right/strips/placepicker: "Select Location".
pub const NEW_TEXT: &str = "Select Location";
