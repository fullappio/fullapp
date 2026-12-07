use crate::render::widget_icons::IconPaint;
use crate::studio::*;
use crate::core::model::*;
use crate::render::{Renderer, Runtime};
use crate::editor::canvas::screen::*;
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, colors, Role};
use crate::ai::builder::AiBuilder;
use crate::run::dart_preview::DartPreview;
use crate::editor::Editor;
use crate::editor::preview::PreviewState;
use crate::editor::data::schema::SchemaUi;

#[cfg(test)]
mod editor_interaction_tests {
    use super::*;
    use crate::gate::audit::ui_test::{click, frame};

    #[test]
    fn device_menu_lists_the_original_groups_and_custom_size() {
        let ctx = egui::Context::default();
        let (mut app, _, _) = fixture(&ctx);
        let size = [1600.0, 1100.0];
        click(&ctx, &mut app, size, "iPhone 18 Pro");
        let output = frame(&ctx, &mut app, size, vec![]);
        fn texts(s: &egui::Shape, v: &mut Vec<String>) { match s { egui::Shape::Text(t) => v.push(t.galley.job.text.clone()), egui::Shape::Vec(ss) => for s in ss { texts(s, v) }, _ => {} } }
        let mut seen = vec![];
        for s in &output.shapes { texts(&s.shape, &mut seen); }
        for expected in ["Frequently used", "Phones", "Pixel 11", "2026 · 1170 × 2532", "Apply"] {
            assert!(seen.iter().any(|t| t == expected), "missing {expected}");
        }
        click(&ctx, &mut app, size, "Pixel 11");
        assert_eq!(app.canvas.current_device().name, "Pixel 11");
        app.canvas.custom_device = Some([500.0, 900.0]);
        assert_eq!(app.canvas.current_device().w, 500.0);
    }

    fn fixture(ctx: &egui::Context) -> (FlowApp, u64, u64) {
        let mut app = FlowApp::for_test_sample(ctx);
        let mut button = Node::new(Kind::Button).with(|p| *p.text_mut() = "Drag this button".into());
        button.name = "CanvasButton".into();
        let id = button.id;
        let mut target = Node::new(Kind::Text).with(|p| *p.text_mut() = "Drop below me".into());
        target.name = "DropTarget".into();
        let parent = Node::new(Kind::Column).kids(vec![button, target]);
        let parent_id = parent.id;
        let mut project = Project::blank("Selection fixture");
        project.pages[0].root.children = vec![parent];
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.collapsed.insert(parent_id);
        (app, id, parent_id)
    }

    #[test]
    fn canvas_selection_reveals_the_selected_widget_in_the_tree() {
        let ctx = egui::Context::default();
        let (mut app, id, parent) = fixture(&ctx);
        click(&ctx, &mut app, [1600.0, 1000.0], "Drag this button");
        frame(&ctx, &mut app, [1600.0, 1000.0], vec![]);
        assert_eq!(app.selected, Some(id));
        assert!(ctx.data_mut(|d| d.get_temp::<bool>(egui::Id::new("widget_tree_only"))).unwrap_or(false), "Canvas selection must reveal Widget Tree");
        assert!(!app.collapsed.contains(&parent), "Selected widget's ancestors must expand");
    }

    #[test]
    fn locked_tree_keeps_selection_without_requesting_a_scroll() {
        let ctx = egui::Context::default();
        let (mut app, id, parent) = fixture(&ctx);
        app.select_canvas_widget(&ctx, id);
        assert_eq!(ctx.data_mut(|d| d.get_temp::<u64>(egui::Id::new("reveal_widget"))), Some(id));
        click(&ctx, &mut app, [1600.0, 1000.0], "\u{e10c}");
        assert!(crate::editor::left::tree_scroll_locked(&ctx));
        assert_eq!(ctx.data_mut(|d| d.get_temp::<u64>(egui::Id::new("reveal_widget"))), None);
        click(&ctx, &mut app, [1600.0, 1000.0], "Drag this button");
        assert_eq!(app.selected, Some(id));
        assert!(!app.collapsed.contains(&parent));
        assert_eq!(ctx.data_mut(|d| d.get_temp::<u64>(egui::Id::new("reveal_widget"))), None);
        let saved = ctx.data(|data| serde_json::to_string(data).unwrap());
        let restored = egui::Context::default();
        restored.data_mut(|data| *data = serde_json::from_str(&saved).unwrap());
        assert!(crate::editor::left::tree_scroll_locked(&restored));
        click(&ctx, &mut app, [1600.0, 1000.0], "\u{e10b}");
        app.select_canvas_widget(&ctx, id);
        assert!(!crate::editor::left::tree_scroll_locked(&ctx));
        assert_eq!(ctx.data_mut(|d| d.get_temp::<u64>(egui::Id::new("reveal_widget"))), Some(id));
    }

    fn drag(ctx: &egui::Context, app: &mut FlowApp, size: [f32; 2], from: egui::Pos2, to: egui::Pos2) {
        let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        frame(ctx, app, size, vec![egui::Event::PointerMoved(from)]);
        frame(ctx, app, size, vec![button(from, true)]);
        for step in 1..=8 {
            frame(ctx, app, size, vec![egui::Event::PointerMoved(from + (to - from) * (step as f32 / 8.0))]);
        }
        frame(ctx, app, size, vec![button(to, false)]);
        for _ in 0..3 { frame(ctx, app, size, vec![]); }
    }

    fn text_at(ctx: &egui::Context, app: &mut FlowApp, size: [f32; 2], label: &str) -> egui::Pos2 {
        fn locate(shape: &egui::Shape, label: &str) -> Option<egui::Pos2> {
            match shape {
                egui::Shape::Text(t) if t.galley.job.text == label => Some(t.pos + t.galley.size() / 2.0),
                egui::Shape::Vec(shapes) => shapes.iter().find_map(|s| locate(s, label)),
                _ => None,
            }
        }
        let out = frame(ctx, app, size, vec![]);
        out.shapes.iter().find_map(|s| locate(&s.shape, label)).or_else(|| crate::gate::audit::ui_test::canvas_text_at(ctx, app, label)).unwrap_or_else(|| panic!("no {label}"))
    }

    #[test]
    fn preview_slides_tiles_and_reorders_lists() {
        use crate::core::bindings::{Binding, Source};
        let size = [1600.0, 1000.0];
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        let mut project = Project::blank("Drag fixture");
        let mut tile = Node::new(Kind::SlidableListTile);
        tile.children[0] = tile.children[0].clone().on_tap(Action::ShowSnackBar { message: "archived".into(), millis: 4000 });
        let tile_id = tile.id;
        let mut items = Variable::new("items", VarType::String, "[\"Alpha\",\"Beta\",\"Gamma\"]");
        items.is_list = true;
        project.app_state.push(items);
        let mut list = Node::new(Kind::ListView);
        list.children.push(Node::new(Kind::Text));
        let mut value = Binding::new(Source::AppState, "items");
        value.ty = Some(VarType::String);
        list.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: "item".into(), value: Some(value), max_items: 0 });
        let mut item = Binding::new(Source::DynamicItem, "item");
        item.page = Some(list.id);
        item.ty = Some(VarType::String);
        list.children[0].props.bindings.insert("text".into(), item);
        *list.props.list_view_mut() = ListViewSettings { reorderable: true, drag_handle: DragHandle::EntireItem, ..Default::default() };
        list.flows.push(ActionFlow { trigger: Trigger::OnReorder, actions: vec![Action::ShowSnackBar { message: "Moved {{reorderableOldIndex}} to {{reorderableNewIndex}}".into(), millis: 4000 }] });
        project.pages[0].root.children = vec![tile, list];
        app.open_project(project, None);
        app.start_preview();
        for _ in 0..4 { frame(&ctx, &mut app, size, vec![]); }
        let title = text_at(&ctx, &mut app, size, "Title");
        drag(&ctx, &mut app, size, title + vec2(150.0, 0.0), title + vec2(-60.0, 0.0));
        assert_eq!(app.preview.running.as_ref().unwrap().rt.vals.get(&tile_id).and_then(|v| v.on), Some(true));
        let delete = text_at(&ctx, &mut app, size, "Delete");
        crate::gate::audit::ui_test::click_at(&ctx, &mut app, size, delete);
        for _ in 0..3 { frame(&ctx, &mut app, size, vec![]); }
        let pv = app.preview.running.as_ref().unwrap();
        assert_eq!(pv.snack.as_ref().map(|s| s.0.as_str()), Some("archived"));
        assert_eq!(pv.rt.vals.get(&tile_id).and_then(|v| v.on), Some(false));
        let alpha = text_at(&ctx, &mut app, size, "Alpha");
        let gamma = text_at(&ctx, &mut app, size, "Gamma");
        drag(&ctx, &mut app, size, alpha, gamma + vec2(0.0, 12.0));
        let pv = app.preview.running.as_ref().unwrap();
        assert_eq!(pv.snack.as_ref().map(|s| s.0.as_str()), Some("Moved 0 to 3"));
        assert!(pv.reorder.is_none());
    }

    #[test]
    fn preview_opens_menus_tooltips_and_ranges() {
        let size = [1600.0, 1000.0];
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        let mut project = Project::blank("Menu fixture");
        let mut dd = Node::new(Kind::DropDown);
        *dd.props.options_mut() = vec!["One".into(), "Two".into(), "Three".into()];
        *dd.props.hint_mut() = "Pick".into();
        let dd_id = dd.id;
        let mut tip = Node::new(Kind::Tooltip);
        *tip.props.text_mut() = "Helpful".into();
        let mut child = Node::new(Kind::Text);
        *child.props.text_mut() = "Tap me".into();
        tip.children = vec![child];
        let tip_id = tip.id;
        let mut cal = Node::new(Kind::Calendar);
        cal.props.spec.insert("selection".into(), "Date Range".into());
        cal.props.spec.insert("initial".into(), "2026-03-01".into());
        let cal_id = cal.id;
        project.pages[0].root.children = vec![dd, tip, cal];
        app.open_project(project, None);
        app.start_preview();
        for _ in 0..4 { frame(&ctx, &mut app, size, vec![]); }
        let pick = text_at(&ctx, &mut app, size, "Pick");
        crate::gate::audit::ui_test::click_at(&ctx, &mut app, size, pick);
        assert_eq!(app.preview.running.as_ref().unwrap().menu, Some(dd_id));
        let two = text_at(&ctx, &mut app, size, "Two");
        crate::gate::audit::ui_test::click_at(&ctx, &mut app, size, two);
        let pv = app.preview.running.as_ref().unwrap();
        assert_eq!(pv.rt.vals.get(&dd_id).and_then(|v| v.sel), Some(1));
        assert!(pv.menu.is_none());
        let tap = text_at(&ctx, &mut app, size, "Tap me");
        crate::gate::audit::ui_test::click_at(&ctx, &mut app, size, tap);
        assert_eq!(app.preview.running.as_ref().unwrap().tooltip.map(|t| t.0), Some(tip_id));
        text_at(&ctx, &mut app, size, "Helpful");
        let (d10, d14) = (text_at(&ctx, &mut app, size, "10"), text_at(&ctx, &mut app, size, "14"));
        crate::gate::audit::ui_test::click_at(&ctx, &mut app, size, d10);
        crate::gate::audit::ui_test::click_at(&ctx, &mut app, size, d14);
        let v = app.preview.running.as_ref().unwrap().rt.vals.get(&cal_id).cloned().unwrap_or_default();
        assert_eq!((v.sel, v.num), (Some(10), Some(14.0)));
    }

    fn parts_of(ctx: &egui::Context, id: u64) -> Vec<Rect> {
        let placed: Vec<crate::render::Placed> = ctx.data(|d| d.get_temp(egui::Id::new("canvas_placed"))).unwrap_or_default();
        placed.into_iter().find(|p| p.id == id).unwrap_or_else(|| panic!("no box for {id}")).parts
    }

    #[test]
    fn preview_gestures_hit_the_exact_boxes() {
        let size = [1600.0, 1000.0];
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        let mut project = Project::blank("Gestures");
        let (slider, radio, group, rating, counter) = (Node::new(Kind::Slider), Node::new(Kind::RadioButton), Node::new(Kind::CheckboxGroup), Node::new(Kind::RatingBar), Node::new(Kind::CountController));
        let (ids, start, step, max) = ([slider.id, radio.id, group.id, rating.id, counter.id], counter.props.value(), if counter.props.step() > 0.0 { counter.props.step() } else { 1.0 }, slider.props.max());
        let rating_node = rating.clone();
        project.pages[0].root.children = vec![slider, radio, group, rating, counter];
        app.open_project(project, None);
        app.start_preview();
        for _ in 0..4 { frame(&ctx, &mut app, size, vec![]); }
        let val = |app: &FlowApp, id: u64| app.preview.running.as_ref().unwrap().rt.vals.get(&id).cloned().unwrap_or_default();
        let track = parts_of(&ctx, ids[0])[0];
        crate::gate::audit::ui_test::click_at(&ctx, &mut app, size, egui::pos2(track.right() - 2.0, track.center().y));
        assert_eq!(val(&app, ids[0]).num, Some(max));
        let radios = parts_of(&ctx, ids[1]);
        assert_eq!(radios.len(), 3);
        crate::gate::audit::ui_test::click_at(&ctx, &mut app, size, radios[1].center());
        assert_eq!(val(&app, ids[1]).sel, Some(1));
        frame(&ctx, &mut app, size, vec![]);
        crate::gate::audit::ui_test::click_at(&ctx, &mut app, size, parts_of(&ctx, ids[2])[2].center());
        assert_eq!(val(&app, ids[2]).multi, vec![2]);
        frame(&ctx, &mut app, size, vec![]);
        let stars = crate::widget::ui::rating_bar::cells(&rating_node, parts_of(&ctx, ids[3])[0]);
        crate::gate::audit::ui_test::click_at(&ctx, &mut app, size, stars[2].center());
        assert_eq!(val(&app, ids[3]).num, Some(3.0));
        frame(&ctx, &mut app, size, vec![]);
        crate::gate::audit::ui_test::click_at(&ctx, &mut app, size, parts_of(&ctx, ids[4])[1].center());
        assert_eq!(val(&app, ids[4]).num, Some(start + step));
    }

    #[test]
    fn preview_tabs_and_scroll_to_index_follow_the_exact_layout() {
        use crate::core::bindings::{Binding, Source};
        let size = [1600.0, 1000.0];
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        let mut project = Project::blank("Tabs");
        let mut items = Variable::new("items", VarType::String, &format!("[{}]", (0..30).map(|i| format!("\"Item {i}\"")).collect::<Vec<_>>().join(",")));
        items.is_list = true;
        project.app_state.push(items);
        let mut list = Node::new(Kind::ListView);
        list.props.flex = 1;
        list.children = vec![Node::new(Kind::Text)];
        let mut value = Binding::new(Source::AppState, "items");
        value.ty = Some(VarType::String);
        list.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: "item".into(), value: Some(value), max_items: 0 });
        let mut item = Binding::new(Source::DynamicItem, "item");
        item.page = Some(list.id);
        item.ty = Some(VarType::String);
        list.children[0].props.bindings.insert("text".into(), item);
        let (list_id, item_id) = (list.id, list.children[0].id);
        let mut tabs = Node::new(Kind::TabBar);
        tabs.props.flex = 1;
        let (tab_bar, second_tab) = (tabs.id, crate::core::model::tab_bar_parts(&tabs).0[1].id);
        project.pages[0].root.children = vec![list, tabs];
        app.open_project(project, None);
        app.start_preview();
        for _ in 0..4 { frame(&ctx, &mut app, size, vec![]); }
        let placed: Vec<crate::render::Placed> = ctx.data(|d| d.get_temp(egui::Id::new("canvas_placed"))).unwrap_or_default();
        let tab = placed.iter().find(|p| p.id == second_tab).expect("the second tab's box").rect;
        crate::gate::audit::ui_test::click_at(&ctx, &mut app, size, tab.center());
        assert_eq!(app.preview.running.as_ref().unwrap().rt.vals.get(&tab_bar).and_then(|v| v.sel), Some(1));
        app.preview.running.as_mut().unwrap().scroll_to_item = Some((list_id, 10, 0.0));
        for _ in 0..3 { frame(&ctx, &mut app, size, vec![]); }
        let placed: Vec<crate::render::Placed> = ctx.data(|d| d.get_temp(egui::Id::new("canvas_placed"))).unwrap_or_default();
        let view = placed.iter().find(|p| p.id == list_id).unwrap().rect;
        let visible: Vec<Rect> = placed.iter().filter(|p| p.id == item_id && p.rect.is_positive()).map(|p| p.rect).collect();
        assert!(app.preview.running.as_ref().unwrap().rt.vals.get(&list_id).is_some_and(|v| v.scroll > 0.0));
        assert!((visible[0].top() - view.top()).abs() < 1.0, "{visible:?} in {view:?}");
        assert!(crate::render::layout::paint::painted_texts(&ctx).iter().any(|(t, r)| t == "Item 10" && (r.top() - view.top()).abs() < 20.0));
    }

    #[test]
    fn project_ages_follow_format_relative_timestamp() {
        use crate::studio::format_relative_timestamp as age;
        assert_eq!(age(59), "just now");
        assert_eq!(age(60), "1m ago");
        assert_eq!(age(59 * 60), "59m ago");
        assert_eq!(age(5 * 3600 + 120), "5h ago");
        assert_eq!(age(86_400), "1d ago");
        assert_eq!(age(13 * 86_400), "1w ago");
        assert_eq!(age(29 * 86_400), "4w ago");
        assert_eq!(age(90 * 86_400), "3mo ago");
        assert_eq!(age(800 * 86_400), "2y ago");
        assert!(crate::studio::project_meta_line(1).starts_with("Edited ") && crate::studio::project_meta_line(1).ends_with("y ago by you"));
        assert_eq!(crate::studio::project_meta_line(0), "Edited just now by you");
    }

    #[test]
    fn overflow_pixels_follow_format_pixels() {
        assert_eq!(crate::render::overflow_pixels(80.0), "80");
        assert_eq!(crate::render::overflow_pixels(2.5), "2.5");
        assert_eq!(crate::render::overflow_pixels(1.0), "1.00");
        assert_eq!(crate::render::overflow_pixels(0.5), "0.500");
        assert_eq!(crate::render::overflow_pixels(0.05), "0.0500");
    }

    #[test]
    fn canvas_settings_show_overflows_and_scale_text() {
        let size = [1600.0, 1000.0];
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        let mut project = Project::blank("Overflow fixture");
        let mut column = Node::new(Kind::Column);
        for _ in 0..3 {
            let mut boxed = Node::new(Kind::Container);
            boxed.props.height_mode = SizeMode::Fixed;
            boxed.props.height = 60.0;
            column.children.push(boxed);
        }
        let mut frame_box = Node::new(Kind::Container);
        frame_box.props.height_mode = SizeMode::Fixed;
        frame_box.props.height = 100.0;
        frame_box.children = vec![column];
        project.pages[0].root.children = vec![frame_box];
        app.open_project(project, None);
        let texts = |out: &egui::FullOutput| -> Vec<String> {
            fn walk(shape: &egui::Shape, v: &mut Vec<String>) {
                match shape {
                    egui::Shape::Text(t) => v.push(t.galley.job.text.clone()),
                    egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, v)),
                    _ => {}
                }
            }
            let mut v = vec![];
            out.shapes.iter().for_each(|s| walk(&s.shape, &mut v));
            v
        };
        for _ in 0..3 { frame(&ctx, &mut app, size, vec![]); }
        assert!(!texts(&frame(&ctx, &mut app, size, vec![])).iter().any(|t| t.contains("OVERFLOWED")));
        app.canvas.settings.show_overflows = true;
        let shown = texts(&frame(&ctx, &mut app, size, vec![]));
        assert!(shown.iter().any(|t| t == "BOTTOM OVERFLOWED BY 80 PIXELS"), "{shown:?}");
        assert_eq!(app.canvas.settings.text_scale(), 1.0);
        app.canvas.settings.adjust_text = true;
        assert_eq!(app.canvas.settings.text_scale(), 1.0);
        app.canvas.settings.text_step = TEXT_STEPS.len() - 1;
        assert!(app.canvas.settings.text_scale() > 1.0);
        for _ in 0..3 { frame(&ctx, &mut app, size, vec![]); }
        let rect = ctx.read_response(egui::Id::new("canvas_settings_button")).unwrap().rect;
        crate::gate::audit::ui_test::click_at(&ctx, &mut app, size, rect.center());
        let shown = texts(&frame(&ctx, &mut app, size, vec![]));
        for label in ["PREVIEW", "Adjust Text Sizing", "CANVAS", "Enable Snapping", "Show Resize Bars", "Show Overflows", "Display Language", "PROPERTIES PANEL", "Keep Common Properties Collapsed"] {
            assert!(shown.iter().any(|t| t == label), "{label} missing");
        }
    }

    #[test]
    fn canvas_settings_toggles_keep_the_menu_open_and_the_canvas_drawn() {
        let ctx = egui::Context::default();
        let size = [1600.0, 1000.0];
        let mut app = FlowApp::for_test_sample(&ctx);
        for _ in 0..3 { frame(&ctx, &mut app, size, vec![]); }
        let button = ctx.read_response(egui::Id::new("canvas_settings_button")).expect("canvas settings").rect.center();
        crate::gate::audit::ui_test::click_at(&ctx, &mut app, size, button);
        let out = frame(&ctx, &mut app, size, vec![]);
        fn locate(shape: &egui::Shape, label: &str) -> Option<egui::Pos2> {
            match shape {
                egui::Shape::Text(t) if t.galley.job.text == label => Some(t.pos + t.galley.size() / 2.0),
                egui::Shape::Vec(shapes) => shapes.iter().find_map(|s| locate(s, label)),
                _ => None,
            }
        }
        let row = out.shapes.iter().find_map(|s| locate(&s.shape, "Show Resize Bars")).expect("the setting row");
        crate::gate::audit::ui_test::click_at(&ctx, &mut app, size, row);
        let out = frame(&ctx, &mut app, size, vec![]);
        assert!(out.shapes.iter().any(|s| locate(&s.shape, "Show Resize Bars").is_some()), "clicking a setting keeps the menu open");
        assert!(out.shapes.iter().any(|s| locate(&s.shape, "Explore").is_some()), "the canvas is still drawn");
    }

    #[test]
    fn device_and_orientation_changes_are_interpolated() {
        let mut canvas = CanvasView::default();
        let first = canvas.current_device();
        let start = device_size(&first, canvas.landscape);
        canvas.select_device(6, 0.0);
        let target = device_size(&canvas.current_device(), canvas.landscape);
        assert_eq!(canvas.display_size(0.0), start, "the transition starts on the old device");
        let middle = canvas.display_size(DEVICE_TRANSITION_SECONDS / 2.0);
        assert!(middle.x > start.x.min(target.x) && middle.x < start.x.max(target.x), "{start:?} {middle:?} {target:?}");
        assert_eq!(canvas.display_size(DEVICE_TRANSITION_SECONDS), target);
        assert!(canvas.transition.is_none(), "the transition ends and stops repainting");
        let portrait = canvas.display_size(1.0);
        canvas.toggle_orientation(1.0);
        assert_eq!(canvas.display_size(1.0 + TURN_TRANSITION_SECONDS / 2.0), device_size(&canvas.current_device(), true), "the box is the new orientation throughout the turn");
        let middle = canvas.turn_frame(1.0 + TURN_TRANSITION_SECONDS / 2.0).expect("the device turns");
        assert!((middle.angle - std::f32::consts::FRAC_PI_4).abs() < 0.05, "{:?}", middle.angle);
        assert_eq!(middle.from_size, portrait);
        assert_eq!(middle.to_size, device_size(&canvas.current_device(), true));
        assert!(canvas.turn_frame(2.0).is_none(), "the turn ends and stops repainting");
    }

    #[test]
    fn a_foldable_device_opens_and_closes_between_one_and_two_screens() {
        let mut canvas = CanvasView::default();
        canvas.select_device(device_index("iPhone Duo").expect("the foldable"), 0.0);
        let unfolded = canvas.display_size(1.0);
        assert!(unfolded.x > unfolded.y);
        canvas.toggle_fold(1.0);
        let middle = canvas.display_size(1.0 + FOLD_TRANSITION_SECONDS / 2.0);
        assert!(middle.x < unfolded.x && middle.x > unfolded.x / 2.0, "{middle:?}");
        let folded = canvas.display_size(2.0);
        assert!((folded.x - unfolded.x / 2.0).abs() < 0.01, "{folded:?}");
        assert_eq!(folded.y, unfolded.y);
        canvas.toggle_fold(2.0);
        assert_eq!(canvas.display_size(3.0), unfolded);
    }

    #[test]
    fn the_canvas_paints_the_turning_phone_as_a_rotated_mesh() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        let size = [1600.0, 1000.0];
        app.canvas.device = device_index("iPhone Duo").expect("the foldable");
        app.canvas.turn_preview = Some(0.5);
        app.canvas.turn_transition = Some(TurnTransition { from_size: vec2(951.0, 699.0), to_size: vec2(699.0, 951.0), start: 0.0, from_landscape: false });
        let out = frame(&ctx, &mut app, size, vec![]);
        fn meshes(shape: &egui::Shape, count: &mut usize) {
            match shape {
                egui::Shape::Mesh(_) => *count += 1,
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| meshes(shape, count)),
                _ => {}
            }
        }
        let mut count = 0;
        for shape in &out.shapes { meshes(&shape.shape, &mut count); }
        assert!(count > 0, "the turning phone is painted as a rotated mesh");
        let placed: Vec<crate::render::Placed> = ctx.data(|d| d.get_temp(egui::Id::new("canvas_placed"))).unwrap_or_default();
        assert!(!placed.is_empty(), "the page is still laid out while the phone turns");
        app.canvas.turn_preview = None;
        app.canvas.turn_transition = None;
        let out = frame(&ctx, &mut app, size, vec![]);
        fn glyph_at(shape: &egui::Shape, glyph: &str, at: &mut Option<egui::Pos2>) {
            match shape {
                egui::Shape::Text(text) if text.galley.job.text == glyph => *at = Some(text.pos + text.galley.size() / 2.0),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| glyph_at(shape, glyph, at)),
                _ => {}
            }
        }
        let mut at = None;
        let glyph = crate::render::nav_icons::glyph("unfold_less").to_string();
        for shape in &out.shapes { glyph_at(&shape.shape, &glyph, &mut at); }
        crate::gate::audit::ui_test::click_at(&ctx, &mut app, size, at.expect("the fold button"));
        assert!(app.canvas.folded, "the fold button closes the device");
        app.canvas.fold_transition = None;
        let out = frame(&ctx, &mut app, size, vec![]);
        let mut count = 0;
        for shape in &out.shapes { meshes(&shape.shape, &mut count); }
        let body = ctx.data(|d| d.get_temp::<Rect>(egui::Id::new("canvas_body"))).expect("the canvas body");
        assert!(body.width() > 0.0, "the folded page is laid out on one screen");
    }

    #[test]
    fn the_rotate_button_starts_a_quarter_turn() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        let size = [1600.0, 1000.0];
        let out = frame(&ctx, &mut app, size, vec![]);
        fn glyph_at(shape: &egui::Shape, glyph: &str, at: &mut Option<egui::Pos2>) {
            match shape {
                egui::Shape::Text(text) if text.galley.job.text == glyph => *at = Some(text.pos + text.galley.size() / 2.0),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| glyph_at(shape, glyph, at)),
                _ => {}
            }
        }
        let mut at = None;
        let glyph = crate::render::nav_icons::glyph("screen_rotation").to_string();
        for shape in &out.shapes { glyph_at(&shape.shape, &glyph, &mut at); }
        crate::gate::audit::ui_test::click_at(&ctx, &mut app, size, at.expect("the rotate button"));
        assert!(app.canvas.turn_transition.is_some(), "the rotate button starts the turn");
        assert!(app.canvas.landscape, "the canvas ends in the other orientation");
    }

    #[test]
    fn components_hide_the_device_frame_by_default() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        let mut component = Component { id: 0, name: "Header".into(), root: Node::new(Kind::Column) };
        component.id = component.root.id;
        let id = component.id;
        app.project.setup().components.push(component);
        app.editing = Editing::Component(id);
        assert!(app.canvas.frame, "pages keep the device frame");
        assert!(!app.canvas.frame_shown(true), "components hide it by default");
        for _ in 0..3 { frame(&ctx, &mut app, [1600.0, 1000.0], vec![]); }
        for key in ["frame", "status", "safe_area", "keyboard", "dark"] {
            assert!(ctx.read_response(egui::Id::new(("canvas_preview_control", key))).is_some(), "{key} stays visible");
        }
        app.canvas.set_frame_shown(true, true);
        assert!(app.canvas.frame_shown(true));
        assert!(app.canvas.frame, "the page preference is untouched");
    }

    #[test]
    fn resize_handles_and_bars_resize_the_widget_and_the_screen() {
        let ctx = egui::Context::default();
        let size = [1500.0, 1000.0];
        let mut app = FlowApp::for_test_sample(&ctx);
        let mut project = Project::blank("Resize");
        let mut boxed = Node::new(Kind::Container);
        boxed.props.width = 100.0;
        let id = boxed.id;
        *project.pages[0].root.props.cross_axis_mut() = CrossAxis::Center;
        project.pages[0].root.children = vec![boxed];
        app.open_project(project, None);
        app.selected = Some(id);
        app.canvas.zoom = Some(1.0);
        for _ in 0..3 { frame(&ctx, &mut app, size, vec![]); }
        let handle = ctx.read_response(egui::Id::new(("widget-resize-handle", id, 0usize))).expect("width handle").rect.center();
        drag(&ctx, &mut app, size, handle, handle + vec2(20.0, 0.0));
        let width = app.root().unwrap().find(id).unwrap().props.width;
        assert!((width - 140.0).abs() < 6.0, "{width}");
        app.canvas.settings.snapping = true;
        app.canvas.settings.snap = [25.0, 25.0];
        for _ in 0..2 { frame(&ctx, &mut app, size, vec![]); }
        let handle = ctx.read_response(egui::Id::new(("widget-resize-handle", id, 0usize))).expect("width handle").rect.center();
        drag(&ctx, &mut app, size, handle, handle + vec2(9.0, 0.0));
        let width = app.root().unwrap().find(id).unwrap().props.width;
        assert_eq!(width % 25.0, 0.0, "{width}");
        app.canvas.settings.resize_bars = true;
        let before = app.canvas.current_device().w;
        for _ in 0..2 { frame(&ctx, &mut app, size, vec![]); }
        let bar = ctx.read_response(egui::Id::new(("screen-resize-bar", 0usize))).expect("right bar").rect.center();
        drag(&ctx, &mut app, size, bar, bar + vec2(30.0, 0.0));
        assert_eq!(app.canvas.current_device().name, "Custom");
        assert!(app.canvas.current_device().w > before + 40.0, "{} -> {}", before, app.canvas.current_device().w);
    }

    #[test]
    fn an_overflowed_widget_draws_no_handle_outside_the_device() {
        let ctx = egui::Context::default();
        let size = [1600.0, 1000.0];
        let mut app = FlowApp::for_test_sample(&ctx);
        let mut project = Project::blank("Overflow");
        let mut wide = Node::new(Kind::Container);
        wide.props.width = 600.0;
        let button = Node::new(Kind::Button);
        let id = button.id;
        let mut row = Node::new(Kind::Row);
        row.children = vec![wide, button];
        project.pages[0].root.children = vec![row];
        app.open_project(project, None);
        app.selected = Some(id);
        for _ in 0..3 { frame(&ctx, &mut app, size, vec![]); }
        let out = frame(&ctx, &mut app, size, vec![]);
        let body = ctx.data_mut(|d| d.get_temp::<Rect>(egui::Id::new("canvas_body"))).expect("the canvas body");
        assert!(ctx.read_response(egui::Id::new(("widget-resize-handle", id, 1usize))).is_none(), "a handle off the screen");
        let handle_fill = Color32::from_rgb(0xC8, 0xE5, 0xE2);
        for shape in &out.shapes {
            if let egui::Shape::Rect(r) = &shape.shape {
                if r.fill == handle_fill {
                    assert!(shape.clip_rect.intersect(r.rect).max.x <= body.right() + 2.0, "handle drawn at {:?} outside {body:?}", r.rect);
                }
            }
        }
    }

    #[test]
    fn canvas_controls_change_the_preview_without_editing_project_or_device() {
        for size in [[1100.0, 700.0], [1600.0, 1000.0]] {
            let ctx = egui::Context::default();
            let mut app = FlowApp::for_test_sample(&ctx);
            let project = app.project.clone();
            let device = app.canvas.device;
            for key in ["status", "frame", "safe_area", "keyboard", "dark"] {
                for _ in 0..4 { frame(&ctx, &mut app, size, vec![]); }
                let rect = ctx.read_response(egui::Id::new(("canvas_preview_control", key))).unwrap().rect;
                crate::gate::audit::ui_test::click_at(&ctx, &mut app, size, rect.center());
            }
            assert!(!app.canvas.frame && !app.canvas.status_bar && !app.canvas.safe_area && app.canvas.keyboard && app.canvas.dark);
            for _ in 0..2 { frame(&ctx, &mut app, size, vec![]); }
            assert!(ctx.read_response(egui::Id::new(("canvas_preview_control", "status"))).is_some(), "the same controls stay visible without the device frame");
            assert_eq!(app.canvas.device, device);
            assert_eq!(app.project, project);
            app.canvas.device = 6;
            app.canvas.landscape = true;
            frame(&ctx, &mut app, size, vec![]);
            let texture = ctx.data_mut(|data| data.get_temp::<egui::TextureHandle>(
                egui::Id::new(("original-preview-keyboard", "ipad-landscape")))).unwrap();
            assert!(texture.size()[0] <= ctx.input(|input| input.max_texture_side));
            let dir = crate::repo::root().join("target/test-scratch/canvas-capture");
            std::fs::create_dir_all(&dir).unwrap();
            let image = egui::ColorImage::filled([200, 100], Color32::from_rgb(40, 80, 120));
            let path = dir.join(format!("capture-{}.png", size[0]));
            save_capture(&image, Rect::from_min_max(pos2(5.0, 10.0), pos2(35.0, 40.0)), 2.0, &path).unwrap();
            let png = image::open(path).unwrap();
            assert_eq!((png.width(), png.height()), (60, 60));
            assert!(save_capture(&image, Rect::from_min_max(pos2(500.0, 500.0), pos2(600.0, 600.0)), 1.0, &dir.join("invalid.png")).is_err());
        }
    }

    #[test]
    fn searched_tree_disables_both_drag_start_and_drop() {
        let ctx = egui::Context::default();
        let (mut app, id, parent) = fixture(&ctx);
        app.select_canvas_widget(&ctx, id);
        let size = [1600.0, 1000.0];
        ctx.data_mut(|d| d.insert_temp(egui::Id::new("widget_tree_query"), "CanvasButton".to_string()));
        for _ in 0..4 { frame(&ctx, &mut app, size, vec![]); }
        let out = frame(&ctx, &mut app, size, vec![]);
        assert!(!out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t)
            if t.galley.job.text == "Drag and drop is disabled when searching for widgets.")));
        let start = out.shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.job.text == "CanvasButton" => Some(t.pos + t.galley.size() / 2.0), _ => None,
        }).unwrap();
        let pointer = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        frame(&ctx, &mut app, size, vec![egui::Event::PointerMoved(start), pointer(start, true)]);
        frame(&ctx, &mut app, size, vec![egui::Event::PointerMoved(start + vec2(15.0, 0.0))]);
        assert!(egui::DragAndDrop::payload::<DragItem>(&ctx).is_none());
        frame(&ctx, &mut app, size, vec![pointer(start, false)]);
        egui::DragAndDrop::set_payload(&ctx, DragItem::New(Kind::Text));
        frame(&ctx, &mut app, size, vec![egui::Event::PointerMoved(start), pointer(start, false)]);
        assert_eq!(app.root().unwrap().find(parent).unwrap().children.len(), 2);
        assert_eq!(app.selected, Some(id));
    }

    #[test]
    fn a_palette_widget_dropped_on_the_canvas_is_inserted_at_the_pointer() {
        let ctx = egui::Context::default();
        let (mut app, _, parent) = fixture(&ctx);
        let size = [1600.0, 1000.0];
        for _ in 0..4 { frame(&ctx, &mut app, size, vec![]); }
        let target = crate::gate::audit::ui_test::canvas_text_at(&ctx, &app, "Drop below me").expect("the text") + vec2(0.0, 4.0);
        egui::DragAndDrop::set_payload(&ctx, DragItem::New(Kind::Image));
        frame(&ctx, &mut app, size, vec![egui::Event::PointerMoved(target)]);
        frame(&ctx, &mut app, size, vec![egui::Event::PointerButton { pos: target, button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::NONE }]);
        let kids: Vec<Kind> = app.root().unwrap().find(parent).unwrap().children.iter().map(|c| c.kind).collect();
        assert_eq!(kids, vec![Kind::Button, Kind::Text, Kind::Image]);
    }

    #[test]
    fn hover_wheel_and_zoom_follow_the_exact_canvas() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        let mut list = Node::new(Kind::ListView);
        list.props.flex = 1;
        list.children = (0..30).map(|_| Node::new(Kind::Container).with(|p| { p.height_mode = SizeMode::Fixed; p.height = 60.0; *p.fill_mut() = ColorRef::theme("Primary"); })).collect();
        let (list_id, first_id) = (list.id, list.children[0].id);
        let mut project = Project::blank("Wheel");
        project.pages[0].root.children = vec![list];
        app.open_project(project, None);
        app.canvas.zoom = Some(1.0);
        let size = [1600.0, 1000.0];
        for _ in 0..4 { frame(&ctx, &mut app, size, vec![]); }
        let placed: Vec<crate::render::Placed> = ctx.data(|d| d.get_temp(egui::Id::new("canvas_placed"))).unwrap_or_default();
        let view = placed.iter().find(|p| p.id == list_id).expect("the list").clone();
        assert!(view.scroll_extent > 0.0);
        let at = view.rect.center();
        let out = frame(&ctx, &mut app, size, vec![egui::Event::PointerMoved(at)]);
        let item = placed.iter().filter(|p| p.rect.contains(at)).max_by_key(|p| p.depth).unwrap().rect;
        let hovered = out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.stroke.color == fullapp_theme::dark().get(Role::BuildCanvasHover) && (r.rect.min - item.min).length() < 0.5));
        assert!(hovered, "no hover outline on {item:?}");
        for _ in 0..10 {
            frame(&ctx, &mut app, size, vec![egui::Event::PointerMoved(at), egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, -40.0), modifiers: egui::Modifiers::NONE }]);
        }
        for _ in 0..10 { frame(&ctx, &mut app, size, vec![egui::Event::PointerMoved(at)]); }
        let offset = app.canvas.view_scroll.get(&list_id).copied().unwrap_or(0.0);
        assert!(offset > 0.0 && offset <= view.scroll_extent, "{offset}");
        assert_eq!(app.canvas.scroll, 0.0);
        let placed: Vec<crate::render::Placed> = ctx.data(|d| d.get_temp(egui::Id::new("canvas_placed"))).unwrap_or_default();
        let first = placed.iter().find(|p| p.id == first_id).map_or(0.0, |p| p.rect.height());
        assert!(first < 60.0, "the first item scrolled out of view: {first}");
        frame(&ctx, &mut app, size, vec![egui::Event::PointerMoved(at), egui::Event::Zoom(1.25)]);
        assert!(app.canvas.zoom.is_some_and(|z| z > 1.0), "{:?}", app.canvas.zoom);
    }

    #[test]
    fn dragging_a_canvas_widget_starts_a_move() {
        let ctx = egui::Context::default();
        let (mut app, id, _) = fixture(&ctx);
        for _ in 0..4 { frame(&ctx, &mut app, [1600.0, 1000.0], vec![]); }
        let output = frame(&ctx, &mut app, [1600.0, 1000.0], vec![]);
        let _ = output;
        let pos = crate::gate::audit::ui_test::canvas_text_at(&ctx, &app, "Drag this button").expect("the button");
        frame(&ctx, &mut app, [1600.0, 1000.0], vec![egui::Event::PointerMoved(pos), egui::Event::PointerButton {
            pos, button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::NONE,
        }]);
        frame(&ctx, &mut app, [1600.0, 1000.0], vec![egui::Event::PointerMoved(pos + vec2(15.0, 20.0))]);
        assert!(matches!(egui::DragAndDrop::payload::<DragItem>(&ctx).as_deref(), Some(DragItem::Move(moving)) if *moving == id), "Dragging an existing canvas widget must move it");
        let output = frame(&ctx, &mut app, [1600.0, 1000.0], vec![]);
        let _ = output;
        let target = crate::gate::audit::ui_test::canvas_text_at(&ctx, &app, "Drop below me").expect("the text") + vec2(0.0, 3.0);
        frame(&ctx, &mut app, [1600.0, 1000.0], vec![egui::Event::PointerMoved(target)]);
        frame(&ctx, &mut app, [1600.0, 1000.0], vec![egui::Event::PointerButton {
            pos: target, button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::NONE,
        }]);
        assert_eq!(app.root().unwrap().children[0].children.last().unwrap().id, id, "Dropping below the text must reorder the existing button");
        assert_eq!(app.selected, Some(id));
    }

    #[test]
    fn canvas_to_tree_and_tree_reordering_move_the_same_widget() {
        let ctx = egui::Context::default();
        let (mut app, id, parent) = fixture(&ctx);
        let size = [1600.0, 1000.0];
        fn locate(ctx: &egui::Context, app: &mut FlowApp, label: &str) -> egui::Pos2 {
            super::editor_interaction_tests::text_at(ctx, app, [1600.0, 1000.0], label)
        }
        for _ in 0..4 { frame(&ctx, &mut app, size, vec![]); }
        frame(&ctx, &mut app, size, vec![]);
        let start = locate(&ctx, &mut app, "Drag this button");
        frame(&ctx, &mut app, size, vec![egui::Event::PointerMoved(start), egui::Event::PointerButton {
            pos: start, button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::NONE,
        }]);
        frame(&ctx, &mut app, size, vec![egui::Event::PointerMoved(start + vec2(15.0, 20.0))]);
        for _ in 0..4 { frame(&ctx, &mut app, size, vec![]); }
        frame(&ctx, &mut app, size, vec![]);
        let target = locate(&ctx, &mut app, "DropTarget") + vec2(0.0, 10.0);
        frame(&ctx, &mut app, size, vec![egui::Event::PointerMoved(target)]);
        frame(&ctx, &mut app, size, vec![egui::Event::PointerButton {
            pos: target, button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::NONE,
        }]);
        assert_eq!(app.root().unwrap().find(parent).unwrap().children.last().unwrap().id, id);
        frame(&ctx, &mut app, size, vec![]);
        let start = locate(&ctx, &mut app, "CanvasButton");
        let target = locate(&ctx, &mut app, "DropTarget") - vec2(0.0, 10.0);
        frame(&ctx, &mut app, size, vec![egui::Event::PointerMoved(start), egui::Event::PointerButton {
            pos: start, button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::NONE,
        }]);
        frame(&ctx, &mut app, size, vec![egui::Event::PointerMoved(target)]);
        frame(&ctx, &mut app, size, vec![egui::Event::PointerButton {
            pos: target, button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::NONE,
        }]);
        assert_eq!(app.root().unwrap().find(parent).unwrap().children.first().unwrap().id, id);
        assert_eq!(app.root().unwrap().find(parent).unwrap().children.len(), 2);
        assert_eq!(app.selected, Some(id));
    }
}

