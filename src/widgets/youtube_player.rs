//! YoutubePlayer in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): a YouTube video in FFYoutubePlayer (a
//! helper class of flutter_flow_widgets.dart over youtube_player_iframe). The helper class, its import and the package
//! stay in codegen.rs (`PACKAGES`, `widgets_file`), written only when the project has one. Its rows are spec rows
//! (`ROWS`); Width and Height are the widget's own stored `width` / `height` (the size pair), common stored fields.
//!
//! Kept as they were (PLAN_MIGRATION.md, bugs): the stored `label` and `radius` of a new player have no row and are never
//! exported. Pause on Forward Navigation (and its ⚙) is FFYoutubePlayer's pauseOnNavigate (it was shown and saved only);
//! Show Full Screen Control has its ⚙ in the panel (the export read a variable nothing showed).

use super::panel::{spec_rows, Editor, Row};
use super::video_player::{pause_on_navigation, PAUSE_ON_NAVIGATION};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node};
use crate::widget_specs::{r, F, R};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::YoutubePlayer,
    description: "A YouTube video (FFYoutubePlayer, over youtube_player_iframe) from its address: muted or not, its controls, the full screen button and related \
        videos. Width and Height are the widget's stored width / height.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: None,
};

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
    spec_prop!("url", "URL", PropType::Text, SpecValue::Text, "url", Some("url"), "the video's YouTube address; null: a sample video"),
    spec_prop!("mute", "Mute Video", PropType::Bool, SpecValue::Bool, "mute", Some("mute"), "null: off"),
    spec_prop!("showControls", "Show Controls", PropType::Bool, SpecValue::Bool, "controls", Some("controls"), "null: on"),
    spec_prop!("showFullScreen", "Show Full Screen Control", PropType::Bool, SpecValue::Bool, "fullscreen", Some("fullscreen"),
        "the full screen button; null: on"),
    PAUSE_ON_NAVIGATION,
    spec_prop!("strictRelatedVideos", "Strict related videos", PropType::Bool, SpecValue::Bool, "strict", Some("strict"), "related videos from the same channel only; null: on"),
];

/// The YouTube Player section: its rows.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(spec_rows))];

/// `FFYoutubePlayer(url: …, width: …, height: …, mute: …, showControls: …, showFullScreen: …, strictRelatedVideos: …)`
/// on one line.
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let k = n.kind;
    let w = g.dimension(p, "width", p.width_mode, p.width).unwrap_or_else(|| "null".into());
    let h = g.dimension(p, "height", p.height_mode, p.height).unwrap_or_else(|| "null".into());
    Call::new("FFYoutubePlayer")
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

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::YoutubePlayer).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["url"]["type"], &props["mute"]["bindable"]), (&json!("string"), &json!("mute")));
    }

    /// The agent's address and switches reach FFYoutubePlayer; null gives the rows' defaults back.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Youtube");
        let youtube = Node::new(Kind::YoutubePlayer);
        let id = youtube.id;
        p.pages[0].root.children.push(youtube);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "url": "https://youtu.be/x", "mute": true, "showControls": false, "showFullScreen": false, "strictRelatedVideos": false,
            "pauseOnForwardNavigation": false })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FFYoutubePlayer(url: 'https://youtu.be/x', width: null, height: null, mute: true, showControls: false, showFullScreen: false, \
            strictRelatedVideos: false, pauseOnNavigate: false),"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["mute"], &view["props"]["pauseOnForwardNavigation"]), (&json!(true), &json!(false)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "url": null, "mute": null, "showControls": null, "showFullScreen": null, "strictRelatedVideos": null })).unwrap();
        assert!(crate::codegen::page_file(&p, &p.pages[0]).text.contains("FFYoutubePlayer(url: 'https://www.youtube.com/watch?v=GpXjU-ieAKU', width: null, height: null, \
            mute: false, showControls: true, showFullScreen: true, strictRelatedVideos: true, pauseOnNavigate: false),"));
        let e = set(&mut p, json!({ "mute": "yes" })).unwrap_err();
        assert!(e.contains("\"mute\" can't be"), "{e}");
    }

    /// Show Full Screen Control and Auto Play (VideoPlayer) carry their ⚙ in the panel, as the export reads one.
    #[test]
    fn the_switches_the_export_binds_have_their_variable_button() {
        assert!(crate::widget_specs::variable_switch(Kind::YoutubePlayer, "Show Full Screen Control"));
        assert!(crate::widget_specs::variable_switch(Kind::VideoPlayer, "Auto Play"));
        assert!(crate::widget_specs::variable_switch(Kind::Barcode, "Show Text"));
    }
}
