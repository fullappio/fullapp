//! SlidableListTile and its SlidableActionWidget children in the widget registry (PLAN_MIGRATION.md, phase 4, family
//! 4): a ListTile in a Slidable (flutter_slidable) whose end action pane holds one SlidableAction per child
//! (ListTileCodeGen.internalGenerateCode 0x45ab84 with Slidable on, SlidableActionWidgetCodeGen 0x474864). An action
//! has no code of its own outside its tile.
//!
//! "Slidable Properties" (FFListTileClass.internalPropertyEditors 0xd60b04), after Value Key on a ListTile and on a
//! SlidableListTile, turns one into the other and adds actions: it needs the node (its kind and children),
//! `slidable_properties`, called by right.rs. The action is a child kind: its panel replaces the whole properties
//! panel (`action_panel`).

use super::panel::{Editor, PanelCtx, Row, Section};
use super::{color_from, color_value, from, list_tile, PropSpec, PropType, WidgetSpec};
use crate::app::{FlowApp, ACCENT, MUTED};
use crate::codegen::{esc, icon, style, Gen};
use crate::dart::Call;
use crate::model::{Action, Kind, Node, Trigger, VarType};
use crate::right::{color_field, row, section, style_combo, switch_line};
use egui::{Color32, RichText, Ui};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::SlidableListTile,
    description: "A ListTile in a Slidable (flutter_slidable): sliding it reveals its SlidableActionWidget children (at least one; \"Add Action\" in its panel adds one), each a label, a colour, an icon and On Tap actions. Its title and subtitle use theme text styles.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
};

pub static ACTION: WidgetSpec = WidgetSpec {
    kind: Kind::SlidableActionWidget,
    description: "One action of a SlidableListTile (only as its child): a label, a background colour and an icon; its On Tap actions run when it is pressed.",
    props: &ACTION_PROPS,
    rules: super::no_rules,
    panel: &[],
    sections: &ACTION_SECTIONS,
};

static PROPS: [PropSpec; 7] = [
    PropSpec { label: "Title", ..list_tile::TITLE },
    PropSpec { name: "titleThemeStyle", label: "Title Style", ty: PropType::Text, optional: false, help: "the title's theme text style", binding: None, fields: &["style"],
        get: |p| json!(p.style), set: |p, v| { p.style = from("titleThemeStyle", v)?; Ok(()) } },
    PropSpec { label: "Subtitle", ..list_tile::SUBTITLE },
    PropSpec { name: "subtitleThemeStyle", label: "Subtitle Style", ty: PropType::Text, optional: false, help: "the subtitle's theme text style", binding: None, fields: &["subtitle_style"],
        get: |p| json!(p.subtitle_style), set: |p, v| { p.subtitle_style = from("subtitleThemeStyle", v)?; Ok(()) } },
    PropSpec { name: "trailingIcon", label: "Trailing Icon", ty: PropType::Text, optional: false, help: "the trailing icon's name, written without colour or size; empty for none", binding: None,
        fields: &["icon"], get: |p| json!(p.icon), set: |p, v| { p.icon = from("trailingIcon", v)?; Ok(()) } },
    PropSpec { label: "Color", help: "the tile's fill (null: transparent); from a variable with the binding \"fill\"", ..list_tile::TILE_COLOR },
    // Written in the ListTile's shape.
    PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: false, help: "every corner of the tile (BorderRadius.circular)", binding: Some("radius"),
        fields: &["radius"], get: |p| json!(p.radius), set: |p, v| { p.radius = from("borderRadius", v)?; Ok(()) } },
];

