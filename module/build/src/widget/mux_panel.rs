use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, Project};
use crate::editor::property::widget_specs as ws;
use crate::editor::property::widget_specs::{F, R, h, r};
use super::{PropSpec, PropType, SpecValue, spec_prop};

pub(crate) const K: Kind = Kind::MuxBroadcast;

pub const LATENCY: [&str; 3] = ["Standard", "Reduced", "Low"];

pub const AUDIO: [&str; 2] = ["Mono", "Stereo"];

pub const WEIGHTS: [&str; 9] = ["100 - Thin", "200 - Extra Light", "300 - Light", "400 - Normal", "500 - Medium", "600 - Semi Bold", "700 - Bold", "800 - Extra Bold", "900 - Black"];

const RED: &str = "#e15334ff";

const SHADE: &str = "#0000008a";

pub static ROWS: [R; 35] = [
    r("Show Streaming View", "show_streaming", F::Switch(false)),
    r("Broadcast Latency", "latency", F::Choice(&LATENCY, "Standard")),
    r("Broadcast Audio Channel", "audio", F::Choice(&AUDIO, "Stereo")),
    r("Border Radius", "radius", F::Opt),
    h("Width", "start_w", F::Num(160.0)), h("Height", "start_h", F::Num(50.0)),
    h("Fill Color", "start_fill", F::Color("Primary")), h("Elevation", "start_elevation", F::Num(0.0)),
    h("Border Color", "start_border", F::Color("#00000000")), h("Border Width", "start_border_w", F::Num(1.0)),
    r("Border Radius", "start_radius", F::Num(40.0)),
    r("Text", "start_text", F::Text("Start Stream")),
    h("Font Size", "start_text_size", F::Num(16.0)), h("Text Color", "start_text_color", F::Color("#ffffffff")),
    r("Font Weight", "start_text_weight", F::Choice(&WEIGHTS, "600 - Semi Bold")),
    r("Icon", "start_icon", F::Icon("play_arrow_rounded")),
    h("Icon Size", "start_icon_size", F::Num(24.0)), h("Icon Color", "start_icon_color", F::Color("#ffffffff")),
    r("Icon", "stop_icon", F::Icon("stop_rounded")),
    h("Icon Size", "stop_icon_size", F::Num(30.0)), h("Icon Color", "stop_icon_color", F::Color("#ffffffff")),
    h("Background Color", "stop_bg", F::Color(RED)),
    r("Icon", "flip_icon", F::Icon("flip_camera_android")),
    h("Icon Size", "flip_icon_size", F::Num(24.0)), h("Icon Color", "flip_icon_color", F::Color("#ffffffff")),
    h("Background Color", "flip_bg", F::Color(SHADE)),
    h("Font Size", "live_text_size", F::Num(16.0)), h("Text Color", "live_text_color", F::Color(RED)),
    r("Font Weight", "live_text_weight", F::Choice(&WEIGHTS, "500 - Medium")),
    h("Background Color", "live_bg", F::Color(SHADE)), h("Icon Color", "live_icon_color", F::Color(RED)),
    h("Font Size", "duration_text_size", F::Num(16.0)), h("Text Color", "duration_text_color", F::Color(RED)),
    r("Font Weight", "duration_text_weight", F::Choice(&WEIGHTS, "500 - Medium")),
    h("Background Color", "duration_bg", F::Color(SHADE)),
];

pub(crate) fn rows(keys: &[&str]) -> Vec<R> {
    keys.iter().filter_map(|k| ROWS.iter().find(|r| r.key == *k).copied()).collect()
}

