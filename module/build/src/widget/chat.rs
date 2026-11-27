use crate::core::bindings::BindingDart;
use crate::export::codegen::{Gen, style};
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, Project, VarType};
use serde_json::json;
use super::{PropSpec, PropType, SpecValue, WidgetSpec, color_from, color_value, from, spec_prop};

pub static CHAT_PAGE: WidgetSpec = WidgetSpec {
    kind: Kind::ChatPage,
    label: "ChatPage",
    new: new_chat_page_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(chat_page_code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A FlutterFlow group chat page (ChatPage). The chat service (FlutterFlow's group chat on Firebase) isn't exported: the export writes the chat's look, «chat» of the widget's stored height, with sample bubbles in bubbleColor and a message input with hintText (a message sent there joins the bubbles on the device only).",
    props: &CHAT_PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("material", '\u{e154}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_chat_page_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fill;
    p.height_mode = SizeMode::Fixed;
    p.height = 420.0;
    *p.fill_mut() = ColorRef::theme("Primary");
    *p.hint_mut() = "Type message here".into();
}

pub static PREVIEW: WidgetSpec = WidgetSpec {
    kind: Kind::ChatPreview,
    label: "ChatPreview",
    new: new_chat_preview_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(preview_code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A chat in a list of chats (ChatPreview), exported as a ListTile: the title's initial in a CircleAvatar, the title (Title Medium), the subtitle (the last message), the time (a text, or a DateTime variable formatted as FlutterFlow's chat preview: \"5 minutes ago\", \"3:05 PM\", \"Yesterday\", \"November 17\") and the tileColor.",
    props: &PREVIEW_PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("material", '\u{ef44}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_chat_preview_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fill;
    *p.text_mut() = "Sam".into();
    *p.label_mut() = "See you tomorrow!".into();
    *p.fill_mut() = ColorRef::theme("Secondary Background");
}

pub(crate) static CHAT_PROPS: [PropSpec; 2] = [
    PropSpec { name: "hintText", label: "Input hint", ty: PropType::Text, optional: false, help: "the hint of the message input («chat»'s hintText)", binding: Some("hint"),
        fields: &["hint"], get: |p| json!(p.hint()), set: |p, v| { *p.hint_mut() = from("hintText", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "bubbleColor", label: "Bubble Color", ty: PropType::Color, optional: true, help: "the colour of the user's message bubbles and of the send button («chat»'s bubbleColor); null: none",
        binding: Some("fill"), fields: &["fill"], get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("bubbleColor", v)?; Ok(()) }, ff: None, dart: None },
];

pub const DEFAULT_TIME: &str = "12:30";

pub(crate) static PREVIEW_PROPS: [PropSpec; 4] = [
    PropSpec { name: "title", label: "Name", ty: PropType::Text, optional: false, help: "the name of the chat (ListTile's title); its first letter is the CircleAvatar's", binding: Some("text"),
        fields: &["text"], get: |p| json!(p.text()), set: |p, v| { *p.text_mut() = from("title", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "subtitle", label: "Last message", ty: PropType::Text, optional: false, help: "the last message (ListTile's subtitle)", binding: Some("label"),
        fields: &["label"], get: |p| json!(p.label()), set: |p, v| { *p.label_mut() = from("subtitle", v)?; Ok(()) }, ff: None, dart: None },
    spec_prop!("time", "Time", PropType::Text, SpecValue::Text, "time", Some("chat_time"), "the last message's time (ListTile's trailing text); its variable (⚙) is a DateTime shown as FlutterFlow's chat preview does (\"5 minutes ago\", \"3:05 PM\", \"Yesterday\", \"November 17\"); null: 12:30"),
    PropSpec { name: "tileColor", label: "Tile Color", ty: PropType::Color, optional: true, help: "the ListTile's tileColor (Tile Color); null: transparent", binding: Some("fill"),
        fields: &["fill"], get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("tileColor", v)?; Ok(()) }, ff: None, dart: None },
];

pub fn time(p: &crate::core::model::WidgetProps) -> &str {
    p.spec.get("time").map_or(DEFAULT_TIME, String::as_str)
}

pub(crate) fn chat_page_code(g: &Gen, n: &Node) -> Call {
    chat_code(g, n, false)
}

fn chat_code(g: &Gen, n: &Node, ai: bool) -> Call {
    let p = &n.props;
    let c = Call::new(g.names.chat).one_line();
    let c = if ai { c.arg("ai", "true") } else { c };
    c.arg("hintText", g.bound_text(p, "hint", p.hint())).arg("bubbleColor", g.bound_color(p, "fill", p.fill())).arg("height", format!("{:.1}", p.height))
}

fn bound_type(project: &Project, b: &crate::core::bindings::Binding) -> Option<VarType> {
    b.ty.or_else(|| crate::core::bindings::declared(project, b).map(|v| v.ty))
}

pub(crate) fn date_time(project: &Project, b: &crate::core::bindings::Binding) -> bool {
    bound_type(project, b) == Some(VarType::DateTime) && !b.args.contains_key("format")
}

pub fn uses_date_time(project: &Project) -> bool {
    fn walk(project: &Project, n: &Node) -> bool {
        (n.kind == Kind::ChatPreview && n.props.bindings.get("chat_time").is_some_and(|b| date_time(project, b))) || n.children.iter().any(|c| walk(project, c))
    }
    project.roots().into_iter().any(|root| walk(project, root))
}

fn time_code(g: &Gen, p: &crate::core::model::WidgetProps) -> String {
    match p.bindings.get("chat_time") {
        Some(b) if date_time(g.project, b) => format!("Text({chat_time}({}))", b.dart(g.project), chat_time = g.names.chat_time),
        Some(_) => format!("Text({})", g.bound_text(p, "chat_time", "")),
        None => format!("const Text({})", crate::localization::dart_string(time(p))),
    }
}

pub(crate) fn preview_code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let initial = match crate::core::bindings::dart_value(g.project, p, "text") {
        Some(v) => Call::new("Text").inline(format!("({v}).toString().characters.take(1).toString()")),
        None => Call::new("Text").inline(g.text(&p.text().chars().next().map(|c| c.to_string()).unwrap_or_default())),
    };
    Call::new("ListTile").one_line()
        .arg_call("leading", Call::new("CircleAvatar").arg_call("child", initial))
        .arg_call("title", Call::new("Text").inline(g.bound_text(p, "text", p.text())).arg("style", style("Title Medium")))
        .arg_call("subtitle", Call::new("Text").inline(g.bound_text(p, "label", p.label())))
        .arg("trailing", time_code(g, p))
        .arg("tileColor", g.bound_color(p, "fill", p.fill()))
}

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

pub(crate) fn parse_date_time(s: &str) -> Option<i64> {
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
    let y2 = if mo <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * (if mo > 2 { mo - 3 } else { mo + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some((era * 146097 + doe - 719468) * 86400 + h * 3600 + mi * 60 + sec)
}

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