// Not `label` (Flutter's name): the stored `label` is another field (a subtitle, a URL…).
static ACTION_PROPS: [PropSpec; 3] = [
    PropSpec { name: "actionLabel", label: "Text", ty: PropType::Text, optional: false, help: "the action's label (Flutter's label)", binding: Some("text"), fields: &["text"],
        get: |p| json!(p.text), set: |p, v| { p.text = from("actionLabel", v)?; Ok(()) } },
    PropSpec { name: "backgroundColor", label: "Color", ty: PropType::Color, optional: true, help: "the action's background", binding: Some("color"), fields: &["color"],
        get: |p| color_value(&p.color), set: |p, v| { p.color = color_from("backgroundColor", v)?; Ok(()) } },
    PropSpec { name: "icon", label: "Icon", ty: PropType::Text, optional: false, help: "the icon's name; empty for none", binding: None, fields: &["icon"],
        get: |p| json!(p.icon), set: |p, v| { p.icon = from("icon", v)?; Ok(()) } },
];

/// "SlidableListTile Properties": Title ⚙, Title Style, Subtitle ⚙, Subtitle Style, Trailing Icon, Color ⚙ (on
/// "fill"), each a property row (bindings::row), then Border Radius ⚙ (on "radius").
static PANEL: [Row; 7] = [
    Row::Editor(Editor::Custom(title)),
    Row::Editor(Editor::Custom(title_style)),
    Row::Editor(Editor::Custom(subtitle)),
    Row::Editor(Editor::Custom(subtitle_style)),
    Row::Editor(Editor::Custom(trailing_icon)),
    Row::Editor(Editor::Custom(tile_color)),
    Row::Editor(Editor::Custom(border_radius)),
];

fn title(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    crate::bindings::row(ui, "Title", ctx.kind, ctx.id, ctx.bindings, ctx.choices, |ui| { ui.text_edit_singleline(&mut p.text); });
}

fn title_style(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, theme, p) = (ctx.id, ctx.theme, &mut *ctx.props);
    crate::bindings::row(ui, "Title Style", ctx.kind, id, ctx.bindings, ctx.choices, |ui| style_combo(ui, ("slts", id), &mut p.style, theme));
}

fn subtitle(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    crate::bindings::row(ui, "Subtitle", ctx.kind, ctx.id, ctx.bindings, ctx.choices, |ui| { ui.text_edit_singleline(&mut p.label); });
}

fn subtitle_style(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, theme, p) = (ctx.id, ctx.theme, &mut *ctx.props);
    crate::bindings::row(ui, "Subtitle Style", ctx.kind, id, ctx.bindings, ctx.choices, |ui| style_combo(ui, ("slss", id), &mut p.subtitle_style, theme));
}

/// A checkbox (arrow_forward_ios when ticked), then the icon.
fn trailing_icon(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, p) = (ctx.id, &mut *ctx.props);
    crate::bindings::row(ui, "Trailing Icon", ctx.kind, id, ctx.bindings, ctx.choices, |ui| {
        let mut has = !p.icon.is_empty();
        if ui.checkbox(&mut has, "").changed() {
            p.icon = if has { "arrow_forward_ios".into() } else { String::new() };
        }
        if has {
            crate::left::icon_combo(ui, &format!("sl{id}"), &mut p.icon);
        }
    });
}

/// Color ⚙, the tile colour: its ⚙ on "fill", the binding the export reads.
fn tile_color(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, theme, p) = (ctx.id, ctx.theme, &mut *ctx.props);
    crate::bindings::row_keyed(ui, "Color", id, "fill", VarType::Color, ctx.bindings, ctx.choices, |ui| color_field(ui, ("slt", id), &mut p.fill, theme, true));
}

/// Border Radius ⚙ (every corner of the tile), in half the width.
fn border_radius(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, p) = (ctx.id, &mut *ctx.props);
    let (bindings, choices) = (&mut *ctx.bindings, ctx.choices);
    ui.allocate_ui(egui::vec2(ui.available_width() / 2.0, 52.0), |ui| {
        crate::bindings::row_keyed(ui, "Border Radius", id, "radius", VarType::Double, bindings, choices, |ui| { crate::right::value_box(ui, ("slt-radius", id), &mut p.radius); });
    });
}

