//! AudioPlayer in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): an audio file from the network or the
//! app's assets in FFAudioPlayer (a helper class of flutter_flow_widgets.dart over FlutterFlow's fork of
//! assets_audio_player), with its title in the Title Text Style (the text block: props of crate::widgets::text, editor
//! right::text_block, without Styling), its colours and elevation, and the playback duration's own style. The helper
//! class, its import and the packages (assets_audio_player, assets_audio_player_web) come from
//! the registry entry (`packages`) and crate::widgets::support (`helpers`), written only when the project has one; the Play Sound / Stop Sound actions (just_audio) are in
//! actions.rs. Its rows are spec rows (`ROWS`).
//!
//! Kept as they were (PLAN_MIGRATION.md, bugs): the stored `text`, `label`, `fill` and `radius` of a new player (Audio
//! title, a sample address) have no row and are never exported. Fixed: Pause on Forward Navigation (and its ⚙) and Play
//! in Background are FFAudioPlayer's pauseOnNavigate and playInBackground, the Title Text Style's Text Align and Text
//! Overflow Replacement its titleAlign and titleOverflow (they were shown and saved only); italic, underline and
//! strikethrough, which the panel has no Styling row for (right/strips/audioplayer), are neither the agent's nor
//! exported (they were exported, invisible in the panel).

use super::panel::{spec_rows, Editor, Row};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, LETTER_SPACING, LINE_HEIGHT, OVERFLOW, SHADOWS, TEXT_ALIGN, THEME_STYLE};
use super::video_player::{pause_on_navigation, IS_ASSET, PAUSE_ON_NAVIGATION};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node};
use crate::widget_specs::{h, head, r, F, R, SOURCE};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::AudioPlayer,
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: Some("Audio Player"),
    packages: &["assets_audio_player", "assets_audio_player_web"],
    stored: &[],
    description: "An audio player («audio_player», over FlutterFlow's assets_audio_player) for a network address or an asset: a title in its text style, the player's \
        colours and elevation, and the playback duration's style.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

/// The Audio Player rows (right/strips/audioplayer), drawn by right::spec_ui.
pub(crate) static ROWS: &[R] = &[
    head("Audio Options"),
    r("Title", "title", F::Text("")),
    r("Audio Type", "source", F::Choice(SOURCE, "Network")),
    r("Path", "path", F::Path("https://filesamples.com/samples/audio/mp3/sample3.mp3")),
    r("Pause on Forward Navigation", "pause_nav", F::Switch(true)),
    r("Play in Background", "background", F::Choice(&["Disabled, restore on foreground", "Disabled", "Enabled"], "Disabled, restore on foreground")),
    head("Audio Player Properties"),
    h("Fill Color", "fill", F::Color("Secondary Background")), h("Playback Button Color", "button", F::Color("Primary")),
    h("Active Track Color", "active", F::Color("Primary")), h("Inactive Track Color", "inactive", F::Color("Alternate")),
    h("Elevation", "elevation", F::Num(0.0)),
    r("Title Text Style", "", F::TextBlock),
    // right/strips/audioplayer: the time under the track has its own style.
    head("Playback Duration Text Style"),
    r("Theme Text Style", "duration.style", F::Style("Label Medium")),
    h("Font Size", "duration.size", F::Opt), h("Text Color", "duration.color", F::Color("")),
];

/// Play in Background (label, the agent's name).
const BACKGROUND: &[(&str, &str)] = &[("Disabled, restore on foreground", "disabledRestoreOnForeground"), ("Disabled", "disabled"), ("Enabled", "enabled")];

