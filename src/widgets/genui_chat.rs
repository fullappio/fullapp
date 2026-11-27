//! GenUI Chat (GenUIChatWidget) in the widget registry (64-genui-chat, FlutterFlow Studio 7.2.44).
//!
//! The panel is the original's: AI Model (Model), System Prompt (Custom System Prompt ⚙ and its note, Thinking
//! Message ⚙, Building Message ⚙), Component Catalog, Functions Catalog and App Event Listeners (their notes), Styling
//! (Background Color #f5f5f5, the widget's Width | Height, Border Radius 12, Padding 16 uniform, Max Message Width,
//! Message Spacing 8.0), User Message Bubble, AI Message Bubble, Send Button, Input Area (White, 24, Padding,
//! Placeholder Text), Welcome Message, Starter Prompts (Add Prompt), Follow-ups, Header, Avatars and Scroll Behavior.
//! Every value is kept in the widget's spec (`ROWS`, their defaults the captures'; the starter prompts one per line
//! in "prompts").
//!
//! The agent (Firebase AI Logic: the model, its system prompt, its catalogs of components and functions, the app
//! events it listens to, its follow-ups) is an online service the export doesn't write; until Firebase is set up the
//! widget has the original's error « GenUI Chat Configuration: Firebase must be configured to use Firebase AI Logic
//! backend ». The canvas and the export (`FullGenUIChat`, widgets.dart) are the chat's look and its local behaviour:
//! the header, the welcome message, the starter prompts, the input; a message sent joins the conversation (auto-scroll
//! and its duration), and the agent's Thinking Message answers it, nothing being sent anywhere.

use super::panel::{Editor, PanelCtx, Row, Section};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node, Project, VarType};
use crate::widget_specs::{self as ws, h, r, F, R};
use egui::Ui;

const K: Kind = Kind::GenUIChat;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::GenUIChat,
    label: "GenUIChatWidget",
    new: |_| {},
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &ROWS,
    title: Some("AI Model"),
    packages: &[],
    stored: &["spec.prompts", "spec.max_width_unit"],
    description: "A chat with an AI agent whose answers can be widgets (GenUI Chat, GenUIChatWidget). The agent (Firebase AI Logic: model, system prompt, catalogs, follow-ups) isn't exported: the export writes the chat's look and local behaviour, «genui_chat» (header, welcome message, starter prompts, input; a message sent joins the conversation and the Thinking Message answers it), 400 high while its height is unset.",
    props: &PROPS,
    rules,
    panel: &PANEL,
    sections: &SECTIONS,
    build: Some(build),
    icon: super::WidgetIcon::new("material", '\u{f3a8}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

/// Model's list (64-genui-chat/02: the default first).
pub const MODELS: [&str; 5] = ["Default (gemini-3-flash-preview)", "gemini-3-pro-preview", "gemini-2.5-flash", "gemini-2.5-pro", "gemini-2.5-flash-lite"];
/// The welcome message's icons (64-genui-chat/09: « Chat bubble (default) ») and their Material names.
pub const WELCOME_ICONS: [(&str, &str); 5] = [("Chat bubble (default)", "chat_bubble_outline"), ("Robot", "smart_toy"), ("Sparkle", "auto_awesome"), ("Lightbulb", "lightbulb_outline"), ("Help", "help_outline")];
/// The header's icons (64-genui-chat/10: « Robot (default) »).
pub const HEADER_ICONS: [(&str, &str); 5] = [("Robot (default)", "smart_toy"), ("Chat bubble", "chat_bubble_outline"), ("Sparkle", "auto_awesome"), ("Support agent", "support_agent"), ("Psychology", "psychology")];
pub const IMAGE_TYPES: [&str; 2] = ["Network", "Asset"];

const fn labels<const N: usize>(icons: [(&'static str, &'static str); N]) -> [&'static str; N] {
    let mut out = [""; N];
    let mut i = 0;
    while i < N { out[i] = icons[i].0; i += 1; }
    out
}
static WELCOME_LABELS: [&str; 5] = labels(WELCOME_ICONS);
static HEADER_LABELS: [&str; 5] = labels(HEADER_ICONS);

/// The accent of the header, the welcome icon and the user's bubbles while unset (64-genui-chat/01: #3C88ED); the
/// header's band (#DFE9F4), the send button (#1F1F1F), the hint (#757575), the welcome's title and subtitle.
pub const ACCENT: u32 = 0xFF3C_88ED;
pub const HEADER_BAND: u32 = 0xFFDF_E9F4;
pub const SEND: u32 = 0xFF1F_1F1F;
pub const HINT: u32 = 0xFF75_7575;
pub const TITLE: u32 = 0xFF1E_1E1E;
pub const SUBTITLE: u32 = 0xFF61_6161;
/// The chat's height while unset (64-genui-chat/01: 400 under the page's top).
pub const HEIGHT: f64 = 400.0;

/// Every setting, its default the original's (64-genui-chat/02…13).
pub static ROWS: [R; 42] = [
    r("Model", "model", F::Choice(&MODELS, "Default (gemini-3-flash-preview)")),
    r("Custom System Prompt", "prompt", F::Long("")),
    r("Thinking Message", "thinking", F::Text("Thinking...")),
    r("Building Message", "building", F::Text("Putting it together...")),
    // Styling.
    h("Background Color", "bg", F::Color("#f5f5f5ff")),
    r("Border Radius", "radius", F::Num(12.0)),
    r("Padding", "padding", F::Pad(16.0, 16.0, 16.0, 16.0)),
    r("Max Message Width", "max_width", F::Opt),
    h("Message Spacing", "spacing", F::Num(8.0)),
    // User Message Bubble.
    h("Background Color", "user_bg", F::Color("")), h("Text Color", "user_text", F::Color("")),
    r("Border Radius", "user_radius", F::Num(16.0)),
    // AI Message Bubble.
    h("Background Color", "ai_bg", F::Color("")), h("Text Color", "ai_text", F::Color("")),
    r("Border Radius", "ai_radius", F::Num(16.0)),
    // Send Button.
    h("Icon Color", "send_icon", F::Color("")), h("Background Color", "send_bg", F::Color("")),
    // Input Area.
    h("Background Color", "input_bg", F::Color("#ffffffff")),
    r("Border Radius", "input_radius", F::Num(24.0)),
    r("Padding", "input_padding", F::Pad(0.0, 0.0, 0.0, 0.0)),
    r("Placeholder Text", "placeholder", F::Text("Type a message...")),
    // Welcome Message.
    r("Show Welcome Message", "welcome", F::Switch(true)),
    r("Title", "welcome_title", F::Text("Start a conversation")).when("welcome"),
    r("Subtitle", "welcome_subtitle", F::Text("Type a message below to begin.")).when("welcome"),
    r("Show Icon", "welcome_icon_on", F::Switch(true)).when("welcome"),
    r("Icon", "welcome_icon", F::Choice(&WELCOME_LABELS, "Chat bubble (default)")).when("welcome&welcome_icon_on"),
    h("Icon Color", "welcome_icon_color", F::Color("")).when("welcome&welcome_icon_on"),
    // Follow-ups.
    r("Suggest Follow-ups", "follow_ups", F::Switch(false)),
    // Header.
    r("Show Header", "header", F::Switch(true)),
    r("Title", "header_title", F::Text("Chat Assistant")).when("header"),
    h("Background Color", "header_bg", F::Color("")).when("header"),
    h("Text Color", "header_text", F::Color("")).when("header"),
    r("Show Icon", "header_icon_on", F::Switch(true)).when("header"),
    r("Icon", "header_icon", F::Choice(&HEADER_LABELS, "Robot (default)")).when("header&header_icon_on"),
    // Avatars.
    r("Show Avatars", "avatars", F::Switch(true)),
    h("Avatar Size", "avatar_size", F::Num(32.0)).when("avatars"),
    r("Image Type", "user_avatar_type", F::Choice(&IMAGE_TYPES, "Network")).when("avatars"), r("Path", "user_avatar", F::Text("")).when("avatars"),
    r("Image Type", "ai_avatar_type", F::Choice(&IMAGE_TYPES, "Network")).when("avatars"), r("Path", "ai_avatar", F::Text("")).when("avatars"),
    // Scroll Behavior.
    r("Auto-scroll to New Messages", "auto_scroll", F::Switch(true)),
    h("Animation Duration (ms)", "scroll_ms", F::Num(300.0)).when("auto_scroll"),
];

/// A row of `ROWS` by its key.
fn row(key: &str) -> R {
    ROWS.iter().find(|r| r.key == key).copied().unwrap_or_else(|| r("", "", F::Note))
}

/// The rows of `keys`, in that order.
fn rows(keys: &[&str]) -> Vec<R> { keys.iter().map(|k| row(k)).collect() }

/// The agent's names of the settings (FullGenUIChat's).
pub static PROPS: [PropSpec; 12] = [
    spec_prop!("model", "Model", PropType::Text, SpecValue::Text, "model", None, "the agent's model (online only); null: Default (gemini-3-flash-preview)"),
    spec_prop!("systemPrompt", "Custom System Prompt", PropType::Text, SpecValue::Text, "prompt", Some("prompt"), "the agent's instructions (online only); null: FlutterFlow's"),
    spec_prop!("thinkingMessage", "Thinking Message", PropType::Text, SpecValue::Text, "thinking", Some("thinking"), "shown while the agent answers; null: Thinking..."),
    spec_prop!("backgroundColor", "Background Color", PropType::Color, SpecValue::Color, "bg", Some("bg"), "the chat's background; null: #F5F5F5"),
    spec_prop!("borderRadius", "Border Radius", PropType::Number, SpecValue::Number, "radius", Some("radius"), "the chat's corners; null: 12"),
    spec_prop!("userBubbleColor", "User Message Bubble Color", PropType::Color, SpecValue::Color, "user_bg", Some("user_bg"), "the user's bubbles; null: the accent blue"),
    spec_prop!("placeholderText", "Placeholder Text", PropType::Text, SpecValue::Text, "placeholder", Some("placeholder"), "the input's hint; null: Type a message..."),
    spec_prop!("showWelcome", "Show Welcome Message", PropType::Bool, SpecValue::Bool, "welcome", None, "the welcome message while the conversation is empty; null: true"),
    spec_prop!("welcomeTitle", "Welcome Title", PropType::Text, SpecValue::Text, "welcome_title", Some("welcome_title"), "null: Start a conversation"),
    spec_prop!("showHeader", "Show Header", PropType::Bool, SpecValue::Bool, "header", None, "the header band; null: true"),
    spec_prop!("headerTitle", "Header Title", PropType::Text, SpecValue::Text, "header_title", Some("header_title"), "null: Chat Assistant"),
    spec_prop!("autoScroll", "Auto-scroll to New Messages", PropType::Bool, SpecValue::Bool, "auto_scroll", None, "null: true"),
];

/// AI Model (WidgetSpec::title): Model.
pub static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(ai_model))];