pub static PROPS: [PropSpec; 10] = [
    spec_prop!("showStreamingView", "Show Streaming View", PropType::Bool, SpecValue::Bool, "show_streaming", None, "the builder shows the stream's view (Live, the time on air, the stop button) instead of the start button; the app starts on the start button"),
    spec_prop!("broadcastLatency", "Broadcast Latency", PropType::Choice(&["standard", "reduced", "low"]), SpecValue::Choice(&[("Standard", "standard"), ("Reduced", "reduced"), ("Low", "low")]), "latency", None, "Mux's latency mode (online only); null: standard"),
    spec_prop!("audioChannel", "Broadcast Audio Channel", PropType::Choice(&["mono", "stereo"]), SpecValue::Choice(&[("Mono", "mono"), ("Stereo", "stereo")]), "audio", None, "Mux's audio channels (online only); null: stereo"),
    spec_prop!("borderRadius", "Border Radius", PropType::Number, SpecValue::Number, "radius", Some("radius"), "the broadcast's corners; null: none"),
    spec_prop!("startButtonColor", "Start Button Fill Color", PropType::Color, SpecValue::Color, "start_fill", Some("start_fill"), "the start button's colour; null: Primary"),
    spec_prop!("startButtonText", "Start Button Text", PropType::Text, SpecValue::Text, "start_text", Some("start_text"), "the start button's text; null: Start Stream"),
    spec_prop!("startButtonIcon", "Start Button Icon", PropType::Text, SpecValue::Text, "start_icon", Some("start_icon"), "the start button's Material icon; null: play_arrow_rounded; \"\": none"),
    spec_prop!("stopButtonIcon", "Stop Button Icon", PropType::Text, SpecValue::Text, "stop_icon", Some("stop_icon"), "the stop button's Material icon; null: stop_rounded"),
    spec_prop!("stopButtonColor", "Stop Button Background Color", PropType::Color, SpecValue::Color, "stop_bg", Some("stop_bg"), "the stop button's colour; null: #E15334"),
    spec_prop!("liveTextColor", "Live Text Color", PropType::Color, SpecValue::Color, "live_text_color", Some("live_text_color"), "« Live »'s colour; null: #E15334"),
];

pub fn palette_defaults(node: &mut Node) {
    node.props.flex = 1;
    node.props.flexible = false;
}

pub fn rules(p: &Project, _: &Node) -> Vec<(u8, String)> {
    if crate::core::project_setting::mux::ENABLED.on(p) { return vec![]; }
    vec![(2, "Mux Broadcast Config: Mux Broadcast must be enabled in the project settings.".into())]
}

pub(crate) fn weight(p: &crate::core::model::WidgetProps, key: &str) -> u16 {
    ws::text(p, K, key).split(' ').next().and_then(|w| w.parse().ok()).unwrap_or(400)
}

fn changed_number(g: &Gen, p: &crate::core::model::WidgetProps, key: &str) -> Option<String> {
    if p.bindings.contains_key(key) { return Some(format!("{:.1}", g.number(p, key, 0.0f32))); }
    let v = ws::opt(p, K, key)?;
    let default = ROWS.iter().find(|r| r.key == key).and_then(|r| match r.f { F::Num(d) => Some(d), _ => None });
    (Some(v) != default).then(|| format!("{v:.1}"))
}

