//! ToggleIcon in the widget registry (PLAN_MIGRATION.md, phase 4, family 2): the export's ToggleIcon (an IconButton
//! showing onIcon or offIcon), its value kept in `_ffValues` unless Toggle Value comes from a variable. The on icon
//! is an Icon's (crate::widgets::icon); an off icon left empty is the on icon's outlined form.

use super::icon::{icon_call, ICON_HELP};
use super::panel::{Cell, Editor, PanelCtx, Row};
use super::{color_from, color_value, from, PropSpec, PropType, WidgetSpec};
use crate::bindings::Source;
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node, Trigger, VarType};
use crate::right::{color_chip, number_box};
use egui::{vec2, Align2, Color32, FontId, RichText, Sense, Stroke, StrokeKind, Ui};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::ToggleIcon,
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "An icon button switching between onIcon and offIcon; its On Toggle actions run on each tap. Toggle Value can come from a Boolean variable (binding \"checked\").",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

static PROPS: [PropSpec; 7] = [
    // Not Flutter's `value`: the stored `value` is another field (a number).
    PropSpec { name: "initialValue", label: "Display Value (in UI Builder)", ty: PropType::Bool, optional: false, help: "Flutter's value: on or off at the start (and in the editor) when Toggle Value has no variable",
        binding: Some("checked"), fields: &["checked"],
        get: |p| json!(p.checked()), set: |p, v| { *p.checked_mut() = from("initialValue", v)?; Ok(()) } },
    PropSpec { name: "onIcon", label: "On Icon Properties › Icon", ty: PropType::Text, optional: false, help: ICON_HELP, binding: Some("icon"), fields: &["icon"],
        get: |p| json!(p.icon()), set: |p, v| { *p.icon_mut() = from("onIcon", v)?; Ok(()) } },
    PropSpec { name: "onIconSize", label: "On Icon Properties › Icon Size", ty: PropType::Number, optional: false, help: "", binding: Some("icon_size"), fields: &["icon_size"],
        get: |p| json!(p.icon_size()), set: |p, v| { *p.icon_size_mut() = from("onIconSize", v)?; Ok(()) } },
    PropSpec { name: "onIconColor", label: "On Icon Properties › Icon Color", ty: PropType::Color, optional: true, help: "", binding: Some("color"), fields: &["color"],
        get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("onIconColor", v)?; Ok(()) } },
    PropSpec { name: "offIcon", label: "Off Icon Properties › Icon", ty: PropType::Text, optional: false, help: "as onIcon; empty for the on icon's outlined form (star → star_border)", binding: Some("off_icon"), fields: &["form.off_icon"],
        get: |p| json!(p.form().off_icon), set: |p, v| { p.form_mut().off_icon = from("offIcon", v)?; Ok(()) } },
    PropSpec { name: "offIconSize", label: "Off Icon Properties › Icon Size", ty: PropType::Number, optional: true, help: "null for onIconSize", binding: Some("off_icon_size"), fields: &["form.off_icon_size"],
        get: |p| json!(p.form().off_icon_size), set: |p, v| { p.form_mut().off_icon_size = from("offIconSize", v)?; Ok(()) } },
    PropSpec { name: "offIconColor", label: "Off Icon Properties › Icon Color", ty: PropType::Color, optional: true, help: "", binding: Some("off_icon_color"), fields: &["form.off_icon_color"],
        get: |p| color_value(&p.form().off_icon_color), set: |p, v| { p.form_mut().off_icon_color = color_from("offIconColor", v)?; Ok(()) } },
];

/// right/strips/toggleicon, a block without a title: Toggle Value ⚙ ("Unset" in red until a variable is set),
/// Display Value (in UI Builder) (the state the canvas shows), then "On / Off Icon Properties ⚙" (the icon from a
/// variable), each with its icon, Icon Size ⚙ and Icon Color ⚙.
static PANEL: [Row; 4] = [
    Row::Editor(Editor::Custom(toggle_value)),
    Row::Switch("initialValue", "Display Value (in UI Builder)", ""),
    Row::Editor(Editor::Custom(on_icon)),
    Row::Editor(Editor::Custom(off_icon)),
];

/// The on icon's rows under its head.
static ON_ROWS: [Row; 2] = [
    Row::Labeled("Icon", "", Editor::Icon("onIcon", "icon")),
    Row::Columns([
        Cell::bound("Icon Size", "icon_size", VarType::Double, Editor::Number("onIconSize", "icon-size")),
        Cell::bound("Icon Color", "color", VarType::Color, Editor::Color("onIconColor", "icc", "")),
    ]),
];

fn toggle_value(ui: &mut Ui, ctx: &mut PanelCtx) {
    crate::bindings::row_keyed(ui, "Toggle Value", ctx.id, "checked", VarType::Boolean, ctx.bindings, ctx.choices, |ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
        ui.painter().rect_stroke(rect, 8, Stroke::new(1.0, crate::app::BORDER), StrokeKind::Inside);
        ui.painter().text(rect.left_center() + vec2(10.0, 0.0), Align2::LEFT_CENTER, "Unset", FontId::proportional(13.0), Color32::from_rgb(0xFF, 0x59, 0x63));
    });
}

