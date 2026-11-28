pub use fullapp_build_core::widget::genui_chat::*;

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use crate::editor::property::widget_specs as ws;
    use serde_json::json;

    fn project() -> (Project, u64) {
        let mut p = Project::blank("GenUI");
        let n = Node::new(Kind::GenUIChat);
        let id = n.id;
        p.pages[0].root.children.push(n);
        (p, id)
    }

    #[test]
    fn genui_defaults_are_the_originals() {
        let n = Node::new(Kind::GenUIChat);
        assert_eq!((n.display_name(), crate::core::model::palette_label(Kind::GenUIChat)), ("GenUIChatWidget".to_string(), "GenUI Chat"));
        let p = &n.props;
        let k = Kind::GenUIChat;
        assert_eq!(p.height_mode, crate::core::model::SizeMode::Auto);
        assert_eq!(ws::text(p, k, "model"), "Default (gemini-3-flash-preview)");
        assert_eq!((ws::text(p, k, "thinking"), ws::text(p, k, "building"), ws::text(p, k, "placeholder")), ("Thinking...".into(), "Putting it together...".into(), "Type a message...".into()));
        assert_eq!(crate::widget::ui::fine::color_name(&ws::color(p, k, "bg")), "#f5f5f5");
        assert_eq!(crate::widget::ui::fine::color_name(&ws::color(p, k, "input_bg")), "White");
        assert_eq!(ws::color(p, k, "user_bg"), crate::core::model::ColorRef::None);
        assert_eq!((ws::num(p, k, "radius"), ws::num(p, k, "spacing"), ws::num(p, k, "user_radius"), ws::num(p, k, "input_radius"), ws::num(p, k, "avatar_size"), ws::num(p, k, "scroll_ms")), (12.0, 8.0, 16.0, 24.0, 32.0, 300.0));
        assert_eq!(ws::pad(p, k, "padding"), [16.0; 4]);
        assert!(ws::on(p, k, "welcome") && ws::on(p, k, "header") && ws::on(p, k, "avatars") && ws::on(p, k, "auto_scroll") && !ws::on(p, k, "follow_ups"));
        assert_eq!((ws::text(p, k, "welcome_title"), ws::text(p, k, "header_title"), ws::text(p, k, "header_icon")), ("Start a conversation".into(), "Chat Assistant".into(), "Robot (default)".into()));
    }

    #[test]
    fn genui_switches_reveal_their_rows() {
        let mut n = Node::new(Kind::GenUIChat);
        let row = |key: &str| super::row(key);
        assert!(ws::visible(&n.props, Kind::GenUIChat, &row("welcome_title")) && ws::visible(&n.props, Kind::GenUIChat, &row("header_icon")));
        n.props.spec.insert("welcome".into(), "false".into());
        n.props.spec.insert("header_icon_on".into(), "false".into());
        assert!(!ws::visible(&n.props, Kind::GenUIChat, &row("welcome_title")) && !ws::visible(&n.props, Kind::GenUIChat, &row("welcome_icon")));
        assert!(ws::visible(&n.props, Kind::GenUIChat, &row("header_title")) && !ws::visible(&n.props, Kind::GenUIChat, &row("header_icon")));
    }

    #[test]
    fn genui_settings_save_and_read_back() {
        let (mut p, id) = project();
        let n = p.pages[0].root.find_mut(id).unwrap();
        for (k, v) in [("model", "gemini-2.5-pro"), ("header_title", "Helper"), ("prompts", "Hi\nWhat can you do?"), ("user_bg", "#123456ff"), ("welcome", "false")] {
            n.props.spec.insert(k.into(), v.into());
        }
        let back: Project = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        let n = back.pages[0].root.find(id).unwrap();
        assert_eq!(super::prompts(&n.props), ["Hi", "What can you do?"]);
        assert_eq!(ws::text(&n.props, Kind::GenUIChat, "header_title"), "Helper");
        assert_eq!(crate::widget::own_only(n).props.spec.get("prompts").map(String::as_str), Some("Hi\nWhat can you do?"));
        let view = crate::ai::builder::compact_node(n);
        assert_eq!((&view["props"]["model"], &view["props"]["headerTitle"], &view["props"]["showWelcome"]), (&json!("gemini-2.5-pro"), &json!("Helper"), &json!(false)));
        let set = |p: &mut Project, props: serde_json::Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "placeholderText": "Ask", "autoScroll": false })).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!(ws::text(&n.props, Kind::GenUIChat, "placeholder"), "Ask");
        assert!(!ws::on(&n.props, Kind::GenUIChat, "auto_scroll"));
    }

    #[test]
    fn genui_settings_reach_the_export() {
        let (mut p, id) = project();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullGenUIChat(),"), "{code}");
        let widgets = crate::export::codegen::widgets_file(&p).text;
        assert!(widgets.contains("class FullGenUIChat extends StatefulWidget") && widgets.contains("'Type a message...'") && !widgets.contains("class FullChat "), "{widgets}");
        let n = p.pages[0].root.find_mut(id).unwrap();
        for (k, v) in [("model", "gemini-2.5-pro"), ("thinking", "Hmm..."), ("bg", "#ffffffff"), ("radius", "0"), ("user_bg", "Primary"), ("placeholder", "Ask"), ("header", "false"), ("prompts", "Hi"), ("welcome_icon", "Sparkle"), ("scroll_ms", "150")] {
            n.props.spec.insert(k.into(), v.into());
        }
        n.props.height_mode = crate::core::model::SizeMode::Fixed;
        n.props.height = 500.0;
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullGenUIChat(height: 500.0, model: 'gemini-2.5-pro', thinkingMessage: 'Hmm...', placeholderText: 'Ask', backgroundColor: Color(0xFFFFFFFF), borderRadius: 0.0, userBubbleColor: context.appColors.primary, showHeader: false, welcomeIcon: Icons.auto_awesome, starterPrompts: ['Hi'], scrollDuration: 150.0),"), "{code}");
    }

    #[test]
    fn genui_needs_firebase() {
        let (p, id) = project();
        let n = p.pages[0].root.find(id).unwrap();
        let rules = super::rules(&p, n);
        assert_eq!(rules, vec![(2, "GenUI Chat Configuration: Firebase must be configured to use Firebase AI Logic backend".to_string())]);
        let entry = crate::core::diagnostics::entry(&p, &crate::core::diagnostics::Diagnostic { severity: crate::core::diagnostics::Severity::Error, message: rules[0].1.clone(), at: Some((p.pages[0].id, id)), blocks_export: false, file: None });
        assert_eq!((entry.title.as_str(), entry.message.as_str()), ("GenUI Chat Configuration", "Firebase must be configured to use Firebase AI Logic backend"));
    }
}
