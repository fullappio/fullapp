//! AI generation: a new design, new screens, changes to a screen, to one layer or to a
//! component. Runs on a background thread with the person's Claude Code or Codex
//! subscription (agents.rs) or their own Anthropic API key; the UI polls the channel.

use std::process::Child;
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex};

use crate::agents::{self, Provider};
use crate::model::{Component, Design, Kind, Node};

pub const DEFAULT_MODEL: &str = "claude-sonnet-5-5";

/// What runs the request.
#[derive(Clone, Debug)]
pub enum Engine {
    Api { key: String, model: String },
    Agent { provider: Provider, path: std::path::PathBuf, model: String },
}

impl Engine {
    pub fn label(&self) -> String {
        match self {
            Engine::Api { .. } => "your API key".into(),
            Engine::Agent { provider, .. } => provider.label().to_string(),
        }
    }
}

/// What is asked.
#[derive(Clone, Debug)]
pub enum Request {
    /// A whole new app in one request (kept for older callers; new apps are planned, then
    /// made screen by screen side by side).
    #[allow(dead_code)]
    NewDesign { prompt: String, desktop: bool },
    /// One or more new screens for the open design.
    NewScreens { prompt: String, desktop: bool },
    /// Change a whole screen.
    EditScreen { prompt: String, desktop: bool, name: String, screen: Node },
    /// Change one layer (and what it holds) inside a screen or a component.
    EditNode { prompt: String, where_: String, node: Node },
    /// Plan a new app: its name, theme, tabs and screens (made side by side afterwards).
    /// `style` fixes the preset theme; `first` names a screen that already exists.
    Plan { prompt: String, desktop: bool, style: Option<String>, first: Option<String>, refs: Vec<std::path::PathBuf> },
    /// One screen of a planned app.
    Page { idea: String, desktop: bool, app: String, name: String, brief: String, nav: Vec<(String, String)>, refs: Vec<std::path::PathBuf> },
    /// A style proposal: the app's main screen in one style direction, on a fixed theme;
    /// `base` + `change` for "More Like This" and "Prompt for Changes".
    Variant { idea: String, desktop: bool, direction: String, theme: crate::theme::Theme, base: Option<Node>, change: Option<String>, refs: Vec<std::path::PathBuf> },
}

pub enum Reply {
    Design { name: String, colors: Vec<(String, String)>, dark: Option<bool>, screens: Vec<(String, Node)> },
    Screens(Vec<(String, Node)>),
    Node(Node),
    Plan { name: String, style: Option<String>, nav: Vec<(String, String)>, screens: Vec<(String, String)> },
    Variant { name: String, root: Node },
}

pub struct Job {
    pub rx: Receiver<Result<Reply, String>>,
    pub started: std::time::Instant,
    pub label: String,
    pub engine: String,
    /// the running agent, so "Stop" can end it
    pub child: Arc<Mutex<Option<Child>>>,
}

impl Job {
    pub fn stop(&self) {
        if let Some(mut c) = self.child.lock().unwrap().take() {
            let _ = c.kill();
        }
    }
}

/// The system prompt of a request (prompts.rs).
pub fn system_for(req: &Request) -> String {
    match req {
        Request::Plan { .. } => crate::prompts::PLAN.to_string(),
        Request::Variant { .. } => crate::prompts::variant(),
        Request::EditNode { .. } => crate::prompts::node_edit(),
        _ => crate::prompts::screen(),
    }
}

/// A theme as the model needs it: fonts, colour tokens, text styles, spacing and corners.
pub fn theme_context(th: &crate::theme::Theme) -> String {
    format!(
        "THEME (fixed: use only these names)\nFonts: primary {}, secondary {}.\nColour tokens: {}.\nText styles: {}.\nSpacing scale: {}.\nCorner radii: {}.",
        th.font_primary,
        th.font_secondary,
        th.light.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", "),
        th.text_styles.iter().map(|(k, t)| format!("{k} {}/{}", t.size, t.weight)).collect::<Vec<_>>().join(", "),
        th.spacing_scale().iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", "),
        th.radius_scale().iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", "),
    )
}

