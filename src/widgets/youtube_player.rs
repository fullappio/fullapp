//! YoutubePlayer in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): a YouTube video in FullYoutubePlayer (a
//! helper class of widgets.dart over youtube_player_iframe). The helper class, its import and the package
//! come from the registry entry (`packages`) and crate::widgets::support (`helpers`), written only when the project has one. Its rows are spec rows
//! (`ROWS`); Width and Height are the widget's own stored `width` / `height` (the size pair), common stored fields.
//!
//! Kept as they were (PLAN_MIGRATION.md, bugs): the stored `label` and `radius` of a new player have no row and are never
//! exported. Pause on Forward Navigation (and its ⚙) is FullYoutubePlayer's pauseOnNavigate (it was shown and saved only);
//! Show Full Screen Control has its ⚙ in the panel (the export read a variable nothing showed).

use super::panel::{spec_rows, Editor, PanelCtx, Row};
use super::video_player::{pause_on_navigation, PAUSE_ON_NAVIGATION};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node};
use crate::widget_specs::{r, F, R};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::YoutubePlayer,
    label: "YoutubePlayer",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: Some("YouTube Player"),
    packages: &["youtube_player_iframe"],
    stored: &[],
    description: "A YouTube video («youtube_player», over youtube_player_iframe) from its address: muted or not, its controls, the full screen button and related \
        videos. Width and Height are the widget's stored width / height.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("font-awesome-brands", '\u{f167}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Mute Video", "Pause on Forward Navigation", "Show Controls", "Strict related videos"],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // right/strips/youtubeplayer: Width and Height left unset (the player takes the parent's width at 16:9).
    *p.radius_mut() = 8.0;
    *p.label_mut() = "https://www.youtube.com/watch?v=example".into();
}

/// The YouTube Player rows (right/strips/youtubeplayer), drawn by right::spec_ui.
pub(crate) static ROWS: &[R] = &[
    r("", "", F::Size),
    r("URL", "url", F::Path("https://www.youtube.com/watch?v=GpXjU-ieAKU")),
    r("Mute Video", "mute", F::Switch(false)),
    r("Show Controls", "controls", F::Switch(true)),
    r("Show Full Screen Control", "fullscreen", F::Switch(true)),
    r("Pause on Forward Navigation", "pause_nav", F::Switch(true)),
    r("Strict related videos", "strict", F::Switch(true)),
];

static PROPS: [PropSpec; 6] = [
    spec_prop!("url", "URL", PropType::Text, SpecValue::Text, "url", Some("url"), "the video's YouTube address; null: a sample video").with_ff("youtubePlayer.urlValue"),
    spec_prop!("mute", "Mute Video", PropType::Bool, SpecValue::Bool, "mute", Some("mute"), "null: off").with_ff("youtubePlayer.muteValue"),
    spec_prop!("showControls", "Show Controls", PropType::Bool, SpecValue::Bool, "controls", Some("controls"), "null: on").with_ff("youtubePlayer.showControlsValue"),
    spec_prop!("showFullScreen", "Show Full Screen Control", PropType::Bool, SpecValue::Bool, "fullscreen", Some("fullscreen"),
        "the full screen button; null: on").with_ff("youtubePlayer.showFullScreen"),
    PAUSE_ON_NAVIGATION.with_ff("youtubePlayer.pauseOnNavigateValue"),
    spec_prop!("strictRelatedVideos", "Strict related videos", PropType::Bool, SpecValue::Bool, "strict", Some("strict"), "related videos from the same channel only; null: on").with_ff("youtubePlayer.strictRelatedVideosValue"),
];

/// The YouTube Player's panel: its rows, then the 2 px the original leaves under the last switch.
fn youtube_panel(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    super::ff_rows::draw(ui, ctx);
    // The original leaves 2 px more under the panel's last switch than a section's rule does (32-videoplayer/04,
    // 33-youtubeplayer/03, 37-webview/03: at the foot, after the last row).
    ui.add_space(2.0);
}

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(youtube_panel))];