fn changed_color(g: &Gen, p: &crate::core::model::WidgetProps, key: &str) -> Option<String> {
    if !p.bindings.contains_key(key) && !p.spec.contains_key(key) { return None; }
    Some(g.spec_color(p, K, key).unwrap_or_else(|| "Colors.transparent".into()))
}

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let mut c = Call::new(g.names.mux_broadcast).one_line();
    if let Some(height) = g.dimension(p, "height", p.height_mode, p.height) { c = c.arg("height", height); }
    if p.bindings.contains_key("radius") || ws::opt(p, K, "radius").is_some_and(|v| v > 0.0) { c = c.arg("borderRadius", format!("{:.1}", g.number(p, "radius", ws::opt(p, K, "radius").unwrap_or(0.0)))); }
    let latency = ws::text(p, K, "latency");
    if latency != "Standard" { c = c.arg("latency", crate::export::codegen::dart_str(&latency.to_lowercase())); }
    let audio = ws::text(p, K, "audio");
    if audio != "Stereo" { c = c.arg("audioChannel", crate::export::codegen::dart_str(&audio.to_lowercase())); }
    for (name, key) in [("startWidth", "start_w"), ("startHeight", "start_h")] {
        match ws::raw(p, K, key).trim() {
            _ if p.bindings.contains_key(key) => { c = c.arg(name, format!("{:.1}", g.number(p, key, 0.0f32))); }
            "inf" => { c = c.arg(name, "double.infinity"); }
            "" => { c = c.arg(name, "null"); }
            _ if p.spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%") => {
                let axis = if name == "startWidth" { "width" } else { "height" };
                c = c.arg(name, format!("MediaQuery.sizeOf(context).{axis} * {:.2}", ws::num(p, K, key) / 100.0));
            }
            _ => if let Some(v) = changed_number(g, p, key) { c = c.arg(name, v); },
        }
    }
    c = c.arg("startColor", g.spec_color(p, K, "start_fill").unwrap_or_else(|| "Colors.transparent".into()));
    for (name, key) in [("startElevation", "start_elevation")] { if let Some(v) = changed_number(g, p, key) { c = c.arg(name, v); } }
    if let Some(v) = changed_color(g, p, "start_border") { c = c.arg("startBorderColor", v); }
    for (name, key) in [("startBorderWidth", "start_border_w"), ("startRadius", "start_radius")] { if let Some(v) = changed_number(g, p, key) { c = c.arg(name, v); } }
    if p.bindings.contains_key("start_text") || p.spec.contains_key("start_text") { c = c.arg("startText", g.spec_text(p, K, "start_text")); }
    for (prefix, name) in [("start_text", "startTextStyle"), ("live_text", "liveTextStyle"), ("duration_text", "durationTextStyle")] {
        let (size, color, w) = (format!("{prefix}_size"), format!("{prefix}_color"), format!("{prefix}_weight"));
        let mut parts = vec![];
        if let Some(v) = changed_number(g, p, &size) { parts.push(format!("fontSize: {v}")); }
        if let Some(v) = changed_color(g, p, &color) { parts.push(format!("color: {v}")); }
        if p.spec.contains_key(&w) { parts.push(format!("fontWeight: FontWeight.w{}", weight(p, &w))); }
        if !parts.is_empty() { c = c.arg(name, format!("TextStyle({})", parts.join(", "))); }
    }
    for (prefix, label) in [("start", "start"), ("stop", "stop"), ("flip", "flip")] {
        let key: &'static str = match prefix { "start" => "start_icon", "stop" => "stop_icon", _ => "flip_icon" };
        if p.bindings.contains_key(key) || p.spec.contains_key(key) {
            let name = ws::text(p, K, key);
            c = c.arg(&format!("{label}Icon"), if name.is_empty() && !p.bindings.contains_key(key) { "null".into() } else { g.bound_icon(p, key, &name) });
        }
        if let Some(v) = changed_number(g, p, &format!("{prefix}_icon_size")) { c = c.arg(&format!("{label}IconSize"), v); }
        if let Some(v) = changed_color(g, p, &format!("{prefix}_icon_color")) { c = c.arg(&format!("{label}IconColor"), v); }
        if prefix != "start" {
            if let Some(v) = changed_color(g, p, &format!("{prefix}_bg")) { c = c.arg(&format!("{label}Color"), v); }
        }
    }
    for (name, key) in [("liveColor", "live_bg"), ("liveDotColor", "live_icon_color"), ("durationColor", "duration_bg")] {
        if let Some(v) = changed_color(g, p, key) { c = c.arg(name, v); }
    }
    c
}

pub const CAMERA: [(u32, u32, f64); 3] = [(0xFF4F_7D92, 0xFFC8_CED1, 0.42), (0xFFC8_CED1, 0xFF1C_262B, 0.18), (0xFF1C_262B, 0xFF1A_242A, 0.40)];

