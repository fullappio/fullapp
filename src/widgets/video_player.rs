//! VideoPlayer and MediaDisplay in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): a video from the network
//! or the app's assets in FFVideoPlayer (a helper class of flutter_flow_widgets.dart over video_player and chewie), and
//! a media path shown as a picture (ClipRRect and Image.network) or, for a video file (.mp4, .mov, .webm, .m3u8), in the
//! same FFVideoPlayer. The helper class, its imports and the packages (video_player, chewie) stay in codegen.rs
//! (`PACKAGES`, `widgets_file`), written only when the project has one of the two. Their rows are spec rows (`ROWS`,
//! `MEDIA_ROWS`); Width and Height are the widget's own stored `width` / `height` (the size pair, its % unit in spec
//! "width_unit" / "height_unit", ⚙ "width" / "height"), common stored fields.
//!
//! Kept as they were (PLAN_MIGRATION.md, bugs): Load on Page Load and Pause on Forward Navigation (and its ⚙) aren't
//! exported; a MediaDisplay's Cached isn't exported, nor its path's ⚙ for a picture; a picture in % is exported in
//! pixels (the number alone); a picture is always Image.network (an asset path too), a video always a network one.

use super::panel::{spec_rows, Editor, Row};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::{dart_str, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node, Props};
use crate::widget_specs::{head, r, F, R, SOURCE};
use serde_json::{json, Value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::VideoPlayer,
    description: "A video (FFVideoPlayer, over video_player and chewie) from a network address or an asset: its aspect ratio, playing on start, looping, controls, full \
        screen and speed menu. Width and Height are the widget's stored width / height (null: the parent's width at the aspect ratio).",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
};

pub static MEDIA: WidgetSpec = WidgetSpec {
    kind: Kind::MediaDisplay,
    description: "A media path shown as a picture (Image.network in a ClipRRect: radius and box fit) or, for a video file (.mp4, .mov, .webm, .m3u8), in FFVideoPlayer \
        with the video options. Width and Height are the widget's stored width / height; with no path, a sample photo (the stored image_seed).",
    props: &MEDIA_PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
};

/// The Video Player rows (right/strips/videoplayer), drawn by right::spec_ui.
pub(crate) static ROWS: &[R] = &[
    r("", "", F::Size),
    r("Aspect Ratio", "aspect", F::Opt),
    r("Video Type", "source", F::Choice(SOURCE, "Network")),
    r("Path", "path", F::Path("https://assets.mixkit.co/videos/529/529-720.mp4")),
    r("Auto Play", "autoplay", F::Switch(false)),
    r("Loop Video", "loop", F::Switch(true)),
    r("Show Controls", "controls", F::Switch(true)),
    r("Allow Full Screen", "fullscreen", F::Switch(true)),
    r("Include Playback Speed Menu", "speed", F::Switch(false)),
    r("Load on Page Load", "preload", F::Switch(true)),
    r("Pause on Forward Navigation", "pause_nav", F::Switch(true)),
];

/// The Media Display rows (right/strips/mediadisplay), drawn by right::spec_ui.
pub(crate) static MEDIA_ROWS: &[R] = &[
    r("Media Path", "path", F::Text("")),
    r("UI Builder View", "view", F::Choice(&["Image", "Video"], "Image")),
    head("Image Properties"),
    r("", "", F::Size),
    r("Border Radius", "radius", F::Num(8.0)),
    r("Box Fit", "fit", F::Fit("Cover")),
    r("Cached", "cached", F::Switch(false)),
    head("Video Player Properties"),
    r("Aspect Ratio", "aspect", F::Opt),
    r("Auto Play", "autoplay", F::Switch(false)),
    r("Loop Video", "loop", F::Switch(true)),
    r("Show Controls", "controls", F::Switch(true)),
    r("Allow Full Screen", "fullscreen", F::Switch(true)),
    r("Include Playback Speed Menu", "speed", F::Switch(false)),
    r("Pause on Forward Navigation", "pause_nav", F::Switch(true)),
];

