//! VideoPlayer and MediaDisplay in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): a video from the network
//! or the app's assets in FullVideoPlayer (a helper class of widgets.dart over video_player and chewie), and
//! a media path shown as a picture (ClipRRect and Image.network) or, for a video file (.mp4, .mov, .webm, .m3u8), in the
//! same FullVideoPlayer. The helper class, its imports and the packages (video_player, chewie) come from
//! the registry entry (`packages`) and crate::widgets::support (`helpers`), written only when the project has one of the two. Their rows are spec rows (`ROWS`,
//! `MEDIA_ROWS`); Width and Height are the widget's own stored `width` / `height` (the size pair, its % unit in spec
//! "width_unit" / "height_unit", ⚙ "width" / "height"), common stored fields.
//!
//! Fixed (PLAN_MIGRATION.md, bugs): Load on Page Load (FullVideoPlayer's lazyLoad), Pause on Forward Navigation and its
//! ⚙ (pauseOnNavigate) and a MediaDisplay's Cached (CachedNetworkImage) are exported; they were shown and saved only.

use super::panel::{spec_rows, Editor, PanelCtx, Row};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::{dart_str, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node, WidgetProps};
use crate::widget_specs::{h, head, r, F, R, SOURCE};
use serde_json::{json, Value};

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
    panel: &PANEL,
    sections: &[],
    build: Some(build_video),
    icon: super::WidgetIcon::new("material", '\u{e6a5}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Allow Full Screen", "Auto Play", "Include Playback Speed Menu", "Loop Video", "Show Controls", "Pause on Forward Navigation"],
    plain_half: &["aspect"],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_video_player_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // right/strips/videoplayer: Width and Height left unset (the player takes the parent's width at 16:9).
    *p.radius_mut() = 8.0;
    // The original's sample video for a new player (its App binary; WidgetsTest capture).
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
    panel: &MEDIA_PANEL,
    sections: &MEDIA_SECTIONS,
    build: Some(build_media),
    icon: super::WidgetIcon::new("material", '\u{f272}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Allow Full Screen", "Auto Play", "Include Playback Speed Menu", "Loop Video", "Pause on Forward Navigation", "Show Controls"],
    plain_half: &["aspect"],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_media_display_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // WidgetsTest capture: a 300 x 300 photo.
    p.width_mode = SizeMode::Fixed;
    p.width = 300.0;
    p.height_mode = SizeMode::Fixed;
    p.height = 300.0;
    *p.radius_mut() = 8.0;
    *p.image_seed_mut() = 7;
    *p.label_mut() = crate::model::default_photo();
}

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

/// The Media Display rows (47-mediadisplay), drawn by crate::widgets::ff_rows: Media Path (a variable, « Unset » in
/// red until set) and UI Builder View; Image Properties; Video Player Properties (the video's own Width | Height).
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

/// The Media Display section (Media Path, UI Builder View), Image Properties and Video Player Properties.
static MEDIA_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(media_panel))];
static MEDIA_IMAGE: [Row; 1] = [Row::Editor(Editor::Custom(media_image))];
static MEDIA_VIDEO: [Row; 1] = [Row::Editor(Editor::Custom(media_video))];
static MEDIA_SECTIONS: [super::panel::Section; 2] = [
    super::panel::Section::Titled("Image Properties", "width height border radius box fit cached", &MEDIA_IMAGE),
    super::panel::Section::Titled("Video Player Properties", "width height aspect ratio auto play loop controls full screen speed pause", &MEDIA_VIDEO),
];