pub(crate) fn num(p: &crate::core::model::WidgetProps, key: &str) -> f64 {
    ws::opt(p, K, key).map(f64::from).unwrap_or_else(|| ROWS.iter().find(|r| r.key == key).and_then(|r| match r.f { F::Num(d) => Some(d as f64), _ => None }).unwrap_or(0.0))
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use crate::editor::property::widget_specs as ws;
    use serde_json::json;

    fn project() -> (Project, u64) {
        let mut p = Project::blank("Mux");
        let n = Node::new(Kind::MuxBroadcast);
        let id = n.id;
        p.pages[0].root.children.push(n);
        (p, id)
    }

    #[test]
    fn mux_defaults_are_the_originals() {
        let mut n = Node::new(Kind::MuxBroadcast);
        let p = &n.props;
        assert_eq!((p.width_mode, p.height_mode), (crate::core::model::SizeMode::Auto, crate::core::model::SizeMode::Auto));
        assert!(!ws::on(p, Kind::MuxBroadcast, "show_streaming"));
        assert_eq!((ws::text(p, Kind::MuxBroadcast, "latency"), ws::text(p, Kind::MuxBroadcast, "audio")), ("Standard".to_string(), "Stereo".to_string()));
        assert_eq!(ws::opt(p, Kind::MuxBroadcast, "radius"), None);
        assert_eq!((ws::num(p, Kind::MuxBroadcast, "start_w"), ws::num(p, Kind::MuxBroadcast, "start_h"), ws::num(p, Kind::MuxBroadcast, "start_radius")), (160.0, 50.0, 40.0));
        assert_eq!(ws::color(p, Kind::MuxBroadcast, "start_fill"), crate::core::model::ColorRef::theme("Primary"));
        assert_eq!(crate::widget::ui::fine::color_name(&ws::color(p, Kind::MuxBroadcast, "stop_bg")), "Red");
        assert_eq!(crate::widget::ui::fine::color_name(&ws::color(p, Kind::MuxBroadcast, "start_border")), "Transparent");
        assert_eq!((ws::text(p, Kind::MuxBroadcast, "start_icon"), ws::text(p, Kind::MuxBroadcast, "stop_icon")), ("play_arrow_rounded".to_string(), "stop_rounded".to_string()));
        assert_eq!(crate::editor::property::icon_picker::label("play_arrow_rounded"), "Play Arrow Rounded");
        crate::widget::palette_defaults(&mut n);
        assert_eq!((n.props.flex, n.props.flexible), (1, false));
    }

    #[test]
    fn mux_settings_save_and_read_back() {
        let (mut p, id) = project();
        let n = p.pages[0].root.find_mut(id).unwrap();
        for (k, v) in [("show_streaming", "true"), ("latency", "Low"), ("audio", "Mono"), ("radius", "12"), ("start_fill", "#123456ff"), ("start_text", "Go live"), ("stop_icon", "stop")] {
            n.props.spec.insert(k.into(), v.into());
        }
        let text = serde_json::to_string(&p).unwrap();
        let back: Project = serde_json::from_str(&text).unwrap();
        let n = back.pages[0].root.find(id).unwrap();
        assert_eq!(n.props.spec.get("latency").map(String::as_str), Some("Low"));
        assert_eq!(ws::opt(&n.props, Kind::MuxBroadcast, "radius"), Some(12.0));
        assert_eq!(ws::text(&n.props, Kind::MuxBroadcast, "start_text"), "Go live");
        let view = crate::ai::builder::compact_node(n);
        assert_eq!((&view["props"]["broadcastLatency"], &view["props"]["audioChannel"], &view["props"]["showStreamingView"]), (&json!("low"), &json!("mono"), &json!(true)));
        let set = |p: &mut Project, props: serde_json::Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "broadcastLatency": "reduced", "startButtonText": "On air" })).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((ws::text(&n.props, Kind::MuxBroadcast, "latency"), ws::text(&n.props, Kind::MuxBroadcast, "start_text")), ("Reduced".to_string(), "On air".to_string()));
    }

    #[test]
    fn mux_settings_reach_the_export() {
        let (mut p, id) = project();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullMuxBroadcast(startColor: context.appColors.primary),"), "{code}");
        let widgets = crate::export::codegen::widgets_file(&p).text;
        assert!(widgets.contains("class FullMuxBroadcast extends StatefulWidget") && widgets.contains("'Start Stream'") && !widgets.contains("mux_"), "{widgets}");
        let n = p.pages[0].root.find_mut(id).unwrap();
        for (k, v) in [("radius", "12"), ("latency", "Low"), ("start_w", "200"), ("start_fill", "#123456ff"), ("start_radius", "8"), ("start_text", "Go live"), ("start_icon", "videocam"), ("stop_bg", "Primary"), ("live_text_color", "#ffffffff")] {
            n.props.spec.insert(k.into(), v.into());
        }
        n.props.height_mode = crate::core::model::SizeMode::Fixed;
        n.props.height = 300.0;
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullMuxBroadcast(height: 300.0, borderRadius: 12.0, latency: 'low', startWidth: 200.0, startColor: Color(0xFF123456), startRadius: 8.0, startText: 'Go live', liveTextStyle: TextStyle(color: Color(0xFFFFFFFF)), startIcon: Icons.videocam, stopColor: context.appColors.primary),"), "{code}");
    }

    #[test]
    fn mux_needs_mux_enabled() {
        let (mut p, id) = project();
        let n = p.pages[0].root.find(id).unwrap().clone();
        assert_eq!(super::rules(&p, &n), vec![(2, "Mux Broadcast Config: Mux Broadcast must be enabled in the project settings.".to_string())]);
        let entry = crate::core::diagnostics::entry(&p, &crate::core::diagnostics::Diagnostic { severity: crate::core::diagnostics::Severity::Error, message: super::rules(&p, &n)[0].1.clone(), at: None, blocks_export: false, file: None });
        assert_eq!((entry.title.as_str(), entry.message.as_str()), ("Mux Broadcast Config", "Mux Broadcast must be enabled in the project settings."));
        crate::core::project_setting::mux::ENABLED.set(&mut p, true);
        assert!(super::rules(&p, &n).is_empty());
    }
}

