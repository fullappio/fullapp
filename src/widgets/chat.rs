//! ChatPage, GenUIChat and ChatPreview in the widget registry (PLAN_MIGRATION.md, phase 4, family 6).
//!
//! ChatPage (FlutterFlow's chat page) and GenUIChat (a chat with an AI agent whose answers can be widgets) are, in the
//! original, front ends of online services the export can't reproduce offline (RESTE_A_FAIRE.md, « Impossible hors
//! ligne »): ChatPage's FFChatPage runs on FlutterFlow's group chat (FFChatManager over the project's Firebase: Firebase
//! Auth users, the `chats` and `chat_messages` Firestore collections, their streams and the "chat" actions), GenUIChat's
//! FFGenUIChat on an agent of Firebase AI Logic (genui / genui_firebase_ai, a model with function calling, its catalog
//! of components and tools generated from action blocks). None of that is written. What the export writes is the
//! chat's look, the same as the canvas draws: `FFChat` (widgets::dart_helpers::CHAT_HELPER in flutter_flow_widgets.dart) of
//! the stored height, two sample bubbles, the user's in Bubble Color, the message input with the Input hint and a send
//! button in Bubble Color, a GenUI Chat's "✦ AI assistant" header; both settings can come from a variable (⚙). A
//! message sent with the input joins the bubbles on the device only (nothing is sent anywhere).
//!
//! ChatPreview (a chat in a list of chats) is a ListTile: the initial of the name in a CircleAvatar, the name, the last
//! message, the time. The original's FFChatPreview reads all of them from the online chat record (its lastMessageTime
//! formatted by `formattedDate`); here they are settings, each with its ⚙: Name, Last message, Time (a text, "12:30"
//! until set, or a DateTime variable formatted as the original's `formattedDate`: `ffChatTime`,
//! widgets::dart_helpers::CHAT_TIME_HELPER), Tile Color. The initial follows the name's variable.

use super::panel::{Editor, PanelCtx, Row};
use super::{color_from, color_value, from, spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::{style, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node, Project, VarType};
use crate::right::color_field;
use egui::Ui;
use serde_json::json;

pub static CHAT_PAGE: WidgetSpec = WidgetSpec {
    kind: Kind::ChatPage,
    code: |g, n, _| super::Code::Call(chat_page_code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    description: "A FlutterFlow group chat page (ChatPage). The chat service (FlutterFlow's group chat on Firebase) isn't exported: the export writes the chat's look, FFChat of the widget's stored height, with sample bubbles in bubbleColor and a message input with hintText (a message sent there joins the bubbles on the device only).",
    props: &CHAT_PROPS,
    rules: super::no_rules,
    panel: &CHAT_PANEL,
    sections: &[],
    build: Some(build_chat),
};

pub static GEN_UI_CHAT: WidgetSpec = WidgetSpec {
    kind: Kind::GenUIChat,
    code: |g, n, _| super::Code::Call(gen_ui_chat_code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    description: "A chat with an AI agent whose answers can be widgets (GenUI Chat). The agent (Firebase AI Logic) isn't exported: the export writes the chat's look, FFChat(ai: true) of the widget's stored height, with an \"✦ AI assistant\" header, sample bubbles in bubbleColor and a message input with hintText.",
    props: &CHAT_PROPS,
    rules: super::no_rules,
    panel: &CHAT_PANEL,
    sections: &[],
    build: Some(build_chat),
};

pub static PREVIEW: WidgetSpec = WidgetSpec {
    kind: Kind::ChatPreview,
    code: |g, n, _| super::Code::Call(preview_code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    description: "A chat in a list of chats (ChatPreview), exported as a ListTile: the title's initial in a CircleAvatar, the title (Title Medium), the subtitle (the last message), the time (a text, or a DateTime variable formatted as FlutterFlow's chat preview: \"5 minutes ago\", \"3:05 PM\", \"Yesterday\", \"November 17\") and the tileColor.",
    props: &PREVIEW_PROPS,
    rules: super::no_rules,
    panel: &PREVIEW_PANEL,
    sections: &[],
    build: Some(build_preview),
};

// ChatPage and GenUIChat: not `hint` / `fill`, the stored fields (a TextField's hint, a fill), named after what they are.
static CHAT_PROPS: [PropSpec; 2] = [
    PropSpec { name: "hintText", label: "Input hint", ty: PropType::Text, optional: false, help: "the hint of the message input (FFChat's hintText)", binding: Some("hint"),
        fields: &["hint"], get: |p| json!(p.hint), set: |p, v| { p.hint = from("hintText", v)?; Ok(()) } },
    PropSpec { name: "bubbleColor", label: "Bubble Color", ty: PropType::Color, optional: true, help: "the colour of the user's message bubbles and of the send button (FFChat's bubbleColor); null: none",
        binding: Some("fill"), fields: &["fill"], get: |p| color_value(&p.fill), set: |p, v| { p.fill = color_from("bubbleColor", v)?; Ok(()) } },
];

/// The ChatPreview's time while it isn't set (spec "time"): the one every ChatPreview showed before it was a setting.
pub const DEFAULT_TIME: &str = "12:30";

static PREVIEW_PROPS: [PropSpec; 4] = [
    PropSpec { name: "title", label: "Name", ty: PropType::Text, optional: false, help: "the name of the chat (ListTile's title); its first letter is the CircleAvatar's", binding: Some("text"),
        fields: &["text"], get: |p| json!(p.text), set: |p, v| { p.text = from("title", v)?; Ok(()) } },
    PropSpec { name: "subtitle", label: "Last message", ty: PropType::Text, optional: false, help: "the last message (ListTile's subtitle)", binding: Some("label"),
        fields: &["label"], get: |p| json!(p.label), set: |p, v| { p.label = from("subtitle", v)?; Ok(()) } },
    spec_prop!("time", "Time", PropType::Text, SpecValue::Text, "time", Some("chat_time"), "the last message's time (ListTile's trailing text); its variable (⚙) is a DateTime shown as FlutterFlow's chat preview does (\"5 minutes ago\", \"3:05 PM\", \"Yesterday\", \"November 17\"); null: 12:30"),
    PropSpec { name: "tileColor", label: "Tile Color", ty: PropType::Color, optional: true, help: "the ListTile's tileColor (Tile Color); null: transparent", binding: Some("fill"),
        fields: &["fill"], get: |p| color_value(&p.fill), set: |p, v| { p.fill = color_from("tileColor", v)?; Ok(()) } },
];

/// The ChatPage / GenUI Chat Properties section: Input hint, Bubble Color.
static CHAT_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(chat_panel))];

/// The ChatPreview Properties section: Name, Last message, Time, Tile Color.
static PREVIEW_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(preview_panel))];