/// Media Path: its ⚙ only (47-mediadisplay/03: a box « Unset » in red, a click sets it from a variable; a path typed by
/// the agent or an older project shows in it); UI Builder View.
fn media_panel(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) {
    use super::ff_rows as ff;
    use crate::model::VarType;
    let mut f = ff::Form::begin(ui);
    let cap = f.line();
    ff::label_var(ui, f.x, cap, "Media Path", Some(("path", VarType::String)), ctx.id, ctx.bindings, ctx.choices);
    let cell = f.full(cap + 19.0);
    if !ff::bound_chip(ui, cell, "path", VarType::String, ctx.bindings) {
        let path = crate::widget_specs::text(ctx.props, ctx.kind, "path");
        if path.trim().is_empty() {
            ff::unset_box(ui, cell);
        } else {
            ff::frame(ui, cell, egui::Color32::TRANSPARENT, false);
            ui.painter().with_clip_rect(cell.shrink(2.0)).text(egui::pos2(cell.left() + 11.0, cell.center().y), egui::Align2::LEFT_CENTER, path, ff::font(13.0), ff::TEXT);
        }
        let response = ui.interact(cell, egui::Id::new(("media-path-box", ctx.id)), egui::Sense::click());
        crate::bindings::variable_popup(ui, &response, ctx.id, "path", VarType::String, ctx.bindings, ctx.choices);
    }
    let rows: Vec<R> = MEDIA_ROWS.iter().filter(|r| r.key == "view").copied().collect();
    ff::rows_in(ui, ctx, &mut f, &rows);
    f.finish(ui);
}

/// Image Properties: Width | Height, Border Radius (all corners, its slider and value, Copy), Box Fit, Cached.
fn media_image(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) {
    use super::ff_rows as ff;
    let mut f = ff::Form::begin(ui);
    ff::stored_size(ui, ctx, &mut f, true);
    ff::border_radius(ui, ctx, &mut f, "radius", true, true);
    let rows: Vec<R> = MEDIA_ROWS.iter().filter(|r| matches!(r.key, "fit" | "cached")).copied().collect();
    ff::rows_in(ui, ctx, &mut f, &rows);
    f.finish(ui);
}

fn media_video(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) { super::ff_rows::group(ui, ctx, 2); }

/// A Media Display's Media Path left unset (no path, no variable): an error, as the original's (« 1 Error »).
fn media_rules(_: &crate::model::Project, n: &Node) -> Vec<(u8, String)> {
    let p = &n.props;
    if crate::widget_specs::text(p, n.kind, "path").trim().is_empty() && !p.bindings.contains_key("path") {
        return vec![(2, "MediaDisplay's Media Path is unset: set it from a variable.".into())];
    }
    vec![]
}

/// Box Fit (label, BoxFit's name), in the panel's order (widget_specs::FIT_ICONS).
pub(super) const FITS: &[(&str, &str)] = &[("Fill", "fill"), ("Contain", "contain"), ("Cover", "cover"), ("Fit Width", "fitWidth"), ("Fit Height", "fitHeight"), ("None", "none"),
    ("Scale Down", "scaleDown")];
pub(super) const FIT_NAMES: &[&str] = &["fill", "contain", "cover", "fitWidth", "fitHeight", "none", "scaleDown"];
/// UI Builder View (label, the agent's name).
const VIEWS: &[(&str, &str)] = &[("Image", "image"), ("Video Player", "video")];

/// A source row (Video Type, Audio Type, PDF Source: spec "source", "Network" or "Asset") as the helper class's
/// `isAsset`; its label and help are the widget's.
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
/// Pause on Forward Navigation, with the ⚙ of the panel (`pause_nav`): the helper classes' pauseOnNavigate.
pub(super) const PAUSE_ON_NAVIGATION: PropSpec = spec_prop!("pauseOnForwardNavigation", "Pause on Forward Navigation", PropType::Bool, SpecValue::Bool, "pause_nav",
    Some("pause_nav"), "pauses when another page opens over this one; null: on");

/// `pauseOnNavigate: …` for the helper classes: only when off or from a variable (their default is on).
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
    // Not `radius`: the stored one is another field.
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