/// FFSlidableActionWidgetClass.internalPropertyEditors (0xe18a8c): Text, Color and Icon, without ⚙ (the variables
/// the action may have, from an import or the agent, are exported as they are).
static ACTION_SECTIONS: [Section; 1] = [Section::Titled("Slidable Action Widget Properties", "text color icon", &[
    Row::Editor(Editor::Custom(|ui, _| { ui.label(RichText::new("Appearance properties for this Slidable Action Widget.").color(MUTED).size(12.0)); })),
    Row::Editor(Editor::Custom(|ui, ctx| row(ui, "Text", |ui| { ui.text_edit_singleline(&mut ctx.props.text); }))),
    Row::Editor(Editor::Custom(|ui, ctx| row(ui, "Color", |ui| color_field(ui, ("sa-color", ctx.id), &mut ctx.props.color, ctx.theme, false)))),
    Row::Editor(Editor::Custom(action_icon)),
])];

/// A checkbox (delete_outline_rounded when ticked), then the icon.
fn action_icon(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, p) = (ctx.id, &mut *ctx.props);
    row(ui, "Icon", |ui| {
        let mut has = !p.icon.is_empty();
        if ui.checkbox(&mut has, "").changed() {
            p.icon = if has { "delete_outline_rounded".into() } else { String::new() };
        }
        if has {
            crate::left::icon_combo(ui, &format!("sa-icon{id}"), &mut p.icon);
        }
    });
}

/// "Slidable Properties" (round14/slidable): the Slidable switch turns a ListTile into a SlidableListTile with one
/// default action and back (without actions); while slidable, "Open Slidable" (the canvas shows it slid open) and
/// "Add Action" (createDefaultSlidableActionWidget 0xd62af0) side by side.
pub fn slidable_properties(ui: &mut Ui, q: &str, n: &mut Node) {
    let q = q.to_string();
    let mut slidable = n.kind == Kind::SlidableListTile;
    let mut add = false;
    let id = n.id;
    section(ui, &q, "Slidable Properties", "slidable action add open", |ui| {
        switch_line(ui, "Slidable", false, &mut slidable).on_hover_text("Toggle whether this ListTile is slidable and add slidable actions.");
        if slidable {
            let open_id = egui::Id::new(("slidable-open", id));
            let open = ui.ctx().data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
            ui.columns(2, |cols| {
                let button = |ui: &mut Ui, text: &str| ui.add_sized([ui.available_width(), 34.0], egui::Button::new(RichText::new(text).color(Color32::WHITE).strong()).fill(ACCENT).corner_radius(8));
                if button(&mut cols[0], "Open Slidable").clicked() { cols[0].ctx().data_mut(|d| d.insert_temp(open_id, !open)); }
                add = button(&mut cols[1], "Add Action").clicked();
            });
        }
    });
    if slidable != (n.kind == Kind::SlidableListTile) {
        if slidable {
            n.kind = Kind::SlidableListTile;
            n.children = vec![Node::new(Kind::SlidableActionWidget)];
        } else {
            n.kind = Kind::ListTile;
            n.children.clear();
        }
    } else if add {
        n.children.push(Node::new(Kind::SlidableActionWidget));
    }
}

/// The whole properties panel of an action: the registry's sections.
pub fn action_panel(app: &mut FlowApp, ui: &mut Ui) {
    let theme = app.project.theme.clone();
    let q = app.prop_query.clone();
    let Some(n) = app.selected_node_mut() else { return };
    let mut bindings = n.props.bindings.clone();
    let mut ctx = PanelCtx { kind: Kind::SlidableActionWidget, id: n.id, props: &mut n.props, theme: &theme, bindings: &mut bindings, choices: &[], assets: &[], custom_icons: &[],
        spacing_tokens: &[], fields: &mut n.inspector.widget_fields, children: &n.children, media_directory: std::path::Path::new(""), imported: None, undone: false,
        testing_key: &mut n.inspector.testing_key, query: &q, components: &[], paginated: false, index_host: None, name: "", columns: None, select_parent: false, vars: &[],
        custom_code: &[], component_definitions: &[], component_arguments: &mut n.inspector.component_arguments, open_custom: None, open_flow: None };
    super::panel::draw(ui, ACTION.panel, &mut ctx);
    super::panel::draw_sections(ui, &q, ACTION.sections, &mut ctx);
}