static PROMPT: [Row; 1] = [Row::Editor(Editor::Custom(system_prompt))];
static COMPONENTS: [Row; 1] = [Row::Editor(Editor::Custom(component_catalog))];
static FUNCTIONS: [Row; 1] = [Row::Editor(Editor::Custom(functions_catalog))];
static EVENTS: [Row; 1] = [Row::Editor(Editor::Custom(app_events))];
static STYLING: [Row; 1] = [Row::Editor(Editor::Custom(styling))];
static USER: [Row; 1] = [Row::Editor(Editor::Custom(user_bubble))];
static AI: [Row; 1] = [Row::Editor(Editor::Custom(ai_bubble))];
static SEND_BUTTON: [Row; 1] = [Row::Editor(Editor::Custom(send_button))];
static INPUT: [Row; 1] = [Row::Editor(Editor::Custom(input_area))];
static WELCOME: [Row; 1] = [Row::Editor(Editor::Custom(welcome))];
static STARTERS: [Row; 1] = [Row::Editor(Editor::Custom(starter_prompts))];
static FOLLOW: [Row; 1] = [Row::Editor(Editor::Custom(follow_ups))];
static HEADER: [Row; 1] = [Row::Editor(Editor::Custom(header))];
static AVATARS: [Row; 1] = [Row::Editor(Editor::Custom(avatars))];
static SCROLL: [Row; 1] = [Row::Editor(Editor::Custom(scroll))];

/// The sections after AI Model (64-genui-chat/02…13).
pub static SECTIONS: [Section; 15] = [
    Section::Titled("System Prompt", "system prompt thinking building message", &PROMPT),
    Section::Titled("Component Catalog", "component catalog", &COMPONENTS),
    Section::Titled("Functions Catalog", "functions catalog action blocks", &FUNCTIONS),
    Section::Titled("App Event Listeners", "app event listeners", &EVENTS),
    Section::Titled("Styling", "styling background color width height border radius padding max message width spacing", &STYLING),
    Section::Titled("User Message Bubble", "user message bubble background text color border radius", &USER),
    Section::Titled("AI Message Bubble", "ai message bubble background text color border radius", &AI),
    Section::Titled("Send Button", "send button icon background color", &SEND_BUTTON),
    Section::Titled("Input Area", "input area background color border radius padding placeholder text", &INPUT),
    Section::Titled("Welcome Message", "welcome message title subtitle icon color", &WELCOME),
    Section::Titled("Starter Prompts", "starter prompts add prompt", &STARTERS),
    Section::Titled("Follow-ups", "follow-ups suggest", &FOLLOW),
    Section::Titled("Header", "header title background text color icon", &HEADER),
    Section::Titled("Avatars", "avatars avatar size user ai image type path", &AVATARS),
    Section::Titled("Scroll Behavior", "scroll behavior auto-scroll animation duration", &SCROLL),
];

fn ai_model(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        lay.y -= 1.0;
        super::fine::spec_rows(ui, lay, ctx, &rows(&["model"]));
        lay.y -= 2.0;
    });
}

/// A text field row of the spec at `lay` (its label ⚙, the field across), `extra` more under it.
fn text_row(ui: &mut Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx, key: &'static str, extra: f32) {
    super::fine::spec_rows(ui, lay, ctx, &rows(&[key]));
    lay.space(extra);
}

/// System Prompt (64-genui-chat/03): Custom System Prompt ⚙ in a 92-high box (« You are a helpful AI assistant
/// that... » while empty) and its note, Thinking Message ⚙, Building Message ⚙ (16 more under each).
fn system_prompt(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, UNDER};
    use egui::{pos2, vec2, Id, Rect};
    fine::body(ui, |ui, lay| {
        fine::label(ui, ctx, lay.x, lay.y, "Custom System Prompt", Some(("prompt", VarType::String)));
        let r = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(lay.w, 92.0));
        if !crate::text_panel::bound_chip(ui, Rect::from_min_size(r.min, vec2(lay.w, fine::FIELD)), (ctx.id, "prompt"), ctx.bindings, "prompt") {
            if let Some(t) = fine::text_box(ui, r, Id::new(("genui-prompt", ctx.id)), &ws::text(ctx.props, K, "prompt"), "You are a helpful AI assistant that...") { ctx.props.spec.insert("prompt".into(), t); }
        }
        lay.y = r.bottom() + 25.0;
        lay.first = false;
        note(ui, lay, "Note: This will be augmented with GenUI surface management instructions.");
        lay.space(15.0);
        text_row(ui, lay, ctx, "thinking", 16.0);
        text_row(ui, lay, ctx, "building", 0.0);
        lay.y -= 2.0;
    });
}

