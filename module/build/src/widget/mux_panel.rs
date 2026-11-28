pub use fullapp_build_core::widget::mux_panel::*;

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
