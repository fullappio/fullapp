//! CountController in the widget registry (PLAN_MIGRATION.md, phase 4, family 3): the export's
//! FlutterFlowCountController in a Container (Container Properties), its count kept in `_ffValues`
//! (crate::widgets::value): the step and limits, the decrement / increment icons and colours, the count's text style
//! (the text block's props, shared with Text: crate::widgets::text) and the content padding.
//!
//! Older projects kept the limits in the stored `min` / `max` behind `limit`: they are exported while Minimum and
//! Maximum are unset, and the panel moves them there when edited. An icon from a String variable keeps the icon set.

use super::panel::{Cell, Editor, PanelCtx, Row};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{color_from, color_value, from, icon::ICON_HELP, value, PropSpec, PropType, WidgetSpec};
use crate::app::MUTED;
use crate::codegen::{color, edge, Gen};
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node, TextAlignment, VarType};
use crate::right::{color_chip, number_box, optional_box, sub_section, switch_line};
use egui::{RichText, Ui};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::CountController,
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &["limit", "min", "max"],
    description: "A count with decrement and increment buttons in a box, between optional limits; the page keeps the count and its On Changed actions run on each change. count can come from an Integer variable (binding \"value\").",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

/// A limit (Minimum, Maximum): unset or a whole number.
macro_rules! limit {
    ($name:literal, $label:literal, $key:literal, $field:ident) => {
        PropSpec { name: $name, label: $label, ty: PropType::Number, optional: true, help: "null for none", binding: Some($key), fields: &[concat!("form.", stringify!($field))],
            get: |p| json!(p.form().$field), set: |p, v| { p.form_mut().$field = from($name, v)?; Ok(()) } }
    };
}

/// An icon of the buttons.
macro_rules! button_icon {
    ($name:literal, $label:literal, $key:literal, $field:ident) => {
        PropSpec { name: $name, label: $label, ty: PropType::Text, optional: false, help: ICON_HELP, binding: Some($key), fields: &[concat!("form.", stringify!($field))],
            get: |p| json!(p.form().$field), set: |p, v| { p.form_mut().$field = from($name, v)?; Ok(()) } }
    };
}

/// A colour of the buttons.
macro_rules! button_color {
    ($name:literal, $label:literal, $help:literal, $key:literal, $field:ident) => {
        PropSpec { name: $name, label: $label, ty: PropType::Color, optional: true, help: $help, binding: Some($key), fields: &[concat!("form.", stringify!($field))],
            get: |p| color_value(&p.form().$field), set: |p, v| { p.form_mut().$field = color_from($name, v)?; Ok(()) } }
    };
}

