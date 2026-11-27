use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node};
use crate::editor::property::widget_specs::{F, R, r};
use super::video_player::{PAUSE_ON_NAVIGATION, pause_on_navigation};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, spec_prop};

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
    icon: super::WidgetIcon::new("font-awesome-brands", '\u{f167}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Mute Video", "Pause on Forward Navigation", "Show Controls", "Strict related videos"],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.radius_mut() = 8.0;
    *p.label_mut() = "https://www.youtube.com/watch?v=example".into();
}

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

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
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

pub(crate) struct YoutubeBox {
    pub(crate) screen: f64,
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::YoutubePlayer).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["url"]["type"], &props["mute"]["bindable"]), (&json!("string"), &json!("mute")));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Youtube");
        let youtube = Node::new(Kind::YoutubePlayer);
        let id = youtube.id;
        p.pages[0].root.children.push(youtube);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "url": "https://youtu.be/x", "mute": true, "showControls": false, "showFullScreen": false, "strictRelatedVideos": false,
            "pauseOnForwardNavigation": false })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullYoutubePlayer(url: 'https://youtu.be/x', width: null, height: null, mute: true, showControls: false, showFullScreen: false, \
            strictRelatedVideos: false, pauseOnNavigate: false),"), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["mute"], &view["props"]["pauseOnForwardNavigation"]), (&json!(true), &json!(false)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "url": null, "mute": null, "showControls": null, "showFullScreen": null, "strictRelatedVideos": null })).unwrap();
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("FullYoutubePlayer(url: 'https://www.youtube.com/watch?v=GpXjU-ieAKU', width: null, height: null, \
            mute: false, showControls: true, showFullScreen: true, strictRelatedVideos: true, pauseOnNavigate: false),"));
        let e = set(&mut p, json!({ "mute": "yes" })).unwrap_err();
        assert!(e.contains("\"mute\" can't be"), "{e}");
    }

    #[test]
    fn the_switches_the_export_binds_have_their_variable_button() {
        assert!(!crate::editor::property::widget_specs::variable_switch(Kind::YoutubePlayer, "Show Full Screen Control"));
        assert!(crate::editor::property::widget_specs::variable_switch(Kind::VideoPlayer, "Pause on Forward Navigation"));
        assert!(crate::editor::property::widget_specs::variable_switch(Kind::VideoPlayer, "Auto Play"));
        assert!(!crate::editor::property::widget_specs::variable_switch(Kind::Barcode, "Show Text"));
    }
}
