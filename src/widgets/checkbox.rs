//! Checkbox and CheckboxListTile in the widget registry (PLAN_MIGRATION.md, phase 4, family 3): their value,
//! onChanged and Disable Options are crate::widgets::toggle's, the tile around the CheckboxListTile's box
//! crate::widgets::list_tile's.

use super::panel::{Cell, Editor, PanelCtx, Row, Section};
use crate::form_kit as kit;
use super::{choice_from, choice_value, color_from, color_value, from, list_tile, toggle, PropSpec, PropType, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node, WidgetProps, VarType};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Checkbox,
    label: "Checkbox",
    new: new_checkbox_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A checkbox whose value the page keeps; its On Toggled On / Off actions run when it is ticked or unticked. Initial Value can come from a Boolean variable (binding \"checked\").",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &SECTIONS,
    build: Some(build),
    icon: super::WidgetIcon::new("material", '\u{ef46}'),
    value: Some(super::WidgetValue { ty: crate::model::VarType::Boolean, initial: Some(super::checked_value), focus: false }),
    triggers: &[crate::model::Trigger::OnToggledOn, crate::model::Trigger::OnToggledOff],
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_checkbox_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    *p.color_mut() = ColorRef::theme("Primary");
    *p.checked_mut() = true;
}

pub static LIST_TILE: WidgetSpec = WidgetSpec {
    kind: Kind::CheckboxListTile,
    label: "CheckboxListTile",
    new: new_checkbox_list_tile_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(tile_code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A list tile with a title, a subtitle and a checkbox whose value the page keeps; its On Toggled On / Off actions run when it is ticked or unticked.",
    props: &TILE_PROPS,
    rules: super::no_rules,
    panel: &TILE_PANEL,
    sections: &list_tile::SECTIONS,
    build: Some(tile_build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e99b}'),
    value: Some(super::WidgetValue { ty: crate::model::VarType::Boolean, initial: Some(super::checked_value), focus: false }),
    triggers: &[crate::model::Trigger::OnToggledOn, crate::model::Trigger::OnToggledOff],
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_checkbox_list_tile_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    *p.text_mut() = "Title".into();
    *p.label_mut() = "Subtitle".into();
    p.width_mode = SizeMode::Fill;
    // Initial value ticked on both captures.
    *p.checked_mut() = true;
    // Tile Color: Secondary Background on both captures.
    *p.fill_mut() = ColorRef::theme("Secondary Background");
    // right/checkboxlisttile: Checked Color Primary, Content Padding 12 start and end, Border Radius 8.
    *p.color_mut() = ColorRef::theme("Primary");
    p.list_tile_mut().content_padding = Some([12.0, 0.0, 12.0, 0.0]);
    p.list_tile_mut().radius = Some([8.0; 4]);
}

/// Visual Density: the panel's labels and Flutter's VisualDensity.
const DENSITIES: &[(&str, &str)] = &[("Standard", "standard"), ("Dense", "compact")];

const ACTIVE_COLOR: PropSpec = PropSpec { name: "activeColor", label: "Checked Color", ty: PropType::Color, optional: true, help: "the box's fill when checked", binding: Some("color"), fields: &["color"],
    get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("activeColor", v)?; Ok(()) }, ff: None, dart: None };
// Not `color`: the stored `color` is this widget's checked colour (activeColor).
const BORDER_COLOR: PropSpec = PropSpec { name: "borderColor", label: "Check Border Color", ty: PropType::Color, optional: true, help: "the box's outline (Flutter's side); Unchecked Color on the list tile",
    binding: Some("check_border"), fields: &["form.check_border_color"],
    get: |p| color_value(&p.form().check_border_color), set: |p, v| { p.form_mut().check_border_color = color_from("borderColor", v)?; Ok(()) }, ff: None, dart: None };
const CHECK_COLOR: PropSpec = PropSpec { name: "checkColor", label: "Check Color", ty: PropType::Color, optional: true, help: "the tick's colour", binding: Some("check_color"), fields: &["form.check_color"],
    get: |p| color_value(&p.form().check_color), set: |p, v| { p.form_mut().check_color = color_from("checkColor", v)?; Ok(()) }, ff: None, dart: None };
