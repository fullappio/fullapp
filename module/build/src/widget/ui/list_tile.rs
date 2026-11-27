pub(crate) use crate::widget::list_tile::*;
use crate::studio::TEXT;
use crate::export::codegen::Gen;
use crate::core::model::{ColorRef, Kind, Node, VarType};
use egui::{FontId, Ui, vec2};
use super::panel::{Cell, Editor, PanelCtx, Row, Section};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::ListTile, panel: &PANEL, sections: &LIST_TILE_SECTIONS, build: Some(build) };

pub(crate) const TILE_COLOR_ROW: Row = Row::Columns([Cell::bound("Tile Color", "fill", VarType::Color, Editor::Color("tileColor", "ltc", "")), Cell::none()]);
pub(crate) const PADDING_ROW: Row = Row::Editor(Editor::Custom(content_padding));
pub(crate) const RADIUS_ROW: Row = Row::Editor(Editor::Custom(radius));
pub(crate) const DENSE_ROW: Row = Row::Switch("dense", "Dense", "");
pub(crate) const LEADING_ROW: Row = Row::Editor(Editor::Custom(leading));
pub(crate) static SECTIONS: [Section; 2] = [TITLE_SECTION, SUBTITLE_SECTION];
const TITLE_SECTION: Section = Section::Titled("Title", "text style font", &[Row::Editor(Editor::Custom(title))]);
const SUBTITLE_SECTION: Section = Section::Titled("Subtitle", "text style font", &[Row::Editor(Editor::Custom(subtitle))]);
pub(crate) static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(style_properties))];
pub(crate) static LIST_TILE_SECTIONS: [Section; 4] = [
    Section::Titled("Title", "text style font", &[Row::Editor(Editor::Custom(|ui, ctx| look_section(ui, ctx, true)))]),
    Section::Titled("Subtitle", "text style font", &[Row::Editor(Editor::Custom(|ui, ctx| look_section(ui, ctx, false)))]),
    Section::Untitled("Leading Icon Properties leading icon", &[Row::Editor(Editor::Custom(leading_icon_section))]),
    Section::Untitled("Trailing Icon Properties trailing icon color size", &[Row::Editor(Editor::Custom(trailing_icon_section))]),
];
fn style_properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows::{self as fr, Form};
    let id = ctx.id;
    let mut f = Form::begin(ui);
    let cap = f.line();
    fr::label_var(ui, f.x, cap, "Color", Some(("fill", VarType::Color)), id, ctx.bindings, ctx.choices);
    let cell = f.left(cap + 19.0);
    if !fr::bound_chip(ui, cell, "fill", VarType::Color, ctx.bindings) {
        let mut c = ctx.props.fill().clone();
        if super::fine::color(ui, cell, egui::Id::new(("lt-color", id)), &mut c, ctx.theme, ColorRef::None, true) { *ctx.props.fill_mut() = c; }
    }
    let lt = ctx.props.list_tile_mut();
    let mut pad = lt.content_padding.unwrap_or(DEFAULT_PADDING);
    let before = pad;
    super::button::padding_block_at(ui, &mut f, egui::Id::new(("lt-padding", id)), "Content", &mut pad, ctx.spacing_tokens, 26.0, 50.0);
    if pad != before { ctx.props.list_tile_mut().content_padding = Some(pad); }
    let shown = ctx.props.list_tile().radius.unwrap_or([ctx.props.radius(); 4]);
    if shown.iter().all(|v| *v == shown[0]) { ctx.props.spec.remove("radii"); } else { ctx.props.spec.insert("radii".into(), shown.map(|v| fr::decimal(v as f64)).join(",")); }
    ctx.props.spec.insert("radius".into(), fr::decimal(shown[0] as f64));
    fr::border_radius(ui, ctx, &mut f, "radius", true, true);
    let all = ctx.props.spec.remove("radius").and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
    let corners = fr::corners(ctx.props, Kind::ListTile, "radii-none");
    let radii = ctx.props.spec.remove("radii");
    let next = match radii.as_deref().map(|r| r.split(',').map(|v| v.trim().parse::<f32>().unwrap_or(0.0)).collect::<Vec<_>>()) {
        Some(v) if v.len() == 4 => [v[0], v[1], v[2], v[3]],
        _ => [all; 4],
    };
    let _ = corners;
    if next != shown { ctx.props.list_tile_mut().radius = Some(next); *ctx.props.radius_mut() = next[0]; }
    let cap = f.switch();
    fr::label_var(ui, f.x, cap, "Dense", Some(("dense", VarType::Boolean)), id, ctx.bindings, ctx.choices);
    let mut on = ctx.props.list_tile().dense;
    if fr::switch(ui, egui::Id::new(("lt-dense", id)), f.x + f.w, cap + 4.5, &mut on).changed() { ctx.props.list_tile_mut().dense = on; }
    f.space(1.0);
    f.finish(ui);
}
fn look_section(ui: &mut Ui, ctx: &mut PanelCtx, title: bool) {
    use super::text_rows::{self as tr, Rows};
    use crate::editor::property::text_panel as tp;
    ui.spacing_mut().item_spacing.y = 0.0;
    let id = ctx.id;
    let key: &'static str = if title { "text" } else { "label" };
    let top = ui.cursor().top();
    let (x, w) = (ui.max_rect().left(), ui.available_width());
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(egui::pos2(x, top), vec2(w, 3000.0))));
    let field = egui::Rect::from_min_size(egui::pos2(x, top + 25.0), vec2(w, 32.0));
    let l = tp::label(&child, x, field.top() - 22.0, "Text");
    tp::variable(&mut child, l, "Text", id, key, VarType::String, ctx.bindings, ctx.choices);
    if !tp::bound_chip(&mut child, field, (id, key), ctx.bindings, key) {
        let mut text = if title { ctx.props.text().clone() } else { ctx.props.label().clone() };
        if tp::line(&mut child, field, egui::Id::new(("lt-text", id, key)), &mut text, "Type something...").changed() {
            if title { *ctx.props.text_mut() = text; } else { *ctx.props.label_mut() = text; }
        }
    }
    let keys = crate::editor::property::look_keys(key);
    let look = if title { ctx.props.list_tile().title.clone() } else { ctx.props.list_tile().subtitle.clone() };
    let mut q = tr::look_props(&look);
    let rows = Rows { styling: true, align: true, max_lines: false, shadows: true, overflow: true, color: if title { "Primary Text" } else { "Secondary Text" },
        keys: [Some(keys[0]), Some(keys[1]), Some(keys[2]), Some(keys[3]), None] };
    let bottom = tr::draw(&mut child, x, w, top + 88.0, id, if title { 1 } else { 2 }, &mut q, ctx.theme, ctx.bindings, ctx.choices, rows);
    let mut next = look.clone();
    tr::set_look(&mut next, &q);
    if next.color == ColorRef::None { next.color = look.color.clone(); }
    if next != look { if title { ctx.props.list_tile_mut().title = next; } else { ctx.props.list_tile_mut().subtitle = next; } }
    ui.allocate_exact_size(vec2(w, bottom + 10.0 - top), egui::Sense::hover());
}
fn title_button(ui: &Ui, title: &str) -> egui::Rect {
    let w = ui.painter().layout_no_wrap(title.to_string(), FontId::new(13.5, crate::render::bold_family()), TEXT).size().x;
    let top = ui.cursor().min + vec2(0.0, 6.0);
    egui::Rect::from_min_size(egui::pos2(top.x + w + 2.0, top.y + 2.5), vec2(23.0, 21.0))
}
fn leading_icon_section(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows::{self as fr, Form, FIELD};
    let id = ctx.id;
    if !super::button::icon_head(ui, ctx, "Leading Icon Properties", ("leading_icon", VarType::String)) { crate::editor::property::section_rule(ui); return; }
    let mut f = Form::begin(ui);
    let cap = f.custom(12.0, 21.0 + FIELD, 10.0);
    fr::label(ui, f.x, cap, "Icon", fr::MUTED);
    let r = egui::Rect::from_min_size(egui::pos2(f.x, cap + 21.0), vec2(132.0, FIELD));
    let mut c = ui.new_child(egui::UiBuilder::new().max_rect(r));
    let mut icon = ctx.props.spec.get("leading_icon").cloned().unwrap_or_default();
    if crate::editor::property::icon_picker::button_clearable(&mut c, ("lt-leading", id), &mut icon, ctx.custom_icons) {
        if icon.is_empty() { ctx.props.spec.remove("leading_icon"); } else { ctx.props.spec.insert("leading_icon".into(), icon); }
    }
    f.finish(ui);
    crate::editor::property::section_rule(ui);
}
fn trailing_icon_section(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows::{self as fr, Form, FIELD};
    let id = ctx.id;
    if !super::button::icon_head(ui, ctx, "Trailing Icon Properties", ("trailing_icon", VarType::String)) { crate::editor::property::section_rule(ui); return; }
    let mut f = Form::begin(ui);
    let cap = f.custom(12.0, 21.0 + FIELD, 10.0);
    fr::label(ui, f.x, cap, "Icon", fr::MUTED);
    let r = egui::Rect::from_min_size(egui::pos2(f.x, cap + 21.0), vec2(132.0, FIELD));
    let mut c = ui.new_child(egui::UiBuilder::new().max_rect(r));
    crate::editor::property::icon_picker::button_clearable(&mut c, ("lt-icon", id), ctx.props.icon_mut(), ctx.custom_icons);
    if ctx.props.icon().is_empty() && !ctx.bindings.contains_key("trailing_icon") {
        f.finish(ui);
        crate::editor::property::section_rule(ui);
        return;
    }
    let cap = f.custom(14.0, 19.0 + FIELD, 10.0);
    fr::label_var(ui, f.x, cap, "Icon Size", Some(("icon_size", VarType::Double)), id, ctx.bindings, ctx.choices);
    fr::label_var(ui, f.right_x(), cap, "Icon Color", Some(("color", VarType::Color)), id, ctx.bindings, ctx.choices);
    let cell = f.left(cap + 19.0);
    if !fr::bound_chip(ui, cell, "icon_size", VarType::Double, ctx.bindings) {
        let v = ctx.props.icon_size();
        if let Some(t) = fr::number_field(ui, cell, egui::Id::new(("lt-icon-size", id)), &fr::decimal(if v > 0.0 { v as f64 } else { 24.0 }), 0.0) { *ctx.props.icon_size_mut() = t.parse().unwrap_or(0.0); }
    }
    let cell = f.right(cap + 19.0);
    if !fr::bound_chip(ui, cell, "color", VarType::Color, ctx.bindings) {
        let mut c = ctx.props.color().clone();
        if super::fine::color(ui, cell, egui::Id::new(("lt-icon-color", id)), &mut c, ctx.theme, ColorRef::None, true) { *ctx.props.color_mut() = c; }
    }
    f.finish(ui);
    crate::editor::property::section_rule(ui);
}
fn content_padding(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    let lt = ctx.props.list_tile_mut();
    let mut pad = lt.content_padding.unwrap_or([0.0; 4]);
    crate::editor::property::padding_editor_labeled(ui, Some("Content\nPadding"), &mut pad, ctx.spacing_tokens);
    if pad != lt.content_padding.unwrap_or([0.0; 4]) { lt.content_padding = Some(pad); }
}
fn radius(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    crate::editor::property::corner_radius_editor_bound(ui, ("lt-radius", id), &mut ctx.props.list_tile_mut().radius, Some((id, &mut *ctx.bindings, ctx.choices)));
}
fn leading(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    crate::editor::property::switch_line(ui, "Leading", false, &mut ctx.props.list_tile_mut().leading);
}
fn title(ui: &mut Ui, ctx: &mut PanelCtx) {
    look_section(ui, ctx, true);
}
fn subtitle(ui: &mut Ui, ctx: &mut PanelCtx) {
    look_section(ui, ctx, false);
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    let g = Gen::new(cx.project);
    let call = crate::render::layout::forms::Dart::parse(&list_tile_code(&g, n).flat()).unwrap_or_default();
    tile_build(cx, n, &call, "ListTile", None)
}
pub(crate) fn tile_build(cx: &mut crate::render::layout::BuildCx, n: &Node, call: &crate::render::layout::forms::Dart, name: &str, control: Option<crate::render::layout::BoxId>) -> crate::render::layout::BoxId {
    use crate::render::layout::forms::{self as f, Dart};
    use crate::render::layout::geom::Size;
    use crate::render::layout::style::{BODY_LARGE, BODY_MEDIUM};
    let p = &n.props;
    let d = call.find(name).unwrap_or_default();
    let text = |cx: &mut crate::render::layout::BuildCx, arg: &str, value: &str, inherit: crate::render::layout::style::Inherited| -> Option<crate::render::layout::BoxId> {
        let t = Dart::parse(d.get(arg)?)?;
        let s = crate::render::resolve_text(cx.project, cx.rt, value);
        let span = crate::render::layout::style::dart_span(cx, t.get("style").unwrap_or(""), s, inherit);
        let align = match t.get("textAlign") {
            Some("TextAlign.center") => crate::render::layout::text::TextAlign::Center,
            Some("TextAlign.end") => crate::render::layout::text::TextAlign::End,
            Some("TextAlign.justify") => crate::render::layout::text::TextAlign::Justify,
            _ => crate::render::layout::text::TextAlign::Start,
        };
        let overflow = match t.get("overflow") {
            Some("TextOverflow.ellipsis") => crate::render::layout::prim::TextOverflow::Ellipsis,
            Some("TextOverflow.fade") => crate::render::layout::prim::TextOverflow::Fade,
            Some("TextOverflow.visible") => crate::render::layout::prim::TextOverflow::Visible,
            _ => crate::render::layout::prim::TextOverflow::Clip,
        };
        Some(f::text(cx, span, align, None, true, overflow))
    };
    let m2 = f::canvas_m2(cx);
    let line = |i: crate::render::layout::style::Inherited| if m2 { crate::render::layout::style::Inherited { height: None, leading_distribution: None, ..i } } else { i };
    let (body_large, body_medium) = (line(BODY_LARGE), line(BODY_MEDIUM));
    let title = match text(cx, "title", p.text(), body_large) {
        Some(b) => b,
        None => crate::render::layout::compose::sized_box_shrink(&mut cx.tree, None),
    };
    let subtitle = text(cx, "subtitle", p.label(), body_medium);
    let icon = |cx: &mut crate::render::layout::BuildCx, arg: &str, part: u8| {
        let i = Dart::parse(d.get(arg)?)?;
        let size = i.num("size").unwrap_or(24.0);
        Some(f::painted_leaf(cx, n, Size::new(size, size), part, "Icon"))
    };
    let mut leading = icon(cx, "leading", 1);
    let mut trailing = icon(cx, "trailing", 2);
    if let Some(c) = control {
        if d.get("controlAffinity") == Some("ListTileControlAffinity.leading") { leading = Some(c) } else { trailing = Some(c) }
    }
    let compact = d.get("visualDensity") == Some("VisualDensity.compact");
    let density = if compact { (-2.0, -2.0) } else { (0.0, 0.0) };
    let radius = d.call("shape").and_then(|s| s.get("borderRadius").and_then(f::dart_radius));
    f::list_tile(cx, f::Tile {
        leading,
        title,
        subtitle,
        trailing,
        dense: d.flag("dense").unwrap_or(false),
        density,
        padding: d.get("contentPadding").and_then(f::dart_edges),
        color: d.get("tileColor").and_then(|c| crate::render::layout::style::dart_color(cx, c)),
        radius,
    })
}
pub fn paint(r: &crate::render::Renderer, n: &Node, part: u8, rect: egui::Rect) {
    let p = &n.props;
    let (name, color) = match part {
        1 => (p.spec.get("leading_icon").cloned().unwrap_or_default(), egui::Color32::from_rgb(0x49, 0x45, 0x4F)),
        _ => (p.icon().clone(), if *p.color() == ColorRef::None { r.tc("Secondary Text") } else { r.color(p.color()) }),
    };
    paint_icon(r, &name, rect, color);
}
pub(crate) fn paint_icon(r: &crate::render::Renderer, name: &str, rect: egui::Rect, color: egui::Color32) {
    if name.is_empty() {
        return;
    }
    let size = rect.width().min(rect.height());
    r.painter.text(rect.center(), egui::Align2::CENTER_CENTER, crate::render::icon_glyph(name), crate::render::atlas_safe_font(r.painter.ctx(), crate::editor::property::icon_picker::font(name, size)), color);
}
#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::ListTile).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), crate::widget::list_tile::SPEC.props.len());
        assert_eq!(props["title"]["default"], json!("Title"));
        assert_eq!(props["subtitle"]["bindable"], json!("label"));
        assert_eq!(props["titleStyle"]["default"]["themeStyle"], json!("Title Large"));
        assert_eq!(props["tileColor"]["default"], json!("Secondary Background"));
        assert_eq!(props["tileColor"]["bindable"], json!("fill"));
        assert_eq!(props["contentPadding"]["default"], json!(null));
        assert_eq!(props["borderRadius"]["default"], json!(8.0));
        assert_eq!(props["borderRadius"]["bindable"], json!("radius"));
        assert_eq!(props["cornerRadii"]["default"], json!(null));
        assert_eq!(props["dense"]["default"], json!(false));
        assert_eq!(props["leadingIcon"]["default"], json!(null));
        assert_eq!(props["trailingIcon"]["default"], json!("arrow_forward_ios_rounded"));
        assert_eq!(props["trailingIconSize"]["default"], json!(24.0));
        assert_eq!(props["trailingIconColor"]["default"], json!("Secondary Text"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("ListTile");
        let tile = Node::new(Kind::ListTile);
        let id = tile.id;
        p.pages[0].root.children.push(tile);
        let set = json!({ "title": "Inbox", "subtitle": "", "titleStyle": { "fontSize": 18 }, "tileColor": null, "contentPadding": [8, 0, 8, 0], "borderRadius": 6,
            "dense": true, "leadingIcon": "home", "trailingIcon": "star", "trailingIconSize": 20, "trailingIconColor": "Primary" });
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.radius(), n.props.list_tile().radius, n.props.spec.get("leading_icon").map(String::as_str)), (6.0, None, Some("home")));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = "            Material(color: Colors.transparent, child: ListTile(\n              title: Text('Inbox', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText, fontSize: 18.0)),\n              leading: Icon(Icons.home),\n              trailing: Icon(Icons.star, color: context.appColors.primary, size: 20.0),\n              tileColor: Colors.transparent,\n              dense: true,\n              contentPadding: EdgeInsetsDirectional.fromSTEB(8.0, 0.0, 8.0, 0.0),\n              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(6.0)),\n            )),\n";
        assert!(code.contains(expected), "{code}");
        let set = json!({ "cornerRadii": { "topLeft": 4, "bottomRight": 4 }, "leadingIcon": null });
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(4.0), topRight: Radius.circular(0.0), bottomLeft: Radius.circular(0.0), bottomRight: Radius.circular(4.0))),"), "{code}");
        assert!(!code.contains("leading:"), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["cornerRadii"], json!({ "topLeft": 4.0, "topRight": 0.0, "bottomLeft": 0.0, "bottomRight": 4.0 }));
        assert_eq!((view["props"]["trailingIcon"].clone(), view["props"]["borderRadius"].clone()), (json!("star"), json!(6.0)));
        for wrong in [json!({ "cornerRadii": { "top": 1 } }), json!({ "leadingIcon": 3 }), json!({ "trailingIconColor": "#12" })] {
            assert!(crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: wrong.clone() }).is_err(), "{wrong}");
        }
    }

    fn bind(p: &mut crate::core::model::WidgetProps, key: &str, name: &str, ty: &str) {
        p.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
    }

    #[test]
    fn the_tile_variables_reach_the_dart() {
        use crate::core::model::{ColorRef, VarType, Variable};
        let mut p = Project::blank("ListTile");
        p.app_state.push(Variable::new("tint", VarType::Color, "#FF5722"));
        p.app_state.push(Variable::new("flag", VarType::Boolean, "true"));
        p.app_state.push(Variable::new("value", VarType::Double, "4"));
        let mut tile = Node::new(Kind::ListTile);
        *tile.props.color_mut() = ColorRef::None;
        tile.props.list_tile_mut().radius = None;
        *tile.props.radius_mut() = 12.0;
        bind(&mut tile.props, "color", "tint", "Color");
        bind(&mut tile.props, "dense", "flag", "Boolean");
        bind(&mut tile.props, "radius_tl", "value", "Double");
        let mut no_icon = Node::new(Kind::ListTile);
        no_icon.props.icon_mut().clear();
        bind(&mut no_icon.props, "trailing_icon", "glyph", "Json");
        p.pages[0].root.children = vec![tile, no_icon];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for line in ["trailing: Icon(Icons.arrow_forward_ios_rounded, color: tint, size: 24.0),", "dense: flag,",
            "trailing: Icon(glyph, color: context.appColors.secondaryText, size: 24.0),",
            "shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular((value).toDouble()), topRight: Radius.circular(12.0), bottomLeft: Radius.circular(12.0), bottomRight: Radius.circular(12.0))),"] {
            assert!(code.contains(line), "{line}\n{code}");
        }
        assert_eq!(code.matches("trailing: Icon(").count(), 2, "{code}");
    }

    #[test]
    fn the_panel_binds_the_tile_colour_and_changes_nothing() {
        use crate::studio::{FlowApp, LeftTab, RightTab};
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        let mut project = Project::blank("Panels");
        let mut tile = Node::new(Kind::ListTile);
        tile.props.list_tile_mut().radius = None;
        *tile.props.radius_mut() = 12.0;
        let id = tile.id;
        project.pages[0].root.children.push(tile);
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(id);
        app.right = RightTab::Properties;
        let before = app.project.pages[0].root.find(id).unwrap().props.clone();
        for _ in 0..4 {
            let out = crate::gate::audit::ui_test::frame(&ctx, &mut app, [1500.0, 9000.0], vec![]);
            assert!(!out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.job.text.contains("First use of widget ID"))));
        }
        assert!(ctx.read_response(crate::core::bindings::button_id(id, "fill")).is_some());
        assert_eq!(app.project.pages[0].root.find(id).unwrap().props, before);
    }
}
