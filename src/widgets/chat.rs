//! ChatPage, GenUIChat and ChatPreview in the widget registry (PLAN_MIGRATION.md, phase 4, family 6). ChatPage
//! (FlutterFlow's group chat page) and GenUIChat (a chat with an AI agent) need an online backend the export can't
//! reproduce offline (RESTE_A_FAIRE.md, « Impossible hors ligne »): they are written as the stand-in FFEmbed
//! (crate::widgets::embed) of the stored height, "Chat" and "AI chat"; their hint and bubble colour show on the canvas
//! only. ChatPreview (a chat in a list of chats) is a ListTile: the initial of the name in a CircleAvatar, the name, the
//! last message, the time 12:30.
//!
//! Kept (PLAN_MIGRATION.md, bugs): the hint and bubble colour of ChatPage / GenUIChat aren't exported (the chat is an
//! online service); a ChatPreview's time is always 12:30 (its last message's, online). Its initial follows the name's variable.

use super::panel::{Editor, PanelCtx, Row};
use super::{color_from, color_value, from, PropSpec, PropType, WidgetSpec};
use crate::codegen::{style, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node};
use crate::right::color_field;
use egui::Ui;
use serde_json::json;

pub static CHAT_PAGE: WidgetSpec = WidgetSpec {
    kind: Kind::ChatPage,
    description: "A FlutterFlow group chat page (ChatPage): messages and an input. Offline, the export writes a stand-in box \"Chat\" (FFEmbed) of the widget's stored height; hintText and bubbleColor show on the canvas only.",
    props: &CHAT_PROPS,
    rules: super::no_rules,
    panel: &CHAT_PANEL,
    sections: &[],
    build: Some(build_chat),
};

pub static GEN_UI_CHAT: WidgetSpec = WidgetSpec {
    kind: Kind::GenUIChat,
    description: "A chat with an AI agent whose answers can be widgets (GenUI Chat). Offline, the export writes a stand-in box \"AI chat\" (FFEmbed) of the widget's stored height; hintText and bubbleColor show on the canvas only.",
    props: &CHAT_PROPS,
    rules: super::no_rules,
    panel: &CHAT_PANEL,
    sections: &[],
    build: Some(build_chat),
};

pub static PREVIEW: WidgetSpec = WidgetSpec {
    kind: Kind::ChatPreview,
    description: "A chat in a list of chats (ChatPreview), exported as a ListTile: the title's initial in a CircleAvatar, the title (Title Medium), the subtitle (the last message), the time 12:30 (the last message's time is the online chat's) and the tileColor.",
    props: &PREVIEW_PROPS,
    rules: super::no_rules,
    panel: &PREVIEW_PANEL,
    sections: &[],
    build: Some(build_preview),
};

// ChatPage and GenUIChat: not `hint` / `fill`, the stored fields (a TextField's hint, a fill), named after what they are.
static CHAT_PROPS: [PropSpec; 2] = [
    PropSpec { name: "hintText", label: "Input hint", ty: PropType::Text, optional: false, help: "the hint of the message input; shown on the canvas, not exported", binding: None,
        fields: &["hint"], get: |p| json!(p.hint), set: |p, v| { p.hint = from("hintText", v)?; Ok(()) } },
    PropSpec { name: "bubbleColor", label: "Bubble Color", ty: PropType::Color, optional: true, help: "the colour of the user's message bubbles; shown on the canvas, not exported; null: none",
        binding: None, fields: &["fill"], get: |p| color_value(&p.fill), set: |p, v| { p.fill = color_from("bubbleColor", v)?; Ok(()) } },
];

// The panel has no ⚙ for them; the export reads their variables.
static PREVIEW_PROPS: [PropSpec; 3] = [
    PropSpec { name: "title", label: "Name", ty: PropType::Text, optional: false, help: "the name of the chat (ListTile's title); its first letter is the CircleAvatar's", binding: Some("text"),
        fields: &["text"], get: |p| json!(p.text), set: |p, v| { p.text = from("title", v)?; Ok(()) } },
    PropSpec { name: "subtitle", label: "Last message", ty: PropType::Text, optional: false, help: "the last message (ListTile's subtitle)", binding: Some("label"),
        fields: &["label"], get: |p| json!(p.label), set: |p, v| { p.label = from("subtitle", v)?; Ok(()) } },
    PropSpec { name: "tileColor", label: "Tile Color", ty: PropType::Color, optional: true, help: "the ListTile's tileColor (Tile Color); null: transparent", binding: Some("fill"),
        fields: &["fill"], get: |p| color_value(&p.fill), set: |p, v| { p.fill = color_from("tileColor", v)?; Ok(()) } },
];

/// The ChatPage / GenUI Chat Properties section: Input hint, Bubble Color.
static CHAT_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(chat_panel))];

/// The ChatPreview Properties section: Name, Last message.
static PREVIEW_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(preview_panel))];