static PROPS: [PropSpec; 30] = [
    // Not `value`: Flutter's name for the count.
    PropSpec { name: "count", label: "Initial Count", ty: PropType::Number, optional: false,
        help: "Flutter's count: the count at the start (and in the editor) when it has no variable; the page then keeps it (a whole number)",
        binding: Some("value"), fields: &["value"], get: |p| json!(p.value()), set: |p, v| { *p.value_mut() = from("count", v)?; Ok(()) } },
    // Not `step`: the name Flutter gives it.
    PropSpec { name: "stepSize", label: "Step Size", ty: PropType::Integer, optional: false, help: "a whole number; less than 1 counts by 1", binding: None, fields: &["step"],
        get: |p| value::whole(p.step()), set: |p, v| { *p.step_mut() = from("stepSize", v)?; Ok(()) } },
    limit!("minimum", "Minimum", "count_min", count_min),
    limit!("maximum", "Maximum", "count_max", count_max),
    button_icon!("decrementIcon", "Decrement Icon", "decrement_icon", decrement_icon),
    button_icon!("incrementIcon", "Increment Icon", "increment_icon", increment_icon),
    PropSpec { name: "iconSize", label: "Icon Size", ty: PropType::Number, optional: false, help: "both icons' size", binding: Some("control_icon_size"), fields: &["form.control_icon_size"],
        get: |p| json!(p.form().control_icon_size), set: |p, v| { p.form_mut().control_icon_size = from("iconSize", v)?; Ok(()) } },
    button_color!("decrementColor", "Decrement Icon › Icon Color", "", "decrement_color", decrement_color),
    button_color!("incrementColor", "Increment Icon › Icon Color", "", "increment_color", increment_color),
    button_color!("disabledColor", "Disabled Icon Color", "an icon at its limit", "disabled_icon_color", disabled_icon_color),
    PropSpec { help: "Flutter's textStyle: a theme text style; empty for Title Large", ..THEME_STYLE },
    PropSpec { help: "the count's colour", ..COLOR },
    FONT_SIZE,
    FONT_WEIGHT,
    BOLD,
    FONT_FAMILY,
    ITALIC,
    UNDERLINE,
    LINE_THROUGH,
    LETTER_SPACING,
    LINE_HEIGHT,
    PropSpec { help: "the count's alignment (textAlign)", ..TEXT_ALIGN },
    PropSpec { help: "the count's overflow (overflow)", ..OVERFLOW },
    SHADOWS,
    PropSpec { name: "contentPadding", label: "Content Padding", ty: PropType::Object, optional: false, help: "around the count, between the buttons: [start, top, end, bottom]", binding: None,
        fields: &["form.content_padding"], get: |p| json!(p.form().content_padding), set: |p, v| { p.form_mut().content_padding = from("contentPadding", v)?; Ok(()) } },
    // Container Properties. Not `fill`, `border_color`, `border_width` nor `radius`: Flutter's names (the box's
    // BoxDecoration).
    PropSpec { name: "fillColor", label: "Fill Color", ty: PropType::Color, optional: true, help: "the box's colour; null for Secondary Background", binding: Some("fill"), fields: &["fill"],
        get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("fillColor", v)?; Ok(()) } },
    PropSpec { name: "borderColor", label: "Border Color", ty: PropType::Color, optional: true, help: "null for none", binding: Some("border_color"), fields: &["border_color"],
        get: |p| color_value(p.border_color()), set: |p, v| { *p.border_color_mut() = color_from("borderColor", v)?; Ok(()) } },
    PropSpec { name: "borderWidth", label: "Border Width", ty: PropType::Number, optional: false, help: "", binding: None, fields: &["border_width"],
        get: |p| json!(p.border_width()), set: |p, v| { *p.border_width_mut() = from("borderWidth", v)?; Ok(()) } },
    PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: false, help: "every corner", binding: None, fields: &["radius"],
        get: |p| json!(p.radius()), set: |p, v| { *p.radius_mut() = from("borderRadius", v)?; Ok(()) } },
    PropSpec { name: "elevation", label: "Elevation", ty: PropType::Number, optional: false, help: "the box's shadow", binding: Some("elevation"), fields: &["elevation"],
        get: |p| json!(p.elevation()), set: |p, v| { *p.elevation_mut() = from("elevation", v)?; Ok(()) } },
];

/// right/counterbutton (right/strips/counterbutton): Initial Count ⚙ | Step Size, Minimum ⚙ | Maximum ⚙; the Style
/// Properties (each icon ⚙ with its Icon Size ⚙ | Icon Color ⚙, Disabled Icon Color ⚙), the Count Text Style (the text
/// block) with Content Padding, the Container Properties, each a sub-section of its own.
static PANEL: [Row; 4] = [
    Row::Editor(Editor::Custom(count_limits)),
    Row::Editor(Editor::Custom(style_properties)),
    Row::Editor(Editor::Custom(|ui, ctx| {
        crate::right::text_block(ui, ctx.kind, ctx.id, ctx.props, ctx.theme, ctx.bindings, ctx.choices, Some("Count Text Style"));
        crate::right::padding_editor_labeled(ui, Some("Content\nPadding"), &mut ctx.props.form_mut().content_padding, ctx.spacing_tokens);
    })),
    Row::Editor(Editor::Custom(container)),
];