/// The design's theme and components, told to the model so it reuses them.
pub fn design_context(d: &Design, skip_frame: Option<u64>) -> String {
    let mut s = crate::style::guide(d, skip_frame);
    s.push('\n');
    s.push_str("Colour tokens of this design (light): ");
    s.push_str(&d.theme.light.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", "));
    s.push_str(".\nText styles: ");
    s.push_str(&d.theme.text_styles.iter().map(|(k, t)| format!("{k} {}/{}", t.size, t.weight)).collect::<Vec<_>>().join(", "));
    s.push('.');
    if !d.components.is_empty() {
        s.push_str("\nShared components you can place (prefer them when they fit): ");
        s.push_str("{\"type\":\"Component\",\"component\":\"<name>\",\"params\":{\"<param>\":\"<value>\"},\"variant\":{\"<axis>\":\"<option>\"}} — ");
        let list: Vec<String> = d.components.iter().map(component_line).collect();
        s.push_str(&list.join("; "));
        s.push('.');
    }
    s
}

fn component_line(c: &Component) -> String {
    let params: Vec<&str> = c.params.iter().map(|p| p.name.as_str()).collect();
    let axes: Vec<String> = c.axes.iter().map(|a| format!("{}=[{}]", a.name, a.options.join("|"))).collect();
    format!("\"{}\" params({}) variants({})", c.name, params.join(","), axes.join(","))
}

/// Start a request on a background thread.
pub fn start(engine: Engine, req: Request, context: String, components: Vec<Component>, label: String) -> Job {
    let (tx, rx) = channel();
    let child: Arc<Mutex<Option<Child>>> = Arc::new(Mutex::new(None));
    let slot = child.clone();
    let engine_label = engine.label();
    std::thread::spawn(move || {
        let r = run(&engine, &req, &context, &components, &slot).and_then(|text| parse(&req, &text, &components));
        let _ = tx.send(r);
    });
    Job { rx, started: std::time::Instant::now(), label, engine: engine_label, child }
}

fn device(desktop: bool) -> &'static str {
    if desktop {
        "1440x1024 desktop web app screens"
    } else {
        "440x956 phone screens"
    }
}