/// The Video Player's panel: its rows, then the 2 px the original leaves under the last switch.
fn video_panel(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    super::ff_rows::draw(ui, ctx);
    // The original leaves 2 px more under the panel's last switch than a section's rule does (32-videoplayer/04,
    // 33-youtubeplayer/03, 37-webview/03: at the foot, after the last row).
    ui.add_space(2.0);
}

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(video_panel))];

/// A source row as the agent reads it: true for Asset, false for Network, null while unset, else the text.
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

/// `FullVideoPlayer(path: …, isAsset: …, width: …, height: …, aspectRatio: …, autoPlay: …, looping: …, showControls: …,
/// allowFullScreen: …, allowPlaybackSpeedChanging: …)` on one line: a VideoPlayer, or a MediaDisplay's video (a network
/// one).
pub fn video_code(g: &Gen, n: &Node) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    // A Media Display's video: the Video Player Properties' own Width | Height.
    let (w, h) = if k == Kind::MediaDisplay {
        (ws::bound_dim(g.project, p, k, "video_w").unwrap_or_else(|| "null".into()), ws::bound_dim(g.project, p, k, "video_h").unwrap_or_else(|| "null".into()))
    } else {
        (g.dimension(p, "width", p.width_mode, p.width).unwrap_or_else(|| "null".into()), g.dimension(p, "height", p.height_mode, p.height).unwrap_or_else(|| "null".into()))
    };
    let aspect = ws::opt(p, k, "aspect").map(|a| format!("{a:.3}")).unwrap_or_else(|| "null".into());
    // A MediaDisplay's video: an asset for a path of the app's assets (it was always a network one).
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

/// Whether a MediaDisplay shows a Cached picture (CachedNetworkImage: the export then depends on cached_network_image).
pub fn media_cached(n: &Node) -> bool {
    use crate::widget_specs as ws;
    let k = Kind::MediaDisplay;
    if n.kind != k || !ws::on(&n.props, k, "cached") { return false; }
    let path = ws::text(&n.props, k, "path");
    let file = path.to_lowercase().split('?').next().unwrap_or("").to_string();
    let video = [".mp4", ".mov", ".webm", ".m3u8"].iter().any(|e| file.ends_with(e));
    let written = if path.trim().is_empty() { media_sample(&n.props) } else { path.trim().to_string() };
    !video && (n.props.bindings.contains_key("path") || !media_asset(&written))
}

/// Whether a MediaDisplay's path is one of the app's assets (not a web address): Image.asset, an asset video.
fn media_asset(path: &str) -> bool {
    let path = path.trim();
    !path.is_empty() && !crate::media::is_remote(path) && !path.starts_with("data:")
}

/// The photo a MediaDisplay shows without a Media Path: the stored `label` the canvas draws (a photo picked for each new
/// one), else the photo of its stored image_seed (an old one).
fn media_sample(p: &WidgetProps) -> String {
    if p.label().trim().is_empty() { format!("https://picsum.photos/seed/{}/600", p.image_seed()) } else { p.label().trim().to_string() }
}