fn component_catalog(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        lay.y -= 1.0;
        note(ui, lay, "No serializable components available. Components with action parameters cannot be used in the catalog.");
        lay.y -= 2.0;
        let _ = ctx;
    });
}

fn functions_catalog(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        lay.y -= 1.0;
        note(ui, lay, "Expose action blocks as functions the AI can call to retrieve data. Selected action blocks must have a return value.");
        lay.space(19.0);
        note(ui, lay, "No action blocks with return values available. Create action blocks with return parameters to expose them as AI functions.");
        lay.y -= 2.0;
        let _ = ctx;
    });
}

fn app_events(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        lay.y -= 1.0;
        note(ui, lay, "When a listened app event fires, a context message is injected into the AI conversation. The AI can then react proactively or use it as background context.");
        lay.space(19.0);
        note(ui, lay, "No LOCAL app events available. Create an app event with LOCAL scope to use as a listener.");
        lay.y -= 2.0;
        let _ = ctx;
    });
}

/// A note of the original's (64-genui-chat/03…05): grey #6A6A6A, 11.5, 14 a line.
fn note(ui: &mut Ui, lay: &mut super::fine::Lay, text: &str) {
    let bottom = crate::setup_kit::paragraph(ui, lay.x, lay.y, lay.w, text, 11.5, egui::Color32::from_rgb(0x6A, 0x6A, 0x6A), 14.0);
    let h = bottom - lay.y;
    lay.next(h);
}

/// A Border Radius row of the spec (`fine::radius_row`).
fn radius(ui: &mut Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx, key: &'static str) {
    let value = ws::opt(ctx.props, K, key);
    let right = lay.x + lay.w;
    if let Some(v) = super::fine::radius_row(ui, lay, ctx, key, value, right) {
        ctx.props.spec.insert(key.into(), v.map(|v| v.to_string()).unwrap_or_default());
    }
}

/// A Padding row of the spec (`fine::padding_row`): uniform first or the four sides.
fn padding(ui: &mut Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx, key: &'static str, uniform: bool) {
    let mut p = ws::pad(ctx.props, K, key);
    let before = p;
    super::fine::padding_row(ui, lay, ctx, "Padding", key, &mut p, uniform);
    if p != before { ctx.props.spec.insert(key.into(), format!("{},{},{},{}", p[0], p[1], p[2], p[3])); }
}

/// Styling (64-genui-chat/04…06): Background Color ⚙ #f5f5f5, the widget's Width ⚙ | Height ⚙, Border Radius 12.0,
/// Padding 16.0 (uniform), Max Message Width ⚙ (PX | %, ∞), Message Spacing ⚙ 8.0.
fn styling(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, ROW};
    fine::body(ui, |ui, lay| {
        fine::spec_rows(ui, lay, ctx, &rows(&["bg"]));
        fine::size_pair(ui, lay, ctx, true);
        radius(ui, lay, ctx, "radius");
        padding(ui, lay, ctx, "padding", true);
        let raw = ws::raw(ctx.props, K, "max_width");
        let mut value = if raw.trim() == "inf" { Some(f32::INFINITY) } else { raw.trim().parse::<f32>().ok() };
        let mut percent = ctx.props.spec.get("max_width_unit").is_some_and(|u| u == "%");
        let (x, w, y) = (lay.x, lay.w, lay.y);
        if fine::size_cell(ui, ctx, x, w, y, "Max Message Width", Some(("max_width", VarType::Double)), &mut value, &mut percent, true) {
            ctx.props.spec.insert("max_width".into(), match value { Some(v) if v.is_infinite() => "inf".into(), Some(v) => v.to_string(), None => String::new() });
            if percent { ctx.props.spec.insert("max_width_unit".into(), "%".into()); } else { ctx.props.spec.remove("max_width_unit"); }
        }
        lay.next(ROW);
        fine::spec_rows(ui, lay, ctx, &rows(&["spacing"]));
        // The original's sections end 2 shorter after a field (64-genui-chat/06…12).
        lay.y -= 2.0;
    });
}

/// A message bubble's section (64-genui-chat/06): Background Color ⚙, Text Color ⚙ (each half wide, alone on its
/// line), Border Radius 16.0.
fn bubble(ui: &mut Ui, ctx: &mut PanelCtx, side: &str) {
    let (bg, text, rad): (&'static str, &'static str, &'static str) = if side == "user" { ("user_bg", "user_text", "user_radius") } else { ("ai_bg", "ai_text", "ai_radius") };
    super::fine::body(ui, |ui, lay| {
        super::fine::spec_rows(ui, lay, ctx, &rows(&[bg]));
        super::fine::spec_rows(ui, lay, ctx, &rows(&[text]));
        radius(ui, lay, ctx, rad);
    });
}

fn user_bubble(ui: &mut Ui, ctx: &mut PanelCtx) { bubble(ui, ctx, "user") }
fn ai_bubble(ui: &mut Ui, ctx: &mut PanelCtx) { bubble(ui, ctx, "ai") }

/// Send Button (64-genui-chat/07): Icon Color ⚙, Background Color ⚙, each alone on its line.
fn send_button(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        super::fine::spec_rows(ui, lay, ctx, &rows(&["send_icon"]));
        super::fine::spec_rows(ui, lay, ctx, &rows(&["send_bg"]));
        lay.y -= 2.0;
    });
}

/// Input Area (64-genui-chat/07, 08): Background Color ⚙ White, Border Radius 24.0, Padding (its four sides),
/// Placeholder Text ⚙.
fn input_area(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        super::fine::spec_rows(ui, lay, ctx, &rows(&["input_bg"]));
        radius(ui, lay, ctx, "input_radius");
        padding(ui, lay, ctx, "input_padding", false);
        super::fine::spec_rows(ui, lay, ctx, &rows(&["placeholder"]));
        lay.y -= 2.0;
    });
}

/// A select of the spec without its chevron (the icons' lists), its label above.
fn icon_select(ui: &mut Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx, key: &'static str, icons: &[(&str, &str)]) {
    use super::fine::{FIELD, ROW, UNDER};
    use egui::{pos2, vec2, Id, Rect};
    if !ws::visible(ctx.props, K, &row(key)) { return; }
    crate::text_panel::label(ui, lay.x, lay.y, "Icon");
    // Its box 4 lower than a field's (64-genui-chat/08, 11).
    let r = Rect::from_min_size(pos2(lay.x, lay.y + UNDER + 4.0), vec2(lay.w, FIELD));
    let labels: Vec<&str> = icons.iter().map(|(l, _)| *l).collect();
    // The default in grey while it stands (64-genui-chat/09, 11).
    let color = if ctx.props.spec.contains_key(key) { super::fine::TEXT } else { super::fine::MUTED };
    if let Some(i) = super::fine::plain_select_in(ui, r, Id::new(("genui-icon", ctx.id, key)), &ws::text(ctx.props, K, key), &labels, color) { ctx.props.spec.insert(key.into(), labels[i].into()); }
    lay.next(ROW + 4.0);
}

/// A switch that opens its section (Show Welcome Message, Show Header, Show Avatars, Auto-scroll): the rows under it
/// 16 further (64-genui-chat/08…13).
fn lead_switch(ui: &mut Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx, key: &'static str) {
    // The switch 37 under the section's title.
    lay.y += 4.0;
    super::fine::spec_rows(ui, lay, ctx, &rows(&[key]));
    if ws::on(ctx.props, K, key) { lay.space(17.0); }
}

/// Welcome Message (64-genui-chat/08, 09): Show Welcome Message, Title ⚙, Subtitle ⚙, Show Icon, Icon, Icon Color ⚙.
fn welcome(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        lead_switch(ui, lay, ctx, "welcome");
        super::fine::spec_rows(ui, lay, ctx, &rows(&["welcome_title", "welcome_subtitle", "welcome_icon_on"]));
        icon_select(ui, lay, ctx, "welcome_icon", &WELCOME_ICONS);
        super::fine::spec_rows(ui, lay, ctx, &rows(&["welcome_icon_color"]));
        lay.y -= 2.0;
    });
}