/// The Container Properties' rows: Width | Height ⚙, Fill Color ⚙ | Border Color ⚙, the corners, Elevation ⚙ | Border
/// Width, and Gradient (off, unavailable).
static CONTAINER_ROWS: [Row; 5] = [
    Row::Editor(Editor::Size),
    Row::Columns([Cell::property("Fill Color", Editor::Color("fillColor", "cc-fill", "")), Cell::property("Border Color", Editor::Color("borderColor", "cc-border", ""))]),
    Row::Editor(Editor::Custom(|ui, ctx| {
        let p = &mut *ctx.props;
        let mut radius = Some([p.radius(); 4]);
        crate::right::corner_radius_editor(ui, ("cc-radius", ctx.id), &mut radius);
        *p.radius_mut() = radius.map(|r| r[0]).unwrap_or(0.0);
    })),
    Row::Columns([Cell::property("Elevation", Editor::Value("elevation", "cc-elev")), Cell::property("Border Width", Editor::Value("borderWidth", "cc-bw"))]),
    Row::Editor(Editor::Custom(|ui, _| {
        ui.add_enabled_ui(false, |ui| { let mut g = false; switch_line(ui, "Gradient", false, &mut g); }).response.on_disabled_hover_text("Gradients aren't part of this version.");
    })),
];

/// Initial Count ⚙ | Step Size (whole numbers, as the original shows them: right/live/counterbutton-0), then Minimum ⚙
/// | Maximum ⚙ (empty while unset); the older projects' limits show there and move to them when edited.
fn count_limits(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let (b, ch) = (&mut *ctx.bindings, ctx.choices);
    let p = &mut *ctx.props;
    // Edited as copies (several of the kind's values at once), written back when changed.
    let (mut form_v, mut value_v, mut step_v) = (p.form().clone(), p.value(), p.step());
    let (f, value, step) = (&mut form_v, &mut value_v, &mut step_v);
    ui.columns(2, |cols| {
        crate::bindings::row_keyed(&mut cols[0], "Initial Count", id, "value", VarType::Integer, b, ch, |ui| { int_box(ui, ("cc-count", id), value); });
        cols[1].label(RichText::new("Step Size").color(MUTED).size(12.5));
        int_box(&mut cols[1], ("cc-step", id), step);
    });
    let legacy = p.limit() && f.count_min.is_none() && f.count_max.is_none();
    let (mut min, mut max) = if legacy { (Some(p.min()), Some(p.max())) } else { (f.count_min, f.count_max) };
    let before = (min, max);
    ui.columns(2, |cols| {
        crate::bindings::row_keyed(&mut cols[0], "Minimum", id, "count_min", VarType::Integer, b, ch, |ui| optional_box(ui, ("cc-min", id), &mut min));
        crate::bindings::row_keyed(&mut cols[1], "Maximum", id, "count_max", VarType::Integer, b, ch, |ui| optional_box(ui, ("cc-max", id), &mut max));
    });
    if (min, max) != before { f.count_min = min; f.count_max = max; *p.limit_mut() = false; }
    if form_v != *p.form() { *p.form_mut() = form_v; }
    if value_v != p.value() { *p.value_mut() = value_v; }
    if step_v != p.step() { *p.step_mut() = step_v; }
}

/// "Style Properties": each icon ⚙ (clearable) with Icon Size ⚙ | Icon Color ⚙, then Disabled Icon Color ⚙.
fn style_properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    if !sub_section(ui, ctx.query, "Style Properties") { return; }
    let (id, theme, custom_icons) = (ctx.id, ctx.theme, ctx.custom_icons);
    let (b, ch) = (&mut *ctx.bindings, ctx.choices);
    let f = ctx.props.form_mut();
    for (title, icon, color, salt, icon_key, color_key) in [("Decrement Icon", &mut f.decrement_icon, &mut f.decrement_color, "dec", "decrement_icon", "decrement_color"), ("Increment Icon", &mut f.increment_icon, &mut f.increment_color, "inc", "increment_icon", "increment_color")] {
        crate::bindings::row_keyed(ui, title, id, icon_key, VarType::String, b, ch, |ui| { crate::icon_picker::button_clearable(ui, ("cc-icon", salt, id), icon, custom_icons); });
        let size = &mut f.control_icon_size;
        ui.columns(2, |cols| {
            crate::bindings::row_keyed(&mut cols[0], "Icon Size", id, "control_icon_size", VarType::Double, b, ch, |ui| { number_box(ui, ("cc-icon-size", salt, id), size); });
            crate::bindings::row_keyed(&mut cols[1], "Icon Color", id, color_key, VarType::Color, b, ch, |ui| color_chip(ui, ("cc-icon-color", salt, id), color, theme, ColorRef::None));
        });
    }
    ui.columns(2, |cols| {
        crate::bindings::row_keyed(&mut cols[0], "Disabled Icon Color", id, "disabled_icon_color", VarType::Color, b, ch, |ui| color_chip(ui, ("cc-disabled", id), &mut f.disabled_icon_color, theme, ColorRef::None));
    });
}