/// The head of the on or off icon's rows (a sub-section, with ⚙ for the icon from a variable); whether it is open.
fn head(ui: &mut Ui, ctx: &mut PanelCtx, title: &str, icon_key: &'static str) -> bool {
    let open = crate::right::sub_section(ui, "", title);
    if let Some((r, w)) = ui.data(|d| d.get_temp::<(egui::Rect, f32)>(egui::Id::new("sub_section_head"))) {
        let at = egui::Rect::from_min_size(egui::pos2(r.left() + w + 4.0, r.top() + 1.0), vec2(22.0, r.height() - 2.0));
        crate::bindings::variable_button_at(ui, at, title, ctx.id, icon_key, VarType::String, ctx.bindings, ctx.choices);
    }
    open
}

fn on_icon(ui: &mut Ui, ctx: &mut PanelCtx) {
    if head(ui, ctx, "On Icon Properties", "icon") {
        super::panel::draw(ui, &ON_ROWS, ctx);
    }
}

/// The off icon (the on icon's outlined form while empty), its size (the on icon's while unset) and colour.
fn off_icon(ui: &mut Ui, ctx: &mut PanelCtx) {
    if !head(ui, ctx, "Off Icon Properties", "off_icon") {
        return;
    }
    ui.label(RichText::new("Icon").color(crate::app::MUTED).size(12.5));
    let (id, theme, custom_icons) = (ctx.id, ctx.theme, ctx.custom_icons);
    let (b, ch) = (&mut *ctx.bindings, ctx.choices);
    let p = &mut *ctx.props;
    let (icon, icon_size) = (p.icon().clone(), p.icon_size());
    let f = p.form_mut();
    let mut off = if f.off_icon.is_empty() { crate::render::toggle_off_icon(&icon) } else { f.off_icon.clone() };
    if crate::icon_picker::button(ui, ("off-icon", id), &mut off, custom_icons) { f.off_icon = off; }
    let mut size = f.off_icon_size.unwrap_or(icon_size);
    let off_color = &mut f.off_icon_color;
    let mut size_changed = false;
    ui.columns(2, |cols| {
        crate::bindings::row_keyed(&mut cols[0], "Icon Size", id, "off_icon_size", VarType::Double, b, ch, |ui| { size_changed = number_box(ui, ("off-size", id), &mut size); });
        crate::bindings::row_keyed(&mut cols[1], "Icon Color", id, "off_icon_color", VarType::Color, b, ch, |ui| color_chip(ui, ("off-color", id), off_color, theme, ColorRef::None));
    });
    if size_changed { f.off_icon_size = Some(size); }
}

/// The ToggleIcon for a call written at `ind`: its value (Toggle Value's variable, or the one kept in `_ffValues`),
/// onPressed flipping the kept value then running the On Toggle actions, the on and off icons.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let f = p.form();
    let value = crate::bindings::dart_value(g.project, p, "checked").unwrap_or_else(|| format!("(_ffValues['{}'] as bool? ?? {})", n.id, p.checked()));
    // Toggle Value from an app, page or component state variable: the tap toggles that variable, which `value`
    // reads (the original: "ToggleIcon requires its value to be set from a Firestore or Local State variable.").
    let toggled = p.bindings.get("checked")
        .filter(|b| matches!(b.source, Source::AppState | Source::PageState | Source::ComponentState) && b.operation.is_empty())
        .map(|_| format!("safeSetState(() => {value} = !{value});"))
        .unwrap_or_else(|| format!("safeSetState(() {{ _ffValues['{}'] = !(_ffValues['{}'] as bool? ?? {}); }});", n.id, n.id, p.checked()));
    let actions: Vec<crate::model::Action> = n.flows.iter().filter(|f| f.trigger == Trigger::OnToggle).flat_map(|f| f.actions.clone()).collect();
    let on_pressed = g.block(ind + 1, |g, at| {
        g.line(at, "onPressed: () async {");
        g.line(at + 1, &toggled);
        g.actions(at + 1, &actions);
        g.line(at, "},");
    });
    // An off icon from a String variable keeps the icon set, as the on icon's (Gen::icon_code).
    let off = if f.off_icon.is_empty() { crate::render::toggle_off_icon(p.icon()) } else { f.off_icon.clone() };
    let off_icon = Call::new("Icon").one_line()
        .inline(g.bound_icon(p, "off_icon", &off))
        .arg("color", g.bound_color(p, "off_icon_color", &f.off_icon_color))
        .arg("size", format!("{:.1}", g.number(p, "off_icon_size", f.off_icon_size.unwrap_or(p.icon_size()))));
    // The standard style (lot 4e): the IconButton ToggleIcon builds, its icon picked by the value.
    if g.standard() {
        return Call::new("IconButton").arg_block(on_pressed).arg("icon", format!("{value} ? {} : {}", icon_call(g, p).flat(), off_icon.flat()));
    }
    Call::new("ToggleIcon")
        .arg("value", value)
        .arg_block(on_pressed)
        .arg("onIcon", icon_call(g, p).flat())
        .arg("offIcon", off_icon.flat())
}