static PROPS: [PropSpec; 24] = [
    spec_prop!("title", "Title", PropType::Text, SpecValue::Text, "title", Some("title"), "the title above the track; null: none"),
    PropSpec { label: "Audio Type", help: "the url is an asset of the app (Audio Type Asset); false: a network address (Network); null: false", ..IS_ASSET },
    spec_prop!("url", "Path", PropType::Text, SpecValue::Text, "path", Some("path"), "the audio file's address or asset path; null: a sample file"),
    PAUSE_ON_NAVIGATION,
    spec_prop!("playInBackground", "Play in Background", PropType::Choice(&["disabledRestoreOnForeground", "disabled", "enabled"]), SpecValue::Choice(BACKGROUND),
        "background", None, "assets_audio_player's PlayInBackground; null: disabledRestoreOnForeground"),
    spec_prop!("fillColor", "Fill Color", PropType::Color, SpecValue::Color, "fill", Some("fill"), "the player's background; null: Secondary Background; \"\": none"),
    spec_prop!("playbackButtonColor", "Playback Button Color", PropType::Color, SpecValue::Color, "button", Some("button"), "null: Primary; \"\": the helper's own"),
    spec_prop!("activeTrackColor", "Active Track Color", PropType::Color, SpecValue::Color, "active", Some("active"), "null: Primary; \"\": the helper's own"),
    spec_prop!("inactiveTrackColor", "Inactive Track Color", PropType::Color, SpecValue::Color, "inactive", Some("inactive"), "null: Alternate; \"\": the helper's own"),
    // Not `elevation`: the stored one is another field (not exported).
    spec_prop!("playerElevation", "Elevation", PropType::Number, SpecValue::Number, "elevation", Some("elevation"), "«audio_player»'s elevation; null: 0"),
    PropSpec { label: "Title Text Style › Theme Text Style", help: "the title's theme text style; empty for Title Large", ..THEME_STYLE },
    FONT_FAMILY,
    FONT_WEIGHT,
    BOLD,
    FONT_SIZE,
    COLOR,
    LINE_HEIGHT,
    LETTER_SPACING,
    PropSpec { help: "the title's textAlign", ..TEXT_ALIGN },
    PropSpec { help: "the title's overflow", ..OVERFLOW },
    SHADOWS,
    spec_prop!("durationThemeStyle", "Playback Duration Text Style › Theme Text Style", PropType::Text, SpecValue::Text, "duration.style", None,
        "the playback duration's theme text style; null: Label Medium"),
    spec_prop!("durationFontSize", "Playback Duration Text Style › Font Size", PropType::Number, SpecValue::Number, "duration.size", Some("duration.size"),
        "null or \"\": the style's"),
    spec_prop!("durationColor", "Playback Duration Text Style › Text Color", PropType::Color, SpecValue::Color, "duration.color", Some("duration.color"),
        "null or \"\": the style's"),
];

/// The Audio Player section (its title hidden: Audio Options follows Value Key): its rows.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(spec_rows))];