fn user_message(req: &Request, context: &str, comps: &[Component]) -> String {
    match req {
        Request::NewDesign { prompt, desktop } => format!(
            "Design a new app made of {}. Request: {}\n\nReply {{\"name\": \"<app name>\", \"colors\": {{\"primary\": \"#RRGGBB\", \"on_primary\": ..., \"accent\": ..., \"background\": ..., \"secondary_background\": ..., \"surface\": ..., \"primary_text\": ..., \"secondary_text\": ..., \"outline\": ..., \"divider\": ...}}, \"dark\": false, \"screens\": [{{\"name\": \"<screen name>\", \"root\": <node>}}, ...]}} with the 3 most important screens.",
            device(*desktop),
            prompt
        ),
        Request::NewScreens { prompt, desktop } => format!(
            "{context}\n\nAdd to this design the {} asked for here: {}\n\nReply {{\"screens\": [{{\"name\": \"<screen name>\", \"root\": <node>}}]}} — one screen unless several are asked for.",
            device(*desktop),
            prompt
        ),
        Request::EditScreen { prompt, desktop, name, screen } => format!(
            "{context}\n\nHere is the screen \"{name}\" ({}), as JSON:\n{}\n\nChange it as follows and reply with the whole updated screen as {{\"name\": \"{name}\", \"root\": <node>}}: {}",
            device(*desktop),
            serde_json::to_string(&strip_for_prompt(screen, comps)).unwrap_or_default(),
            prompt
        ),
        Request::EditNode { prompt, where_, node } => format!(
            "{context}\n\nHere is one layer of {where_}, as JSON:\n{}\n\nChange it as follows and reply with the updated layer only, as {{\"node\": <node>}}: {}",
            serde_json::to_string(&strip_for_prompt(node, comps)).unwrap_or_default(),
            prompt
        ),
        Request::Plan { prompt, desktop, style, first, .. } => {
            let styles = match style {
                Some(s) => format!("The style is fixed: \"{s}\" (reply it as \"style\")."),
                None => format!(
                    "Preset themes to choose the style from: {}.",
                    crate::prompts::DIRECTIONS.iter().filter(|d| d.0 == d.1).map(|d| format!("\"{}\" ({})", d.1, d.2)).chain(
                        crate::theme::presets().iter().filter(|p| !crate::prompts::DIRECTIONS.iter().any(|d| d.0 == d.1 && d.1 == p.name)).map(|p| format!("\"{}\"", p.name))
                    ).collect::<Vec<_>>().join("; ")
                ),
            };
            let first = first.as_ref().map(|f| format!("\nIts first screen already exists: \"{f}\". List it first, then the others.")).unwrap_or_default();
            format!("App idea: {prompt}\nScreens: {}.\n{styles}{first}", device(*desktop))
        }
        Request::Page { idea, desktop, app, name, brief, nav, .. } => {
            let tabs = if nav.is_empty() {
                "The app has no bottom navigation.".to_string()
            } else {
                format!(
                    "Bottom navigation of the app, identical on every tab screen: {}. Select the tab of this screen when it is one; screens that are not tabs (details, forms) have a back arrow instead.",
                    nav.iter().map(|(l, i)| format!("{l} ({i})")).collect::<Vec<_>>().join(", ")
                )
            };
            format!(
                "{context}\n\nApp \"{app}\" — idea: {idea}\nDevice: {}.\n{tabs}\n\nDesign the screen \"{name}\": {brief}\n\nReply {{\"name\": \"{name}\", \"root\": <node>}}",
                device(*desktop)
            )
        }
        Request::Variant { idea, desktop, direction, theme, base, change, .. } => {
            let mut s = format!("App idea: {idea}\nDevice: {}.\nStyle direction: {direction}.\n\n{}", device(*desktop), theme_context(theme));
            if let Some(b) = base {
                s.push_str(&format!("\n\nStart from this screen of the same app (keep its content and spirit):\n{}", serde_json::to_string(&strip_for_prompt(b, comps)).unwrap_or_default()));
            }
            match change {
                Some(c) => s.push_str(&format!("\n\nChange asked: {c}")),
                None if base.is_some() => s.push_str("\n\nMake a nearby variation: same style family, a different layout idea and accents."),
                None => {}
            }
            s.push_str("\n\nDesign the app's main screen. Reply {\"name\": \"<style name>\", \"root\": <node>}");
            s
        }
    }
}

/// Smaller JSON for the model: default-valued properties left out, and shared components
/// written by name with their parameters and variant options, as the model must write them.
pub fn strip_for_prompt(n: &Node, comps: &[Component]) -> serde_json::Value {
    if n.kind == Kind::Instance {
        if let Some(c) = comps.iter().find(|c| c.id == n.props.component) {
            let params: serde_json::Map<String, serde_json::Value> = n.props.params.iter().map(|(k, v)| (k.clone(), serde_json::json!(v))).collect();
            let variant: serde_json::Map<String, serde_json::Value> = c
                .axes
                .iter()
                .enumerate()
                .filter_map(|(i, a)| n.props.variant.get(i).and_then(|o| a.options.get(*o)).map(|o| (a.name.clone(), serde_json::json!(o))))
                .collect();
            let mut v = serde_json::json!({"type": "Component", "component": c.name, "params": params, "variant": variant});
            if n.props.width == crate::model::Size::Fill {
                v["width"] = serde_json::json!("fill");
            }
            if !n.children.is_empty() {
                v["children"] = serde_json::Value::Array(n.children.iter().map(|c| strip_for_prompt(c, comps)).collect());
            }
            return v;
        }
    }
    let base = serde_json::to_value(Node::new(n.kind).props).unwrap_or_default();
    let mut v = serde_json::to_value(n).unwrap_or_default();
    if let Some(o) = v.as_object_mut() {
        o.remove("id");
        if let Some(b) = base.as_object() {
            o.retain(|k, val| k == "type" || k == "name" || k == "children" || b.get(k) != Some(val));
        }
        let kids: Vec<serde_json::Value> = n.children.iter().filter(|c| c.name != "$divider").map(|c| strip_for_prompt(c, comps)).collect();
        if kids.is_empty() {
            o.remove("children");
        } else {
            o.insert("children".into(), serde_json::Value::Array(kids));
        }
    }
    v
}