pub(crate) fn editor_runtime(p: &Project) -> Runtime {
    let mut rt = Runtime::from_project(p);
    rt.constants.insert("__random_seed".into(), p.initial_page.to_string());
    rt
}

fn fit_scale(avail: Rect, dev: egui::Vec2) -> f32 {
    let s = ((avail.width() - 80.0) / (dev.x + 30.0)).min((avail.height() - 110.0) / (dev.y + 30.0));
    s.clamp(0.15, 2.0)
}

fn pill(ui: &mut Ui, rect: Rect) {
    fullapp_ui::pill(ui, rect);
}

fn draw_keyboard(ui: &Ui, screen: Rect, device: &Device, landscape: bool, dark: bool) {
    let (name, bytes): (&str, &[u8]) = if device.kind == DeviceKind::Desktop { return; }
    else if device.name.starts_with("iPad") {
        if landscape { ("ipad-landscape", include_bytes!("../../../../../asset/keyboard/ipad_landscape_keyboard.png")) }
        else { ("ipad-portrait", include_bytes!("../../../../../asset/keyboard/ipad_portrait_keyboard.png")) }
    } else if device.name.starts_with("iPhone") {
        if dark { ("ios-dark", include_bytes!("../../../../../asset/keyboard/ios_keyboard_dark.png")) }
        else { ("ios", include_bytes!("../../../../../asset/keyboard/ios_keyboard.png")) }
    } else { ("android", include_bytes!("../../../../../asset/keyboard/android_keyboard.png")) };
    let key = egui::Id::new(("original-preview-keyboard", name));
    let texture = ui.ctx().data_mut(|data| data.get_temp::<egui::TextureHandle>(key)).unwrap_or_else(|| {
        let source = image::load_from_memory(bytes).expect("original keyboard PNG");
        let maximum = ui.ctx().input(|input| input.max_texture_side) as u32;
        let image = if source.width() > maximum || source.height() > maximum {
            source.resize(maximum, maximum, image::imageops::FilterType::Lanczos3)
        } else { source }.into_rgba8();
        let texture = ui.ctx().load_texture(name,
            egui::ColorImage::from_rgba_unmultiplied([image.width() as usize, image.height() as usize], image.as_raw()),
            egui::TextureOptions::LINEAR);
        ui.ctx().data_mut(|data| data.insert_temp(key, texture.clone()));
        texture
    });
    let height = (screen.width() * texture.size()[1] as f32 / texture.size()[0] as f32).min(screen.height());
    let rect = Rect::from_min_max(pos2(screen.left(), screen.bottom() - height), screen.max);
    ui.painter().with_clip_rect(screen.intersect(ui.clip_rect())).image(texture.id(), rect,
        Rect::from_min_max(egui::Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);
}

pub(crate) fn save_capture(image: &egui::ColorImage, rect: Rect, scale: f32, path: &std::path::Path) -> Result<(), String> {
    let width = image.size[0] as u32;
    let height = image.size[1] as u32;
    let min_x = (rect.left() * scale).max(0.0).round().min(width as f32) as u32;
    let min_y = (rect.top() * scale).max(0.0).round().min(height as f32) as u32;
    let max_x = (rect.right() * scale).max(0.0).round().min(width as f32) as u32;
    let max_y = (rect.bottom() * scale).max(0.0).round().min(height as f32) as u32;
    if max_x <= min_x || max_y <= min_y { return Err(t!("build-canvas-outside-captured-window")); }
    let bytes: Vec<u8> = image.pixels.iter().flat_map(|pixel| pixel.to_srgba_unmultiplied()).collect();
    let full = image::RgbaImage::from_raw(width, height, bytes).ok_or_else(|| t!("build-canvas-invalid-window-pixels"))?;
    image::imageops::crop_imm(&full, min_x, min_y, max_x-min_x, max_y-min_y).to_image()
        .save(path).map_err(|error| error.to_string())
}

pub fn finish_capture(canvas: &mut CanvasView, editor: &mut Editor, ctx: &egui::Context) {
    if canvas.capture.is_none() { return; }
    let captured = ctx.input(|input| input.events.iter().find_map(|event| match event {
        egui::Event::Screenshot { image, .. } => Some(image.clone()), _ => None,
    }));
    if let Some(image) = captured {
        let (path, rect, scale) = canvas.capture.take().unwrap();
        match save_capture(&image, rect, scale, &path) {
            Ok(()) => editor.toast(t!("build-canvas-screenshot-downloaded")),
            Err(error) => editor.toast(t!("build-canvas-could-not-save-screenshot", error = error)),
        }
    }
}

fn turn_layer(name: &str) -> egui::LayerId {
    egui::LayerId::new(egui::Order::Background, egui::Id::new(("canvas-turn", name)))
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn fade(color: Color32, alpha: f32) -> Color32 {
    if alpha >= 0.999 { return color; }
    let alpha = alpha.clamp(0.0, 1.0);
    Color32::from_rgba_premultiplied(
        (color.r() as f32 * alpha).round() as u8,
        (color.g() as f32 * alpha).round() as u8,
        (color.b() as f32 * alpha).round() as u8,
        (color.a() as f32 * alpha).round() as u8,
    )
}

/// Tessellates the shapes a layer holds, pivots the mesh around `center` and paints it.
fn paint_layer_rotated(ctx: &egui::Context, layer: egui::LayerId, painter: &egui::Painter, center: egui::Pos2, angle: f32, alpha: f32, clip: Rect) {
    let shapes: Vec<egui::epaint::ClippedShape> = ctx.graphics(|graphics| graphics.get(layer).map(|list| list.all_entries().cloned().collect()).unwrap_or_default());
    ctx.graphics_mut(|graphics| { *graphics.entry(layer) = egui::layers::PaintList::default(); });
    if shapes.is_empty() || alpha <= 0.001 { return; }
    let primitives = ctx.tessellate(shapes, ctx.pixels_per_point());
    let rotation = egui::emath::Rot2::from_angle(angle);
    let mut meshes: Vec<(egui::TextureId, egui::Mesh)> = Vec::new();
    for primitive in primitives {
        let egui::epaint::Primitive::Mesh(mesh) = primitive.primitive else { continue };
        let slot = match meshes.iter().position(|(texture, _)| *texture == mesh.texture_id) {
            Some(index) => index,
            None => { meshes.push((mesh.texture_id, egui::Mesh::default())); meshes.len() - 1 }
        };
        let out = &mut meshes[slot].1;
        out.texture_id = mesh.texture_id;
        let base = out.vertices.len() as u32;
        out.vertices.extend(mesh.vertices.into_iter().map(|vertex| egui::epaint::Vertex {
            pos: center + rotation * (vertex.pos - center),
            uv: vertex.uv,
            color: fade(vertex.color, alpha),
        }));
        out.indices.extend(mesh.indices.into_iter().map(|index| base + index));
    }
    let clip = clip.intersect(painter.clip_rect());
    for (_, mesh) in meshes {
        if !mesh.is_empty() { painter.with_clip_rect(clip).add(egui::Shape::Mesh(std::sync::Arc::new(mesh))); }
    }
}

fn compose_turn(ctx: &egui::Context, painter: &egui::Painter, center: egui::Pos2, frame: &TurnFrame, clip: Rect) {
    let fade = smoothstep(0.58, 0.72, frame.progress);
    paint_layer_rotated(ctx, turn_layer("frame"), painter, center, frame.angle, 1.0, clip);
    paint_layer_rotated(ctx, turn_layer("old"), painter, center, frame.angle, 1.0 - fade, clip);
    paint_layer_rotated(ctx, turn_layer("new"), painter, center, frame.angle - std::f32::consts::FRAC_PI_2, fade, clip);
}

pub fn editor(ai: &mut AiBuilder, schema: &mut SchemaUi, canvas: &mut CanvasView, preview: &mut PreviewState, editor: &mut Editor, ui: &mut Ui) {
    crate::editor::tone::region(ui, |ui| editor_body(ai, schema, canvas, preview, editor, ui))
}

fn editor_body(ai: &mut AiBuilder, schema: &mut SchemaUi, canvas: &mut CanvasView, preview: &mut PreviewState, editor: &mut Editor, ui: &mut Ui) {
    let [bg, text, muted, panel, panel2, border, accent_hi, accent_text, teal, hover_edge, drop_edge] = colors(ui, [Role::BgWindow, Role::Text, Role::TextMuted, Role::SurfacePanel, Role::SurfaceRaised, Role::Line, Role::AccentHover, Role::AccentText, Role::BuildCanvasSelectionTeal, Role::BuildCanvasHover, Role::BuildCanvasDropTarget]);
    let full = ui.max_rect();
    let component = matches!(editor.editing, Editing::Component(_));
    let frame_shown = canvas.frame_shown(component);
    let dev = canvas.current_device();
    let turn = canvas.turn_frame(editor.time);
    let openness = canvas.openness(editor.time);
    let dsize = canvas.display_size(editor.time);
    if canvas.transition.is_some() || canvas.turn_transition.is_some() || canvas.fold_transition.is_some() { ui.ctx().request_repaint(); }
    let header_h = crate::studio::layout::PANEL_HEADER_HEIGHT;
    let canvas_area = Rect::from_min_max(full.min + vec2(0.0, header_h), full.max);
    let fit = fit_scale(canvas_area, dsize).min(canvas.fit_max);
    let s = canvas.zoom.unwrap_or(fit);
    let turn_scale = turn.as_ref().map(|frame| {
        let from = fit_scale(canvas_area, frame.from_size).min(canvas.fit_max);
        let to = fit_scale(canvas_area, frame.to_size).min(canvas.fit_max);
        from + (to - from) * frame.eased
    });

    let painter = ui.painter().clone();
    painter.rect_filled(full, CornerRadius::ZERO, canvas.settings.canvas_color.unwrap_or(bg));

    let component_size = if component {
        editor.root().cloned().map(|root| {
            let rt = editor_runtime(&editor.project);
            let mut r = Renderer::new(&editor.project, &rt, painter.clone(), canvas.dark, 1.0, false, editor.time);
            r.viewport = dsize;
            let sz = crate::render::layout::canvas::component_size(&mut r, &root, dsize, crate::render::layout::Platform::of_device(dev.name));
            vec2(sz.x.clamp(1.0, dsize.x), sz.y.max(1.0))
        })
    } else { None };

    let center = pos2(canvas_area.center().x, canvas_area.top() + (canvas_area.height() - 42.0) / 2.0);
    let screen_size = component_size.unwrap_or(dsize) * s;
    let screen_rect = if let Some(frame) = &turn {
        let scale = turn_scale.unwrap_or(s);
        let old = Rect::from_center_size(center, frame.from_size * scale);
        if frame_shown {
            let frame_painter = egui::Painter::new(ui.ctx().clone(), turn_layer("frame"), Rect::EVERYTHING);
            if dev.foldable { draw_foldable_frame(&frame_painter, &*ui, center, old.size(), &dev, scale, openness, !frame.from_landscape); }
            else { draw_frame_on(&frame_painter, &*ui, center, old.size(), &dev, scale); }
        }
        Rect::from_center_size(center, dsize * scale)
    } else if frame_shown && dev.foldable {
        draw_foldable_frame(&painter, &*ui, center, screen_size, &dev, s, openness, !canvas.landscape)
    } else if frame_shown {
        draw_frame_on(&painter, &*ui, center, screen_size, &dev, s)
    } else {
        Rect::from_center_size(center, screen_size)
    };
    ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new("canvas_capture_rect"), screen_rect));
    let mut rt = editor_runtime(&editor.project);
    if let Some(page) = editor.page() { rt.page_state = page_state_defaults(page); }
    rt.text_scale = Some(canvas.settings.text_scale());
    rt.show_overflows = canvas.settings.show_overflows;
    for (id, offset) in &canvas.view_scroll {
        rt.vals.entry(*id).or_default().scroll = *offset;
    }
    let root = match editor.root() {
        Some(r) => r.clone(),
        None => return,
    };
    let page = editor.page().cloned();
    let args = ScreenArgs {
        chrome: Some(ScreenChrome { frame: frame_shown, status_bar: canvas.status_bar, safe_area: canvas.safe_area }),
        project: &editor.project,
        root: &root,
        page: page.as_ref(),
        rt: &rt,
        dark: canvas.dark,
        preview: false,
        viewport: dsize,
        time: editor.time,
        anim_t0: 0.0,
        s,
        scroll: canvas.scroll,
        can_go_back: false,
        device: &dev,
    };
    if let Some(frame) = &turn {
        let scale = turn_scale.unwrap_or(s);
        let old = Rect::from_center_size(center, frame.from_size * scale);
        let old_painter = egui::Painter::new(ui.ctx().clone(), turn_layer("old"), Rect::EVERYTHING);
        let old_args = ScreenArgs { viewport: frame.from_size, s: scale, ..args };
        draw_screen(&old_painter, old, &old_args);
    }
    let content_painter = if turn.is_some() { egui::Painter::new(ui.ctx().clone(), turn_layer("new"), Rect::EVERYTHING) } else { painter.clone() };
    let out = draw_screen(&content_painter, screen_rect, &args);
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("canvas_placed"), out.placed.clone()));
    if canvas.keyboard && turn.is_none() { draw_keyboard(ui, screen_rect, &dev, canvas.landscape, canvas.dark); }
    if turn.is_none() && frame_shown && dev.foldable { draw_fold_hinge(&painter, &*ui, screen_rect, s, openness, !canvas.landscape); }

    let canvas_resp = ui.interact(screen_rect, ui.id().with("screen"), Sense::click_and_drag());
    if turn.is_none() && canvas_resp.hovered() {
        let (delta, zoom_delta) = ui.input(|i| (i.smooth_scroll_delta, i.zoom_delta()));
        let dy = delta.y;
        let view = if delta != egui::Vec2::ZERO {
            canvas_resp.hover_pos().and_then(|at| out.placed.iter().filter(|p| p.scroll_extent > 0.0 && p.rect.contains(at)).max_by_key(|p| p.depth))
        } else {
            None
        };
        if zoom_delta != 1.0 {
            canvas.zoom = Some((s * zoom_delta).clamp(ZOOM_LEVELS[0], ZOOM_LEVELS[ZOOM_LEVELS.len() - 1]));
        } else if let Some(area) = view {
            let d = if area.scroll_horizontal && delta.x != 0.0 { delta.x } else { dy };
            let offset = canvas.view_scroll.entry(area.id).or_insert(0.0);
            *offset = (*offset - d / s.max(0.01)).clamp(0.0, area.scroll_extent);
        } else if dy != 0.0 {
            let max = (out.content_h - out.body.height()).max(0.0);
            canvas.scroll = (canvas.scroll - dy).clamp(0.0, max);
        }
    }
    if let Ok(path) = std::env::var("FULLAPP_LAYOUT_DUMP") {
        let rows: Vec<_> = out.placed.iter().map(|p| {
            let r = p.rect.translate(-screen_rect.min.to_vec2()) / s;
            serde_json::json!([p.id, p.kind.label(), p.depth, (r.min.x * 10.0).round() / 10.0, (r.min.y * 10.0).round() / 10.0, (r.width() * 10.0).round() / 10.0, (r.height() * 10.0).round() / 10.0])
        }).collect();
        let _ = std::fs::write(path, serde_json::to_string(&rows).unwrap_or_default());
    }
    let hit = |pos: egui::Pos2| out.placed.iter().enumerate()
        .filter(|(_, p)| p.in_component.is_none() && p.rect.intersect(out.body).contains(pos))
        .max_by_key(|(index, p)| (p.depth, *index)).map(|(_, p)| p);
    let hovered = if canvas.inspect && !canvas.stopped { canvas_resp.hover_pos().and_then(hit).map(|p| (p.id, p.rect)) } else { None };
    if canvas.inspect && !canvas.stopped && turn.is_none() && (canvas_resp.clicked() || canvas_resp.secondary_clicked()) {
        if let Some(node) = canvas_resp.interact_pointer_pos().and_then(hit) {
            editor.select_canvas_widget(ui.ctx(), node.id);
        } else {
            editor.selected = None;
        }
    }
    if canvas.inspect && !canvas.stopped && turn.is_none() && canvas_resp.drag_started() {
        if let Some(node) = ui.input(|i| i.pointer.press_origin()).and_then(hit) {
            if node.id != root.id {
                editor.select_canvas_widget(ui.ctx(), node.id);
                egui::DragAndDrop::set_payload(ui.ctx(), DragItem::Move(node.id));
            }
        }
    }
    if let Some(id) = editor.selected {
        canvas_resp.context_menu(|ui| crate::editor::left::widget_menu(ai, editor, ui, id));
    }
    if let Some(app_bar) = out.app_bar {
        let resp = ui.interact(app_bar, ui.id().with("appbar"), Sense::click());
        if resp.clicked() {
            editor.selected = None;
            editor.right = RightTab::Properties;
            if let Some(page) = editor.page().map(|p| p.id) { crate::editor::property::select_page_element(ui.ctx(), page, Some("AppBar")); }
        }
        if crate::editor::property::app_bar::selected(editor, ui.ctx()) {
            let name = editor.page().and_then(|p| p.app_bar.as_ref()).map(|b| crate::editor::property::app_bar::name(b).to_string()).unwrap_or_default();
            crate::editor::property::app_bar::paint_selection(&painter, app_bar, &name);
        }
        if let Some(page) = editor.page().map(|p| p.id) {
            let title = ui.ctx().data(|d| d.get_temp::<Rect>(egui::Id::new(("app_bar_title_rect", page)))).filter(|r| r.is_positive());
            if let Some(title) = title {
                if ui.interact(title, ui.id().with("app_bar_title"), Sense::click()).clicked() {
                    editor.selected = crate::editor::property::app_bar_title::ensure(editor.project.scope(), page);
                    editor.right = RightTab::Properties;
                    crate::editor::property::select_page_element(ui.ctx(), page, None);
                }
                if editor.title_selected() {
                    let name = editor.selected_node().map(|n| n.display_name()).unwrap_or_default();
                    crate::editor::property::app_bar::paint_selection(&painter, title.expand(1.0), &name);
                }
            }
        }
    }

    let drawer = crate::editor::left::page_elements::canvas(canvas, editor, ui, &painter, screen_rect, out.fab, s);
    let mut slots = out.slots.clone();
    if let Some((panel, key)) = drawer {
        if let Some(child) = page.as_ref().and_then(|p| crate::editor::left::page_elements::drawer_child(p, key)) {
            let cx = crate::editor::canvas::screen::SlotCx { project: &editor.project, rt: &rt, painter: painter.with_clip_rect(screen_rect), dark: canvas.dark, s, preview: false, time: editor.time, viewport: dsize, device: &dev };
            slots.extend(crate::editor::canvas::screen::draw_drawer_child(&cx, child, panel));
        }
        crate::editor::left::page_elements::paint_drawer_selection(editor, ui.ctx(), &painter.with_clip_rect(screen_rect), panel, key);
    }
    let slot_hit = |pos: egui::Pos2| slots.iter().enumerate().filter(|(_, p)| p.in_component.is_none() && p.rect.contains(pos)).max_by_key(|(i, p)| (p.depth, *i)).map(|(_, p)| p.id);
    if let Some(area) = slots.iter().filter(|p| p.depth <= 1).map(|p| p.rect).reduce(|a, b| a.union(b)) {
        let resp = ui.interact(area, ui.id().with("page_slots"), Sense::click());
        let at = ui.input(|i| i.pointer.interact_pos());
        if resp.clicked() || resp.secondary_clicked() {
            if let Some(id) = at.and_then(slot_hit) { editor.select_canvas_widget(ui.ctx(), id); crate::editor::property::select_page_element(ui.ctx(), page.as_ref().map(|p| p.id).unwrap_or(0), None); }
        }
        if let Some(r) = resp.hover_pos().and_then(slot_hit).and_then(|id| slots.iter().find(|p| p.id == id)).map(|p| p.rect) {
            painter.rect_stroke(r, CornerRadius::same(2), Stroke::new(1.0, hover_edge), StrokeKind::Outside);
        }
    }
    if let Some(sel) = editor.selected.and_then(|id| slots.iter().find(|p| p.id == id)) {
        let name = editor.selected_node().map(|n| n.display_name()).unwrap_or_default();
        crate::editor::left::page_elements::paint_fab_selection(&painter, sel.rect, &name);
    }

    let outline = |r: Rect, col: Color32, w: f32| painter.rect_stroke(r, CornerRadius::same(2), Stroke::new(w, col), StrokeKind::Outside);
    let body_clip = painter.with_clip_rect(out.body.expand(2.0));
    if let Some(h) = editor.hovered_tree.and_then(|id| out.placed.iter().find(|p| p.id == id)) {
        body_clip.rect_stroke(h.rect, CornerRadius::same(2), Stroke::new(1.0, accent_hi), StrokeKind::Outside);
    }
    editor.hovered_tree = None;
    if let Some((_, r)) = hovered {
        body_clip.rect_stroke(r, CornerRadius::same(2), Stroke::new(1.0, hover_edge), StrokeKind::Outside);
    }
    {
        use crate::core::diagnostics::{DocDiagnostics, Severity};
        let active_owner = match editor.editing { crate::studio::Editing::Page(id) | crate::studio::Editing::Component(id) => id };
        let diags = editor.project.diagnostics();
        let error_nodes: std::collections::HashSet<u64> = diags
            .iter()
            .filter_map(|d| (d.severity == Severity::Error).then_some(d.at).flatten())
            .filter(|(owner, node)| *owner == active_owner && *node != 0)
            .map(|(_, node)| node)
            .collect();
        if !error_nodes.is_empty() {
            let err_col = fullapp_theme::color(ui, Role::BuildEditorError);
            for placed in &out.placed {
                if error_nodes.contains(&placed.id) && placed.rect.width() >= 1.0 && placed.rect.height() >= 1.0 {
                    body_clip.rect_stroke(placed.rect, CornerRadius::same(2), Stroke::new(1.5, err_col), StrokeKind::Outside);
                    let badge = pos2(placed.rect.right() - 2.0, placed.rect.top() + 2.0);
                    body_clip.circle_filled(badge, 6.5, err_col);
                    body_clip.text(badge, Align2::CENTER_CENTER, "!", FontId::new(10.0, crate::render::bold_family()), Color32::WHITE);
                }
            }
        }
    }
    let outlined = editor.selected.map(|id| match editor.root().and_then(|r| r.find(id)) {
        Some(n) if matches!(n.kind, crate::core::model::Kind::RichTextSpan | crate::core::model::Kind::Tab | crate::core::model::Kind::PlaceholderWidget | crate::core::model::Kind::SlidableActionWidget) => editor.root().and_then(|r| r.parent_of(id)).map(|(p, _)| p).unwrap_or(id),
        _ => id,
    });
    if let Some(sel) = outlined.and_then(|id| out.placed.iter().find(|p| p.id == id)) {
        if sel.rect.width() >= 1.0 && sel.rect.height() >= 1.0 { body_clip.rect_stroke(sel.rect, CornerRadius::ZERO, Stroke::new(1.0, teal), StrokeKind::Outside); }
        let node = editor.root().and_then(|r| r.find(editor.selected.unwrap_or(sel.id)));
        if let Some(node) = node {
            let label = node.display_name();
            let g = painter.layout_no_wrap(label, FontId::new(12.0, crate::render::bold_family()), accent_text);
            let tag_h = 17.5;
            let mut tag = Rect::from_min_size(pos2(sel.rect.left() - 1.0, sel.rect.top() - 1.0 - tag_h), vec2(g.size().x + 14.0, tag_h));
            if tag.top() < screen_rect.top() { tag = tag.translate(vec2(0.0, tag_h + 1.0)); }
            let tag_clip = painter.with_clip_rect(screen_rect.intersect(painter.clip_rect()));
            tag_clip.rect_filled(tag, CornerRadius { nw: 3, ne: 3, sw: 0, se: 0 }, teal);
            tag_clip.galley(pos2(tag.left() + 7.0, tag.center().y - g.size().y / 2.0), g, accent_text);
        }
    }
    let _ = outline;
    widget_resize_handles(canvas, editor, ui, &out.placed, out.body, s);
    if canvas.settings.resize_bars { screen_resize_bars(canvas, ui, screen_rect, dsize, s); }

    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("canvas_body"), out.body));
    if let Some(item) = egui::DragAndDrop::payload::<DragItem>(ui.ctx()) {
        let pointer = ui.input(|i| i.pointer.hover_pos());
        if let Some(pos) = pointer {
            let (icon, label) = match &*item {
                DragItem::New(k) => (Some(k.icon()), crate::editor::tone::ff(k.label())),
                DragItem::Component(c) => (Some(crate::render::widget_icons::COMPONENT), editor.project.component(*c).map(|c| c.name.clone()).unwrap_or_default()),
                DragItem::CustomWidget(name) => (Some(crate::render::widget_icons::CUSTOM), name.clone()),
                DragItem::Move(id) => editor.root().and_then(|r| r.find(*id)).map(|n| (Some(n.kind.icon()), n.display_name())).unwrap_or_default(),
                DragItem::PageElement(key) => (crate::render::widget_icons::page_element(key), key.to_string()),
            };
            let fg = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("drag_ghost")));
            let [ghost, ghost_text] = colors(&true, [Role::Accent, Role::AccentText]);
            let job = icon.map(|icon| icon.text(&label, 13.0, ghost_text))
                .unwrap_or_else(|| egui::text::LayoutJob::simple(label, FontId::proportional(13.0), ghost_text, f32::INFINITY));
            let g = fg.layout_job(job);
            let r = Rect::from_min_size(pos + vec2(12.0, 8.0), g.size() + vec2(16.0, 8.0));
            fg.rect_filled(r, CornerRadius::same(6), ghost);
            fg.galley(r.min + vec2(8.0, 4.0), g, ghost_text);

            if out.body.contains(pos) {
                let moving = match &*item { DragItem::Move(id) => root.find(*id), _ => None };
                let under: Vec<&crate::render::Placed> = out.placed.iter().filter(|p| p.rect.contains(pos)
                    && p.in_component.is_none() && !moving.is_some_and(|node| node.find(p.id).is_some())).collect();
                let deepest = under.iter().max_by_key(|p| p.depth).copied();
                let root_now = editor.root().cloned();
                let target = deepest.and_then(|d| {
                    let root = root_now.as_ref()?;
                    let n = root.find(d.id)?;
                    if n.can_take_child() {
                        let idx = n
                            .children
                            .iter()
                            .position(|c| {
                                out.placed.iter().find(|p| p.id == c.id).map(|p| if crate::core::model::lays_out_horizontally(n) || n.kind == Kind::Wrap { pos.x < p.rect.center().x } else { pos.y < p.rect.center().y }).unwrap_or(false)
                            })
                            .unwrap_or(n.children.len());
                        Some((d.id, idx, d.rect))
                    } else {
                        let (parent, i) = root.parent_of(d.id)?;
                        let horizontal = root.find(parent).is_some_and(|n| crate::core::model::lays_out_horizontally(n) || n.kind == Kind::Wrap);
                        let after = if horizontal { pos.x > d.rect.center().x } else { pos.y > d.rect.center().y };
                        let prect = out.placed.iter().find(|p| p.id == parent).map(|p| p.rect).unwrap_or(d.rect);
                        Some((parent, if after { i + 1 } else { i }, prect))
                    }
                });
                let dropped: Option<Node> = match &*item {
                    DragItem::New(k) => Some(Node::new(*k)),
                    DragItem::Component(_) => Some(Node::new(Kind::ComponentRef)),
                    DragItem::CustomWidget(_) => Some(Node::new(Kind::CustomWidget)),
                    DragItem::Move(_) => moving.cloned(),
                    DragItem::PageElement(_) => None,
                };
                let target = match (target, dropped, root_now.as_ref()) {
                    (Some(t), Some(node), Some(root)) => {
                        let takes = |parent: u64| root.find(parent).is_some_and(|p| p.can_take(node.kind)) && !crate::core::model::nests_tab_bar(root, parent, &node);
                        let mut at = Some(t);
                        while let Some((parent, _, _)) = at.filter(|(parent, _, _)| !takes(*parent)) {
                            at = root.parent_of(parent).map(|(up, i)| (up, i + 1, out.placed.iter().find(|p| p.id == up).map(|p| p.rect).unwrap_or(t.2)));
                        }
                        at
                    }
                    (t, _, _) => t,
                };
                if let Some((_, _, r)) = target {
                    body_clip.rect_stroke(r, CornerRadius::same(3), Stroke::new(2.0, drop_edge), StrokeKind::Outside);
                }
                if ui.input(|i| i.pointer.any_released()) {
                    if let (Some(item), Some((parent, idx, _))) = (egui::DragAndDrop::take_payload::<DragItem>(ui.ctx()), target) {
                        match (*item).clone() {
                            DragItem::New(k) => editor.add_kind(k, Some((parent, idx))),
                            DragItem::Component(c) => editor.add_component(c, Some((parent, idx))),
                            DragItem::CustomWidget(name) => crate::editor::code::custom::insert_named_widget(schema, editor, &name, Some((parent, idx))),
                            DragItem::Move(id) => editor.move_node(id, parent, idx),
                            DragItem::PageElement(key) => crate::editor::left::add_page_element(editor, key),
                        }
                    }
                }
            }
        }
    }

    if let Some(frame) = &turn {
        let scale = turn_scale.unwrap_or(s);
        let extent = frame.from_size.length().max(frame.to_size.length()) * scale * 1.5 + 40.0;
        let clip = Rect::from_center_size(center, vec2(extent, extent)).intersect(painter.clip_rect());
        compose_turn(ui.ctx(), &painter, center, frame, clip);
    }

    if canvas.stopped && turn.is_none() {
        painter.rect_filled(screen_rect, CornerRadius::same(if frame_shown { 28 } else { 0 }), bg);
        let pill_r = Rect::from_center_size(pos2(screen_rect.center().x, screen_rect.center().y - 16.0), vec2(146.0, 30.0));
        painter.rect(pill_r, CornerRadius::same(6), panel, Stroke::new(1.0, border), StrokeKind::Inside);
        painter.circle_filled(pos2(pill_r.left() + 16.0, pill_r.center().y), 4.0, color(ui, Role::BuildStudioYellow));
        painter.text(pos2(pill_r.left() + 28.0, pill_r.center().y), Align2::LEFT_CENTER, t!("build-canvas-preview-stopped"), FontId::new(11.5, crate::render::bold_family()), text);
        let restart_r = Rect::from_center_size(pos2(screen_rect.center().x, screen_rect.center().y + 22.0), vec2(124.0, 26.0));
        let restart_resp = ui.interact(restart_r, ui.id().with("canvas_restart_app"), Sense::click());
        painter.rect(restart_r, CornerRadius::same(6), if restart_resp.hovered() { panel2 } else { panel }, Stroke::new(1.0, border), StrokeKind::Inside);
        painter.text(restart_r.center(), Align2::CENTER_CENTER, t!("build-canvas-restart-app"), FontId::proportional(11.5), text);
        if restart_resp.clicked() {
            canvas.stopped = false;
        }
    }

    // Top bar (.pvh, 30px): device selector on left, preview & maximize controls on right
    let pvh = Rect::from_min_size(full.min, vec2(full.width(), header_h));
    painter.rect_filled(pvh, CornerRadius::ZERO, panel);
    painter.hline(pvh.x_range(), pvh.bottom() - 0.5, Stroke::new(1.0, border));

    let lucide = |size: f32| FontId::new(size, egui::FontFamily::Name("lucide-light".into()));
    let hover_bg = color(ui, Role::Hover);
    let mut lx = pvh.left() + 8.0;
    let dim_text = format!("{:.0} × {:.0}", dsize.x, dsize.y);
    let name_g = ui.painter().layout_no_wrap(dev.name.to_string(), FontId::new(11.5, crate::render::bold_family()), text);
    let dim_g = ui.painter().layout_no_wrap(dim_text, FontId::proportional(10.5), muted);
    let dev_w = (22.0 + name_g.size().x + 6.0 + dim_g.size().x + 20.0).min((pvh.width() - 210.0).max(96.0));
    let dev_rect = Rect::from_min_size(pos2(lx, pvh.top() + 3.0), vec2(dev_w, 24.0));
    lx = dev_rect.right() + 4.0;
    let dresp = ui.interact(dev_rect, ui.id().with("devsel"), Sense::click());
    if dresp.hovered() {
        ui.painter().rect_filled(dev_rect, CornerRadius::same(5), hover_bg);
    }
    ui.painter().text(pos2(dev_rect.left() + 11.0, dev_rect.center().y), Align2::CENTER_CENTER, '\u{e163}'.to_string(), lucide(13.0), muted);
    let name_pos = pos2(dev_rect.left() + 21.0, dev_rect.center().y - name_g.size().y / 2.0);
    let name_end = name_pos.x + name_g.size().x;
    ui.painter().galley(name_pos, name_g, text);
    if name_end + 6.0 + dim_g.size().x + 16.0 <= dev_rect.right() {
        ui.painter().galley(pos2(name_end + 6.0, dev_rect.center().y - dim_g.size().y / 2.0), dim_g, muted);
    }
    ui.painter().text(pos2(dev_rect.right() - 9.0, dev_rect.center().y), Align2::CENTER_CENTER, crate::studio::LUCIDE_CHEVRON_DOWN.to_string(), lucide(11.5), muted);
    egui::Popup::menu(&dresp).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| device_menu(canvas, ui));

    let pvh_btn = |ui: &mut Ui, r: Rect, id_key: &str, tip: &str, active: bool| -> egui::Response {
        let resp = ui.interact(r, ui.id().with(("pvh_btn", id_key)), Sense::click());
        if active {
            ui.painter().rect_filled(r, CornerRadius::same(5), panel2);
        } else if resp.hovered() {
            ui.painter().rect_filled(r, CornerRadius::same(5), hover_bg);
        }
        resp.on_hover_text(tip)
    };
    if dev.foldable {
        let fold = Rect::from_min_size(pos2(lx, pvh.top() + 4.0), vec2(22.0, 22.0));
        lx = fold.right() + 2.0;
        let fresp = pvh_btn(ui, fold, "fold", &if canvas.folded { t!("build-canvas-unfold") } else { t!("build-canvas-fold") }, canvas.folded);
        ui.painter().text(fold.center(), Align2::CENTER_CENTER, crate::render::nav_icons::glyph(if canvas.folded { "unfold_more" } else { "unfold_less" }), crate::render::nav_icons::font(14.5), if fresp.hovered() || canvas.folded { text } else { muted });
        if fresp.clicked() { canvas.toggle_fold(editor.time); }
    }
    let rot = Rect::from_min_size(pos2(lx, pvh.top() + 4.0), vec2(22.0, 22.0));
    lx = rot.right() + 2.0;
    let rresp = pvh_btn(ui, rot, "rotate", &t!("build-canvas-rotate"), canvas.landscape);
    ui.painter().text(rot.center(), Align2::CENTER_CENTER, crate::render::nav_icons::glyph("screen_rotation"), crate::render::nav_icons::font(14.0), if rresp.hovered() || canvas.landscape { text } else { muted });
    if rresp.clicked() { canvas.toggle_orientation(editor.time); }

    let dark_r = Rect::from_min_size(pos2(lx, pvh.top() + 4.0), vec2(22.0, 22.0));
    let dark_tip = if canvas.dark { t!("build-canvas-switch-to-light-mode") } else { t!("build-canvas-switch-to-dark-mode") };
    let dark_resp = ui.interact(dark_r, egui::Id::new(("canvas_preview_control", "dark")), Sense::click());
    if canvas.dark {
        ui.painter().rect_filled(dark_r, CornerRadius::same(5), panel2);
    } else if dark_resp.hovered() {
        ui.painter().rect_filled(dark_r, CornerRadius::same(5), hover_bg);
    }
    dark_resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, canvas.dark, &dark_tip));
    ui.painter().text(dark_r.center(), Align2::CENTER_CENTER, (if canvas.dark { '\u{e178}' } else { '\u{e11e}' }).to_string(), lucide(13.0), if dark_resp.hovered() || canvas.dark { text } else { muted });
    if dark_resp.on_hover_text(dark_tip).clicked() { canvas.dark = !canvas.dark; }

    // Right side of .pvh
    let mut rx = pvh.right() - 6.0;
    let focused = ui.ctx().data(|d| d.get_temp::<bool>(egui::Id::new("canvas_focus_active")).unwrap_or(false));
    let max_r = Rect::from_min_size(pos2(rx - 22.0, pvh.top() + 4.0), vec2(22.0, 22.0));
    rx = max_r.left() - 4.0;
    let max_resp = pvh_btn(ui, max_r, "max", &if focused { t!("build-canvas-restore-panels") } else { t!("build-canvas-maximize-preview") }, focused);
    crate::studio::layout::paint_maximize_icon(ui.painter(), max_r.center(), if focused || max_resp.hovered() { text } else { muted });
    if max_resp.clicked() {
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("canvas_toggle_focus"), true));
    }

    ui.painter().vline(rx - 2.0, (pvh.top() + 7.0)..=(pvh.bottom() - 7.0), Stroke::new(1.0, border));
    rx -= 7.0;

    let cs = Rect::from_min_size(pos2(rx - 22.0, pvh.top() + 4.0), vec2(22.0, 22.0));
    rx = cs.left() - 2.0;
    let cresp = ui.interact(cs, egui::Id::new("canvas_settings_button"), Sense::click());
    if cresp.hovered() { ui.painter().rect_filled(cs, CornerRadius::same(5), hover_bg); }
    ui.painter().text(cs.center(), Align2::CENTER_CENTER, LUCIDE_SLIDERS_HORIZONTAL.to_string(), lucide(13.0), if cresp.hovered() { text } else { muted });
    let cresp = cresp.on_hover_text(t!("build-canvas-canvas-settings"));
    egui::Popup::menu(&cresp).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| canvas_settings_menu(ui, &mut canvas.settings, editor.project.scope()));
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("keep_common_properties_collapsed"), canvas.settings.keep_collapsed));

    let stop_r = Rect::from_min_size(pos2(rx - 22.0, pvh.top() + 4.0), vec2(22.0, 22.0));
    rx = stop_r.left() - 2.0;
    let stop_resp = pvh_btn(ui, stop_r, "stop_play", &if canvas.stopped { t!("build-canvas-start-preview") } else { t!("build-canvas-stop-preview") }, false);
    if canvas.stopped {
        crate::studio::layout::paint_play_icon(ui.painter(), stop_r.center(), color(ui, Role::Success));
    } else {
        crate::studio::layout::paint_stop_icon(ui.painter(), stop_r.center(), if stop_resp.hovered() { text } else { muted });
    }
    if stop_resp.clicked() { canvas.stopped = !canvas.stopped; }

    let ref_r = Rect::from_min_size(pos2(rx - 22.0, pvh.top() + 4.0), vec2(22.0, 22.0));
    rx = ref_r.left() - 2.0;
    let ref_resp = pvh_btn(ui, ref_r, "restart", &t!("build-canvas-hot-restart"), false);
    ui.painter().text(ref_r.center(), Align2::CENTER_CENTER, crate::studio::LUCIDE_ROTATE_CW.to_string(), lucide(13.0), if ref_resp.hovered() { text } else { muted });
    if ref_resp.clicked() {
        canvas.stopped = false;
        canvas.scroll = 0.0;
        canvas.view_scroll.clear();
        ui.ctx().request_repaint();
    }

    let zap_r = Rect::from_min_size(pos2(rx - 22.0, pvh.top() + 4.0), vec2(22.0, 22.0));
    let zap_resp = pvh_btn(ui, zap_r, "reload", &t!("build-canvas-hot-reload"), false);
    ui.painter().text(zap_r.center(), Align2::CENTER_CENTER, crate::render::nav_icons::glyph("bolt"), crate::render::nav_icons::font(14.5), if zap_resp.hovered() { text } else { muted });
    if zap_resp.clicked() {
        canvas.stopped = false;
        ui.ctx().request_repaint();
    }

    if let Editing::Component(_) = editor.editing {
        let r = Rect::from_center_size(pos2(full.center().x, pvh.bottom() + 18.0), vec2(220.0, 26.0));
        ui.painter().rect_filled(r, CornerRadius::same(6), color(ui, Role::BuildCanvasComponentChip));
        ui.painter().text(r.center(), Align2::CENTER_CENTER, t!("build-canvas-editing-component", name = editor.editing_name()), FontId::proportional(11.5), text);
    }

    // Bottom floating canvas tools pill (.ctool): Inspect switch | - Fit + | Frame, System UI, Safe Area, Keyboard, Screenshot
    let inspect_label = t!("build-canvas-inspect");
    let insp_g = ui.painter().layout_no_wrap(inspect_label, FontId::proportional(11.0), muted);
    let insp_w = insp_g.size().x + 30.0;
    let zoom_w = 20.0 + 36.0 + 20.0;
    let tools_w = 5.0 * 23.0;
    let bb_w = (10.0 + insp_w + 7.0 + zoom_w + 7.0 + tools_w).min((full.width() - 12.0).max(200.0));
    let bb = Rect::from_center_size(pos2(full.center().x, full.bottom() - 22.0), vec2(bb_w, 30.0));
    ui.painter().rect(bb, CornerRadius::same(7), panel, Stroke::new(1.0, border), StrokeKind::Inside);

    let mut bx = bb.left() + 5.0;
    let insp_r = Rect::from_min_size(pos2(bx, bb.top() + 3.0), vec2(insp_w, 24.0));
    let insp_resp = ui.interact(insp_r, ui.id().with("canvas_inspect_toggle"), Sense::click());
    if insp_resp.hovered() {
        ui.painter().rect_filled(insp_r, CornerRadius::same(5), hover_bg);
    }
    ui.painter().galley(pos2(insp_r.left() + 4.0, insp_r.center().y - insp_g.size().y / 2.0), insp_g, if canvas.inspect { text } else { muted });
    let sw_r = Rect::from_center_size(pos2(insp_r.right() - 12.0, insp_r.center().y), vec2(20.0, 11.0));
    ui.painter().rect_filled(sw_r, CornerRadius::same(6), if canvas.inspect { color(ui, Role::Accent) } else { border });
    let knob_x = if canvas.inspect { sw_r.right() - 5.5 } else { sw_r.left() + 5.5 };
    ui.painter().circle_filled(pos2(knob_x, sw_r.center().y), 4.0, Color32::WHITE);
    if insp_resp.clicked() {
        canvas.inspect = !canvas.inspect;
    }
    bx = insp_r.right() + 1.0;

    let divider = |ui: &mut Ui, bx: &mut f32| {
        let x = *bx + 3.0;
        ui.painter().line_segment([pos2(x, bb.top() + 7.0), pos2(x, bb.bottom() - 7.0)], Stroke::new(1.0, border));
        *bx += 6.0;
    };
    divider(ui, &mut bx);

    let zbtn = |ui: &mut Ui, bx: &mut f32, w: f32, key: &str, label: &str| -> bool {
        let r = Rect::from_min_size(pos2(*bx, bb.top() + 3.0), vec2(w, 24.0));
        *bx += w;
        let resp = ui.interact(r, ui.id().with(("tb", key)), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(r, CornerRadius::same(5), hover_bg);
        }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, label, FontId::proportional(11.0), if resp.hovered() { text } else { muted });
        resp.clicked()
    };
    if zbtn(ui, &mut bx, 20.0, "minus", "−") { canvas.zoom = Some(zoom_step(s, false)); }
    let zl = if canvas.zoom.is_none() { t!("build-canvas-fit") } else { format!("{:.0}%", s * 100.0) };
    if zbtn(ui, &mut bx, 36.0, "fit", &zl) { canvas.zoom = None; }
    if zbtn(ui, &mut bx, 20.0, "plus", "+") { canvas.zoom = Some(zoom_step(s, true)); }

    divider(ui, &mut bx);

    let lucide_pair = |glyph: char| (glyph.to_string(), FontId::new(13.5, egui::FontFamily::Name("lucide-light".into())));
    let bottom_btn = |ui: &mut Ui, bx: &mut f32, key: &str, (glyph, font): (String, FontId), toggle: Option<bool>, tip: &str| -> bool {
        if *bx + 22.0 > bb.right() - 2.0 { return false; }
        let on = toggle == Some(true);
        let r = Rect::from_min_size(pos2(*bx, bb.top() + 4.0), vec2(22.0, 22.0));
        *bx += 23.0;
        let resp = ui.interact(r, egui::Id::new(("canvas_preview_control", key)), Sense::click());
        if on { ui.painter().rect_filled(r, 5, panel2); }
        else if resp.hovered() { ui.painter().rect_filled(r, 5, hover_bg); }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph, font, if on || resp.hovered() { text } else { muted });
        resp.widget_info(|| match toggle {
            Some(on) => egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, tip),
            None => egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tip),
        });
        resp.on_hover_text(tip).clicked()
    };
    if bottom_btn(ui, &mut bx, "frame", lucide_pair('\u{e163}'), Some(frame_shown),
        &if frame_shown { t!("build-canvas-hide-device-frame") } else { t!("build-canvas-show-device-frame") }) {
        canvas.set_frame_shown(component, !frame_shown);
    }
    if bottom_btn(ui, &mut bx, "status", lucide_pair('\u{e435}'), Some(canvas.status_bar),
        &if canvas.status_bar { t!("build-canvas-hide-system-ui") } else { t!("build-canvas-show-system-ui") }) {
        canvas.status_bar = !canvas.status_bar;
    }
    if bottom_btn(ui, &mut bx, "safe_area", lucide_pair('\u{e1cb}'), Some(canvas.safe_area),
        &if canvas.safe_area { t!("build-canvas-disable-safe-area") } else { t!("build-canvas-enable-safe-area") }) {
        canvas.safe_area = !canvas.safe_area;
    }
    if bottom_btn(ui, &mut bx, "keyboard", lucide_pair('\u{e284}'), Some(canvas.keyboard),
        &if canvas.keyboard { t!("build-canvas-hide-keyboard") } else { t!("build-canvas-show-keyboard") }) {
        canvas.keyboard = !canvas.keyboard;
    }
    if bottom_btn(ui, &mut bx, "screenshot", (crate::render::nav_icons::glyph("photo_camera").to_string(), crate::render::nav_icons::font(14.5)), None, &t!("build-canvas-download-screenshot")) {
        if let Some(path) = crate::studio::file_dialog::FileDialog::new().set_file_name(format!("{}.png", editor.editing_name()))
            .add_filter(t!("build-canvas-png-image"), &["png"]).save_file() {
            canvas.capture = Some((path, screen_rect, ui.ctx().pixels_per_point()));
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
    }

    if turn.is_none() && !canvas.stopped {
        let sb = Rect::from_center_size(pos2((screen_rect.right() + 44.0).min(full.right() - 18.0), screen_rect.top() + 14.0), vec2(26.0, 26.0));
        let resp = ui.interact(sb, ui.id().with("sidebtn1"), Sense::click());
        ui.painter().circle(sb.center(), 13.0, panel, Stroke::new(1.0, border));
        ui.painter().text(sb.center(), Align2::CENTER_CENTER, crate::render::nav_icons::glyph("web_asset"), crate::render::nav_icons::font(15.0), muted);
        if resp.on_hover_text(t!("build-canvas-page-settings")).clicked() {
            editor.selected = None;
            editor.right = RightTab::Properties;
        }
        let sb2 = Rect::from_center_size(pos2((screen_rect.right() + 44.0).min(full.right() - 18.0), screen_rect.bottom() - 14.0), vec2(26.0, 26.0));
        let resp2 = ui.interact(sb2, ui.id().with("sidebtn2"), Sense::click());
        ui.painter().circle(sb2.center(), 13.0, panel, Stroke::new(1.0, border));
        ui.painter().text(sb2.center(), Align2::CENTER_CENTER, crate::render::nav_icons::glyph("call_to_action"), crate::render::nav_icons::font(15.0), muted);
        if resp2.on_hover_text(t!("build-canvas-preview")).clicked() {
            preview.start(editor, canvas.dark);
        }
    }
    let _ = pill;
}

