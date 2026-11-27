use crate::export::codegen::{Gen, dart_str};
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, WidgetProps};
use crate::editor::property::widget_specs::{F, R, SOURCE, h, head, r};
use serde_json::{Value, json};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, spec_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::VideoPlayer,
    label: "VideoPlayer",
    new: new_video_player_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(video_code(g, n)),
    rows: ROWS,
    title: Some("Video Player"),
    packages: &["video_player", "chewie"],
    stored: &[],
    description: "A video («video_player», over video_player and chewie) from a network address or an asset: its aspect ratio, playing on start, looping, controls, full \
        screen and speed menu. Width and Height are the widget's stored width / height (null: the parent's width at the aspect ratio).",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("material", '\u{e6a5}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Allow Full Screen", "Auto Play", "Include Playback Speed Menu", "Loop Video", "Show Controls", "Pause on Forward Navigation"],
    plain_half: &["aspect"],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_video_player_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.radius_mut() = 8.0;
    *p.label_mut() = "https://assets.mixkit.co/videos/529/529-720.mp4".into();
}

pub static MEDIA: WidgetSpec = WidgetSpec {
    kind: Kind::MediaDisplay,
    label: "MediaDisplay",
    new: new_media_display_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(media_code(g, n)),
    rows: MEDIA_ROWS,
    title: Some("Media Display"),
    packages: &["video_player", "chewie"],
    stored: &[],
    description: "A media path shown as a picture (Image.network in a ClipRRect: radius and box fit) or, for a video file (.mp4, .mov, .webm, .m3u8), in «video_player» \
        with the video options. Width and Height are the widget's stored width / height; with no path, a sample photo (the stored image_seed).",
    props: &MEDIA_PROPS,
    rules: media_rules,
    icon: super::WidgetIcon::new("material", '\u{f272}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Allow Full Screen", "Auto Play", "Include Playback Speed Menu", "Loop Video", "Pause on Forward Navigation", "Show Controls"],
    plain_half: &["aspect"],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_media_display_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fixed;
    p.width = 300.0;
    p.height_mode = SizeMode::Fixed;
    p.height = 300.0;
    *p.radius_mut() = 8.0;
    *p.image_seed_mut() = 7;
    *p.label_mut() = crate::core::model::default_photo();
}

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

pub(crate) static MEDIA_ROWS: &[R] = &[
    r("Media Path", "path", F::Text("")),
    r("UI Builder View", "view", F::Choice(&["Image", "Video Player"], "Image")),
    head("Image Properties"),
    r("", "", F::Size),
    r("Border Radius", "radius", F::Num(8.0)),
    r("Box Fit", "fit", F::Fit("Cover")),
    r("Cached", "cached", F::Switch(false)),
    head("Video Player Properties"),
    h("Width", "video_w", F::Num(300.0)), h("Height", "video_h", F::Opt),
    r("Aspect Ratio", "aspect", F::Opt),
    r("Auto Play", "autoplay", F::Switch(false)),
    r("Loop Video", "loop", F::Switch(true)),
    r("Show Controls", "controls", F::Switch(true)),
    r("Allow Full Screen", "fullscreen", F::Switch(true)),
    r("Include Playback Speed Menu", "speed", F::Switch(false)),
    r("Pause on Forward Navigation", "pause_nav", F::Switch(true)),
];

fn media_rules(_: &crate::core::model::Project, n: &Node) -> Vec<(u8, String)> {
    let p = &n.props;
    if crate::editor::property::widget_specs::text(p, n.kind, "path").trim().is_empty() && !p.bindings.contains_key("path") {
        return vec![(2, "MediaDisplay's Media Path is unset: set it from a variable.".into())];
    }
    vec![]
}

pub(super) const FITS: &[(&str, &str)] = &[("Fill", "fill"), ("Contain", "contain"), ("Cover", "cover"), ("Fit Width", "fitWidth"), ("Fit Height", "fitHeight"), ("None", "none"),
    ("Scale Down", "scaleDown")];

pub(super) const FIT_NAMES: &[&str] = &["fill", "contain", "cover", "fitWidth", "fitHeight", "none", "scaleDown"];

const VIEWS: &[(&str, &str)] = &[("Image", "image"), ("Video Player", "video")];

pub(super) const IS_ASSET: PropSpec = PropSpec { name: "isAsset", label: "Video Type", ty: PropType::Bool, optional: true, help: "", binding: None, fields: &["spec.source"],
    get: is_asset_value, set: set_is_asset, ff: None, dart: None };

const ASPECT_RATIO: PropSpec = spec_prop!("aspectRatio", "Aspect Ratio", PropType::Number, SpecValue::Number, "aspect", None,
    "width / height of the video («video_player»'s aspectRatio); null or \"\": the video's own");

const AUTO_PLAY: PropSpec = spec_prop!("autoPlay", "Auto Play", PropType::Bool, SpecValue::Bool, "autoplay", Some("autoplay"), "plays on start; null: off");

const LOOPING: PropSpec = spec_prop!("looping", "Loop Video", PropType::Bool, SpecValue::Bool, "loop", Some("loop"), "null: on");

const SHOW_CONTROLS: PropSpec = spec_prop!("showControls", "Show Controls", PropType::Bool, SpecValue::Bool, "controls", Some("controls"), "null: on");

const ALLOW_FULL_SCREEN: PropSpec = spec_prop!("allowFullScreen", "Allow Full Screen", PropType::Bool, SpecValue::Bool, "fullscreen", Some("fullscreen"), "null: on");

const ALLOW_SPEED: PropSpec = spec_prop!("allowPlaybackSpeedChanging", "Include Playback Speed Menu", PropType::Bool, SpecValue::Bool, "speed", Some("speed"),
    "the playback speed menu; null: off");

pub(super) const PAUSE_ON_NAVIGATION: PropSpec = spec_prop!("pauseOnForwardNavigation", "Pause on Forward Navigation", PropType::Bool, SpecValue::Bool, "pause_nav",
    Some("pause_nav"), "pauses when another page opens over this one; null: on");

pub(super) fn pause_on_navigation(g: &Gen, p: &WidgetProps, k: Kind) -> Option<String> {
    let value = g.spec_on(p, k, "pause_nav");
    (value != "true").then_some(value)
}

static PROPS: [PropSpec; 10] = [
    ASPECT_RATIO,
    PropSpec { help: "the path is an asset of the app (Video Type Asset); false: a network address (Network); null: false", ..IS_ASSET },
    spec_prop!("path", "Path", PropType::Text, SpecValue::Text, "path", Some("path"), "the video's address or asset path; null: a sample video"),
    AUTO_PLAY,
    LOOPING,
    SHOW_CONTROLS,
    ALLOW_FULL_SCREEN,
    ALLOW_SPEED,
    spec_prop!("loadOnPageLoad", "Load on Page Load", PropType::Bool, SpecValue::Bool, "preload", None, "null: on; off: the video loads when its play button is pressed"),
    PropSpec { binding: None, help: "pauses when another page opens over this one; null: on", ..PAUSE_ON_NAVIGATION },
];

static MEDIA_PROPS: [PropSpec; 12] = [
    spec_prop!("path", "Media Path", PropType::Text, SpecValue::Text, "path", Some("path"),
        "a picture's or a video file's address or asset path (a video: it ends in .mp4, .mov, .webm or .m3u8); null or empty: a sample photo; its ⚙ is exported for a video only"),
    spec_prop!("uiBuilderView", "UI Builder View", PropType::Choice(&["image", "video"]), SpecValue::Choice(VIEWS), "view", None,
        "what the canvas shows (image or video); null: image; not exported"),
    spec_prop!("borderRadius", "Border Radius", PropType::Number, SpecValue::Number, "radius", Some("radius"), "the picture's corners (BorderRadius.circular); null: 8; \"\": 0"),
    spec_prop!("fit", "Box Fit", PropType::Choice(FIT_NAMES), SpecValue::Choice(FITS), "fit", None, "the picture's BoxFit; null: cover"),
    spec_prop!("cached", "Cached", PropType::Bool, SpecValue::Bool, "cached", None, "a network picture kept in the device cache (CachedNetworkImage); null: off"),
    ASPECT_RATIO,
    AUTO_PLAY,
    LOOPING,
    SHOW_CONTROLS,
    ALLOW_FULL_SCREEN,
    ALLOW_SPEED,
    PAUSE_ON_NAVIGATION,
];

fn is_asset_value(p: &WidgetProps) -> Value {
    match p.spec.get("source").map(String::as_str) {
        None => Value::Null,
        Some("Asset") => json!(true),
        Some("Network") => json!(false),
        Some(other) => json!(other),
    }
}

fn set_is_asset(p: &mut WidgetProps, v: Value) -> Result<(), String> {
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

pub(crate) fn video_code(g: &Gen, n: &Node) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let (w, h) = if k == Kind::MediaDisplay {
        (ws::bound_dim(g.project, p, k, "video_w").unwrap_or_else(|| "null".into()), ws::bound_dim(g.project, p, k, "video_h").unwrap_or_else(|| "null".into()))
    } else {
        (g.dimension(p, "width", p.width_mode, p.width).unwrap_or_else(|| "null".into()), g.dimension(p, "height", p.height_mode, p.height).unwrap_or_else(|| "null".into()))
    };
    let aspect = ws::opt(p, k, "aspect").map(|a| format!("{a:.3}")).unwrap_or_else(|| "null".into());
    let source = if k == Kind::VideoPlayer { ws::text(p, k, "source") } else if media_asset(&ws::text(p, k, "path")) { "Asset".into() } else { "Network".into() };
    Call::new(g.names.video_player)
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
        .arg_if(pause_on_navigation(g, p, k).is_some(), "pauseOnNavigate", || pause_on_navigation(g, p, k).unwrap_or_default())
        .arg_if(k == Kind::VideoPlayer && !ws::on(p, k, "preload"), "lazyLoad", || "true".into())
}

pub fn media_cached(n: &Node) -> bool {
    use crate::editor::property::widget_specs as ws;
    let k = Kind::MediaDisplay;
    if n.kind != k || !ws::on(&n.props, k, "cached") { return false; }
    let path = ws::text(&n.props, k, "path");
    let file = path.to_lowercase().split('?').next().unwrap_or("").to_string();
    let video = [".mp4", ".mov", ".webm", ".m3u8"].iter().any(|e| file.ends_with(e));
    let written = if path.trim().is_empty() { media_sample(&n.props) } else { path.trim().to_string() };
    !video && (n.props.bindings.contains_key("path") || !media_asset(&written))
}

fn media_asset(path: &str) -> bool {
    let path = path.trim();
    !path.is_empty() && !crate::render::media::is_remote(path) && !path.starts_with("data:")
}

pub(crate) fn media_sample(p: &WidgetProps) -> String {
    if p.label().trim().is_empty() { format!("https://picsum.photos/seed/{}/600", p.image_seed()) } else { p.label().trim().to_string() }
}

pub(crate) fn media_code(g: &Gen, n: &Node) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let path = ws::text(p, k, "path");
    let lower = path.to_lowercase();
    let file = lower.split('?').next().unwrap_or("").to_string();
    if [".mp4", ".mov", ".webm", ".m3u8"].iter().any(|e| file.ends_with(e)) {
        return video_code(g, n);
    }
    let bound = crate::core::bindings::dart_value(g.project, p, "path");
    let written = if path.trim().is_empty() { media_sample(p) } else { path.trim().to_string() };
    let asset = bound.is_none() && media_asset(&written);
    let source = bound.clone().unwrap_or_else(|| dart_str(&written));
    let cached = !asset && ws::on(p, k, "cached");
    let image = if asset { Call::new("Image.asset").inline(source) }
        else if cached { Call::new("CachedNetworkImage").inline(format!("imageUrl: {}", crate::setting::platform_settings::web_image_url(g.project, &source))) }
        else { Call::new("Image.network").inline(crate::setting::platform_settings::web_image_url(g.project, &source)) };
    let image = image
        .arg("width", g.dimension(p, "width", p.width_mode, p.width).unwrap_or_else(|| "null".into()))
        .arg("height", g.dimension(p, "height", p.height_mode, p.height).unwrap_or_else(|| "null".into()))
        .arg("fit", format!("BoxFit.{}", crate::export::codegen::fit_dart(&ws::text(p, k, "fit"))));
    let all = format!("{:.1}", g.number(p, "radius", ws::num(p, k, "radius")));
    let picture = Call::new("ClipRRect").one_line().arg("borderRadius", super::code::radius_dart(g, p, k, "radius", &all)).arg_call("child", image);
    match bound {
        Some(src) => Call::new("Builder").one_line().inline(format!("builder: (context) => ['.mp4', '.mov', '.webm', '.m3u8'].any((e) => ({src}).toString().toLowerCase().split('?').first.endsWith(e)) ? {} : {}",
            video_code(g, n).flat(), picture.flat())),
        None => picture,
    }
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::VideoPlayer).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["isAsset"]["type"], &props["isAsset"]["label"]), (&json!("boolean"), &json!("Video Type")));
        assert_eq!((&props["looping"]["default"], &props["looping"]["bindable"]), (&Value::Null, &json!("loop")));
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::MediaDisplay).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::MEDIA.props.len());
        assert_eq!((&props["fit"]["choices"], &props["uiBuilderView"]["choices"]), (&json!(super::FIT_NAMES), &json!(["image", "video"])));
        assert_eq!(props["pauseOnForwardNavigation"]["bindable"], json!("pause_nav"));
    }

    #[test]
    fn set_props_takes_flutter_names_on_a_video_player() {
        let mut p = Project::blank("Video");
        let video = Node::new(Kind::VideoPlayer);
        let id = video.id;
        p.pages[0].root.children.push(video);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "isAsset": true, "path": "assets/videos/a.mp4", "aspectRatio": 1.5, "autoPlay": true, "looping": false, "showControls": false,
            "allowFullScreen": false, "allowPlaybackSpeedChanging": true, "loadOnPageLoad": false, "pauseOnForwardNavigation": false })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullVideoPlayer(path: 'assets/videos/a.mp4', isAsset: true, width: null, height: null, aspectRatio: 1.500, autoPlay: true, looping: false, \
            showControls: false, allowFullScreen: false, allowPlaybackSpeedChanging: true, pauseOnNavigate: false, lazyLoad: true),"), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.spec.get("source").map(String::as_str), stored.spec.get("preload").map(String::as_str)), (Some("Asset"), Some("false")));
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["isAsset"], &view["props"]["aspectRatio"], &view["props"]["looping"]), (&json!(true), &json!(1.5), &json!(false)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "isAsset": null, "path": null, "aspectRatio": null, "autoPlay": null, "looping": null, "showControls": null, "allowFullScreen": null,
            "allowPlaybackSpeedChanging": null })).unwrap();
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("FullVideoPlayer(path: 'https://assets.mixkit.co/videos/529/529-720.mp4', isAsset: false, \
            width: null, height: null, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false, \
            pauseOnNavigate: false, lazyLoad: true),"));
        let e = set(&mut p, json!({ "isAsset": 1 })).unwrap_err();
        assert!(e.contains("\"isAsset\" can't be 1"), "{e}");
    }

    #[test]
    fn set_props_takes_flutter_names_on_a_media_display() {
        let mut p = Project::blank("Media");
        let media = Node::new(Kind::MediaDisplay);
        let id = media.id;
        p.pages[0].root.children.push(media);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "path": "https://example.com/a.jpg", "borderRadius": 12, "fit": "fitWidth", "cached": true, "uiBuilderView": "video" })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("ClipRRect(borderRadius: BorderRadius.circular(12.0), child: CachedNetworkImage(imageUrl: 'https://example.com/a.jpg', width: 300.0, \
            height: 300.0, fit: BoxFit.fitWidth)),"), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.spec.get("fit").map(String::as_str), stored.spec.get("view").map(String::as_str)), (Some("Fit Width"), Some("Video Player")));
        set(&mut p, json!({ "path": "https://example.com/a.mp4", "aspectRatio": 2, "autoPlay": true, "allowPlaybackSpeedChanging": true })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullVideoPlayer(path: 'https://example.com/a.mp4', isAsset: false, width: 300.0, height: null, aspectRatio: 2.000, autoPlay: true, \
            looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: true),"), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["uiBuilderView"], &view["props"]["borderRadius"], &view["props"]["cached"]), (&json!("video"), &json!(12), &json!(true)));
        let e = set(&mut p, json!({ "fit": "stretch" })).unwrap_err();
        assert!(e.contains("\"fit\" is one of"), "{e}");
    }

    #[test]
    fn the_players_take_their_navigation_and_loading_settings() {
        let mut p = Project::blank("Video");
        p.app_state.push(crate::core::model::Variable::new("flag", crate::core::model::VarType::Boolean, "true"));
        let mut video = Node::new(Kind::VideoPlayer);
        video.props.spec.insert("preload".into(), "false".into());
        video.props.spec.insert("pause_nav".into(), "false".into());
        let mut youtube = Node::new(Kind::YoutubePlayer);
        youtube.props.bindings.insert("pause_nav".into(), serde_json::from_value(json!({ "source": "AppState", "name": "flag", "ty": "Boolean" })).unwrap());
        let mut media = Node::new(Kind::MediaDisplay);
        media.props.spec.insert("path".into(), "https://example.com/a.jpg".into());
        media.props.spec.insert("cached".into(), "true".into());
        p.pages[0].root.children = vec![video, youtube, media];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("allowPlaybackSpeedChanging: false, pauseOnNavigate: false, lazyLoad: true),"), "{code}");
        assert!(code.contains("strictRelatedVideos: true, pauseOnNavigate: flag),"), "{code}");
        assert!(code.contains("child: CachedNetworkImage(imageUrl: 'https://example.com/a.jpg', width: 300.0, height: 300.0, fit: BoxFit.cover)),"), "{code}");
        assert!(crate::setting::project_setup::dependency::model::detected_dependencies(&p).iter().any(|d| d.name == "cached_network_image"));
        let widgets = crate::export::codegen::widgets_file(&p).text;
        assert!(widgets.contains("final bool pauseOnNavigate;") && widgets.contains("final bool lazyLoad;"), "{widgets}");
    }

    #[test]
    fn a_media_display_shows_what_the_editor_shows() {
        let mut p = Project::blank("Media");
        p.app_state.push(crate::core::model::Variable::new("photo", crate::core::model::VarType::ImagePath, "https://example.com/v.png"));
        let mut asset = Node::new(Kind::MediaDisplay);
        asset.props.spec.insert("path".into(), "assets/images/photo.png".into());
        asset.props.width_mode = crate::core::model::SizeMode::Fill;
        asset.props.spec.insert("height_unit".into(), "%".into());
        asset.props.height = 50.0;
        let mut video = Node::new(Kind::MediaDisplay);
        video.props.spec.insert("path".into(), "assets/videos/loop.webm".into());
        let mut bound = Node::new(Kind::MediaDisplay);
        bound.props.bindings.insert("path".into(), serde_json::from_value(json!({ "source": "AppState", "name": "photo", "ty": "ImagePath" })).unwrap());
        let mut sample = Node::new(Kind::MediaDisplay);
        *sample.props.label_mut() = "https://picsum.photos/seed/321/600".into();
        p.pages[0].root.children = vec![asset, video, bound, sample];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("child: Image.asset('assets/images/photo.png', width: double.infinity, height: MediaQuery.sizeOf(context).height * 0.50, fit: BoxFit.cover)),"), "{code}");
        assert!(code.contains("FullVideoPlayer(path: 'assets/videos/loop.webm', isAsset: true,"), "{code}");
        assert!(code.contains("child: Image.network(photo, width: 300.0,"), "{code}");
        assert!(code.contains("child: Image.network('https://picsum.photos/seed/321/600', width: 300.0,"), "{code}");
    }
}