fn chat_panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (k, id, theme, choices) = (ctx.kind, ctx.id, ctx.theme, ctx.choices);
    let p = &mut *ctx.props;
    crate::bindings::row(ui, "Input hint", k, id, ctx.bindings, choices, |ui| {
        ui.text_edit_singleline(&mut p.hint);
    });
    crate::bindings::row(ui, "Bubble Color", k, id, ctx.bindings, choices, |ui| color_field(ui, ("ch", id), &mut p.fill, theme, false));
}

/// Name, Last message and Tile Color, each with its ⚙ (the variables "text", "label" and "fill" the export reads).
fn preview_panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use crate::model::VarType;
    let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
    let p = &mut *ctx.props;
    crate::bindings::row_keyed(ui, "Name", id, "text", VarType::String, ctx.bindings, choices, |ui| {
        ui.text_edit_singleline(&mut p.text);
    });
    crate::bindings::row_keyed(ui, "Last message", id, "label", VarType::String, ctx.bindings, choices, |ui| {
        ui.text_edit_singleline(&mut p.label);
    });
    crate::bindings::row_keyed(ui, "Tile Color", id, "fill", VarType::Color, ctx.bindings, choices, |ui| color_field(ui, ("cp", id), &mut p.fill, theme, false));
}

/// A ChatPage's stand-in: "Chat", its stored height.
pub fn chat_page_code(g: &Gen, n: &Node) -> Call {
    super::embed::stand_in(g, "Chat", n.props.height)
}

/// A GenUIChat's stand-in: "AI chat", its stored height.
pub fn gen_ui_chat_code(g: &Gen, n: &Node) -> Call {
    super::embed::stand_in(g, "AI chat", n.props.height)
}