pub const DEVICE_TRANSITION_SECONDS: f64 = 0.22;
pub const TURN_TRANSITION_SECONDS: f64 = 0.34;
pub const FOLD_TRANSITION_SECONDS: f64 = 0.3;

#[derive(Clone, Copy, Debug)]
pub struct SizeTransition {
    pub from: egui::Vec2,
    pub start: f64,
}

/// The device pivots a quarter turn around its centre; the page turns with it.
#[derive(Clone, Copy, Debug)]
pub struct TurnTransition {
    pub from_size: egui::Vec2,
    pub to_size: egui::Vec2,
    pub start: f64,
    pub from_landscape: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct FoldTransition {
    /// 0 = one screen shown, 1 = both screens side by side.
    pub from: f32,
    pub start: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct TurnFrame {
    pub progress: f32,
    pub eased: f32,
    pub angle: f32,
    pub from_size: egui::Vec2,
    pub to_size: egui::Vec2,
    pub from_landscape: bool,
}

fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 { 4.0 * t * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(3) / 2.0 }
}

pub struct CanvasView {
    pub device: usize,
    pub custom_device: Option<[f32; 2]>,
    pub landscape: bool,
    pub zoom: Option<f32>,
    pub fit_max: f32,
    pub dark: bool,
    pub frame: bool,
    pub component_frame: bool,
    pub status_bar: bool,
    pub safe_area: bool,
    pub settings: CanvasSettings,
    pub keyboard: bool,
    pub capture: Option<(std::path::PathBuf, Rect, f32)>,
    pub scroll: f32,
    pub view_scroll: std::collections::HashMap<u64, f32>,
    pub transition: Option<SizeTransition>,
    /// Foldables: the device is closed on itself.
    pub folded: bool,
    pub fold_transition: Option<FoldTransition>,
    pub turn_transition: Option<TurnTransition>,
    /// `--canvas-turn`: the turn frozen at this progress for a capture.
    pub turn_preview: Option<f32>,
    /// `--canvas-fold`: the fold frozen at this openness for a capture.
    pub fold_preview: Option<f32>,
    /// Inspect mode switch on the bottom canvas bar.
    pub inspect: bool,
    /// Preview stopped toggle in the top canvas header.
    pub stopped: bool,
}

impl Default for CanvasView {
    fn default() -> Self {
        CanvasView {
            device: 0,
            custom_device: None,
            landscape: false,
            zoom: None,
            fit_max: 1.0,
            dark: false,
            frame: true,
            component_frame: false,
            status_bar: true,
            safe_area: true,
            settings: Default::default(),
            keyboard: false,
            capture: None,
            scroll: 0.0,
            view_scroll: Default::default(),
            transition: None,
            folded: false,
            fold_transition: None,
            turn_transition: None,
            turn_preview: None,
            fold_preview: None,
            inspect: true,
            stopped: false,
        }
    }
}

impl CanvasView {
    pub fn current_device(&self) -> Device {
        match self.custom_device {
            Some([w, h]) => Device {
                name: "Custom", w, h,
                kind: if w < 600.0 { DeviceKind::Phone } else if w < 1100.0 { DeviceKind::Tablet } else { DeviceKind::Desktop },
                island: false,
                foldable: false,
            },
            None => DEVICES[self.device.min(DEVICES.len() - 1)],
        }
    }