/// Input hint and Bubble Color, each with its ⚙ (the variables "hint" and "fill" the export reads).
fn chat_panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
    let p = &mut *ctx.props;
    crate::bindings::row_keyed(ui, "Input hint", id, "hint", VarType::String, ctx.bindings, choices, |ui| {
        ui.text_edit_singleline(&mut p.hint);
    });
    crate::bindings::row_keyed(ui, "Bubble Color", id, "fill", VarType::Color, ctx.bindings, choices, |ui| color_field(ui, ("ch", id), &mut p.fill, theme, false));
}

/// Name, Last message, Time and Tile Color, each with its ⚙ (the variables "text", "label", "chat_time" and "fill"
/// the export reads).
fn preview_panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
    let p = &mut *ctx.props;
    crate::bindings::row_keyed(ui, "Name", id, "text", VarType::String, ctx.bindings, choices, |ui| {
        ui.text_edit_singleline(&mut p.text);
    });
    crate::bindings::row_keyed(ui, "Last message", id, "label", VarType::String, ctx.bindings, choices, |ui| {
        ui.text_edit_singleline(&mut p.label);
    });
    crate::bindings::row_keyed(ui, "Time", id, "chat_time", VarType::DateTime, ctx.bindings, choices, |ui| {
        let mut time = time(p).to_string();
        if ui.text_edit_singleline(&mut time).changed() {
            p.spec.insert("time".into(), time);
        }
    });
    crate::bindings::row_keyed(ui, "Tile Color", id, "fill", VarType::Color, ctx.bindings, choices, |ui| color_field(ui, ("cp", id), &mut p.fill, theme, false));
}

/// A ChatPreview's stored time (spec "time"), 12:30 while unset.
pub fn time(p: &crate::model::Props) -> &str {
    p.spec.get("time").map_or(DEFAULT_TIME, String::as_str)
}

/// A ChatPage's look: `FFChat(hintText: …, bubbleColor: …, height: …)`.
pub fn chat_page_code(g: &Gen, n: &Node) -> Call {
    chat_code(g, n, false)
}

