//! MuxBroadcast's settings, panel, canvas and export (54-muxbroadcast, FlutterFlow Studio 7.2.44).
//!
//! The panel is the original's: « Mux Broadcast » (Show Streaming View, Broadcast Latency, Broadcast Audio Channel, the
//! widget's Width ⚙ | Height ⚙ with ∞, Border Radius), then Start Button Style (Width | Height 160 × 50 with PX | %
//! and ∞, Fill Color Primary | Elevation 0.0, Border Color Transparent | Border Width 1.0, Border Radius 40.0), Start
//! Button Text (folded), Start Button Icon ⚙ (Play Arrow, 24.0, White), Stop Button (folded: Icon ⚙ Stop Rounded,
//! 30.0, White, Background Color Red), Flip Camera Button, Live Text Style, Live Container & Icon, Duration Text Style
//! and Duration Container (folded). Every value is kept in the widget's spec (`ROWS`, their defaults the captures').
//!
//! The canvas draws what the export writes: the camera's place (a picture in the original's builder, a gradient of
//! its colours here) 9:16 under the top while the height is unset (the widget is Expanded when dropped in a Column,
//! 54-muxbroadcast/01), the flip camera button and the start button at its bottom; Show Streaming View (or a tap in
//! the preview) shows the stream's view: « ● Live », the time on air, the stop button. Mux's live streaming is an
//! online service the export can't run offline: `FullMuxBroadcast` (widgets.dart) is its look and its local
//! behaviour (start, the time on air counting, stop, flip), nothing is sent anywhere. Until Mux is turned on in the
//! settings, the widget has the original's error « Mux Broadcast Config: Mux Broadcast must be enabled in the project
//! settings. ».

use super::panel::{Editor, PanelCtx, Row, Section};
use super::{spec_prop, PropSpec, PropType, SpecValue};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node, Project, VarType};
use crate::widget_specs::{self as ws, h, r, F, R};
use egui::Ui;

const K: Kind = Kind::MuxBroadcast;

/// Broadcast Latency's list (54-muxbroadcast/09) and Broadcast Audio Channel's (10: Mono first).
pub const LATENCY: [&str; 3] = ["Standard", "Reduced", "Low"];
pub const AUDIO: [&str; 2] = ["Mono", "Stereo"];
/// The weights of a text's Font Weight list.
pub const WEIGHTS: [&str; 9] = ["100 - Thin", "200 - Extra Light", "300 - Light", "400 - Normal", "500 - Medium", "600 - Semi Bold", "700 - Bold", "800 - Extra Bold", "900 - Black"];

/// The red of the stop button and of « Live » (fine::RED).
const RED: &str = "#e15334ff";
/// The dark of the flip camera button and of the Live and duration boxes (Colors.black54).
const SHADE: &str = "#0000008a";

/// Every setting, its default the original's (54-muxbroadcast/02…10). Their sections draw them (`PANEL`, `SECTIONS`).
pub static ROWS: [R; 35] = [
    // Mux Broadcast.
    r("Show Streaming View", "show_streaming", F::Switch(false)),
    r("Broadcast Latency", "latency", F::Choice(&LATENCY, "Standard")),
    r("Broadcast Audio Channel", "audio", F::Choice(&AUDIO, "Stereo")),
    r("Border Radius", "radius", F::Opt),
    // Start Button Style.
    h("Width", "start_w", F::Num(160.0)), h("Height", "start_h", F::Num(50.0)),
    h("Fill Color", "start_fill", F::Color("Primary")), h("Elevation", "start_elevation", F::Num(0.0)),
    h("Border Color", "start_border", F::Color("#00000000")), h("Border Width", "start_border_w", F::Num(1.0)),
    r("Border Radius", "start_radius", F::Num(40.0)),
    // Start Button Text.
    r("Text", "start_text", F::Text("Start Stream")),
    h("Font Size", "start_text_size", F::Num(16.0)), h("Text Color", "start_text_color", F::Color("#ffffffff")),
    r("Font Weight", "start_text_weight", F::Choice(&WEIGHTS, "600 - Semi Bold")),
    // Start Button Icon ⚙.
    // 54-muxbroadcast/05: « Play Arro… » (Play Arrow Rounded, as the stop button's Stop Rounded).
    r("Icon", "start_icon", F::Icon("play_arrow_rounded")),
    h("Icon Size", "start_icon_size", F::Num(24.0)), h("Icon Color", "start_icon_color", F::Color("#ffffffff")),
    // Stop Button.
    r("Icon", "stop_icon", F::Icon("stop_rounded")),
    h("Icon Size", "stop_icon_size", F::Num(30.0)), h("Icon Color", "stop_icon_color", F::Color("#ffffffff")),
    h("Background Color", "stop_bg", F::Color(RED)),
    // Flip Camera Button.
    r("Icon", "flip_icon", F::Icon("flip_camera_android")),
    h("Icon Size", "flip_icon_size", F::Num(24.0)), h("Icon Color", "flip_icon_color", F::Color("#ffffffff")),
    h("Background Color", "flip_bg", F::Color(SHADE)),
    // Live Text Style.
    h("Font Size", "live_text_size", F::Num(16.0)), h("Text Color", "live_text_color", F::Color(RED)),
    r("Font Weight", "live_text_weight", F::Choice(&WEIGHTS, "500 - Medium")),
    // Live Container & Icon.
    h("Background Color", "live_bg", F::Color(SHADE)), h("Icon Color", "live_icon_color", F::Color(RED)),
    // Duration Text Style.
    h("Font Size", "duration_text_size", F::Num(16.0)), h("Text Color", "duration_text_color", F::Color(RED)),
    r("Font Weight", "duration_text_weight", F::Choice(&WEIGHTS, "500 - Medium")),
    // Duration Container.
    h("Background Color", "duration_bg", F::Color(SHADE)),
];

