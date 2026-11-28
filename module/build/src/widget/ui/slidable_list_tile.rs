pub(crate) use crate::widget::slidable_list_tile::*;
use crate::export::codegen::Gen;
use crate::core::model::{Kind, Node};
use crate::editor::property::{color_field, row, section};
use egui::{RichText, Ui};
use super::list_tile;
use super::panel::{Editor, PanelCtx, Row, Section};
use crate::editor::tone::ff;
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::SlidableListTile, panel: &list_tile::PANEL, sections: &list_tile::LIST_TILE_SECTIONS, build: Some(build) };
pub(crate) static ACTION: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::SlidableActionWidget, panel: &[], sections: &ACTION_SECTIONS, build: None };

static ACTION_SECTIONS: [Section; 1] = [Section::Titled("Slidable Action Widget Properties", "text color icon", &[
    Row::Editor(Editor::Custom(|ui, _| { ui.label(RichText::new(t!("build-panel-slidable-list-tile-appearance-properties-for-this-slidable-action-widget")).color(color(ui, Role::TextMuted)).size(12.0)); })),
    Row::Editor(Editor::Custom(|ui, ctx| row(ui, &ff("Text"), |ui| { ui.text_edit_singleline(ctx.props.text_mut()); }))),
    Row::Editor(Editor::Custom(|ui, ctx| row(ui, &ff("Color"), |ui| color_field(ui, ("sa-color", ctx.id), ctx.props.color_mut(), ctx.theme, false)))),
    Row::Editor(Editor::Custom(action_icon)),
])];
fn action_icon(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, p) = (ctx.id, &mut *ctx.props);
    row(ui, &ff("Icon"), |ui| {
        let mut has = !p.icon().is_empty();
        if ui.checkbox(&mut has, "").changed() {
            *p.icon_mut() = if has { "delete_outline_rounded".into() } else { String::new() };
        }
        if has {
            crate::editor::left::icon_combo(ui, &format!("sa-icon{id}"), p.icon_mut());
        }
    });
}
pub fn slidable_properties(ui: &mut Ui, q: &str, n: &mut Node) {
    let q = q.to_string();
    let mut slidable = n.kind == Kind::SlidableListTile;
    let mut add = false;
    let id = n.id;
    let terms = "slidable action add open";
    section(ui, &q, &ff("Slidable Properties"), terms, |ui| {
        use super::ff_rows::{self as fr, Form};
        let mut f = Form::begin(ui);
        let cap = f.switch();
        fr::label(ui, f.x, cap, &ff("Slidable"), color(ui, Role::FormTextMuted));
        fr::switch(ui, egui::Id::new(("slidable-switch", id)), f.x + f.w, cap + 4.5, &mut slidable).on_hover_text(&t!("build-panel-slidable-list-tile-toggle-whether-this-listtile-is-slidable-and"));
        f.space(1.0);
        if slidable {
            let open_id = egui::Id::new(("slidable-open", id));
            let open = ui.ctx().data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
            let top = cap + 28.0;
            let button = |ui: &mut Ui, x: f32, text: &str, key: &str| -> bool {
                let r = egui::Rect::from_min_size(egui::pos2(x, top), egui::vec2(fr::HALF, 36.0));
                let resp = ui.interact(r, egui::Id::new(("slidable-button", id, key)), egui::Sense::click());
                ui.painter().rect_filled(r, 8, if resp.hovered() { color(ui, Role::FormAccentHover) } else { color(ui, Role::Accent) });
                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, text, fullapp_ui::control::semibold(13.0), color(ui, Role::AccentText));
                resp.clicked()
            };
            let toggle = if open { ff("Close Slidable") } else { ff("Open Slidable") };
            let (open_salt, add_salt) = ("open", "add");
            if button(ui, f.x, &toggle, open_salt) { ui.ctx().data_mut(|d| d.insert_temp(open_id, !open)); }
            add = button(ui, f.right_x(), &ff("Add Action"), add_salt);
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
pub fn action_panel(editor: &mut crate::editor::Editor, ui: &mut Ui) {
    let theme = editor.project.theme.clone();
    let q = editor.prop_query.clone();
    let Some(mut n_part) = editor.selected_node_mut() else { return };
    let n = &mut *n_part;
    let mut bindings = n.props.bindings.clone();
    let mut ctx = PanelCtx { kind: Kind::SlidableActionWidget, id: n.id, props: &mut n.props, theme: &theme, bindings: &mut bindings, choices: &[], assets: &[], custom_icons: &[],
        spacing_tokens: &[], children: &n.children, media_directory: std::path::Path::new(""), imported: None, undone: false,
        testing_key: &mut n.inspector.testing_key, query: &q, components: &[], paginated: false, index_host: None, name: "", columns: None, select_parent: false, vars: &[],
        custom_code: &[], component_definitions: &[], component_arguments: &mut n.inspector.component_arguments, open_custom: None, open_flow: None, flows: &[] };
    super::panel::draw(ui, ACTION.panel, &mut ctx);
    super::panel::draw_sections(ui, &q, ACTION.sections, &mut ctx);
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::forms::Dart;
    use crate::render::layout::prim::{slidable::SlidableSpec, Prim};
    let mut g = Gen::new(cx.project);
    let d = Dart::parse(&code(&mut g, n, 0).flat()).unwrap_or_default();
    let tile = list_tile::tile_build(cx, n, &d.child().unwrap_or_default(), "ListTile", None);
    let actions: Vec<&Node> = n.children.iter().filter(|c| c.kind == Kind::SlidableActionWidget).collect();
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
    let b = crate::render::layout::compose::multi(&mut cx.tree, Prim::Slidable(spec), &kids, "Slidable");
    cx.tree.node_mut(b).paint = crate::render::layout::tree::Paint::Clip { radius: None, oval: false };
    b
}
fn action_pane(cx: &mut crate::render::layout::BuildCx, n: &Node, actions: &[&Node]) -> crate::render::layout::BoxId {
    use crate::render::layout::compose;
    use crate::render::layout::prim::flex::{FlexSpec, MainAxisAlignment, MainAxisSize};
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
            let mut span = crate::render::layout::style::dart_span(cx, "", label, crate::render::layout::style::LABEL_LARGE);
            span.font_family = "Roboto".into();
            span.font_size = 14.0;
            span.font_weight = 500;
            span.letter_spacing = Some(0.1);
            span.height = Some(1.43);
            span.color = Some(fg);
            column.push(crate::render::layout::forms::text(cx, span, crate::render::layout::text::TextAlign::Start, Some(1), true, crate::render::layout::prim::TextOverflow::Ellipsis));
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
#[cfg(test)]
mod tests {
    use crate::core::model::{ColorRef, Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schemas_tell_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::SlidableListTile).unwrap();
        let props = schema["props"].as_object().unwrap();
        let names = |s: &crate::widget::WidgetSpec| s.props.iter().map(|p| p.name).collect::<Vec<_>>();
        assert_eq!(names(&crate::widget::slidable_list_tile::SPEC), names(&crate::widget::list_tile::SPEC));
        assert_eq!(props.len(), crate::widget::slidable_list_tile::SPEC.props.len());
        assert_eq!(props["title"]["bindable"], json!("text"));
        assert_eq!(props["titleStyle"]["default"]["themeStyle"], json!("Title Large"));
        assert_eq!(props["subtitleStyle"]["default"]["themeStyle"], json!("Label Medium"));
        assert_eq!(props["trailingIcon"]["default"], json!(""));
        assert_eq!(props["tileColor"]["default"], json!("Secondary Background"));
        assert_eq!(props["borderRadius"]["bindable"], json!("radius"));
        assert_eq!(props["dense"]["default"], json!(false));
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::SlidableActionWidget).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), crate::widget::slidable_list_tile::ACTION.props.len());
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
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let set = json!({ "actionLabel": "Archive", "backgroundColor": "Primary", "icon": "" });
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: action, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.list_tile().title.style.as_str(), n.props.radius(), n.children[0].props.text().as_str()), ("Headline Small", 12.0, "Archive"));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = "            Slidable(\n              endActionPane: ActionPane(\n                motion: const ScrollMotion(),\n                extentRatio: 0.25,\n                children: [\n                  SlidableAction(\n                    label: 'Archive',\n                    backgroundColor: context.appColors.primary,\n                    onPressed: (_) { debugPrint('SlidableActionWidget pressed ...'); },\n                  ),\n                ],\n              ),\n              child: Material(\n                color: Colors.transparent,\n                child: ListTile(\n                  title: Text('Inbox', style: context.appTextStyles.headlineSmall.override(color: context.appColors.primaryText)),\n                  leading: Icon(Icons.home),\n                  trailing: Icon(Icons.arrow_forward_ios, color: context.appColors.secondaryText, size: 24.0),\n                  tileColor: Color(0xFF123456),\n                  dense: true,\n                  contentPadding: EdgeInsetsDirectional.fromSTEB(8.0, 0.0, 8.0, 0.0),\n                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),\n                ),\n              ),\n            ),\n";
        assert!(code.contains(expected), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((view["props"]["titleStyle"]["themeStyle"].clone(), view["props"]["tileColor"].clone()), (json!("Headline Small"), json!("#123456")));
        assert_eq!(view["children"][0]["props"]["actionLabel"], json!("Archive"));
        assert!(crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: action, props: json!({ "backgroundColor": 3 }) }).is_err());
        assert!(crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "borderRadius": "big" }) }).is_err());
        assert!(crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "titleThemeStyle": "Title Small" }) }).is_err());
    }

    #[test]
    fn many_actions_take_at_most_the_whole_tile() {
        let mut p = Project::blank("Slidable");
        let mut tile = Node::new(Kind::SlidableListTile);
        tile.children = (0..5).map(|_| Node::new(Kind::SlidableActionWidget)).collect();
        p.pages[0].root.children.push(tile);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("extentRatio: 1,\n"), "{code}");
    }

    #[test]
    fn the_panel_is_the_list_tiles() {
        use crate::studio::{FlowApp, LeftTab, RightTab};
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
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
            let out = crate::gate::audit::ui_test::frame(&ctx, &mut app, [1500.0, 9000.0], vec![]);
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
        assert!(ctx.read_response(crate::core::bindings::button_id(id, "fill")).is_some());
        assert_eq!(*app.project.pages[0].root.find(id).unwrap(), before);
    }

    #[test]
    fn old_slidable_tiles_open_as_list_tiles_showing_the_same() {
        use crate::core::model::{project_from_json, project_to_json, TextLook, PROJECT_FORMAT};
        let text = std::fs::read_to_string(crate::repo::root().join("golden/format2/slidable_tiles.json")).unwrap();
        assert!(text.contains("\"format_version\": 2"));
        let mut p = project_from_json(&text).unwrap();
        let tile = |p: &Project, id: u64| p.pages[0].root.find(id).cloned().or_else(|| p.components[0].root.find(id).cloned()).unwrap();
        let new = Node::new(Kind::SlidableListTile).props;
        let looks = |n: &Node| (n.props.list_tile().title.clone(), n.props.list_tile().subtitle.clone());
        let mut plain = tile(&p, 5100);
        plain.id = 0;
        plain.children[0].id = 0;
        let mut fresh = Node::new(Kind::SlidableListTile);
        fresh.id = 0;
        *fresh.props.radius_mut() = 0.0;
        fresh.children[0].id = 0;
        assert_eq!(plain, fresh);
        let styled = tile(&p, 5102);
        assert_eq!(looks(&styled), (TextLook::new("Headline Small", "Primary Text"), TextLook::new("Body Small", "Secondary Text")));
        assert_eq!((styled.props.text().as_str(), styled.props.label().as_str(), styled.props.icon().as_str(), styled.props.radius()), ("Inbox", "Two new", "arrow_forward_ios", 12.0));
        assert_eq!((styled.props.fill().clone(), styled.children.len(), styled.props.style().as_str(), styled.props.subtitle_style().as_str()),
            (ColorRef::Custom([0x12, 0x34, 0x56, 0xFF]), 2, "Title Large", "Label Medium"));
        let bound = tile(&p, 5105);
        assert_eq!(bound.props.bindings.keys().map(String::as_str).collect::<Vec<_>>(), ["fill", "label", "radius", "text"]);
        let made = tile(&p, 5107);
        assert_eq!(looks(&made), (TextLook::new("Body Medium", "Primary Text"), new.list_tile().subtitle.clone()));
        assert_eq!((made.props.icon().as_str(), made.props.radius(), made.props.color().clone()), ("arrow_forward_ios_rounded", 8.0, ColorRef::None));
        let hidden = tile(&p, 5110);
        assert_eq!(looks(&hidden), (TextLook::new("Body Medium", "Primary Text"), new.list_tile().subtitle.clone()));
        assert_eq!((hidden.props.list_tile().dense, hidden.props.list_tile().content_padding, hidden.props.list_tile().radius), (false, None, None));
        assert_eq!((hidden.props.spec.get("leading_icon"), hidden.props.icon_size(), hidden.props.color().clone()), (None, 24.0, ColorRef::None));
        assert!(hidden.props.bindings.is_empty(), "{:?}", hidden.props.bindings);
        let legacy = tile(&p, 5112);
        assert_eq!((legacy.props.icon().as_str(), legacy.props.color().clone(), legacy.children.len()), ("archive", ColorRef::theme("Primary"), 0));
        let list_tile = tile(&p, 5113);
        assert_eq!((list_tile.kind, list_tile.props.list_tile().title.size, list_tile.props.spec.get("leading_icon").map(String::as_str)), (Kind::ListTile, 18.0, Some("home")));
        assert_eq!(looks(&tile(&p, 5114)), (TextLook::new("Title Medium", "Primary Text"), TextLook::new("Label Small", "Secondary Text")));
        let saved = project_to_json(&p);
        assert!(saved.contains(&format!("\"format_version\": {PROJECT_FORMAT}")));
        let back = project_from_json(&saved).unwrap();
        assert!(back == p);
        assert_eq!(project_to_json(&back), saved);
        super::upgrade_slidable_tiles(&mut p);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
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

    #[test]
    fn a_format_1_slidable_tile_converts_the_same() {
        use crate::core::model::{project_from_json, project_from_value, TextLook};
        let two = project_from_json(&std::fs::read_to_string(crate::repo::root().join("golden/format2/slidable_tiles.json")).unwrap()).unwrap();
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
