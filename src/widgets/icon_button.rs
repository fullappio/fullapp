//! IconButton in the widget registry (PLAN_MIGRATION.md, phase 4, family 2): FlutterFlowIconButton, its icon as an
//! Icon's (crate::widgets::icon). Its panel has a section after its own (Icon Properties) and the loading, Disable
//! and hover rows.
//!
//! "Has no action" stays a shared rule (crate::widgets::rules::missing_action, with Button), checked by
//! `project_issues` at its place.

use super::icon::{icon_call, ICON_HELP};
use super::panel::{Cell, Editor, PanelCtx, Row, Section};
use super::{color_from, color_value, from, set_width_value, width_value, PropSpec, PropType, WidgetSpec};
use crate::codegen::{color, Gen};
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node, Trigger, VarType};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::IconButton,
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A round-cornered button showing an icon, exported as Flutter's Material › InkWell › icon («icon_button» when it keeps a hover fill or a loading spinner); its On Tap actions run on onPressed.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &SECTIONS,
    build: Some(build),
};

/// A colour prop of the button's own (`disabledColor`…): no ⚙.
macro_rules! button_color {
    ($name:literal, $label:literal, $help:literal, $field:ident) => {
        PropSpec { name: $name, label: $label, ty: PropType::Color, optional: true, help: $help, binding: None, fields: &[concat!("button.", stringify!($field))],
            get: |p| color_value(&p.button().$field), set: |p, v| { p.button_mut().$field = color_from($name, v)?; Ok(()) } }
    };
}

static PROPS: [PropSpec; 15] = [
    PropSpec { name: "icon", label: "Icon", ty: PropType::Text, optional: false, help: ICON_HELP, binding: Some("icon"), fields: &["icon"],
        get: |p| json!(p.icon()), set: |p, v| { *p.icon_mut() = from("icon", v)?; Ok(()) } },
    PropSpec { name: "iconSize", label: "Icon Size", ty: PropType::Number, optional: false, help: "", binding: Some("icon_size"), fields: &["icon_size"],
        get: |p| json!(p.icon_size()), set: |p, v| { *p.icon_size_mut() = from("iconSize", v)?; Ok(()) } },
    // Not `color`: the button has no colour of its own; this is its icon's (stored in `color`).
    PropSpec { name: "iconColor", label: "Icon Color", ty: PropType::Color, optional: true, help: "the icon's colour", binding: Some("color"), fields: &["color"],
        get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("iconColor", v)?; Ok(()) } },
    PropSpec { name: "buttonSize", label: "Button Size", ty: PropType::Number, optional: false, help: "its width and height, a number or \"<n>%\" of the screen's width",
        binding: Some("width"), fields: &["width", "spec.width_unit"], get: width_value, set: |p, v| set_width_value(p, "buttonSize", v) },
    PropSpec { name: "fillColor", label: "Fill Color", ty: PropType::Color, optional: true, help: "", binding: Some("fill"), fields: &["fill"],
        get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("fillColor", v)?; Ok(()) } },
    PropSpec { name: "borderColor", label: "Border Color", ty: PropType::Color, optional: true, help: "null for no border", binding: Some("border_color"), fields: &["border_color"],
        get: |p| color_value(p.border_color()), set: |p, v| { *p.border_color_mut() = color_from("borderColor", v)?; Ok(()) } },
    PropSpec { name: "borderWidth", label: "Border Width", ty: PropType::Number, optional: false, help: "0 for no border", binding: Some("border_width"), fields: &["border_width"],
        get: |p| json!(p.border_width()), set: |p, v| { *p.border_width_mut() = from("borderWidth", v)?; Ok(()) } },
    PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: false, help: "", binding: Some("radius"), fields: &["radius"],
        get: |p| json!(p.radius()), set: |p, v| { *p.radius_mut() = from("borderRadius", v)?; Ok(()) } },
    PropSpec { name: "showLoadingIndicator", label: "Show Loading Indicator", ty: PropType::Bool, optional: false, help: "a spinner while the actions run", binding: Some("show_loading"), fields: &["form.loading"],
        get: |p| json!(p.form().loading), set: |p, v| { p.form_mut().loading = from("showLoadingIndicator", v)?; Ok(()) } },
    PropSpec { name: "disabled", label: "Disable", ty: PropType::Bool, optional: false, help: "the button doesn't react, in its disabled colours", binding: None, fields: &["button.disable_options"],
        get: |p| json!(p.button().disable_options), set: |p, v| { p.button_mut().disable_options = from("disabled", v)?; Ok(()) } },
    button_color!("disabledColor", "Disabled Color", "with disabled", disabled_color),
    button_color!("disabledIconColor", "Disabled Icon Color", "with disabled", disabled_text_color),
    PropSpec { name: "hoverStyle", label: "Button Hover Style", ty: PropType::Bool, optional: false, help: "use hoverColor and hoverIconColor under the pointer", binding: None, fields: &["button.hover_style"],
        get: |p| json!(p.button().hover_style), set: |p, v| { p.button_mut().hover_style = from("hoverStyle", v)?; Ok(()) } },
    button_color!("hoverColor", "Hover Color", "with hoverStyle", hover_color),
    button_color!("hoverIconColor", "Hover Icon Color", "with hoverStyle", hover_text_color),
];