// Not `circular`: the stored `circular` is a ProgressBar's.
const CIRCULAR_CHECK: PropSpec = PropSpec { name: "circularCheck", label: "Circular Check", ty: PropType::Bool, optional: false, help: "a round box (CircleBorder) instead of the radius", binding: None, fields: &["form.circular_check"],
    get: |p| json!(p.form().circular_check), set: |p, v| { p.form_mut().circular_check = from("circularCheck", v)?; Ok(()) }, ff: None, dart: None };
const VISUAL_DENSITY: PropSpec = PropSpec { name: "visualDensity", label: "Density", ty: PropType::Choice(&["standard", "compact"]), optional: false, help: "", binding: None, fields: &["form.density"],
    get: |p| choice_value(DENSITIES, &p.form().density), set: |p, v| { p.form_mut().density = choice_from("visualDensity", DENSITIES, v)?; Ok(()) }, ff: None, dart: None };

static PROPS: [PropSpec; 10] = [
    toggle::initial_value("Checkbox Initial Value").with_ff("checkbox.initialValueValue").with_dart("value"),
    ACTIVE_COLOR.with_ff("checkbox.activeColorValue"),
    BORDER_COLOR,
    CHECK_COLOR,
    PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: false,
        help: "the box's corners (Flutter's shape), unless circularCheck: every corner, or {\"topLeft\": …, \"topRight\": …, \"bottomLeft\": …, \"bottomRight\": …} for each one; a corner can come from a variable (bindings \"radius_tl\", \"radius_tr\", \"radius_bl\", \"radius_br\")",
        binding: Some("radius"), fields: &["form.check_radius", "spec.check_radii"],
        get: |p| list_tile::corners_value(&Some(check_corners(p))),
        set: |p, v| { set_check_corners(p, list_tile::set_corners("borderRadius", v)?.ok_or("\"borderRadius\" is a number or an object of corners")?); Ok(()) }, ff: None, dart: None },
    CIRCULAR_CHECK,
    VISUAL_DENSITY,
    toggle::disable_options("Checkbox Disable Options"),
    toggle::DISABLE_PREVIEW,
    toggle::DISABLED_CHECK_COLOR,
];

static TILE_PROPS: [PropSpec; 18] = [
    toggle::initial_value("Checkbox Initial Value").with_ff("checkboxListTile.initialValueValue"),
    list_tile::TITLE,
    list_tile::SUBTITLE,
    list_tile::TITLE_STYLE,
    list_tile::SUBTITLE_STYLE,
    list_tile::TILE_COLOR.with_ff("checkboxListTile.tileColorValue"),
    ACTIVE_COLOR.with_ff("checkboxListTile.activeColorValue"),
    PropSpec { label: "Unchecked Color", ..BORDER_COLOR },
    CHECK_COLOR,
    // The box's radius has no row, as in the original: Flutter's corners, or a circle (Circular Check).
    PropSpec { help: "a round box (checkboxShape: const CircleBorder()); off, Flutter's corners", ..CIRCULAR_CHECK },
    PropSpec { label: "Checkbox Density", ..VISUAL_DENSITY },
    list_tile::CONTENT_PADDING,
    list_tile::BORDER_RADIUS,
    list_tile::DENSE,
    list_tile::CONTROL_AFFINITY,
    toggle::disable_options("Checkbox Disable Options"),
    toggle::DISABLE_PREVIEW,
    toggle::DISABLED_CHECK_COLOR,
];

/// Checkbox Properties at the original's pixel (71-checkbox/03, 05, 07, 08): Checkbox Initial Value ⚙ over its
/// check, Checked Color ⚙ | Check Border Color ⚙, Check Color ⚙, Border Radius, Circular Check, Density; then Checkbox
/// Disable Options as a head of its own (`SECTIONS`).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
static SECTIONS: [Section; 1] = [Section::Always(&[Row::Editor(Editor::Custom(|ui, ctx| toggle::disable_section(ui, ctx, toggle::CHECK_DISABLE)))])];

/// Density as its list shows it (08: Dense, Padded, Platform Default) and as it is kept.
const DENSITY_LIST: [(&str, &str); 3] = [("Dense", "Dense"), ("Padded", "Standard"), ("Platform Default", "Platform")];