pub const HELPER: &str = r#"
/// MuxBroadcast's look: the camera's place, its start, flip camera and stop buttons, « Live » and the time on
/// air. Mux's live streaming isn't exported: nothing is sent anywhere.
class «mux_broadcast» extends StatefulWidget {
  const «mux_broadcast»({
    super.key,
    this.height,
    this.borderRadius = 0,
    this.latency = 'standard',
    this.audioChannel = 'stereo',
    this.startWidth = 160,
    this.startHeight = 50,
    required this.startColor,
    this.startElevation = 0,
    this.startBorderColor = Colors.transparent,
    this.startBorderWidth = 1,
    this.startRadius = 40,
    this.startText = 'Start Stream',
    this.startTextStyle,
    this.startIcon = Icons.play_arrow_rounded,
    this.startIconSize = 24,
    this.startIconColor = Colors.white,
    this.stopIcon = Icons.stop_rounded,
    this.stopIconSize = 30,
    this.stopIconColor = Colors.white,
    this.stopColor = const Color(0xFFE15334),
    this.flipIcon = Icons.flip_camera_android,
    this.flipIconSize = 24,
    this.flipIconColor = Colors.white,
    this.flipColor = Colors.black54,
    this.liveTextStyle,
    this.liveColor = Colors.black54,
    this.liveDotColor = const Color(0xFFE15334),
    this.durationTextStyle,
    this.durationColor = Colors.black54,
  });

  /// The broadcast's height; unset, the camera's place is 9:16 under the top.
  final double? height;
  final double borderRadius;
  /// Broadcast Latency ('standard', 'reduced', 'low') and Broadcast Audio Channel ('mono', 'stereo'): Mux's, online.
  final String latency;
  final String audioChannel;
  final double? startWidth;
  final double? startHeight;
  final Color startColor;
  final double startElevation;
  final Color startBorderColor;
  final double startBorderWidth;
  final double startRadius;
  final String startText;
  final TextStyle? startTextStyle;
  final IconData? startIcon;
  final double startIconSize;
  final Color startIconColor;
  final IconData? stopIcon;
  final double stopIconSize;
  final Color stopIconColor;
  final Color stopColor;
  final IconData? flipIcon;
  final double flipIconSize;
  final Color flipIconColor;
  final Color flipColor;
  final TextStyle? liveTextStyle;
  final Color liveColor;
  final Color liveDotColor;
  final TextStyle? durationTextStyle;
  final Color durationColor;

  @override
  State<«mux_broadcast»> createState() => _«mux_broadcast»State();
}

class _«mux_broadcast»State extends State<«mux_broadcast»> {
  static const red = Color(0xFFE15334);
  Timer? timer;
  int seconds = 0;
  bool streaming = false;
  bool front = false;

  @override
  void dispose() {
    timer?.cancel();
    super.dispose();
  }

  void start() {
    timer?.cancel();
    setState(() {
      streaming = true;
      seconds = 0;
    });
    timer = Timer.periodic(const Duration(seconds: 1), (_) => setState(() => seconds++));
  }