/// The exported ToggleIcon is Material's `IconButton(icon: value ? onIcon : offIcon)`, which in Material 3 is a
/// `ButtonStyleButton` (icon_button.dart `_IconButtonM3`, defaults `_IconButtonDefaultsM3`): `_InputPadding(48 × 48 on
/// a phone)` › `ConstrainedBox(min 40 × 40)` › `Material(transparent, StadiumBorder)` › `InkWell` › `Padding(8)` ›
/// `Align(center, widthFactor: 1, heightFactor: 1)` › the icon.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose::{self, MaterialSpec};
    use crate::layout::geom::{Alignment, Edges, Size};
    use crate::layout::tree::Paint;
    let p = &n.props;
    let f = p.form();
    let on = cx.rt.vals.get(&n.id).and_then(|r| r.on).unwrap_or(p.checked());
    let (icon, color, size) = if on {
        (p.icon().clone(), super::icon::icon_color(cx, p.color()), p.icon_size())
    } else {
        let off = if f.off_icon.is_empty() { crate::render::toggle_off_icon(p.icon()) } else { f.off_icon.clone() };
        let color = if f.off_icon_color == crate::model::ColorRef::None { cx.theme_color("Secondary Text") } else { cx.color(&f.off_icon_color) };
        (off, color, f.off_icon_size.unwrap_or(p.icon_size()))
    };
    let icon = super::icon::icon_box(cx, &icon, size as f64, color);
    let align = compose::align_factors(&mut cx.tree, Alignment::CENTER, Some(1.0), Some(1.0), Some(icon));
    let padding = compose::padding(&mut cx.tree, Edges::all(8.0), Some(align));
    let ink = compose::proxy(&mut cx.tree, Paint::None, Some(padding), "InkWell");
    let material = compose::material(&mut cx.tree, MaterialSpec::default(), Some(ink));
    let constrained = compose::constrained_box(&mut cx.tree, cx.platform.button_constraints(Size::new(40.0, 40.0)), Some(material));
    let b = compose::input_padding(&mut cx.tree, cx.platform.tap_target(), Some(constrained));
    cx.tree.node_mut(b).origin.flutter = "IconButton";
    b
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::FLUTTERFLOW, Kind::ToggleIcon).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["onIcon"]["default"], serde_json::json!("check_box"));
        assert_eq!(props["offIcon"]["default"], serde_json::json!("check_box_outline_blank"));
        assert_eq!(props["offIconSize"]["default"], serde_json::Value::Null);
        assert_eq!(props["initialValue"]["bindable"], serde_json::json!("checked"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("ToggleIcon");
        let toggle = Node::new(Kind::ToggleIcon);
        let id = toggle.id;
        p.pages[0].root.children.push(toggle);
        let set = serde_json::json!({ "initialValue": true, "onIcon": "favorite", "onIconColor": "#FF5722", "offIcon": "", "offIconSize": 18, "offIconColor": null });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.checked(), n.props.form().off_icon.as_str(), n.props.form().off_icon_size), (true, "", Some(18.0)));
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let expected = format!("ToggleIcon(\n              value: (_ffValues['{id}'] as bool? ?? true),\n              onPressed: () async {{\n                safeSetState(() {{ _ffValues['{id}'] = !(_ffValues['{id}'] as bool? ?? true); }});\n              }},\n              onIcon: Icon(Icons.favorite, color: Color(0xFFFF5722), size: 24.0),\n              offIcon: Icon(Icons.favorite_border, color: Colors.transparent, size: 18.0),\n            ),");
        assert!(code.contains(&expected), "{code}");
    }

    /// Bound to an app or page state variable, a tap toggles that variable (which `value` reads); bound to something
    /// that can't be written (a page parameter), it toggles its own value as an unbound one does.
    #[test]
    fn a_bound_toggle_flips_its_variable() {
        let mut p = Project::blank("Toggle");
        p.app_state.push(crate::model::Variable::new("liked", crate::model::VarType::Boolean, "false"));
        p.pages[0].state.push(crate::model::Variable::new("open", crate::model::VarType::Boolean, "false"));
        let bound = |source: &str, name: &str| {
            let mut n = Node::new(Kind::ToggleIcon);
            n.props.bindings.insert("checked".into(), serde_json::from_value(serde_json::json!({ "source": source, "name": name, "ty": "Boolean" })).unwrap());
            n
        };
        p.pages[0].root.children.extend([bound("AppState", "liked"), bound("PageState", "open")]);
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("value: FFAppState().liked,\n              onPressed: () async {\n                safeSetState(() => FFAppState().liked = !FFAppState().liked);\n"), "{code}");
        assert!(code.contains("value: open,\n              onPressed: () async {\n                safeSetState(() => open = !open);\n"), "{code}");
    }
}
