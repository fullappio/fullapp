//! SlidableListTile and its SlidableActionWidget children in the widget registry (PLAN_MIGRATION.md, phase 4, family
//! 4): a ListTile in a Slidable (flutter_slidable) whose end action pane holds one SlidableAction per child
//! (ListTileCodeGen.internalGenerateCode 0x45ab84 with Slidable on, SlidableActionWidgetCodeGen 0x474864). As in the
//! original, where FFSlidableListTileClass (0xee7280) is a ListTile proto with Slidable on, the tile is the ListTile:
//! the same props, panel and code (crate::widgets::list_tile), and only its actions are its own. An action has no
//! code of its own outside its tile.
//!
//! "Slidable Properties" (FFListTileClass.internalPropertyEditors 0xd60b04), after Value Key on a ListTile and on a
//! SlidableListTile, turns one into the other (keeping every prop) and adds actions: it needs the node (its kind and
//! children), `slidable_properties`, called by right.rs. The action is a child kind: its panel replaces the whole
//! properties panel (`action_panel`).
//!
//! Until project format 3 the tile had props of its own (theme styles for its title and subtitle, a bare trailing
//! icon): crate::model::formats::slidable_list_tile_to_format_3 converts the tiles of older files.

use super::panel::{Editor, PanelCtx, Row, Section};
use super::{color_from, color_value, from, list_tile, PropSpec, PropType, WidgetSpec};
use crate::app::{FlowApp, ACCENT, MUTED};
use crate::codegen::{esc, icon, Gen};
use crate::dart::Call;
use crate::model::{Action, ColorRef, Kind, Node, TextLook, Trigger};
use crate::right::{color_field, row, section, switch_line};
use egui::{Color32, RichText, Ui};
use serde_json::{json, Value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::SlidableListTile,
    label: "SlidableListTile",
    new: new_slidable_list_tile_props,
    children: new_slidable_list_tile_children,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &["flutter_slidable"],
    stored: &["icon", "color"],
    description: "A ListTile in a Slidable (flutter_slidable), with the ListTile's props: sliding it reveals its SlidableActionWidget children (at least one; \"Add Action\" in its panel adds one), each a label, a colour, an icon and On Tap actions.",
    props: &list_tile::PROPS,
    rules: super::no_rules,
    panel: &list_tile::PANEL,
    sections: &list_tile::LIST_TILE_SECTIONS,
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e932}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_slidable_list_tile_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // FFSlidableListTileClass.defaultProto (0xee7280): a ListTile titled "Title" (Title
    // Large) and "Subtitle" (Label Medium: the looks of the `list_tile` group) on Secondary
    // Background, with one action. `style` and `subtitle_style` are no longer read (project
    // format 3) but stay as they were: saved files rely on this template (golden/templates/).
    p.width_mode = SizeMode::Fill;
    *p.text_mut() = "Title".into();
    *p.style_mut() = "Title Large".into();
    *p.label_mut() = "Subtitle".into();
    *p.subtitle_style_mut() = "Label Medium".into();
    *p.icon_mut() = String::new();
    *p.fill_mut() = ColorRef::theme("Secondary Background");
    *p.color_mut() = ColorRef::None;
    // Border Radius 8.0 (31-slidablelisttile/03-panneau-defile; 0 until format 8).
    *p.radius_mut() = 8.0;
}

fn new_slidable_list_tile_children() -> Vec<crate::model::Node> {
    #[allow(unused_imports)]
    use crate::model::*;
    // createDefaultSlidableActionWidget (0xd62af0).
    vec![Node::new(Kind::SlidableActionWidget)]
}