    /// The device frame is off by default while a component is edited, like FlutterFlow.
    pub fn frame_shown(&self, component: bool) -> bool {
        if component { self.component_frame } else { self.frame }
    }

    pub fn set_frame_shown(&mut self, component: bool, shown: bool) {
        if component { self.component_frame = shown; } else { self.frame = shown; }
    }

    fn target_size(&self) -> egui::Vec2 {
        self.size_at(self.target_openness())
    }

    fn target_openness(&self) -> f32 {
        if self.current_device().foldable && self.folded { 0.0 } else { 1.0 }
    }

    fn size_at(&self, openness: f32) -> egui::Vec2 {
        let device = self.current_device();
        let size = device_size(&device, self.landscape);
        if !device.foldable { return size; }
        let folded = folded_size(&device, self.landscape);
        if self.landscape && device.kind != DeviceKind::Desktop { vec2(size.x, folded.y + (size.y - folded.y) * openness) } else { vec2(folded.x + (size.x - folded.x) * openness, size.y) }
    }

    /// 0 when a foldable is closed, 1 when it is open; animated.
    pub fn openness_at(&self, time: f64) -> f32 {
        if let Some(progress) = self.fold_preview { return progress.clamp(0.0, 1.0); }
        let target = self.target_openness();
        let Some(transition) = self.fold_transition else { return target };
        let t = ((time - transition.start) / FOLD_TRANSITION_SECONDS).clamp(0.0, 1.0) as f32;
        transition.from + (target - transition.from) * ease_in_out(t)
    }

    pub fn openness(&mut self, time: f64) -> f32 {
        let value = self.openness_at(time);
        if self.fold_preview.is_none() && self.fold_transition.is_some_and(|transition| time - transition.start >= FOLD_TRANSITION_SECONDS) {
            self.fold_transition = None;
        }
        value
    }

    /// The turning device at this instant, or `None` once the quarter turn is over.
    pub fn turn_frame(&mut self, time: f64) -> Option<TurnFrame> {
        let transition = self.turn_transition?;
        if let Some(progress) = self.turn_preview {
            let progress = progress.clamp(0.0, 1.0);
            let eased = ease_in_out(progress);
            return Some(TurnFrame { progress, eased, angle: eased * std::f32::consts::FRAC_PI_2, from_size: transition.from_size, to_size: transition.to_size, from_landscape: transition.from_landscape });
        }
        let t = ((time - transition.start) / TURN_TRANSITION_SECONDS).clamp(0.0, 1.0) as f32;
        if t >= 1.0 {
            self.turn_transition = None;
            return None;
        }
        let eased = ease_in_out(t);
        Some(TurnFrame { progress: t, eased, angle: eased * std::f32::consts::FRAC_PI_2, from_size: transition.from_size, to_size: transition.to_size, from_landscape: transition.from_landscape })
    }

    /// Interpolates the device box between the previous device and the current one, with the fold's openness.
    pub fn display_size(&mut self, time: f64) -> egui::Vec2 {
        let openness = self.openness(time);
        let target = self.size_at(openness);
        let Some(transition) = self.transition else { return target };
        let t = ((time - transition.start) / DEVICE_TRANSITION_SECONDS).clamp(0.0, 1.0) as f32;
        if t >= 1.0 {
            self.transition = None;
            return target;
        }
        let eased = 1.0 - (1.0 - t).powi(3);
        transition.from + (target - transition.from) * eased
    }

    fn begin_transition(&mut self, from: egui::Vec2, time: f64) {
        self.transition = Some(SizeTransition { from, start: time });
    }

    pub fn select_device(&mut self, index: usize, time: f64) {
        let from = self.display_size(time);
        self.device = index.min(DEVICES.len() - 1);
        self.custom_device = None;
        self.zoom = None;
        self.turn_transition = None;
        self.fold_transition = None;
        self.begin_transition(from, time);
    }

    pub fn select_custom_device(&mut self, size: [f32; 2], time: f64) {
        let from = self.display_size(time);
        self.custom_device = Some(size);
        self.zoom = None;
        self.turn_transition = None;
        self.begin_transition(from, time);
    }

    pub fn toggle_orientation(&mut self, time: f64) {
        let from = self.display_size(time);
        let from_landscape = self.landscape;
        self.landscape = !self.landscape;
        self.zoom = None;
        self.transition = None;
        self.fold_transition = None;
        self.turn_transition = Some(TurnTransition { from_size: from, to_size: self.target_size(), start: time, from_landscape });
    }

    pub fn foldable(&self) -> bool {
        self.current_device().foldable
    }