/// `ListTile(leading: CircleAvatar(child: Text(…)), title: Text(…, style: …), subtitle: Text(…), trailing: const
/// Text('12:30'), tileColor: …)` on one line.
pub fn preview_code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    // The name's first letter, or the variable's (⚙) at run time.
    let initial = match crate::bindings::dart_value(g.project, p, "text") {
        Some(v) => Call::new("Text").inline(format!("({v}).toString().characters.take(1).toString()")),
        None => Call::new("Text").inline(g.text(&p.text.chars().next().map(|c| c.to_string()).unwrap_or_default())),
    };
    Call::new("ListTile").one_line()
        .arg_call("leading", Call::new("CircleAvatar").arg_call("child", initial))
        .arg_call("title", Call::new("Text").inline(g.bound_text(p, "text", &p.text)).arg("style", style("Title Medium")))
        .arg_call("subtitle", Call::new("Text").inline(g.bound_text(p, "label", &p.label)))
        .arg("trailing", "const Text('12:30')")
        .arg("tileColor", g.bound_color(p, "fill", &p.fill))
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): a ChatPage's or GenUIChat's stand-in,
/// `FFEmbed(height:)` (`embed::stand_in_layout`).
pub fn build_chat(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    super::embed::stand_in_layout(cx, n, None, Some(n.props.height as f64))
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): `ListTile(leading: CircleAvatar(child:
/// Text(initial)), title: Text(name, style: titleMedium), subtitle: Text(message), trailing: const Text('12:30'),
/// tileColor:)`, a two-line tile of Material 3 (`layout::forms::list_tile`, 72 high): the title in `bodyLarge` under
/// its theme style, the subtitle in `bodyMedium` and the trailing text in `labelSmall`, both `onSurfaceVariant`
/// (`_LisTileDefaultsM3`); the avatar a 40 circle of `primaryContainer`, its letter in `primaryTextTheme.titleMedium`
/// of `onPrimaryContainer` (`CircleAvatar.build`).
pub fn build_preview(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::forms::{self, ON_SURFACE_VARIANT};
    use crate::layout::geom::Constraints;
    use crate::layout::text::TextAlign;
    use crate::layout::tree::{BoxShape, Decoration, DecorationPosition, Paint};
    use crate::layout::{compose, reserved, style};
    let p = &n.props;
    let name = crate::render::resolve_text(cx.project, cx.rt, &p.text);
    let message = crate::render::resolve_text(cx.project, cx.rt, &p.label);
    let initial: String = name.chars().next().map(|c| c.to_string()).unwrap_or_default();
    // CircleAvatar: `AnimatedContainer(constraints: 40 × 40, decoration: circle) › Center › DefaultTextStyle › child`.
    let letter = style::material_span(initial, style::TITLE_MEDIUM, None, 500, Some(0xFF4F_378B));
    let letter = reserved::span_text(cx, letter, TextAlign::Start, None);
    let letter = compose::center(&mut cx.tree, Some(letter));
    let avatar = compose::constrained_box(&mut cx.tree, Constraints::tight(crate::layout::Size::new(40.0, 40.0)), Some(letter));
    let disc = Decoration { color: Some(0xFFEA_DDFF), shape: BoxShape::Circle, ..Decoration::default() };
    let avatar = compose::proxy(&mut cx.tree, Paint::Decoration(disc, DecorationPosition::Background), Some(avatar), "CircleAvatar");
    let title = style::dart_span(cx, &style("Title Medium"), name, style::BODY_LARGE);
    let title = reserved::span_text(cx, title, TextAlign::Start, None);
    let subtitle = style::material_span(message, style::BODY_MEDIUM, None, 400, Some(ON_SURFACE_VARIANT));
    let subtitle = reserved::span_text(cx, subtitle, TextAlign::Start, None);
    let trailing = style::material_span("12:30".into(), style::LABEL_SMALL, None, 500, Some(ON_SURFACE_VARIANT));
    let trailing = reserved::span_text(cx, trailing, TextAlign::Start, None);
    let color = match p.fill {
        crate::model::ColorRef::None => None,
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
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        for (kind, hint) in [(Kind::ChatPage, "Type message here"), (Kind::GenUIChat, "Ask me anything...")] {
            let schema = crate::widgets::schema(kind).unwrap();
            let props = schema["props"].as_object().unwrap();
            assert_eq!(props.len(), super::CHAT_PROPS.len());
            assert_eq!((&props["hintText"]["default"], &props["bubbleColor"]["default"]), (&json!(hint), &json!("Primary")));
        }
        let schema = crate::widgets::schema(Kind::ChatPreview).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::PREVIEW_PROPS.len());
        assert_eq!((&props["title"]["default"], &props["subtitle"]["default"], &props["tileColor"]["default"]), (&json!("Sam"), &json!("See you tomorrow!"), &json!("Secondary Background")));
        assert_eq!((&props["title"]["bindable"], &props["tileColor"]["bindable"]), (&json!("text"), &json!("fill")));
    }

    /// The agent's hint and bubble colour reach a ChatPage and a GenUIChat (not their stand-ins); a ChatPreview's
    /// title, subtitle and tile colour reach its ListTile.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Chats");
        let (chat, genui, preview) = (Node::new(Kind::ChatPage), Node::new(Kind::GenUIChat), Node::new(Kind::ChatPreview));
        let (chat_id, genui_id, preview_id) = (chat.id, genui.id, preview.id);
        p.pages[0].root.children.extend([chat, genui, preview]);
        let set = |p: &mut Project, id: u64, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, chat_id, json!({ "hintText": "Say hi", "bubbleColor": "#123456" })).unwrap();
        set(&mut p, genui_id, json!({ "hintText": "Ask", "bubbleColor": null, "height": 250.0 })).unwrap();
        set(&mut p, preview_id, json!({ "title": "Ada", "subtitle": "It's late", "tileColor": "Primary" })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FFEmbed(kind: 'Chat', url: '', height: 420.0),") && code.contains("FFEmbed(kind: 'AI chat', url: '', height: 250.0),"), "{code}");
        assert!(code.contains("ListTile(leading: CircleAvatar(child: Text('A')), title: Text('Ada', style: FlutterFlowTheme.of(context).titleMedium), subtitle: Text('It\\'s late'), trailing: const Text('12:30'), tileColor: FlutterFlowTheme.of(context).primary),"), "{code}");
        let root = &p.pages[0].root;
        let (chat, genui) = (root.find(chat_id).unwrap(), root.find(genui_id).unwrap());
        assert_eq!((chat.props.hint.as_str(), &chat.props.fill), ("Say hi", &crate::model::ColorRef::Custom([0x12, 0x34, 0x56, 0xFF])));
        assert_eq!((genui.props.hint.as_str(), &genui.props.fill), ("Ask", &crate::model::ColorRef::None));
        let view = crate::ai_builder::compact_node(root.find(preview_id).unwrap());
        assert_eq!((&view["props"]["title"], &view["props"]["subtitle"], &view["props"]["tileColor"]), (&json!("Ada"), &json!("It's late"), &json!("Primary")));
        assert!(!view["props"].as_object().unwrap().contains_key("text"), "{view}");
        let view = crate::ai_builder::compact_node(root.find(chat_id).unwrap());
        assert_eq!((&view["props"]["hintText"], &view["props"]["bubbleColor"]), (&json!("Say hi"), &json!("#123456")));
        let e = set(&mut p, preview_id, json!({ "title": 3 })).unwrap_err();
        assert!(e.contains("\"title\" can't be"), "{e}");
    }

    /// A name from a variable gives the avatar the variable's first letter, not the stored name's.
    #[test]
    fn a_bound_name_gives_its_initial() {
        let mut p = Project::blank("Chats");
        p.app_state.push(crate::model::Variable::new("name", crate::model::VarType::String, "Ada"));
        let mut preview = Node::new(Kind::ChatPreview);
        preview.props.bindings.insert("text".into(), serde_json::from_value(json!({ "source": "AppState", "name": "name" })).unwrap());
        p.pages[0].root.children.push(preview);
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("ListTile(leading: CircleAvatar(child: Text((FFAppState().name).toString().characters.take(1).toString())), title: Text(FFAppState().name,"), "{code}");
    }
}