/// A MediaDisplay (right/mediadisplay): FullVideoPlayer for a video path, else `ClipRRect(borderRadius: …, child:
/// Image.network(…, width: …, height: …, fit: …))` on one line: Image.asset for an asset path, CachedNetworkImage when
/// Cached, the variable on Media Path's ⚙, the sample photo the canvas shows without a path; the size as the panel
/// writes it (∞, %).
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
    let bound = crate::bindings::dart_value(g.project, p, "path");
    let written = if path.trim().is_empty() { media_sample(p) } else { path.trim().to_string() };
    let asset = bound.is_none() && media_asset(&written);
    let source = bound.clone().unwrap_or_else(|| dart_str(&written));
    let cached = !asset && ws::on(p, k, "cached");
    let image = if asset { Call::new("Image.asset").inline(source) }
        else if cached { Call::new("CachedNetworkImage").inline(format!("imageUrl: {}", crate::platform_settings::web_image_url(g.project, &source))) }
        else { Call::new("Image.network").inline(crate::platform_settings::web_image_url(g.project, &source)) };
    let image = image
        .arg("width", g.dimension(p, "width", p.width_mode, p.width).unwrap_or_else(|| "null".into()))
        .arg("height", g.dimension(p, "height", p.height_mode, p.height).unwrap_or_else(|| "null".into()))
        .arg("fit", format!("BoxFit.{}", crate::codegen::fit_dart(&ws::text(p, k, "fit"))));
    let all = format!("{:.1}", g.number(p, "radius", ws::num(p, k, "radius")));
    let picture = Call::new("ClipRRect").one_line().arg("borderRadius", super::ff_rows::radius_dart(g, p, k, "radius", &all)).arg_call("child", image);
    // A path from a variable (an upload, a document's media): the picture or the video player as the file is, at run
    // time, as FlutterFlowMediaDisplay chooses (its video settings were left out: Treads' post media).
    match bound {
        Some(src) => Call::new("Builder").one_line().inline(format!("builder: (context) => ['.mp4', '.mov', '.webm', '.m3u8'].any((e) => ({src}).toString().toLowerCase().split('?').first.endsWith(e)) ? {} : {}",
            video_code(g, n).flat(), picture.flat())),
        None => picture,
    }
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): `FullVideoPlayer` = `SizedBox(width:,
/// height:)` around chewie 1.11.3's player, which takes the room it is given (player_with_controls.dart:86-98; an
/// unbounded side is a constraint error, as in the app once the video has loaded). The player is reserved.
pub fn build_video(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::{compose, prim::LeafRule, reserved};
    let (w, h) = reserved::dims(cx, &n.props);
    // No height: the width it has at the aspect ratio (Aspect Ratio, else the video's own once read, else 16:9 — the
    // player FlutterFlow draws in a Column, 32-videoplayer/01-ajout), not the whole column's height.
    if h.is_none() && n.kind == Kind::VideoPlayer {
        let ratio = crate::widget_specs::opt(&n.props, n.kind, "aspect").map(f64::from).filter(|r| *r > 0.0)
            .or_else(|| match crate::video::poster(&cx.ctx, &crate::widgets::platform_paint::video_source(&n.props)) {
                crate::video::State::Ready(poster) if poster.size[1] > 0 => Some(poster.size[0] as f64 / poster.size[1] as f64),
                _ => None,
            })
            .unwrap_or(16.0 / 9.0);
        let leaf = reserved::painted_sized(cx, n, None, None, LeafRule::Biggest);
        let boxed = compose::aspect_ratio(&mut cx.tree, ratio, Some(leaf));
        return compose::sized_box(&mut cx.tree, w, None, Some(boxed));
    }
    reserved::painted_sized(cx, n, w, h, LeafRule::Biggest)
}