  void stop() {
    timer?.cancel();
    setState(() => streaming = false);
  }

  /// The time on air, hh:mm:ss.
  String get onAir {
    String two(int v) => v.toString().padLeft(2, '0');
    return '${two(seconds ~/ 3600)}:${two(seconds ~/ 60 % 60)}:${two(seconds % 60)}';
  }

  Widget tag(Color color, Widget child) => Container(
        padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
        decoration: BoxDecoration(color: color, borderRadius: BorderRadius.circular(8)),
        child: child,
      );

  Widget round(double size, Color color, IconData? icon, double iconSize, Color iconColor, VoidCallback onTap) => InkWell(
        onTap: onTap,
        customBorder: const CircleBorder(),
        child: Container(
          width: size,
          height: size,
          decoration: BoxDecoration(color: color, shape: BoxShape.circle),
          child: icon == null ? null : Icon(icon, size: iconSize, color: iconColor),
        ),
      );

  @override
  Widget build(BuildContext context) {
    const camera = [Color(0xFF4F7D92), Color(0xFFC8CED1), Color(0xFF1C262B), Color(0xFF1A242A)];
    final w = widget;
    final liveStyle = const TextStyle(color: red, fontSize: 16, fontWeight: FontWeight.w500).merge(w.liveTextStyle);
    final durationStyle = const TextStyle(color: red, fontSize: 16, fontWeight: FontWeight.w500).merge(w.durationTextStyle);
    final startStyle = const TextStyle(color: Colors.white, fontSize: 16, fontWeight: FontWeight.w600).merge(w.startTextStyle);
    final view = Stack(fit: StackFit.expand, children: [
      DecoratedBox(
        decoration: BoxDecoration(
          gradient: LinearGradient(
            begin: front ? Alignment.bottomCenter : Alignment.topCenter,
            end: front ? Alignment.topCenter : Alignment.bottomCenter,
            colors: camera,
            stops: const [0.0, 0.42, 0.6, 1.0],
          ),
        ),
      ),
      if (streaming) ...[
        Positioned(
          left: 16,
          top: 16,
          child: tag(w.liveColor, Row(mainAxisSize: MainAxisSize.min, children: [
            Container(width: 10, height: 10, decoration: BoxDecoration(color: w.liveDotColor, shape: BoxShape.circle)),
            const SizedBox(width: 8),
            Text('Live', style: liveStyle),
          ])),
        ),
        Positioned(
          right: 16,
          top: 16,
          child: tag(w.durationColor, Text(onAir, style: durationStyle)),
        ),
        Positioned(left: 0, right: 0, bottom: 16, child: Center(child: round(64, w.stopColor, w.stopIcon, w.stopIconSize, w.stopIconColor, stop))),
      ] else ...[
        Positioned(left: 16, bottom: 16, child: round(48, w.flipColor, w.flipIcon, w.flipIconSize, w.flipIconColor, () => setState(() => front = !front))),
        Positioned(
          right: 16,
          bottom: 16,
          child: SizedBox(
            width: w.startWidth,
            height: w.startHeight,
            child: Material(
              color: w.startColor,
              elevation: w.startElevation,
              shape: RoundedRectangleBorder(
                borderRadius: BorderRadius.circular(w.startRadius),
                side: w.startBorderWidth > 0 ? BorderSide(color: w.startBorderColor, width: w.startBorderWidth) : BorderSide.none,
              ),
              clipBehavior: Clip.antiAlias,
              child: InkWell(
                onTap: start,
                child: Center(
                  child: Row(mainAxisSize: MainAxisSize.min, children: [
                    if (w.startIcon != null) ...[Icon(w.startIcon, size: w.startIconSize, color: w.startIconColor), const SizedBox(width: 8)],
                    Text(w.startText, maxLines: 1, style: startStyle),
                  ]),
                ),
              ),
            ),
          ),
        ),
      ],
    ]);
    final clipped = ClipRRect(borderRadius: BorderRadius.circular(w.borderRadius), child: view);
    if (w.height != null) {
      return SizedBox(height: w.height, child: clipped);
    }
    return Align(alignment: Alignment.topCenter, child: AspectRatio(aspectRatio: 9 / 16, child: clipped));
  }
}
"#;
