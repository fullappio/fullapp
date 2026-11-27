pub use fullapp_build_core::core::edit::*;

#[cfg(test)]
mod app_tests {
    use crate::studio::{FlowApp, LeftTab, RightTab};
    use crate::core::model::{Kind, Node, Project};
    use egui::{Context, Event, Key, Modifiers, PointerButton, Pos2, Rect, WidgetType};

    const SIZE: [f32; 2] = [1600.0, 1000.0];

    fn frame(ctx: &Context, app: &mut FlowApp, events: Vec<Event>) {
        #[cfg(debug_assertions)]
        ctx.all_styles_mut(|s| s.debug.show_interactive_widgets = true);
        let _ = ctx.run(egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(SIZE[0], SIZE[1]))), events, ..Default::default() }, |ctx| app.draw_ui(ctx));
    }

    fn idle(ctx: &Context, app: &mut FlowApp) {
        for _ in 0..3 {
            frame(ctx, app, vec![]);
        }
    }

    fn controls(ctx: &Context, roles: &[WidgetType]) -> Vec<Rect> {
        ctx.viewport(|vp| {
            let w = &vp.prev_pass.widgets;
            w.layers().flat_map(|(_, list)| list.iter()).filter(|r| r.enabled).filter_map(|r| {
                let info = w.info(r.id)?;
                (roles.contains(&info.typ) && r.interact_rect.min.x >= SIZE[0] * 0.7 && r.interact_rect.max.y < SIZE[1] && r.interact_rect.min.y > 0.0
                    && r.interact_rect.width() > 2.0).then_some(r.interact_rect)
            }).collect()
        })
    }

    fn button(at: Pos2, pressed: bool) -> Event {
        Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
    }

    fn key(key: Key) -> Event {
        Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
    }

    fn app_with(kind: Kind) -> (Context, FlowApp, u64) {
        let ctx = Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        let mut p = Project::blank("Undo");
        let mut node = Node::new(kind);
        if kind == Kind::Text {
            *node.props.text_mut() = "Hello".into();
        }
        let id = node.id;
        p.pages[0].root.children.push(node);
        app.open_project(p, None);
        app.selected = Some(id);
        app.right = RightTab::Properties;
        idle(&ctx, &mut app);
        (ctx, app, id)
    }

    fn type_in_a_field(ctx: &Context, app: &mut FlowApp, start: &Project) -> bool {
        for field in controls(ctx, &[WidgetType::TextEdit]) {
            frame(ctx, app, vec![Event::PointerMoved(field.center()), button(field.center(), true), button(field.center(), false)]);
            for typed in ["x", "y", "z"] {
                frame(ctx, app, vec![Event::Text(typed.into())]);
                assert!(app.project.undo_steps().len() == 0, "a step was recorded while typing");
            }
            if app.project != *start {
                return true;
            }
            frame(ctx, app, vec![key(Key::Escape)]);
            app.prop_query.clear();
            idle(ctx, app);
            if app.project != *start {
                return true;
            }
        }
        false
    }

    fn assert_one_step(app: &mut FlowApp, start: &Project) {
        assert_eq!(app.project.undo_steps().len(), 1);
        let after = app.project.get().clone();
        app.do_undo();
        assert!(app.project == *start, "undo doesn't give back the project before");
        app.do_redo();
        assert!(app.project == after, "redo doesn't give back the project after");
    }

    #[test]
    fn typing_in_a_field_is_one_undo_step() {
        let (ctx, mut app, _) = app_with(Kind::Text);
        let start = app.project.get().clone();
        assert!(type_in_a_field(&ctx, &mut app, &start), "no field of the Text's panel changed the project");
        frame(&ctx, &mut app, vec![key(Key::Enter)]);
        frame(&ctx, &mut app, vec![key(Key::Escape)]);
        idle(&ctx, &mut app);
        assert_one_step(&mut app, &start);
    }

    #[test]
    fn dragging_a_value_is_one_undo_step() {
        for kind in [Kind::Container, Kind::Text, Kind::Image, Kind::Button, Kind::Slider] {
            let (ctx, mut app, _) = app_with(kind);
            let start = app.project.get().clone();
            for handle in controls(&ctx, &[WidgetType::DragValue, WidgetType::Slider]) {
                let at = handle.center();
                frame(&ctx, &mut app, vec![Event::PointerMoved(at), button(at, true)]);
                for i in 1..=6 {
                    frame(&ctx, &mut app, vec![Event::PointerMoved(at + egui::vec2(8.0 * i as f32, 0.0))]);
                    assert!(app.project.undo_steps().len() == 0, "a step was recorded during the drag");
                }
                frame(&ctx, &mut app, vec![button(at + egui::vec2(48.0, 0.0), false)]);
                idle(&ctx, &mut app);
                if app.project != start {
                    assert_one_step(&mut app, &start);
                    return;
                }
            }
        }
        panic!("no value of the panels could be dragged");
    }

    #[test]
    fn a_page_setting_is_one_undo_step() {
        let (ctx, mut app, _) = app_with(Kind::Text);
        app.selected = None;
        idle(&ctx, &mut app);
        let start = app.project.get().clone();
        for switch in controls(&ctx, &[WidgetType::Checkbox]) {
            frame(&ctx, &mut app, vec![Event::PointerMoved(switch.center()), button(switch.center(), true), button(switch.center(), false)]);
            idle(&ctx, &mut app);
            if app.project != start {
                assert_one_step(&mut app, &start);
                return;
            }
        }
        panic!("no switch of the page's panel changed the project");
    }

    #[test]
    fn undo_after_the_agent_s_work_gives_back_the_project_before_it() {
        let (ctx, mut app, id) = app_with(Kind::Text);
        let dir = std::env::temp_dir().join(format!("fullapp-edit-agent-{}", std::process::id()));
        app.local.export_dir = dir.display().to_string();
        let start = app.project.get().clone();
        let mut incoming = start.clone();
        *incoming.pages[0].root.find_mut(id).unwrap().props.text_mut() = "From the agent".into();
        *app.ai.pending_project.lock().unwrap() = Some(crate::core::model::project_to_json(&incoming));
        idle(&ctx, &mut app);
        assert_eq!(app.project.pages[0].root.find(id).unwrap().props.text(), "From the agent");
        assert_one_step(&mut app, &start);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_design_import_during_typing_is_a_step_of_its_own() {
        let (ctx, mut app, _) = app_with(Kind::Text);
        let start = app.project.get().clone();
        assert!(type_in_a_field(&ctx, &mut app, &start));
        let typed = app.project.get().clone();
        let document = include_str!("../../../design/data/mediconnect_design.json");
        let design: fullapp_module::design::model::Design = serde_json::from_str(document).unwrap();
        let mut shell = fullapp_module::Shell::default();
        shell.request(fullapp_module::Request::Send {
            to: fullapp_module::ModuleId::Build,
            message: fullapp_module::ModuleMessage::ImportDesign(fullapp_module::design::DesignFrame { document: document.to_owned(), frame: design.frames[0].id, sizes: Vec::new() }),
        });
        app.dispatch_shell(&ctx, &mut shell);
        assert_eq!(app.project.pages.len(), start.pages.len() + 1);
        app.do_undo();
        assert!(app.project == typed, "undo after the import doesn't give back the typed text");
        app.do_undo();
        assert!(app.project == start);
    }

    #[test]
    fn idle_frames_change_nothing_on_a_large_project() {
        let ctx = Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        let text = std::fs::read_to_string(&*crate::repo::root().join("golden/project/travel_app.json").to_string_lossy().into_owned()).unwrap();
        app.open_project(crate::core::model::project_from_json(&text).unwrap(), None);
        let first = app.project.pages[0].root.children.first().map(|n| n.id);
        for (left, selected) in [(LeftTab::Pages, None), (LeftTab::Pages, first), (LeftTab::Theme, None), (LeftTab::Settings, None), (LeftTab::AppState, None)] {
            app.left = left;
            app.selected = selected;
            idle(&ctx, &mut app);
            let revision = app.project.revision();
            idle(&ctx, &mut app);
            assert_eq!(app.project.revision(), revision, "{left:?}: an idle frame changed the project");
            assert!(!app.project.can_undo(), "{left:?}: an idle frame recorded a step");
        }
    }
}