/// The rows of `keys`, in that order (a section's part of `ROWS`).
fn rows(keys: &[&str]) -> Vec<R> {
    keys.iter().filter_map(|k| ROWS.iter().find(|r| r.key == *k).copied()).collect()
}

/// The agent's names of the settings (FullMuxBroadcast's), kept in the spec.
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

/// The section « Mux Broadcast » (WidgetSpec::title).
pub static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(broadcast))];

static START_STYLE: [Row; 1] = [Row::Editor(Editor::Custom(start_style))];
static START_TEXT: [Row; 1] = [Row::Editor(Editor::Custom(start_text))];
static START_ICON: [Row; 2] = [Row::TitleBinding("Start Button Icon", "start_icon", VarType::String), Row::Editor(Editor::Custom(start_icon))];
static STOP: [Row; 1] = [Row::Editor(Editor::Custom(stop))];
static FLIP: [Row; 1] = [Row::Editor(Editor::Custom(flip))];
static LIVE_TEXT: [Row; 1] = [Row::Editor(Editor::Custom(live_text))];
static LIVE_BOX: [Row; 1] = [Row::Editor(Editor::Custom(live_box))];
static DURATION_TEXT: [Row; 1] = [Row::Editor(Editor::Custom(duration_text))];
static DURATION_BOX: [Row; 1] = [Row::Editor(Editor::Custom(duration_box))];

/// The sections after « Mux Broadcast » (54-muxbroadcast/03…05): the folded ones start with « folded ».
pub static SECTIONS: [Section; 9] = [
    Section::Titled("Start Button Style", "start button width height fill color elevation border radius", &START_STYLE),
    Section::Titled("Start Button Text", "folded start button text font size color weight", &START_TEXT),
    Section::Titled("Start Button Icon", "start button icon size color", &START_ICON),
    Section::Titled("Stop Button", "folded stop button icon size color background", &STOP),
    Section::Titled("Flip Camera Button", "folded flip camera button icon size color background", &FLIP),
    Section::Titled("Live Text Style", "folded live text style font size color weight", &LIVE_TEXT),
    Section::Titled("Live Container & Icon", "folded live container icon background color", &LIVE_BOX),
    Section::Titled("Duration Text Style", "folded duration text style font size color weight", &DURATION_TEXT),
    Section::Titled("Duration Container", "folded duration container background color", &DURATION_BOX),
];

/// Mux Broadcast (54-muxbroadcast/02, 03): Show Streaming View, Broadcast Latency, Broadcast Audio Channel, the
/// widget's Width ⚙ | Height ⚙ (∞), Border Radius.
fn broadcast(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine;
    fine::body(ui, |ui, lay| {
        // The switch 37 under the title (54-muxbroadcast/03: fine::switch_row).
        fine::spec_rows(ui, lay, ctx, &rows(&["show_streaming", "latency", "audio"]));
        fine::size_pair(ui, lay, ctx, true);
        let value = ws::opt(ctx.props, K, "radius");
        let right = lay.x + lay.w;
        if let Some(v) = fine::radius_row(ui, lay, ctx, "radius", value, right) { set_number(ctx, "radius", v); }
        // Start Button Style's title 81 under the field (54-muxbroadcast/03).
        lay.space(2.0);
    });
}