    pub fn toggle_fold(&mut self, time: f64) {
        if !self.foldable() { return; }
        let from = self.openness_at(time);
        self.folded = !self.folded;
        self.zoom = None;
        self.transition = None;
        self.turn_transition = None;
        self.fold_transition = Some(FoldTransition { from, start: time });
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CanvasSettings {
    pub adjust_text: bool,
    pub text_step: usize,
    pub snapping: bool,
    pub snap: [f32; 2],
    pub resize_bars: bool,
    pub canvas_color: Option<Color32>,
    pub show_overflows: bool,
    pub keep_collapsed: bool,
}

impl Default for CanvasSettings {
    fn default() -> Self {
        Self { adjust_text: false, text_step: 3, snapping: false, snap: [SNAP_DEFAULT; 2], resize_bars: false, canvas_color: None, show_overflows: false, keep_collapsed: false }
    }
}

pub const TEXT_STEPS: [(&str, f32); 7] = [("Smallest", 0.8), ("Smaller", 0.85), ("Small", 0.9), ("Default", 1.0), ("Big", 1.15), ("Bigger", 1.3), ("Biggest", 1.5)];
pub const OVERFLOW_BAND_SHARE: f32 = 0.1;
pub const OVERFLOW_STRIPE_END: f32 = 10.0;
pub static OVERFLOW_LABEL_OFFSET: f64 = 8.5;
pub const OVERFLOW_LABEL_SIZE: f32 = 7.5;

pub const SNAP_DEFAULT: f32 = 1.0;

impl CanvasSettings {
    pub fn text_scale(&self) -> f32 {
        if self.adjust_text { TEXT_STEPS[self.text_step.min(TEXT_STEPS.len() - 1)].1 } else { 1.0 }
    }
}

pub(crate) fn device_menu(canvas: &mut CanvasView, ui: &mut egui::Ui) {
    let lucide = |size: f32| FontId::new(size, egui::FontFamily::Name("lucide-light".into()));
    let search_id = egui::Id::new("device-menu-search");
    let recent_id = egui::Id::new("device-menu-recent");
    let mut query = ui.data(|d| d.get_temp::<String>(search_id).unwrap_or_default());
    let current = canvas.current_device().name.to_string();
    let mut recent: Vec<String> = ui.data(|d| d.get_temp(recent_id)).unwrap_or_else(|| vec![current.clone()]);
    let [text, muted, panel2, accent_hi] = colors(ui, [Role::Text, Role::TextMuted, Role::SurfaceRaised, Role::AccentHover]);
    ui.set_width(300.0);
    let field = ui.add_sized([300.0, 32.0], egui::TextEdit::singleline(&mut query).hint_text(t!("build-canvas-search-devices"))
        .vertical_align(egui::Align::Center).margin(egui::Margin { left: 30, right: 8, top: 0, bottom: 0 }));
    ui.painter().text(field.rect.left_center() + vec2(15.0, 0.0), Align2::CENTER_CENTER, '\u{e151}'.to_string(), lucide(13.0), muted);
    let needle = query.trim().to_lowercase();
    let mut chosen: Option<usize> = None;
    let mut forget: Option<String> = None;
    let item = |ui: &mut egui::Ui, group: &str, name: &str, detail: &str, selected: bool, removable: bool, chosen: &mut Option<usize>, forget: &mut Option<String>| {
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::click());
        if response.hovered() || selected { ui.painter().rect_filled(rect, 6, panel2); }
        let glyph = match group { "Foldables" => '\u{e05f}', "Tablets" => '\u{e17e}', "Desktop" => '\u{e11d}', _ => '\u{e163}' };
        ui.painter().text(rect.left_center() + vec2(14.0, 0.0), Align2::CENTER_CENTER, glyph.to_string(), lucide(14.0), text);
        ui.painter().text(rect.left_center() + vec2(30.0, -8.0), Align2::LEFT_CENTER, name, FontId::new(13.0, crate::render::bold_family()), text);
        ui.painter().text(rect.left_center() + vec2(30.0, 9.0), Align2::LEFT_CENTER, detail, FontId::proportional(12.0), muted);
        if selected { ui.painter().text(rect.right_center() - vec2(if removable { 40.0 } else { 16.0 }, 0.0), Align2::CENTER_CENTER, '\u{e06c}'.to_string(), lucide(13.0), accent_hi); }
        let mut removed = false;
        if removable {
            let x = Rect::from_center_size(rect.right_center() - vec2(16.0, 0.0), vec2(18.0, 18.0));
            ui.painter().text(x.center(), Align2::CENTER_CENTER, crate::studio::LUCIDE_X.to_string(), lucide(11.0), muted);
            if ui.interact(x, ui.id().with(("forget-device", name)), Sense::click()).clicked() { *forget = Some(name.to_string()); removed = true; }
        }
        if response.clicked() && !removed { *chosen = crate::editor::canvas::screen::device_index(name); }
    };
    let detail = |name: &str| -> (String, String) {
        for (group, list) in crate::editor::canvas::screen::DEVICE_MENU {
            if let Some((_, year, w, h)) = list.iter().find(|(n, ..)| *n == name) {
                return (group.to_string(), if *year == 0 { format!("{w} × {h}") } else { format!("{year} · {w} × {h}") });
            }
        }
        ("Phones".into(), String::new())
    };
    egui::ScrollArea::vertical().id_salt("device-menu-list").max_height(440.0).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        if needle.is_empty() && !recent.is_empty() {
            ui.add_space(8.0);
            ui.label(RichText::new(t!("build-canvas-frequently-used")).size(12.0).color(muted));
            ui.add_space(4.0);
            for name in recent.clone() {
                let (group, line) = detail(&name);
                ui.push_id(("recent", &name), |ui| item(ui, &group, &name, &line, name == current, true, &mut chosen, &mut forget));
            }
        }
        for (group, list) in crate::editor::canvas::screen::DEVICE_MENU {
            let shown: Vec<_> = list.iter().filter(|(n, ..)| needle.is_empty() || n.to_lowercase().contains(&needle)).collect();
            if shown.is_empty() { continue; }
            ui.add_space(10.0);
            ui.label(RichText::new(crate::editor::tone::ff(group)).size(12.0).color(muted));
            ui.add_space(4.0);
            for (name, year, w, h) in shown {
                let line = if *year == 0 { format!("{w} × {h}") } else { format!("{year} · {w} × {h}") };
                ui.push_id((group, name), |ui| item(ui, group, name, &line, *name == current, false, &mut chosen, &mut forget));
            }
        }
    });
    if let Some(name) = forget { recent.retain(|n| *n != name); }
    ui.add_space(8.0);
    let size_id = egui::Id::new("device-menu-custom-size");
    let dev = canvas.current_device();
    let mut size: [f32; 2] = ui.data(|d| d.get_temp(size_id)).unwrap_or([dev.w, dev.h]);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(RichText::new(t!("build-canvas-custom-size-px")).size(12.0).color(text));
        ui.add_sized([62.0, 28.0], egui::DragValue::new(&mut size[0]).range(200.0..=4000.0).max_decimals(0));
        ui.label(RichText::new("×").color(muted));
        ui.add_sized([62.0, 28.0], egui::DragValue::new(&mut size[1]).range(200.0..=4000.0).max_decimals(0));
        if fullapp_ui::control::filled_button(ui, None, &t!("apply")).clicked() {
            canvas.select_custom_device(size, ui.input(|i| i.time));
            ui.close();
        }
    });
    ui.data_mut(|d| d.insert_temp(size_id, size));
    if let Some(index) = chosen {
        canvas.select_device(index, ui.input(|i| i.time));
        let name = crate::editor::canvas::screen::DEVICES[index].name.to_string();
        recent.retain(|n| *n != name);
        recent.insert(0, name);
        recent.truncate(4);
        ui.data_mut(|d| d.remove::<[f32; 2]>(size_id));
        ui.close();
    }
    ui.data_mut(|d| { d.insert_temp(search_id, query); d.insert_temp(recent_id, recent); });
}

fn canvas_settings_menu(ui: &mut Ui, cs: &mut CanvasSettings, project: &mut crate::core::model::Project) {
    ui.set_min_width(300.0);
    let [text, muted] = colors(ui, [Role::Text, Role::TextMuted]);
    let header = |ui: &mut Ui, title: String| {
        ui.add_space(6.0);
        ui.label(RichText::new(title).size(12.0).color(muted).strong());
    };
    let toggle = |ui: &mut Ui, value: &mut bool, label: String, help: String| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(label).size(13.0).color(text)).on_hover_text(&help);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { crate::editor::property::toggle(ui, value).on_hover_text(&help); });
        });
    };
    header(ui, t!("build-canvas-canvas-header"));
    toggle(ui, &mut cs.snapping, crate::editor::tone::ff("Enable Snapping"), t!("build-canvas-enable-snapping-help"));
    if cs.snapping {
        for (label, slot) in [(t!("build-canvas-snap-width"), 0usize), (t!("build-canvas-snap-height"), 1)] {
            ui.horizontal(|ui| {
                ui.label(RichText::new(label).size(13.0).color(text));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_sized([130.0, 28.0], egui::DragValue::new(&mut cs.snap[slot]).range(0.1..=500.0).speed(0.5).min_decimals(1));
                });
            });
        }
    }
    toggle(ui, &mut cs.resize_bars, crate::editor::tone::ff("Show Resize Bars"), t!("build-canvas-show-resize-bars-help"));
    ui.horizontal(|ui| {
        ui.label(RichText::new(crate::editor::tone::ff("Set Canvas Color")).size(13.0).color(text)).on_hover_text(t!("build-canvas-set-canvas-color-help"));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let mut colour = cs.canvas_color.unwrap_or(color(ui, Role::BgWindow));
            if ui.color_edit_button_srgba(&mut colour).changed() { cs.canvas_color = Some(colour); }
        });
    });
    ui.separator();
    header(ui, t!("build-canvas-preview-header"));
    toggle(ui, &mut cs.show_overflows, crate::editor::tone::ff("Show Overflows"), t!("build-canvas-show-overflows-help"));
    toggle(ui, &mut cs.adjust_text, crate::editor::tone::ff("Adjust Text Sizing"), t!("build-canvas-adjust-text-sizing-help"));
    if cs.adjust_text {
        ui.horizontal(|ui| {
            ui.label(RichText::new(t!("build-canvas-scale", step = crate::editor::tone::ff(TEXT_STEPS[cs.text_step.min(6)].0))).size(12.5).color(text));
            ui.spacing_mut().slider_width = 116.0;
            ui.add(egui::Slider::new(&mut cs.text_step, 0..=TEXT_STEPS.len() - 1).show_value(false));
        });
    }
    let languages: Vec<String> = crate::core::project_setting::lang::LIST.rows(project).into_iter().filter_map(|r| r.first().cloned()).collect();
    let primary = crate::core::project_setting::lang::DEFAULT.get(project);
    let display = crate::core::project_setting::lang::PREVIEW.or(project, &primary);
    let name = |code: &str| crate::localization::languages::CATALOG.iter().find(|(c, _)| *c == code).map(|(_, n)| n.to_string()).unwrap_or_else(|| code.to_string());
    ui.horizontal(|ui| {
        ui.label(RichText::new(crate::editor::tone::ff("Display Language")).size(13.0).color(text)).on_hover_text(t!("build-canvas-display-language-help"));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            egui::ComboBox::from_id_salt("canvas-display-language").width(110.0).selected_text(name(&display)).show_ui(ui, |ui| {
                for code in &languages {
                    if ui.selectable_label(*code == display, name(code)).clicked() { crate::core::project_setting::lang::PREVIEW.set(project, code.clone()); }
                }
            });
        });
    });
    ui.separator();
    header(ui, t!("build-canvas-properties-panel-header"));
    toggle(ui, &mut cs.keep_collapsed, crate::editor::tone::ff("Keep Common Properties Collapsed"), t!("build-canvas-keep-collapsed-help"));
}

fn widget_resize_handles(canvas: &mut CanvasView, editor: &mut Editor, ui: &mut Ui, placed: &[crate::render::Placed], body: Rect, s: f32) {
    let Some(id) = editor.selected else { return };
    let Some(sel) = placed.iter().find(|p| p.id == id) else { return };
    let Some(root) = editor.root() else { return };
    if root.id == id { return; }
    let Some(node) = root.find(id) else { return };
    if matches!(node.kind, Kind::Divider | Kind::VerticalDivider | Kind::TextField | Kind::PageView | Kind::Expandable | Kind::FlippableCard | Kind::SwipeableStack
        | Kind::StaticMap | Kind::GoogleMap | Kind::ShaderFill | Kind::MediaDisplay | Kind::ProgressBar
        | Kind::CountController) { return; }
    let fixed = match node.kind {
        Kind::IconButton => [true, false],
        Kind::CircleImage => [false, false],
        _ => [node.props.width_mode == SizeMode::Fixed, node.props.height_mode == SizeMode::Fixed],
    };
    let parent_rect = root.parent_of(id).and_then(|(pid, _)| placed.iter().find(|p| p.id == pid)).map(|p| p.rect);
    let centred = [parent_rect.is_some_and(|r| (r.center().x - sel.rect.center().x).abs() < 1.0), parent_rect.is_some_and(|r| (r.center().y - sel.rect.center().y).abs() < 1.0)];
    let rect = sel.rect;
    let (snapping, snap) = (canvas.settings.snapping, canvas.settings.snap);
    for axis in 0..2 {
        if !fixed[axis] { continue; }
        let (center, size) = if axis == 0 { (rect.right_center(), vec2(8.0, 24.0)) } else { (rect.center_bottom(), vec2(24.0, 8.0)) };
        let handle = Rect::from_center_size(center, size);
        if !body.contains(center) { continue; }
        let response = ui.interact(handle.expand(4.0).intersect(body.expand(2.0)), egui::Id::new(("widget-resize-handle", id, axis)), Sense::drag());
        let response = response.on_hover_cursor(if axis == 0 { egui::CursorIcon::ResizeHorizontal } else { egui::CursorIcon::ResizeVertical });
        ui.painter().with_clip_rect(body.expand(2.0)).rect(handle, CornerRadius::same(4), color(ui, Role::BuildCanvasHandleFill), Stroke::new(1.0, color(ui, Role::BuildCanvasHandleEdge)), StrokeKind::Inside);
        let start_id = egui::Id::new(("widget-resize-start", id, axis));
        let Some(mut node_part) = editor.selected_node_mut() else { return };
        let node = &mut *node_part;
        let value = if axis == 0 { &mut node.props.width } else { &mut node.props.height };
        if response.drag_started() { ui.data_mut(|d| d.insert_temp(start_id, (*value, 0.0f32))); }
        if response.dragged() {
            let (start, pulled) = ui.data(|d| d.get_temp::<(f32, f32)>(start_id)).unwrap_or((*value, 0.0));
            let pulled = pulled + response.drag_delta()[axis] / s.max(0.01);
            ui.data_mut(|d| d.insert_temp(start_id, (start, pulled)));
            let mut next = (start + pulled * if centred[axis] { 2.0 } else { 1.0 }).max(0.0);
            if snapping && snap[axis] > 0.0 { next = (next / snap[axis]).round() * snap[axis]; }
            *value = (next * 10.0).round() / 10.0;
        }
    }
}

fn screen_resize_bars(canvas: &mut CanvasView, ui: &mut Ui, screen: Rect, dsize: egui::Vec2, s: f32) {
    let [grip, accent_hi] = colors(ui, [Role::BuildCanvasGrip, Role::AccentHover]);
    let bars = [
        (0usize, Rect::from_center_size(screen.right_center() + vec2(9.0, 0.0), vec2(4.0, 20.0)), egui::CursorIcon::ResizeHorizontal),
        (1, Rect::from_center_size(screen.center_bottom() + vec2(0.0, 9.0), vec2(20.0, 4.0)), egui::CursorIcon::ResizeVertical),
        (2, Rect::from_center_size(screen.right_bottom() + vec2(6.0, 6.0), vec2(12.0, 12.0)), egui::CursorIcon::ResizeNwSe),
    ];
    for (which, rect, cursor) in bars {
        let response = ui.interact(rect.expand(5.0), egui::Id::new(("screen-resize-bar", which)), Sense::drag()).on_hover_cursor(cursor);
        let colour = if response.hovered() || response.dragged() { accent_hi } else { grip };
        if which == 2 {
            for k in [0.0, 4.0] {
                ui.painter().line_segment([rect.right_top() + vec2(-k, 2.0 + k), rect.left_bottom() + vec2(2.0 + k, -k)], Stroke::new(1.5, colour));
            }
        } else {
            ui.painter().rect_filled(rect, CornerRadius::same(2), colour);
        }
        let start_id = egui::Id::new(("screen-resize-start", which));
        if response.drag_started() {
            ui.data_mut(|d| d.insert_temp(start_id, (dsize, egui::Vec2::ZERO)));
            canvas.zoom = Some(s);
        }
        if response.dragged() {
            let (start, pulled) = ui.data(|d| d.get_temp::<(egui::Vec2, egui::Vec2)>(start_id)).unwrap_or((dsize, egui::Vec2::ZERO));
            let pulled = pulled + response.drag_delta() / s.max(0.01);
            ui.data_mut(|d| d.insert_temp(start_id, (start, pulled)));
            let w = if which != 1 { (start.x + 2.0 * pulled.x).round().max(200.0) } else { start.x };
            let h = if which != 0 { (start.y + 2.0 * pulled.y).round().max(200.0) } else { start.y };
            canvas.transition = None;
            canvas.custom_device = Some(if canvas.landscape { [h, w] } else { [w, h] });
        }
    }
}

fn mouse_cursor(name: &str) -> Option<egui::CursorIcon> {
    use egui::CursorIcon as C;
    Some(match name {
        "Basic" => C::Default, "Click" => C::PointingHand, "Text" => C::Text, "Forbidden" => C::NotAllowed,
        "Grab" => C::Grab, "Grabbing" => C::Grabbing, "Move" => C::Move, "Help" => C::Help, "Wait" => C::Wait,
        "Precise" => C::Crosshair, "None" => C::None, _ => return None,
    })
}

pub fn preview(canvas: &mut CanvasView, preview: &mut PreviewState, dart_preview: &mut DartPreview, editor: &mut Editor, ui: &mut Ui) {
    crate::editor::tone::region(ui, |ui| preview_with_header(canvas, preview, dart_preview, editor, ui, true))
}

pub fn preview_body(canvas: &mut CanvasView, preview: &mut PreviewState, dart_preview: &mut DartPreview, editor: &mut Editor, ui: &mut Ui) {
    crate::editor::tone::region(ui, |ui| preview_with_header(canvas, preview, dart_preview, editor, ui, false))
}

/// The compiled web app, painted inside the same device frame as the model preview.
pub fn preview_web(canvas: &mut CanvasView, preview: &mut PreviewState, web: &mut crate::run::web_screen::WebScreen, ui: &mut Ui) {
    crate::editor::tone::region(ui, |ui| {
        let full = ui.max_rect();
        ui.painter().rect_filled(full, CornerRadius::ZERO, color(ui, Role::BuildCanvasPreviewBg));
        let area = Rect::from_min_max(full.min, pos2(full.right(), full.bottom() - 52.0));
        let dev = canvas.current_device();
        let dsize = device_size(&dev, canvas.landscape);
        let s = (fit_scale(area, dsize).min(1.2) * preview.zoom).clamp(0.1, 3.0);
        let painter = ui.painter().clone();
        let screen_rect = if canvas.frame { draw_frame_on(&painter, &*ui, area.center(), dsize * s, &dev, s) } else { Rect::from_center_size(area.center(), dsize * s) };
        web.tick(ui.ctx());
        if let Some(texture) = web.texture() {
            painter.image(texture.id(), screen_rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        } else {
            let center = screen_rect.center();
            if let Some(error) = web.error() {
                painter.text(center, Align2::CENTER_CENTER, error, FontId::proportional(12.0), color(ui, Role::BuildStudioYellow));
            } else {
                egui::Spinner::new().size(26.0).color(color(ui, Role::Accent)).paint_at(ui, Rect::from_center_size(center - vec2(0.0, 18.0), vec2(26.0, 26.0)));
                painter.text(center + vec2(0.0, 18.0), Align2::CENTER_CENTER, t!("build-marketplace-live-loading-the-compiled-app"), FontId::proportional(12.0), color(ui, Role::TextMuted));
            }
        }
        if screen_rect.is_positive() {
            web.interact(ui, screen_rect);
        }
    });
}

pub(crate) fn preview_quick_toggles(canvas: &mut CanvasView, ui: &mut Ui, full: Rect) {
    let buttons = 6.0;
    let bb = Rect::from_center_size(pos2(full.center().x, full.bottom() - 28.0), vec2(buttons * 32.0 + 3.0 * 9.0 + 14.0, 34.0));
    pill(ui, bb);
    let mut bx = bb.left() + 8.0;
    let lucide = |glyph: char| (glyph.to_string(), FontId::new(17.0, egui::FontFamily::Name("lucide-light".into())));
    let btn = |ui: &mut Ui, bx: &mut f32, key: &str, (glyph, font): (String, FontId), on: bool, tip: &str| -> bool {
        let r = Rect::from_min_size(pos2(*bx, bb.top() + 3.0), vec2(30.0, 28.0));
        *bx += 32.0;
        let resp = ui.interact(r, ui.id().with(("preview_quick", key)), Sense::click());
        if on { ui.painter().rect_filled(r, 6, color(ui, Role::SurfaceRaised)); }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph, font, color(ui, if on { Role::BuildCanvasIconHover } else { Role::TextMuted }));
        resp.on_hover_text(tip).clicked()
    };
    let divider = |ui: &mut Ui, bx: &mut f32| {
        let x = *bx + 3.0;
        ui.painter().line_segment([pos2(x, bb.top() + 9.0), pos2(x, bb.bottom() - 9.0)], Stroke::new(1.0, color(ui, Role::Line)));
        *bx += 9.0;
    };
    if btn(ui, &mut bx, "frame", lucide('\u{e163}'), canvas.frame, &if canvas.frame { t!("build-canvas-hide-device-frame") } else { t!("build-canvas-show-device-frame") }) {
        canvas.frame = !canvas.frame;
    }
    if btn(ui, &mut bx, "status", lucide('\u{e435}'), canvas.status_bar, &if canvas.status_bar { t!("build-canvas-hide-system-ui") } else { t!("build-canvas-show-system-ui") }) {
        canvas.status_bar = !canvas.status_bar;
    }
    if btn(ui, &mut bx, "safe_area", lucide('\u{e1cb}'), canvas.safe_area, &if canvas.safe_area { t!("build-canvas-disable-safe-area") } else { t!("build-canvas-enable-safe-area") }) {
        canvas.safe_area = !canvas.safe_area;
    }
    divider(ui, &mut bx);
    if btn(ui, &mut bx, "keyboard", lucide('\u{e284}'), canvas.keyboard, &if canvas.keyboard { t!("build-canvas-hide-keyboard") } else { t!("build-canvas-show-keyboard") }) {
        canvas.keyboard = !canvas.keyboard;
    }
    divider(ui, &mut bx);
    if btn(ui, &mut bx, "dark", lucide(if canvas.dark { '\u{e178}' } else { '\u{e11e}' }), canvas.dark, &if canvas.dark { t!("build-canvas-switch-to-light-mode") } else { t!("build-canvas-switch-to-dark-mode") }) {
        canvas.dark = !canvas.dark;
    }
}

