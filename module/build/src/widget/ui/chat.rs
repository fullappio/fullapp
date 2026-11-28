pub(crate) use crate::widget::chat::*;
use crate::export::codegen::style;
use crate::core::model::{Kind, Node, Project, VarType};
use crate::editor::property::color_field;
use crate::editor::tone::ff;
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row};

pub(crate) static CHAT_PAGE: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::ChatPage, panel: &CHAT_PANEL, sections: &[], build: Some(build_chat) };
pub(crate) static PREVIEW: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::ChatPreview, panel: &PREVIEW_PANEL, sections: &[], build: Some(build_preview) };

static CHAT_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(chat_panel))];
static PREVIEW_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(preview_panel))];
fn chat_panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
    let p = &mut *ctx.props;
    crate::core::bindings::row_keyed(ui, &ff("Input hint"), id, "hint", VarType::String, ctx.bindings, choices, |ui| {
        ui.text_edit_singleline(p.hint_mut());
    });
    crate::core::bindings::row_keyed(ui, &ff("Bubble Color"), id, "fill", VarType::Color, ctx.bindings, choices, |ui| color_field(ui, ("ch", id), p.fill_mut(), theme, false));
}
fn preview_panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
    let p = &mut *ctx.props;
    crate::core::bindings::row_keyed(ui, &ff("Name"), id, "text", VarType::String, ctx.bindings, choices, |ui| {
        ui.text_edit_singleline(p.text_mut());
    });
    crate::core::bindings::row_keyed(ui, &ff("Last message"), id, "label", VarType::String, ctx.bindings, choices, |ui| {
        ui.text_edit_singleline(p.label_mut());
    });
    crate::core::bindings::row_keyed(ui, &ff("Time"), id, "chat_time", VarType::DateTime, ctx.bindings, choices, |ui| {
        let mut time = time(p).to_string();
        if ui.text_edit_singleline(&mut time).changed() {
            p.spec.insert("time".into(), time);
        }
    });
    crate::core::bindings::row_keyed(ui, &ff("Tile Color"), id, "fill", VarType::Color, ctx.bindings, choices, |ui| color_field(ui, ("cp", id), p.fill_mut(), theme, false));
}
pub fn build_chat(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::geom::{Alignment, Axis, Constraints, Edges};
    use crate::render::layout::prim::{ConstraintsRule, CrossAxisAlignment, FlexSpec, Prim};
    use crate::render::layout::text::TextAlign;
    use crate::render::layout::tree::{BoxShape, Decoration};
    use crate::render::layout::{compose, reserved, style};
    use std::rc::Rc;
    let p = &n.props;
    let ai = n.kind == Kind::GenUIChat;
    let t = |name: &str| cx.theme_color(name);
    let (background, card, primary, text_color, secondary) = (t("Primary Background"), t("Secondary Background"), t("Primary"), t("Primary Text"), t("Secondary Text"));
    let bubble = if *p.fill() == crate::core::model::ColorRef::None { 0 } else { cx.color(p.fill()) };
    let span = |text: &str, size: f64, weight: u16, color: u32| style::material_span(text.into(), style::BODY_MEDIUM, Some(size), weight, Some(color));
    let mut rows = Vec::new();
    if ai {
        let header = reserved::span_text(cx, span("✦ AI assistant", 14.0, 700, primary), TextAlign::Start, None);
        let header = compose::sized_box(&mut cx.tree, None, Some(16.0), Some(header));
        rows.push(compose::padding(&mut cx.tree, Edges::ltrb(14.0, 14.0, 14.0, 0.0), Some(header)));
    }
    let live = cx.rt.vals.get(&n.id).filter(|_| cx.preview());
    let sent = live.map(|v| v.text.clone()).filter(|t| !t.is_empty());
    let typing = live.is_some_and(|v| !v.draft.is_empty());
    let mut said = vec![(false, "Hi! How can I help?".to_string()), (true, "Show me something nice.".to_string())];
    said.extend(sent.map(|t| (true, t)));
    let mut messages = Vec::new();
    for (mine, text) in &said {
        let (mine, text) = (*mine, text.as_str());
        let label = reserved::span_text(cx, span(text, 14.0, 400, if mine { 0xFFFF_FFFF } else { text_color }), TextAlign::Start, None);
        let padded = compose::padding(&mut cx.tree, Edges::symmetric(12.0, 8.0), Some(label));
        let decorated = compose::decorated_box(&mut cx.tree, Decoration { color: Some(if mine { bubble } else { card }), border_radius: Some([14.0; 4]), ..Decoration::default() }, Some(padded));
        let rule = ConstraintsRule(Rc::new(|c: Constraints| Constraints { min_w: 0.0, max_w: (c.max_w + 24.0) * 0.62 + 24.0, min_h: 0.0, max_h: f64::INFINITY }));
        let bubble_box = compose::single(&mut cx.tree, Prim::ConstrainedBy(rule), Some(decorated), "Container");
        let aligned = compose::align(&mut cx.tree, if mine { Alignment::CENTER_RIGHT } else { Alignment::CENTER_LEFT }, Some(bubble_box));
        messages.push(compose::padding(&mut cx.tree, Edges::ltrb(0.0, 0.0, 0.0, 10.0), Some(aligned)));
    }
    let list = compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Vertical, main_axis_size: crate::render::layout::prim::MainAxisSize::Min, cross_axis_alignment: CrossAxisAlignment::Stretch, ..FlexSpec::default() }, &messages);
    let list = compose::padding(&mut cx.tree, Edges::ltrb(12.0, 14.0, 12.0, 0.0), Some(list));
    let list = compose::scroll_view(&mut cx.tree, Axis::Vertical, 0.0, Some(list));
    cx.tree.node_mut(list).origin.flutter = "ListView";
    rows.push(compose::expanded(&mut cx.tree, 1, list));
    let hint = if typing { String::new() } else { crate::render::resolve_text(cx.project, cx.rt, p.hint()) };
    let hint = crate::render::layout::forms::text(cx, style::material_span(hint, style::BODY_LARGE, Some(14.0), 400, Some(secondary)), TextAlign::Start, Some(1), true, crate::render::layout::prim::TextOverflow::Ellipsis);
    let hint = compose::expanded(&mut cx.tree, 1, hint);
    cx.part(n.id, hint);
    let send = super::icon::icon_box(cx, "send", 16.0, 0xFFFF_FFFF);
    let send = compose::center(&mut cx.tree, Some(send));
    let send = compose::container(&mut cx.tree, compose::ContainerSpec { width: Some(32.0), height: Some(32.0), decoration: Some(Decoration { color: Some(bubble), shape: BoxShape::Circle, ..Decoration::default() }), child: Some(send), ..Default::default() });
    let gap16 = compose::sized_box(&mut cx.tree, Some(16.0), None, None);
    let gap6 = compose::sized_box(&mut cx.tree, Some(6.0), None, None);
    let row = compose::flex(&mut cx.tree, FlexSpec { cross_axis_alignment: CrossAxisAlignment::Center, ..FlexSpec::default() }, &[gap16, hint, send, gap6]);
    let input = compose::container(&mut cx.tree, compose::ContainerSpec { height: Some(44.0), decoration: Some(Decoration { color: Some(card), border_radius: Some([22.0; 4]), ..Decoration::default() }), child: Some(row), ..Default::default() });
    rows.push(compose::padding(&mut cx.tree, Edges::ltrb(10.0, 0.0, 10.0, 10.0), Some(input)));
    let column = compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Vertical, cross_axis_alignment: CrossAxisAlignment::Stretch, ..FlexSpec::default() }, &rows);
    let decoration = Decoration { color: Some(background), border_radius: Some([12.0; 4]), ..Decoration::default() };
    compose::container(&mut cx.tree, compose::ContainerSpec { height: Some(p.height as f64), decoration: Some(decoration), child: Some(column), ..Default::default() })
}
fn shown_time(project: &Project, rt: &crate::render::Runtime, viewport: egui::Vec2, dark: bool, p: &crate::core::model::WidgetProps, now: i64) -> String {
    let Some(b) = p.bindings.get("chat_time") else { return time(p).to_string() };
    let value = crate::editor::data::variable_sources::evaluate(b, Some(project), rt, viewport, dark).unwrap_or_default();
    if date_time(project, b) { time_label(&value, now) } else { value }
}
pub fn build_preview(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::forms::{self, ON_SURFACE_VARIANT};
    use crate::render::layout::geom::Constraints;
    use crate::render::layout::text::TextAlign;
    use crate::render::layout::tree::{BoxShape, Decoration, DecorationPosition, Paint};
    use crate::render::layout::{compose, reserved, style};
    let p = &n.props;
    let name = crate::render::resolve_text(cx.project, cx.rt, p.text());
    let message = crate::render::resolve_text(cx.project, cx.rt, p.label());
    let initial: String = name.chars().next().map(|c| c.to_string()).unwrap_or_default();
    let letter = style::material_span(initial, style::TITLE_MEDIUM, None, 500, Some(0xFF4F_378B));
    let letter = reserved::span_text(cx, letter, TextAlign::Start, None);
    let letter = compose::center(&mut cx.tree, Some(letter));
    let avatar = compose::constrained_box(&mut cx.tree, Constraints::tight(crate::render::layout::Size::new(40.0, 40.0)), Some(letter));
    let disc = Decoration { color: Some(0xFFEA_DDFF), shape: BoxShape::Circle, ..Decoration::default() };
    let avatar = compose::proxy(&mut cx.tree, Paint::Decoration(disc, DecorationPosition::Background), Some(avatar), "CircleAvatar");
    let title = style::dart_span(cx, &style("Title Medium"), name, style::BODY_LARGE);
    let title = reserved::span_text(cx, title, TextAlign::Start, None);
    let subtitle = style::material_span(message, style::BODY_MEDIUM, None, 400, Some(ON_SURFACE_VARIANT));
    let subtitle = reserved::span_text(cx, subtitle, TextAlign::Start, None);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    let shown_time = shown_time(cx.project, cx.rt, cx.viewport(), cx.dark, p, now);
    let trailing = style::material_span(shown_time, style::LABEL_SMALL, None, 500, Some(ON_SURFACE_VARIANT));
    let trailing = reserved::span_text(cx, trailing, TextAlign::Start, None);
    let color = match p.fill() {
        crate::core::model::ColorRef::None => None,
        ref c => Some(cx.color(c)),
    };
    forms::list_tile(cx, forms::Tile {
        leading: Some(avatar),
        title,
        subtitle: Some(subtitle),
        trailing: Some(trailing),
        dense: false,
        density: (0.0, 0.0),
        padding: None,
        color,
        radius: None,
    })
}
#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        for (kind, hint) in [(Kind::ChatPage, "Type message here")] {
            let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, kind).unwrap();
            let props = schema["props"].as_object().unwrap();
            assert_eq!(props.len(), super::CHAT_PROPS.len());
            assert_eq!((&props["hintText"]["default"], &props["bubbleColor"]["default"]), (&json!(hint), &json!("Primary")));
            assert_eq!((&props["hintText"]["bindable"], &props["bubbleColor"]["bindable"]), (&json!("hint"), &json!("fill")));
        }
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::ChatPreview).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::PREVIEW_PROPS.len());
        assert_eq!((&props["title"]["default"], &props["subtitle"]["default"], &props["tileColor"]["default"]), (&json!("Sam"), &json!("See you tomorrow!"), &json!("Secondary Background")));
        assert_eq!((&props["title"]["bindable"], &props["tileColor"]["bindable"], &props["time"]["bindable"]), (&json!("text"), &json!("fill"), &json!("chat_time")));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Chats");
        let (chat, preview) = (Node::new(Kind::ChatPage), Node::new(Kind::ChatPreview));
        let (chat_id, preview_id) = (chat.id, preview.id);
        p.pages[0].root.children.extend([chat, preview]);
        let set = |p: &mut Project, id: u64, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, chat_id, json!({ "hintText": "Say hi", "bubbleColor": "#123456" })).unwrap();
        set(&mut p, preview_id, json!({ "title": "Ada", "subtitle": "It's late", "tileColor": "Primary", "time": "9:41" })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullChat(hintText: 'Say hi', bubbleColor: Color(0xFF123456), height: 420.0),"), "{code}");
        assert!(code.contains("ListTile(leading: CircleAvatar(child: Text('A')), title: Text('Ada', style: context.appTextStyles.titleMedium), subtitle: Text('It\\'s late'), trailing: const Text('9:41'), tileColor: context.appColors.primary),"), "{code}");
        let root = &p.pages[0].root;
        let chat = root.find(chat_id).unwrap();
        assert_eq!((chat.props.hint().as_str(), chat.props.fill()), ("Say hi", &crate::core::model::ColorRef::Custom([0x12, 0x34, 0x56, 0xFF])));
        let view = crate::ai::builder::compact_node(root.find(preview_id).unwrap());
        assert_eq!((&view["props"]["title"], &view["props"]["subtitle"], &view["props"]["tileColor"], &view["props"]["time"]), (&json!("Ada"), &json!("It's late"), &json!("Primary"), &json!("9:41")));
        assert!(!view["props"].as_object().unwrap().contains_key("text"), "{view}");
        let view = crate::ai::builder::compact_node(root.find(chat_id).unwrap());
        assert_eq!((&view["props"]["hintText"], &view["props"]["bubbleColor"]), (&json!("Say hi"), &json!("#123456")));
        let e = set(&mut p, preview_id, json!({ "title": 3 })).unwrap_err();
        assert!(e.contains("\"title\" can't be"), "{e}");
    }

    #[test]
    fn a_chat_exports_its_hint_and_bubble_color() {
        let mut p = Project::blank("Chats");
        p.app_state.push(crate::core::model::Variable::new("prompt", crate::core::model::VarType::String, "Hello"));
        p.app_state.push(crate::core::model::Variable::new("tint", crate::core::model::VarType::Color, "#FF5722"));
        let mut chat = Node::new(Kind::ChatPage);
        chat.props.bindings.insert("hint".into(), serde_json::from_value(json!({ "source": "AppState", "name": "prompt" })).unwrap());
        chat.props.bindings.insert("fill".into(), serde_json::from_value(json!({ "source": "AppState", "name": "tint" })).unwrap());
        p.pages[0].root.children.push(chat);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(!code.contains("FullEmbed"), "{code}");
        assert!(code.contains("FullChat(hintText: prompt, bubbleColor: tint, height: 420.0),"), "{code}");
        let widgets = crate::export::codegen::widgets_file(&p).text;
        assert!(widgets.contains("import 'app_theme.dart';\n") && widgets.contains("class FullChat extends StatefulWidget"), "{widgets}");
        assert!(widgets.contains("InputDecoration.collapsed(hintText: widget.hintText") && widgets.contains("color: mine ? bubble : theme.secondaryBackground"), "{widgets}");
        p.pages[0].root.children.clear();
        assert!(!crate::export::codegen::widgets_file(&p).text.contains("FullChat"));
    }

    #[test]
    fn a_bound_name_gives_its_initial() {
        let mut p = Project::blank("Chats");
        p.app_state.push(crate::core::model::Variable::new("name", crate::core::model::VarType::String, "Ada"));
        let mut preview = Node::new(Kind::ChatPreview);
        preview.props.bindings.insert("text".into(), serde_json::from_value(json!({ "source": "AppState", "name": "name" })).unwrap());
        p.pages[0].root.children.push(preview);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("ListTile(leading: CircleAvatar(child: Text((name).toString().characters.take(1).toString())), title: Text(name,"), "{code}");
    }

    #[test]
    fn a_preview_time_comes_from_its_setting() {
        let mut p = Project::blank("Chats");
        p.app_state.push(crate::core::model::Variable::new("sentAt", crate::core::model::VarType::DateTime, ""));
        p.app_state.push(crate::core::model::Variable::new("label", crate::core::model::VarType::String, "now"));
        let (plain, mut stored, mut dated, mut text) = (Node::new(Kind::ChatPreview), Node::new(Kind::ChatPreview), Node::new(Kind::ChatPreview), Node::new(Kind::ChatPreview));
        stored.props.spec.insert("time".into(), "Mon".into());
        dated.props.bindings.insert("chat_time".into(), serde_json::from_value(json!({ "source": "AppState", "name": "sentAt" })).unwrap());
        text.props.bindings.insert("chat_time".into(), serde_json::from_value(json!({ "source": "AppState", "name": "label" })).unwrap());
        p.pages[0].root.children.extend([plain, stored, text]);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("trailing: const Text('12:30'),") && code.contains("trailing: const Text('Mon'),") && code.contains("trailing: Text(label),"), "{code}");
        assert!(!crate::export::codegen::widgets_file(&p).text.contains("chatTime"));
        p.pages[0].root.children.push(dated);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("trailing: Text(chatTime(sentAt)),"), "{code}");
        let widgets = crate::export::codegen::widgets_file(&p).text;
        assert!(widgets.contains("import 'package:intl/intl.dart' show DateFormat;\n") && widgets.contains("String chatTime(DateTime? dateTime) {"), "{widgets}");
    }

    #[test]
    fn the_preview_types_and_sends_in_the_chat() {
        use crate::render::layout::{BuildCx, Constraints, Edges, Media, Mode, Platform, Size};
        let mut p = Project::blank("Chats");
        let chat = Node::new(Kind::ChatPage);
        let id = chat.id;
        p.pages[0].root.children.push(chat);
        let engine = crate::render::layout::text::fixed::FixedTextEngine;
        let media = Media { size: Size::new(300.0, 800.0), padding: Edges::ZERO, text_scale: 1.0 };
        let built = |rt: &crate::render::Runtime| {
            let mut cx = BuildCx::new(&p, rt, media, Platform::Android, Mode::Exact, false, &engine, egui::Context::default());
            let root = p.pages[0].root.clone();
            let top = crate::render::layout::wrap::node(&mut cx, &root, false).unwrap();
            crate::render::layout::layout_root(&mut cx.tree, top, Constraints::loose(Size::new(300.0, 800.0)));
            let parts: Vec<_> = cx.nodes.iter().filter(|n| n.id == id).flat_map(|n| n.parts.iter().map(|b| cx.tree.global_rect(*b))).collect();
            (parts, crate::render::layout::text::fixed::texts(&cx.tree))
        };
        let mut rt = crate::editor::canvas::editor_runtime(&p);
        let (parts, texts) = built(&rt);
        assert_eq!(parts.len(), 1, "{parts:?}");
        assert_eq!((parts[0].x, parts[0].w), (26.0, 300.0 - 26.0 - 48.0), "{parts:?}");
        let hint = p.pages[0].root.children[0].props.hint().clone();
        assert!(!hint.is_empty() && texts.contains(&hint), "{texts:?}");
        rt.vals.entry(id).or_default().draft = "Hel".into();
        assert!(!built(&rt).1.contains(&hint), "the hint goes while typing");
        let v = rt.vals.entry(id).or_default();
        v.draft.clear();
        v.text = "Hello there".into();
        let texts = built(&rt).1;
        assert!(texts.contains(&hint) && texts.iter().any(|t| t == "Hello there"), "the sent message is a bubble: {texts:?}");
    }

    #[test]
    fn the_canvas_formats_a_date_time_variable() {
        let mut p = Project::blank("Chats");
        p.app_state.push(crate::core::model::Variable::new("sentAt", crate::core::model::VarType::DateTime, "2026-11-17T09:07:00"));
        p.app_state.push(crate::core::model::Variable::new("label", crate::core::model::VarType::String, "2026-11-17T09:07:00"));
        let rt = crate::editor::canvas::editor_runtime(&p);
        let now = super::parse_date_time("2026-11-17T15:05:00").unwrap();
        let shown = |binding: Option<&str>, typed: Option<&str>| {
            let mut n = Node::new(Kind::ChatPreview);
            if let Some(name) = binding {
                n.props.bindings.insert("chat_time".into(), serde_json::from_value(json!({ "source": "AppState", "name": name })).unwrap());
            }
            if let Some(t) = typed {
                n.props.spec.insert("time".into(), t.into());
            }
            super::shown_time(&p, &rt, egui::vec2(402.0, 874.0), false, &n.props, now)
        };
        assert_eq!(shown(Some("sentAt"), None), "9:07 AM");
        assert_eq!(shown(Some("label"), None), "2026-11-17T09:07:00");
        assert_eq!(shown(None, Some("2026-11-17T09:07:00")), "2026-11-17T09:07:00");
        assert_eq!(shown(None, None), "12:30");
    }

    #[test]
    fn the_canvas_time_follows_the_original_format() {
        let now = super::parse_date_time("2026-11-17T15:05:00").unwrap();
        assert_eq!(super::time_label("12:30", now), "12:30");
        assert_eq!(super::time_label("2026-11-17T15:04:30", now), "a moment ago");
        assert_eq!(super::time_label("2026-11-17T15:04:00", now), "a minute ago");
        assert_eq!(super::time_label("2026-11-17 14:50", now), "15 minutes ago");
        assert_eq!(super::time_label("2026-11-17T09:07:00.000", now), "9:07 AM");
        assert_eq!(super::time_label("2026-11-17T00:30:00", now), "12:30 AM");
        assert_eq!(super::time_label("2026-11-16T23:59:00", now), "Yesterday");
        assert_eq!(super::time_label("2026-03-01", now), "March 1");
        assert_eq!(super::time_label("2026-11-17T16:00:00", now), "a moment ago");
        assert_eq!(super::parse_date_time("1970-01-02"), Some(86400));
    }
}