/// The starter prompts, one per line.
pub fn prompts(p: &crate::model::WidgetProps) -> Vec<String> {
    p.spec.get("prompts").map(|s| s.split('\n').map(String::from).collect()).unwrap_or_default()
}

/// Starter Prompts (64-genui-chat/09): each prompt in its field with × to remove it, then « Add Prompt » in orange.
fn starter_prompts(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, FIELD};
    use egui::{pos2, vec2, Align2, Id, Rect, Sense};
    fine::body(ui, |ui, lay| {
        let mut list = prompts(ctx.props);
        let mut remove = None;
        lay.y -= 4.0;
        for (i, prompt) in list.clone().iter().enumerate() {
            let r = Rect::from_min_size(pos2(lay.x, lay.y), vec2(lay.w - 30.0, FIELD));
            if let Some(t) = fine::text_field(ui, r, Id::new(("genui-prompt-line", ctx.id, i)), prompt, "Prompt") { list[i] = t.replace('\n', " "); }
            let x = Rect::from_center_size(pos2(lay.x + lay.w - 12.0, r.center().y), vec2(22.0, 22.0));
            ui.painter().text(x.center(), Align2::CENTER_CENTER, crate::setup_kit::icon::X.to_string(), crate::setup_kit::lucide(14.0), fine::MUTED);
            if ui.interact(x, Id::new(("genui-prompt-x", ctx.id, i)), Sense::click()).clicked() { remove = Some(i); }
            lay.y += FIELD + 8.0;
        }
        if let Some(i) = remove { list.remove(i); }
        let add = Rect::from_min_size(pos2(lay.x, lay.y + 2.0), vec2(96.0, 28.0));
        let resp = ui.interact(add, Id::new(("genui-add-prompt", ctx.id)), Sense::click());
        if resp.hovered() { ui.painter().rect_filled(add, 6, egui::Color32::from_rgb(0x24, 0x28, 0x2D)); }
        ui.painter().text(pos2(add.left() + 8.0, add.center().y), Align2::LEFT_CENTER, "Add Prompt", crate::setup_kit::semibold(14.0), fine::ORANGE);
        if resp.clicked() { list.push(String::new()); }
        lay.y = add.bottom() + fine::AFTER - 1.0;
        lay.first = false;
        if list != prompts(ctx.props) {
            if list.is_empty() { ctx.props.spec.remove("prompts"); } else { ctx.props.spec.insert("prompts".into(), list.join("\n")); }
        }
    });
}

fn follow_ups(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        lay.y += 4.0;
        super::fine::spec_rows(ui, lay, ctx, &rows(&["follow_ups"]));
        // The section ends as after a field (64-genui-chat/10: 89 from its title to Header's).
        lay.trim = 0.0;
        lay.y -= 1.0;
    });
}

/// Header (64-genui-chat/10, 11): Show Header, Title ⚙, Background Color ⚙, Text Color ⚙, Show Icon, Icon.
fn header(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        lead_switch(ui, lay, ctx, "header");
        super::fine::spec_rows(ui, lay, ctx, &rows(&["header_title"]));
        super::fine::spec_rows(ui, lay, ctx, &rows(&["header_bg"]));
        // Its « Show Icon » apart from the welcome message's (one id each).
        ui.push_id("genui-header", |ui| super::fine::spec_rows(ui, lay, ctx, &rows(&["header_text", "header_icon_on"])));
        icon_select(ui, lay, ctx, "header_icon", &HEADER_ICONS);
        lay.y -= 1.0;
    });
}

/// Avatars (64-genui-chat/11, 12): Show Avatars, Avatar Size ⚙ 32.0, then User Avatar and AI Avatar (Image Type, Path ⚙).
fn avatars(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine;
    use egui::{pos2, Align2};
    fine::body(ui, |ui, lay| {
        lead_switch(ui, lay, ctx, "avatars");
        if !ws::on(ctx.props, K, "avatars") { return; }
        fine::spec_rows(ui, lay, ctx, &rows(&["avatar_size"]));
        for (title, kind_key, path_key) in [("User Avatar", "user_avatar_type", "user_avatar"), ("AI Avatar", "ai_avatar_type", "ai_avatar")] {
            // The title 49 under the field above, regular, Image Type 31 under it (64-genui-chat/11).
            lay.space(17.0);
            ui.painter().text(pos2(lay.x, lay.y), Align2::LEFT_TOP, title, crate::setup_kit::regular(13.0), fine::MUTED);
            lay.y += 31.0;
            let r = row(kind_key);
            let current = ws::text(ctx.props, K, kind_key);
            crate::text_panel::label(ui, lay.x, lay.y, r.label);
            let field = egui::Rect::from_min_size(pos2(lay.x, lay.y + fine::UNDER), egui::vec2(lay.w, fine::FIELD));
            if let Some(i) = fine::select(ui, field, egui::Id::new(("genui-avatar-type", ctx.id, kind_key)), &current, &IMAGE_TYPES) { ctx.props.spec.insert(kind_key.into(), IMAGE_TYPES[i].into()); }
            lay.next(fine::ROW);
            fine::label(ui, ctx, lay.x, lay.y, "Path", Some((path_key, VarType::String)));
            let field = egui::Rect::from_min_size(pos2(lay.x, lay.y + fine::UNDER), egui::vec2(lay.w, fine::FIELD));
            if !crate::text_panel::bound_chip(ui, field, (ctx.id, path_key), ctx.bindings, path_key) {
                if let Some(t) = fine::text_field(ui, field, egui::Id::new(("genui-avatar-path", ctx.id, path_key)), &ws::text(ctx.props, K, path_key), "") { ctx.props.spec.insert(path_key.into(), t); }
            }
            lay.next(fine::ROW);
        }
        lay.y -= 2.0;
    });
}

/// Scroll Behavior (64-genui-chat/13): Auto-scroll to New Messages, Animation Duration (ms) ⚙ 300.0.
fn scroll(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        lead_switch(ui, lay, ctx, "auto_scroll");
        super::fine::spec_rows(ui, lay, ctx, &rows(&["scroll_ms"]));
    });
}

/// The original's error while Firebase isn't set up (64-genui-chat/14).
pub fn rules(p: &Project, _: &Node) -> Vec<(u8, String)> {
    if crate::integrations::firebase_configured(p) { return vec![]; }
    vec![(2, "GenUI Chat Configuration: Firebase must be configured to use Firebase AI Logic backend".into())]
}