fn panel(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    let ink = kit::FIRST;
    let colors = ink + 29.0 + 34.0;
    let check = colors + kit::PITCH;
    let radius = check + 65.0;
    let circular = radius + 72.0;
    let density = circular + 33.0;
    kit::body(ui, density + kit::UNDER + kit::FIELD + 10.0, |ui, x, w, top| {
        toggle::initial_rows(ui, ctx, x, top + ink, "Checkbox Initial Value");
        toggle::color_row(ui, ctx, x, top + colors, "Checked Color", "activeColor", "color");
        toggle::color_row(ui, ctx, x + kit::RIGHT, top + colors, "Check Border Color", "borderColor", "check_border");
        toggle::color_row(ui, ctx, x, top + check, "Check Color", "checkColor", "check_color");
        let mut corners = check_corners(ctx.props);
        if kit::radius(ui, x, w, top + radius, ctx.id, "radius", &mut corners[0], ctx.bindings, ctx.choices) { set_check_corners(ctx.props, [corners[0]; 4]); }
        let mut on = ctx.props.form().circular_check;
        let mut none = crate::bindings::Bindings::new();
        if kit::switch(ui, x, w, top + circular, (ctx.id, "circular"), "Circular Check", None, &mut none, ctx.choices, &mut on) { ctx.props.form_mut().circular_check = on; }
        kit::label(ui, x, top + density, "Density");
        let current = DENSITY_LIST.iter().position(|(_, v)| *v == ctx.props.form().density).unwrap_or(0);
        let labels: Vec<&str> = DENSITY_LIST.iter().map(|(l, _)| *l).collect();
        if let Some(i) = kit::select(ui, kit::field(x, top + density, w), egui::Id::new(("ck-density", ctx.id)), DENSITY_LIST[current].0, &labels, Some(current), 3) {
            ctx.props.form_mut().density = DENSITY_LIST[i].1.into();
        }
    });
}

/// right/checkboxlisttile (right/strips/switchlisttile): Checkbox Initial Value ⚙, Tile Color ⚙, Checked Color ⚙ |
/// Unchecked Color ⚙, Check Color ⚙, Content Padding, the corners, Circular Check, Dense, Leading, Checkbox Density,
/// then Checkbox Disable Options; Title and Subtitle follow as their own sections.
static TILE_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(|ui, ctx| toggle::tile_panel(ui, ctx, "Checkbox Initial Value", &[(0, 0, "Checked Color", "activeColor", "color"), (0, 1, "Unchecked Color", "borderColor", "check_border"), (1, 0, "Check Color", "checkColor", "check_color")], true, true, toggle::CHECK_DISABLE)))];

/// Border Radius: the corner editor, its ⚙ on "radius" in "All corners" mode and on "radius_tl"… in each corner;
/// different corners are kept in spec "check_radii" (`set_check_corners`).
fn check_radius(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let before = check_corners(ctx.props);
    let mut radius = Some(before);
    crate::right::corner_radius_editor_bound(ui, ("check-radius", id), &mut radius, Some((id, &mut *ctx.bindings, ctx.choices)));
    let after = radius.unwrap_or([0.0; 4]);
    if after != before { set_check_corners(ctx.props, after); }
}

/// The box's corners (top left, top right, bottom left, bottom right): spec "check_radii" when they differ, else
/// Border Radius (`form.check_radius`) on each.
fn check_corners(p: &WidgetProps) -> [f32; 4] {
    p.spec.get("check_radii").and_then(|s| {
        let v: Vec<f32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        (v.len() == 4).then(|| [v[0], v[1], v[2], v[3]])
    }).unwrap_or([p.form().check_radius; 4])
}

/// Keep the corners: Border Radius the top left one, spec "check_radii" all four while they differ.
fn set_check_corners(p: &mut WidgetProps, r: [f32; 4]) {
    p.form_mut().check_radius = r[0];
    if r.iter().all(|v| *v == r[0]) { p.spec.remove("check_radii"); } else { p.spec.insert("check_radii".into(), format!("{},{},{},{}", r[0], r[1], r[2], r[3])); }
}

fn density(f: &crate::model::FormExtras) -> &'static str {
    match f.density.as_str() { "Standard" => "VisualDensity.standard", "Platform" => "VisualDensity.adaptivePlatformDensity", _ => "VisualDensity.compact" }
}