/// A number of the spec, or its row's default back (None).
fn set_number(ctx: &mut PanelCtx, key: &str, v: Option<f32>) {
    match v { Some(v) => { ctx.props.spec.insert(key.into(), v.to_string()); } None => { ctx.props.spec.insert(key.into(), String::new()); } }
}

/// Start Button Style (54-muxbroadcast/03): Width ⚙ | Height ⚙ with PX | % and ∞, Fill Color ⚙ | Elevation ⚙, Border
/// Color ⚙ | Border Width ⚙, Border Radius (its row 12 short of the others, as the original's).
fn start_style(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, HALF, ROW};
    fine::body(ui, |ui, lay| {
        for (col, (text, key)) in [("Width", "start_w"), ("Height", "start_h")].into_iter().enumerate() {
            let raw = ws::raw(ctx.props, K, key);
            let mut value = if raw.trim() == "inf" { Some(f32::INFINITY) } else { raw.trim().parse::<f32>().ok() };
            let unit_key = format!("{key}_unit");
            let mut percent = ctx.props.spec.get(&unit_key).is_some_and(|u| u == "%");
            let var = Some((key, VarType::Double));
            if fine::size_cell(ui, ctx, lay.col(col), HALF, lay.y, text, var, &mut value, &mut percent, true) {
                ctx.props.spec.insert(key.into(), match value { Some(v) if v.is_infinite() => "inf".into(), Some(v) => v.to_string(), None => String::new() });
                if percent { ctx.props.spec.insert(unit_key, "%".into()); } else { ctx.props.spec.remove(&unit_key); }
            }
        }
        lay.next(ROW + 1.0);
        fine::spec_rows(ui, lay, ctx, &rows(&["start_fill", "start_elevation", "start_border", "start_border_w"]));
        lay.y -= 1.0;
        let value = ws::opt(ctx.props, K, "start_radius");
        let right = lay.x + lay.w - 12.0;
        if let Some(v) = fine::radius_row(ui, lay, ctx, "start_radius", value, right) { set_number(ctx, "start_radius", v); }
        // The section 8 longer than its last row (54-muxbroadcast/03).
        lay.space(9.0);
    });
}

/// Start Button Text: Text ⚙, Font Size ⚙ | Text Color ⚙, Font Weight.
fn start_text(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| super::fine::spec_rows(ui, lay, ctx, &rows(&["start_text", "start_text_size", "start_text_color", "start_text_weight"])));
}

/// An icon's chip (its ⚙ on the head above it) then Icon Size ⚙ | Icon Color ⚙ (54-muxbroadcast/05).
fn icon_rows(ui: &mut Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx, key: &'static str, more: &[&str]) {
    use super::fine;
    // The chip 41 under the head's title, Icon Size 28 under the chip's text (54-muxbroadcast/05).
    let top = lay.y - 1.0;
    let bound = crate::text_panel::bound_chip(ui, egui::Rect::from_min_size(egui::pos2(lay.x, top), egui::vec2(fine::HALF, fine::FIELD)), (ctx.id, key), ctx.bindings, key);
    if !bound {
        if let Some(v) = fine::icon_chip(ui, ctx, lay.x, top, key, &ws::text(ctx.props, K, key)) { ctx.props.spec.insert(key.into(), v); }
    }
    lay.y = top + fine::FIELD + fine::AFTER - 1.0;
    lay.first = false;
    fine::spec_rows(ui, lay, ctx, &rows(more));
}

/// Start Button Icon ⚙ (54-muxbroadcast/05): Play Arrow ×, Icon Size ⚙ 24.0 | Icon Color ⚙ White.
fn start_icon(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| icon_rows(ui, lay, ctx, "start_icon", &["start_icon_size", "start_icon_color"]));
}