/// A GenUIChat's look: `FFChat(ai: true, hintText: …, bubbleColor: …, height: …)`.
pub fn gen_ui_chat_code(g: &Gen, n: &Node) -> Call {
    chat_code(g, n, true)
}

/// `FFChat(…)` on one line: the Input hint and Bubble Color, or their variables, and the stored height.
fn chat_code(g: &Gen, n: &Node, ai: bool) -> Call {
    let p = &n.props;
    let c = Call::new("FFChat").one_line();
    let c = if ai { c.arg("ai", "true") } else { c };
    c.arg("hintText", g.bound_text(p, "hint", &p.hint)).arg("bubbleColor", g.bound_color(p, "fill", &p.fill)).arg("height", format!("{:.1}", p.height))
}

/// The type of the variable a binding reads: its own, or the declared variable's.
fn bound_type(project: &Project, b: &crate::bindings::Binding) -> Option<VarType> {
    b.ty.or_else(|| crate::bindings::declared(project, b).map(|v| v.ty))
}

/// Whether the binding gives a DateTime (not a date already formatted into text by its Format).
fn date_time(project: &Project, b: &crate::bindings::Binding) -> bool {
    bound_type(project, b) == Some(VarType::DateTime) && !b.args.contains_key("format")
}

/// Whether a ChatPreview of the project shows its time from a DateTime variable (flutter_flow_widgets.dart then has
/// `ffChatTime`).
pub fn uses_date_time(project: &Project) -> bool {
    fn walk(project: &Project, n: &Node) -> bool {
        (n.kind == Kind::ChatPreview && n.props.bindings.get("chat_time").is_some_and(|b| date_time(project, b))) || n.children.iter().any(|c| walk(project, c))
    }
    project.pages.iter().map(|p| &p.root).chain(project.components.iter().map(|c| &c.root)).any(|root| walk(project, root))
}

/// The ListTile's trailing time: `const Text('12:30')` for a stored time, `Text(ffChatTime(…))` for a DateTime
/// variable, `Text(…)` for another variable.
fn time_code(g: &Gen, p: &crate::model::Props) -> String {
    match p.bindings.get("chat_time") {
        Some(b) if date_time(g.project, b) => format!("Text(ffChatTime({}))", b.dart(g.project)),
        Some(_) => format!("Text({})", g.bound_text(p, "chat_time", "")),
        None => format!("const Text({})", crate::localization::dart_string(time(p))),
    }
}

/// `ListTile(leading: CircleAvatar(child: Text(…)), title: Text(…, style: …), subtitle: Text(…), trailing: Text(…),
/// tileColor: …)` on one line.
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
        .arg("trailing", time_code(g, p))
        .arg("tileColor", g.bound_color(p, "fill", &p.fill))
}

/// The time the canvas shows: a date ("2026-11-17T15:05:00", "2026-11-17 15:05", a date alone), the value of a
/// DateTime variable, as `ffChatTime` writes it at `now` (seconds since 1970, UTC as the canvas' Current Time);
/// anything else as it is.
pub fn time_label(value: &str, now: i64) -> String {
    let Some(at) = parse_date_time(value) else { return value.to_string() };
    let days = |s: i64| s.div_euclid(86400);
    if at > now - 30 * 60 {
        let seconds = (now - at).max(0);
        return if seconds < 45 { "a moment ago".into() } else if seconds < 90 { "a minute ago".into() } else { format!("{} minutes ago", (seconds as f64 / 60.0).round()) };
    }
    if days(at) == days(now) {
        let (h, m) = (at.rem_euclid(86400) / 3600, at.rem_euclid(3600) / 60);
        return format!("{}:{m:02} {}", if h % 12 == 0 { 12 } else { h % 12 }, if h < 12 { "AM" } else { "PM" });
    }
    if days(at) == days(now) - 1 {
        return "Yesterday".into();
    }
    const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    let (_, month, day) = civil(days(at));
    format!("{} {day}", MONTHS[month as usize - 1])
}