/// The picture formats the AI services read, by file name.
pub fn media_type(p: &std::path::Path) -> Option<&'static str> {
    match p.extension()?.to_str()?.to_lowercase().as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "gif" => Some("image/gif"),
        "webp" => Some("image/webp"),
        _ => None,
    }
}

/// Standard base64 (for pictures sent to the Messages API).
pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

fn run(engine: &Engine, req: &Request, context: &str, comps: &[Component], slot: &Arc<Mutex<Option<Child>>>) -> Result<String, String> {
    let user = user_message(req, context, comps);
    let system = system_for(req);
    // quick tasks think less: proposals, plans and the pages of a new app
    let effort = matches!(req, Request::Variant { .. } | Request::Plan { .. } | Request::Page { .. }).then_some("low");
    // pictures attached on the home page go with the app's plan, pages and proposals
    let refs: Vec<std::path::PathBuf> = match req {
        Request::Plan { refs, .. } | Request::Page { refs, .. } | Request::Variant { refs, .. } => refs.iter().filter(|p| p.exists()).cloned().collect(),
        _ => Vec::new(),
    };
    match engine {
        Engine::Agent { provider, path, model } => agents::ask(*provider, path, model, effort, &system, &user, &refs, slot),
        Engine::Api { key, model } => {
            // the Messages API takes pictures as base64 blocks before the text
            let mut content: Vec<serde_json::Value> = Vec::new();
            for r in &refs {
                if let (Ok(bytes), Some(mt)) = (std::fs::read(r), media_type(r)) {
                    content.push(serde_json::json!({"type": "image", "source": {"type": "base64", "media_type": mt, "data": base64(&bytes)}}));
                }
            }
            let text = if content.is_empty() { user.clone() } else { format!("{user}\n\nThe pictures above are references from the person: follow their look, layout and content (colours still from the theme's tokens).") };
            content.push(serde_json::json!({"type": "text", "text": text}));
            let body = serde_json::json!({
                "model": if model.trim().is_empty() { DEFAULT_MODEL } else { model.trim() },
                "max_tokens": 16000,
                "system": system,
                "messages": [{"role": "user", "content": content}],
            });

            let client = fullapp_kit::http::client().map_err(|error| error.to_string())?;
            let response = client.post("https://api.anthropic.com/v1/messages")
                .header("x-api-key", key.trim())
                .header("anthropic-version", "2023-06-01")
                .json(&body)
                .send()
                .and_then(|response| response.error_for_status())
                .map_err(|error| format!("AI request failed: {}", error.without_url()))?;
            let v: serde_json::Value = response.json().map_err(|error| format!("AI reply unreadable: {}", error.without_url()))?;
            v["content"]
                .as_array()
                .and_then(|a| a.iter().find_map(|c| c["text"].as_str()))
                .map(|s| s.to_string())
                .ok_or_else(|| "AI reply had no text".to_string())
        }
    }
}