/// Box Fit (label, BoxFit's name), in the panel's order (widget_specs::FIT_ICONS).
pub(super) const FITS: &[(&str, &str)] = &[("Fill", "fill"), ("Contain", "contain"), ("Cover", "cover"), ("Fit Width", "fitWidth"), ("Fit Height", "fitHeight"), ("None", "none"),
    ("Scale Down", "scaleDown")];
pub(super) const FIT_NAMES: &[&str] = &["fill", "contain", "cover", "fitWidth", "fitHeight", "none", "scaleDown"];
/// UI Builder View (label, the agent's name).
const VIEWS: &[(&str, &str)] = &[("Image", "image"), ("Video", "video")];

/// A source row (Video Type, Audio Type, PDF Source: spec "source", "Network" or "Asset") as the helper class's
/// `isAsset`; its label and help are the widget's.
pub(super) const IS_ASSET: PropSpec = PropSpec { name: "isAsset", label: "Video Type", ty: PropType::Bool, optional: true, help: "", binding: None, fields: &["spec.source"],
    get: is_asset_value, set: set_is_asset };

const ASPECT_RATIO: PropSpec = spec_prop!("aspectRatio", "Aspect Ratio", PropType::Number, SpecValue::Number, "aspect", None,
    "width / height of the video (FFVideoPlayer's aspectRatio); null or \"\": the video's own");
const AUTO_PLAY: PropSpec = spec_prop!("autoPlay", "Auto Play", PropType::Bool, SpecValue::Bool, "autoplay", Some("autoplay"), "plays on start; null: off");
const LOOPING: PropSpec = spec_prop!("looping", "Loop Video", PropType::Bool, SpecValue::Bool, "loop", Some("loop"), "null: on");
const SHOW_CONTROLS: PropSpec = spec_prop!("showControls", "Show Controls", PropType::Bool, SpecValue::Bool, "controls", Some("controls"), "null: on");
const ALLOW_FULL_SCREEN: PropSpec = spec_prop!("allowFullScreen", "Allow Full Screen", PropType::Bool, SpecValue::Bool, "fullscreen", Some("fullscreen"), "null: on");
const ALLOW_SPEED: PropSpec = spec_prop!("allowPlaybackSpeedChanging", "Include Playback Speed Menu", PropType::Bool, SpecValue::Bool, "speed", Some("speed"),
    "the playback speed menu; null: off");
/// Pause on Forward Navigation, with the ⚙ of the panel (`pause_nav`); not exported.
pub(super) const PAUSE_ON_NAVIGATION: PropSpec = spec_prop!("pauseOnForwardNavigation", "Pause on Forward Navigation", PropType::Bool, SpecValue::Bool, "pause_nav",
    Some("pause_nav"), "pauses when another page opens over this one; null: on; not exported (nor its ⚙)");

static PROPS: [PropSpec; 10] = [
    ASPECT_RATIO,
    PropSpec { help: "the path is an asset of the app (Video Type Asset); false: a network address (Network); null: false", ..IS_ASSET },
    spec_prop!("path", "Path", PropType::Text, SpecValue::Text, "path", Some("path"), "the video's address or asset path; null: a sample video"),
    PropSpec { help: "plays on start; null: off (the panel has no ⚙ for it; the export reads one)", ..AUTO_PLAY },
    LOOPING,
    SHOW_CONTROLS,
    ALLOW_FULL_SCREEN,
    ALLOW_SPEED,
    spec_prop!("loadOnPageLoad", "Load on Page Load", PropType::Bool, SpecValue::Bool, "preload", None, "null: on; not exported"),
    PropSpec { binding: None, help: "pauses when another page opens over this one; null: on; not exported", ..PAUSE_ON_NAVIGATION },
];

