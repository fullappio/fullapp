//! Checkbox and CheckboxListTile in the widget registry (PLAN_MIGRATION.md, phase 4, family 3): their value,
//! onChanged and Disable Options are crate::widgets::toggle's, the tile around the CheckboxListTile's box
//! crate::widgets::list_tile's.

use super::panel::{Cell, Editor, PanelCtx, Row};
use super::{choice_from, choice_value, color_from, color_value, from, list_tile, toggle, PropSpec, PropType, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node, VarType};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Checkbox,
    description: "A checkbox whose value the page keeps; its On Toggled On / Off actions run when it is ticked or unticked. Initial Value can come from a Boolean variable (binding \"checked\").",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
};

pub static LIST_TILE: WidgetSpec = WidgetSpec {
    kind: Kind::CheckboxListTile,
    description: "A list tile with a title, a subtitle and a checkbox whose value the page keeps; its On Toggled On / Off actions run when it is ticked or unticked.",
    props: &TILE_PROPS,
    rules: super::no_rules,
    panel: &TILE_PANEL,
    sections: &list_tile::SECTIONS,
};

/// Visual Density: the panel's labels and Flutter's VisualDensity.
const DENSITIES: &[(&str, &str)] = &[("Standard", "standard"), ("Dense", "compact")];

const ACTIVE_COLOR: PropSpec = PropSpec { name: "activeColor", label: "Checked Color", ty: PropType::Color, optional: true, help: "the box's fill when checked", binding: Some("color"), fields: &["color"],
    get: |p| color_value(&p.color), set: |p, v| { p.color = color_from("activeColor", v)?; Ok(()) } };
// Not `color`: the stored `color` is this widget's checked colour (activeColor).
const BORDER_COLOR: PropSpec = PropSpec { name: "borderColor", label: "Check Border Color", ty: PropType::Color, optional: true, help: "the box's outline (Flutter's side); Unchecked Color on the list tile",
    binding: Some("check_border"), fields: &["form.check_border_color"],
    get: |p| color_value(&p.form.check_border_color), set: |p, v| { p.form.check_border_color = color_from("borderColor", v)?; Ok(()) } };
const CHECK_COLOR: PropSpec = PropSpec { name: "checkColor", label: "Check Color", ty: PropType::Color, optional: true, help: "the tick's colour", binding: Some("check_color"), fields: &["form.check_color"],
    get: |p| color_value(&p.form.check_color), set: |p, v| { p.form.check_color = color_from("checkColor", v)?; Ok(()) } };
// Not `circular`: the stored `circular` is a ProgressBar's.
const CIRCULAR_CHECK: PropSpec = PropSpec { name: "circularCheck", label: "Circular Check", ty: PropType::Bool, optional: false, help: "a round box (CircleBorder) instead of the radius", binding: None, fields: &["form.circular_check"],
    get: |p| json!(p.form.circular_check), set: |p, v| { p.form.circular_check = from("circularCheck", v)?; Ok(()) } };
const VISUAL_DENSITY: PropSpec = PropSpec { name: "visualDensity", label: "Density", ty: PropType::Choice(&["standard", "compact"]), optional: false, help: "", binding: None, fields: &["form.density"],
    get: |p| choice_value(DENSITIES, &p.form.density), set: |p, v| { p.form.density = choice_from("visualDensity", DENSITIES, v)?; Ok(()) } };

static PROPS: [PropSpec; 10] = [
    toggle::initial_value("Checkbox Initial Value"),
    ACTIVE_COLOR,
    BORDER_COLOR,
    CHECK_COLOR,
    PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: false, help: "the box's corners (Flutter's shape), unless circularCheck", binding: Some("radius"), fields: &["form.check_radius"],
        get: |p| json!(p.form.check_radius), set: |p, v| { p.form.check_radius = from("borderRadius", v)?; Ok(()) } },
    CIRCULAR_CHECK,
    VISUAL_DENSITY,
    toggle::disable_options("Checkbox Disable Options"),
    toggle::DISABLE_PREVIEW,
    toggle::DISABLED_CHECK_COLOR,
];

static TILE_PROPS: [PropSpec; 19] = [
    toggle::initial_value("Checkbox Initial Value"),
    list_tile::TITLE,
    list_tile::SUBTITLE,
    list_tile::TITLE_STYLE,
    list_tile::SUBTITLE_STYLE,
    list_tile::TILE_COLOR,
    ACTIVE_COLOR,
    PropSpec { label: "Unchecked Color", ..BORDER_COLOR },
    CHECK_COLOR,
    // Not in the panel; written in checkboxShape.
    PropSpec { name: "checkboxRadius", label: "Checkbox Radius", ty: PropType::Number, optional: false, help: "the box's corners (Flutter's checkboxShape), unless circularCheck; not in the panel", binding: None, fields: &["form.check_radius"],
        get: |p| json!(p.form.check_radius), set: |p, v| { p.form.check_radius = from("checkboxRadius", v)?; Ok(()) } },
    CIRCULAR_CHECK,
    PropSpec { label: "Checkbox Density", ..VISUAL_DENSITY },
    list_tile::CONTENT_PADDING,
    list_tile::BORDER_RADIUS,
    list_tile::DENSE,
    list_tile::CONTROL_AFFINITY,
    toggle::disable_options("Checkbox Disable Options"),
    toggle::DISABLE_PREVIEW,
    toggle::DISABLED_CHECK_COLOR,
];