fn json_in(text: &str) -> Result<serde_json::Value, String> {
    let start = text.find('{').ok_or("no JSON in the AI reply")?;
    let end = text.rfind('}').unwrap_or(text.len() - 1);
    let body = &text[start..=end.max(start)];
    match serde_json::from_str(body) {
        Ok(v) => Ok(v),
        Err(e) => repair_json(&text[start..]).ok_or_else(|| format!("the AI reply isn't valid JSON: {e}")),
    }
}

/// Mend the slips models make in long JSON: a missing comma between two values, trailing
/// commas, or a reply cut short (then the last complete value is kept and the brackets are
/// closed).
pub fn repair_json(text: &str) -> Option<serde_json::Value> {
    // 1. commas: between "}{", "]{", "}\"", "\"{" and trailing ones before a closer
    let mut s = String::with_capacity(text.len() + 64);
    let chars: Vec<char> = text.chars().collect();
    let mut in_str = false;
    let mut esc = false;
    let mut last_sig: Option<char> = None;
    for (i, &c) in chars.iter().enumerate() {
        if in_str {
            s.push(c);
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == '"' {
                in_str = false;
                last_sig = Some('"');
            }
            continue;
        }
        if c.is_whitespace() {
            s.push(c);
            continue;
        }
        let starts_value = c == '{' || c == '[' || c == '"' || c.is_ascii_digit() || c == '-' || c == 't' || c == 'f' || c == 'n';
        if starts_value && matches!(last_sig, Some('}') | Some(']') | Some('"')) {
            // a value right after a finished value: a missing comma (unless it is a key's
            // colon context, which a '"' followed by ':' would show; keys follow ',' or '{')
            let prev_is_value_end = last_sig != Some('"') || {
                // after a string, a new value only follows if that string was a value
                let before: String = s.trim_end().chars().rev().skip(1).take_while(|ch| *ch != '"').collect();
                let _ = before;
                true
            };
            if prev_is_value_end {
                s.push(',');
            }
        }
        if (c == '}' || c == ']') && last_sig == Some(',') {
            // a trailing comma
            if let Some(pos) = s.rfind(',') {
                s.remove(pos);
            }
        }
        s.push(c);
        if c == '"' {
            in_str = true;
        }
        last_sig = Some(c);
        let _ = i;
    }
    if let Ok(v) = serde_json::from_str(&s) {
        return Some(v);
    }
    // 2. a reply cut short: back off to the end of a complete value and close what is open
    let bytes: Vec<char> = s.chars().collect();
    let mut cuts: Vec<usize> = bytes.iter().enumerate().filter(|(_, c)| **c == '}' || **c == ']').map(|(i, _)| i + 1).collect();
    cuts.reverse();
    for cut in cuts.into_iter().take(400) {
        let head: String = bytes[..cut].iter().collect();
        let mut stack = Vec::new();
        let (mut in_s, mut es) = (false, false);
        for c in head.chars() {
            if in_s {
                if es {
                    es = false;
                } else if c == '\\' {
                    es = true;
                } else if c == '"' {
                    in_s = false;
                }
                continue;
            }
            match c {
                '"' => in_s = true,
                '{' => stack.push('}'),
                '[' => stack.push(']'),
                '}' | ']' => {
                    stack.pop();
                }
                _ => {}
            }
        }
        if in_s {
            continue;
        }
        let closed: String = head.clone() + &stack.iter().rev().collect::<String>();
        if let Ok(v) = serde_json::from_str(&closed) {
            return Some(v);
        }
    }
    None
}

#[cfg(test)]
pub fn parse_for_test(req: &Request, text: &str, comps: &[Component]) -> Result<Reply, String> {
    parse(req, text, comps)
}

