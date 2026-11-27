use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node};
use crate::editor::property::widget_specs::{F, R, SOURCE, h, head, r};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, LETTER_SPACING, LINE_HEIGHT, OVERFLOW, SHADOWS, TEXT_ALIGN, THEME_STYLE};
use super::video_player::{IS_ASSET, PAUSE_ON_NAVIGATION, pause_on_navigation};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, spec_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::AudioPlayer,
    label: "AudioPlayer",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: Some("Audio Player"),
    packages: &["assets_audio_player", "assets_audio_player_web"],
    stored: &[],
    description: "An audio player («audio_player», over FlutterFlow's assets_audio_player) for a network address or an asset: a title in its text style, the player's \
        colours and elevation, and the playback duration's style.",
    props: &PROPS,
    rules: audio_rules,
    icon: super::WidgetIcon::new("material", '\u{f0d0}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Pause on Forward Navigation"],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fill;
    *p.text_mut() = "Audio title".into();
    *p.label_mut() = "https://example.com/audio.mp3".into();
    *p.fill_mut() = ColorRef::theme("Secondary Background");
    *p.style_mut() = "Title Large".into();
    *p.color_mut() = ColorRef::theme("Primary Text");
    p.button_mut().font_weight = 0;
    *p.radius_mut() = 12.0;
}

pub(crate) static ROWS: &[R] = &[
    head("Audio Options"),
    r("Title", "title", F::Text("Title")),
    r("Audio Type", "source", F::Choice(SOURCE, "Network")),
    r("Path", "path", F::Path("https://filesamples.com/samples/audio/mp3/sample3.mp3")),
    r("Pause on Forward Navigation", "pause_nav", F::Switch(true)),
    r("Play in Background", "background", F::Choice(&["Enabled", "Disabled, restore on foreground", "Disabled, pause"], "Disabled, restore on foreground")),
    head("Audio Player Properties"),
    h("Fill Color", "fill", F::Color("Secondary Background")), h("Playback Button Color", "button", F::Color("Primary")),
    h("Active Track Color", "active", F::Color("Primary")), h("Inactive Track Color", "inactive", F::Color("Alternate")),
    h("Elevation", "elevation", F::Num(0.0)),
    r("Title Text Style", "", F::TextBlock),
    head("Playback Duration Text Style"),
    r("Theme Text Style", "duration.style", F::Style("Label Medium")),
    h("Font Size", "duration.size", F::Opt), h("Text Color", "duration.color", F::Color("")),
];

fn audio_rules(_: &crate::core::model::Project, n: &Node) -> Vec<(u8, String)> {
    let p = &n.props;
    if crate::editor::property::widget_specs::text(p, n.kind, "path").trim().is_empty() && !p.bindings.contains_key("path") {
        return vec![(2, "AudioPlayer's Path is empty: set the audio file's address or asset.".into())];
    }
    vec![]
}

const BACKGROUND: &[(&str, &str)] = &[("Disabled, restore on foreground", "disabledRestoreOnForeground"), ("Disabled, pause", "disabledPause"), ("Enabled", "enabled")];

static PROPS: [PropSpec; 24] = [
    spec_prop!("title", "Title", PropType::Text, SpecValue::Text, "title", Some("title"), "the title above the track; null: none"),
    PropSpec { label: "Audio Type", help: "the url is an asset of the app (Audio Type Asset); false: a network address (Network); null: false", ..IS_ASSET },
    spec_prop!("url", "Path", PropType::Text, SpecValue::Text, "path", Some("path"), "the audio file's address or asset path; null: a sample file"),
    PAUSE_ON_NAVIGATION.with_ff("audioPlayer.pauseOnNavigateValue"),
    spec_prop!("playInBackground", "Play in Background", PropType::Choice(&["disabledRestoreOnForeground", "disabledPause", "enabled"]), SpecValue::Choice(BACKGROUND),
        "background", None, "assets_audio_player's PlayInBackground; null: disabledRestoreOnForeground"),
    spec_prop!("fillColor", "Fill Color", PropType::Color, SpecValue::Color, "fill", Some("fill"), "the player's background; null: Secondary Background; \"\": none").with_ff("audioPlayer.fillColorValue"),
    spec_prop!("playbackButtonColor", "Playback Button Color", PropType::Color, SpecValue::Color, "button", Some("button"), "null: Primary; \"\": the helper's own").with_ff("audioPlayer.playbackButtonColorValue"),
    spec_prop!("activeTrackColor", "Active Track Color", PropType::Color, SpecValue::Color, "active", Some("active"), "null: Primary; \"\": the helper's own").with_ff("audioPlayer.activeTrackColorValue"),
    spec_prop!("inactiveTrackColor", "Inactive Track Color", PropType::Color, SpecValue::Color, "inactive", Some("inactive"), "null: Alternate; \"\": the helper's own").with_ff("audioPlayer.inactiveTrackColorValue"),
    spec_prop!("playerElevation", "Elevation", PropType::Number, SpecValue::Number, "elevation", Some("elevation"), "«audio_player»'s elevation; null: 0").with_ff("audioPlayer.elevationValue"),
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

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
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
    let background = BACKGROUND.iter().find(|(label, _)| *label == ws::text(p, k, "background")).map_or("disabledRestoreOnForeground", |(_, name)| *name);
    if background != "disabledRestoreOnForeground" {
        c = c.arg("playInBackground", crate::export::codegen::dart_str(background));
    }
    c
}