fn container(ui: &mut Ui, ctx: &mut PanelCtx) {
    if sub_section(ui, ctx.query, "Container Properties") {
        super::panel::draw(ui, &CONTAINER_ROWS, ctx);
    }
}

/// A whole number kept in a float field, shown without decimals.
fn int_box(ui: &mut Ui, id: impl std::hash::Hash, value: &mut f32) -> bool {
    let key = ui.make_persistent_id(("int-box", id));
    let mut text: String = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| format!("{}", value.round() as i64));
    let response = ui.add_sized([ui.available_width().min(160.0), 30.0], egui::TextEdit::singleline(&mut text).vertical_align(egui::Align::Center));
    let mut changed = false;
    if response.changed() { if let Ok(v) = text.trim().parse::<i64>() { *value = v as f32; changed = true; } }
    if response.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
    changed
}

/// The counter in its box (right/counterbutton): `Container(…, child:`, then FlutterFlowCountController on one line
/// (the count, updateCount keeping it then running the actions, the step, the limits, the icons, their size and
/// colours, the text style, the content padding), then `),`.
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = p.form();
    let bound = |key: &str| crate::bindings::dart_value(g.project, p, key);
    let count = bound("value").map(|v| format!("({v}).toInt()")).unwrap_or_else(|| format!("(_ffValues['{}'] as int?) ?? {}", n.id, p.value() as i64));
    let (head, body) = value::on_changed(g, n, "c");
    // Minimum / Maximum, or their variables, or the older projects' limits.
    let minimum = bound("count_min").or_else(|| f.count_min.or(p.limit().then_some(p.min())).map(|v| (v as i64).to_string()));
    let maximum = bound("count_max").or_else(|| f.count_max.or(p.limit().then_some(p.max())).map(|v| (v as i64).to_string()));
    let mut counter = Call::new(g.names.count_controller).one_line()
        .arg("count", count)
        .arg_callback("updateCount", head, body)
        .arg("stepSize", (p.step().max(1.0) as i64).to_string());
    if let Some(v) = minimum { counter = counter.arg("minimum", v); }
    if let Some(v) = maximum { counter = counter.arg("maximum", v); }
    let counter = counter
        // An icon from a String variable keeps the icon set (Gen::bound_icon).
        .arg("decrementIcon", g.bound_icon(p, "decrement_icon", &f.decrement_icon))
        .arg("incrementIcon", g.bound_icon(p, "increment_icon", &f.increment_icon))
        .arg("iconSize", format!("{:.1}", g.number(p, "control_icon_size", f.control_icon_size)))
        .arg("decrementColor", g.bound_color(p, "decrement_color", &f.decrement_color))
        .arg("incrementColor", g.bound_color(p, "increment_color", &f.increment_color))
        .arg("disabledColor", g.bound_color(p, "disabled_icon_color", &f.disabled_icon_color))
        .arg("textStyle", g.text_style_code(p, if p.style().is_empty() { "Title Large" } else { p.style() }))
        // Count Text Style's Text Align and Text Overflow Replacement, on the count's Text.
        .arg_if(p.text_align() != TextAlignment::Start, "textAlign", || format!("TextAlign.{}", match p.text_align() { TextAlignment::Center => "center", TextAlignment::End => "end", _ => "justify" }))
        .arg_if(p.text_overflow().is_some(), "overflow", || p.text_overflow().map(|m| m.dart()).unwrap_or_default().to_string())
        .arg("contentPadding", edge(&f.content_padding));
    // Container Properties (right/strips/counterbutton): the box around the controller, Border Color and Elevation
    // from their variables when they have some.
    let fill = if *p.fill() == ColorRef::None { color(g.names, &ColorRef::theme("Secondary Background")) } else { g.bound_color(p, "fill", p.fill()) };
    let border = if *p.border_color() == ColorRef::None && !p.bindings.contains_key("border_color") { "Colors.transparent".to_string() } else { g.bound_color(p, "border_color", p.border_color()) };
    let shadow = match crate::bindings::dart_value(g.project, p, "elevation") {
        Some(_) => {
            let e = g.number(p, "elevation", p.elevation());
            Some(format!("[BoxShadow(blurRadius: {e} * 2, color: Color(0x33000000), offset: Offset(0, {e}))]"))
        }
        None => (p.elevation() > 0.0).then(|| format!("[BoxShadow(blurRadius: {:.1}, color: Color(0x33000000), offset: Offset(0, {:.1}))]", p.elevation() * 2.0, p.elevation())),
    };
    let decoration = Call::new("BoxDecoration")
        .arg("color", fill)
        .arg("borderRadius", format!("BorderRadius.circular({:.1})", p.radius()))
        .arg("border", format!("Border.all(color: {border}, width: {:.1})", p.border_width()))
        .arg_if(shadow.is_some(), "boxShadow", || shadow.clone().unwrap_or_default());
    Call::new("Container")
        .inline(format!("width: {}", g.dimension(p, "width", p.width_mode, p.width).unwrap_or("120.0".into())))
        .inline(format!("height: {}", g.dimension(p, "height", p.height_mode, p.height).unwrap_or("40.0".into())))
        .inline(format!("decoration: {}", decoration.flat()))
        .child_inline(counter)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::FLUTTERFLOW, Kind::CountController).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["count"]["default"], json!(0.0));
        assert_eq!(props["count"]["bindable"], json!("value"));
        assert_eq!(props["stepSize"]["default"], json!(1));
        assert_eq!(props["minimum"]["default"], serde_json::Value::Null);
        assert_eq!(props["decrementIcon"]["default"], json!("remove_rounded"));
        assert_eq!(props["themeStyle"]["default"], json!("Title Large"));
        assert_eq!(props["fontWeight"]["default"], json!(600));
        assert_eq!(props["fillColor"]["default"], json!("Secondary Background"));
        assert_eq!(props["contentPadding"]["default"], json!([12.0, 0.0, 12.0, 0.0]));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("CountController");
        let counter = Node::new(Kind::CountController);
        let id = counter.id;
        p.pages[0].root.children.push(counter);
        let set = json!({ "count": 3, "stepSize": 2, "minimum": 1, "maximum": 9, "decrementIcon": "arrow_back", "incrementIcon": "arrow_forward", "iconSize": 18, "decrementColor": "#FF5722",
            "incrementColor": "Secondary", "disabledColor": null, "themeStyle": "Title Medium", "fontSize": 18, "contentPadding": [8, 2, 8, 2], "fillColor": null, "borderColor": "Primary",
            "borderWidth": 1.5, "borderRadius": 12, "elevation": 3 });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.step(), n.props.form().count_min, n.props.radius()), (2.0, Some(1.0), 12.0));
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let expected = format!("            Container(width: 120.0, height: 40.0, decoration: BoxDecoration(color: FlutterFlowTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(12.0), border: Border.all(color: FlutterFlowTheme.of(context).primary, width: 1.5), boxShadow: [BoxShadow(blurRadius: 6.0, color: Color(0x33000000), offset: Offset(0, 3.0))]), child:\n              FlutterFlowCountController(count: (_ffValues['{id}'] as int?) ?? 3, updateCount: (c) async {{\nsafeSetState(() {{ _ffValues['{id}'] = c; }});\n}}, stepSize: 2, minimum: 1, maximum: 9, decrementIcon: Icons.arrow_back, incrementIcon: Icons.arrow_forward, iconSize: 18.0, decrementColor: Color(0xFFFF5722), incrementColor: FlutterFlowTheme.of(context).secondary, disabledColor: Colors.transparent, textStyle: FlutterFlowTheme.of(context).titleMedium.override(color: FlutterFlowTheme.of(context).primary, fontSize: 18.0, fontWeight: FontWeight.w600), contentPadding: EdgeInsetsDirectional.fromSTEB(8.0, 2.0, 8.0, 2.0)),\n            ),\n");
        assert!(code.contains(&expected), "{code}");
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "minimum": "one" }) }).is_err());
    }

    fn bug_code(nodes: Vec<Node>) -> (String, String) {
        let mut p = Project::blank("Bugs");
        p.app_state.push(crate::model::Variable::new("value", crate::model::VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("tint", crate::model::VarType::Color, "#FF5722"));
        p.pages[0].root.children = nodes;
        (crate::codegen::page_file(&p, &p.pages[0]).text, crate::codegen::widgets_file(&p).text)
    }

    /// The ⚙ of Border Color and Elevation are exported (bug: shown and saved, never exported).
    #[test]
    fn the_border_color_and_elevation_variables_are_exported() {
        let mut counter = Node::new(Kind::CountController);
        for (key, name, ty) in [("border_color", "tint", "Color"), ("elevation", "value", "Double")] {
            counter.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        let (code, _) = bug_code(vec![counter]);
        assert!(code.contains("border: Border.all(color: FFAppState().tint, width: 2.0), boxShadow: [BoxShadow(blurRadius: (FFAppState().value).toDouble() * 2, color: Color(0x33000000), offset: Offset(0, (FFAppState().value).toDouble()))]"), "{code}");
    }

    /// Text Align and Text Overflow Replacement of Count Text Style are exported (bug: shown and saved, never
    /// exported).
    #[test]
    fn the_counts_text_align_and_overflow_are_exported() {
        let mut counter = Node::new(Kind::CountController);
        *counter.props.text_align_mut() = crate::model::TextAlignment::Center;
        *counter.props.text_overflow_mut() = Some(crate::model::TextOverflowMode::Ellipsis);
        let (code, widgets) = bug_code(vec![counter]);
        assert!(code.contains("textAlign: TextAlign.center, overflow: TextOverflow.ellipsis,"), "{code}");
        assert!(widgets.contains("Text('$count', style: widget.textStyle, textAlign: widget.textAlign, overflow: widget.overflow)"), "{widgets}");
    }
}

/// `code()` lowered (conception § 3.5, step 6): `Container(width, height, decoration)` › FlutterFlowCountController
/// as flutter_flow_widgets.dart builds it: `Padding(contentPadding)` › `Row(min, [IconButton, Text(count),
/// IconButton])`. An IconButton is 48 × 48 on a phone (Material 3, `_InputPadding`), its icon drawn by `paint`.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose::{self, ContainerSpec};
    use crate::layout::forms::{self as f, Dart};
    let d = Dart::parse(&code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let counter = d.child().unwrap_or_default();
    let count = f::rt_val(cx, n).and_then(|v| v.num).unwrap_or(n.props.value()) as i64;
    let icon = counter.num("iconSize").unwrap_or(24.0);
    let size = f::icon_button_size(cx, icon);
    let minus = f::painted_leaf(cx, n, size, 0, "IconButton");
    let label = f::dart_text(cx, counter.get("textStyle").unwrap_or(""), &count.to_string(), crate::layout::style::BODY_MEDIUM);
    let plus = f::painted_leaf(cx, n, size, 1, "IconButton");
    // The buttons a tap presses in the preview: decrement, increment.
    cx.part(n.id, minus);
    cx.part(n.id, plus);
    let row = f::row_min(cx, &[minus, label, plus]);
    let padding = counter.get("contentPadding").and_then(f::dart_edges).unwrap_or(crate::layout::geom::Edges::ltrb(12.0, 0.0, 12.0, 0.0));
    let inner = compose::padding(&mut cx.tree, padding, Some(row));
    let spec = ContainerSpec {
        width: d.get("width").and_then(|v| f::dart_len(cx, v)),
        height: d.get("height").and_then(|v| f::dart_len(cx, v)),
        decoration: d.get("decoration").map(|v| f::dart_box_decoration(cx, v)),
        child: Some(inner),
        ..ContainerSpec::default()
    };
    compose::container(&mut cx.tree, spec)
}

/// The decrement (part 0) or increment (part 1) icon of a CountController, centred in its IconButton.
pub fn paint(r: &crate::render::Renderer, n: &Node, part: u8, rect: egui::Rect) {
    let f = n.props.form();
    let (name, color) = if part == 0 { (&f.decrement_icon, &f.decrement_color) } else { (&f.increment_icon, &f.increment_color) };
    let size = f.control_icon_size.max(1.0) * r.s;
    let at = egui::Rect::from_center_size(rect.center(), egui::vec2(size, size));
    super::list_tile::paint_icon(r, name, at, r.color(color));
}