/// « Icon ⚙ » folding the icon rows under it (54-muxbroadcast/07: grey, its chevron at the right); whether open.
fn icon_head(ui: &mut Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx, key: &'static str) -> bool {
    use egui::{pos2, vec2, Align2, Id, Rect, Sense};
    let id = Id::new(("mux-icon-head", ctx.id, key));
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(true);
    let top = lay.y + 6.0;
    let l = super::fine::label(ui, ctx, lay.x, top, "Icon", Some((key, VarType::String)));
    let chevron = pos2(lay.x + lay.w - 7.0, l.center().y);
    ui.painter().text(chevron, Align2::CENTER_CENTER, if open { crate::setup_kit::icon::CHEVRON_DOWN } else { crate::setup_kit::icon::CHEVRON_RIGHT }.to_string(), crate::setup_kit::lucide(13.0), super::fine::MUTED);
    if ui.interact(Rect::from_center_size(chevron, vec2(24.0, 24.0)), id, Sense::click()).clicked() { open = !open; ui.data_mut(|d| d.insert_temp(open_id, open)); }
    // The chip 28 under the label's top (54-muxbroadcast/07).
    lay.y = top + 30.0;
    lay.first = false;
    open
}

/// Stop Button (54-muxbroadcast/07): Icon ⚙ folding Stop Rounded ×, Icon Size ⚙ 30.0 | Icon Color ⚙ White, then
/// Background Color ⚙ Red.
fn stop(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        if icon_head(ui, lay, ctx, "stop_icon") { icon_rows(ui, lay, ctx, "stop_icon", &["stop_icon_size", "stop_icon_color"]); }
        super::fine::spec_rows(ui, lay, ctx, &rows(&["stop_bg"]));
    });
}

/// Flip Camera Button: as the stop button's (Flip Camera ×, 24.0, White, a dark background).
fn flip(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        if icon_head(ui, lay, ctx, "flip_icon") { icon_rows(ui, lay, ctx, "flip_icon", &["flip_icon_size", "flip_icon_color"]); }
        super::fine::spec_rows(ui, lay, ctx, &rows(&["flip_bg"]));
    });
}

fn live_text(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| super::fine::spec_rows(ui, lay, ctx, &rows(&["live_text_size", "live_text_color", "live_text_weight"])));
}

fn live_box(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| super::fine::spec_rows(ui, lay, ctx, &rows(&["live_bg", "live_icon_color"])));
}

fn duration_text(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| super::fine::spec_rows(ui, lay, ctx, &rows(&["duration_text_size", "duration_text_color", "duration_text_weight"])));
}

fn duration_box(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| super::fine::spec_rows(ui, lay, ctx, &rows(&["duration_bg"])));
}

/// A palette drop: Expanded in its Column (54-muxbroadcast/01: Expansion's third mode), its size unset.
pub fn palette_defaults(node: &mut Node) {
    node.props.flex = 1;
    node.props.flexible = false;
}

/// The original's error while Mux is off in the settings (54-muxbroadcast/06).
pub fn rules(p: &Project, _: &Node) -> Vec<(u8, String)> {
    if crate::settings::get(p, "mux.enabled", "false") == "true" { return vec![]; }
    vec![(2, "Mux Broadcast Config: Mux Broadcast must be enabled in the project settings.".into())]
}

/// A Font Weight's label as its number (« 600 - Semi Bold »: 600).
fn weight(p: &crate::model::WidgetProps, key: &str) -> u16 {
    ws::text(p, K, key).split(' ').next().and_then(|w| w.parse().ok()).unwrap_or(400)
}

/// A number of the spec as Dart (its ⚙'s variable, else the value with « .0 »), or None while it is its default.
fn changed_number(g: &Gen, p: &crate::model::WidgetProps, key: &str) -> Option<String> {
    if p.bindings.contains_key(key) { return Some(format!("{:.1}", g.number(p, key, 0.0f32))); }
    let v = ws::opt(p, K, key)?;
    let default = ROWS.iter().find(|r| r.key == key).and_then(|r| match r.f { F::Num(d) => Some(d), _ => None });
    (Some(v) != default).then(|| format!("{v:.1}"))
}

/// A colour of the spec as Dart, or None while it is its default (Unset: transparent).
fn changed_color(g: &Gen, p: &crate::model::WidgetProps, key: &str) -> Option<String> {
    if !p.bindings.contains_key(key) && !p.spec.contains_key(key) { return None; }
    Some(g.spec_color(p, K, key).unwrap_or_else(|| "Colors.transparent".into()))
}

