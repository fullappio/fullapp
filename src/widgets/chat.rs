//! ChatPage, GenUIChat and ChatPreview in the widget registry (PLAN_MIGRATION.md, phase 4, family 6). ChatPage
//! (FlutterFlow's group chat page) and GenUIChat (a chat with an AI agent) need an online backend the export can't
//! reproduce offline (RESTE_A_FAIRE.md, « Impossible hors ligne »): they are written as the stand-in FFEmbed
//! (crate::widgets::embed) of the stored height, "Chat" and "AI chat"; their hint and bubble colour show on the canvas
//! only. ChatPreview (a chat in a list of chats) is a ListTile: the initial of the name in a CircleAvatar, the name, the
//! last message, the time 12:30.
//!
//! Kept as they were (PLAN_MIGRATION.md, bugs): the hint and bubble colour of ChatPage / GenUIChat aren't exported; a
//! ChatPreview's initial is the stored name's even when the name comes from a variable, and its time is always 12:30.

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
};

pub static GEN_UI_CHAT: WidgetSpec = WidgetSpec {
    kind: Kind::GenUIChat,
    description: "A chat with an AI agent whose answers can be widgets (GenUI Chat). Offline, the export writes a stand-in box \"AI chat\" (FFEmbed) of the widget's stored height; hintText and bubbleColor show on the canvas only.",
    props: &CHAT_PROPS,
    rules: super::no_rules,
    panel: &CHAT_PANEL,
    sections: &[],
};

pub static PREVIEW: WidgetSpec = WidgetSpec {
    kind: Kind::ChatPreview,
    description: "A chat in a list of chats (ChatPreview), exported as a ListTile: the title's initial in a CircleAvatar, the title (Title Medium), the subtitle (the last message), the time 12:30 and the tileColor.",
    props: &PREVIEW_PROPS,
    rules: super::no_rules,
    panel: &PREVIEW_PANEL,
    sections: &[],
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
    PropSpec { name: "tileColor", label: "Tile Color", ty: PropType::Color, optional: true, help: "the ListTile's tileColor; no row in the panel; null: transparent", binding: Some("fill"),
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

fn preview_panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (k, id, choices) = (ctx.kind, ctx.id, ctx.choices);
    let p = &mut *ctx.props;
    crate::bindings::row(ui, "Name", k, id, ctx.bindings, choices, |ui| {
        ui.text_edit_singleline(&mut p.text);
    });
    crate::bindings::row(ui, "Last message", k, id, ctx.bindings, choices, |ui| {
        ui.text_edit_singleline(&mut p.label);
    });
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
    let initial = Call::new("Text").inline(g.text(&p.text.chars().next().map(|c| c.to_string()).unwrap_or_default()));
    Call::new("ListTile").one_line()
        .arg_call("leading", Call::new("CircleAvatar").arg_call("child", initial))
        .arg_call("title", Call::new("Text").inline(g.bound_text(p, "text", &p.text)).arg("style", style("Title Medium")))
        .arg_call("subtitle", Call::new("Text").inline(g.bound_text(p, "label", &p.label)))
        .arg("trailing", "const Text('12:30')")
        .arg("tileColor", g.bound_color(p, "fill", &p.fill))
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
}