/// A Media Display: a video path is an `FullVideoPlayer` ([`build_video`]); a picture `ClipRRect › Image.network(…,
/// width:, height:)` (`RenderImage`'s size, `layout::reserved::image`).
pub fn build_media(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::widget_specs as ws;
    let p = &n.props;
    let path = ws::text(p, n.kind, "path");
    let file = path.to_lowercase().split('?').next().unwrap_or("").to_string();
    if [".mp4", ".mov", ".webm", ".m3u8"].iter().any(|e| file.ends_with(e)) {
        return build_video(cx, n);
    }
    let written = if path.trim().is_empty() { media_sample(p) } else { path.trim().to_string() };
    let (w, h) = crate::layout::reserved::dims(cx, p);
    let fit_name = crate::codegen::fit_dart(&ws::text(p, n.kind, "fit"));
    use crate::model::ImageFit as Fit;
    let fit = [Fit::Cover, Fit::Contain, Fit::Fill, Fit::FitWidth, Fit::FitHeight, Fit::None, Fit::ScaleDown].into_iter().find(|f| f.dart() == fit_name).unwrap_or(Fit::Cover);
    crate::layout::reserved::image(cx, &written, w, h, fit, ws::num(p, n.kind, "radius") as f64)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::VideoPlayer).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["isAsset"]["type"], &props["isAsset"]["label"]), (&json!("boolean"), &json!("Video Type")));
        assert_eq!((&props["looping"]["default"], &props["looping"]["bindable"]), (&Value::Null, &json!("loop")));
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::MediaDisplay).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::MEDIA.props.len());
        assert_eq!((&props["fit"]["choices"], &props["uiBuilderView"]["choices"]), (&json!(super::FIT_NAMES), &json!(["image", "video"])));
        assert_eq!(props["pauseOnForwardNavigation"]["bindable"], json!("pause_nav"));
    }

    /// The agent's source, path, aspect ratio and switches reach FullVideoPlayer; null gives the rows' defaults back.
    #[test]
    fn set_props_takes_flutter_names_on_a_video_player() {
        let mut p = Project::blank("Video");
        let video = Node::new(Kind::VideoPlayer);
        let id = video.id;
        p.pages[0].root.children.push(video);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "isAsset": true, "path": "assets/videos/a.mp4", "aspectRatio": 1.5, "autoPlay": true, "looping": false, "showControls": false,
            "allowFullScreen": false, "allowPlaybackSpeedChanging": true, "loadOnPageLoad": false, "pauseOnForwardNavigation": false })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullVideoPlayer(path: 'assets/videos/a.mp4', isAsset: true, width: null, height: null, aspectRatio: 1.500, autoPlay: true, looping: false, \
            showControls: false, allowFullScreen: false, allowPlaybackSpeedChanging: true, pauseOnNavigate: false, lazyLoad: true),"), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.spec.get("source").map(String::as_str), stored.spec.get("preload").map(String::as_str)), (Some("Asset"), Some("false")));
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["isAsset"], &view["props"]["aspectRatio"], &view["props"]["looping"]), (&json!(true), &json!(1.5), &json!(false)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "isAsset": null, "path": null, "aspectRatio": null, "autoPlay": null, "looping": null, "showControls": null, "allowFullScreen": null,
            "allowPlaybackSpeedChanging": null })).unwrap();
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("FullVideoPlayer(path: 'https://assets.mixkit.co/videos/529/529-720.mp4', isAsset: false, \
            width: null, height: null, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false, \
            pauseOnNavigate: false, lazyLoad: true),"));
        let e = set(&mut p, json!({ "isAsset": 1 })).unwrap_err();
        assert!(e.contains("\"isAsset\" can't be 1"), "{e}");
    }

    /// The agent's path, radius and fit reach the MediaDisplay's picture; a video path gives FullVideoPlayer with the
    /// video options.
    #[test]
    fn set_props_takes_flutter_names_on_a_media_display() {
        let mut p = Project::blank("Media");
        let media = Node::new(Kind::MediaDisplay);
        let id = media.id;
        p.pages[0].root.children.push(media);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "path": "https://example.com/a.jpg", "borderRadius": 12, "fit": "fitWidth", "cached": true, "uiBuilderView": "video" })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("ClipRRect(borderRadius: BorderRadius.circular(12.0), child: CachedNetworkImage(imageUrl: 'https://example.com/a.jpg', width: 300.0, \
            height: 300.0, fit: BoxFit.fitWidth)),"), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.spec.get("fit").map(String::as_str), stored.spec.get("view").map(String::as_str)), (Some("Fit Width"), Some("Video Player")));
        set(&mut p, json!({ "path": "https://example.com/a.mp4", "aspectRatio": 2, "autoPlay": true, "allowPlaybackSpeedChanging": true })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        // The Video Player Properties' own size: 300 wide, no height (47-mediadisplay/04).
        assert!(code.contains("FullVideoPlayer(path: 'https://example.com/a.mp4', isAsset: false, width: 300.0, height: null, aspectRatio: 2.000, autoPlay: true, \
            looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: true),"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["uiBuilderView"], &view["props"]["borderRadius"], &view["props"]["cached"]), (&json!("video"), &json!(12), &json!(true)));
        let e = set(&mut p, json!({ "fit": "stretch" })).unwrap_err();
        assert!(e.contains("\"fit\" is one of"), "{e}");
    }

    /// Load on Page Load and Pause on Forward Navigation (and its ⚙) are FullVideoPlayer's; a MediaDisplay's Cached picture
    /// is a CachedNetworkImage.
    #[test]
    fn the_players_take_their_navigation_and_loading_settings() {
        let mut p = Project::blank("Video");
        p.app_state.push(crate::model::Variable::new("flag", crate::model::VarType::Boolean, "true"));
        let mut video = Node::new(Kind::VideoPlayer);
        video.props.spec.insert("preload".into(), "false".into());
        video.props.spec.insert("pause_nav".into(), "false".into());
        let mut youtube = Node::new(Kind::YoutubePlayer);
        youtube.props.bindings.insert("pause_nav".into(), serde_json::from_value(json!({ "source": "AppState", "name": "flag", "ty": "Boolean" })).unwrap());
        let mut media = Node::new(Kind::MediaDisplay);
        media.props.spec.insert("path".into(), "https://example.com/a.jpg".into());
        media.props.spec.insert("cached".into(), "true".into());
        p.pages[0].root.children = vec![video, youtube, media];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("allowPlaybackSpeedChanging: false, pauseOnNavigate: false, lazyLoad: true),"), "{code}");
        assert!(code.contains("strictRelatedVideos: true, pauseOnNavigate: flag),"), "{code}");
        assert!(code.contains("child: CachedNetworkImage(imageUrl: 'https://example.com/a.jpg', width: 300.0, height: 300.0, fit: BoxFit.cover)),"), "{code}");
        assert!(crate::dependencies_model::detected_dependencies(&p).iter().any(|d| d.name == "cached_network_image"));
        let widgets = crate::codegen::widgets_file(&p).text;
        assert!(widgets.contains("final bool pauseOnNavigate;") && widgets.contains("final bool lazyLoad;"), "{widgets}");
    }

    /// A MediaDisplay's picture: Image.asset for an asset path (an asset video too), its size as the panel writes it (∞,
    /// %), its path's ⚙, and without a path the photo the canvas shows (the stored label).
    #[test]
    fn a_media_display_shows_what_the_editor_shows() {
        let mut p = Project::blank("Media");
        p.app_state.push(crate::model::Variable::new("photo", crate::model::VarType::ImagePath, "https://example.com/v.png"));
        let mut asset = Node::new(Kind::MediaDisplay);
        asset.props.spec.insert("path".into(), "assets/images/photo.png".into());
        asset.props.width_mode = crate::model::SizeMode::Fill;
        asset.props.spec.insert("height_unit".into(), "%".into());
        asset.props.height = 50.0;
        let mut video = Node::new(Kind::MediaDisplay);
        video.props.spec.insert("path".into(), "assets/videos/loop.webm".into());
        let mut bound = Node::new(Kind::MediaDisplay);
        bound.props.bindings.insert("path".into(), serde_json::from_value(json!({ "source": "AppState", "name": "photo", "ty": "ImagePath" })).unwrap());
        let mut sample = Node::new(Kind::MediaDisplay);
        *sample.props.label_mut() = "https://picsum.photos/seed/321/600".into();
        p.pages[0].root.children = vec![asset, video, bound, sample];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("child: Image.asset('assets/images/photo.png', width: double.infinity, height: MediaQuery.sizeOf(context).height * 0.50, fit: BoxFit.cover)),"), "{code}");
        assert!(code.contains("FullVideoPlayer(path: 'assets/videos/loop.webm', isAsset: true,"), "{code}");
        assert!(code.contains("child: Image.network(photo, width: 300.0,"), "{code}");
        assert!(code.contains("child: Image.network('https://picsum.photos/seed/321/600', width: 300.0,"), "{code}");
    }
}