static MEDIA_PROPS: [PropSpec; 12] = [
    spec_prop!("path", "Media Path", PropType::Text, SpecValue::Text, "path", Some("path"),
        "a picture's or a video file's address or asset path (a video: it ends in .mp4, .mov, .webm or .m3u8); null or empty: a sample photo; its ⚙ is exported for a video only"),
    spec_prop!("uiBuilderView", "UI Builder View", PropType::Choice(&["image", "video"]), SpecValue::Choice(VIEWS), "view", None,
        "what the canvas shows (image or video); null: image; not exported"),
    // Not `radius`: the stored one is another field.
    spec_prop!("borderRadius", "Border Radius", PropType::Number, SpecValue::Number, "radius", Some("radius"), "the picture's corners (BorderRadius.circular); null: 8; \"\": 0"),
    spec_prop!("fit", "Box Fit", PropType::Choice(FIT_NAMES), SpecValue::Choice(FITS), "fit", None, "the picture's BoxFit; null: cover"),
    spec_prop!("cached", "Cached", PropType::Bool, SpecValue::Bool, "cached", None, "null: off; not exported"),
    ASPECT_RATIO,
    AUTO_PLAY,
    LOOPING,
    SHOW_CONTROLS,
    ALLOW_FULL_SCREEN,
    ALLOW_SPEED,
    PAUSE_ON_NAVIGATION,
];

/// The Video Player and Media Display sections: their rows.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(spec_rows))];

/// A source row as the agent reads it: true for Asset, false for Network, null while unset, else the text.
fn is_asset_value(p: &Props) -> Value {
    match p.spec.get("source").map(String::as_str) {
        None => Value::Null,
        Some("Asset") => json!(true),
        Some("Network") => json!(false),
        Some(other) => json!(other),
    }
}

fn set_is_asset(p: &mut Props, v: Value) -> Result<(), String> {
    let text = match v {
        Value::Null => {
            p.spec.remove("source");
            return Ok(());
        }
        Value::Bool(true) => "Asset".to_string(),
        Value::Bool(false) => "Network".to_string(),
        Value::String(s) => s,
        v => return Err(format!("\"isAsset\" can't be {v}")),
    };
    p.spec.insert("source".into(), text);
    Ok(())
}

/// `FFVideoPlayer(path: …, isAsset: …, width: …, height: …, aspectRatio: …, autoPlay: …, looping: …, showControls: …,
/// allowFullScreen: …, allowPlaybackSpeedChanging: …)` on one line: a VideoPlayer, or a MediaDisplay's video (a network
/// one).
pub fn video_code(g: &Gen, n: &Node) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let w = g.dimension(p, "width", p.width_mode, p.width).unwrap_or_else(|| "null".into());
    let h = g.dimension(p, "height", p.height_mode, p.height).unwrap_or_else(|| "null".into());
    let aspect = ws::opt(p, k, "aspect").map(|a| format!("{a:.3}")).unwrap_or_else(|| "null".into());
    let source = if k == Kind::VideoPlayer { ws::text(p, k, "source") } else { "Network".into() };
    Call::new("FFVideoPlayer")
        .one_line()
        .arg("path", g.spec_text(p, k, "path"))
        .arg("isAsset", (source == "Asset").to_string())
        .arg("width", w)
        .arg("height", h)
        .arg("aspectRatio", aspect)
        .arg("autoPlay", g.spec_on(p, k, "autoplay"))
        .arg("looping", g.spec_on(p, k, "loop"))
        .arg("showControls", g.spec_on(p, k, "controls"))
        .arg("allowFullScreen", g.spec_on(p, k, "fullscreen"))
        .arg("allowPlaybackSpeedChanging", g.spec_on(p, k, "speed"))
}