fn preview_with_header(canvas: &mut CanvasView, preview: &mut PreviewState, dart_preview: &mut DartPreview, editor: &mut Editor, ui: &mut Ui, header: bool) {
    let full = ui.max_rect();
    let [bg, text_color, muted, panel2, border, icon_on] = colors(ui, [Role::BgWindow, Role::Text, Role::TextMuted, Role::SurfaceRaised, Role::Line, Role::BuildCanvasIconHover]);
    ui.painter().rect_filled(full, CornerRadius::ZERO, color(ui, Role::BuildCanvasPreviewBg));
    let area = Rect::from_min_max(
        pos2(full.left(), if header { if preview.screenshot_mode { full.top() + 8.0 } else { full.top() + 110.0 } } else { full.top() }),
        pos2(full.right(), full.bottom() - 52.0),
    );
    let dev = canvas.current_device();
    let dsize = device_size(&dev, canvas.landscape);
    let s = (fit_scale(area, dsize).min(1.2) * preview.zoom).clamp(0.1, 3.0);

    if header && !preview.screenshot_mode {
        let bar = Rect::from_min_size(full.min, vec2(full.width(), 98.0));
        ui.painter().rect_filled(bar, 0.0, bg);
        let icon = |ui: &mut Ui, r: Rect, glyph: char, tip: &str, active: bool| -> bool {
            let resp = ui.interact(r, ui.id().with(("preview-chrome", tip)), Sense::click());
            if active || resp.hovered() { ui.painter().rect_filled(r, 6, panel2); }
            ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), crate::render::nav_icons::font(17.0), if active { icon_on } else { muted });
            resp.on_hover_text(tip).clicked()
        };
        let row1 = Rect::from_min_size(full.min, vec2(full.width(), 52.0));
        let back = Rect::from_center_size(pos2(full.left() + 30.0, row1.center().y), vec2(28.0, 28.0));
        ui.painter().text(back.center(), Align2::CENTER_CENTER, crate::render::nav_icons::glyph("arrow_back").to_string(), crate::render::nav_icons::font(17.0), muted);
        if ui.interact(back, ui.id().with("preview-back"), Sense::click()).on_hover_text(t!("build-canvas-back-to-the-builder")).clicked() {
            preview.running = None;
            preview.kind = crate::editor::preview::PreviewKind::Preview;
            return;
        }
        let x = full.left() + 56.0;
        let mut cx = x;
        let text = |ui: &Ui, at: f32, s: String, color: Color32, size: f32| {
            ui.painter().text(pos2(at, row1.center().y), Align2::LEFT_CENTER, &s, FontId::proportional(size), color);
        };
        text(ui, cx, editor.project.name.clone(), text_color, 13.0);
        cx += 12.0 + editor.project.name.len() as f32 * 7.0;
        text(ui, cx, "›".into(), muted, 14.0);
        cx += 18.0;
        ui.painter().text(pos2(cx + 6.0, row1.center().y), Align2::CENTER_CENTER, crate::render::nav_icons::glyph("visibility").to_string(), crate::render::nav_icons::font(15.0), muted);
        text(ui, cx + 18.0, t!("build-canvas-preview"), text_color, 13.0);
        let dr = Rect::from_center_size(pos2(full.center().x, row1.center().y), vec2(196.0, 32.0));
        ui.painter().rect(dr, CornerRadius::same(16), panel2, Stroke::new(1.0, border), egui::StrokeKind::Inside);
        ui.painter().text(dr.left_center() + vec2(14.0, 0.0), Align2::LEFT_CENTER,
            crate::render::nav_icons::glyph("phone_iphone").to_string(), crate::render::nav_icons::font(15.0), text_color);
        ui.painter().text(dr.left_center() + vec2(34.0, 0.0), Align2::LEFT_CENTER, dev.name, FontId::proportional(12.5), text_color);
        ui.painter().text(dr.right_center() - vec2(13.0, 0.0), Align2::RIGHT_CENTER, "⏷", FontId::proportional(11.0), muted);
        let dr = ui.interact(dr, ui.id().with("preview-device"), Sense::click());
        egui::Popup::menu(&dr).show(|ui| device_menu(canvas, ui));
        let bezel = Rect::from_center_size(pos2(dr.rect.right() + 24.0, row1.center().y), vec2(28.0, 28.0));
        if icon(ui, bezel, crate::render::nav_icons::glyph("stay_current_portrait"), &if canvas.frame { t!("build-canvas-hide-device-frame") } else { t!("build-canvas-show-device-frame") }, canvas.frame) {
            canvas.frame = !canvas.frame;
        }
        let share = Rect::from_min_size(pos2(full.right() - 100.0, row1.center().y - 15.0), vec2(86.0, 30.0));
        ui.painter().rect(share, CornerRadius::same(8), panel2, Stroke::new(1.0, border), egui::StrokeKind::Inside);
        ui.painter().text(share.center(), Align2::CENTER_CENTER, t!("build-canvas-share"), FontId::proportional(12.5), text_color);
        let share = ui.interact(share, ui.id().with("preview-share"), Sense::click());
        egui::Popup::menu(&share).show(|ui| {
            ui.set_min_width(280.0);
            let [text, muted, accent_hi] = colors(ui, [Role::Text, Role::TextMuted, Role::AccentHover]);
            ui.label(RichText::new(t!("build-canvas-share-preview")).strong().color(text));
            ui.label(RichText::new(t!("build-canvas-preview-links-are-local")).size(11.5).color(muted));
            if let Some(link) = dart_preview.share_link() {
                ui.label(RichText::new(&link).size(11.5).color(accent_hi));
                if ui.button(t!("build-canvas-copy-link")).clicked() { ui.ctx().copy_text(link); ui.close(); }
            }
        });
        let row2 = Rect::from_min_size(pos2(full.left(), full.top() + 52.0), vec2(full.width(), 42.0));
        let issues = editor.issues();
        let errors = issues.iter().filter(|(s, _, _)| *s == 2).count();
        let warnings = issues.iter().filter(|(s, _, _)| *s == 1).count();
        let known = Rect::from_min_size(pos2(full.left() + 56.0, row2.center().y - 15.0), vec2(190.0, 30.0));
        ui.painter().rect(known, CornerRadius::same(15), panel2, Stroke::new(1.0, border), egui::StrokeKind::Inside);
        ui.painter().text(known.left_center() + vec2(13.0, 0.0), Align2::LEFT_CENTER, crate::render::nav_icons::glyph("info_outline").to_string(), crate::render::nav_icons::font(14.0), muted);
        ui.painter().text(known.left_center() + vec2(32.0, 0.0), Align2::LEFT_CENTER, t!("build-canvas-known-issues"), FontId::proportional(12.0), text_color);
        ui.painter().text(known.right_center() - vec2(16.0, 0.0), Align2::RIGHT_CENTER, format!("{}  {}   {}", warnings, errors, "›"), FontId::proportional(11.5), muted);
        let known = ui.interact(known, ui.id().with("preview-known"), Sense::click());
        egui::Popup::menu(&known).show(|ui| {
            ui.set_min_width(340.0);
            let [green, red, yellow, muted] = colors(ui, [Role::BuildEditorGreen, Role::BuildEditorRed, Role::BuildEditorYellow, Role::TextMuted]);
            if issues.is_empty() { ui.label(RichText::new(t!("build-canvas-no-issues-in-this-project")).color(green).size(12.0)); }
            for (severity, message, _) in issues.iter().take(20) {
                let color = match severity { 2 => red, 1 => yellow, _ => muted };
                ui.label(RichText::new(message).size(11.5).color(color));
            }
        });
        let mut rx = full.right() - 16.0;
        let settings = Rect::from_center_size(pos2(rx - 14.0, row2.center().y), vec2(28.0, 28.0));
        let settings = ui.interact(settings, ui.id().with("preview-settings"), Sense::click());
        let settings_rect = settings.rect;
        if settings.hovered() { ui.painter().rect_filled(settings.rect, 6, panel2); }
        ui.painter().text(settings.rect.center(), Align2::CENTER_CENTER, crate::render::nav_icons::glyph("settings").to_string(), crate::render::nav_icons::font(17.0), muted);
        egui::Popup::menu(&settings.on_hover_text(t!("build-canvas-preview-settings"))).show(|ui| {
            ui.set_min_width(240.0);
            ui.checkbox(&mut canvas.frame, t!("build-canvas-device-frame"));
            ui.checkbox(&mut canvas.status_bar, t!("build-canvas-system-ui"));
            ui.checkbox(&mut canvas.safe_area, t!("build-canvas-safe-area"));
            ui.checkbox(&mut canvas.keyboard, t!("build-canvas-keyboard"));
            ui.checkbox(&mut canvas.dark, t!("build-canvas-dark-mode"));
            if ui.button(t!("build-canvas-restart-preview")).clicked() { preview.start(editor, canvas.dark); ui.close(); }
        });
        rx = settings_rect.left() - 10.0;
        let fullscreen = Rect::from_center_size(pos2(rx - 14.0, row2.center().y), vec2(28.0, 28.0));
        if icon(ui, fullscreen, crate::render::nav_icons::glyph("fullscreen"), &t!("build-canvas-full-screen"), preview.fullscreen) {
            preview.fullscreen = !preview.fullscreen;
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Fullscreen(preview.fullscreen));
        }
        rx = fullscreen.left() - 10.0;
        let zoom_in = Rect::from_center_size(pos2(rx - 12.0, row2.center().y), vec2(26.0, 26.0));
        if icon(ui, zoom_in, crate::render::nav_icons::glyph("add"), &t!("build-canvas-zoom-in"), false) { preview.zoom = (preview.zoom + 0.25).min(2.0); }
        rx = zoom_in.left() - 2.0;
        let fit = Rect::from_center_size(pos2(rx - 20.0, row2.center().y), vec2(38.0, 26.0));
        ui.painter().text(fit.center(), Align2::CENTER_CENTER, t!("build-canvas-fit"), FontId::proportional(12.0), text_color);
        if ui.interact(fit, ui.id().with("preview-fit"), Sense::click()).clicked() { preview.zoom = 1.0; }
        rx = fit.left() - 2.0;
        let zoom_out = Rect::from_center_size(pos2(rx - 12.0, row2.center().y), vec2(26.0, 26.0));
        if icon(ui, zoom_out, crate::render::nav_icons::glyph("remove"), &t!("build-canvas-zoom-out"), false) { preview.zoom = (preview.zoom - 0.25).max(0.25); }
        rx = zoom_out.left() - 14.0;
        let shot = Rect::from_min_size(pos2(rx - 136.0, row2.center().y - 14.0), vec2(136.0, 28.0));
        ui.painter().text(shot.left_center() + vec2(12.0, 0.0), Align2::LEFT_CENTER, "▣", FontId::proportional(13.0), muted);
        ui.painter().text(shot.left_center() + vec2(28.0, 0.0), Align2::LEFT_CENTER, t!("build-canvas-screenshot-mode"), FontId::proportional(12.0), text_color);
        if ui.interact(shot, ui.id().with("preview-screenshot-mode"), Sense::click()).clicked() {
            preview.screenshot_mode = true;
        }
        let rail = [
            ("file_download", "build-canvas-rail-save-the-preview"), ("view_list", "build-canvas-pages"), ("visibility", "build-canvas-preview"),
            ("edit", "build-canvas-rail-inspect"), ("build", "build-canvas-rail-tools"), ("layers", "build-canvas-rail-widgets"), ("style", "build-canvas-rail-theme"),
            ("bug_report", "build-canvas-rail-debug"), ("check_circle", "build-canvas-rail-tests"), ("sync", "build-canvas-rail-refresh"),
            ("auto_fix_high", "build-canvas-rail-designer"), ("description", "build-canvas-rail-logs"), ("grid_view", "build-canvas-rail-layout"),
        ];
        for (i, (glyph, tip)) in rail.iter().enumerate() {
            let r = Rect::from_center_size(pos2(full.left() + 22.0, full.top() + 120.0 + 34.0 * i as f32), vec2(28.0, 28.0));
            let _ = icon(ui, r, crate::render::nav_icons::glyph(glyph), &fullapp_i18n::tr(&crate::LOCALE, tip), false);
        }
    } else if header && preview.screenshot_mode {
        let done = Rect::from_min_size(pos2(full.left() + 16.0, full.top() + 16.0), vec2(150.0, 30.0));
        ui.painter().rect(done, CornerRadius::same(8), panel2, Stroke::new(1.0, border), egui::StrokeKind::Inside);
        ui.painter().text(done.center(), Align2::CENTER_CENTER, t!("build-canvas-exit-screenshot-mode"), FontId::proportional(12.0), text_color);
        if ui.interact(done, ui.id().with("preview-exit-shot"), Sense::click()).clicked() { preview.screenshot_mode = false; }
    }

    if header && !preview.screenshot_mode {
        preview_quick_toggles(canvas, ui, full);
    }

    let center = area.center();
    let painter = ui.painter().clone();
    let screen_rect = if canvas.frame { draw_frame_on(&painter, &*ui, center, dsize * s, &dev, s) }
        else { Rect::from_center_size(center, dsize * s) };

    let Some(mut pv) = preview.running.take() else { return };
    pv.rt.text_scale = Some(canvas.settings.text_scale());
    pv.rt.live_inputs = true;
    let page_id = *pv.stack.last().unwrap_or(&editor.project.initial_page);
    let Some(page) = editor.project.page(page_id).cloned() else {
        preview.running = None;
        preview.kind = crate::editor::preview::PreviewKind::Preview;
        return;
    };
    let args = ScreenArgs {
        chrome: None,
        project: &editor.project,
        root: &page.root,
        page: Some(&page),
        rt: &pv.rt,
        dark: pv.dark,
        preview: true,
        viewport: dsize,
        time: editor.time,
        anim_t0: pv.t0,
        s,
        scroll: 0.0,
        can_go_back: pv.stack.len() > 1,
        device: &dev,
    };
    let (tkind, tms) = pv.transition.clone();
    let tt = if tms > 0.0 { (((editor.time - pv.t0) * 1000.0) as f32 / tms).clamp(0.0, 1.0) } else { 1.0 };
    let ease = 1.0 - (1.0 - tt).powi(3);
    let mut screen_painter = painter.with_clip_rect(screen_rect);
    let mut shown = screen_rect;
    if tt < 1.0 {
        let (w, h) = (screen_rect.width(), screen_rect.height());
        match tkind.as_str() {
            "Right to Left" => shown = shown.translate(vec2(w * (1.0 - ease), 0.0)),
            "Left to Right" => shown = shown.translate(vec2(-w * (1.0 - ease), 0.0)),
            "Top to Bottom" => shown = shown.translate(vec2(0.0, -h * (1.0 - ease))),
            "Bottom to Top" => shown = shown.translate(vec2(0.0, h * (1.0 - ease))),
            "Scale" => shown = Rect::from_center_size(screen_rect.center(), screen_rect.size() * (0.6 + 0.4 * ease)),
            "None" => {}
            _ => screen_painter.multiply_opacity(ease),
        }
        ui.ctx().request_repaint();
    }
    if let Some(from) = pv.from.filter(|_| tt < 1.0 && tkind != "None").and_then(|id| editor.project.page(id)).cloned() {
        let under = ScreenArgs { root: &from.root, page: Some(&from), anim_t0: pv.t0 - 10.0, can_go_back: pv.stack.len() > 2, ..args };
        crate::render::layout::paint::unrecorded(|| draw_screen(&painter.with_clip_rect(screen_rect), screen_rect, &under));
    }
    let out = draw_screen(&screen_painter, shown, &args);
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("canvas_placed"), out.placed.clone()));
    let (delta, pointer) = ui.input(|i| (i.smooth_scroll_delta, i.pointer.hover_pos()));
    let wheel = delta.y;
    let mut wheel_used = false;
    if delta != egui::Vec2::ZERO {
        if let Some(area) = pointer.and_then(|at| out.placed.iter().filter(|p| p.scroll_extent > 0.0 && p.rect.contains(at)).max_by_key(|p| p.depth)) {
            let d = if area.scroll_horizontal && delta.x != 0.0 { delta.x } else { delta.y };
            let state = pv.rt.vals.entry(area.id).or_default();
            let current = state.scroll_fraction.take().map(|f| f * area.scroll_extent).unwrap_or(state.scroll);
            state.scroll = (current - d / s.max(0.01)).clamp(0.0, area.scroll_extent);
            wheel_used = true;
            ui.ctx().request_repaint();
        }
    }
    let _ = wheel_used;
    {
        let get = |k: &str| crate::core::project_setting::theme::scrollbar(k).or(&editor.project, "");
        let num = |k: &str, d: f32| get(k).trim().parse::<f32>().ok().filter(|v| v.is_finite()).unwrap_or(d);
        let always = get("always") == "true";
        let thumb = editor.project.theme.colors.iter().find(|c| c.name == get("thumb")).map(|c| crate::render::c32(if pv.dark { c.dark } else { c.light }))
            .unwrap_or(if pv.dark { content::SCROLLBAR_ON_DARK } else { content::SCROLLBAR_ON_LIGHT });
        let (thick, radius, min_len, main_m, cross_m) = (num("thickness", 4.0) * s, num("radius", 8.0) * s, num("min_thumb", 18.0) * s, num("main_margin", 0.0) * s, num("cross_margin", 2.0) * s);
        let moving = wheel != 0.0;
        let mut bars: Vec<(Rect, f32, f32)> = Vec::new();
        for area in out.placed.iter().filter(|p| p.scroll_extent > 0.0 && !p.scroll_horizontal) {
            let state = pv.rt.vals.get(&area.id);
            let offset = state.and_then(|v| v.scroll_fraction).unwrap_or_else(|| state.map(|v| v.scroll).unwrap_or(0.0) / area.scroll_extent.max(1.0));
            let visible = area.rect.height() / (area.rect.height() + area.scroll_extent * s).max(1.0);
            bars.push((area.rect, offset.clamp(0.0, 1.0), visible));
        }
        if always || moving {
            for (rect, at, visible) in bars {
                let track = rect.height() - 2.0 * main_m;
                let len = (track * visible).max(min_len).min(track);
                let top = rect.top() + main_m + (track - len) * at;
                let bar = Rect::from_min_size(pos2(rect.right() - cross_m - thick, top), vec2(thick, len));
                screen_painter.rect_filled(bar, CornerRadius::same(radius.min(255.0) as u8), thumb);
            }
        }
    }
    if let Some((list, index, alignment)) = pv.scroll_to_item.take() {
        let template = crate::studio::find_node(&editor.project, list).and_then(|n| n.children.first()).map(|t| t.id);
        let area = out.placed.iter().find(|p| p.id == list && p.scroll_extent > 0.0);
        let row = |id: u64| out.rows.iter().filter(move |r| r.id == id && r.role == "outer");
        if let (Some(area), Some(template), Some(view)) = (area, template, row(list).next()) {
            if let Some(item) = row(template).nth(index) {
                let horizontal = area.scroll_horizontal;
                let (at, start, extent) = if horizontal { (item.rect[0], view.rect[0], view.rect[2]) } else { (item.rect[1], view.rect[1], view.rect[3]) };
                let state = pv.rt.vals.entry(list).or_default();
                let now = state.scroll_fraction.take().map(|f| f * area.scroll_extent).unwrap_or(state.scroll);
                state.scroll = ((now as f64 + at - start - alignment as f64 * extent) as f32).clamp(0.0, area.scroll_extent);
                ui.ctx().request_repaint();
            }
        }
    }
    let chip_layout: Vec<(u64, Vec<Rect>)> = out.placed.iter().filter(|p| p.kind == Kind::ChoiceChips).map(|p| (p.id, p.parts.clone())).collect();

    let mut to_run: Vec<Action> = vec![];
    let pointer = ui.input(|i| i.pointer.interact_pos());
    let reorder_lists: Vec<(u64, Vec<Rect>, Vec<Rect>)> = out
        .placed
        .iter()
        .filter(|p| p.kind == Kind::ListView)
        .filter_map(|p| {
            let n = crate::studio::find_node(&editor.project, p.id)?;
            let lv = n.props.list_view();
            if !lv.reorderable {
                return None;
            }
            let template = n.children.first()?.id;
            let items: Vec<Rect> = out.placed.iter().filter(|q| q.id == template && p.rect.contains(q.rect.center())).map(|q| q.rect).collect();
            let zones = items
                .iter()
                .map(|item| match lv.drag_handle {
                    DragHandle::EntireItem => *item,
                    DragHandle::Default => *item,
                    DragHandle::Custom => Rect::from_min_max(pos2(item.right() - crate::widget::list_view::CUSTOM_HANDLE_ZONE * s, item.top()), item.max),
                })
                .collect();
            Some((p.id, items, zones))
        })
        .collect();
    let mut order: Vec<&crate::render::Placed> = out.placed.iter().collect();
    order.sort_by_key(|p| p.depth);
    for pl in order {
        let Some(node) = crate::studio::find_node(&editor.project, pl.id) else { continue };
        let r = pl.rect.intersect(out.body);
        if !r.is_positive() {
            continue;
        }
        let k = node.kind;
        let input = matches!(
            k,
            Kind::TextField
                | Kind::Checkbox
                | Kind::CheckboxListTile
                | Kind::Switch
                | Kind::SwitchListTile
                | Kind::Slider
                | Kind::DropDown
                | Kind::RadioButton
                | Kind::ChoiceChips
                | Kind::RatingBar
                | Kind::CountController
                | Kind::PinCode
                | Kind::TabBar
                | Kind::PageView
                | Kind::Expandable
                | Kind::ToggleIcon
                | Kind::Timer
                | Kind::Carousel
                | Kind::SwipeableStack
                | Kind::FlippableCard
                | Kind::SlidableListTile
                | Kind::CheckboxGroup
                | Kind::Signature
                | Kind::LanguageSelector
                | Kind::PlacePicker
                | Kind::VideoPlayer
                | Kind::AudioPlayer
                | Kind::YoutubePlayer
                | Kind::MuxBroadcast
                | Kind::Calendar
                | Kind::PaginatedDataTable
                | Kind::PdfViewer
                | Kind::GoogleMap
                | Kind::ChatPage
                | Kind::GenUIChat
        );
        if k == Kind::MouseRegion && ui.input(|i| i.pointer.hover_pos()).is_some_and(|q| r.contains(q)) {
            if let Some(icon) = mouse_cursor(&crate::editor::property::widget_specs::text(&node.props, k, "cursor")) { ui.ctx().set_cursor_icon(icon); }
        }
        if k == Kind::Tooltip {
            let (tap, long, at) = ui.input(|i| (i.pointer.primary_clicked(), i.pointer.secondary_clicked(), i.pointer.interact_pos()));
            let trigger = node.props.form().tooltip_trigger.as_str();
            if at.is_some_and(|q| r.contains(q)) && ((trigger == "Tap" && tap) || (trigger == "Long Press" && long)) {
                let ms = crate::editor::property::widget_specs::opt(&node.props, k, "show").unwrap_or(1500.0);
                pv.tooltip = Some((pl.id, editor.time + ms as f64 / 1000.0));
            }
        }
        if !input && node.flows.is_empty() {
            continue;
        }
        let key = (pl.id, pl.in_component);
        if k == Kind::TextField {
            let v = pv.rt.vals.entry(pl.id).or_default();
            let inner = pl.parts.first().copied().unwrap_or(pl.rect);
            let style = editor.project.theme.style(node.props.style());
            let size = if node.props.font_size() > 0.0 { node.props.font_size() } else if node.props.style().is_empty() { 16.0 } else { style.size };
            let te = egui::TextEdit::singleline(&mut v.text)
                .password(node.props.obscure())
                .frame(false)
                .margin(egui::Margin::ZERO)
                .font(FontId::proportional(size * s))
                .text_color(crate::render::c32(editor.project.theme.color("Primary Text", pv.dark)))
                .vertical_align(egui::Align::Center);
            let resp = ui.put(inner, te);
            pv.rt.constants.insert(format!("focus.{}", pl.id), resp.has_focus().to_string());
            for flow in &node.flows {
                if (flow.trigger == Trigger::OnFocusChange && (resp.gained_focus() || resp.lost_focus())) ||
                    (flow.trigger == Trigger::OnSubmit && resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
                    to_run.extend(flow.actions.clone());
                }
            }
            if resp.changed() {
                pv.rt.constants.remove(&format!("error.{}", pl.id));
                for f in node.flows.iter().filter(|f| f.trigger == Trigger::OnChanged) {
                    to_run.extend(f.actions.clone());
                }
            }
            continue;
        }
        if matches!(k, Kind::ChatPage | Kind::GenUIChat) {
            let Some(input) = pl.parts.first().copied() else { continue };
            let v = pv.rt.vals.entry(pl.id).or_default();
            let te = egui::TextEdit::singleline(&mut v.draft)
                .hint_text(RichText::new(node.props.hint()).color(Color32::TRANSPARENT))
                .frame(false)
                .font(FontId::proportional(14.0 * s))
                .text_color(crate::render::c32(editor.project.theme.color("Primary Text", pv.dark)))
                .vertical_align(egui::Align::Center);
            let resp = ui.put(input, te);
            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !v.draft.trim().is_empty() {
                v.text = std::mem::take(&mut v.draft);
            }
            continue;
        }
        let resp = ui.interact(r, ui.id().with(("pv", key)), Sense::click_and_drag());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let mut changed = false;
        let mut pane_tap = false;
        let p = &node.props;
        let local = pointer.map(|q| q - pl.rect.min).unwrap_or_default();
        let v = pv.rt.vals.entry(pl.id).or_default();
        match k {
            Kind::Checkbox | Kind::CheckboxListTile | Kind::Switch | Kind::SwitchListTile | Kind::ToggleIcon => {
                if resp.clicked() {
                    v.on = Some(!v.on.unwrap_or(p.checked()));
                    changed = true;
                }
            }
            Kind::Timer => {
                if resp.clicked() {
                    if v.num.is_none() {
                        v.num = Some(p.value());
                    }
                    v.on = Some(!v.on.unwrap_or(false));
                }
            }
            Kind::Slider => {
                if resp.dragged() || resp.clicked() {
                    let (l, right) = crate::widget::ui::slider::track(pl.parts.first().copied().unwrap_or(pl.rect), s);
                    let t = ((pointer.map_or(l, |q| q.x) - l) / (right - l).max(1.0)).clamp(0.0, 1.0);
                    v.num = Some(p.min() + (p.max() - p.min()) * t);
                    changed = true;
                }
            }
            Kind::DropDown | Kind::LanguageSelector => {
                if resp.clicked() {
                    pv.menu = if pv.menu == Some(pl.id) { None } else { Some(pl.id) };
                    pv.menu_search.clear();
                }
            }
            Kind::RadioButton => {
                if resp.clicked() {
                    let i = pointer.and_then(|q| pl.parts.iter().position(|r| r.contains(q))).unwrap_or(usize::MAX);
                    if i < p.options().len() {
                        v.sel = Some(i);
                        changed = true;
                    }
                }
            }
            Kind::ChoiceChips => {
                if resp.clicked() {
                    if let (Some(q), Some((_, rects))) = (pointer, chip_layout.iter().find(|c| c.0 == pl.id)) {
                        if let Some(i) = rects.iter().position(|r| r.contains(q)) {
                            v.sel = Some(i);
                            changed = true;
                        }
                    }
                }
            }
            Kind::RatingBar => {
                if resp.clicked() {
                    let cells = crate::widget::ui::rating_bar::cells(node, pl.parts.first().copied().unwrap_or(pl.rect));
                    if let Some(i) = pointer.and_then(|q| cells.iter().position(|r| r.contains(q))) {
                        v.num = Some(((i + 1) as f32).clamp(0.0, p.max()));
                        changed = true;
                    }
                }
            }
            Kind::CountController => {
                if resp.clicked() {
                    let cur = v.num.unwrap_or(p.value());
                    let step = if p.step() > 0.0 { p.step() } else { 1.0 };
                    let on = |i: usize| pointer.is_some_and(|q| pl.parts.get(i).is_some_and(|r| r.contains(q)));
                    let next = if on(0) {
                        Some(cur - step)
                    } else if on(1) {
                        Some(cur + step)
                    } else {
                        None
                    };
                    if let Some(n) = next {
                        if !p.limit() || (n >= p.min() && n <= p.max()) {
                            v.num = Some(n);
                            changed = true;
                        }
                    }
                }
            }
            Kind::PinCode => {
                if resp.clicked() {
                    pv.focus_pin = Some(pl.id);
                }
            }
            Kind::TabBar => {
                let (tab_nodes, _) = crate::core::model::tab_bar_parts(node);
                let tabs: Vec<Rect> = tab_nodes.iter().map(|tab| out.placed.iter().find(|q| q.id == tab.id).map_or(Rect::NOTHING, |q| q.rect)).collect();
                if let Some(i) = resp.interact_pointer_pos().filter(|_| resp.clicked()).and_then(|at| tabs.iter().position(|r| r.contains(at))) {
                    v.sel = Some(i);
                }
            }
            Kind::PageView => {
                if resp.clicked() {
                    let n = node.children.len().max(1);
                    v.sel = Some((v.sel.unwrap_or(0) + 1) % n);
                }
            }
            Kind::Expandable => {
                if resp.clicked() {
                    use crate::editor::property::widget_specs as ws;
                    let open = v.on.unwrap_or_else(|| ws::on(p, k, "initial"));
                    let header = pl.parts.first().copied().unwrap_or(Rect::from_min_size(pl.rect.min, vec2(pl.rect.width(), 48.0 * s)));
                    let toggle = if pointer.is_some_and(|q| header.contains(q)) { ws::on(p, k, "tap_header") } else if open { ws::on(p, k, "tap_collapse") } else { ws::on(p, k, "tap_expand") };
                    if toggle {
                        v.on = Some(!open);
                        changed = true;
                    }
                }
            }
            Kind::SwipeableStack => {
                use crate::editor::property::widget_specs as ws;
                let n = node.children.len().max(1);
                let direction = ws::text(p, k, "direction");
                let looping = ws::on(p, k, "loop");
                let ended = !looping && v.sel.unwrap_or(0) >= n;
                if resp.dragged() && !ended {
                    let d = resp.drag_delta() / s;
                    let (x, y) = crate::widget::swipeable_stack::allowed_drag(&direction, v.num.unwrap_or(0.0) + d.x, v.drag_y + d.y);
                    v.num = Some(x);
                    v.drag_y = y;
                }
                if resp.drag_stopped() {
                    let width = (pl.rect.width() - 2.0 * crate::widget::swipeable_stack::PAD_X * s) / s;
                    let threshold = ws::opt(p, k, "threshold").map(|t| (t * 100.0).round() / 100.0).unwrap_or(crate::widget::swipeable_stack::THRESHOLD);
                    if !ended && vec2(v.num.unwrap_or(0.0), v.drag_y).length() > width * threshold {
                        v.sel = Some(v.sel.unwrap_or(0) + 1);
                        changed = true;
                    }
                    v.num = Some(0.0);
                    v.drag_y = 0.0;
                } else if resp.clicked() && !ended {
                    v.sel = Some(v.sel.unwrap_or(0) + 1);
                    changed = true;
                }
                if looping { v.sel = v.sel.map(|i| i % n); }
            }
            Kind::Carousel => {
                if resp.clicked() {
                    let n = node.children.len().max(1);
                    v.sel = Some((v.sel.unwrap_or(0) + 1) % n);
                    changed = true;
                }
            }
            Kind::SlidableListTile => {
                let actions: Vec<&Node> = node.children.iter().filter(|c| c.kind == Kind::SlidableActionWidget).collect();
                let pane_w = (pl.rect.width() * 0.25 * actions.len() as f32).min(pl.rect.width());
                let open = v.on.unwrap_or(false);
                if resp.dragged() && !actions.is_empty() {
                    v.num = Some(v.num.unwrap_or(0.0) + resp.drag_delta().x / s);
                }
                if resp.drag_stopped() {
                    let offset = (if open { pane_w } else { 0.0 }) - v.num.unwrap_or(0.0) * s;
                    v.on = Some(offset > pane_w * crate::widget::slidable_list_tile::OPEN_THRESHOLD);
                    v.num = Some(0.0);
                } else if resp.clicked() {
                    let left = pl.rect.right() - pane_w;
                    if let (true, Some(q)) = (open && !actions.is_empty(), pointer) {
                        let hit = pl.parts.iter().position(|r| r.contains(q))
                            .or_else(|| (q.x >= left).then(|| (((q.x - left) / (pane_w / actions.len() as f32)) as usize).min(actions.len() - 1)));
                        if let Some(index) = hit.filter(|i| *i < actions.len()) {
                            for f in actions[index].flows.iter().filter(|f| f.trigger == Trigger::OnTap) {
                                to_run.extend(f.actions.clone());
                            }
                            pane_tap = true;
                        }
                    }
                    v.on = Some(!open);
                    changed = true;
                }
            }
            Kind::FlippableCard => {
                if resp.clicked() && crate::editor::property::widget_specs::on(p, k, "flip_tap") {
                    v.on = Some(!v.on.unwrap_or(false));
                    v.num = Some(editor.time as f32);
                    changed = true;
                }
            }
            Kind::VideoPlayer | Kind::AudioPlayer | Kind::YoutubePlayer | Kind::MuxBroadcast => {
                if resp.clicked() {
                    let auto = k == Kind::VideoPlayer && crate::editor::property::widget_specs::on(p, k, "autoplay");
                    v.on = Some(!v.on.unwrap_or(auto));
                    changed = true;
                }
            }
            Kind::CheckboxGroup => {
                if resp.clicked() {
                    let i = pointer.and_then(|q| pl.parts.iter().position(|r| r.contains(q))).unwrap_or(usize::MAX);
                    if i < p.options().len() {
                        if let Some(pos) = v.multi.iter().position(|x| *x == i) {
                            v.multi.remove(pos);
                        } else {
                            v.multi.push(i);
                        }
                        changed = true;
                    }
                }
            }
            Kind::Signature => {
                let pad = pl.parts.first().copied().unwrap_or(pl.rect);
                let norm = |q: egui::Pos2| (((q.x - pad.left()) / pad.width()).clamp(0.0, 1.0), ((q.y - pad.top()) / pad.height()).clamp(0.0, 1.0));
                if resp.double_clicked() {
                    v.points.clear();
                } else if resp.drag_started() {
                    v.points.push(vec![]);
                }
                if resp.dragged() {
                    if let Some(q) = pointer {
                        if v.points.is_empty() {
                            v.points.push(vec![]);
                        }
                        v.points.last_mut().unwrap().push(norm(q));
                    }
                }
                if resp.drag_stopped() {
                    changed = true;
                }
            }
            Kind::PlacePicker => {
                if resp.clicked() {
                    v.text = "Location picked".into();
                    changed = true;
                }
            }
            Kind::Calendar => {
                if resp.clicked() {
                    let days: Vec<(u32, Rect)> = out.hits.iter().filter(|h| h.0 == pl.id && h.1 >= 1).map(|h| (h.1 as u32, h.2)).collect();
                    if let Some(q) = pointer {
                        if let Some((d, _)) = days.iter().find(|(_, r)| r.contains(q)) {
                            let range = crate::editor::property::widget_specs::text(p, k, "selection") == "Date Range";
                            match (range, v.sel, v.num) {
                                (true, Some(start), None) if *d as usize > start => v.num = Some(*d as f32),
                                _ => { v.sel = Some(*d as usize); v.num = None; }
                            }
                            changed = true;
                        }
                    }
                }
            }
            Kind::PaginatedDataTable => {
                if let (true, Some(q)) = (resp.clicked(), pointer) {
                    if let Some(h) = out.hits.iter().find(|h| h.0 == pl.id && h.2.contains(q)) {
                        v.sel = Some(h.1.max(0) as usize);
                    }
                }
            }
            Kind::PdfViewer => {
                if resp.clicked() {
                    let pages = 3;
                    v.sel = Some((v.sel.unwrap_or(0) + 1) % pages);
                }
            }
            Kind::GoogleMap => {
                if resp.clicked() {
                    let z = v.num.unwrap_or(p.value());
                    v.num = Some(if local.y < pl.rect.height() / 2.0 { (z + 1.0).min(20.0) } else { (z - 1.0).max(3.0) });
                }
            }
            _ => {}
        }
        if changed {
            for f in node.flows.iter().filter(|f| f.trigger == Trigger::OnChanged || f.trigger == Trigger::OnSelected ||
                (f.trigger == Trigger::OnToggledOn && v.on.unwrap_or(p.checked())) || (f.trigger == Trigger::OnToggledOff && !v.on.unwrap_or(p.checked())) ||
                (f.trigger == Trigger::OnPageSwipe && k == Kind::PageView) || (f.trigger == Trigger::OnToggle && k == Kind::ToggleIcon)) {
                to_run.extend(f.actions.clone());
            }
        }
        for f in &node.flows {
            let fire = match f.trigger {
                Trigger::OnTap => resp.clicked() && !pane_tap,
                Trigger::OnDoubleTap => resp.double_clicked(),
                Trigger::OnLongPress => resp.secondary_clicked() || resp.long_touched(),
                _ => false,
            };
            if fire {
                to_run.extend(f.actions.clone());
            }
        }
    }

    let hover = ui.input(|i| i.pointer.hover_pos());
    for (list, items, zones) in &reorder_lists {
        for (index, zone) in zones.iter().enumerate() {
            if !zone.is_positive() {
                continue;
            }
            let resp = ui.interact(zone.intersect(out.body), ui.id().with(("pv-reorder", *list, index)), Sense::drag());
            if resp.hovered() || resp.dragged() {
                ui.ctx().set_cursor_icon(if resp.dragged() { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
            }
            if resp.drag_started() {
                pv.reorder = Some((*list, index, hover.map(|q| q.y).unwrap_or(zone.center().y)));
            }
            let Some((dragging, from, start_y)) = pv.reorder.filter(|r| r.0 == *list && r.1 == index) else { continue };
            let y = hover.map(|q| q.y).unwrap_or(start_y);
            let moved = items[from].translate(vec2(0.0, y - start_y));
            let to = items.iter().enumerate().filter(|(i, r)| *i != from && r.center().y < moved.center().y).count();
            if resp.dragged() {
                let item = crate::studio::find_node(&editor.project, dragging).and_then(|n| {
                    crate::editor::property::inspector::expand_dynamic(n, &editor.project, &pv.rt).and_then(|e| e.children.get(from).cloned()).or_else(|| n.children.first().cloned())
                });
                if let Some(item) = item {
                    let mut r = Renderer::new(&editor.project, &pv.rt, screen_painter.clone(), pv.dark, s, true, editor.time);
                    r.draw(&item, moved, 0);
                }
                let others: Vec<&Rect> = items.iter().enumerate().filter(|(i, _)| *i != from).map(|(_, r)| r).collect();
                let line_y = others.get(to).map(|r| r.top()).or(others.last().map(|r| r.bottom())).unwrap_or(moved.top());
                let colour = crate::render::c32(editor.project.theme.color("Primary", pv.dark));
                screen_painter.line_segment([pos2(moved.left(), line_y), pos2(moved.right(), line_y)], Stroke::new(2.0, colour));
                ui.ctx().request_repaint();
            }
            if resp.drag_stopped() {
                pv.reorder = None;
                if to != from {
                    let new_index = if to > from { to + 1 } else { to };
                    pv.rt.page_state.insert("reorderableOldIndex".into(), from.to_string());
                    pv.rt.page_state.insert("reorderableNewIndex".into(), new_index.to_string());
                    if let Some(n) = crate::studio::find_node(&editor.project, *list) {
                        for f in n.flows.iter().filter(|f| f.trigger == Trigger::OnReorder) {
                            to_run.extend(f.actions.clone());
                        }
                    }
                }
            }
        }
    }

    if let Some(pid) = pv.focus_pin {
        let len = crate::studio::find_node(&editor.project, pid).map(|n| n.props.columns() as usize).unwrap_or(4);
        let events = ui.input(|i| i.events.clone());
        let v = pv.rt.vals.entry(pid).or_default();
        let previous = v.text.clone();
        for e in events {
            match e {
                egui::Event::Text(t) => {
                    for c in t.chars().filter(|c| c.is_ascii_alphanumeric()) {
                        if v.text.chars().count() < len {
                            v.text.push(c);
                        }
                    }
                }
                egui::Event::Key { key: egui::Key::Backspace, pressed: true, .. } => {
                    v.text.pop();
                }
                _ => {}
            }
        }
        if previous != v.text {
            if let Some(node)=crate::studio::find_node(&editor.project,pid) {
                for flow in &node.flows {if flow.trigger==Trigger::OnChanged || (flow.trigger==Trigger::OnCompleted && v.text.chars().count()==len) {to_run.extend(flow.actions.clone());}}
            }
        }
    }

    if let Some(id) = pv.menu {
        match out.placed.iter().find(|q| q.id == id).map(|q| q.rect).zip(crate::studio::find_node(&editor.project, id).cloned()) {
            None => pv.menu = None,
            Some((anchor, node)) => {
                use crate::editor::property::widget_specs as ws;
                let (p, k) = (&node.props, node.kind);
                let dd = k == Kind::DropDown;
                let renderer = Renderer::new(&editor.project, &pv.rt, painter.clone(), pv.dark, s, true, editor.time);
                let fill = if dd { renderer.sc(p, k, "fill") } else { renderer.sc(p, k, "background") };
                let text_col = if dd {
                    if *p.color() == ColorRef::None { renderer.tc("Primary Text") } else { renderer.color(p.color()) }
                } else {
                    match ws::color(p, k, "items") { ColorRef::None => renderer.tc("Primary Text"), c => renderer.color(&c) }
                };
                let (accent, line) = (renderer.tc("Primary"), renderer.tc("Alternate"));
                drop(renderer);
                let elevation = if dd { ws::num(p, k, "elevation") } else { 8.0 };
                let search = dd && ws::on(p, k, "search");
                let multi = dd && ws::on(p, k, "multi");
                let item_h = 48.0 * s;
                let search_h = if search { 52.0 * s } else { 0.0 };
                let query = pv.menu_search.to_lowercase();
                let options: Vec<String> = if k == Kind::LanguageSelector {
                    crate::localization::codes(&editor.project).iter().map(|c| crate::widget::language_selector::language_name(c)).collect()
                } else {
                    let labels: Vec<String> = p.spec.get("option_labels").filter(|v| *v == "true").and_then(|_| p.spec.get("option_label_list"))
                        .map(|l| l.split('\n').map(str::to_string).collect()).unwrap_or_default();
                    p.options().iter().enumerate().map(|(i, o)| crate::localization::preview_text(&editor.project, labels.get(i).filter(|l| !l.is_empty()).unwrap_or(o))).collect()
                };
                let items: Vec<(usize, String)> = options.iter().enumerate().filter(|(_, o)| query.is_empty() || o.to_lowercase().contains(&query)).map(|(i, o)| (i, o.clone())).collect();
                let offset = if dd { vec2(ws::opt(p, k, "offset_x").unwrap_or(0.0), ws::opt(p, k, "offset_y").unwrap_or(0.0)) * s } else { egui::Vec2::ZERO };
                let natural = search_h + item_h * items.len().max(1) as f32 + 16.0 * s;
                let max_h = if dd { ws::opt(p, k, "max_h").map(|h| h * s).unwrap_or(f32::INFINITY) } else { f32::INFINITY };
                let room = (screen_rect.bottom() - anchor.bottom() - offset.y - 12.0 * s).max(item_h + search_h);
                let menu = Rect::from_min_size(anchor.left_bottom() + vec2(0.0, 4.0 * s) + offset, vec2(anchor.width(), natural.min(max_h).min(room).max(item_h * 0.5)));
                let clip = painter.with_clip_rect(screen_rect);
                if elevation > 0.0 {
                    let shadow = egui::epaint::Shadow { offset: [0, (elevation * s).round().min(40.0) as i8], blur: (elevation * 3.0 * s).min(60.0) as u8, spread: 0, color: if pv.dark { content::POPUP_SHADOW_ON_DARK } else { content::POPUP_SHADOW } };
                    clip.add(shadow.as_shape(menu, CornerRadius::same((8.0 * s) as u8)));
                }
                clip.rect_filled(menu, CornerRadius::same((8.0 * s) as u8), fill);
                let list = clip.with_clip_rect(menu.intersect(screen_rect));
                let resp = ui.interact(menu, ui.id().with(("pv-menu", id)), Sense::click());
                if search {
                    let field = Rect::from_min_size(menu.min + vec2(8.0 * s, 8.0 * s), vec2(menu.width() - 16.0 * s, 36.0 * s));
                    list.rect_stroke(field, CornerRadius::same((8.0 * s) as u8), Stroke::new(1.0 * s, line), StrokeKind::Inside);
                    let te = egui::TextEdit::singleline(&mut pv.menu_search)
                        .hint_text(RichText::new(ws::text(p, k, "search_hint")).color(text_col.gamma_multiply(0.6)))
                        .frame(false)
                        .font(FontId::proportional(14.0 * s))
                        .text_color(text_col)
                        .vertical_align(egui::Align::Center);
                    ui.put(field.shrink2(vec2(10.0 * s, 4.0 * s)), te);
                }
                let first = menu.top() + 8.0 * s + search_h;
                let v = pv.rt.vals.entry(id).or_default();
                let mut picked = false;
                for (row, (i, o)) in items.iter().enumerate() {
                    let item = Rect::from_min_size(pos2(menu.left(), first + item_h * row as f32), vec2(menu.width(), item_h));
                    let chosen = if multi { v.multi.contains(i) } else { v.sel == Some(*i) };
                    if chosen && !multi { list.rect_filled(item, CornerRadius::ZERO, accent.gamma_multiply(0.12)); }
                    let mut x = item.left() + 16.0 * s;
                    if multi {
                        let b = Rect::from_center_size(pos2(x + 9.0 * s, item.center().y), egui::Vec2::splat(18.0 * s));
                        if chosen {
                            list.rect_filled(b, CornerRadius::same((3.0 * s) as u8), accent);
                            list.text(b.center(), Align2::CENTER_CENTER, "✔", FontId::proportional(12.0 * s), Color32::WHITE);
                        } else {
                            list.rect_stroke(b, CornerRadius::same((3.0 * s) as u8), Stroke::new(2.0 * s, text_col.gamma_multiply(0.6)), StrokeKind::Inside);
                        }
                        x += 30.0 * s;
                    }
                    list.text(pos2(x, item.center().y), Align2::LEFT_CENTER, o, FontId::proportional(if p.font_size() > 0.0 { p.font_size() } else { 14.0 } * s), text_col);
                    if resp.clicked() && pointer.is_some_and(|q| item.contains(q) && menu.contains(q)) {
                        if multi {
                            match v.multi.iter().position(|x| x == i) { Some(at) => { v.multi.remove(at); } None => v.multi.push(*i) }
                        } else {
                            v.sel = Some(*i);
                            picked = true;
                            if k == Kind::LanguageSelector { pv.language = crate::localization::codes(&editor.project).get(*i).cloned(); }
                        }
                        for f in node.flows.iter().filter(|f| f.trigger == Trigger::OnChanged || f.trigger == Trigger::OnSelected) {
                            pv.queue.extend(f.actions.clone());
                        }
                    }
                }
                let outside = ui.input(|i| i.pointer.any_click()) && pointer.is_some_and(|q| !menu.contains(q) && !anchor.contains(q));
                if picked || outside { pv.menu = None; }
            }
        }
    }
    pv.rt.constants.retain(|key, _| !key.starts_with("menu."));
    if let Some(id) = pv.menu { pv.rt.constants.insert(format!("menu.{id}"), "true".into()); }

    if let Some((id, until)) = pv.tooltip {
        match out.placed.iter().find(|q| q.id == id).map(|q| q.rect).zip(crate::studio::find_node(&editor.project, id).cloned()) {
            Some((target, node)) if editor.time < until => {
                use crate::editor::property::widget_specs as ws;
                let (p, k) = (&node.props, node.kind);
                let renderer = Renderer::new(&editor.project, &pv.rt, painter.clone(), pv.dark, s, true, editor.time);
                let background = renderer.sc(p, k, "background");
                let style = editor.project.theme.style(if p.style().is_empty() { "Body Large" } else { p.style() });
                let colour = renderer.text_color(p.color(), if p.style().is_empty() { "Body Large" } else { p.style() });
                let text = renderer.resolve(p.text());
                drop(renderer);
                let g = painter.layout(text, FontId::proportional(style.size * s), colour, screen_rect.width() - 40.0 * s);
                let (tail_w, tail_l, gap) = (ws::num(p, k, "tail_w") * s, ws::num(p, k, "tail_l") * s, ws::num(p, k, "offset") * s);
                let size = g.size() + vec2(16.0 * s, 16.0 * s);
                let above = (p.form().prefer_above && target.top() - gap - tail_l - size.y > screen_rect.top()) || target.bottom() + gap + tail_l + size.y > screen_rect.bottom();
                let x = (target.center().x - size.x / 2.0).clamp(screen_rect.left() + 8.0 * s, (screen_rect.right() - 8.0 * s - size.x).max(screen_rect.left()));
                let tip = if above { pos2(target.center().x, target.top() - gap) } else { pos2(target.center().x, target.bottom() + gap) };
                let bubble = if above { Rect::from_min_size(pos2(x, tip.y - tail_l - size.y), size) } else { Rect::from_min_size(pos2(x, tip.y + tail_l), size) };
                let clip = painter.with_clip_rect(screen_rect);
                let radius = CornerRadius::same((ws::num(p, k, "radius") * s).clamp(0.0, 255.0) as u8);
                let elevation = ws::num(p, k, "elevation");
                if elevation > 0.0 {
                    let shadow = egui::epaint::Shadow { offset: [0, (elevation * s).round().min(40.0) as i8], blur: (elevation * 3.0 * s).min(60.0) as u8, spread: 0, color: content::POPUP_SHADOW };
                    clip.add(shadow.as_shape(bubble, radius));
                }
                clip.rect_filled(bubble, radius, background);
                let base_y = if above { bubble.bottom() } else { bubble.top() };
                clip.add(egui::Shape::convex_polygon(vec![pos2(tip.x - tail_w / 2.0, base_y), pos2(tip.x + tail_w / 2.0, base_y), tip], background, Stroke::NONE));
                clip.galley(bubble.min + vec2(8.0 * s, 8.0 * s), g, colour);
                ui.ctx().request_repaint();
            }
            _ => pv.tooltip = None,
        }
    }

    if let Some(b) = out.back_button {
        if ui.interact(b, ui.id().with("pvback"), Sense::click()).clicked() {
            to_run.push(Action::NavigateBack);
        }
    }
    for (pid, r) in &out.nav {
        if ui.interact(*r, ui.id().with(("pvnav", *pid)), Sense::click()).clicked() && *pid != page_id {
            to_run.push(Action::NavigateTo { page: *pid });
        }
    }
    if let Some(b) = out.drawer_button {
        if ui.interact(b, ui.id().with("pvdrawer"), Sense::click()).clicked() {
            pv.drawer = Some(false);
        }
    }
    if let Some(b) = out.end_drawer_button {
        if ui.interact(b, ui.id().with("pvenddrawer"), Sense::click()).clicked() {
            pv.drawer = Some(true);
        }
    }
    if let Some(f) = out.fab {
        if ui.interact(f, ui.id().with("pvfab"), Sense::click()).clicked() {
            let flows: Vec<Action> = page.fab_options.child.as_ref().map(|c| c.flows.iter().filter(|f| f.trigger == Trigger::OnTap).flat_map(|f| f.actions.clone()).collect()).unwrap_or_default();
            if flows.is_empty() { pv.snack = Some(("Floating button tapped".into(), editor.time + 2.0)); } else { to_run.extend(flows); }
        }
    }
    slot_taps(ui, &editor.project, &out.slots, "pv-slot", &mut to_run);
    {
        let typing = ui.ctx().wants_keyboard_input();
        let (tab, back, enter) = ui.input(|i| (i.key_pressed(egui::Key::Tab), i.modifiers.shift, i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space)));
        let mut order: Vec<(f32, f32, f32, u64)> = out.placed.iter().filter(|pl| pl.in_component.is_none()).filter_map(|pl| {
            let node = crate::studio::find_node(&editor.project, pl.id)?;
            crate::editor::property::inspector::allow_focus_border(node).then(|| (node.inspector.focus_order.filter(|o| *o > 0.0).unwrap_or(f32::MAX), pl.rect.top().round(), pl.rect.left(), pl.id))
        }).collect();
        order.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        order.dedup_by_key(|o| o.3);
        if tab && !typing && !order.is_empty() {
            let at = pv.key_focus.and_then(|id| order.iter().position(|o| o.3 == id));
            let next = match (at, back) {
                (None, false) => 0,
                (None, true) => order.len() - 1,
                (Some(i), false) => (i + 1) % order.len(),
                (Some(i), true) => (i + order.len() - 1) % order.len(),
            };
            pv.key_focus = Some(order[next].3);
        }
        if let Some(id) = pv.key_focus {
            if let (Some(pl), Some(node)) = (out.placed.iter().find(|p| p.id == id), crate::studio::find_node(&editor.project, id)) {
                if enter && !typing {
                    for f in node.flows.iter().filter(|f| f.trigger == Trigger::OnTap) { to_run.extend(f.actions.clone()); }
                }
                if let Some(f) = node.inspector.focus_border.as_ref().filter(|_| crate::editor::property::inspector::shows_focus_border(node)) {
                    let renderer = Renderer::new(&editor.project, &pv.rt, painter.clone(), pv.dark, s, true, editor.time);
                    let colour = renderer.color(&f.color);
                    drop(renderer);
                    let border = pl.rect.expand(f.padding * s);
                    let stroke = Stroke::new(f.width.unwrap_or(0.0) * s, colour);
                    let clip = painter.with_clip_rect(screen_rect);
                    if f.style == crate::editor::property::inspector::FocusBorderStyle::Dashed {
                        let (dash, gap) = (f.dash_length.unwrap_or(4.0) * s, f.dash_gap.unwrap_or(4.0) * s);
                        for (a, b) in [(border.left_top(), border.right_top()), (border.right_top(), border.right_bottom()), (border.right_bottom(), border.left_bottom()), (border.left_bottom(), border.left_top())] {
                            clip.extend(egui::Shape::dashed_line(&[a, b], stroke, dash.max(1.0), gap.max(1.0)));
                        }
                    } else {
                        clip.rect_stroke(border, CornerRadius::same((f.radius * s).clamp(0.0, 255.0) as u8), stroke, StrokeKind::Outside);
                    }
                }
            } else {
                pv.key_focus = None;
            }
        }
    }
    if !ui.ctx().wants_keyboard_input() {
        let mut shortcuts: Vec<(Vec<u64>, Vec<Action>)> = vec![];
        page.walk_all(&mut |n| for f in &n.flows {
            if let Trigger::OnShortcut(i) = f.trigger { shortcuts.push((crate::action::shortcuts::keys(n, i), f.actions.clone())); }
        });
        for (keys, actions) in shortcuts {
            if !keys.is_empty() && ui.input(|i| crate::action::shortcuts::pressed(i, &keys)) { to_run.extend(actions); }
        }
    }
    pv.queue.extend(to_run);

    let clip = painter.with_clip_rect(screen_rect);
    if let Some(end) = pv.drawer {
        clip.rect_filled(screen_rect, CornerRadius::same(screen_radius(&dev, s) as u8), content::BARRIER);
        let w = crate::editor::left::page_elements::drawer_width(if end { &page.end_drawer_options } else { &page.drawer_options }, screen_rect.width(), s);
        let panel = if end { Rect::from_min_max(pos2(screen_rect.right() - w, screen_rect.top()), screen_rect.max) } else { Rect::from_min_size(screen_rect.min, vec2(w, screen_rect.height())) };
        let bg = crate::render::c32(editor.project.theme.color("Secondary Background", pv.dark));
        let fg = crate::render::c32(editor.project.theme.color("Primary Text", pv.dark));
        clip.rect_filled(panel, CornerRadius::same((16.0 * s) as u8), bg);
        let block = ui.interact(screen_rect, ui.id().with("pvdrawerbg"), Sense::click());
        if let Some(child) = crate::editor::left::page_elements::drawer_child(&page, if end { "End Drawer" } else { "Drawer" }) {
            let cx = crate::editor::canvas::screen::SlotCx { project: &editor.project, rt: &pv.rt, painter: clip.clone(), dark: pv.dark, s, preview: true, time: editor.time, viewport: dsize, device: &dev };
            let placed = crate::editor::canvas::screen::draw_drawer_child(&cx, child, panel);
            let mut run = vec![];
            slot_taps(ui, &editor.project, &placed, "pv-drawer-slot", &mut run);
            let outside = block.clicked() && !pointer.is_some_and(|q| panel.contains(q));
            if !run.is_empty() || outside { pv.drawer = None; }
            pv.queue.extend(run);
        } else {
        clip.text(panel.left_top() + vec2(24.0 * s, 70.0 * s), Align2::LEFT_CENTER, &editor.project.name, FontId::new(22.0 * s, crate::render::bold_family()), fg);
        let mut picked = None;
        for (i, pg) in editor.project.pages.iter().enumerate() {
            let item = Rect::from_min_size(panel.left_top() + vec2(12.0 * s, 110.0 * s + i as f32 * 48.0 * s), vec2(panel.width() - 24.0 * s, 44.0 * s));
            let on = pg.id == page_id;
            if on {
                clip.rect_filled(item, CornerRadius::same((10.0 * s) as u8), crate::render::c32(editor.project.theme.color("Accent 1", pv.dark)));
            }
            clip.text(item.left_center() + vec2(14.0 * s, 0.0), Align2::LEFT_CENTER, &pg.name, FontId::proportional(15.0 * s), fg);
            if block.clicked() && pointer.map(|q| item.contains(q)).unwrap_or(false) {
                picked = Some(pg.id);
            }
        }
        if block.clicked() {
            if let Some(id) = picked {
                if id != page_id {
                    pv.queue.push_back(Action::NavigateTo { page: id });
                }
                pv.drawer = None;
            } else if !pointer.map(|q| panel.contains(q)).unwrap_or(false) {
                pv.drawer = None;
            }
        }
        }
    }
    if let Some((msg, _)) = &pv.snack {
        let r = Rect::from_min_max(pos2(out.body.left() + 12.0 * s, out.body.bottom() - 62.0 * s), pos2(out.body.right() - 12.0 * s, out.body.bottom() - 12.0 * s));
        clip.rect_filled(r, CornerRadius::same((6.0 * s) as u8), content::SNACKBAR);
        clip.text(r.left_center() + vec2(14.0 * s, 0.0), Align2::LEFT_CENTER, msg, FontId::proportional(14.0 * s), Color32::WHITE);
    }
    if let Some((title, msg)) = pv.dialog.clone() {
        clip.rect_filled(screen_rect, CornerRadius::same(screen_radius(&dev, s) as u8), content::DIALOG_BARRIER);
        let r = Rect::from_center_size(screen_rect.center(), vec2(screen_rect.width() * 0.78, 170.0 * s));
        let bg = crate::render::c32(editor.project.theme.color("Secondary Background", pv.dark));
        let fg = crate::render::c32(editor.project.theme.color("Primary Text", pv.dark));
        clip.rect_filled(r, CornerRadius::same((20.0 * s) as u8), bg);
        clip.text(r.left_top() + vec2(22.0 * s, 26.0 * s), Align2::LEFT_TOP, &title, FontId::new(20.0 * s, crate::render::bold_family()), fg);
        clip.text(r.left_top() + vec2(22.0 * s, 64.0 * s), Align2::LEFT_TOP, &msg, FontId::proportional(14.0 * s), fg);
        let ok = Rect::from_min_size(r.right_bottom() - vec2(70.0 * s, 46.0 * s), vec2(50.0 * s, 30.0 * s));
        clip.text(ok.center(), Align2::CENTER_CENTER, crate::editor::canvas::content::DIALOG_OK, FontId::new(15.0 * s, crate::render::bold_family()), crate::render::c32(editor.project.theme.color("Primary", pv.dark)));
        let block = ui.interact(screen_rect, ui.id().with("pvdialog"), Sense::click());
        if block.clicked() && pointer.map(|q| ok.expand(10.0).contains(q) || !r.contains(q)).unwrap_or(false) {
            pv.dialog = None;
        }
    }

    if let Some(cf) = pv.confirm.clone() {
        clip.rect_filled(screen_rect, CornerRadius::same(screen_radius(&dev, s) as u8), content::DIALOG_BARRIER);
        let r = Rect::from_center_size(screen_rect.center(), vec2(screen_rect.width() * 0.8, 180.0 * s));
        let bg = crate::render::c32(editor.project.theme.color("Secondary Background", pv.dark));
        let fg = crate::render::c32(editor.project.theme.color("Primary Text", pv.dark));
        let primary = crate::render::c32(editor.project.theme.color("Primary", pv.dark));
        clip.rect_filled(r, CornerRadius::same((20.0 * s) as u8), bg);
        clip.text(r.left_top() + vec2(22.0 * s, 26.0 * s), Align2::LEFT_TOP, &cf.title, FontId::new(20.0 * s, crate::render::bold_family()), fg);
        clip.text(r.left_top() + vec2(22.0 * s, 64.0 * s), Align2::LEFT_TOP, &cf.message, FontId::proportional(14.0 * s), fg);
        let ok = Rect::from_min_size(r.right_bottom() - vec2(110.0 * s, 46.0 * s), vec2(90.0 * s, 30.0 * s));
        let cancel = ok.translate(vec2(-100.0 * s, 0.0));
        clip.text(ok.center(), Align2::CENTER_CENTER, &cf.ok, FontId::new(15.0 * s, crate::render::bold_family()), primary);
        clip.text(cancel.center(), Align2::CENTER_CENTER, &cf.cancel, FontId::new(15.0 * s, crate::render::bold_family()), primary);
        let block = ui.interact(screen_rect, ui.id().with("pvconfirm"), Sense::click());
        if block.clicked() {
            if let Some(q) = pointer {
                let answer = if ok.expand(8.0).contains(q) {
                    Some(true)
                } else if cancel.expand(8.0).contains(q) || !r.contains(q) {
                    Some(false)
                } else {
                    None
                };
                if let Some(yes) = answer {
                    pv.rt.app_state.insert(cf.output.clone(), yes.to_string());
                    pv.log.push(format!("{} = {}", cf.output, yes));
                    pv.confirm = None;
                }
            }
        }
    }
    if let Some((cid, centred, dismissible)) = pv.sheet {
        if let Some(comp) = editor.project.component(cid) {
            clip.rect_filled(screen_rect, CornerRadius::same(screen_radius(&dev, s) as u8), content::BARRIER);
            let bg = crate::render::c32(editor.project.theme.color("Secondary Background", pv.dark));
            let rt_copy = pv.rt.clone();
            let mut rd = Renderer::new(&editor.project, &rt_copy, clip.clone(), pv.dark, s, true, editor.time);
            rd.viewport = dsize;
            let inner_w = screen_rect.width() * if centred { 0.8 } else { 1.0 } - 32.0 * s;
            let sz = rd.size(&comp.root, inner_w, screen_rect.height() * 0.7);
            let panel = if centred {
                Rect::from_center_size(screen_rect.center(), vec2(inner_w + 32.0 * s, sz.y + 40.0 * s))
            } else {
                Rect::from_min_max(pos2(screen_rect.left(), screen_rect.bottom() - (sz.y + 56.0 * s).min(screen_rect.height() * 0.8)), screen_rect.max)
            };
            clip.rect_filled(panel, CornerRadius::same((20.0 * s) as u8), bg);
            if !centred {
                clip.rect_filled(Rect::from_center_size(pos2(panel.center().x, panel.top() + 10.0 * s), vec2(40.0 * s, 4.0 * s)), CornerRadius::same(2), content::SHEET_HANDLE);
            }
            rd.draw(&comp.root, Rect::from_min_size(panel.min + vec2(16.0 * s, if centred { 20.0 } else { 28.0 } * s), sz), 0);
            let block = ui.interact(screen_rect, ui.id().with("pvsheet"), Sense::click());
            if block.clicked() && dismissible && !pointer.map(|q| panel.contains(q)).unwrap_or(false) {
                pv.sheet = None;
            }
        } else {
            pv.sheet = None;
        }
    }

    preview.running = Some(pv);
    ui.ctx().request_repaint();
}