/// Button Default Style (right/iconbutton, right/strips/iconbutton): Button Size ⚙ with PX | % and ∞, Fill Color ⚙,
/// Border Color ⚙ | Border Width ⚙, Border Radius ⚙.
static PANEL: [Row; 4] = [
    Row::Editor(Editor::Custom(button_size)),
    Row::Columns([Cell::bound("Fill Color", "fill", VarType::Color, Editor::Color("fillColor", "ibf", "")), Cell::none()]),
    Row::Columns([
        Cell::bound("Border Color", "border_color", VarType::Color, Editor::Color("borderColor", "ibb", "")),
        Cell::bound("Border Width", "border_width", VarType::Double, Editor::Number("borderWidth", "ib-bw")),
    ]),
    Row::Columns([Cell::bound("Border Radius", "radius", VarType::Double, Editor::Number("borderRadius", "ib-radius")), Cell::none()]),
];

/// "Icon Properties ⚙" with the icon, Icon Size ⚙ | Icon Color ⚙; then Show Loading Indicator ⚙, Disable and Button
/// Hover Style with their colours (right/strips/iconbutton).
static SECTIONS: [Section; 2] = [
    Section::Titled("Icon Properties", "icon size color", &[
        Row::TitleBinding("Icon", "icon", VarType::String),
        Row::Labeled("Icon", "", Editor::Icon("icon", "icon-button")),
        Row::Columns([
            Cell::bound("Icon Size", "icon_size", VarType::Double, Editor::Number("iconSize", "ib-icon-size")),
            Cell::bound("Icon Color", "color", VarType::Color, Editor::Color("iconColor", "ibc", "")),
        ]),
    ]),
    Section::Untitled("Show Loading Indicator Disable Button Hover Style", &[
        Row::Space(4.0),
        Row::BoundSwitch("Show Loading Indicator", "show_loading", VarType::Boolean, "showLoadingIndicator"),
        Row::Separator,
        Row::BoldSwitch("disabled", "Disable"),
        Row::When(|p| p.button().disable_options, &[Row::Columns([
            Cell::property("Disabled Color", Editor::Color("disabledColor", "ibdc", "")),
            Cell::property("Disabled Icon Color", Editor::Color("disabledIconColor", "ibdi", "")),
        ])]),
        Row::Separator,
        Row::BoldSwitch("hoverStyle", "Button Hover Style"),
        Row::When(|p| p.button().hover_style, &[Row::Columns([
            Cell::property("Hover Color", Editor::Color("hoverColor", "ibhc", "")),
            Cell::property("Hover Icon Color", Editor::Color("hoverIconColor", "ibhi", "")),
        ])]),
        Row::Separator,
    ]),
];

/// Button Size ⚙ with PX | % and ∞ (∞ isn't kept).
fn button_size(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    super::panel::width_cell(ui, ctx, "ib-size", "Button Size");
}