/// A MediaDisplay (right/mediadisplay): FFVideoPlayer for a video path, else `ClipRRect(borderRadius: …, child:
/// Image.network(…, width: …, height: …, fit: …))` on one line (a sample photo without a path).
pub fn media_code(g: &Gen, n: &Node) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let path = ws::text(p, k, "path");
    let lower = path.to_lowercase();
    let file = lower.split('?').next().unwrap_or("").to_string();
    if [".mp4", ".mov", ".webm", ".m3u8"].iter().any(|e| file.ends_with(e)) {
        return video_code(g, n);
    }
    let source = if path.trim().is_empty() { format!("'https://picsum.photos/seed/{}/600'", p.image_seed) } else { dart_str(path.trim()) };
    let image = Call::new("Image.network")
        .inline(source)
        .arg("width", format!("{:.1}", g.number(p, "width", p.width)))
        .arg("height", format!("{:.1}", g.number(p, "height", p.height)))
        .arg("fit", format!("BoxFit.{}", crate::codegen::fit_dart(&ws::text(p, k, "fit"))));
    Call::new("ClipRRect").one_line().arg("borderRadius", format!("BorderRadius.circular({:.1})", g.number(p, "radius", ws::num(p, k, "radius")))).arg_call("child", image)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::VideoPlayer).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["isAsset"]["type"], &props["isAsset"]["label"]), (&json!("boolean"), &json!("Video Type")));
        assert_eq!((&props["looping"]["default"], &props["looping"]["bindable"]), (&Value::Null, &json!("loop")));
        let schema = crate::widgets::schema(Kind::MediaDisplay).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::MEDIA.props.len());
        assert_eq!((&props["fit"]["choices"], &props["uiBuilderView"]["choices"]), (&json!(super::FIT_NAMES), &json!(["image", "video"])));
        assert_eq!(props["pauseOnForwardNavigation"]["bindable"], json!("pause_nav"));
    }

    /// The agent's source, path, aspect ratio and switches reach FFVideoPlayer; null gives the rows' defaults back.
    #[test]
    fn set_props_takes_flutter_names_on_a_video_player() {
        let mut p = Project::blank("Video");
        let video = Node::new(Kind::VideoPlayer);
        let id = video.id;
        p.pages[0].root.children.push(video);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "isAsset": true, "path": "assets/videos/a.mp4", "aspectRatio": 1.5, "autoPlay": true, "looping": false, "showControls": false,
            "allowFullScreen": false, "allowPlaybackSpeedChanging": true, "loadOnPageLoad": false, "pauseOnForwardNavigation": false })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FFVideoPlayer(path: 'assets/videos/a.mp4', isAsset: true, width: null, height: null, aspectRatio: 1.500, autoPlay: true, looping: false, \
            showControls: false, allowFullScreen: false, allowPlaybackSpeedChanging: true),"), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.spec.get("source").map(String::as_str), stored.spec.get("preload").map(String::as_str)), (Some("Asset"), Some("false")));
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["isAsset"], &view["props"]["aspectRatio"], &view["props"]["looping"]), (&json!(true), &json!(1.5), &json!(false)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "isAsset": null, "path": null, "aspectRatio": null, "autoPlay": null, "looping": null, "showControls": null, "allowFullScreen": null,
            "allowPlaybackSpeedChanging": null })).unwrap();
        assert!(crate::codegen::page_file(&p, &p.pages[0]).text.contains("FFVideoPlayer(path: 'https://assets.mixkit.co/videos/529/529-720.mp4', isAsset: false, \
            width: null, height: null, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),"));
        let e = set(&mut p, json!({ "isAsset": 1 })).unwrap_err();
        assert!(e.contains("\"isAsset\" can't be 1"), "{e}");
    }

    /// The agent's path, radius and fit reach the MediaDisplay's picture; a video path gives FFVideoPlayer with the
    /// video options.
    #[test]
    fn set_props_takes_flutter_names_on_a_media_display() {
        let mut p = Project::blank("Media");
        let media = Node::new(Kind::MediaDisplay);
        let id = media.id;
        p.pages[0].root.children.push(media);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "path": "https://example.com/a.jpg", "borderRadius": 12, "fit": "fitWidth", "cached": true, "uiBuilderView": "video" })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("ClipRRect(borderRadius: BorderRadius.circular(12.0), child: Image.network('https://example.com/a.jpg', width: 300.0, height: 300.0, \
            fit: BoxFit.fitWidth)),"), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.spec.get("fit").map(String::as_str), stored.spec.get("view").map(String::as_str)), (Some("Fit Width"), Some("Video")));
        set(&mut p, json!({ "path": "https://example.com/a.mp4", "aspectRatio": 2, "autoPlay": true, "allowPlaybackSpeedChanging": true })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FFVideoPlayer(path: 'https://example.com/a.mp4', isAsset: false, width: 300.0, height: 300.0, aspectRatio: 2.000, autoPlay: true, \
            looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: true),"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["uiBuilderView"], &view["props"]["borderRadius"], &view["props"]["cached"]), (&json!("video"), &json!(12), &json!(true)));
        let e = set(&mut p, json!({ "fit": "stretch" })).unwrap_err();
        assert!(e.contains("\"fit\" is one of"), "{e}");
    }
}