pub const ZOOM_LEVELS: [f32; 13] = [0.25, 0.33, 0.5, 0.67, 0.75, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0];

pub fn zoom_step(scale: f32, up: bool) -> f32 {
    if up {
        ZOOM_LEVELS.iter().copied().find(|z| *z > scale + 0.005).unwrap_or(ZOOM_LEVELS[ZOOM_LEVELS.len() - 1])
    } else {
        ZOOM_LEVELS.iter().rev().copied().find(|z| *z < scale - 0.005).unwrap_or(ZOOM_LEVELS[0])
    }
}

#[cfg(test)]
mod zoom_levels {
    #[test]
    fn zoom_follows_the_original_levels() {
        use super::zoom_step;
        assert_eq!(zoom_step(1.0, true), 1.1);
        assert_eq!(zoom_step(1.1, true), 1.25);
        assert_eq!(zoom_step(1.0, false), 0.9);
        assert_eq!(zoom_step(0.25, false), 0.25);
        assert_eq!(zoom_step(2.0, true), 2.0);
        assert_eq!(zoom_step(0.33, true), 0.5);
        assert_eq!(zoom_step(1.03, true), 1.1);
    }
}

#[cfg(test)]
mod exact_canvas {
    use crate::core::model::*;
    use crate::editor::canvas::screen::{draw_screen, Device, DeviceKind, ScreenArgs, ScreenChrome, ScreenOut};