/// `FullMuxBroadcast(…)` on one line: its height, the camera's corners, then each setting changed from the original's
/// default (the helper's own defaults are those), with the variables set on them (⚙).
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let mut c = Call::new(g.names.mux_broadcast).one_line();
    if let Some(height) = g.dimension(p, "height", p.height_mode, p.height) { c = c.arg("height", height); }
    if p.bindings.contains_key("radius") || ws::opt(p, K, "radius").is_some_and(|v| v > 0.0) { c = c.arg("borderRadius", format!("{:.1}", g.number(p, "radius", ws::opt(p, K, "radius").unwrap_or(0.0)))); }
    let latency = ws::text(p, K, "latency");
    if latency != "Standard" { c = c.arg("latency", crate::codegen::dart_str(&latency.to_lowercase())); }
    let audio = ws::text(p, K, "audio");
    if audio != "Stereo" { c = c.arg("audioChannel", crate::codegen::dart_str(&audio.to_lowercase())); }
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
    // The fill's default is the theme's Primary, which a constructor's default can't read: always written.
    c = c.arg("startColor", g.spec_color(p, K, "start_fill").unwrap_or_else(|| "Colors.transparent".into()));
    for (name, key) in [("startElevation", "start_elevation")] { if let Some(v) = changed_number(g, p, key) { c = c.arg(name, v); } }
    if let Some(v) = changed_color(g, p, "start_border") { c = c.arg("startBorderColor", v); }
    for (name, key) in [("startBorderWidth", "start_border_w"), ("startRadius", "start_radius")] { if let Some(v) = changed_number(g, p, key) { c = c.arg(name, v); } }
    if p.bindings.contains_key("start_text") || p.spec.contains_key("start_text") { c = c.arg("startText", g.spec_text(p, K, "start_text")); }
    // The texts' styles: size, colour, weight.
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

/// The camera's place as the canvas paints it: the original builder's picture's colours, top to bottom (sky, the
/// light behind the face, the dark shirt), each band a gradient (the export's LinearGradient stops).
pub const CAMERA: [(u32, u32, f64); 3] = [(0xFF4F_7D92, 0xFFC8_CED1, 0.42), (0xFFC8_CED1, 0xFF1C_262B, 0.18), (0xFF1C_262B, 0xFF1A_242A, 0.40)];

/// Whether the stream's view shows: Show Streaming View in the builder, a tap on the widget in the preview.
fn streaming(cx: &crate::layout::BuildCx, n: &Node) -> bool {
    if cx.preview() { cx.rt.vals.get(&n.id).and_then(|v| v.on).unwrap_or(false) } else { ws::on(&n.props, K, "show_streaming") }
}

/// A colour of the spec, ARGB.
fn argb(cx: &crate::layout::BuildCx, p: &crate::model::WidgetProps, key: &str) -> u32 {
    cx.color(&ws::color(p, K, key))
}

/// A number of the spec (its default while emptied).
fn num(p: &crate::model::WidgetProps, key: &str) -> f64 {
    ws::opt(p, K, key).map(f64::from).unwrap_or_else(|| ROWS.iter().find(|r| r.key == key).and_then(|r| match r.f { F::Num(d) => Some(d as f64), _ => None }).unwrap_or(0.0))
}

