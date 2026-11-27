//! ToggleIcon in the widget registry (PLAN_MIGRATION.md, phase 4, family 2): the export's ToggleIcon (an IconButton
//! showing onIcon or offIcon), its value kept in `_values` unless Toggle Value comes from a variable. The on icon
//! is an Icon's (crate::widgets::icon); an off icon left empty is the on icon's outlined form.

use super::icon::{icon_call, ICON_HELP};
use super::panel::{Editor, PanelCtx, Row};
use super::{color_from, color_value, from, PropSpec, PropType, WidgetSpec};
use crate::bindings::Source;
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node, Trigger, VarType};
use egui::{vec2, Align2, Color32, FontId, RichText, Sense, Stroke, StrokeKind, Ui};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::ToggleIcon,
    label: "ToggleIcon",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "An icon button switching between onIcon and offIcon (Flutter's IconButton); its On Toggle actions run on each tap. Toggle Value can come from a Boolean variable (binding \"checked\").",
    props: &PROPS,
    rules: toggle_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("material", '\u{e958}'),
    value: Some(super::WidgetValue { ty: crate::model::VarType::Boolean, initial: Some(super::checked_value), focus: false }),
    triggers: &[crate::model::Trigger::OnToggle],
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // right/strips/toggleicon: Check Box in Primary, Check Box Outline Blank in
    // Secondary Text, 24.0.
    *p.icon_mut() = "check_box".into();
    *p.color_mut() = ColorRef::theme("Primary");
    *p.icon_size_mut() = 24.0;
    p.form_mut().off_icon = "check_box_outline_blank".into();
    p.form_mut().off_icon_color = ColorRef::theme("Secondary Text");
    *p.checked_mut() = false;
}