/// The IconButton for a call written at `ind`: Flutter's widgets (`standard_code`), else `FullIconButton` when it
/// keeps a state Flutter's don't (hover fill, spinner, a fill from a variable), its On Tap actions in onPressed (the
/// last argument).
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let b = p.button();
    let acts: Vec<crate::model::Action> = n.flows.iter().filter(|f| f.trigger == Trigger::OnTap).flat_map(|f| f.actions.clone()).collect();
    if let Some(c) = standard_code(g, n, ind, &acts) { return c; }
    let mut c = Call::new(g.names.icon_button)
        .arg_if(*p.border_color() != ColorRef::None || p.bindings.contains_key("border_color"), "borderColor", || g.bound_color(p, "border_color", p.border_color()))
        .arg_if(p.border_width() > 0.0 || p.bindings.contains_key("border_width"), "borderWidth", || format!("{:.1}", g.number(p, "border_width", p.border_width())))
        .arg_if(b.disable_options && b.disabled_color != ColorRef::None, "disabledColor", || color(g.names, &b.disabled_color))
        .arg_if(b.disable_options && b.disabled_text_color != ColorRef::None, "disabledIconColor", || color(g.names, &b.disabled_text_color))
        .arg_if(b.hover_style && b.hover_color != ColorRef::None, "hoverColor", || color(g.names, &b.hover_color))
        .arg_if(b.hover_style && b.hover_text_color != ColorRef::None, "hoverIconColor", || color(g.names, &b.hover_text_color));
    match crate::bindings::dart_value(g.project, p, "show_loading") {
        Some(v) => c = c.arg("showLoadingIndicator", v),
        None if p.form().loading => c = c.arg("showLoadingIndicator", "true"),
        None => {}
    }
    c = c.arg_if(b.disable_options, "disabled", || "true".into())
        .arg("borderRadius", format!("{:.1}", g.number(p, "radius", p.radius())))
        // Button Size: its ⚙, a share of the screen's width in %, or pixels.
        .arg("buttonSize", g.dimension(p, "width", crate::model::SizeMode::Fixed, p.width).unwrap_or_default())
        .arg("fillColor", g.bound_color(p, "fill", p.fill()))
        .arg("icon", icon_call(g, p).flat());
    let on_pressed = g.block(ind + 1, |g, at| {
        g.line(at, "onPressed: () async {");
        g.actions(at + 1, &acts);
        g.line(at, "},");
    });
    c.arg_block(on_pressed)
}

/// The icon button in the standard style (PLAN_CODE_PROPRE.md, lot 4e): what FullIconButton/FlutterFlowIconButton
/// builds, written out with Flutter's widgets — `Material(color, shape, clipBehavior: Clip.antiAlias)` › `InkWell(onTap)`
/// › `SizedBox(buttonSize)` › `Center` › the icon — when that build needs no state: no hover colour (the fill changes
/// under the pointer), no spinner that can show (Show Loading Indicator with actions that wait), no fill from a variable
/// (null was transparent). Flutter's `IconButton` draws otherwise (a 48 × 48 tap target, its own overlay, no pressed
/// highlight). The hover and disabled icon colours never showed (the icon has its own colour): left out. Disabled: the
/// disabled fill, no onTap. Else None: the FullIconButton.
fn standard_code(g: &mut Gen, n: &Node, ind: usize, acts: &[crate::model::Action]) -> Option<Call> {
    let p = &n.props;
    let b = p.button();
    if (b.hover_style && b.hover_color != ColorRef::None) || p.bindings.contains_key("fill") || p.bindings.contains_key("show_loading") { return None; }
    // Material › InkWell › …: the actions two levels below the Material's arguments.
    let on_tap = g.block(ind + 2, |g, at| {
        g.line(at, "onTap: () async {");
        g.actions(at + 1, acts);
        g.line(at, "},");
    });
    if p.form().loading && on_tap.iter().any(|(_, line)| line.contains("await ")) { return None; }
    let fill = if b.disable_options && b.disabled_color != ColorRef::None { color(g.names, &b.disabled_color) } else { g.bound_color(p, "fill", p.fill()) };
    let radius = format!("BorderRadius.circular({:.1})", g.number(p, "radius", p.radius()));
    let shape = if *p.border_color() != ColorRef::None || p.bindings.contains_key("border_color") {
        let width = if p.border_width() > 0.0 || p.bindings.contains_key("border_width") { format!("{:.1}", g.number(p, "border_width", p.border_width())) } else { "1.0".into() };
        format!("RoundedRectangleBorder(borderRadius: {radius}, side: BorderSide(color: {}, width: {width}))", g.bound_color(p, "border_color", p.border_color()))
    } else {
        format!("RoundedRectangleBorder(borderRadius: {radius})")
    };
    let size = g.dimension(p, "width", crate::model::SizeMode::Fixed, p.width).unwrap_or_default();
    let mut ink = Call::new("InkWell");
    ink = if b.disable_options { ink.arg("onTap", "null") } else { ink.arg_block(on_tap) };
    let ink = ink.arg("child", format!("SizedBox(width: {size}, height: {size}, child: Center(child: {}))", icon_call(g, p).flat()));
    Some(Call::new("Material").arg("color", fill).arg("shape", shape).arg("clipBehavior", "Clip.antiAlias").arg_call("child", ink))
}