/// `FullYoutubePlayer(url: …, width: …, height: …, mute: …, showControls: …, showFullScreen: …, strictRelatedVideos: …)`
/// on one line.
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let k = n.kind;
    let w = g.dimension(p, "width", p.width_mode, p.width).unwrap_or_else(|| "null".into());
    let h = g.dimension(p, "height", p.height_mode, p.height).unwrap_or_else(|| "null".into());
    Call::new(g.names.youtube_player)
        .one_line()
        .arg("url", g.spec_text(p, k, "url"))
        .arg("width", w)
        .arg("height", h)
        .arg("mute", g.spec_on(p, k, "mute"))
        .arg("showControls", g.spec_on(p, k, "controls"))
        .arg("showFullScreen", g.spec_on(p, k, "fullscreen"))
        .arg("strictRelatedVideos", g.spec_on(p, k, "strict"))
        .arg_if(pause_on_navigation(g, p, k).is_some(), "pauseOnNavigate", || pause_on_navigation(g, p, k).unwrap_or_default())
}

/// youtube_player_iframe 5.2.1's `YoutubePlayer` (youtube_player.dart:98-123): `OrientationBuilder › AspectRatio`, the
/// ratio 16 / 9 in portrait room, the screen's in landscape room (wider than tall: orientation_builder.dart:44).
struct YoutubeBox {
    screen: f64,
}

impl crate::layout::prim::CustomBox for YoutubeBox {
    fn name(&self) -> &'static str {
        "RenderAspectRatio"
    }
    fn dry_layout(&self, c: crate::layout::Constraints) -> crate::layout::Size {
        let ratio = if c.max_w > c.max_h { self.screen } else { 16.0 / 9.0 };
        crate::layout::prim::basic::apply_aspect_ratio(ratio, c)
    }
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): `FullYoutubePlayer` = `SizedBox(width:,
/// height:) › YoutubePlayer(aspectRatio: 16 / 9)`, the player painted (`platform_paint`: YouTube's page needs a browser).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::{compose, prim::Prim, reserved};
    let (w, h) = reserved::dims(cx, &n.props);
    let screen = cx.media.size.w / cx.media.size.h.max(1.0);
    let player = compose::single(&mut cx.tree, Prim::Custom(std::rc::Rc::new(YoutubeBox { screen })), None, "AspectRatio");
    let player = reserved::painted(cx, n, player, 0);
    compose::sized_box(&mut cx.tree, w, h, Some(player))
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::YoutubePlayer).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["url"]["type"], &props["mute"]["bindable"]), (&json!("string"), &json!("mute")));
    }

    /// The agent's address and switches reach FullYoutubePlayer; null gives the rows' defaults back.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Youtube");
        let youtube = Node::new(Kind::YoutubePlayer);
        let id = youtube.id;
        p.pages[0].root.children.push(youtube);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "url": "https://youtu.be/x", "mute": true, "showControls": false, "showFullScreen": false, "strictRelatedVideos": false,
            "pauseOnForwardNavigation": false })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullYoutubePlayer(url: 'https://youtu.be/x', width: null, height: null, mute: true, showControls: false, showFullScreen: false, \
            strictRelatedVideos: false, pauseOnNavigate: false),"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["mute"], &view["props"]["pauseOnForwardNavigation"]), (&json!(true), &json!(false)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "url": null, "mute": null, "showControls": null, "showFullScreen": null, "strictRelatedVideos": null })).unwrap();
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("FullYoutubePlayer(url: 'https://www.youtube.com/watch?v=GpXjU-ieAKU', width: null, height: null, \
            mute: false, showControls: true, showFullScreen: true, strictRelatedVideos: true, pauseOnNavigate: false),"));
        let e = set(&mut p, json!({ "mute": "yes" })).unwrap_err();
        assert!(e.contains("\"mute\" can't be"), "{e}");
    }

    /// Auto Play (VideoPlayer) carries its ⚙ in the panel, as the export reads one; Show Full Screen Control has none in
    /// FlutterFlow 7.2.44's panel (33-youtubeplayer/03-panneau-bas).
    #[test]
    fn the_switches_the_export_binds_have_their_variable_button() {
        assert!(!crate::widget_specs::variable_switch(Kind::YoutubePlayer, "Show Full Screen Control"));
        assert!(crate::widget_specs::variable_switch(Kind::VideoPlayer, "Pause on Forward Navigation"));
        assert!(crate::widget_specs::variable_switch(Kind::VideoPlayer, "Auto Play"));
        // A Barcode's Show Text has none in 7.2.44's panel, 2D or 1D (57-barcode/07, 09).
        assert!(!crate::widget_specs::variable_switch(Kind::Barcode, "Show Text"));
    }
}