/// The Material icon of an icon list's label.
fn icon_of(icons: &[(&str, &'static str)], label: &str) -> &'static str {
    icons.iter().find(|(l, _)| *l == label).map_or(icons[0].1, |(_, n)| *n)
}

/// A number of the spec, its row's default while emptied.
fn num(p: &crate::model::WidgetProps, key: &str) -> f32 {
    ws::opt(p, K, key).unwrap_or_else(|| match row(key).f { F::Num(d) => d, _ => 0.0 })
}

/// Whether a spec value differs from its row's default (or is set from a variable).
fn changed(p: &crate::model::WidgetProps, key: &str) -> bool {
    p.bindings.contains_key(key) || p.spec.get(key).is_some_and(|v| *v != ws::raw(&crate::model::WidgetProps::default(), K, key))
}

/// `FullGenUIChat(…)` on one line: its height, then each setting changed from the original's default (the helper's
/// defaults are those), with the variables set on them (⚙).
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let mut c = Call::new(g.names.genui_chat).one_line();
    if let Some(height) = g.dimension(p, "height", p.height_mode, p.height) { c = c.arg("height", height); }
    if changed(p, "model") {
        let model = ws::text(p, K, "model");
        let name = model.strip_prefix("Default (").and_then(|m| m.strip_suffix(')')).unwrap_or(&model);
        c = c.arg("model", crate::codegen::dart_str(name));
    }
    for (name, key) in [("systemPrompt", "prompt"), ("thinkingMessage", "thinking"), ("buildingMessage", "building"), ("placeholderText", "placeholder"),
        ("welcomeTitle", "welcome_title"), ("welcomeSubtitle", "welcome_subtitle"), ("headerTitle", "header_title")] {
        if changed(p, key) { c = c.arg(name, g.spec_text(p, K, key)); }
    }
    let number = |c: Call, name: &str, key: &str| if changed(p, key) { c.arg(name, format!("{:.1}", g.number(p, key, num(p, key)))) } else { c };
    let color = |c: Call, name: &str, key: &str| if changed(p, key) { c.arg(name, g.spec_color(p, K, key).unwrap_or_else(|| "null".into())) } else { c };
    c = color(c, "backgroundColor", "bg");
    c = number(c, "borderRadius", "radius");
    if changed(p, "padding") { c = c.arg("padding", crate::codegen::edge(&ws::pad(p, K, "padding"))); }
    if changed(p, "max_width") {
        let v = match ws::raw(p, K, "max_width").trim() {
            _ if p.bindings.contains_key("max_width") => format!("{:.1}", g.number(p, "max_width", 0.0f32)),
            "inf" => "double.infinity".into(),
            "" => "null".into(),
            _ if p.spec.get("max_width_unit").is_some_and(|u| u == "%") => format!("MediaQuery.sizeOf(context).width * {:.2}", ws::num(p, K, "max_width") / 100.0),
            _ => format!("{:.1}", ws::num(p, K, "max_width")),
        };
        c = c.arg("maxMessageWidth", v);
    }
    c = number(c, "messageSpacing", "spacing");
    c = color(c, "userBubbleColor", "user_bg");
    c = color(c, "userTextColor", "user_text");
    c = number(c, "userBubbleRadius", "user_radius");
    c = color(c, "aiBubbleColor", "ai_bg");
    c = color(c, "aiTextColor", "ai_text");
    c = number(c, "aiBubbleRadius", "ai_radius");
    c = color(c, "sendIconColor", "send_icon");
    c = color(c, "sendButtonColor", "send_bg");
    c = color(c, "inputColor", "input_bg");
    c = number(c, "inputRadius", "input_radius");
    if changed(p, "input_padding") { c = c.arg("inputPadding", crate::codegen::edge(&ws::pad(p, K, "input_padding"))); }
    for (name, key) in [("showWelcome", "welcome"), ("showWelcomeIcon", "welcome_icon_on"), ("suggestFollowUps", "follow_ups"), ("showHeader", "header"), ("showHeaderIcon", "header_icon_on"), ("showAvatars", "avatars"), ("autoScroll", "auto_scroll")] {
        if changed(p, key) { c = c.arg(name, g.spec_on(p, K, key)); }
    }
    if changed(p, "welcome_icon") { c = c.arg("welcomeIcon", crate::icon_picker::dart(icon_of(&WELCOME_ICONS, &ws::text(p, K, "welcome_icon")))); }
    c = color(c, "welcomeIconColor", "welcome_icon_color");
    let starters = prompts(p);
    if !starters.is_empty() {
        let list: Vec<String> = starters.iter().filter(|s| !s.trim().is_empty()).map(|s| g.text(s)).collect();
        c = c.arg("starterPrompts", format!("[{}]", list.join(", ")));
    }
    c = color(c, "headerColor", "header_bg");
    c = color(c, "headerTextColor", "header_text");
    if changed(p, "header_icon") { c = c.arg("headerIcon", crate::icon_picker::dart(icon_of(&HEADER_ICONS, &ws::text(p, K, "header_icon")))); }
    c = number(c, "avatarSize", "avatar_size");
    for (name, key, kind_key) in [("userAvatar", "user_avatar", "user_avatar_type"), ("aiAvatar", "ai_avatar", "ai_avatar_type")] {
        if changed(p, key) {
            let path = g.spec_text(p, K, key);
            // An asset's path is the project's assets folder's.
            let path = if ws::text(p, K, kind_key) == "Asset" && !p.bindings.contains_key(key) { crate::codegen::dart_str(&format!("assets/images/{}", ws::text(p, K, key).trim_start_matches('/'))) } else { path };
            c = c.arg(name, path);
        }
    }
    c = number(c, "scrollDuration", "scroll_ms");
    c
}

/// `code()` lowered (FullGenUIChat's build in widgets.dart): `Container(height: 400 unless set, clip, color:
/// Background Color, radius 12) › Column(stretch)` of the header (`Container(56, band) › Padding(16, 0) › Row`: the
/// icon 24, 8, the title in 16 semi-bold), the body (`Expanded`: the welcome message centred, its icon 64, 16, its
/// title in 20 bold, 8, its subtitle in 14; in the preview, the messages sent and the Thinking Message), the starter
/// prompts, and the input (`Padding(16, 0, 12, 12) › Container(50, Input Area's colour and radius) › Row`: 16, the
/// placeholder in 16, the send button 32 round, 8).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::geom::{Axis, Edges};
    use crate::layout::prim::{CrossAxisAlignment, FlexSpec, MainAxisSize};
    use crate::layout::text::TextAlign;
    use crate::layout::tree::{BoxShape, Decoration, Paint};
    use crate::layout::{compose, reserved, style};
    let p = &n.props;
    let color_or = |cx: &crate::layout::BuildCx, key: &str, default: u32| match ws::color(p, K, key) { crate::model::ColorRef::None => default, c => cx.color(&c) };
    let span = |text: String, size: f64, weight: u16, color: u32| style::material_span(text, style::BODY_MEDIUM, Some(size), weight, Some(color));
    let resolve = |cx: &crate::layout::BuildCx, key: &str| crate::render::resolve_text(cx.project, cx.rt, &ws::text(p, K, key));
    let mut rows = vec![];
    if ws::on(p, K, "header") {
        let ink = color_or(cx, "header_text", ACCENT);
        let mut parts = vec![];
        if ws::on(p, K, "header_icon_on") {
            parts.push(super::icon::icon_box(cx, icon_of(&HEADER_ICONS, &ws::text(p, K, "header_icon")), 24.0, ink));
            parts.push(compose::sized_box(&mut cx.tree, Some(8.0), None, None));
        }
        let title = reserved::span_text(cx, span(resolve(cx, "header_title"), 16.0, 600, ink), TextAlign::Start, Some(1));
        parts.push(compose::flexible(&mut cx.tree, 1, title));
        let row = compose::flex(&mut cx.tree, FlexSpec { cross_axis_alignment: CrossAxisAlignment::Center, ..FlexSpec::default() }, &parts);
        let band = color_or(cx, "header_bg", HEADER_BAND);
        rows.push(compose::container(&mut cx.tree, compose::ContainerSpec { height: Some(56.0), color: Some(band), padding: Some(Edges::symmetric(16.0, 0.0)), child: Some(row), ..Default::default() }));
    }
    // The body: what was sent in the preview (`Runtime`'s text, the canvas's input line), else the welcome message.
    let live = cx.rt.vals.get(&n.id).filter(|_| cx.preview());
    let sent = live.map(|v| v.text.clone()).filter(|t| !t.is_empty());
    let typing = live.is_some_and(|v| !v.draft.is_empty());
    let pad = ws::pad(p, K, "padding").map(f64::from);
    let edges = Edges::ltrb(pad[0], pad[1], pad[2], pad[3]);
    let body = if let Some(text) = sent {
        let spacing = num(p, "spacing") as f64;
        let avatars = ws::on(p, K, "avatars");
        let size = num(p, "avatar_size") as f64;
        let mut items = vec![];
        for (mine, text) in [(true, text), (false, resolve(cx, "thinking"))] {
            let (bg, ink, radius) = if mine { (color_or(cx, "user_bg", ACCENT), color_or(cx, "user_text", 0xFFFF_FFFF), num(p, "user_radius")) } else { (color_or(cx, "ai_bg", 0xFFFF_FFFF), color_or(cx, "ai_text", 0xDD00_0000), num(p, "ai_radius")) };
            let label = reserved::span_text(cx, span(text, 14.0, 400, ink), TextAlign::Start, None);
            let padded = compose::padding(&mut cx.tree, Edges::symmetric(14.0, 10.0), Some(label));
            let bubble = compose::decorated_box(&mut cx.tree, Decoration { color: Some(bg), border_radius: Some([radius as f64; 4]), ..Decoration::default() }, Some(padded));
            let bubble = compose::flexible(&mut cx.tree, 1, bubble);
            let mut parts = vec![bubble];
            if avatars {
                let glyph = super::icon::icon_box(cx, if mine { "person" } else { "smart_toy" }, size * 0.6, 0xFFFF_FFFF);
                let c = compose::center(&mut cx.tree, Some(glyph));
                let avatar = compose::container(&mut cx.tree, compose::ContainerSpec { width: Some(size), height: Some(size), decoration: Some(Decoration { color: Some(if mine { ACCENT } else { 0xFF9E_9E9E }), shape: BoxShape::Circle, ..Decoration::default() }), child: Some(c), ..Default::default() });
                let gap = compose::sized_box(&mut cx.tree, Some(8.0), None, None);
                if mine { parts.extend([gap, avatar]); } else { parts.splice(0..0, [avatar, gap]); }
            }
            let row = compose::flex(&mut cx.tree, FlexSpec { main_axis_size: MainAxisSize::Max, main_axis_alignment: if mine { crate::layout::prim::MainAxisAlignment::End } else { crate::layout::prim::MainAxisAlignment::Start }, cross_axis_alignment: CrossAxisAlignment::End, ..FlexSpec::default() }, &parts);
            if !items.is_empty() { items.push(compose::sized_box(&mut cx.tree, None, Some(spacing), None)); }
            items.push(row);
        }
        let list = compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Vertical, main_axis_size: MainAxisSize::Min, cross_axis_alignment: CrossAxisAlignment::Stretch, ..FlexSpec::default() }, &items);
        let list = compose::padding(&mut cx.tree, edges, Some(list));
        let list = compose::scroll_view(&mut cx.tree, Axis::Vertical, 0.0, Some(list));
        cx.tree.node_mut(list).origin.flutter = "ListView";
        list
    } else if ws::on(p, K, "welcome") {
        let mut parts = vec![];
        if ws::on(p, K, "welcome_icon_on") {
            let ink = color_or(cx, "welcome_icon_color", ACCENT);
            parts.push(super::icon::icon_box(cx, icon_of(&WELCOME_ICONS, &ws::text(p, K, "welcome_icon")), 64.0, ink));
            parts.push(compose::sized_box(&mut cx.tree, None, Some(16.0), None));
        }
        let title = reserved::span_text(cx, span(resolve(cx, "welcome_title"), 20.0, 700, TITLE), TextAlign::Center, None);
        parts.push(title);
        parts.push(compose::sized_box(&mut cx.tree, None, Some(8.0), None));
        parts.push(reserved::span_text(cx, span(resolve(cx, "welcome_subtitle"), 14.0, 400, SUBTITLE), TextAlign::Center, None));
        let column = compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Vertical, main_axis_size: MainAxisSize::Min, cross_axis_alignment: CrossAxisAlignment::Center, ..FlexSpec::default() }, &parts);
        let padded = compose::padding(&mut cx.tree, edges, Some(column));
        compose::center(&mut cx.tree, Some(padded))
    } else {
        compose::sized_box_shrink(&mut cx.tree, None)
    };
    rows.push(compose::expanded(&mut cx.tree, 1, body));
    // The input.
    let hint = if typing { String::new() } else { resolve(cx, "placeholder") };
    let hint = crate::layout::forms::text(cx, style::material_span(hint, style::BODY_LARGE, Some(16.0), 400, Some(HINT)), TextAlign::Start, Some(1), true, crate::layout::prim::TextOverflow::Ellipsis);
    let hint = compose::expanded(&mut cx.tree, 1, hint);
    // The text field's room: where the preview's input line goes (`Placed::parts`).
    cx.part(n.id, hint);
    let arrow = super::icon::icon_box(cx, "arrow_upward", 18.0, color_or(cx, "send_icon", 0xFFFF_FFFF));
    let arrow = compose::center(&mut cx.tree, Some(arrow));
    let send_bg = color_or(cx, "send_bg", SEND);
    let send = compose::container(&mut cx.tree, compose::ContainerSpec { width: Some(32.0), height: Some(32.0), decoration: Some(Decoration { color: Some(send_bg), shape: BoxShape::Circle, ..Decoration::default() }), child: Some(arrow), ..Default::default() });
    let gap16 = compose::sized_box(&mut cx.tree, Some(16.0), None, None);
    let gap8 = compose::sized_box(&mut cx.tree, Some(8.0), None, None);
    let row = compose::flex(&mut cx.tree, FlexSpec { cross_axis_alignment: CrossAxisAlignment::Center, ..FlexSpec::default() }, &[gap16, hint, send, gap8]);
    let ip = ws::pad(p, K, "input_padding").map(f64::from);
    let input_bg = color_or(cx, "input_bg", 0xFFFF_FFFF);
    let input = compose::container(&mut cx.tree, compose::ContainerSpec { height: Some(50.0), padding: Some(Edges::ltrb(ip[0], ip[1], ip[2], ip[3])), decoration: Some(Decoration { color: Some(input_bg), border_radius: Some([num(p, "input_radius") as f64; 4]), ..Decoration::default() }), child: Some(row), ..Default::default() });
    rows.push(compose::padding(&mut cx.tree, Edges::ltrb(16.0, 0.0, 12.0, 12.0), Some(input)));
    let column = compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Vertical, cross_axis_alignment: CrossAxisAlignment::Stretch, ..FlexSpec::default() }, &rows);
    let radius = num(p, "radius") as f64;
    let clipped = compose::proxy(&mut cx.tree, Paint::Clip { radius: (radius > 0.0).then_some([radius; 4]), oval: false }, Some(column), "ClipRRect");
    let height = cx.dimension(p, "height", p.height_mode, p.height).unwrap_or(HEIGHT);
    let bg = color_or(cx, "bg", 0xFFF5_F5F5);
    compose::container(&mut cx.tree, compose::ContainerSpec { height: Some(height), decoration: Some(Decoration { color: Some(bg), border_radius: Some([radius; 4]), ..Decoration::default() }), child: Some(clipped), ..Default::default() })
}

