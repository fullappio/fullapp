//! Icon in the widget registry (PLAN_MIGRATION.md, phase 4, family 2), and what it shares with IconButton and
//! ToggleIcon (crate::widgets::icon_button, toggle_icon): the icon's code, `Icon(icon, color: …, size: …)`.

use super::panel::{Editor, Row};
use super::{color_from, color_value, from, PropSpec, PropType, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node, WidgetProps, VarType};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Icon,
    label: "Icon",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "An icon of the Material set, Font Awesome or the project's own icons, at a size and in a colour.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e903}'),
    value: None,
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
    // WidgetsTest capture: a black arrow pointing back, 24.
    *p.icon_mut() = "arrow_back".into();
    *p.color_mut() = ColorRef::theme("Primary Text");
}

/// What an icon prop takes.
pub(super) const ICON_HELP: &str = "a Material icon's name (\"arrow_back\"), \"fa:<name>\" for Font Awesome, or a project icon as the icon picker writes it";

static PROPS: [PropSpec; 3] = [
    PropSpec { name: "icon", label: "Icon", ty: PropType::Text, optional: false, help: ICON_HELP, binding: Some("icon"), fields: &["icon"],
        get: |p| json!(p.icon()), set: |p, v| { *p.icon_mut() = from("icon", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "size", label: "Icon Size", ty: PropType::Number, optional: false, help: "", binding: Some("icon_size"), fields: &["icon_size"],
        get: |p| json!(p.icon_size()), set: |p, v| { *p.icon_size_mut() = from("size", v)?; Ok(()) }, ff: Some("icon.sizeValue"), dart: None },
    PropSpec { name: "color", label: "Icon Color", ty: PropType::Color, optional: true, help: "", binding: Some("color"), fields: &["color"],
        get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("color", v)?; Ok(()) }, ff: None, dart: None },
];

/// The Icon Properties section (right/strips/icon): "Icon Properties ⚙" (the icon from a variable), the icon, Icon
/// Size ⚙ | Icon Color ⚙.
static PANEL: [Row; 2] = [
    Row::TitleBinding("Icon", "icon", VarType::String),
    Row::Editor(Editor::Custom(icon_rows)),
];

/// Icon Properties' body (27-icon/03-panneau-bas): « Icon » and the picker (132 wide) 20 under its capitals, Icon Size
/// ⚙ | Icon Color ⚙ (× while a colour is set) 14 under it, the rule 10 under the fields.
fn icon_rows(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) {
    use super::ff_rows::{self as fr, Form, FIELD};
    let id = ctx.id;
    let mut f = Form::begin(ui);
    let cap = f.custom(12.0, 21.0 + FIELD, 10.0);
    fr::label(ui, f.x, cap, "Icon", fr::MUTED);
    let r = egui::Rect::from_min_size(egui::pos2(f.x, cap + 21.0), egui::vec2(132.0, FIELD));
    let mut c = ui.new_child(egui::UiBuilder::new().max_rect(r));
    crate::icon_picker::button(&mut c, ("icon", id), ctx.props.icon_mut(), ctx.custom_icons);
    let cap = f.custom(14.0, 19.0 + FIELD, 10.0);
    fr::label_var(ui, f.x, cap, "Icon Size", Some(("icon_size", VarType::Double)), id, ctx.bindings, ctx.choices);
    fr::label_var(ui, f.right_x(), cap, "Icon Color", Some(("color", VarType::Color)), id, ctx.bindings, ctx.choices);
    let cell = f.left(cap + 19.0);
    if !fr::bound_chip(ui, cell, "icon_size", VarType::Double, ctx.bindings) {
        let v = ctx.props.icon_size();
        if let Some(t) = fr::number_field(ui, cell, egui::Id::new(("icon-size", id)), &fr::decimal(if v > 0.0 { v as f64 } else { 24.0 }), 0.0) { *ctx.props.icon_size_mut() = t.parse().unwrap_or(0.0); }
    }
    let cell = f.right(cap + 19.0);
    if !fr::bound_chip(ui, cell, "color", VarType::Color, ctx.bindings) {
        let mut c = ctx.props.color().clone();
        if super::fine::color(ui, cell, egui::Id::new(("icon-color", id)), &mut c, ctx.theme, crate::model::ColorRef::None, true) { *ctx.props.color_mut() = c; }
    }
    f.finish(ui);
}

/// `Icon(icon, color: …, size: …)` on one line, from the props' icon (or its variable), `color` and `icon_size`
/// (or theirs): the Icon itself and the icon of an IconButton or a ToggleIcon (on).
pub(super) fn icon_call(g: &Gen, p: &WidgetProps) -> Call {
    Call::new("Icon").one_line().inline(g.icon_code(p))
        .arg("color", g.bound_color(p, "color", p.color()))
        .arg("size", format!("{:.1}", g.number(p, "icon_size", p.icon_size())))
}

pub fn code(g: &Gen, n: &Node) -> Call {
    icon_call(g, &n.props)
}

/// `Icon(icon, size: size, color: color)` lowered (widgets/icon.dart `build`): `SizedBox(size, size)` › `Center` ›
/// the glyph's `RichText` (a `size` square: the Material and Font Awesome glyphs are one em wide and the style is
/// `height: 1.0`). Shared with IconButton, ToggleIcon and Button.
pub(crate) fn icon_box(cx: &mut crate::layout::BuildCx, icon: &str, size: f64, color: u32) -> crate::layout::BoxId {
    use crate::layout::{compose, prim::LeafRule, Size};
    let glyph = compose::leaf(&mut cx.tree, LeafRule::Fixed(Size::new(size, size)));
    cx.tree.node_mut(glyph).origin.flutter = "RichText";
    cx.special.insert(glyph, crate::layout::build::Special::Glyph { icon: icon.to_string(), size, color });
    let center = compose::center(&mut cx.tree, Some(glyph));
    let b = compose::sized_box(&mut cx.tree, Some(size), Some(size), Some(center));
    cx.tree.node_mut(b).origin.flutter = "Icon";
    b
}

/// The colour an `Icon(color: …)` gets: its own, else the theme's `IconTheme` (the primary text colour).
pub(super) fn icon_color(cx: &crate::layout::BuildCx, c: &crate::model::ColorRef) -> u32 {
    if *c == crate::model::ColorRef::None { cx.theme_color("Primary Text") } else { cx.color(c) }
}

pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    let p = &n.props;
    let color = icon_color(cx, p.color());
    icon_box(cx, p.icon(), p.icon_size() as f64, color)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Icon).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["icon"]["default"], serde_json::json!("arrow_back"));
        assert_eq!(props["color"]["default"], serde_json::json!("Primary Text"));
        assert_eq!(props["size"]["bindable"], serde_json::json!("icon_size"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Icon");
        let icon = Node::new(Kind::Icon);
        let id = icon.id;
        p.pages[0].root.children.push(icon);
        let set = serde_json::json!({ "icon": "favorite", "size": 32, "color": "#FF5722" });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.icon().as_str(), n.props.icon_size()), ("favorite", 32.0));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Icon(Icons.favorite, color: Color(0xFFFF5722), size: 32.0),"), "{code}");
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "size": "big" }) }).is_err());
    }
}