/// The Checkbox on one line (right/checkbox, round13/checkbox): its value, onChanged, colours (the fill through
/// WidgetStateProperty with Disable Options' colour), outline, shape and density.
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = p.form();
    let (head, body) = toggle::on_changed(g, n);
    let active = g.bound_color(p, "color", p.color());
    // Each corner (they differ, or one comes from a variable), else every corner or its variable.
    let corners = check_corners(p);
    let k = crate::widgets::RADIUS_KEYS;
    let radius = if corners.iter().any(|v| *v != corners[0]) || k.iter().any(|key| p.bindings.contains_key(*key)) {
        format!("BorderRadius.only(topLeft: Radius.circular({:.1}), topRight: Radius.circular({:.1}), bottomLeft: Radius.circular({:.1}), bottomRight: Radius.circular({:.1}))",
            g.number(p, k[0], corners[0]), g.number(p, k[1], corners[1]), g.number(p, k[2], corners[2]), g.number(p, k[3], corners[3]))
    } else {
        format!("BorderRadius.circular({:.1})", g.number(p, "radius", f.check_radius))
    };
    let shape = if f.circular_check { "const CircleBorder()".to_string() } else { format!("RoundedRectangleBorder(borderRadius: {radius})") };
    Call::new("Checkbox").one_line()
        .arg("value", toggle::value(g, n))
        .arg_callback("onChanged", head, body)
        .arg("activeColor", active.clone())
        .arg_if(f.disable_options && f.disabled_colors[0] != ColorRef::None, "fillColor", || toggle::disabled_fill(&f.disabled_colors[0], &active))
        .arg("checkColor", g.bound_color(p, "check_color", &f.check_color))
        .arg("side", format!("BorderSide(width: 2, color: {})", g.bound_color(p, "check_border", &f.check_border_color)))
        .arg("shape", shape)
        .arg("visualDensity", density(f))
        .arg("materialTapTargetSize", "MaterialTapTargetSize.shrinkWrap")
}

/// The CheckboxListTile (right/checkboxlisttile) in its tile: the box's colours, outline, its shape only with Circular
/// Check (the original's `const CircleBorder()`; round19/code/CheckboxListTile.dart has none otherwise, a stored
/// `form.check_radius` is unused), density and, with Disable Options' colour, its fill.
pub fn tile_code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = p.form();
    list_tile::code(g, n, "CheckboxListTile", |c| {
        let active = g.bound_color(p, "color", p.color());
        c.arg("activeColor", active.clone())
            .arg("checkColor", g.bound_color(p, "check_color", &f.check_color))
            .arg("side", format!("BorderSide(width: 2, color: {})", g.bound_color(p, "check_border", &f.check_border_color)))
            .arg_if(f.circular_check, "checkboxShape", || "const CircleBorder()".to_string())
            .arg("visualDensity", density(f))
            .arg_if(f.disable_options && f.disabled_colors[0] != ColorRef::None, "fillColor", || toggle::disabled_fill(&f.disabled_colors[0], &active))
    })
}

/// `code()` lowered (conception § 3.5, step 6): the Checkbox's box, `kMinInteractiveDimension` (padded, the phone's
/// theme) or 40 (`MaterialTapTargetSize.shrinkWrap`, what the export writes) plus its density's adjustment
/// (checkbox.dart:515), drawn by `paint`.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::forms as f;
    let d = f::Dart::parse(&code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let padded = d.get("materialTapTargetSize") != Some("MaterialTapTargetSize.shrinkWrap") && f::tap_target_padded(cx);
    let size = f::toggle_size(padded, d.get("visualDensity") == Some("VisualDensity.compact"));
    f::painted_leaf(cx, n, size, 0, "Checkbox")
}

/// The CheckboxListTile: its ListTile (`list_tile::tile_build`) with the Checkbox the tile makes
/// (checkbox_list_tile.dart: `materialTapTargetSize: shrinkWrap`, the theme's density: 40 × 40).
pub fn tile_build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::forms as f;
    let d = f::Dart::parse(&tile_code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let control = f::painted_leaf(cx, n, f::toggle_size(false, false), 0, "Checkbox");
    list_tile::tile_build(cx, n, &d, "CheckboxListTile", Some(control))
}