/// GenUI Chat's look and local behaviour in widgets.dart (`code()` and `build` say the same). The agent (Firebase AI
/// Logic) isn't exported: a message sent joins the conversation and the Thinking Message answers it.
pub const HELPER: &str = r#"
/// GenUI Chat's look: the header, the welcome message, the starter prompts, the conversation and the input. Its
/// agent (Firebase AI Logic) isn't exported: a message sent joins the conversation, the Thinking Message answers.
class «genui_chat» extends StatefulWidget {
  const «genui_chat»({
    super.key,
    this.height,
    this.model = 'gemini-3-flash-preview',
    this.systemPrompt = '',
    this.thinkingMessage = 'Thinking...',
    this.buildingMessage = 'Putting it together...',
    this.backgroundColor = const Color(0xFFF5F5F5),
    this.borderRadius = 12,
    this.padding = const EdgeInsets.all(16),
    this.maxMessageWidth,
    this.messageSpacing = 8,
    this.userBubbleColor,
    this.userTextColor,
    this.userBubbleRadius = 16,
    this.aiBubbleColor,
    this.aiTextColor,
    this.aiBubbleRadius = 16,
    this.sendIconColor,
    this.sendButtonColor,
    this.inputColor = Colors.white,
    this.inputRadius = 24,
    this.inputPadding = EdgeInsets.zero,
    this.placeholderText = 'Type a message...',
    this.showWelcome = true,
    this.welcomeTitle = 'Start a conversation',
    this.welcomeSubtitle = 'Type a message below to begin.',
    this.showWelcomeIcon = true,
    this.welcomeIcon = Icons.chat_bubble_outline,
    this.welcomeIconColor,
    this.starterPrompts = const [],
    this.suggestFollowUps = false,
    this.showHeader = true,
    this.headerTitle = 'Chat Assistant',
    this.headerColor,
    this.headerTextColor,
    this.showHeaderIcon = true,
    this.headerIcon = Icons.smart_toy,
    this.showAvatars = true,
    this.avatarSize = 32,
    this.userAvatar = '',
    this.aiAvatar = '',
    this.autoScroll = true,
    this.scrollDuration = 300,
  });