/// ListTileCodeGen.projectErrorsInternal (0x4df14c): a SlidableListTile without any action, an error.
/// `project_issues` checks it at its place (before the nested primary scroll check and the widget's other checks),
/// so it stays there rather than in the kind's rules.
pub fn missing_actions(n: &Node) -> Option<(u8, String)> {
    (n.kind == Kind::SlidableListTile && !n.children.iter().any(|c| c.kind == Kind::SlidableActionWidget))
        .then(|| (2, "ListTile is slidable but has no Slidable Actions".to_string()))
}

/// `Slidable(endActionPane: ActionPane(…, children: [the actions]), child: Material(child: ListTile(…)))` for a call
/// written at `ind`: a quarter of the tile's width per action (extentRatio, at most the whole width: ActionPane
/// asserts 0 < extentRatio <= 1), the title and subtitle in their theme styles, the trailing icon, Color and Border
/// Radius.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let actions: Vec<&Node> = n.children.iter().filter(|c| c.kind == Kind::SlidableActionWidget).collect();
    let calls: Vec<Call> = actions.iter().map(|a| action_code(g, a, ind + 4)).collect();
    let pane = Call::new("ActionPane")
        .arg("motion", "const ScrollMotion()")
        .arg("extentRatio", format!("{}", (actions.len().max(1) as f64 * 0.25).min(1.0)))
        .arg_list("children", calls);
    let tile = Call::new("ListTile")
        .arg("title", format!("Text({}, style: {})", g.bound_text(p, "text", &p.text), style(&p.style)))
        .arg_if(!p.label.is_empty() || p.bindings.contains_key("label"), "subtitle", || format!("Text({}, style: {})", g.bound_text(p, "label", &p.label), style(&p.subtitle_style)))
        .arg_if(!p.icon.is_empty(), "trailing", || format!("Icon({})", icon(&p.icon)))
        .arg("tileColor", g.bound_color(p, "fill", &p.fill))
        .arg("shape", format!("RoundedRectangleBorder(borderRadius: BorderRadius.circular({:.1}))", g.number(p, "radius", p.radius)));
    Call::new("Slidable")
        .arg_call("endActionPane", pane)
        .arg_call("child", Call::new("Material").arg("color", "Colors.transparent").arg_call("child", tile))
}