pub static ACTION: WidgetSpec = WidgetSpec {
    kind: Kind::SlidableActionWidget,
    label: "SlidableActionWidget",
    new: new_slidable_action_widget_props,
    children: Vec::new,
    dropped: |_| {},
    code: |_, _, _| super::Code::Written,
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "One action of a SlidableListTile (only as its child): a label, a background colour and an icon; its On Tap actions run when it is pressed.",
    props: &ACTION_PROPS,
    rules: super::no_rules,
    panel: &[],
    sections: &ACTION_SECTIONS,
    build: None,
    icon: super::WidgetIcon::new("material", '\u{e385}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_slidable_action_widget_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // FFSlidableActionWidgetClass.defaultProto (0xeeaea8): "Delete", Error, Material 0xf696.
    *p.text_mut() = "Delete".into();
    *p.color_mut() = ColorRef::theme("Error");
    *p.icon_mut() = "delete_outline_rounded".into();
}

// Not `label` (Flutter's name): the stored `label` is another field (a subtitle, a URL…).
static ACTION_PROPS: [PropSpec; 3] = [
    PropSpec { name: "actionLabel", label: "Text", ty: PropType::Text, optional: false, help: "the action's label (Flutter's label)", binding: Some("text"), fields: &["text"],
        get: |p| json!(p.text()), set: |p, v| { *p.text_mut() = from("actionLabel", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "backgroundColor", label: "Color", ty: PropType::Color, optional: true, help: "the action's background", binding: Some("color"), fields: &["color"],
        get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("backgroundColor", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "icon", label: "Icon", ty: PropType::Text, optional: false, help: "the icon's name; empty for none", binding: None, fields: &["icon"],
        get: |p| json!(p.icon()), set: |p, v| { *p.icon_mut() = from("icon", v)?; Ok(()) }, ff: None, dart: None },
];

/// FFSlidableActionWidgetClass.internalPropertyEditors (0xe18a8c): Text, Color and Icon, without ⚙ (the variables
/// the action may have, from an import or the agent, are exported as they are).
static ACTION_SECTIONS: [Section; 1] = [Section::Titled("Slidable Action Widget Properties", "text color icon", &[
    Row::Editor(Editor::Custom(|ui, _| { ui.label(RichText::new("Appearance properties for this Slidable Action Widget.").color(MUTED).size(12.0)); })),
    Row::Editor(Editor::Custom(|ui, ctx| row(ui, "Text", |ui| { ui.text_edit_singleline(ctx.props.text_mut()); }))),
    Row::Editor(Editor::Custom(|ui, ctx| row(ui, "Color", |ui| color_field(ui, ("sa-color", ctx.id), ctx.props.color_mut(), ctx.theme, false)))),
    Row::Editor(Editor::Custom(action_icon)),
])];

/// A checkbox (delete_outline_rounded when ticked), then the icon.
fn action_icon(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, p) = (ctx.id, &mut *ctx.props);
    row(ui, "Icon", |ui| {
        let mut has = !p.icon().is_empty();
        if ui.checkbox(&mut has, "").changed() {
            *p.icon_mut() = if has { "delete_outline_rounded".into() } else { String::new() };
        }
        if has {
            crate::left::icon_combo(ui, &format!("sa-icon{id}"), p.icon_mut());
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
    // 30-listtile/03, 10-slidable-on: the switch row; on, « Open Slidable » (« Close Slidable » while open) and « Add
    // Action », two halves 36 high 28 under the switch's capitals, the rule 10 under them.
    section(ui, &q, "Slidable Properties", "slidable action add open", |ui| {
        use super::ff_rows::{self as fr, Form};
        let mut f = Form::begin(ui);
        let cap = f.switch();
        fr::label(ui, f.x, cap, "Slidable", fr::MUTED);
        fr::switch(ui, egui::Id::new(("slidable-switch", id)), f.x + f.w, cap + 4.5, &mut slidable).on_hover_text("Toggle whether this ListTile is slidable and add slidable actions.");
        f.space(1.0);
        if slidable {
            let open_id = egui::Id::new(("slidable-open", id));
            let open = ui.ctx().data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
            let top = cap + 28.0;
            let button = |ui: &mut Ui, x: f32, text: &str, key: &str| -> bool {
                let r = egui::Rect::from_min_size(egui::pos2(x, top), egui::vec2(fr::HALF, 36.0));
                let resp = ui.interact(r, egui::Id::new(("slidable-button", id, key)), egui::Sense::click());
                ui.painter().rect_filled(r, 8, if resp.hovered() { crate::setup_kit::ACCENT_HOVER } else { ACCENT });
                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, text, crate::setup_kit::semibold(13.0), Color32::WHITE);
                resp.clicked()
            };
            if button(ui, f.x, if open { "Close Slidable" } else { "Open Slidable" }, "open") { ui.ctx().data_mut(|d| d.insert_temp(open_id, !open)); }
            add = button(ui, f.right_x(), "Add Action", "add");
            f.end = top + 36.0;
            f.space(1.0);
        }
        f.finish(ui);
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
    let Some(mut n_part) = app.selected_node_mut() else { return };
    let n = &mut *n_part;
    let mut bindings = n.props.bindings.clone();
    let mut ctx = PanelCtx { kind: Kind::SlidableActionWidget, id: n.id, props: &mut n.props, theme: &theme, bindings: &mut bindings, choices: &[], assets: &[], custom_icons: &[],
        spacing_tokens: &[], fields: &mut n.inspector.widget_fields, children: &n.children, media_directory: std::path::Path::new(""), imported: None, undone: false,
        testing_key: &mut n.inspector.testing_key, query: &q, components: &[], paginated: false, index_host: None, name: "", columns: None, select_parent: false, vars: &[],
        custom_code: &[], component_definitions: &[], component_arguments: &mut n.inspector.component_arguments, open_custom: None, open_flow: None, flows: &[] };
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
/// asserts 0 < extentRatio <= 1), and the ListTile's own code (list_tile::tile_call).
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let actions: Vec<&Node> = n.children.iter().filter(|c| c.kind == Kind::SlidableActionWidget).collect();
    let calls: Vec<Call> = actions.iter().map(|a| action_code(g, a, ind + 4)).collect();
    let pane = Call::new("ActionPane")
        .arg("motion", "const ScrollMotion()")
        .arg("extentRatio", format!("{}", (actions.len().max(1) as f64 * 0.25).min(1.0)))
        .arg_list("children", calls);
    let tile = list_tile::tile_call(g, n);
    Call::new("Slidable")
        .arg_call("endActionPane", pane)
        .arg_call("child", Call::new("Material").arg("color", "Colors.transparent").arg_call("child", tile))
}

/// `code()` lowered (conception § 3.5, step 6): the `Slidable` (closed: its child, the actions are not laid out)
/// around the ListTile in its transparent Material (`list_tile::tile_build`).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::forms::Dart;
    use crate::layout::prim::{slidable::SlidableSpec, Prim};
    let mut g = Gen::new(cx.project);
    let d = Dart::parse(&code(&mut g, n, 0).flat()).unwrap_or_default();
    let tile = list_tile::tile_build(cx, n, &d.child().unwrap_or_default(), "ListTile", None);
    let actions: Vec<&Node> = n.children.iter().filter(|c| c.kind == Kind::SlidableActionWidget).collect();
    // How open it is: in the preview, as tapped or dragged (`RtVal.on`, `num` in dp); in the editor, Open Slidable
    // (round14/slidable) shows it open.
    let (open, drag) = if cx.preview() {
        let v = cx.rt.vals.get(&n.id);
        (if v.and_then(|v| v.on).unwrap_or(false) { 1.0 } else { 0.0 }, v.and_then(|v| v.num).unwrap_or(0.0) as f64)
    } else {
        let open = cx.ctx.data(|d| d.get_temp::<bool>(egui::Id::new(("slidable-open", n.id)))).unwrap_or(false);
        (if open { 1.0 } else { 0.0 }, 0.0)
    };
    let spec = SlidableSpec { ratio: (actions.len().max(1) as f64 * 0.25).min(1.0), open, drag };
    let mut kids = vec![tile];
    if !actions.is_empty() && spec.offset(1.0) > 0.0 {
        kids.push(action_pane(cx, n, &actions));
    }
    let b = crate::layout::compose::multi(&mut cx.tree, Prim::Slidable(spec), &kids, "Slidable");
    cx.tree.node_mut(b).paint = crate::layout::tree::Paint::Clip { radius: None, oval: false };
    b
}

/// The open `ActionPane`: a `Row` of its `SlidableAction`s, each `Expanded(SizedBox.expand(OutlinedButton(…)))`
/// in its background colour, the button's child `Column(min, [Icon, SizedBox(4), Text(label)])` centred, in the
/// foreground `ThemeData.estimateBrightnessForColor` picks (black on a light colour, white otherwise), the icon at
/// the button's 18 and the label in `labelLarge`. Each action's box is a part of the tile (the preview's taps).
fn action_pane(cx: &mut crate::layout::BuildCx, n: &Node, actions: &[&Node]) -> crate::layout::BoxId {
    use crate::layout::compose;
    use crate::layout::prim::flex::{FlexSpec, MainAxisAlignment, MainAxisSize};
    let mut cells = Vec::new();
    for a in actions {
        let bg = cx.color(a.props.color());
        let luminance = {
            let lin = |c: u32| {
                let v = c as f64 / 255.0;
                if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * lin((bg >> 16) & 0xFF) + 0.7152 * lin((bg >> 8) & 0xFF) + 0.0722 * lin(bg & 0xFF)
        };
        let fg = if (luminance + 0.05) * (luminance + 0.05) > 0.15 { 0xFF00_0000 } else { 0xFFFF_FFFF };
        let mut column = Vec::new();
        if !a.props.icon().is_empty() {
            column.push(super::icon::icon_box(cx, a.props.icon(), 18.0, fg));
        }
        let label = crate::render::resolve_text(cx.project, cx.rt, a.props.text());
        if !label.is_empty() {
            if !column.is_empty() {
                column.push(compose::sized_box(&mut cx.tree, None, Some(4.0), None));
            }
            let mut span = crate::layout::style::dart_span(cx, "", label, crate::layout::style::LABEL_LARGE);
            span.font_family = "Roboto".into();
            span.font_size = 14.0;
            span.font_weight = 500;
            span.letter_spacing = Some(0.1);
            span.height = Some(1.43);
            span.color = Some(fg);
            column.push(crate::layout::forms::text(cx, span, crate::layout::text::TextAlign::Start, Some(1), true, crate::layout::prim::TextOverflow::Ellipsis));
        }
        let column = compose::flex(&mut cx.tree, FlexSpec { main_axis_size: MainAxisSize::Min, main_axis_alignment: MainAxisAlignment::Center, ..FlexSpec::column() }, &column);
        let centred = compose::center(&mut cx.tree, Some(column));
        let button = compose::colored_box(&mut cx.tree, bg, Some(centred));
        let cell = compose::sized_box_expand(&mut cx.tree, Some(button));
        cx.part(n.id, cell);
        cells.push(compose::expanded(&mut cx.tree, 1, cell));
    }
    compose::flex(&mut cx.tree, FlexSpec::row(), &cells)
}


/// The format step 2 → 3 (model::upgrade) for one widget as saved (compact in format 2, whole in format 1), in place.

/// One SlidableAction whose arguments are written at `ind`: its label, colour and icon; onPressed runs its On Tap
/// actions, or prints its name.
fn action_code(g: &mut Gen, a: &Node, ind: usize) -> Call {
    let ap = &a.props;
    let c = Call::new("SlidableAction")
        .arg("label", g.bound_text(ap, "text", ap.text()))
        .arg("backgroundColor", g.bound_color(ap, "color", ap.color()))
        .arg_if(!ap.icon().is_empty(), "icon", || icon(ap.icon()));
    let acts: Vec<Action> = a.flows.iter().filter(|f| f.trigger == Trigger::OnTap).flat_map(|f| f.actions.clone()).collect();
    if acts.is_empty() {
        return c.arg("onPressed", format!("(_) {{ debugPrint('{} pressed ...'); }}", esc(&a.display_name())));
    }
    c.arg_block(g.block(ind, |g, at| {
        g.line(at, "onPressed: (_) async {");
        g.actions(at + 1, &acts);
        g.line(at, "},");
    }))
}

#[cfg(test)]
mod tests {
    use crate::model::{ColorRef, Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schemas_tell_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::SlidableListTile).unwrap();
        let props = schema["props"].as_object().unwrap();
        let names = |s: &crate::widgets::WidgetSpec| s.props.iter().map(|p| p.name).collect::<Vec<_>>();
        // The ListTile's props.
        assert_eq!(names(&super::SPEC), names(&crate::widgets::list_tile::SPEC));
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["title"]["bindable"], json!("text"));
        assert_eq!(props["titleStyle"]["default"]["themeStyle"], json!("Title Large"));
        assert_eq!(props["subtitleStyle"]["default"]["themeStyle"], json!("Label Medium"));
        assert_eq!(props["trailingIcon"]["default"], json!(""));
        assert_eq!(props["tileColor"]["default"], json!("Secondary Background"));
        assert_eq!(props["borderRadius"]["bindable"], json!("radius"));
        assert_eq!(props["dense"]["default"], json!(false));
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::SlidableActionWidget).unwrap();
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
        let set = json!({ "title": "Inbox", "titleStyle": { "themeStyle": "Headline Small" }, "subtitle": "", "trailingIcon": "arrow_forward_ios", "tileColor": "#123456",
            "borderRadius": 12, "dense": true, "contentPadding": [8, 0, 8, 0], "leadingIcon": "home" });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let set = json!({ "actionLabel": "Archive", "backgroundColor": "Primary", "icon": "" });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: action, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.list_tile().title.style.as_str(), n.props.radius(), n.children[0].props.text().as_str()), ("Headline Small", 12.0, "Archive"));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = "            Slidable(\n              endActionPane: ActionPane(\n                motion: const ScrollMotion(),\n                extentRatio: 0.25,\n                children: [\n                  SlidableAction(\n                    label: 'Archive',\n                    backgroundColor: context.appColors.primary,\n                    onPressed: (_) { debugPrint('SlidableActionWidget pressed ...'); },\n                  ),\n                ],\n              ),\n              child: Material(\n                color: Colors.transparent,\n                child: ListTile(\n                  title: Text('Inbox', style: context.appTextStyles.headlineSmall.override(color: context.appColors.primaryText)),\n                  leading: Icon(Icons.home),\n                  trailing: Icon(Icons.arrow_forward_ios, color: context.appColors.secondaryText, size: 24.0),\n                  tileColor: Color(0xFF123456),\n                  dense: true,\n                  contentPadding: EdgeInsetsDirectional.fromSTEB(8.0, 0.0, 8.0, 0.0),\n                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),\n                ),\n              ),\n            ),\n";
        assert!(code.contains(expected), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((view["props"]["titleStyle"]["themeStyle"].clone(), view["props"]["tileColor"].clone()), (json!("Headline Small"), json!("#123456")));
        assert_eq!(view["children"][0]["props"]["actionLabel"], json!("Archive"));
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: action, props: json!({ "backgroundColor": 3 }) }).is_err());
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "borderRadius": "big" }) }).is_err());
        // The props of format 2 are gone.
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "titleThemeStyle": "Title Small" }) }).is_err());
    }

    /// ActionPane asserts 0 < extentRatio <= 1: five actions take the whole width, not 1.25.
    #[test]
    fn many_actions_take_at_most_the_whole_tile() {
        let mut p = Project::blank("Slidable");
        let mut tile = Node::new(Kind::SlidableListTile);
        tile.children = (0..5).map(|_| Node::new(Kind::SlidableActionWidget)).collect();
        p.pages[0].root.children.push(tile);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("extentRatio: 1,\n"), "{code}");
    }

    /// The tile shows the ListTile's panel: its Style Properties (Color ⚙ on "fill", the one the export reads), the
    /// Title and Subtitle sections, the icons; drawing it changes nothing.
    #[test]
    fn the_panel_is_the_list_tiles() {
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
        let before = app.project.pages[0].root.find(id).unwrap().clone();
        let mut texts = vec![];
        for _ in 0..4 {
            let out = crate::audit::ui_test::frame(&ctx, &mut app, [1500.0, 9000.0], vec![]);
            fn collect(s: &egui::Shape, out: &mut Vec<String>) {
                match s {
                    egui::Shape::Text(t) => out.push(t.galley.job.text.clone()),
                    egui::Shape::Vec(v) => v.iter().for_each(|s| collect(s, out)),
                    _ => {}
                }
            }
            texts.clear();
            out.shapes.iter().for_each(|s| collect(&s.shape, &mut texts));
        }
        for label in ["Slidable Properties", "Style Properties", "Content", "Padding", "Dense", "Title", "Subtitle", "Leading Icon Properties", "Trailing Icon Properties", "Add Action"] {
            assert!(texts.iter().any(|t| t == label), "no {label:?}");
        }
        assert!(!texts.iter().any(|t| t.contains("First use of widget ID")));
        assert!(ctx.read_response(crate::bindings::button_id(id, "fill")).is_some());
        assert_eq!(*app.project.pages[0].root.find(id).unwrap(), before);
    }

    /// golden/format2/slidable_tiles.json, saved in format 2 by the build before format 3: a new tile; one with its
    /// title, subtitle, theme styles, trailing icon, colour and radius and a second action; one with its title,
    /// subtitle, colour and radius from variables (and the "color" ⚙ the old panel stored for Color, never exported);
    /// a ListTile made slidable; one with ListTile settings the old tile neither showed nor exported (title and
    /// subtitle looks, Dense, Content Padding, corners, leading icon, trailing icon size and colour, their variables);
    /// one saved with its action built in (no child); a ListTile; a tile in a component. Each opens as the ListTile
    /// showing what it showed.
    #[test]
    fn old_slidable_tiles_open_as_list_tiles_showing_the_same() {
        use crate::model::{project_from_json, project_to_json, TextLook, PROJECT_FORMAT};
        let text = std::fs::read_to_string("golden/format2/slidable_tiles.json").unwrap();
        assert!(text.contains("\"format_version\": 2"));
        let mut p = project_from_json(&text).unwrap();
        let tile = |p: &Project, id: u64| p.pages[0].root.find(id).cloned().or_else(|| p.components[0].root.find(id).cloned()).unwrap();
        let new = Node::new(Kind::SlidableListTile).props;
        let looks = |n: &Node| (n.props.list_tile().title.clone(), n.props.list_tile().subtitle.clone());
        // A new tile is a new tile.
        let mut plain = tile(&p, 5100);
        plain.id = 0;
        plain.children[0].id = 0;
        let mut fresh = Node::new(Kind::SlidableListTile);
        fresh.id = 0;
        // Its Border Radius is format 7's, 0 (storage::format_7_defaults); a new tile's is 8.
        *fresh.props.radius_mut() = 0.0;
        fresh.children[0].id = 0;
        assert_eq!(plain, fresh);
        // The theme styles are the looks', with a new tile's colours; the rest as it was.
        let styled = tile(&p, 5102);
        assert_eq!(looks(&styled), (TextLook::new("Headline Small", "Primary Text"), TextLook::new("Body Small", "Secondary Text")));
        assert_eq!((styled.props.text().as_str(), styled.props.label().as_str(), styled.props.icon().as_str(), styled.props.radius()), ("Inbox", "Two new", "arrow_forward_ios", 12.0));
        assert_eq!((styled.props.fill().clone(), styled.children.len(), styled.props.style().as_str(), styled.props.subtitle_style().as_str()),
            (ColorRef::Custom([0x12, 0x34, 0x56, 0xFF]), 2, "Title Large", "Label Medium"));
        // Exported variables stay; the "color" ⚙ (now Icon Color's) goes.
        let bound = tile(&p, 5105);
        assert_eq!(bound.props.bindings.keys().map(String::as_str).collect::<Vec<_>>(), ["fill", "label", "radius", "text"]);
        // A ListTile made slidable keeps the Body Medium title it was exported with.
        let made = tile(&p, 5107);
        assert_eq!(looks(&made), (TextLook::new("Body Medium", "Primary Text"), new.list_tile().subtitle.clone()));
        assert_eq!((made.props.icon().as_str(), made.props.radius(), made.props.color().clone()), ("arrow_forward_ios_rounded", 8.0, ColorRef::None));
        // What it neither showed nor exported is a new tile's.
        let hidden = tile(&p, 5110);
        assert_eq!(looks(&hidden), (TextLook::new("Body Medium", "Primary Text"), new.list_tile().subtitle.clone()));
        assert_eq!((hidden.props.list_tile().dense, hidden.props.list_tile().content_padding, hidden.props.list_tile().radius), (false, None, None));
        assert_eq!((hidden.props.spec.get("leading_icon"), hidden.props.icon_size(), hidden.props.color().clone()), (None, 24.0, ColorRef::None));
        assert!(hidden.props.bindings.is_empty(), "{:?}", hidden.props.bindings);
        // The built-in action's icon and colour stay for slidable_list_tile::upgrade_slidable_tiles.
        let legacy = tile(&p, 5112);
        assert_eq!((legacy.props.icon().as_str(), legacy.props.color().clone(), legacy.children.len()), ("archive", ColorRef::theme("Primary"), 0));
        // A ListTile is left as it was.
        let list_tile = tile(&p, 5113);
        assert_eq!((list_tile.kind, list_tile.props.list_tile().title.size, list_tile.props.spec.get("leading_icon").map(String::as_str)), (Kind::ListTile, 18.0, Some("home")));
        // In a component too.
        assert_eq!(looks(&tile(&p, 5114)), (TextLook::new("Title Medium", "Primary Text"), TextLook::new("Label Small", "Secondary Text")));
        // Saved in format 3 and opened again, the same project; saved again, the same bytes.
        let saved = project_to_json(&p);
        assert!(saved.contains(&format!("\"format_version\": {PROJECT_FORMAT}")));
        let back = project_from_json(&saved).unwrap();
        assert!(back == p);
        assert_eq!(project_to_json(&back), saved);
        // The export shows what the old one did: the theme styles, no leading icon, the hidden settings left out.
        super::upgrade_slidable_tiles(&mut p);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for line in ["title: Text('Inbox', style: context.appTextStyles.headlineSmall.override(color: context.appColors.primaryText)),",
            "subtitle: Text('Two new', style: context.appTextStyles.bodySmall.override(color: context.appColors.secondaryText)),",
            "title: Text('Made slidable', style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText)),",
            "trailing: Icon(Icons.arrow_forward_ios, color: context.appColors.secondaryText, size: 24.0),"] {
            assert!(code.contains(line), "{line}\n{code}");
        }
        assert_eq!(code.matches("leading: ").count(), 1, "only the ListTile's\n{code}");
        assert_eq!(code.matches("dense: true").count(), 0, "{code}");
        assert_eq!(code.matches("fontSize: 18.0").count(), 1, "only the ListTile's\n{code}");
        assert!(!code.contains("BorderRadius.only"), "{code}");
    }

    /// A format-1 file (every widget whole, no format number) converts the same way as a format-2 one.
    #[test]
    fn a_format_1_slidable_tile_converts_the_same() {
        use crate::model::{project_from_json, project_from_value, TextLook};
        let two = project_from_json(&std::fs::read_to_string("golden/format2/slidable_tiles.json").unwrap()).unwrap();
        let mut old = Project::blank("Old");
        let mut tile = Node::new(Kind::ListTile);
        tile.kind = Kind::SlidableListTile;
        tile.children = vec![Node::new(Kind::SlidableActionWidget)];
        *tile.props.style_mut() = "Headline Small".into();
        *tile.props.subtitle_style_mut() = "Body Small".into();
        tile.props.list_tile_mut().dense = true;
        tile.props.spec.insert("leading_icon".into(), "home".into());
        old.pages[0].root.children.push(tile);
        let mut v = serde_json::to_value(&old).unwrap();
        v.as_object_mut().unwrap().remove("format_version");
        let p = project_from_value(v).unwrap();
        let n = &p.pages[0].root.children[0];
        assert_eq!((n.props.list_tile().title.clone(), n.props.list_tile().subtitle.clone()), (TextLook::new("Headline Small", "Primary Text"), TextLook::new("Body Small", "Secondary Text")));
        assert_eq!((n.props.list_tile().dense, n.props.spec.get("leading_icon"), n.props.style().as_str()), (false, None, "Title Large"));
        assert_eq!(two.format_version, p.format_version);
    }
}

/// Projects saved when a Slidable List Tile had one built-in action keep it as a
/// SlidableActionWidget child.
pub fn upgrade_slidable_tiles(project: &mut crate::model::Project) {
    fn visit(n: &mut Node) {
        if n.kind == Kind::SlidableListTile && n.children.is_empty() {
            let mut action = Node::new(Kind::SlidableActionWidget);
            if !n.props.icon().is_empty() {
                *action.props.icon_mut() = std::mem::take(n.props.icon_mut());
            }
            if *n.props.color() != ColorRef::None {
                *action.props.color_mut() = std::mem::replace(n.props.color_mut(), ColorRef::None);
            }
            n.children.push(action);
        }
        for c in &mut n.children {
            visit(c);
        }
    }
    for page in &mut project.pages {
        visit(&mut page.root);
    }
    for comp in &mut project.components {
        visit(&mut comp.root);
    }
}

/// A slid tile settles open past this share of its action pane (estimated: flutter_slidable's
/// default open threshold is half the extent ratio).
pub const OPEN_THRESHOLD: f32 = 0.5;