/// "YYYY-MM-DD", then "THH:MM" or " HH:MM", then ":SS" and anything after (fractions, a zone, ignored): seconds since
/// 1970.
fn parse_date_time(s: &str) -> Option<i64> {
    let s = s.trim();
    let num = |a: usize, b: usize| s.get(a..b).filter(|t| t.bytes().all(|c| c.is_ascii_digit())).and_then(|t| t.parse::<i64>().ok());
    if s.get(4..5) != Some("-") || s.get(7..8) != Some("-") {
        return None;
    }
    let (y, mo, d) = (num(0, 4)?, num(5, 7)?, num(8, 10)?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) {
        return None;
    }
    let (h, mi, sec) = match s.get(10..11) {
        None => (0, 0, 0),
        Some("T" | " ") if s.get(13..14) == Some(":") => (num(11, 13)?, num(14, 16)?, if s.get(16..17) == Some(":") { num(17, 19)? } else { 0 }),
        _ => return None,
    };
    // Days from civil (Howard Hinnant's algorithm), the inverse of `civil`.
    let y2 = if mo <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * (if mo > 2 { mo - 3 } else { mo + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some((era * 146097 + doe - 719468) * 86400 + h * 3600 + mi * 60 + sec)
}

/// The (year, month, day) of a day count since 1970-01-01.
fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): a ChatPage's or GenUIChat's FFChat,
/// `Container(height:) › Column(stretch)`: as wide as the room, its stored height; the same box as a stand-in's
/// `Container(height:) › Center` (`embed::stand_in_layout`), its content reserved (the canvas' drawing of the chat).
pub fn build_chat(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    super::embed::stand_in_layout(cx, n, None, Some(n.props.height as f64))
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): `ListTile(leading:, title:, subtitle:,
/// trailing:)`, a two-line tile: as wide as the room, 72 high (material/list_tile.dart `_defaultTileHeight`, Material
/// 3, standard density); reserved.
pub fn build_preview(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::reserved::{self, Dim};
    reserved::rule(cx, n, Dim::Max, Dim::Fixed(72.0))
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
            assert_eq!((&props["hintText"]["bindable"], &props["bubbleColor"]["bindable"]), (&json!("hint"), &json!("fill")));
        }
        let schema = crate::widgets::schema(Kind::ChatPreview).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::PREVIEW_PROPS.len());
        assert_eq!((&props["title"]["default"], &props["subtitle"]["default"], &props["tileColor"]["default"]), (&json!("Sam"), &json!("See you tomorrow!"), &json!("Secondary Background")));
        assert_eq!((&props["title"]["bindable"], &props["tileColor"]["bindable"], &props["time"]["bindable"]), (&json!("text"), &json!("fill"), &json!("chat_time")));
    }

    /// The agent's hint and bubble colour reach a ChatPage's and a GenUIChat's FFChat; a ChatPreview's title, subtitle,
    /// time and tile colour reach its ListTile.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Chats");
        let (chat, genui, preview) = (Node::new(Kind::ChatPage), Node::new(Kind::GenUIChat), Node::new(Kind::ChatPreview));
        let (chat_id, genui_id, preview_id) = (chat.id, genui.id, preview.id);
        p.pages[0].root.children.extend([chat, genui, preview]);
        let set = |p: &mut Project, id: u64, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, chat_id, json!({ "hintText": "Say hi", "bubbleColor": "#123456" })).unwrap();
        set(&mut p, genui_id, json!({ "hintText": "Ask", "bubbleColor": null, "height": 250.0 })).unwrap();
        set(&mut p, preview_id, json!({ "title": "Ada", "subtitle": "It's late", "tileColor": "Primary", "time": "9:41" })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FFChat(hintText: 'Say hi', bubbleColor: Color(0xFF123456), height: 420.0),") && code.contains("FFChat(ai: true, hintText: 'Ask', bubbleColor: Colors.transparent, height: 250.0),"), "{code}");
        assert!(code.contains("ListTile(leading: CircleAvatar(child: Text('A')), title: Text('Ada', style: FlutterFlowTheme.of(context).titleMedium), subtitle: Text('It\\'s late'), trailing: const Text('9:41'), tileColor: FlutterFlowTheme.of(context).primary),"), "{code}");
        let root = &p.pages[0].root;
        let (chat, genui) = (root.find(chat_id).unwrap(), root.find(genui_id).unwrap());
        assert_eq!((chat.props.hint.as_str(), &chat.props.fill), ("Say hi", &crate::model::ColorRef::Custom([0x12, 0x34, 0x56, 0xFF])));
        assert_eq!((genui.props.hint.as_str(), &genui.props.fill), ("Ask", &crate::model::ColorRef::None));
        let view = crate::ai_builder::compact_node(root.find(preview_id).unwrap());
        assert_eq!((&view["props"]["title"], &view["props"]["subtitle"], &view["props"]["tileColor"], &view["props"]["time"]), (&json!("Ada"), &json!("It's late"), &json!("Primary"), &json!("9:41")));
        assert!(!view["props"].as_object().unwrap().contains_key("text"), "{view}");
        let view = crate::ai_builder::compact_node(root.find(chat_id).unwrap());
        assert_eq!((&view["props"]["hintText"], &view["props"]["bubbleColor"]), (&json!("Say hi"), &json!("#123456")));
        let e = set(&mut p, preview_id, json!({ "title": 3 })).unwrap_err();
        assert!(e.contains("\"title\" can't be"), "{e}");
    }

    /// Bug « ChatPage, GenUIChat » of PLAN_MIGRATION.md: the exported box carries the Input hint and the Bubble Color
    /// (or their variables), not a stand-in box naming the chat; flutter_flow_widgets.dart has FFChat, its bubbles and
    /// its input.
    #[test]
    fn a_chat_exports_its_hint_and_bubble_color() {
        let mut p = Project::blank("Chats");
        p.app_state.push(crate::model::Variable::new("prompt", crate::model::VarType::String, "Hello"));
        p.app_state.push(crate::model::Variable::new("tint", crate::model::VarType::Color, "#FF5722"));
        let (mut chat, genui) = (Node::new(Kind::ChatPage), Node::new(Kind::GenUIChat));
        chat.props.bindings.insert("hint".into(), serde_json::from_value(json!({ "source": "AppState", "name": "prompt" })).unwrap());
        chat.props.bindings.insert("fill".into(), serde_json::from_value(json!({ "source": "AppState", "name": "tint" })).unwrap());
        p.pages[0].root.children.extend([chat, genui]);
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(!code.contains("FFEmbed"), "{code}");
        assert!(code.contains("FFChat(hintText: FFAppState().prompt, bubbleColor: FFAppState().tint, height: 420.0),"), "{code}");
        assert!(code.contains("FFChat(ai: true, hintText: 'Ask me anything...', bubbleColor: FlutterFlowTheme.of(context).primary, height: 420.0),"), "{code}");
        let widgets = crate::codegen::widgets_file(&p).text;
        assert!(widgets.contains("import 'flutter_flow_theme.dart';\n") && widgets.contains("class FFChat extends StatefulWidget"), "{widgets}");
        assert!(widgets.contains("InputDecoration.collapsed(hintText: widget.hintText") && widgets.contains("color: mine ? bubble : theme.secondaryBackground"), "{widgets}");
        p.pages[0].root.children.clear();
        assert!(!crate::codegen::widgets_file(&p).text.contains("FFChat"));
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

    /// Bug « ChatPreview » of PLAN_MIGRATION.md: the time isn't always 12:30. A stored time is written as it is, a
    /// DateTime variable through `ffChatTime` (the original's formattedDate, in flutter_flow_widgets.dart then), a
    /// String variable as it is; an unset time stays 12:30.
    #[test]
    fn a_preview_time_comes_from_its_setting() {
        let mut p = Project::blank("Chats");
        p.app_state.push(crate::model::Variable::new("sentAt", crate::model::VarType::DateTime, ""));
        p.app_state.push(crate::model::Variable::new("label", crate::model::VarType::String, "now"));
        let (plain, mut stored, mut dated, mut text) = (Node::new(Kind::ChatPreview), Node::new(Kind::ChatPreview), Node::new(Kind::ChatPreview), Node::new(Kind::ChatPreview));
        stored.props.spec.insert("time".into(), "Mon".into());
        dated.props.bindings.insert("chat_time".into(), serde_json::from_value(json!({ "source": "AppState", "name": "sentAt" })).unwrap());
        text.props.bindings.insert("chat_time".into(), serde_json::from_value(json!({ "source": "AppState", "name": "label" })).unwrap());
        p.pages[0].root.children.extend([plain, stored, text]);
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("trailing: const Text('12:30'),") && code.contains("trailing: const Text('Mon'),") && code.contains("trailing: Text(FFAppState().label),"), "{code}");
        assert!(!crate::codegen::widgets_file(&p).text.contains("ffChatTime"));
        p.pages[0].root.children.push(dated);
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("trailing: Text(ffChatTime(FFAppState().sentAt)),"), "{code}");
        let widgets = crate::codegen::widgets_file(&p).text;
        assert!(widgets.contains("import 'package:intl/intl.dart' show DateFormat;\n") && widgets.contains("String ffChatTime(DateTime? dateTime) {"), "{widgets}");
    }

    /// The canvas shows a DateTime as `ffChatTime` does, anything else as it is.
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