  /// The chat's height; 400 while unset.
  final double? height;
  /// AI Model, Custom System Prompt, Building Message, Suggest Follow-ups: the agent's, online.
  final String model;
  final String systemPrompt;
  final String thinkingMessage;
  final String buildingMessage;
  final Color? backgroundColor;
  final double borderRadius;
  final EdgeInsetsGeometry padding;
  final double? maxMessageWidth;
  final double messageSpacing;
  final Color? userBubbleColor;
  final Color? userTextColor;
  final double userBubbleRadius;
  final Color? aiBubbleColor;
  final Color? aiTextColor;
  final double aiBubbleRadius;
  final Color? sendIconColor;
  final Color? sendButtonColor;
  final Color? inputColor;
  final double inputRadius;
  final EdgeInsetsGeometry inputPadding;
  final String placeholderText;
  final bool showWelcome;
  final String welcomeTitle;
  final String welcomeSubtitle;
  final bool showWelcomeIcon;
  final IconData welcomeIcon;
  final Color? welcomeIconColor;
  final List<String> starterPrompts;
  final bool suggestFollowUps;
  final bool showHeader;
  final String headerTitle;
  final Color? headerColor;
  final Color? headerTextColor;
  final bool showHeaderIcon;
  final IconData headerIcon;
  final bool showAvatars;
  final double avatarSize;
  final String userAvatar;
  final String aiAvatar;
  final bool autoScroll;
  final double scrollDuration;

  @override
  State<«genui_chat»> createState() => _«genui_chat»State();
}

class _«genui_chat»State extends State<«genui_chat»> {
  static const accent = Color(0xFF3C88ED);
  final controller = TextEditingController();
  final scroll = ScrollController();
  /// (sent by this user, text).
  final List<(bool, String)> messages = [];

  @override
  void dispose() {
    controller.dispose();
    scroll.dispose();
    super.dispose();
  }