/// `code()` lowered (FullMuxBroadcast's build in widgets.dart): `SizedBox(height:)` (or, its height unset,
/// `Align(topCenter) › AspectRatio(9 / 16)`) › `ClipRRect(borderRadius:) › Stack(fit: expand)` of the camera's place,
/// then the flip camera button (48, bottom left 16) and the start button (Width × Height, bottom right 16: its icon, 8,
/// its text), or, streaming, « ● Live » (top left 16), the time on air (top right 16) and the stop button (64, centred
/// 16 above the bottom).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::geom::{Alignment, Axis, Edges};
    use crate::layout::prim::{CrossAxisAlignment, FlexSpec, MainAxisAlignment, MainAxisSize, StackFit, StackSpec};
    use crate::layout::text::TextAlign;
    use crate::layout::tree::{Border, BoxShadow, BoxShape, Decoration, Paint, Positioned};
    use crate::layout::{compose, reserved, style};
    let p = &n.props;
    // The camera's place: in the builder the original's sample photo (54-muxbroadcast/01, 08); in the preview the
    // export's three bands of gradient of its colours (the running app shows the camera there).
    let camera = if cx.preview() {
        let mut bands = vec![];
        for (top, bottom, share) in CAMERA {
            let fill = compose::sized_box_expand(&mut cx.tree, None);
            let band = compose::decorated_box(&mut cx.tree, Decoration { gradient: Some(vec![top, bottom]), ..Decoration::default() }, Some(fill));
            bands.push(compose::expanded(&mut cx.tree, (share * 100.0) as u32, band));
        }
        compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Vertical, cross_axis_alignment: CrossAxisAlignment::Stretch, ..FlexSpec::default() }, &bands)
    } else {
        let photo = compose::leaf(&mut cx.tree, crate::layout::prim::LeafRule::Biggest);
        cx.special.insert(photo, crate::layout::build::Special::Image { source: crate::media::MUX_CAMERA.into(), fit: crate::model::ImageFit::Cover, radius: 0.0 });
        photo
    };
    let mut layers = vec![compose::positioned(&mut cx.tree, Positioned::FILL, camera)];
    let weight_of = |key: &str| weight(p, key);
    let text = |cx: &mut crate::layout::BuildCx, s: String, prefix: &str| {
        let span = style::material_span(s, style::BODY_MEDIUM, Some(num(p, &format!("{prefix}_size"))), weight_of(&format!("{prefix}_weight")), Some(argb(cx, p, &format!("{prefix}_color"))));
        reserved::span_text(cx, span, TextAlign::Start, Some(1))
    };
    let round = |cx: &mut crate::layout::BuildCx, size: f64, color: u32, child: crate::layout::BoxId| {
        let c = compose::center(&mut cx.tree, Some(child));
        compose::container(&mut cx.tree, compose::ContainerSpec { width: Some(size), height: Some(size), decoration: Some(Decoration { color: Some(color), shape: BoxShape::Circle, ..Decoration::default() }), child: Some(c), ..Default::default() })
    };
    let icon = |cx: &mut crate::layout::BuildCx, key: &str| {
        let name = ws::text(p, K, &format!("{key}_icon"));
        let size = num(p, &format!("{key}_icon_size"));
        let color = argb(cx, p, &format!("{key}_icon_color"));
        (!name.is_empty()).then(|| super::icon::icon_box(cx, &name, size, color))
    };
    if streaming(cx, n) {
        // « ● Live » and the time on air, each in its box (padding 16 × 8, radius 8).
        let dot_color = argb(cx, p, "live_icon_color");
        let dot = compose::container(&mut cx.tree, compose::ContainerSpec { width: Some(10.0), height: Some(10.0), decoration: Some(Decoration { color: Some(dot_color), shape: BoxShape::Circle, ..Decoration::default() }), ..Default::default() });
        let gap = compose::sized_box(&mut cx.tree, Some(8.0), None, None);
        let live = text(cx, "Live".into(), "live_text");
        let row = compose::flex(&mut cx.tree, FlexSpec { main_axis_size: MainAxisSize::Min, cross_axis_alignment: CrossAxisAlignment::Center, ..FlexSpec::default() }, &[dot, gap, live]);
        let tag = |cx: &mut crate::layout::BuildCx, key: &str, child| { let fill = argb(cx, p, key); compose::container(&mut cx.tree, compose::ContainerSpec { padding: Some(Edges::symmetric(16.0, 8.0)), decoration: Some(Decoration { color: Some(fill), border_radius: Some([8.0; 4]), ..Decoration::default() }), child: Some(child), ..Default::default() }) };
        let live = tag(cx, "live_bg", row);
        layers.push(compose::positioned(&mut cx.tree, Positioned { left: Some(16.0), top: Some(16.0), ..Positioned::default() }, live));
        let time = text(cx, "00:01:15".into(), "duration_text");
        let time = tag(cx, "duration_bg", time);
        layers.push(compose::positioned(&mut cx.tree, Positioned { right: Some(16.0), top: Some(16.0), ..Positioned::default() }, time));
        let glyph = icon(cx, "stop").unwrap_or_else(|| compose::sized_box(&mut cx.tree, None, None, None));
        let bg = argb(cx, p, "stop_bg");
        let stop = round(cx, 64.0, bg, glyph);
        let stop = compose::center(&mut cx.tree, Some(stop));
        layers.push(compose::positioned(&mut cx.tree, Positioned { left: Some(0.0), right: Some(0.0), bottom: Some(16.0), ..Positioned::default() }, stop));
    } else {
        let glyph = icon(cx, "flip").unwrap_or_else(|| compose::sized_box(&mut cx.tree, None, None, None));
        let bg = argb(cx, p, "flip_bg");
        let flip = round(cx, 48.0, bg, glyph);
        layers.push(compose::positioned(&mut cx.tree, Positioned { left: Some(16.0), bottom: Some(16.0), ..Positioned::default() }, flip));
        // The start button: its icon, 8, its text, centred in its pill.
        let mut parts = vec![];
        if let Some(i) = icon(cx, "start") {
            parts.push(i);
            parts.push(compose::sized_box(&mut cx.tree, Some(8.0), None, None));
        }
        let label = crate::render::resolve_text(cx.project, cx.rt, &ws::text(p, K, "start_text"));
        parts.push(text(cx, label, "start_text"));
        let row = compose::flex(&mut cx.tree, FlexSpec { main_axis_size: MainAxisSize::Min, main_axis_alignment: MainAxisAlignment::Center, cross_axis_alignment: CrossAxisAlignment::Center, ..FlexSpec::default() }, &parts);
        let center = compose::center(&mut cx.tree, Some(row));
        let dim = |key: &str| match ws::raw(p, K, key).trim() { "inf" => Some(f64::INFINITY), "" => None, _ => Some(num(p, key)) };
        let (w, h) = (dim("start_w"), dim("start_h"));
        let radius = num(p, "start_radius");
        let border_w = num(p, "start_border_w");
        let elevation = num(p, "start_elevation");
        let shadows = if elevation > 0.0 { vec![BoxShadow { color: 0x3300_0000, dx: 0.0, dy: elevation / 2.0, blur_radius: elevation * 2.0, spread_radius: 0.0 }] } else { vec![] };
        let decoration = Decoration { color: Some(argb(cx, p, "start_fill")), border: (border_w > 0.0).then(|| Border::all(border_w, argb(cx, p, "start_border"))), border_radius: Some([radius; 4]), shadows, ..Decoration::default() };
        let start = compose::container(&mut cx.tree, compose::ContainerSpec { width: w, height: h, decoration: Some(decoration), child: Some(center), ..Default::default() });
        layers.push(compose::positioned(&mut cx.tree, Positioned { right: Some(16.0), bottom: Some(16.0), ..Positioned::default() }, start));
    }
    let stack = compose::stack(&mut cx.tree, StackSpec { fit: StackFit::Expand, ..StackSpec::default() }, &layers);
    let radius = ws::opt(p, K, "radius").unwrap_or(0.0) as f64;
    let clipped = compose::proxy(&mut cx.tree, Paint::Clip { radius: (radius > 0.0).then_some([radius; 4]), oval: false }, Some(stack), "ClipRRect");
    match cx.dimension(p, "height", p.height_mode, p.height) {
        Some(h) => compose::sized_box(&mut cx.tree, None, Some(h), Some(clipped)),
        None => {
            let framed = compose::aspect_ratio(&mut cx.tree, 9.0 / 16.0, Some(clipped));
            compose::align(&mut cx.tree, Alignment::TOP_CENTER, Some(framed))
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use crate::widget_specs as ws;
    use serde_json::json;

    fn project() -> (Project, u64) {
        let mut p = Project::blank("Mux");
        let n = Node::new(Kind::MuxBroadcast);
        let id = n.id;
        p.pages[0].root.children.push(n);
        (p, id)
    }

    /// The original's defaults (54-muxbroadcast/02…07): a new broadcast without a size of its own, Standard and
    /// Stereo, the start button 160 × 50 in Primary with Play Arrow, the stop button Stop Rounded on red; a palette
    /// drop is Expanded.
    #[test]
    fn mux_defaults_are_the_originals() {
        let mut n = Node::new(Kind::MuxBroadcast);
        let p = &n.props;
        assert_eq!((p.width_mode, p.height_mode), (crate::model::SizeMode::Auto, crate::model::SizeMode::Auto));
        assert!(!ws::on(p, Kind::MuxBroadcast, "show_streaming"));
        assert_eq!((ws::text(p, Kind::MuxBroadcast, "latency"), ws::text(p, Kind::MuxBroadcast, "audio")), ("Standard".to_string(), "Stereo".to_string()));
        assert_eq!(ws::opt(p, Kind::MuxBroadcast, "radius"), None);
        assert_eq!((ws::num(p, Kind::MuxBroadcast, "start_w"), ws::num(p, Kind::MuxBroadcast, "start_h"), ws::num(p, Kind::MuxBroadcast, "start_radius")), (160.0, 50.0, 40.0));
        assert_eq!(ws::color(p, Kind::MuxBroadcast, "start_fill"), crate::model::ColorRef::theme("Primary"));
        assert_eq!(super::super::fine::color_name(&ws::color(p, Kind::MuxBroadcast, "stop_bg")), "Red");
        assert_eq!(super::super::fine::color_name(&ws::color(p, Kind::MuxBroadcast, "start_border")), "Transparent");
        assert_eq!((ws::text(p, Kind::MuxBroadcast, "start_icon"), ws::text(p, Kind::MuxBroadcast, "stop_icon")), ("play_arrow_rounded".to_string(), "stop_rounded".to_string()));
        assert_eq!(crate::icon_picker::label("play_arrow_rounded"), "Play Arrow Rounded");
        crate::widgets::palette_defaults(&mut n);
        assert_eq!((n.props.flex, n.props.flexible), (1, false));
    }

    /// The settings are saved with the project and read back the same; the agent reads and writes them by name.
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
        let view = crate::ai_builder::compact_node(n);
        assert_eq!((&view["props"]["broadcastLatency"], &view["props"]["audioChannel"], &view["props"]["showStreamingView"]), (&json!("low"), &json!("mono"), &json!(true)));
        let set = |p: &mut Project, props: serde_json::Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "broadcastLatency": "reduced", "startButtonText": "On air" })).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((ws::text(&n.props, Kind::MuxBroadcast, "latency"), ws::text(&n.props, Kind::MuxBroadcast, "start_text")), ("Reduced".to_string(), "On air".to_string()));
    }

    /// The export: a new broadcast is `FullMuxBroadcast(startColor: …)` (the helper's defaults are the panel's); the settings
    /// changed reach it, the start button's size, colours, text and icons, the corners, the stop button's.
    #[test]
    fn mux_settings_reach_the_export() {
        let (mut p, id) = project();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullMuxBroadcast(startColor: context.appColors.primary),"), "{code}");
        let widgets = crate::codegen::widgets_file(&p).text;
        assert!(widgets.contains("class FullMuxBroadcast extends StatefulWidget") && widgets.contains("'Start Stream'") && !widgets.contains("mux_"), "{widgets}");
        let n = p.pages[0].root.find_mut(id).unwrap();
        for (k, v) in [("radius", "12"), ("latency", "Low"), ("start_w", "200"), ("start_fill", "#123456ff"), ("start_radius", "8"), ("start_text", "Go live"), ("start_icon", "videocam"), ("stop_bg", "Primary"), ("live_text_color", "#ffffffff")] {
            n.props.spec.insert(k.into(), v.into());
        }
        n.props.height_mode = crate::model::SizeMode::Fixed;
        n.props.height = 300.0;
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullMuxBroadcast(height: 300.0, borderRadius: 12.0, latency: 'low', startWidth: 200.0, startColor: Color(0xFF123456), startRadius: 8.0, startText: 'Go live', liveTextStyle: TextStyle(color: Color(0xFFFFFFFF)), startIcon: Icons.videocam, stopColor: context.appColors.primary),"), "{code}");
    }

    /// Mux off in the settings: the original's error; on: none.
    #[test]
    fn mux_needs_mux_enabled() {
        let (mut p, id) = project();
        let n = p.pages[0].root.find(id).unwrap().clone();
        assert_eq!(super::rules(&p, &n), vec![(2, "Mux Broadcast Config: Mux Broadcast must be enabled in the project settings.".to_string())]);
        let entry = crate::diagnostics::entry(&p, &crate::diagnostics::Diagnostic { severity: crate::diagnostics::Severity::Error, message: super::rules(&p, &n)[0].1.clone(), at: None, blocks_export: false, file: None });
        assert_eq!((entry.title.as_str(), entry.message.as_str()), ("Mux Broadcast Config", "Mux Broadcast must be enabled in the project settings."));
        p.settings.insert("mux.enabled".into(), "true".into());
        assert!(super::rules(&p, &n).is_empty());
    }
}

/// MuxBroadcast's look and local behaviour in widgets.dart (`code()` and `build` say the same): Mux's live streaming
/// is an online service the export doesn't write. The camera's place is the builder picture's colours; Start shows «
/// ● Live », the time on air counting and the stop button, Stop goes back, the flip camera button turns the camera's
/// side (its colours mirrored). Nothing is sent anywhere. Its defaults are the panel's (54-muxbroadcast).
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