/// One SlidableAction whose arguments are written at `ind`: its label, colour and icon; onPressed runs its On Tap
/// actions, or prints its name.
fn action_code(g: &mut Gen, a: &Node, ind: usize) -> Call {
    let ap = &a.props;
    let c = Call::new("SlidableAction")
        .arg("label", g.bound_text(ap, "text", &ap.text))
        .arg("backgroundColor", g.bound_color(ap, "color", &ap.color))
        .arg_if(!ap.icon.is_empty(), "icon", || icon(&ap.icon));
    let acts: Vec<Action> = a.flows.iter().filter(|f| f.trigger == Trigger::OnTap).flat_map(|f| f.actions.clone()).collect();
    if acts.is_empty() {
        return c.arg("onPressed", format!("(_) {{ print('{} pressed ...'); }}", esc(&a.display_name())));
    }
    c.arg_block(g.block(ind, |g, at| {
        g.line(at, "onPressed: (_) async {");
        g.actions(at + 1, &acts);
        g.line(at, "},");
    }))
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schemas_tell_every_prop() {
        let schema = crate::widgets::schema(Kind::SlidableListTile).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["title"]["bindable"], json!("text"));
        assert_eq!(props["titleThemeStyle"]["default"], json!("Title Large"));
        assert_eq!(props["subtitleThemeStyle"]["default"], json!("Label Medium"));
        assert_eq!(props["trailingIcon"]["default"], json!(""));
        assert_eq!(props["tileColor"]["default"], json!("Secondary Background"));
        assert_eq!(props["borderRadius"]["bindable"], json!("radius"));
        let schema = crate::widgets::schema(Kind::SlidableActionWidget).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::ACTION.props.len());
        assert_eq!((props["actionLabel"]["default"].clone(), props["actionLabel"]["bindable"].clone()), (json!("Delete"), json!("text")));
        assert_eq!(props["backgroundColor"]["default"], json!("Error"));
        assert_eq!(props["icon"]["default"], json!("delete_outline_rounded"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Slidable");
        let tile = Node::new(Kind::SlidableListTile);
        let (id, action) = (tile.id, tile.children[0].id);
        p.pages[0].root.children.push(tile);
        let set = json!({ "title": "Inbox", "titleThemeStyle": "Headline Small", "subtitle": "", "trailingIcon": "arrow_forward_ios", "tileColor": "#123456", "borderRadius": 12 });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let set = json!({ "actionLabel": "Archive", "backgroundColor": "Primary", "icon": "" });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: action, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.style.as_str(), n.props.radius, n.children[0].props.text.as_str()), ("Headline Small", 12.0, "Archive"));
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let expected = "            Slidable(\n              endActionPane: ActionPane(\n                motion: const ScrollMotion(),\n                extentRatio: 0.25,\n                children: [\n                  SlidableAction(\n                    label: 'Archive',\n                    backgroundColor: FlutterFlowTheme.of(context).primary,\n                    onPressed: (_) { print('SlidableActionWidget pressed ...'); },\n                  ),\n                ],\n              ),\n              child: Material(\n                color: Colors.transparent,\n                child: ListTile(\n                  title: Text('Inbox', style: FlutterFlowTheme.of(context).headlineSmall),\n                  trailing: Icon(Icons.arrow_forward_ios),\n                  tileColor: Color(0xFF123456),\n                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),\n                ),\n              ),\n            ),\n";
        assert!(code.contains(expected), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((view["props"]["titleThemeStyle"].clone(), view["props"]["tileColor"].clone()), (json!("Headline Small"), json!("#123456")));
        assert_eq!(view["children"][0]["props"]["actionLabel"], json!("Archive"));
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: action, props: json!({ "backgroundColor": 3 }) }).is_err());
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "borderRadius": "big" }) }).is_err());
    }

    /// ActionPane asserts 0 < extentRatio <= 1: five actions take the whole width, not 1.25.
    #[test]
    fn many_actions_take_at_most_the_whole_tile() {
        let mut p = Project::blank("Slidable");
        let mut tile = Node::new(Kind::SlidableListTile);
        tile.children = (0..5).map(|_| Node::new(Kind::SlidableActionWidget)).collect();
        p.pages[0].root.children.push(tile);
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("extentRatio: 1,\n"), "{code}");
    }

    /// The panel's Color ⚙ is the tile colour's ("fill", which the export reads) and Border Radius has its row and ⚙.
    #[test]
    fn the_panel_binds_the_tile_colour_and_shows_the_radius() {
        use crate::app::{FlowApp, LeftTab, RightTab};
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        let mut project = Project::blank("Panels");
        let tile = Node::new(Kind::SlidableListTile);
        let id = tile.id;
        project.pages[0].root.children.push(tile);
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(id);
        app.right = RightTab::Properties;
        for _ in 0..4 { crate::audit::ui_test::frame(&ctx, &mut app, [1500.0, 9000.0], vec![]); }
        assert!(ctx.read_response(crate::bindings::button_id(id, "fill")).is_some());
        assert!(ctx.read_response(crate::bindings::button_id(id, "color")).is_none());
        assert!(ctx.read_response(crate::bindings::button_id(id, "radius")).is_some());
    }
}