/// The box of a Checkbox (or of a CheckboxListTile's Checkbox, part 0) in its rectangle (moved from render.rs);
/// a CheckboxListTile's icons are the ListTile's parts.
pub fn paint(r: &crate::render::Renderer, n: &Node, part: u8, rect: egui::Rect) {
    let p = &n.props;
    if part != 0 {
        return list_tile::paint(r, n, part, rect);
    }
    let on = r.rt(n.id).and_then(|v| v.on).unwrap_or(p.checked());
    r.draw_check_with(rect.center(), on, r.preview_disabled(p, 0).unwrap_or_else(|| r.color(p.color())), Some(p.form()));
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schemas_tell_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Checkbox).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["initialValue"]["default"], json!(true));
        assert_eq!(props["initialValue"]["bindable"], json!("checked"));
        assert_eq!(props["borderColor"]["default"], json!("Alternate"));
        assert_eq!(props["borderRadius"]["bindable"], json!("radius"));
        assert_eq!(props["visualDensity"]["default"], json!("compact"));
        assert_eq!(props["disableOptions"]["bindable"], json!("disabled"));
        assert_eq!(props["disabledCheckColor"]["nullable"], json!(true));
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::CheckboxListTile).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::LIST_TILE.props.len());
        assert_eq!(props["title"]["default"], json!("Title"));
        assert_eq!(props["subtitle"]["bindable"], json!("label"));
        assert_eq!(props["titleStyle"]["default"]["themeStyle"], json!("Title Large"));
        assert_eq!(props["subtitleStyle"]["default"]["color"], json!("Secondary Text"));
        assert_eq!(props["borderRadius"]["default"], json!(8.0));
        assert_eq!(props["contentPadding"]["default"], json!([12.0, 0.0, 12.0, 0.0]));
        assert_eq!(props["controlAffinity"]["default"], json!("trailing"));
        assert!(props.get("checkboxRadius").is_none());
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Checkbox");
        let check = Node::new(Kind::Checkbox);
        let id = check.id;
        p.pages[0].root.children.push(check);
        let set = json!({ "initialValue": false, "activeColor": "#FF5722", "borderColor": "Secondary", "checkColor": "Primary Text", "borderRadius": 6,
            "visualDensity": "standard", "disableOptions": true, "disabledCheckColor": "Alternate" });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.checked(), n.props.form().density.as_str(), n.props.form().check_radius), (false, "Standard", 6.0));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("Checkbox(value: (_values['{id}'] as bool? ?? false), onChanged: (v) async {{\nsafeSetState(() {{ _values['{id}'] = v; }});\n}}, activeColor: Color(0xFFFF5722), fillColor: WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.disabled) ? context.appColors.alternate : states.contains(WidgetState.selected) ? Color(0xFFFF5722) : null), checkColor: context.appColors.primaryText, side: BorderSide(width: 2, color: context.appColors.secondary), shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(6.0)), visualDensity: VisualDensity.standard, materialTapTargetSize: MaterialTapTargetSize.shrinkWrap),");
        assert!(code.contains(&expected), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["visualDensity"], json!("standard"));
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "visualDensity": "tight" }) }).is_err());
    }

    #[test]
    fn set_props_takes_flutter_names_on_the_tile() {
        let mut p = Project::blank("CheckboxListTile");
        let tile = Node::new(Kind::CheckboxListTile);
        let id = tile.id;
        p.pages[0].root.children.push(tile);
        let set = json!({ "title": "Accept", "subtitle": "", "titleStyle": { "fontSize": 18, "color": "Primary", "textAlign": "center", "overflow": "fade" }, "tileColor": null,
            "circularCheck": false, "borderRadius": { "topLeft": 4, "bottomRight": 4 }, "contentPadding": null, "dense": true, "controlAffinity": "leading" });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.list_tile().radius, n.props.list_tile().leading, n.props.list_tile().title.style.as_str()), (Some([4.0, 0.0, 0.0, 4.0]), true, "Title Large"));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("            Material(color: Colors.transparent, child:\n            CheckboxListTile(\n              value: (_values['{id}'] as bool? ?? true),\n              onChanged: (v) async {{\nsafeSetState(() {{ _values['{id}'] = v; }});\n}},\n              title: Text('Accept', style: context.appTextStyles.titleLarge.override(color: context.appColors.primary, fontSize: 18.0), textAlign: TextAlign.center, overflow: TextOverflow.fade),\n              activeColor: context.appColors.primary,\n              checkColor: context.appColors.info,\n              side: BorderSide(width: 2, color: context.appColors.alternate),\n              visualDensity: VisualDensity.compact,\n              dense: true,\n              controlAffinity: ListTileControlAffinity.leading,\n              shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(4.0), topRight: Radius.circular(0.0), bottomLeft: Radius.circular(0.0), bottomRight: Radius.circular(4.0))),\n            )),\n");
        assert!(code.contains(&expected), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["borderRadius"], json!({ "topLeft": 4.0, "topRight": 0.0, "bottomLeft": 0.0, "bottomRight": 4.0 }));
        assert_eq!(view["props"]["titleStyle"]["textAlign"], json!("center"));
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "titleStyle": { "size": 3 } }) }).is_err());
    }

    /// The CheckboxListTile's box follows the original (round19/code/CheckboxListTile.dart): no checkboxShape (Flutter's
    /// corners) except with Circular Check, the original's `const CircleBorder()`; checkboxRadius, which no panel row
    /// shows, is no longer a prop of the agent (a stored radius stays, unused).
    #[test]
    fn the_tile_writes_a_checkbox_shape_only_with_circular_check() {
        let mut p = Project::blank("CheckboxListTile");
        let plain = Node::new(Kind::CheckboxListTile);
        let mut circular = Node::new(Kind::CheckboxListTile);
        circular.props.form_mut().circular_check = true;
        let mut radius = Node::new(Kind::CheckboxListTile);
        radius.props.form_mut().check_radius = 9.0;
        let id = plain.id;
        p.pages[0].root.children = vec![plain, circular, radius];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert_eq!(code.matches("checkboxShape: ").count(), 1, "{code}");
        assert!(code.contains("checkboxShape: const CircleBorder(),\n"), "{code}");
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::CheckboxListTile).unwrap();
        assert!(schema["props"].get("checkboxRadius").is_none());
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "checkboxRadius": 2 }) }).is_err());
    }

    fn bind(n: &mut Node, key: &str) {
        n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": "value", "ty": "Double" })).unwrap());
    }

    fn bug_project() -> Project {
        let mut p = Project::blank("Bugs");
        p.app_state.push(crate::model::Variable::new("value", crate::model::VarType::Double, "4"));
        p
    }

    /// Border Radius in "Each corner" mode keeps every corner (spec "check_radii") and the corners' ⚙ are exported
    /// (bug: only the top left corner was kept, the corners' ⚙ never exported).
    #[test]
    fn each_corner_of_the_border_radius_is_kept_and_exported() {
        let mut p = bug_project();
        let check = Node::new(Kind::Checkbox);
        let id = check.id;
        let mut bound = Node::new(Kind::Checkbox);
        bind(&mut bound, "radius_tr");
        p.pages[0].root.children = vec![check, bound];
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id,
            props: json!({ "borderRadius": { "topLeft": 2, "topRight": 4, "bottomLeft": 6, "bottomRight": 8 } }) }).unwrap();
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["borderRadius"], json!({ "topLeft": 2.0, "topRight": 4.0, "bottomLeft": 6.0, "bottomRight": 8.0 }));
        assert_eq!(p.pages[0].root.find(id).unwrap().props.spec.get("check_radii").map(String::as_str), Some("2,4,6,8"));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(2.0), topRight: Radius.circular(4.0), bottomLeft: Radius.circular(6.0), bottomRight: Radius.circular(8.0))),"), "{code}");
        assert!(code.contains("shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(4.0), topRight: Radius.circular((appValue).toDouble()), bottomLeft: Radius.circular(4.0), bottomRight: Radius.circular(4.0))),"), "{code}");
    }

    /// The list tiles' Border Radius ⚙ in "All corners" mode (binding "radius") is exported (bug: only the corners'
    /// ⚙ were read).
    #[test]
    fn the_tiles_all_corners_variable_is_exported() {
        let mut p = bug_project();
        for kind in [Kind::CheckboxListTile, Kind::SwitchListTile] {
            let mut tile = Node::new(kind);
            bind(&mut tile, "radius");
            p.pages[0].root.children.push(tile);
        }
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert_eq!(code.matches("shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular((appValue).toDouble())),").count(), 2, "{code}");
    }

    /// Density's list (71-checkbox/08): Dense, Padded, Platform Default, written as compact, standard and the
    /// platform's density.
    #[test]
    fn the_three_densities_are_written() {
        for (kept, dart) in [("Dense", "VisualDensity.compact"), ("Standard", "VisualDensity.standard"), ("Platform", "VisualDensity.adaptivePlatformDensity")] {
            let mut p = Project::blank("Density");
            let mut check = Node::new(Kind::Checkbox);
            check.props.form_mut().density = kept.into();
            p.pages[0].root.children.push(check);
            let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
            assert!(code.contains(&format!("visualDensity: {dart}")), "{code}");
        }
    }
}