fn parse(req: &Request, text: &str, comps: &[Component]) -> Result<Reply, String> {
    let v = json_in(text)?;
    match req {
        Request::NewDesign { .. } => {
            let screens = screens_of(&v, comps)?;
            let colors = v["colors"]
                .as_object()
                .map(|o| o.iter().filter_map(|(k, c)| c.as_str().filter(|c| c.starts_with('#')).map(|c| (k.clone(), c.to_string()))).collect())
                .unwrap_or_default();
            Ok(Reply::Design { name: v["name"].as_str().unwrap_or("New app").to_string(), colors, dark: v["dark"].as_bool(), screens })
        }
        Request::NewScreens { .. } | Request::EditScreen { .. } | Request::Page { .. } => Ok(Reply::Screens(screens_of(&v, comps)?)),
        Request::EditNode { .. } => {
            let nv = if v.get("node").is_some() { v["node"].clone() } else { v };
            Ok(Reply::Node(node_from(&nv, comps)?))
        }
        Request::Plan { .. } => {
            let screens: Vec<(String, String)> = v["screens"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|s| {
                            let n = s["name"].as_str().or_else(|| s.as_str())?.trim().to_string();
                            (!n.is_empty()).then(|| (n, s["brief"].as_str().unwrap_or("").to_string()))
                        })
                        .collect()
                })
                .unwrap_or_default();
            if screens.is_empty() {
                return Err("the AI's plan had no screens".into());
            }
            let nav = v["navigation"]
                .as_array()
                .map(|a| a.iter().filter_map(|t| Some((t["label"].as_str().or_else(|| t.as_str())?.to_string(), t["icon"].as_str().unwrap_or("circle_outlined").to_string()))).collect())
                .unwrap_or_default();
            Ok(Reply::Plan { name: v["name"].as_str().unwrap_or("New app").to_string(), style: v["style"].as_str().map(|s| s.to_string()), nav, screens: screens.into_iter().take(6).collect() })
        }
        Request::Variant { .. } => {
            let (name, root) = screens_of(&v, comps)?.into_iter().next().ok_or("the AI's proposal had no screen")?;
            let name = v["name"].as_str().map(|s| s.to_string()).unwrap_or(name);
            Ok(Reply::Variant { name, root })
        }
    }
}

fn screens_of(v: &serde_json::Value, comps: &[Component]) -> Result<Vec<(String, Node)>, String> {
    let list: Vec<serde_json::Value> = if let Some(a) = v["screens"].as_array() {
        a.clone()
    } else if v.get("root").is_some() {
        vec![v.clone()]
    } else {
        vec![serde_json::json!({"name": "Screen", "root": v})]
    };
    let mut out = Vec::new();
    for s in list {
        let name = s["name"].as_str().unwrap_or("Screen").to_string();
        let mut root = node_from(&s["root"], comps)?;
        if root.kind != Kind::Column {
            let mut wrap = Node::new(Kind::Column);
            wrap.children.push(root);
            root = wrap;
        }
        out.push((name, root));
    }
    if out.is_empty() {
        return Err("the AI reply had no screen".into());
    }
    Ok(out)
}

fn node_from(v: &serde_json::Value, comps: &[Component]) -> Result<Node, String> {
    let filled = with_defaults(v, comps);
    let mut n: Node = serde_json::from_value(filled).map_err(|e| format!("the AI's screen wasn't understood: {e}"))?;
    n.reassign_ids();
    n.walk_mut(&mut |x| {
        if x.name.is_empty() {
            x.name = x.kind.name().to_string();
        }
    });
    Ok(n)
}

/// Kept for the tests and older callers: one screen from a reply.
#[allow(dead_code)]
pub fn parse_reply(text: &str) -> Result<AiResult, String> {
    let v = json_in(text)?;
    let (name, root) = screens_of(&v, &[])?.into_iter().next().ok_or("no screen")?;
    Ok(AiResult { name, root })
}

#[allow(dead_code)]
pub struct AiResult {
    pub name: String,
    pub root: Node,
}