/// right/checkbox (right/strips/checkbox): Checkbox Initial Value ⚙, Checked Color ⚙ | Check Border Color ⚙, Check
/// Color ⚙, Border Radius (the corner editor, one value, ⚙), Circular Check, Density, then Checkbox Disable Options.
static PANEL: [Row; 7] = [
    Row::Editor(Editor::Custom(|ui, ctx| toggle::initial_value_row(ui, ctx, "Checkbox Initial Value"))),
    Row::Columns([
        Cell::bound("Checked Color", "color", VarType::Color, Editor::Color("activeColor", "cc", "")),
        Cell::bound("Check Border Color", "check_border", VarType::Color, Editor::Color("borderColor", "cbc", "")),
    ]),
    Row::Columns([Cell::bound("Check Color", "check_color", VarType::Color, Editor::Color("checkColor", "ckc", "")), Cell::none()]),
    Row::Editor(Editor::Custom(check_radius)),
    Row::Switch("circularCheck", "Circular Check", ""),
    Row::Labeled("Density", "", Editor::Choice("visualDensity", DENSITIES)),
    Row::Editor(Editor::Custom(|ui, ctx| toggle::disable_block(ui, ctx, toggle::CHECK_DISABLE))),
];

/// right/checkboxlisttile (right/strips/switchlisttile): Checkbox Initial Value ⚙, Tile Color ⚙, Checked Color ⚙ |
/// Unchecked Color ⚙, Check Color ⚙, Content Padding, the corners, Circular Check, Dense, Leading, Checkbox Density,
/// then Checkbox Disable Options; Title and Subtitle follow as their own sections.
static TILE_PANEL: [Row; 11] = [
    Row::Editor(Editor::Custom(|ui, ctx| toggle::initial_value_row(ui, ctx, "Checkbox Initial Value"))),
    list_tile::TILE_COLOR_ROW,
    Row::Columns([
        Cell::bound("Checked Color", "color", VarType::Color, Editor::Color("activeColor", "lc", "")),
        Cell::bound("Unchecked Color", "check_border", VarType::Color, Editor::Color("borderColor", "lt-unchecked", "")),
    ]),
    Row::Columns([Cell::bound("Check Color", "check_color", VarType::Color, Editor::Color("checkColor", "lt-check", "")), Cell::none()]),
    list_tile::PADDING_ROW,
    list_tile::RADIUS_ROW,
    Row::Switch("circularCheck", "Circular Check", ""),
    list_tile::DENSE_ROW,
    list_tile::LEADING_ROW,
    Row::Labeled("Checkbox Density", "", Editor::Choice("visualDensity", DENSITIES)),
    Row::Editor(Editor::Custom(|ui, ctx| toggle::disable_block(ui, ctx, toggle::CHECK_DISABLE))),
];

/// Border Radius: the corner editor on one value (every corner the same), its ⚙ on "radius"; in "Each corner" mode
/// only the top left corner is kept.
fn check_radius(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let f = &mut ctx.props.form;
    let mut radius = Some([f.check_radius; 4]);
    crate::right::corner_radius_editor_bound(ui, ("check-radius", id), &mut radius, Some((id, &mut *ctx.bindings, ctx.choices)));
    f.check_radius = radius.map(|r| r[0]).unwrap_or(0.0);
}

fn density(f: &crate::model::FormExtras) -> &'static str {
    if f.density == "Standard" { "VisualDensity.standard" } else { "VisualDensity.compact" }
}

/// The Checkbox on one line (right/checkbox, round13/checkbox): its value, onChanged, colours (the fill through
/// WidgetStateProperty with Disable Options' colour), outline, shape and density.
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = &p.form;
    let (head, body) = toggle::on_changed(g, n);
    let active = g.bound_color(p, "color", &p.color);
    let shape = if f.circular_check { "const CircleBorder()".to_string() } else { format!("RoundedRectangleBorder(borderRadius: BorderRadius.circular({:.1}))", g.number(p, "radius", f.check_radius)) };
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