    fn draw(project: &Project, size: [f32; 2], preview: bool) -> (ScreenOut, Vec<String>) {
        draw_with(project, size, preview, |_| {})
    }

    fn draw_with(project: &Project, size: [f32; 2], preview: bool, f: impl Fn(&mut crate::render::Runtime)) -> (ScreenOut, Vec<String>) {
        fn walk(shape: &egui::Shape, v: &mut Vec<String>) {
            match shape {
                egui::Shape::Text(t) => v.push(t.galley.job.text.clone()),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, v)),
                _ => {}
            }
        }
        let ctx = egui::Context::default();
        crate::setup_style(&ctx);
        let device = Device { name: "Exact", w: size[0], h: size[1], kind: DeviceKind::Desktop, island: false, foldable: false };
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(size[0], size[1]));
        let mut rt = super::editor_runtime(project);
        rt.text_scale = Some(1.0);
        f(&mut rt);
        let page = &project.pages[0];
        let mut last = None;
        for _ in 0..2 {
            let mut result = None;
            let out = ctx.run(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ctx| {
                let painter = ctx.layer_painter(egui::LayerId::background());
                result = Some(draw_screen(&painter, screen, &ScreenArgs {
                    chrome: Some(ScreenChrome { frame: false, status_bar: false, safe_area: false }),
                    project, root: &page.root, page: Some(page), rt: &rt, dark: false, preview, time: 0.0, anim_t0: 0.0,
                    s: 1.0, viewport: egui::vec2(size[0], size[1]), scroll: 0.0, can_go_back: false, device: &device,
                }));
            });
            let mut texts = vec![];
            out.shapes.iter().for_each(|s| walk(&s.shape, &mut texts));
            last = Some((result.expect("drawn"), texts));
        }
        last.unwrap()
    }

    fn with_children(kind: Kind, children: Vec<Node>) -> Node {
        let mut n = Node::new(kind);
        n.children = children;
        n
    }

    fn page(children: Vec<Node>) -> Project {
        let mut p = Project::blank("Exact");
        p.pages[0].root = with_children(Kind::Column, children);
        p.pages[0].app_bar = None;
        p.pages[0].safe_area = false;
        p
    }

    fn boxed(w: f32, h: f32) -> Node {
        Node::new(Kind::Container).with(|p| {
            p.width = w;
            p.height = h;
            p.width_mode = SizeMode::Fixed;
            p.height_mode = SizeMode::Fixed;
        })
    }

    fn text(t: &str) -> Node {
        Node::new(Kind::Text).with(|p| *p.text_mut() = t.into())
    }

    fn rect(out: &ScreenOut, id: u64) -> egui::Rect {
        out.placed.iter().find(|p| p.id == id).unwrap_or_else(|| panic!("no Placed for {id}")).rect
    }

    const LONG: &str = "The quick brown fox jumps over the lazy dog, then naps in the warm afternoon sun.";

    #[test]
    fn the_app_bars_slots_are_drawn_in_its_toolbar() {
        let mut p = page(vec![text("Body")]);
        let mut bar = AppBar { title: String::new(), back_button: true, ..AppBar::default() };
        let leading = Node::new(Kind::IconButton);
        let (a1, a2) = (boxed(40.0, 40.0), boxed(30.0, 30.0));
        let title = with_children(Kind::Row, vec![boxed(24.0, 24.0), text("Wallet")]);
        let ids = (leading.id, a1.id, a2.id, title.id);
        bar.leading = Some(Box::new(leading));
        bar.actions = vec![a1, a2];
        bar.title_widget = Some(Box::new(title));
        p.pages[0].app_bar = Some(bar);
        for preview in [false, true] {
            let (out, _) = draw(&p, [400.0, 800.0], preview);
            let slot = |id: u64| out.slots.iter().find(|q| q.id == id).unwrap_or_else(|| panic!("{id} drawn")).rect;
            let bar = out.app_bar.expect("a bar");
            let (lead, first, second, title) = (slot(ids.0), slot(ids.1), slot(ids.2), slot(ids.3));
            assert_eq!((lead.left(), lead.width(), lead.height()), (0.0, 56.0, bar.height()), "the Leading takes the toolbar's 56 × its height");
            assert!(out.back_button.is_none(), "no default button beside its own Leading");
            assert_eq!((second.right(), first.right()), (400.0, second.left()), "the Actions end the toolbar in their order");
            assert_eq!(first.height(), bar.height(), "an action is as tall as the toolbar");
            assert!(title.left() >= lead.right() + 16.0 && title.right() <= first.left(), "the title between them: {title:?}");
            assert!(out.placed.iter().all(|q| ![ids.0, ids.1, ids.2, ids.3].contains(&q.id)), "not the body's");
        }
    }

    #[test]
    fn a_list_from_a_query_is_repeated_on_the_canvas() {
        let item = text("[dietType]");
        let mut list = with_children(Kind::Column, vec![item.clone()]);
        list.props.spec.insert("generator".into(), "diet".into());
        let once = page(vec![list.clone()]);
        let count = |p: &Project, preview: bool| draw(p, [400.0, 800.0], preview).0.placed.iter().filter(|q| q.id == item.id).count();
        assert_eq!(count(&once, false), 1);
        list.props.spec.insert("generator_query".into(), "true".into());
        let repeated = page(vec![list]);
        assert_eq!(count(&repeated, false), crate::render::BUILDER_COPIES);
        assert_eq!(count(&repeated, true), 1, "the app has no data: no copies");
    }

    #[test]
    fn a_long_text_in_a_row_overflows_instead_of_wrapping() {
        let t = text(LONG);
        let id = t.id;
        let project = page(vec![with_children(Kind::Row, vec![t])]);
        let (new, texts) = draw(&project, [240.0, 160.0], true);
        assert!(rect(&new, id).width() > 400.0, "{:?}", rect(&new, id));
        assert!(rect(&new, id).height() < 30.0, "one line: {:?}", rect(&new, id));
        assert!(texts.iter().any(|t| t.starts_with("RIGHT OVERFLOWED BY")), "{texts:?}");
    }

    #[test]
    fn a_divider_in_a_row_is_invisible() {
        let d = Node::new(Kind::Divider);
        let id = d.id;
        let project = page(vec![with_children(Kind::Row, vec![boxed(40.0, 40.0), d])]);
        let (new, _) = draw(&project, [240.0, 160.0], false);
        assert_eq!(rect(&new, id).width(), 0.0);
        assert_eq!(rect(&new, id).height(), 16.0);
    }

    #[test]
    fn a_container_with_a_child_fills_the_columns_width() {
        let mut c = Node::new(Kind::Container).with(|p| {
            p.width_mode = SizeMode::Auto;
            p.height_mode = SizeMode::Auto;
        });
        c.children.push(boxed(40.0, 40.0));
        let id = c.id;
        let project = page(vec![c]);
        let (new, _) = draw(&project, [240.0, 160.0], false);
        assert_eq!(rect(&new, id), egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(240.0, 40.0)));
    }

    #[test]
    fn expanded_children_of_a_column_share_by_flex() {
        let a = boxed(80.0, 30.0);
        let mut b = boxed(80.0, 100.0);
        b.props.flex = 1;
        let mut c = boxed(80.0, 100.0);
        c.props.flex = 2;
        let (ib, ic) = (b.id, c.id);
        let project = page(vec![a, b, c]);
        let (new, _) = draw(&project, [240.0, 160.0], false);
        let (rb, rc) = (rect(&new, ib), rect(&new, ic));
        assert!((rb.top() - 30.0).abs() < 0.01 && (rb.height() - 130.0 / 3.0).abs() < 0.01, "{rb:?}");
        assert!((rc.top() - (30.0 + 130.0 / 3.0)).abs() < 0.01 && (rc.bottom() - 160.0).abs() < 0.01, "{rc:?}");
    }

    #[test]
    fn a_tall_page_overflows_instead_of_scrolling() {
        let project = page(vec![boxed(100.0, 300.0)]);
        let band = |texts: &[String]| texts.iter().any(|t| t == "BOTTOM OVERFLOWED BY 140 PIXELS");
        let (preview, texts) = draw(&project, [240.0, 160.0], true);
        assert_eq!(preview.content_h, 160.0);
        assert!(band(&texts), "{texts:?}");
        let (editor, texts) = draw(&project, [240.0, 160.0], false);
        assert_eq!(editor.content_h, 160.0);
        assert!(!band(&texts), "{texts:?}");
        let (_, texts) = draw_with(&project, [240.0, 160.0], false, |rt| rt.show_overflows = true);
        assert!(band(&texts), "{texts:?}");
    }

    #[test]
    fn a_hidden_widget_takes_no_room_in_the_app() {
        let a = boxed(40.0, 40.0);
        let hidden = boxed(40.0, 40.0).with(|p| p.visible = false);
        let c = boxed(40.0, 40.0);
        let (hid, cid) = (hidden.id, c.id);
        let mut project = page(vec![a, hidden, c]);
        *project.pages[0].root.props.spacing_mut() = 10.0;
        let (preview, _) = draw(&project, [240.0, 200.0], true);
        assert!(preview.placed.iter().all(|p| p.id != hid));
        assert_eq!(rect(&preview, cid).top(), 50.0);
        let (editor, _) = draw(&project, [240.0, 200.0], false);
        assert_eq!(rect(&editor, hid).top(), 50.0);
        assert_eq!(rect(&editor, cid).top(), 100.0);
    }

    #[test]
    fn an_empty_row_keeps_its_hint_in_the_editor_only() {
        let row = Node::new(Kind::Row);
        let id = row.id;
        let project = page(vec![row]);
        let (editor, texts) = draw(&project, [240.0, 160.0], false);
        assert!(texts.iter().any(|t| t == "Example"), "{texts:?}");
        assert!(rect(&editor, id).height() > 20.0, "{:?}", rect(&editor, id));
        let (preview, texts) = draw(&project, [240.0, 160.0], true);
        assert!(!texts.iter().any(|t| t == "Example"));
        assert_eq!(rect(&preview, id).height(), 0.0);
    }

    #[test]
    fn reserved_content_draws_its_children_with_the_engine() {
        let above = boxed(60.0, 30.0);
        let mut table = Node::new(Kind::PaginatedDataTable);
        table.props.data_table_mut().table_height = Some(200.0);
        table.props.flex = 0;
        let header = table.children.iter().find(|c| c.kind == Kind::DataTableHeader).expect("a header");
        let label = header.children[0].id;
        let (aid, tid) = (above.id, table.id);
        let project = page(vec![above, table]);
        let (out, texts) = draw(&project, [300.0, 400.0], false);
        let r = rect(&out, tid);
        assert_eq!((r.left(), r.top(), r.width(), r.height()), (0.0, 30.0, 300.0, 200.0), "{r:?}");
        assert!(rect(&out, aid).bottom() <= r.top() + 0.5);
        let l = rect(&out, label);
        assert!(r.contains_rect(l) && l.top() > r.top(), "{l:?} in {r:?}");
        assert!(!texts.iter().any(|t| t == "Edit Header 1"), "{texts:?}");
        assert!(out.placed.iter().filter(|p| p.id == tid).count() == 1, "one Placed for the table");
    }

    #[test]
    fn a_constraint_error_is_reported() {
        let mut e = boxed(40.0, 40.0);
        e.props.flex = 1;
        let mut column = with_children(Kind::Column, vec![e]);
        column.props.scroll_mut().scrollable = true;
        let cid = column.id;
        let project = page(vec![column]);
        let (out, _) = draw(&project, [240.0, 160.0], false);
        let flex = "RenderFlex children have non-zero flex but incoming height constraints are unbounded";
        assert!(out.errors.iter().any(|e| e.message.starts_with(flex)), "{:?}", out.errors);
        let issues = crate::core::diagnostics::of_project(&project);
        assert!(issues.iter().any(|d| d.at == Some((project.pages[0].id, cid)) && d.message.starts_with("Layout: RenderFlex")), "{issues:?}");
        let found = crate::render::layout::diagnose(&project);
        assert!(found.iter().any(|(page, node, m)| *page == project.pages[0].id && *node == cid && m.starts_with(flex)), "{found:?}");
    }

    #[test]
    fn the_layout_dump_gives_outer_and_own_boxes() {
        let mut inner = boxed(60.0, 40.0);
        inner.props.padding = [10.0, 0.0, 0.0, 0.0];
        inner.props.spec.insert("align_self".into(), "1,0".into());
        let id = inner.id;
        let project = page(vec![inner]);
        let (out, _) = draw(&project, [240.0, 160.0], true);
        let rows = out.rows;
        let row = |role: &str| rows.iter().find(|r| r.id == id && r.role == role).unwrap_or_else(|| panic!("{role} of {id}")).rect;
        assert_eq!(row("outer"), [0.0, 0.0, 240.0, 40.0]);
        assert_eq!(row("own"), [180.0, 0.0, 60.0, 40.0]);
        let json = crate::render::layout::dump::to_json(&rows);
        assert!(json.contains("\"role\": \"outer\"") && json.contains("\"rect\": ["), "{json}");
    }

    #[test]
    fn a_scrolled_list_moves_and_cuts_its_items() {
        let list = with_children(Kind::ListView, (0..4).map(|_| boxed(60.0, 50.0)).collect()).with(|p| *p.spacing_mut() = 0.0);
        let (lid, ids): (u64, Vec<u64>) = (list.id, list.children.iter().map(|c| c.id).collect());
        let mut project = page(vec![]);
        project.pages[0].root = list;
        let rect = |out: &ScreenOut, id: u64| out.placed.iter().find(|p| p.id == id).unwrap_or_else(|| panic!("{id}")).rect;
        let (out, _) = draw_with(&project, [240.0, 160.0], true, |rt| rt.vals.entry(lid).or_default().scroll = 30.0);
        let l = out.placed.iter().find(|p| p.id == lid).unwrap();
        assert_eq!((l.scroll_extent, l.scroll_horizontal), (40.0, false));
        assert_eq!(rect(&out, ids[0]), egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(240.0, 20.0)));
        assert_eq!(rect(&out, ids[3]), egui::Rect::from_min_max(egui::pos2(0.0, 120.0), egui::pos2(240.0, 160.0)));
        let rows = &out.rows;
        assert_eq!(rows.iter().find(|r| r.id == ids[0] && r.role == "outer").unwrap().rect, [0.0, -30.0, 240.0, 50.0]);
        let (out, _) = draw_with(&project, [240.0, 160.0], true, |rt| {
            let v = rt.vals.entry(lid).or_default();
            v.scroll = 30.0;
            v.scroll_fraction = Some(1.0);
        });
        assert_eq!(rect(&out, ids[0]), egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(240.0, 10.0)));
    }
}

fn slot_taps(ui: &Ui, project: &crate::core::model::Project, placed: &[crate::render::Placed], salt: &str, to_run: &mut Vec<Action>) {
    let mut order: Vec<&crate::render::Placed> = placed.iter().collect();
    order.sort_by_key(|p| p.depth);
    for pl in order {
        let Some(node) = crate::studio::find_node(project, pl.id) else { continue };
        if node.flows.is_empty() || !pl.rect.is_positive() { continue; }
        let resp = ui.interact(pl.rect, ui.id().with((salt, pl.id)), Sense::click());
        for f in &node.flows {
            let fire = match f.trigger {
                Trigger::OnTap => resp.clicked(),
                Trigger::OnDoubleTap => resp.double_clicked(),
                Trigger::OnLongPress => resp.secondary_clicked() || resp.long_touched(),
                _ => false,
            };
            if fire { to_run.extend(f.actions.clone()); }
        }
    }
}

pub mod content;
pub mod page_capture;
pub mod page_overview;
pub mod screen;
pub mod storyboard;
pub mod workspace;