/// A number written as a scale token ("md", "lg"), "full", "16px" or "16".
fn number_of(key: &str, v: &serde_json::Value) -> Option<f64> {
    match v {
        serde_json::Value::Number(n) => n.as_f64(),
        serde_json::Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
        serde_json::Value::String(s) => {
            let t = s.trim().to_lowercase();
            if let Ok(n) = t.trim_end_matches("px").trim().parse::<f64>() {
                return Some(n);
            }
            if t == "full" || t == "pill" || t == "circle" || t == "round" {
                return Some(if key.contains("radius") { 9999.0 } else { 0.0 });
            }
            let scale = if key.contains("radius") { crate::theme::RADII } else { crate::theme::SPACING };
            scale.iter().find(|(n, _)| *n == t).map(|(_, v)| *v as f64)
        }
        _ => None,
    }
}

/// `val` made to fit the type of the field's default `def`; None when it can't.
fn lenient(key: &str, def: &serde_json::Value, val: &serde_json::Value) -> Option<serde_json::Value> {
    use serde_json::Value as V;
    match (def, val) {
        // whole-number fields (max_lines, columns...) take a whole number ("2.0" → 2)
        (V::Number(d), _) if d.is_u64() || d.is_i64() => number_of(key, val).map(|n| if d.is_u64() { serde_json::json!(n.max(0.0).round() as u64) } else { serde_json::json!(n.round() as i64) }),
        (V::Number(_), _) => number_of(key, val).map(|n| serde_json::json!(n)),
        (V::Bool(_), V::Bool(_)) => Some(val.clone()),
        (V::Bool(_), V::String(s)) => match s.trim().to_lowercase().as_str() {
            "true" | "yes" | "on" | "1" => Some(V::Bool(true)),
            "false" | "no" | "off" | "0" => Some(V::Bool(false)),
            _ => None,
        },
        (V::Bool(_), V::Number(n)) => Some(V::Bool(n.as_f64().unwrap_or(0.0) != 0.0)),
        (V::String(_), V::String(_)) => Some(val.clone()),
        (V::String(_), V::Number(n)) => Some(V::String(n.to_string())),
        // padding / margin: [l, t, r, b] from one value, [vertical, horizontal] or four
        (V::Array(d), _) if d.len() == 4 && d.iter().all(|x| x.is_number()) => {
            let nums: Vec<f64> = match val {
                V::Array(a) => a.iter().filter_map(|x| number_of(key, x)).collect(),
                other => number_of(key, other).into_iter().collect(),
            };
            match nums.len() {
                1 => Some(serde_json::json!(vec![nums[0]; 4])),
                2 => Some(serde_json::json!([nums[1], nums[0], nums[1], nums[0]])),
                3 => Some(serde_json::json!([nums[1], nums[0], nums[1], nums[2]])),
                4 => Some(serde_json::json!(nums)),
                _ => None,
            }
        }
        (V::Array(_), V::Array(_)) => Some(val.clone()),
        (V::Array(_), _) => None,
        // sizes ("fill", "hug", numbers) and the rest are read by their own types
        _ => Some(val.clone()),
    }
}