/// `FFAudioPlayer(url: …, isAsset: …, title: …, titleStyle: …, elevation: …, durationTextStyle: …)` on one line, then
/// the colours that aren't Unset.
pub fn code(g: &Gen, n: &Node) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    // No Styling row in the panel (right/strips/audioplayer): the title is never italic, underlined or struck through.
    let mut title = p.clone();
    *title.italic_mut() = false;
    *title.underline_mut() = false;
    title.button_mut().strikethrough = false;
    let mut c = Call::new(g.names.audio_player)
        .one_line()
        .arg("url", g.spec_text(p, k, "path"))
        .arg("isAsset", (ws::text(p, k, "source") == "Asset").to_string())
        .arg("title", g.spec_text(p, k, "title"))
        .arg("titleStyle", g.text_style_code(&title, if p.style().is_empty() { "Title Large" } else { p.style() }))
        .arg("elevation", format!("{:.1}", g.number(p, "elevation", ws::num(p, k, "elevation"))))
        .arg("durationTextStyle", g.spec_style(p, k, "duration"));
    for (key, arg) in [("fill", "fillColor"), ("button", "playbackButtonColor"), ("active", "activeTrackColor"), ("inactive", "inactiveTrackColor")] {
        if let Some(color) = g.spec_color(p, k, key) {
            c = c.arg(arg, color);
        }
    }
    for (name, value) in super::text::align_overflow(p) {
        c = c.arg(if name == "textAlign" { "titleAlign" } else { "titleOverflow" }, value);
    }
    if let Some(pause) = pause_on_navigation(g, p, k) {
        c = c.arg("pauseOnNavigate", pause);
    }
    // Play in Background, by name (FFAudioPlayer reads assets_audio_player's PlayInBackground).
    let background = BACKGROUND.iter().find(|(label, _)| *label == ws::text(p, k, "background")).map_or("disabledRestoreOnForeground", |(_, name)| *name);
    if background != "disabledRestoreOnForeground" {
        c = c.arg("playInBackground", crate::codegen::dart_str(g.names, background));
    }
    c
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): FFAudioPlayer (widgets/dart_helpers.rs) before
/// the audio plays: `Material(color: fill, elevation:, borderRadius: 8) › Padding(12) › Column(min, start)` of its title
/// (when set: `Text(title, style: titleStyle, textAlign:, overflow:)`) and a `Row` of `IconButton(iconSize: 40,
/// Icons.play_circle_fill in the playback colour)` (56 square) and `Expanded(Row([Expanded(Slider(value: 0)),
/// Text('00:00 / 00:00', style: durationTextStyle)]))` — the duration of a file the editor doesn't load.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose::{self, MaterialSpec};
    use crate::layout::geom::{Axis, Edges};
    use crate::layout::prim::{CrossAxisAlignment, FlexSpec, MainAxisSize};
    use crate::layout::{reserved, style};
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let g = crate::codegen::Gen::new(cx.project);
    let call = crate::layout::forms::Dart::parse(&code(&g, n).flat()).unwrap_or_default();
    let mut kids = Vec::new();
    let title = cx.rt.resolve(&ws::text(p, k, "title"));
    if !title.is_empty() {
        let mut props = p.clone();
        *props.italic_mut() = false;
        *props.underline_mut() = false;
        props.button_mut().strikethrough = false;
        if props.style().is_empty() {
            *props.style_mut() = "Title Large".into();
        }
        kids.push(reserved::text(cx, &props, title));
    }
    let color = |key: &str| match ws::color(p, k, key) {
        crate::model::ColorRef::None => None,
        c => Some(c),
    };
    let button_color = color("button").map_or(crate::layout::forms::ON_SURFACE_VARIANT, |c| cx.color(&c));
    // `playing ? Icons.pause_circle_filled : Icons.play_circle_fill`: playing once tapped in the preview (`RtVal.on`).
    let playing = cx.preview() && crate::layout::forms::rt_val(cx, n).and_then(|v| v.on).unwrap_or(false);
    let icon = super::icon::icon_box(cx, if playing { "pause_circle_filled" } else { "play_circle_fill" }, 40.0, button_color);
    let icon = compose::padding(&mut cx.tree, Edges::all(8.0), Some(icon));
    let icon = compose::constrained_box(&mut cx.tree, crate::layout::Constraints { min_w: 48.0, max_w: f64::INFINITY, min_h: 48.0, max_h: f64::INFINITY }, Some(icon));
    // Slider(value: 0, activeColor:, inactiveColor:): the Slider of the registry, at its start.
    let mut slider = Node::new(crate::model::Kind::Slider);
    slider.id = n.id;
    slider.children.clear();
    *slider.props.min_mut() = 0.0;
    *slider.props.max_mut() = 1.0;
    *slider.props.value_mut() = 0.0;
    *slider.props.color_mut() = color("active").unwrap_or(crate::model::ColorRef::Custom([0x67, 0x50, 0xA4, 0xFF]));
    slider.props.form_mut().inactive_color = color("inactive").unwrap_or(crate::model::ColorRef::Custom([0xE8, 0xDE, 0xF8, 0xFF]));
    let slider = super::slider::build(cx, &slider);
    let slider = compose::expanded(&mut cx.tree, 1, slider);
    let span = style::dart_span(cx, call.get("durationTextStyle").unwrap_or(""), "00:00 / 00:00".into(), style::BODY_MEDIUM);
    let duration = reserved::span_text(cx, span, crate::layout::text::TextAlign::Start, None);
    let row = FlexSpec { cross_axis_alignment: CrossAxisAlignment::Center, ..FlexSpec::default() };
    let inner = compose::flex(&mut cx.tree, row.clone(), &[slider, duration]);
    let inner = compose::expanded(&mut cx.tree, 1, inner);
    kids.push(compose::flex(&mut cx.tree, row, &[icon, inner]));
    let column = compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Vertical, main_axis_size: MainAxisSize::Min, cross_axis_alignment: CrossAxisAlignment::Start, ..FlexSpec::default() }, &kids);
    let padded = compose::padding(&mut cx.tree, Edges::all(12.0), Some(column));
    let fill = color("fill").map_or(0, |c| cx.color(&c));
    compose::material(&mut cx.tree, MaterialSpec { color: fill, elevation: ws::num(p, k, "elevation") as f64, radius: Some([8.0; 4]), ..MaterialSpec::default() }, Some(padded))
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    /// FFAudioPlayer's button is `pause_circle_filled` while playing (a tap in the preview: `RtVal.on`).
    #[test]
    fn the_preview_plays_and_pauses() {
        let mut p = Project::blank("Audio");
        let player = Node::new(Kind::AudioPlayer);
        let id = player.id;
        p.pages[0].root.children.push(player);
        let mut rt = crate::canvas::editor_runtime(&p);
        let icons = |rt: &crate::render::Runtime| crate::layout::built_texts_and_icons(&p, rt, crate::layout::Mode::Exact).1;
        assert!(icons(&rt).iter().any(|i| i == "play_circle_fill"), "{:?}", icons(&rt));
        rt.vals.entry(id).or_default().on = Some(true);
        assert!(icons(&rt).iter().any(|i| i == "pause_circle_filled"), "{:?}", icons(&rt));
    }

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::FLUTTERFLOW, Kind::AudioPlayer).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["isAsset"]["label"], &props["url"]["bindable"]), (&json!("Audio Type"), &json!("path")));
        assert_eq!(props["playInBackground"]["choices"].as_array().unwrap().len(), 3);
        assert_eq!((&props["themeStyle"]["default"], &props["durationColor"]["type"]), (&json!("Title Large"), &json!("color")));
    }

    /// The agent's title, source, colours, elevation and styles reach FFAudioPlayer; null gives the rows' defaults
    /// back.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Audio");
        let audio = Node::new(Kind::AudioPlayer);
        let id = audio.id;
        p.pages[0].root.children.push(audio);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "title": "Hi", "isAsset": true, "url": "assets/audios/a.mp3", "fillColor": "#112233", "playbackButtonColor": "Secondary", "activeTrackColor": "",
            "inactiveTrackColor": null, "playerElevation": 3, "themeStyle": "Body Large", "color": null, "durationThemeStyle": "Body Small", "durationFontSize": 12,
            "durationColor": "Primary", "playInBackground": "enabled" })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FFAudioPlayer(url: 'assets/audios/a.mp3', isAsset: true, title: 'Hi', titleStyle: FlutterFlowTheme.of(context).bodyLarge, elevation: 3.0, \
            durationTextStyle: FlutterFlowTheme.of(context).bodySmall.override(fontSize: 12.0, color: FlutterFlowTheme.of(context).primary), fillColor: Color(0xFF112233), \
            playbackButtonColor: FlutterFlowTheme.of(context).secondary, inactiveTrackColor: FlutterFlowTheme.of(context).alternate, playInBackground: 'enabled'),"), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.spec.get("background").map(String::as_str), stored.spec.get("duration.size").map(String::as_str)), (Some("Enabled"), Some("12")));
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["activeTrackColor"], &view["props"]["playerElevation"], &view["props"]["durationColor"]), (&json!(""), &json!(3), &json!("Primary")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        let e = set(&mut p, json!({ "playInBackground": "always" })).unwrap_err();
        assert!(e.contains("\"playInBackground\" is one of"), "{e}");
    }

    /// Pause on Forward Navigation (and its ⚙), Play in Background and the title's Text Align / Overflow are exported;
    /// italic, underline and strikethrough (no Styling row in the panel) aren't.
    #[test]
    fn the_player_takes_its_shown_settings_only() {
        let mut p = Project::blank("Audio");
        p.app_state.push(crate::model::Variable::new("flag", crate::model::VarType::Boolean, "true"));
        let mut audio = Node::new(Kind::AudioPlayer);
        audio.props.spec.insert("background".into(), "Enabled".into());
        *audio.props.text_align_mut() = crate::model::TextAlignment::Center;
        *audio.props.text_overflow_mut() = Some(crate::model::TextOverflowMode::Clip);
        *audio.props.italic_mut() = true;
        *audio.props.underline_mut() = true;
        audio.props.bindings.insert("pause_nav".into(), serde_json::from_value(json!({ "source": "AppState", "name": "flag", "ty": "Boolean" })).unwrap());
        p.pages[0].root.children.push(audio);
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("titleAlign: TextAlign.center, titleOverflow: TextOverflow.clip, pauseOnNavigate: FFAppState().flag, playInBackground: 'enabled'),"), "{code}");
        assert!(!code.contains("FontStyle.italic") && !code.contains("TextDecoration"), "{code}");
        assert!(crate::widgets::schema(&crate::codegen::Names::FLUTTERFLOW, Kind::AudioPlayer).unwrap()["props"].get("italic").is_none());
    }
}