static PROPS: [PropSpec; 7] = [
    // Not Flutter's `value`: the stored `value` is another field (a number).
    PropSpec { name: "initialValue", label: "Display Value (in UI Builder)", ty: PropType::Bool, optional: false, help: "Flutter's value: on or off at the start (and in the editor) when Toggle Value has no variable",
        binding: Some("checked"), fields: &["checked"],
        get: |p| json!(p.checked()), set: |p, v| { *p.checked_mut() = from("initialValue", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "onIcon", label: "On Icon Properties › Icon", ty: PropType::Text, optional: false, help: ICON_HELP, binding: Some("icon"), fields: &["icon"],
        get: |p| json!(p.icon()), set: |p, v| { *p.icon_mut() = from("onIcon", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "onIconSize", label: "On Icon Properties › Icon Size", ty: PropType::Number, optional: false, help: "", binding: Some("icon_size"), fields: &["icon_size"],
        get: |p| json!(p.icon_size()), set: |p, v| { *p.icon_size_mut() = from("onIconSize", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "onIconColor", label: "On Icon Properties › Icon Color", ty: PropType::Color, optional: true, help: "", binding: Some("color"), fields: &["color"],
        get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("onIconColor", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "offIcon", label: "Off Icon Properties › Icon", ty: PropType::Text, optional: false, help: "as onIcon; empty for the on icon's outlined form (star → star_border)", binding: Some("off_icon"), fields: &["form.off_icon"],
        get: |p| json!(p.form().off_icon), set: |p, v| { p.form_mut().off_icon = from("offIcon", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "offIconSize", label: "Off Icon Properties › Icon Size", ty: PropType::Number, optional: true, help: "null for onIconSize", binding: Some("off_icon_size"), fields: &["form.off_icon_size"],
        get: |p| json!(p.form().off_icon_size), set: |p, v| { p.form_mut().off_icon_size = from("offIconSize", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "offIconColor", label: "Off Icon Properties › Icon Color", ty: PropType::Color, optional: true, help: "", binding: Some("off_icon_color"), fields: &["form.off_icon_color"],
        get: |p| color_value(&p.form().off_icon_color), set: |p, v| { p.form_mut().off_icon_color = color_from("offIconColor", v)?; Ok(()) }, ff: None, dart: None },
];

/// The block without a title after Value Key (35-toggleicon/03-panneau-defile): Toggle Value ⚙ (« Unset » in red, its ⚙
/// pink, until a variable is set: the project has an error then), Display Value (in UI Builder), then « On / Off Icon
/// Properties ⚙ » in grey (the icon from a variable), each with its icon, Icon Size ⚙ | Icon Color ⚙.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(toggle_rows))];

/// The pink of a required ⚙ while unset.
const REQUIRED: Color32 = Color32::from_rgb(0xAE, 0x33, 0x69);

fn toggle_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows::{self as fr, FIELD, HALF};
    ui.spacing_mut().item_spacing.y = 0.0;
    let id = ctx.id;
    let top = ui.cursor().top();
    let (x, w) = (ui.max_rect().left(), ui.available_width());
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(egui::pos2(x, top), vec2(w, 2000.0))));
    let u = &mut child;
    // Toggle Value ⚙ and its box.
    let cap = top + 8.0;
    let l = fr::label(u, x, cap, "Toggle Value", fr::MUTED);
    let at = egui::Rect::from_center_size(egui::pos2(l.right() + 13.0, cap + 5.5), vec2(20.0, 20.0));
    let bound = ctx.bindings.contains_key("checked");
    crate::bindings::variable_button_at(u, at, "Toggle Value", id, "checked", VarType::Boolean, ctx.bindings, ctx.choices);
    if !bound {
        u.painter().rect_filled(at.shrink(2.0), 0, crate::app_details::PANEL);
        u.painter().text(at.center(), Align2::CENTER_CENTER, "\u{e986}", FontId::new(15.0, egui::FontFamily::Name("flutterflow-icons".into())), REQUIRED);
    }
    let field = egui::Rect::from_min_size(egui::pos2(x, cap + 19.0), vec2(w, FIELD));
    if !fr::bound_chip(u, field, "checked", VarType::Boolean, ctx.bindings) {
        u.painter().rect_stroke(field, 8, Stroke::new(1.0, Color32::from_rgb(0x21, 0x24, 0x2A)), StrokeKind::Inside);
        u.painter().text(egui::pos2(field.left() + 10.0, field.center().y), Align2::LEFT_CENTER, "Unset", FontId::proportional(13.0), crate::right::UNSET_RED);
    }
    // Display Value (in UI Builder).
    let cap = field.bottom() + 23.0;
    fr::label(u, x, cap, "Display Value (in UI Builder)", fr::MUTED);
    let mut on = ctx.props.checked();
    if fr::switch(u, egui::Id::new(("toggle-display", id)), x + w, cap + 4.5, &mut on).changed() { *ctx.props.checked_mut() = on; }
    // On Icon Properties.
    let mut y = cap + 39.0;
    for (n, title, key) in [(0, "On Icon Properties", "icon"), (1, "Off Icon Properties", "off_icon")] {
        let hid = egui::Id::new(("toggle-head", id, n));
        let mut open = u.data(|d| d.get_temp::<bool>(hid)).unwrap_or(true);
        let head = egui::Rect::from_min_size(egui::pos2(x, y - 7.0), vec2(w, 24.0));
        let resp = u.interact(head, hid.with("click"), Sense::click());
        let g = u.painter().text(egui::pos2(x, y - 3.0), Align2::LEFT_TOP, title, crate::setup_kit::semibold(13.0), fr::MUTED);
        let at = egui::Rect::from_center_size(egui::pos2(g.right() + 13.0, y + 5.0), vec2(20.0, 20.0));
        crate::bindings::variable_button_at(u, at, title, id, key, VarType::String, ctx.bindings, ctx.choices);
        let chevron = if open { crate::setup_kit::icon::CHEVRON_DOWN } else { crate::setup_kit::icon::CHEVRON_RIGHT };
        u.painter().text(egui::pos2(x + w - 8.0, y + 5.0), Align2::CENTER_CENTER, chevron.to_string(), FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), if resp.hovered() { crate::app::TEXT } else { fr::MUTED });
        if resp.clicked() && !at.contains(u.input(|i| i.pointer.interact_pos()).unwrap_or_default()) { open = !open; u.data_mut(|d| d.insert_temp(hid, open)); }
        if !open { y += 40.0; continue; }
        let icap = y + 30.0;
        fr::label(u, x, icap, "Icon", fr::MUTED);
        let r = egui::Rect::from_min_size(egui::pos2(x, icap + 23.0), vec2(HALF, FIELD));
        let mut c = u.new_child(egui::UiBuilder::new().max_rect(r));
        let scap = r.bottom() + 12.0;
        let (size_key, color_key) = if n == 0 { ("icon_size", "color") } else { ("off_icon_size", "off_icon_color") };
        fr::label_var(u, x, scap, "Icon Size", Some((size_key, VarType::Double)), id, ctx.bindings, ctx.choices);
        fr::label_var(u, x + w - HALF, scap, "Icon Color", Some((color_key, VarType::Color)), id, ctx.bindings, ctx.choices);
        let sr = egui::Rect::from_min_size(egui::pos2(x, scap + 19.0), vec2(HALF, FIELD));
        let cr = egui::Rect::from_min_size(egui::pos2(x + w - HALF, scap + 19.0), vec2(HALF, FIELD));
        let p = &mut *ctx.props;
        if n == 0 {
            crate::icon_picker::button(&mut c, ("toggle-on-icon", id), p.icon_mut(), ctx.custom_icons);
            if !fr::bound_chip(u, sr, size_key, VarType::Double, ctx.bindings) {
                let v = p.icon_size();
                if let Some(t) = fr::number_field(u, sr, egui::Id::new(("toggle-on-size", id)), &fr::decimal(if v > 0.0 { v as f64 } else { 24.0 }), 0.0) { *p.icon_size_mut() = t.parse().unwrap_or(0.0); }
            }
            if !fr::bound_chip(u, cr, color_key, VarType::Color, ctx.bindings) {
                let mut col = p.color().clone();
                if super::fine::color(u, cr, egui::Id::new(("toggle-on-color", id)), &mut col, ctx.theme, ColorRef::None, true) { *p.color_mut() = col; }
            }
        } else {
            let (icon, icon_size) = (p.icon().clone(), p.icon_size());
            let f = p.form_mut();
            let mut off = if f.off_icon.is_empty() { toggle_off_icon(&icon) } else { f.off_icon.clone() };
            if crate::icon_picker::button(&mut c, ("off-icon", id), &mut off, ctx.custom_icons) { f.off_icon = off; }
            if !fr::bound_chip(u, sr, size_key, VarType::Double, ctx.bindings) {
                let v = f.off_icon_size.unwrap_or(icon_size);
                if let Some(t) = fr::number_field(u, sr, egui::Id::new(("toggle-off-size", id)), &fr::decimal(if v > 0.0 { v as f64 } else { 24.0 }), 0.0) { f.off_icon_size = t.parse().ok(); }
            }
            if !fr::bound_chip(u, cr, color_key, VarType::Color, ctx.bindings) {
                let mut col = f.off_icon_color.clone();
                if super::fine::color(u, cr, egui::Id::new(("toggle-off-color", id)), &mut col, ctx.theme, ColorRef::None, true) { f.off_icon_color = col; }
            }
        }
        y = sr.bottom() + 20.0;
    }
    // The rule 10 under the last field (35-toggleicon/04: at 622).
    let bottom = y - 20.0 + 5.0;
    ui.allocate_exact_size(vec2(w, bottom - top), Sense::hover());
}

/// Toggle Value unset: FlutterFlow's « 1 Error » while the widget exists (35-toggleicon/03).
fn toggle_rules(_: &crate::model::Project, n: &Node) -> Vec<(u8, String)> {
    if n.props.bindings.contains_key("checked") { vec![] } else { vec![(2, "ToggleIcon: Toggle Value must be set from a variable".into())] }
}

/// The ToggleIcon for a call written at `ind`: its value (Toggle Value's variable, or the one kept in `_values`),
/// onPressed flipping the kept value then running the On Toggle actions, the on and off icons.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let f = p.form();
    let value = crate::bindings::dart_value(g.project, p, "checked").unwrap_or_else(|| format!("(_values['{}'] as bool? ?? {})", n.id, p.checked()));
    // Toggle Value from an app, page or component state variable: the tap toggles that variable, which `value`
    // reads (the original: "ToggleIcon requires its value to be set from a Firestore or Local State variable.").
    let toggled = p.bindings.get("checked")
        .filter(|b| matches!(b.source, Source::AppState | Source::PageState | Source::ComponentState) && b.operation.is_empty())
        // An app state value is read in the build as a selected local (`final liked = context.select…`): the tap
        // writes the state itself (Huber Eats' « Liked »: assigning the local didn't compile).
        .map(|b| if b.source == Source::AppState {
            format!("safeSetState(() => {} = !{value});", crate::codegen::app_state_target(&crate::codegen::camel(&b.name)))
        } else { format!("safeSetState(() => {value} = !{value});") })
        .unwrap_or_else(|| format!("safeSetState(() {{ _values['{}'] = !(_values['{}'] as bool? ?? {}); }});", n.id, n.id, p.checked()));
    let actions: Vec<crate::model::Action> = n.flows.iter().filter(|f| f.trigger == Trigger::OnToggle).flat_map(|f| f.actions.clone()).collect();
    let on_pressed = g.block(ind + 1, |g, at| {
        g.line(at, "onPressed: () async {");
        g.line(at + 1, &toggled);
        g.actions(at + 1, &actions);
        g.line(at, "},");
    });
    // An off icon from a String variable keeps the icon set, as the on icon's (Gen::icon_code).
    let off = if f.off_icon.is_empty() { toggle_off_icon(p.icon()) } else { f.off_icon.clone() };
    let off_icon = Call::new("Icon").one_line()
        .inline(g.bound_icon(p, "off_icon", &off))
        .arg("color", g.bound_color(p, "off_icon_color", &f.off_icon_color))
        .arg("size", format!("{:.1}", g.number(p, "off_icon_size", f.off_icon_size.unwrap_or(p.icon_size()))));
    // Flutter's IconButton (lot 4e), its icon picked by the value.
    // 40 × 40 as FlutterFlow's ToggleIcon (35-toggleicon/01-ajout), without the 48 tap target around it.
    Call::new("IconButton").arg_block(on_pressed).arg("icon", format!("{value} ? {} : {}", icon_call(g, p).flat(), off_icon.flat()))
        .arg("style", "IconButton.styleFrom(tapTargetSize: MaterialTapTargetSize.shrinkWrap)")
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
        let off = if f.off_icon.is_empty() { toggle_off_icon(p.icon()) } else { f.off_icon.clone() };
        let color = if f.off_icon_color == crate::model::ColorRef::None { cx.theme_color("Secondary Text") } else { cx.color(&f.off_icon_color) };
        (off, color, f.off_icon_size.unwrap_or(p.icon_size()))
    };
    let icon = super::icon::icon_box(cx, &icon, size as f64, color);
    let align = compose::align_factors(&mut cx.tree, Alignment::CENTER, Some(1.0), Some(1.0), Some(icon));
    let padding = compose::padding(&mut cx.tree, Edges::all(8.0), Some(align));
    let ink = compose::proxy(&mut cx.tree, Paint::None, Some(padding), "InkWell");
    let material = compose::material(&mut cx.tree, MaterialSpec::default(), Some(ink));
    let constrained = compose::constrained_box(&mut cx.tree, cx.platform.button_constraints(Size::new(40.0, 40.0)), Some(material));
    // `tapTargetSize: shrinkWrap` (code): no tap target padding around the 40 × 40 button.
    let b = constrained;
    cx.tree.node_mut(b).origin.flutter = "IconButton";
    b
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::ToggleIcon).unwrap();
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
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("IconButton(\n              onPressed: () async {{\n                safeSetState(() {{ _values['{id}'] = !(_values['{id}'] as bool? ?? true); }});\n              }},\n              icon: (_values['{id}'] as bool? ?? true) ? Icon(Icons.favorite, color: Color(0xFFFF5722), size: 24.0) : Icon(Icons.favorite_border, color: Colors.transparent, size: 18.0),\n              style: IconButton.styleFrom(tapTargetSize: MaterialTapTargetSize.shrinkWrap),\n            ),");
        assert!(code.contains(&expected), "{code}");
    }

    /// Bound to an app or page state variable, a tap toggles that variable (which `value` reads: an app state value is
    /// the build's selected local, the tap writes the state itself); bound to something that can't be written (a page
    /// parameter), it toggles its own value as an unbound one does.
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
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("onPressed: () async {\n                safeSetState(() => context.read<AppState>().liked = !liked);\n              },\n              icon: liked ? "), "{code}");
        assert!(code.contains("onPressed: () async {\n                safeSetState(() => open = !open);\n              },\n              icon: open ? "), "{code}");
    }
}

pub fn toggle_off_icon(on: &str) -> String {
    if on.starts_with("fa:") || on.starts_with("custom:") { on.to_string() } else { format!("{on}_border") }
}