/// Fill each node's missing fields with the defaults of its kind (a Button gets its colours…),
/// and turn component references by name into the design's components.
fn with_defaults(v: &serde_json::Value, comps: &[Component]) -> serde_json::Value {
    let Some(obj) = v.as_object() else { return v.clone() };
    let kind = obj
        .get("type")
        .or_else(|| obj.get("kind"))
        .and_then(|t| t.as_str())
        .map(Kind::from_name)
        .unwrap_or(Kind::Container);
    let mut base = serde_json::to_value(Node::new(kind)).unwrap_or_default();
    if let Some(b) = base.as_object_mut() {
        for (k, val) in obj {
            if k == "children" || k == "kind" {
                continue;
            }
            // models write values in many ways ("lg", "16px", "full", [8, 16], "true"):
            // each is brought to the field's own type, and a value that can't be is dropped
            // so one odd property never loses the whole screen
            match b.get(k) {
                Some(def) => {
                    if let Some(v) = lenient(k, def, val) {
                        b.insert(k.clone(), v);
                    }
                }
                None => {
                    b.insert(k.clone(), val.clone());
                }
            }
        }
        // words models often use for the same thing
        if obj.get("text").is_none() {
            for alias in ["content", "label", "title", "value_text"] {
                if let Some(t) = obj.get(alias).and_then(|v| v.as_str()) {
                    if kind != Kind::Instance {
                        b.insert("text".into(), serde_json::json!(t));
                    }
                    break;
                }
            }
        }
        if kind == Kind::Icon && obj.get("icon").is_none() {
            if let Some(nm) = obj.get("name").and_then(|v| v.as_str()).filter(|s| s.contains('_') || s.chars().all(|c| c.is_ascii_lowercase())) {
                b.insert("icon".into(), serde_json::json!(nm));
            }
        }
        if let Some(sz) = obj.get("size").and_then(|v| v.as_f64()) {
            if matches!(kind, Kind::Icon | Kind::Avatar) && obj.get("font_size").is_none() {
                b.insert("font_size".into(), serde_json::json!(sz));
            }
        }
        if kind == Kind::Instance {
            let comp = match obj.get("component") {
                Some(serde_json::Value::String(name)) => comps.iter().find(|c| c.name.eq_ignore_ascii_case(name) || c.name.to_lowercase().replace(' ', "_") == name.trim_start_matches('@').to_lowercase()),
                Some(serde_json::Value::Number(n)) => comps.iter().find(|c| Some(c.id) == n.as_u64()),
                _ => None,
            };
            match comp {
                Some(c) => {
                    b.insert("component".into(), serde_json::json!(c.id));
                    b.insert("name".into(), serde_json::json!(c.name));
                    if let Some(p) = obj.get("params").and_then(|p| p.as_object()) {
                        let pairs: Vec<serde_json::Value> = p.iter().map(|(k, val)| serde_json::json!([k, val.as_str().map(|s| s.to_string()).unwrap_or_else(|| val.to_string())])).collect();
                        b.insert("params".into(), serde_json::Value::Array(pairs));
                    }
                    let mut choice = c.default_choice();
                    if let Some(vo) = obj.get("variant").and_then(|p| p.as_object()) {
                        for (ai, a) in c.axes.iter().enumerate() {
                            if let Some(want) = vo.get(&a.name).or_else(|| vo.get(&a.name.to_lowercase())) {
                                let w = want.as_str().map(|s| s.to_string()).unwrap_or_else(|| want.to_string());
                                if let Some(oi) = a.options.iter().position(|o| o.eq_ignore_ascii_case(&w)) {
                                    choice[ai] = oi;
                                }
                            }
                        }
                        b.insert("variant".into(), serde_json::json!(choice));
                    } else if !obj.get("variant").map(|x| x.is_array()).unwrap_or(false) {
                        b.insert("variant".into(), serde_json::json!(choice));
                    }
                }
                None => {
                    // an unknown component: keep the layer as an empty box
                    b.insert("type".into(), serde_json::json!("Container"));
                    b.insert("component".into(), serde_json::json!(0));
                }
            }
        }
        let kids: Vec<serde_json::Value> = obj
            .get("children")
            .and_then(|c| c.as_array())
            .map(|a| a.iter().map(|x| with_defaults(x, comps)).collect())
            .unwrap_or_default();
        b.insert("children".into(), serde_json::Value::Array(kids));
        if b.get("type").and_then(|t| t.as_str()) != Some("Container") || kind == Kind::Container {
            b.insert("type".into(), serde_json::Value::String(kind.name().to_string()));
        }
        if let Some(p) = b.get("params") {
            if p.is_object() {
                let pairs: Vec<serde_json::Value> = p.as_object().unwrap().iter().map(|(k, val)| serde_json::json!([k, val.as_str().unwrap_or("")])).collect();
                b.insert("params".into(), serde_json::Value::Array(pairs));
            }
        }
    }
    base
}