  void send(String text) {
    text = text.trim();
    if (text.isEmpty) return;
    setState(() {
      messages.add((true, text));
      // The agent isn't exported: its Thinking Message answers.
      messages.add((false, widget.thinkingMessage));
      controller.clear();
    });
    if (widget.autoScroll) {
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (!scroll.hasClients) return;
        scroll.animateTo(scroll.position.maxScrollExtent, duration: Duration(milliseconds: widget.scrollDuration.round()), curve: Curves.easeOut);
      });
    }
  }

  Widget avatar(bool mine) {
    final path = mine ? widget.userAvatar : widget.aiAvatar;
    final image = path.isEmpty ? null : (path.startsWith('http') ? NetworkImage(path) : AssetImage(path)) as ImageProvider;
    return CircleAvatar(
      radius: widget.avatarSize / 2,
      backgroundColor: mine ? accent : const Color(0xFF9E9E9E),
      backgroundImage: image,
      child: image == null ? Icon(mine ? Icons.person : Icons.smart_toy, size: widget.avatarSize * 0.6, color: Colors.white) : null,
    );
  }

  Widget bubble(BuildContext context, bool mine, String text) {
    final maxWidth = widget.maxMessageWidth ?? MediaQuery.sizeOf(context).width * 0.75;
    final body = Flexible(
      child: Container(
        constraints: BoxConstraints(maxWidth: maxWidth),
        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
        decoration: BoxDecoration(
          color: mine ? (widget.userBubbleColor ?? accent) : (widget.aiBubbleColor ?? Colors.white),
          borderRadius: BorderRadius.circular(mine ? widget.userBubbleRadius : widget.aiBubbleRadius),
        ),
        child: Text(text, style: TextStyle(color: mine ? (widget.userTextColor ?? Colors.white) : (widget.aiTextColor ?? Colors.black87), fontSize: 14)),
      ),
    );
    return Row(
      mainAxisAlignment: mine ? MainAxisAlignment.end : MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.end,
      children: [
        if (widget.showAvatars && !mine) ...[avatar(false), const SizedBox(width: 8)],
        body,
        if (widget.showAvatars && mine) ...[const SizedBox(width: 8), avatar(true)],
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final headerInk = widget.headerTextColor ?? accent;
    return Container(
      height: widget.height ?? 400,
      clipBehavior: Clip.antiAlias,
      decoration: BoxDecoration(color: widget.backgroundColor, borderRadius: BorderRadius.circular(widget.borderRadius)),
      child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
        if (widget.showHeader)
          Container(
            height: 56,
            color: widget.headerColor ?? const Color(0xFFDFE9F4),
            padding: const EdgeInsets.symmetric(horizontal: 16),
            child: Row(children: [
              if (widget.showHeaderIcon) ...[Icon(widget.headerIcon, size: 24, color: headerInk), const SizedBox(width: 8)],
              Flexible(child: Text(widget.headerTitle, maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: headerInk, fontSize: 16, fontWeight: FontWeight.w600))),
            ]),
          ),
        Expanded(
          child: messages.isNotEmpty
              ? ListView.separated(
                  controller: scroll,
                  padding: widget.padding,
                  itemCount: messages.length,
                  separatorBuilder: (_, __) => SizedBox(height: widget.messageSpacing),
                  itemBuilder: (context, i) => bubble(context, messages[i].$1, messages[i].$2),
                )
              : !widget.showWelcome
                  ? const SizedBox.shrink()
                  : Center(
                      child: SingleChildScrollView(
                        padding: widget.padding,
                        child: Column(mainAxisSize: MainAxisSize.min, children: [
                          if (widget.showWelcomeIcon) ...[Icon(widget.welcomeIcon, size: 64, color: widget.welcomeIconColor ?? accent), const SizedBox(height: 16)],
                          Text(widget.welcomeTitle, textAlign: TextAlign.center, style: const TextStyle(color: Color(0xFF1E1E1E), fontSize: 20, fontWeight: FontWeight.bold)),
                          const SizedBox(height: 8),
                          Text(widget.welcomeSubtitle, textAlign: TextAlign.center, style: const TextStyle(color: Color(0xFF616161), fontSize: 14)),
                        ]),
                      ),
                    ),
        ),
        if (messages.isEmpty && widget.starterPrompts.isNotEmpty)
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 0, 12, 8),
            child: Wrap(spacing: 8, runSpacing: 8, children: [
              for (final prompt in widget.starterPrompts) ActionChip(label: Text(prompt), onPressed: () => send(prompt)),
            ]),
          ),
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 0, 12, 12),
          child: Container(
            height: 50,
            padding: widget.inputPadding,
            decoration: BoxDecoration(color: widget.inputColor, borderRadius: BorderRadius.circular(widget.inputRadius)),
            child: Row(children: [
              const SizedBox(width: 16),
              Expanded(
                child: TextField(
                  controller: controller,
                  onSubmitted: send,
                  style: const TextStyle(fontSize: 16),
                  decoration: InputDecoration.collapsed(hintText: widget.placeholderText, hintStyle: const TextStyle(color: Color(0xFF757575), fontSize: 16)),
                ),
              ),
              InkWell(
                onTap: () => send(controller.text),
                customBorder: const CircleBorder(),
                child: Container(
                  width: 32,
                  height: 32,
                  decoration: BoxDecoration(color: widget.sendButtonColor ?? const Color(0xFF1F1F1F), shape: BoxShape.circle),
                  child: Icon(Icons.arrow_upward, size: 18, color: widget.sendIconColor ?? Colors.white),
                ),
              ),
              const SizedBox(width: 8),
            ]),
          ),
        ),
      ]),
    );
  }
}
"#;

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use crate::widget_specs as ws;
    use serde_json::json;

    fn project() -> (Project, u64) {
        let mut p = Project::blank("GenUI");
        let n = Node::new(Kind::GenUIChat);
        let id = n.id;
        p.pages[0].root.children.push(n);
        (p, id)
    }

    /// The original's defaults (64-genui-chat/01…13): named GenUIChatWidget (its tile GenUI Chat), no height of its
    /// own (400 on the canvas), the model, the messages, the styles, the welcome message and the header.
    #[test]
    fn genui_defaults_are_the_originals() {
        let n = Node::new(Kind::GenUIChat);
        assert_eq!((n.display_name(), crate::model::palette_label(Kind::GenUIChat)), ("GenUIChatWidget".to_string(), "GenUI Chat"));
        let p = &n.props;
        let k = Kind::GenUIChat;
        assert_eq!(p.height_mode, crate::model::SizeMode::Auto);
        assert_eq!(ws::text(p, k, "model"), "Default (gemini-3-flash-preview)");
        assert_eq!((ws::text(p, k, "thinking"), ws::text(p, k, "building"), ws::text(p, k, "placeholder")), ("Thinking...".into(), "Putting it together...".into(), "Type a message...".into()));
        assert_eq!(super::super::fine::color_name(&ws::color(p, k, "bg")), "#f5f5f5");
        assert_eq!(super::super::fine::color_name(&ws::color(p, k, "input_bg")), "White");
        assert_eq!(ws::color(p, k, "user_bg"), crate::model::ColorRef::None);
        assert_eq!((ws::num(p, k, "radius"), ws::num(p, k, "spacing"), ws::num(p, k, "user_radius"), ws::num(p, k, "input_radius"), ws::num(p, k, "avatar_size"), ws::num(p, k, "scroll_ms")), (12.0, 8.0, 16.0, 24.0, 32.0, 300.0));
        assert_eq!(ws::pad(p, k, "padding"), [16.0; 4]);
        assert!(ws::on(p, k, "welcome") && ws::on(p, k, "header") && ws::on(p, k, "avatars") && ws::on(p, k, "auto_scroll") && !ws::on(p, k, "follow_ups"));
        assert_eq!((ws::text(p, k, "welcome_title"), ws::text(p, k, "header_title"), ws::text(p, k, "header_icon")), ("Start a conversation".into(), "Chat Assistant".into(), "Robot (default)".into()));
    }

    /// Show Welcome Message, Show Header, Show Icon and Show Avatars show the rows under them only while on.
    #[test]
    fn genui_switches_reveal_their_rows() {
        let mut n = Node::new(Kind::GenUIChat);
        let row = |key: &str| super::row(key);
        assert!(ws::visible(&n.props, Kind::GenUIChat, &row("welcome_title")) && ws::visible(&n.props, Kind::GenUIChat, &row("header_icon")));
        n.props.spec.insert("welcome".into(), "false".into());
        n.props.spec.insert("header_icon_on".into(), "false".into());
        assert!(!ws::visible(&n.props, Kind::GenUIChat, &row("welcome_title")) && !ws::visible(&n.props, Kind::GenUIChat, &row("welcome_icon")));
        assert!(ws::visible(&n.props, Kind::GenUIChat, &row("header_title")) && !ws::visible(&n.props, Kind::GenUIChat, &row("header_icon")));
    }

    /// The settings are saved with the project and read back the same; the agent reads and writes them by name.
    #[test]
    fn genui_settings_save_and_read_back() {
        let (mut p, id) = project();
        let n = p.pages[0].root.find_mut(id).unwrap();
        for (k, v) in [("model", "gemini-2.5-pro"), ("header_title", "Helper"), ("prompts", "Hi\nWhat can you do?"), ("user_bg", "#123456ff"), ("welcome", "false")] {
            n.props.spec.insert(k.into(), v.into());
        }
        let back: Project = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        let n = back.pages[0].root.find(id).unwrap();
        assert_eq!(super::prompts(&n.props), ["Hi", "What can you do?"]);
        assert_eq!(ws::text(&n.props, Kind::GenUIChat, "header_title"), "Helper");
        // Format 5 keeps a kind's own entries only: the prompts are the chat's.
        assert_eq!(crate::widgets::own_only(n).props.spec.get("prompts").map(String::as_str), Some("Hi\nWhat can you do?"));
        let view = crate::ai_builder::compact_node(n);
        assert_eq!((&view["props"]["model"], &view["props"]["headerTitle"], &view["props"]["showWelcome"]), (&json!("gemini-2.5-pro"), &json!("Helper"), &json!(false)));
        let set = |p: &mut Project, props: serde_json::Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "placeholderText": "Ask", "autoScroll": false })).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!(ws::text(&n.props, Kind::GenUIChat, "placeholder"), "Ask");
        assert!(!ws::on(&n.props, Kind::GenUIChat, "auto_scroll"));
    }

    /// The export: a new chat is `FullGenUIChat()` (the helper's defaults are the panel's) in widgets.dart; the
    /// settings changed reach it.
    #[test]
    fn genui_settings_reach_the_export() {
        let (mut p, id) = project();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullGenUIChat(),"), "{code}");
        let widgets = crate::codegen::widgets_file(&p).text;
        assert!(widgets.contains("class FullGenUIChat extends StatefulWidget") && widgets.contains("'Type a message...'") && !widgets.contains("class FullChat "), "{widgets}");
        let n = p.pages[0].root.find_mut(id).unwrap();
        for (k, v) in [("model", "gemini-2.5-pro"), ("thinking", "Hmm..."), ("bg", "#ffffffff"), ("radius", "0"), ("user_bg", "Primary"), ("placeholder", "Ask"), ("header", "false"), ("prompts", "Hi"), ("welcome_icon", "Sparkle"), ("scroll_ms", "150")] {
            n.props.spec.insert(k.into(), v.into());
        }
        n.props.height_mode = crate::model::SizeMode::Fixed;
        n.props.height = 500.0;
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullGenUIChat(height: 500.0, model: 'gemini-2.5-pro', thinkingMessage: 'Hmm...', placeholderText: 'Ask', backgroundColor: Color(0xFFFFFFFF), borderRadius: 0.0, userBubbleColor: context.appColors.primary, showHeader: false, welcomeIcon: Icons.auto_awesome, starterPrompts: ['Hi'], scrollDuration: 150.0),"), "{code}");
    }

    /// Without Firebase, the original's error; the Issues panel names its source.
    #[test]
    fn genui_needs_firebase() {
        let (p, id) = project();
        let n = p.pages[0].root.find(id).unwrap();
        let rules = super::rules(&p, n);
        assert_eq!(rules, vec![(2, "GenUI Chat Configuration: Firebase must be configured to use Firebase AI Logic backend".to_string())]);
        let entry = crate::diagnostics::entry(&p, &crate::diagnostics::Diagnostic { severity: crate::diagnostics::Severity::Error, message: rules[0].1.clone(), at: Some((p.pages[0].id, id)), blocks_export: false, file: None });
        assert_eq!((entry.title.as_str(), entry.message.as_str()), ("GenUI Chat Configuration", "Firebase must be configured to use Firebase AI Logic backend"));
    }
}
