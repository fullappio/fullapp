use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, Project};
use crate::editor::property::widget_specs as ws;
use crate::editor::property::widget_specs::{F, R, h, r};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, spec_prop};

pub(crate) const K: Kind = Kind::GenUIChat;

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
    icon: super::WidgetIcon::new("material", '\u{f3a8}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

pub const MODELS: [&str; 5] = ["Default (gemini-3-flash-preview)", "gemini-3-pro-preview", "gemini-2.5-flash", "gemini-2.5-pro", "gemini-2.5-flash-lite"];

pub const WELCOME_ICONS: [(&str, &str); 5] = [("Chat bubble (default)", "chat_bubble_outline"), ("Robot", "smart_toy"), ("Sparkle", "auto_awesome"), ("Lightbulb", "lightbulb_outline"), ("Help", "help_outline")];

pub const HEADER_ICONS: [(&str, &str); 5] = [("Robot (default)", "smart_toy"), ("Chat bubble", "chat_bubble_outline"), ("Sparkle", "auto_awesome"), ("Support agent", "support_agent"), ("Psychology", "psychology")];

pub const IMAGE_TYPES: [&str; 2] = ["Network", "Asset"];

pub(crate) const fn labels<const N: usize>(icons: [(&'static str, &'static str); N]) -> [&'static str; N] {
    let mut out = [""; N];
    let mut i = 0;
    while i < N { out[i] = icons[i].0; i += 1; }
    out
}

static WELCOME_LABELS: [&str; 5] = labels(WELCOME_ICONS);

static HEADER_LABELS: [&str; 5] = labels(HEADER_ICONS);

pub const ACCENT: u32 = 0xFF3C_88ED;

pub const HEADER_BAND: u32 = 0xFFDF_E9F4;

pub const SEND: u32 = 0xFF1F_1F1F;

pub const HINT: u32 = 0xFF75_7575;

pub const TITLE: u32 = 0xFF1E_1E1E;

pub const SUBTITLE: u32 = 0xFF61_6161;

pub const HEIGHT: f64 = 400.0;

pub static ROWS: [R; 42] = [
    r("Model", "model", F::Choice(&MODELS, "Default (gemini-3-flash-preview)")),
    r("Custom System Prompt", "prompt", F::Long("")),
    r("Thinking Message", "thinking", F::Text("Thinking...")),
    r("Building Message", "building", F::Text("Putting it together...")),
    h("Background Color", "bg", F::Color("#f5f5f5ff")),
    r("Border Radius", "radius", F::Num(12.0)),
    r("Padding", "padding", F::Pad(16.0, 16.0, 16.0, 16.0)),
    r("Max Message Width", "max_width", F::Opt),
    h("Message Spacing", "spacing", F::Num(8.0)),
    h("Background Color", "user_bg", F::Color("")), h("Text Color", "user_text", F::Color("")),
    r("Border Radius", "user_radius", F::Num(16.0)),
    h("Background Color", "ai_bg", F::Color("")), h("Text Color", "ai_text", F::Color("")),
    r("Border Radius", "ai_radius", F::Num(16.0)),
    h("Icon Color", "send_icon", F::Color("")), h("Background Color", "send_bg", F::Color("")),
    h("Background Color", "input_bg", F::Color("#ffffffff")),
    r("Border Radius", "input_radius", F::Num(24.0)),
    r("Padding", "input_padding", F::Pad(0.0, 0.0, 0.0, 0.0)),
    r("Placeholder Text", "placeholder", F::Text("Type a message...")),
    r("Show Welcome Message", "welcome", F::Switch(true)),
    r("Title", "welcome_title", F::Text("Start a conversation")).when("welcome"),
    r("Subtitle", "welcome_subtitle", F::Text("Type a message below to begin.")).when("welcome"),
    r("Show Icon", "welcome_icon_on", F::Switch(true)).when("welcome"),
    r("Icon", "welcome_icon", F::Choice(&WELCOME_LABELS, "Chat bubble (default)")).when("welcome&welcome_icon_on"),
    h("Icon Color", "welcome_icon_color", F::Color("")).when("welcome&welcome_icon_on"),
    r("Suggest Follow-ups", "follow_ups", F::Switch(false)),
    r("Show Header", "header", F::Switch(true)),
    r("Title", "header_title", F::Text("Chat Assistant")).when("header"),
    h("Background Color", "header_bg", F::Color("")).when("header"),
    h("Text Color", "header_text", F::Color("")).when("header"),
    r("Show Icon", "header_icon_on", F::Switch(true)).when("header"),
    r("Icon", "header_icon", F::Choice(&HEADER_LABELS, "Robot (default)")).when("header&header_icon_on"),
    r("Show Avatars", "avatars", F::Switch(true)),
    h("Avatar Size", "avatar_size", F::Num(32.0)).when("avatars"),
    r("Image Type", "user_avatar_type", F::Choice(&IMAGE_TYPES, "Network")).when("avatars"), r("Path", "user_avatar", F::Text("")).when("avatars"),
    r("Image Type", "ai_avatar_type", F::Choice(&IMAGE_TYPES, "Network")).when("avatars"), r("Path", "ai_avatar", F::Text("")).when("avatars"),
    r("Auto-scroll to New Messages", "auto_scroll", F::Switch(true)),
    h("Animation Duration (ms)", "scroll_ms", F::Num(300.0)).when("auto_scroll"),
];

pub(crate) fn row(key: &str) -> R {
    ROWS.iter().find(|r| r.key == key).copied().unwrap_or_else(|| r("", "", F::Note))
}

pub(crate) fn rows(keys: &[&str]) -> Vec<R> { keys.iter().map(|k| row(k)).collect() }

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

pub fn prompts(p: &crate::core::model::WidgetProps) -> Vec<String> {
    p.spec.get("prompts").map(|s| s.split('\n').map(String::from).collect()).unwrap_or_default()
}

pub fn rules(p: &Project, _: &Node) -> Vec<(u8, String)> {
    if crate::setting::integration::firebase_configured(p) { return vec![]; }
    vec![(2, "GenUI Chat Configuration: Firebase must be configured to use Firebase AI Logic backend".into())]
}

pub(crate) fn icon_of(icons: &[(&str, &'static str)], label: &str) -> &'static str {
    icons.iter().find(|(l, _)| *l == label).map_or(icons[0].1, |(_, n)| *n)
}

pub(crate) fn num(p: &crate::core::model::WidgetProps, key: &str) -> f32 {
    ws::opt(p, K, key).unwrap_or_else(|| match row(key).f { F::Num(d) => d, _ => 0.0 })
}

fn changed(p: &crate::core::model::WidgetProps, key: &str) -> bool {
    p.bindings.contains_key(key) || p.spec.get(key).is_some_and(|v| *v != ws::raw(&crate::core::model::WidgetProps::default(), K, key))
}

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let mut c = Call::new(g.names.genui_chat).one_line();
    if let Some(height) = g.dimension(p, "height", p.height_mode, p.height) { c = c.arg("height", height); }
    if changed(p, "model") {
        let model = ws::text(p, K, "model");
        let name = model.strip_prefix("Default (").and_then(|m| m.strip_suffix(')')).unwrap_or(&model);
        c = c.arg("model", crate::export::codegen::dart_str(name));
    }
    for (name, key) in [("systemPrompt", "prompt"), ("thinkingMessage", "thinking"), ("buildingMessage", "building"), ("placeholderText", "placeholder"),
        ("welcomeTitle", "welcome_title"), ("welcomeSubtitle", "welcome_subtitle"), ("headerTitle", "header_title")] {
        if changed(p, key) { c = c.arg(name, g.spec_text(p, K, key)); }
    }
    let number = |c: Call, name: &str, key: &str| if changed(p, key) { c.arg(name, format!("{:.1}", g.number(p, key, num(p, key)))) } else { c };
    let color = |c: Call, name: &str, key: &str| if changed(p, key) { c.arg(name, g.spec_color(p, K, key).unwrap_or_else(|| "null".into())) } else { c };
    c = color(c, "backgroundColor", "bg");
    c = number(c, "borderRadius", "radius");
    if changed(p, "padding") { c = c.arg("padding", crate::export::codegen::edge(&ws::pad(p, K, "padding"))); }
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
    if changed(p, "input_padding") { c = c.arg("inputPadding", crate::export::codegen::edge(&ws::pad(p, K, "input_padding"))); }
    for (name, key) in [("showWelcome", "welcome"), ("showWelcomeIcon", "welcome_icon_on"), ("suggestFollowUps", "follow_ups"), ("showHeader", "header"), ("showHeaderIcon", "header_icon_on"), ("showAvatars", "avatars"), ("autoScroll", "auto_scroll")] {
        if changed(p, key) { c = c.arg(name, g.spec_on(p, K, key)); }
    }
    if changed(p, "welcome_icon") { c = c.arg("welcomeIcon", crate::export::codegen::icon(icon_of(&WELCOME_ICONS, &ws::text(p, K, "welcome_icon")))); }
    c = color(c, "welcomeIconColor", "welcome_icon_color");
    let starters = prompts(p);
    if !starters.is_empty() {
        let list: Vec<String> = starters.iter().filter(|s| !s.trim().is_empty()).map(|s| g.text(s)).collect();
        c = c.arg("starterPrompts", format!("[{}]", list.join(", ")));
    }
    c = color(c, "headerColor", "header_bg");
    c = color(c, "headerTextColor", "header_text");
    if changed(p, "header_icon") { c = c.arg("headerIcon", crate::export::codegen::icon(icon_of(&HEADER_ICONS, &ws::text(p, K, "header_icon")))); }
    c = number(c, "avatarSize", "avatar_size");
    for (name, key, kind_key) in [("userAvatar", "user_avatar", "user_avatar_type"), ("aiAvatar", "ai_avatar", "ai_avatar_type")] {
        if changed(p, key) {
            let path = g.spec_text(p, K, key);
            let path = if ws::text(p, K, kind_key) == "Asset" && !p.bindings.contains_key(key) { crate::export::codegen::dart_str(&format!("assets/images/{}", ws::text(p, K, key).trim_start_matches('/'))) } else { path };
            c = c.arg(name, path);
        }
    }
    c = number(c, "scrollDuration", "scroll_ms");
    c
}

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
    use crate::core::model::{Kind, Node, Project};
    use crate::editor::property::widget_specs as ws;
    use serde_json::json;

    fn project() -> (Project, u64) {
        let mut p = Project::blank("GenUI");
        let n = Node::new(Kind::GenUIChat);
        let id = n.id;
        p.pages[0].root.children.push(n);
        (p, id)
    }

    #[test]
    fn genui_defaults_are_the_originals() {
        let n = Node::new(Kind::GenUIChat);
        assert_eq!((n.display_name(), crate::core::model::palette_label(Kind::GenUIChat)), ("GenUIChatWidget".to_string(), "GenUI Chat"));
        let p = &n.props;
        let k = Kind::GenUIChat;
        assert_eq!(p.height_mode, crate::core::model::SizeMode::Auto);
        assert_eq!(ws::text(p, k, "model"), "Default (gemini-3-flash-preview)");
        assert_eq!((ws::text(p, k, "thinking"), ws::text(p, k, "building"), ws::text(p, k, "placeholder")), ("Thinking...".into(), "Putting it together...".into(), "Type a message...".into()));
        assert_eq!(crate::widget::ui::fine::color_name(&ws::color(p, k, "bg")), "#f5f5f5");
        assert_eq!(crate::widget::ui::fine::color_name(&ws::color(p, k, "input_bg")), "White");
        assert_eq!(ws::color(p, k, "user_bg"), crate::core::model::ColorRef::None);
        assert_eq!((ws::num(p, k, "radius"), ws::num(p, k, "spacing"), ws::num(p, k, "user_radius"), ws::num(p, k, "input_radius"), ws::num(p, k, "avatar_size"), ws::num(p, k, "scroll_ms")), (12.0, 8.0, 16.0, 24.0, 32.0, 300.0));
        assert_eq!(ws::pad(p, k, "padding"), [16.0; 4]);
        assert!(ws::on(p, k, "welcome") && ws::on(p, k, "header") && ws::on(p, k, "avatars") && ws::on(p, k, "auto_scroll") && !ws::on(p, k, "follow_ups"));
        assert_eq!((ws::text(p, k, "welcome_title"), ws::text(p, k, "header_title"), ws::text(p, k, "header_icon")), ("Start a conversation".into(), "Chat Assistant".into(), "Robot (default)".into()));
    }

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
        assert_eq!(crate::widget::own_only(n).props.spec.get("prompts").map(String::as_str), Some("Hi\nWhat can you do?"));
        let view = crate::ai::builder::compact_node(n);
        assert_eq!((&view["props"]["model"], &view["props"]["headerTitle"], &view["props"]["showWelcome"]), (&json!("gemini-2.5-pro"), &json!("Helper"), &json!(false)));
        let set = |p: &mut Project, props: serde_json::Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "placeholderText": "Ask", "autoScroll": false })).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!(ws::text(&n.props, Kind::GenUIChat, "placeholder"), "Ask");
        assert!(!ws::on(&n.props, Kind::GenUIChat, "auto_scroll"));
    }

    #[test]
    fn genui_settings_reach_the_export() {
        let (mut p, id) = project();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullGenUIChat(),"), "{code}");
        let widgets = crate::export::codegen::widgets_file(&p).text;
        assert!(widgets.contains("class FullGenUIChat extends StatefulWidget") && widgets.contains("'Type a message...'") && !widgets.contains("class FullChat "), "{widgets}");
        let n = p.pages[0].root.find_mut(id).unwrap();
        for (k, v) in [("model", "gemini-2.5-pro"), ("thinking", "Hmm..."), ("bg", "#ffffffff"), ("radius", "0"), ("user_bg", "Primary"), ("placeholder", "Ask"), ("header", "false"), ("prompts", "Hi"), ("welcome_icon", "Sparkle"), ("scroll_ms", "150")] {
            n.props.spec.insert(k.into(), v.into());
        }
        n.props.height_mode = crate::core::model::SizeMode::Fixed;
        n.props.height = 500.0;
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullGenUIChat(height: 500.0, model: 'gemini-2.5-pro', thinkingMessage: 'Hmm...', placeholderText: 'Ask', backgroundColor: Color(0xFFFFFFFF), borderRadius: 0.0, userBubbleColor: context.appColors.primary, showHeader: false, welcomeIcon: Icons.auto_awesome, starterPrompts: ['Hi'], scrollDuration: 150.0),"), "{code}");
    }

    #[test]
    fn genui_needs_firebase() {
        let (p, id) = project();
        let n = p.pages[0].root.find(id).unwrap();
        let rules = super::rules(&p, n);
        assert_eq!(rules, vec![(2, "GenUI Chat Configuration: Firebase must be configured to use Firebase AI Logic backend".to_string())]);
        let entry = crate::core::diagnostics::entry(&p, &crate::core::diagnostics::Diagnostic { severity: crate::core::diagnostics::Severity::Error, message: rules[0].1.clone(), at: Some((p.pages[0].id, id)), blocks_export: false, file: None });
        assert_eq!((entry.title.as_str(), entry.message.as_str()), ("GenUI Chat Configuration", "Firebase must be configured to use Firebase AI Logic backend"));
    }
}