/// The CheckboxListTile (right/checkboxlisttile) in its tile: the box's colours, outline, shape (its radius isn't
/// bindable), density and, with Disable Options' colour, its fill.
pub fn tile_code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = &p.form;
    list_tile::code(g, n, "CheckboxListTile", |c| {
        let active = g.bound_color(p, "color", &p.color);
        let shape = if f.circular_check { "const CircleBorder()".to_string() } else { format!("RoundedRectangleBorder(borderRadius: BorderRadius.circular({:.1}))", f.check_radius) };
        c.arg("activeColor", active.clone())
            .arg("checkColor", g.bound_color(p, "check_color", &f.check_color))
            .arg("side", format!("BorderSide(width: 2, color: {})", g.bound_color(p, "check_border", &f.check_border_color)))
            .arg("checkboxShape", shape)
            .arg("visualDensity", density(f))
            .arg_if(f.disable_options && f.disabled_colors[0] != ColorRef::None, "fillColor", || toggle::disabled_fill(&f.disabled_colors[0], &active))
    })
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schemas_tell_every_prop() {
        let schema = crate::widgets::schema(Kind::Checkbox).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["initialValue"]["default"], json!(true));
        assert_eq!(props["initialValue"]["bindable"], json!("checked"));
        assert_eq!(props["borderColor"]["default"], json!("Alternate"));
        assert_eq!(props["borderRadius"]["bindable"], json!("radius"));
        assert_eq!(props["visualDensity"]["default"], json!("compact"));
        assert_eq!(props["disableOptions"]["bindable"], json!("disabled"));
        assert_eq!(props["disabledCheckColor"]["nullable"], json!(true));
        let schema = crate::widgets::schema(Kind::CheckboxListTile).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::LIST_TILE.props.len());
        assert_eq!(props["title"]["default"], json!("Title"));
        assert_eq!(props["subtitle"]["bindable"], json!("label"));
        assert_eq!(props["titleStyle"]["default"]["themeStyle"], json!("Title Large"));
        assert_eq!(props["subtitleStyle"]["default"]["color"], json!("Secondary Text"));
        assert_eq!(props["borderRadius"]["default"], json!(8.0));
        assert_eq!(props["contentPadding"]["default"], json!([12.0, 0.0, 12.0, 0.0]));
        assert_eq!(props["controlAffinity"]["default"], json!("trailing"));
        assert_eq!(props["checkboxRadius"]["default"], json!(4.0));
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
        assert_eq!((n.props.checked, n.props.form.density.as_str(), n.props.form.check_radius), (false, "Standard", 6.0));
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let expected = format!("Checkbox(value: (_ffValues['{id}'] as bool? ?? false), onChanged: (v) async {{\nsafeSetState(() {{ _ffValues['{id}'] = v; }});\n}}, activeColor: Color(0xFFFF5722), fillColor: WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.disabled) ? FlutterFlowTheme.of(context).alternate : states.contains(WidgetState.selected) ? Color(0xFFFF5722) : null), checkColor: FlutterFlowTheme.of(context).primaryText, side: BorderSide(width: 2, color: FlutterFlowTheme.of(context).secondary), shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(6.0)), visualDensity: VisualDensity.standard, materialTapTargetSize: MaterialTapTargetSize.shrinkWrap),");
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
            "checkboxRadius": 2, "circularCheck": false, "borderRadius": { "topLeft": 4, "bottomRight": 4 }, "contentPadding": null, "dense": true, "controlAffinity": "leading" });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.list_tile.radius, n.props.list_tile.leading, n.props.list_tile.title.style.as_str()), (Some([4.0, 0.0, 0.0, 4.0]), true, "Title Large"));
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let expected = format!("            Material(color: Colors.transparent, child:\n            CheckboxListTile(\n              value: (_ffValues['{id}'] as bool? ?? true),\n              onChanged: (v) async {{\nsafeSetState(() {{ _ffValues['{id}'] = v; }});\n}},\n              title: Text('Accept', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primary, fontSize: 18.0), textAlign: TextAlign.center, overflow: TextOverflow.fade),\n              activeColor: FlutterFlowTheme.of(context).primary,\n              checkColor: FlutterFlowTheme.of(context).info,\n              side: BorderSide(width: 2, color: FlutterFlowTheme.of(context).alternate),\n              checkboxShape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(2.0)),\n              visualDensity: VisualDensity.compact,\n              dense: true,\n              controlAffinity: ListTileControlAffinity.leading,\n              shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(4.0), topRight: Radius.circular(0.0), bottomLeft: Radius.circular(0.0), bottomRight: Radius.circular(4.0))),\n            )),\n");
        assert!(code.contains(&expected), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["borderRadius"], json!({ "topLeft": 4.0, "topRight": 0.0, "bottomLeft": 0.0, "bottomRight": 4.0 }));
        assert_eq!(view["props"]["titleStyle"]["textAlign"], json!("center"));
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "titleStyle": { "size": 3 } }) }).is_err());
    }
}