/// FlutterFlowIconButton's `build` (widgets/support.rs, `_FlutterFlowIconButtonState`): `Material(color: fill, shape:
/// RoundedRectangleBorder(radius, side), clipBehavior: antiAlias)` › `InkWell` › `SizedBox(buttonSize, buttonSize)` ›
/// `Center` › the icon.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose::{self, MaterialSpec};
    use crate::layout::tree::{BorderSide, Paint};
    let p = &n.props;
    let size = cx.dimension(p, "width", crate::model::SizeMode::Fixed, p.width).unwrap_or(0.0);
    let color = super::icon::icon_color(cx, p.color());
    let icon = super::icon::icon_box(cx, p.icon(), p.icon_size() as f64, color);
    let center = compose::center(&mut cx.tree, Some(icon));
    let sized = compose::sized_box(&mut cx.tree, Some(size), Some(size), Some(center));
    let ink = compose::proxy(&mut cx.tree, Paint::None, Some(sized), "InkWell");
    // `borderWidth ?? 1` under a border colour.
    let side = (*p.border_color() != ColorRef::None).then(|| BorderSide::solid(if p.border_width() > 0.0 { p.border_width() as f64 } else { 1.0 }, cx.color(p.border_color())));
    let fill = if *p.fill() == ColorRef::None { 0 } else { cx.color(p.fill()) };
    let b = compose::material(&mut cx.tree, MaterialSpec { color: fill, radius: Some([p.radius() as f64; 4]), side, clip: true, ..MaterialSpec::default() }, Some(ink));
    let names = &crate::codegen::Names::STANDARD;
    let full = (p.button().hover_style && p.button().hover_color != ColorRef::None) || p.bindings.contains_key("fill") || p.bindings.contains_key("show_loading") || p.form().loading;
    cx.tree.node_mut(b).origin.flutter = if !full { "Material" } else { names.icon_button };
    b
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::IconButton).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["buttonSize"]["default"], serde_json::json!(40.0));
        assert_eq!(props["iconColor"]["default"], serde_json::json!("Info"));
        assert_eq!(props["fillColor"]["bindable"], serde_json::json!("fill"));
        assert_eq!(props["hoverColor"]["nullable"], serde_json::json!(true));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("IconButton");
        let button = Node::new(Kind::IconButton).on_tap(crate::model::Action::NavigateBack);
        let id = button.id;
        p.pages[0].root.children.push(button);
        let set = serde_json::json!({ "icon": "star", "iconSize": 20, "iconColor": "Primary Text", "buttonSize": "25%", "borderColor": "#112233", "borderWidth": 1.5,
            "disabled": true, "disabledColor": "Alternate", "hoverStyle": true, "hoverIconColor": "#445566", "showLoadingIndicator": true });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.width, n.props.spec.get("width_unit").map(String::as_str), n.props.button().disable_options), (25.0, Some("%"), true));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        // Disabled: no onTap, the disabled colour; the spinner can't show (no action waits): Flutter's widgets.
        let expected = "Material(\n              color: AppTheme.of(context).alternate,\n              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0), side: BorderSide(color: Color(0xFF112233), width: 1.5)),\n              clipBehavior: Clip.antiAlias,\n              child: InkWell(\n                onTap: null,\n                child: SizedBox(width: MediaQuery.sizeOf(context).width * 0.25, height: MediaQuery.sizeOf(context).width * 0.25, child: Center(child: Icon(Icons.star, color: AppTheme.of(context).primaryText, size: 20.0))),\n              ),\n            ),";
        assert!(code.contains(expected), "{code}");
        // The agent reads the size back as it wrote it.
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["buttonSize"], serde_json::json!("25%"));
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "buttonSize": 44 }) }).unwrap();
        assert!(!p.pages[0].root.find(id).unwrap().props.spec.contains_key("width_unit"));
    }

    /// Button Size in % is a share of the screen's width, as the panel shows it; a variable on Border Color or Border
    /// Width is written even while the panel's colour is unset or its width 0.
    #[test]
    fn percent_size_and_bound_border_are_exported() {
        let mut p = Project::blank("IconButton");
        p.app_state.push(crate::model::Variable::new("tint", crate::model::VarType::Color, "#FF0000"));
        p.app_state.push(crate::model::Variable::new("w", crate::model::VarType::Double, "2"));
        let mut button = Node::new(Kind::IconButton);
        button.props.width = 20.0;
        button.props.spec.insert("width_unit".into(), "%".into());
        *button.props.border_color_mut() = crate::model::ColorRef::None;
        *button.props.border_width_mut() = 0.0;
        for (key, name, ty) in [("border_color", "tint", "Color"), ("border_width", "w", "Double")] {
            button.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        p.pages[0].root.children.push(button);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("SizedBox(width: MediaQuery.sizeOf(context).width * 0.20, height: MediaQuery.sizeOf(context).width * 0.20,"), "{code}");
        assert!(code.contains("side: BorderSide(color: AppState().tint, width: (AppState().w).toDouble())"), "{code}");
    }
}
