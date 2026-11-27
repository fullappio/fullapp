//! Gate T4 for panels moved to the registry (PLAN_MIGRATION.md, phase 3): the properties panel of a widget is drawn
//! headless in several configurations, and every shape it draws (text, position, size, colour) is compared with
//! the reference in golden/panels/. A panel built from the registry must draw exactly what the hand-written one did.
//!
//!     cargo test panel_fingerprint                         compare
//!     UPDATE_PANELS=1 cargo test panel_fingerprint         rewrite the reference (only for a wanted change)
//!
//! The references `<widget>/<case>.txt` are macOS's; on another OS a panel that draws differently there has its own,
//! `<case>.<os>.txt` (see `compare_clicked`).

#[cfg(test)]
mod tests {
    use crate::app::*;
    use crate::model::*;

    /// The panel's shapes, one a line, in drawing order: kind, rounded geometry, colour and text. The panel is the
    /// one of the widget `id` of `node`: `node` itself, or one of its children (a RichText's span).
    fn fingerprint_selected(node: Node, id: u64, clicks: &[&str]) -> String {
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        let mut project = Project::blank("Panels");
        // An image's picture: an asset of the project, or a network one that stays loading ("…/broken…": that
        // failed), so that the panel never depends on the disk or the network.
        if matches!(node.kind, Kind::Image | Kind::CircleImage) {
            let source = node.props.image_path().trim().to_string();
            if source.starts_with("assets/") {
                project.assets.push(source);
            } else if crate::media::is_remote(&source) {
                let state = if source.contains("broken") { crate::media::ImageState::Error("Could not download image. Check the URL and try again.".into()) } else { crate::media::ImageState::Loading };
                crate::media::preset(&ctx, &source, state);
            }
        }
        // A theme widget style the widget uses (its Widget Styling row names it).
        if node.props.widget_theme != 0 {
            let mut style = crate::theme_widgets::create(&project, node.kind);
            style.id = node.props.widget_theme;
            style.name = "PrimaryButton".into();
            style.props = node.props.clone();
            style.props.widget_theme = 0;
            project.theme.widgets.push(style);
        }
        // The components a list may place: a separator, a drag handle, its Empty List Widget.
        if node.kind == Kind::ListView {
            for (cid, name) in [(4301, "ItemDivider"), (4302, "Grip"), (4303, "NoItems")] {
                let mut root = Node::new(Kind::Container);
                root.id = cid + 100;
                project.components.push(Component { id: cid, name: name.into(), root });
            }
        }
        // The variables a ConditionalBuilder's conditions offer (Boolean ones only).
        if node.kind == Kind::ConditionalBuilder {
            project.app_state.push(Variable::new("flag", VarType::Boolean, "true"));
            project.app_state.push(Variable::new("ready", VarType::Boolean, "false"));
            project.app_state.push(Variable::new("count", VarType::Integer, "1"));
        }
        // A Rive file's artboards and animations: given to the path beforehand ("…ready…": three artboards,
        // "…missing…": not found, any other path: still loading), so that the panel never depends on the disk or the
        // network.
        if node.kind == Kind::RiveAnimation {
            let path = crate::widget_specs::text(&node.props, Kind::RiveAnimation, "path");
            let state = if path.contains("ready") {
                let board = |name: &str, animations: &[&str]| crate::rive_file::Artboard { name: name.into(), animations: animations.iter().map(|a| a.to_string()).collect() };
                crate::rive_file::State::Ready(std::sync::Arc::new(vec![board("New Artboard", &["Intro", "Main Loop", "Idle"]), board("Second", &["Spin"]), board("Still", &[])]))
            } else if path.contains("missing") {
                crate::rive_file::State::Error("Rive file not found.".into())
            } else {
                crate::rive_file::State::Loading
            };
            crate::rive_file::preset(&path, state);
        }
        // A Google Maps API key, so that a Place Picker has no warning (its rule) in the status bar under the panel.
        if node.kind == Kind::PlacePicker {
            project.settings.insert("maps.web".into(), "key".into());
        }
        // The variables a Google Map's marker sources offer (LatLng ones, lists for Multiple), and its Marker Image, an
        // asset of the project.
        if node.kind == Kind::GoogleMap {
            let image = crate::widget_specs::text(&node.props, Kind::GoogleMap, "marker_image");
            if image.starts_with("assets/") { project.assets.push(image); }
            project.app_state.push(Variable::new("spot", VarType::LatLng, "13.1, -59.6"));
            let mut spots = Variable::new("spots", VarType::LatLng, "");
            spots.is_list = true;
            project.app_state.push(spots);
        }
        // The list variables a Chart's Data Source offers (numbers: a Double list and an Integer list).
        if node.kind == Kind::Chart {
            for (name, ty) in [("points", VarType::Double), ("counts", VarType::Integer)] {
                let mut list = Variable::new(name, ty, "");
                list.is_list = true;
                project.app_state.push(list);
            }
        }
        // The components an instance may place (one with a parameter of each kind, one without) and the custom code
        // widgets a Custom Widget may name, with the variables their values may name.
        if matches!(node.kind, Kind::ComponentRef | Kind::CustomWidget) {
            project.app_state.push(Variable::new("name", VarType::String, "Ada"));
            project.app_state.push(Variable::new("count", VarType::Integer, "1"));
            project.components.extend(panel_components());
            project.custom_code.extend(panel_custom_widgets());
        }
        declare_bound_variables(&mut project, &node);
        project.pages[0].root.children.push(node);
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(id);
        app.right = RightTab::Properties;
        app.fit_max = 2.0;
        let size = [1500.0, 9000.0];
        // Labels clicked first (a section folded by default opened), the pointer then gone so that nothing shows
        // hovered.
        for label in clicks {
            crate::audit::ui_test::click(&ctx, &mut app, size, label);
            crate::audit::ui_test::frame(&ctx, &mut app, size, vec![egui::Event::PointerGone]);
        }
        let mut output = crate::audit::ui_test::frame(&ctx, &mut app, size, vec![]);
        for _ in 0..3 {
            output = crate::audit::ui_test::frame(&ctx, &mut app, size, vec![]);
        }
        const BAR_TOP: f32 = 9000.0 - 28.0;
        fn walk(shape: &egui::Shape, clip: egui::Rect, out: &mut Vec<String>) {
            let r = |v: f32| (v * 10.0).round() / 10.0;
            let c = |c: egui::Color32| format!("{:02x}{:02x}{:02x}{:02x}", c.r(), c.g(), c.b(), c.a());
            match shape {
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, out)),
                // Only the properties panel, on the right of the window, above the bottom bar (crate::bottom_bar, 28
                // high: not the panel).
                egui::Shape::Text(t) if t.pos.x < 1100.0 || t.pos.y >= BAR_TOP => {}
                egui::Shape::Rect(s) if s.rect.min.x < 1100.0 || s.rect.min.y >= BAR_TOP => {}
                egui::Shape::LineSegment { points, .. } if points[0].x < 1100.0 || points[0].y >= BAR_TOP => {}
                egui::Shape::Circle(s) if s.center.x < 1100.0 || s.center.y >= BAR_TOP => {}
                egui::Shape::Text(t) => out.push(format!("text {} {} {} {:?}", r(t.pos.x), r(t.pos.y), c(t.fallback_color), t.galley.job.text)),
                egui::Shape::Rect(s) => out.push(format!("rect {} {} {} {} fill {} stroke {} {}", r(s.rect.min.x), r(s.rect.min.y), r(s.rect.width()), r(s.rect.height()), c(s.fill), r(s.stroke.width), c(s.stroke.color))),
                egui::Shape::LineSegment { points, stroke } => out.push(format!("line {} {} {} {} {} {}", r(points[0].x), r(points[0].y), r(points[1].x), r(points[1].y), r(stroke.width), c(stroke.color))),
                egui::Shape::Circle(s) => out.push(format!("circle {} {} {} {}", r(s.center.x), r(s.center.y), r(s.radius), c(s.fill))),
                other if other.visual_bounding_rect().min.x < 1100.0 || other.visual_bounding_rect().min.y >= BAR_TOP => {}
                other => {
                    let b = other.visual_bounding_rect();
                    out.push(format!("shape {} {} {} {}", r(b.min.x), r(b.min.y), r(b.width()), r(b.height())));
                }
            }
        }
        let mut lines = vec![];
        for s in &output.shapes {
            walk(&s.shape, s.clip_rect, &mut lines);
        }
        lines.join("\n") + "\n"
    }

    fn text(f: impl FnOnce(&mut WidgetProps)) -> Node {
        let mut n = Node::new(Kind::Text);
        n.id = 4242;
        f(&mut n.props);
        n
    }

    /// The Text panel in each of its states: plain, every styling setting, auto size, both gradients, animation,
    /// selectable, a variable on the font size.
    fn text_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", text(|_| {})),
            ("styled", text(|p| {
                *p.font_size_mut() = 20.0;
                *p.color_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
                p.button_mut().font_weight = 700;
                p.button_mut().font_family = "Inter".into();
                *p.italic_mut() = true;
                *p.underline_mut() = true;
                p.button_mut().strikethrough = true;
                p.button_mut().letter_spacing = 1.5;
                p.button_mut().line_height = 1.4;
                *p.text_align_mut() = TextAlignment::Center;
                *p.max_lines_mut() = 2;
                p.button_mut().text_shadows = vec![[2.0, 2.0, 4.0]];
                *p.text_overflow_mut() = Some(TextOverflowMode::Ellipsis);
            })),
            ("auto_size", text(|p| { *p.auto_size_mut() = true; *p.min_font_size_mut() = Some(10.0); })),
            ("gradient_linear", text(|p| set_text_gradient(p, true))),
            ("gradient_radial", text(|p| { set_text_gradient(p, true); if let Some(g) = p.text_gradient_mut().as_mut() { g.radial = true; g.radius = 1.5; } })),
            ("animation", text(|p| *p.text_animation_mut() = Some(TextAnimation { duration_ms: 900.0, curve: Some("Ease In".into()) }))),
            ("selectable", text(|p| *p.selectable_mut() = true)),
            ("bound_font_size", text(|p| {
                p.bindings.insert("font_size".into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "size", "ty": "Double" })).unwrap());
            })),
        ]
    }

    fn open_text() -> (egui::Context, FlowApp, u64) {
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        let mut project = Project::blank("Panels");
        let node = Node::new(Kind::Text);
        let id = node.id;
        declare_bound_variables(&mut project, &node);
        project.pages[0].root.children.push(node);
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(id);
        app.right = RightTab::Properties;
        (ctx, app, id)
    }

    fn props(app: &FlowApp, id: u64) -> WidgetProps {
        app.project.pages[0].root.find(id).unwrap().props.clone()
    }

    /// The common Alignment grid places the widget in its parent ("align_self", the Align around it); a Container's
    /// Child Alignment, a Stack's Default Child Alignment and an Image's Image Alignment are grids of their own, with
    /// ids of their own (no egui "First use / Second use of widget ID"). Clicking the common grid's top right dot sets
    /// align_self, never the children's alignment.
    #[test]
    fn alignment_grids_are_apart() {
        let size = [1500.0, 9000.0];
        for kind in [Kind::Container, Kind::Stack, Kind::Image] {
            let mut node = Node::new(kind);
            *node.props.align_mut() = Align9 { x: 1, y: 0 };
            node.props.form_mut().image_align = Align9 { x: 1, y: 0 };
            let id = node.id;
            let shapes = fingerprint_selected(node.clone(), id, &[]);
            assert!(!shapes.contains("widget ID"), "{kind:?}\n{shapes}");
            // The common grid comes first: centred (empty fields) as align_self is unset.
            let grid = shapes.lines().find(|l| l.starts_with("rect ") && l.contains(" 95 95 ")).expect("the grid");
            let v: Vec<f32> = grid.split(' ').skip(1).take(2).map(|x| x.parse().unwrap()).collect();
            let ctx = egui::Context::default();
            let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
            app.screenshot = None;
            let mut project = Project::blank("Panels");
            declare_bound_variables(&mut project, &node);
        project.pages[0].root.children.push(node);
            app.open_project(project, None);
            app.left = LeftTab::Pages;
            app.selected = Some(id);
            app.right = RightTab::Properties;
            crate::audit::ui_test::frame(&ctx, &mut app, size, vec![]);
            crate::audit::ui_test::click_at(&ctx, &mut app, size, egui::pos2(v[0] + 47.5 + 29.0, v[1] + 47.5 - 29.0));
            let p = props(&app, id);
            assert_eq!((p.spec.get("align_self").map(String::as_str), p.align(), p.form().image_align), (Some("1,-1"), Align9 { x: 1, y: 0 }, Align9 { x: 1, y: 0 }), "{kind:?}");
        }
    }

    /// Selecting a CircleImage whose height differs from its width (the agent, an import) and drawing its panel
    /// leaves the project as it is.
    #[test]
    fn drawing_a_circle_panel_changes_nothing() {
        let size = [1500.0, 9000.0];
        let mut node = Node::new(Kind::CircleImage);
        node.props.width = 80.0;
        node.props.height = 50.0;
        let id = node.id;
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        let mut project = Project::blank("Panels");
        declare_bound_variables(&mut project, &node);
        project.pages[0].root.children.push(node);
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(id);
        app.right = RightTab::Properties;
        for _ in 0..3 {
            crate::audit::ui_test::frame(&ctx, &mut app, size, vec![]);
        }
        let p = props(&app, id);
        assert_eq!((p.width, p.height), (80.0, 50.0));
    }

    /// A Button's Bold (a theme widget style sets it) shows as Font Weight 600 while no weight is chosen.
    #[test]
    fn a_bold_button_shows_its_weight() {
        let mut node = Node::new(Kind::Button);
        *node.props.bold_mut() = true;
        let id = node.id;
        assert!(fingerprint_selected(node, id, &[]).contains("\"600 - Semi Bold\""));
        // Unset, its theme style's weight (widgets/flutterflow/28-button).
        let node = Node::new(Kind::Button);
        let id = node.id;
        let weight = if crate::model::Theme::default().style(node.props.style()).bold { "600 - Semi Bold" } else { "400 - Normal" };
        assert!(fingerprint_selected(node, id, &[]).contains(&format!("\"{weight}\"")));
    }

    /// A Button's common Padding section shows the padding around it (spec "outer_padding": 4 / 8 / 4 / 8), not
    /// Button Padding (inside it: 16 / 0 / 16 / 0).
    #[test]
    fn a_button_padding_section_is_the_one_around_it() {
        let button = |outer: Option<&str>, inner: [f32; 4]| {
            let mut node = Node::new(Kind::Button);
            node.props.padding = inner;
            if let Some(o) = outer { node.props.spec.insert("outer_padding".into(), o.into()); }
            let id = node.id;
            fingerprint_selected(node, id, &[])
        };
        // The Padding section, up to its "Add Animated Padding".
        let section = |shapes: &str| shapes.split("\"Padding\"").nth(1).and_then(|s| s.split("Add Animated Padding").next()).expect("the Padding section").to_string();
        let plain = section(&button(None, [16.0, 0.0, 16.0, 0.0]));
        assert!(!plain.contains("\"16.0\""), "{plain}");
        let around = section(&button(Some("4,8,4,8"), [16.0, 0.0, 16.0, 0.0]));
        assert!(around.contains("\"8.0\"") && around.contains("\"4.0\"") && !around.contains("\"16.0\""), "{around}");
    }

    /// Drawing the panel of a RichText whose theme style is empty (the agent, an import) shows Body Medium and leaves
    /// the style empty.
    #[test]
    fn drawing_a_rich_text_panel_keeps_its_empty_style() {
        let mut node = Node::new(Kind::RichText);
        *node.props.style_mut() = String::new();
        let id = node.id;
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        let mut project = Project::blank("Panels");
        project.pages[0].root.children.push(node.clone());
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(id);
        app.right = RightTab::Properties;
        for _ in 0..3 {
            crate::audit::ui_test::frame(&ctx, &mut app, [1500.0, 9000.0], vec![]);
        }
        assert_eq!(props(&app, id).style(), "");
        assert!(fingerprint_selected(node, id, &[]).contains("\"Body Medium\""));
    }

    /// A RichTextSpan whose Text, Color and Font Size come from variables (an import, the agent) shows each variable
    /// in its row (with its ⚙ to change or remove it) instead of the value it no longer uses.
    #[test]
    fn a_bound_span_shows_its_variables() {
        let (node, id) = rich_text_span_configurations().into_iter().find(|(name, _, _)| *name == "bound").map(|(_, n, id)| (n, id)).unwrap();
        let shapes = fingerprint_selected(node, id, &[]);
        // Each as FlutterFlow's chip, its description in orange.
        let shown = shapes.lines().filter(|l| l.starts_with("text") && l.contains("df8959ff")).count();
        assert_eq!(shown, 3, "{shapes}");
    }

    /// The fixtures' hand-written ids never meet an id the shared counter gives (`model::NEXT_ID`): with the
    /// RichText around the bound span given the span's id, the panel shown was the RichText's and no row read its
    /// variable (the failure of `a_bound_span_shows_its_variables` under load).
    #[test]
    fn fixture_ids_never_meet_new_ids() {
        // The counter starts at 1 << 32 (model::NEXT_ID under test): the first id given may be that one.
        assert!(crate::model::new_id() >= 1 << 32);
        let (node, id) = rich_text_span_configurations().into_iter().find(|(name, _, _)| *name == "bound").map(|(_, n, id)| (n, id)).unwrap();
        let mut ids = vec![];
        node.walk(&mut |n| ids.push(n.id));
        assert_eq!(ids.iter().filter(|i| **i == id).count(), 1, "{ids:?}");
    }

    /// Clicking in the registry's Text panel changes the Text: italic, centre alignment, Selectable.
    #[test]
    fn panel_edits_reach_the_text() {
        let size = [1500.0, 9000.0];
        let (ctx, mut app, id) = open_text();
        crate::audit::ui_test::click(&ctx, &mut app, size, "\u{e0fb}");
        assert!(props(&app, id).italic());
        crate::audit::ui_test::click(&ctx, &mut app, size, "\u{e182}");
        assert_eq!(props(&app, id).text_align(), TextAlignment::Center);
        // The switch sits at the right end of its row (switch_line); the label itself doesn't toggle.
        let output = crate::audit::ui_test::frame(&ctx, &mut app, size, vec![]);
        fn find(shape: &egui::Shape, label: &str) -> Option<f32> {
            match shape {
                egui::Shape::Text(t) if t.galley.job.text == label => Some(t.pos.y + t.galley.size().y / 2.0),
                egui::Shape::Vec(v) => v.iter().find_map(|s| find(s, label)),
                _ => None,
            }
        }
        let y = output.shapes.iter().find_map(|s| find(&s.shape, "Selectable")).expect("the Selectable row");
        crate::audit::ui_test::click_at(&ctx, &mut app, size, egui::pos2(1475.0, y));
        assert!(props(&app, id).selectable());
    }

    /// Clicking in the registry's TextField panel changes the TextField: italic and centre alignment (text block),
    /// Align Label With Hint and Filled (switches of its sections), Password Field (Additional Properties).
    #[test]
    fn panel_edits_reach_the_text_field() {
        let size = [1500.0, 9000.0];
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        let mut project = Project::blank("Panels");
        let node = Node::new(Kind::TextField);
        let id = node.id;
        declare_bound_variables(&mut project, &node);
        project.pages[0].root.children.push(node);
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(id);
        app.right = RightTab::Properties;
        crate::audit::ui_test::click(&ctx, &mut app, size, "\u{e0fb}");
        assert!(props(&app, id).italic());
        crate::audit::ui_test::click(&ctx, &mut app, size, "\u{e182}");
        assert_eq!(props(&app, id).text_align(), TextAlignment::Center);
        fn find(shape: &egui::Shape, label: &str) -> Option<f32> {
            match shape {
                egui::Shape::Text(t) if t.galley.job.text == label => Some(t.pos.y + t.galley.size().y / 2.0),
                egui::Shape::Vec(v) => v.iter().find_map(|s| find(s, label)),
                _ => None,
            }
        }
        // The switches sit at the right end of their rows.
        for label in ["Align Label With Hint", "Filled", "Password Field"] {
            let output = crate::audit::ui_test::frame(&ctx, &mut app, size, vec![]);
            let y = output.shapes.iter().find_map(|s| find(&s.shape, label)).unwrap_or_else(|| panic!("the {label} row"));
            crate::audit::ui_test::click_at(&ctx, &mut app, size, egui::pos2(1475.0, y));
        }
        let p = props(&app, id);
        assert_eq!((p.text_field().align_label_with_hint, p.text_field().not_filled, p.obscure()), (true, true, true));
    }

    /// The RichText's spans editor and the span's panel, now in the registry's module, still edit the project: "Add
    /// TextSpan" adds a span with the theme's defaults, a span's style button selects it, "Back to RichText" selects
    /// the RichText again.
    #[test]
    fn rich_text_panels_edit_the_spans() {
        let size = [1500.0, 9000.0];
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        let mut project = Project::blank("Panels");
        let mut rich = Node::new(Kind::RichText);
        rich.children.truncate(1);
        let (id, span) = (rich.id, rich.children[0].id);
        project.pages[0].root.children.push(rich);
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(id);
        app.right = RightTab::Properties;
        crate::audit::ui_test::click(&ctx, &mut app, size, "Add TextSpan");
        let rich = app.project.pages[0].root.find(id).unwrap();
        assert_eq!((rich.children.len(), rich.children[1].kind, rich.children[1].props.text().as_str()), (2, Kind::RichTextSpan, "Hello World "));
        assert_eq!(app.selected, Some(id));
        crate::audit::ui_test::click(&ctx, &mut app, size, "\u{e64a}");
        assert_eq!(app.selected, Some(span));
        crate::audit::ui_test::click(&ctx, &mut app, size, "Back to RichText");
        assert_eq!(app.selected, Some(id));
    }

    /// The list tiles' panels edit the project: the Slidable switch makes a ListTile a SlidableListTile with one
    /// action, "Add Action" adds one, the switch turned off makes it a ListTile without actions again; Dense switches.
    #[test]
    fn list_tile_panels_edit_the_tile() {
        let size = [1500.0, 9000.0];
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        let mut project = Project::blank("Panels");
        let tile = Node::new(Kind::ListTile);
        let id = tile.id;
        project.pages[0].root.children.push(tile);
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(id);
        app.right = RightTab::Properties;
        fn find(shape: &egui::Shape, label: &str) -> Option<f32> {
            match shape {
                egui::Shape::Text(t) if t.galley.job.text == label => Some(t.pos.y + t.galley.size().y / 2.0),
                egui::Shape::Vec(v) => v.iter().find_map(|s| find(s, label)),
                _ => None,
            }
        }
        let mut switch = |app: &mut FlowApp, label: &str| {
            let output = crate::audit::ui_test::frame(&ctx, app, size, vec![]);
            let y = output.shapes.iter().find_map(|s| find(&s.shape, label)).unwrap_or_else(|| panic!("the {label} row"));
            crate::audit::ui_test::click_at(&ctx, app, size, egui::pos2(1475.0, y));
        };
        switch(&mut app, "Dense");
        assert!(app.project.pages[0].root.find(id).unwrap().props.list_tile().dense);
        switch(&mut app, "Slidable");
        let tile = app.project.pages[0].root.find(id).unwrap();
        assert_eq!((tile.kind, tile.children.len(), tile.children[0].kind), (Kind::SlidableListTile, 1, Kind::SlidableActionWidget));
        crate::audit::ui_test::click(&ctx, &mut app, size, "Add Action");
        assert_eq!(app.project.pages[0].root.find(id).unwrap().children.len(), 2);
        switch(&mut app, "Slidable");
        let tile = app.project.pages[0].root.find(id).unwrap();
        assert_eq!((tile.kind, tile.children.len()), (Kind::ListTile, 0));
    }

    /// TextField shared its panel code with Text: its own reference shows the move left it as it was.
    fn text_field_configurations() -> Vec<(&'static str, Node)> {
        let field = |f: fn(&mut WidgetProps)| { let mut n = Node::new(Kind::TextField); n.id = 4243; f(&mut n.props); n };
        vec![
            ("plain", field(|_| {})),
            ("styled", field(|p| { *p.font_size_mut() = 18.0; p.button_mut().font_weight = 500; *p.italic_mut() = true; *p.text_align_mut() = TextAlignment::End; p.button_mut().text_shadows = vec![[1.0, 1.0, 2.0]]; *p.text_overflow_mut() = Some(TextOverflowMode::Fade); })),
        ]
    }

    /// A TextField with its Additional Properties fields (`inspector.widget_fields`) set.
    fn text_field_with(f: impl FnOnce(&mut Node)) -> Node {
        let mut n = Node::new(Kind::TextField);
        n.id = 4243;
        f(&mut n);
        n
    }

    fn field_input(n: &mut Node, entries: &[(&str, VarType, &str)]) {
        for (key, ty, value) in entries {
            n.inspector.widget_fields.insert((*key).into(), crate::bindings::Input::literal(*ty, *value));
        }
    }

    /// The TextField panel before it moved to the registry (phase 4), in every state: label, hint and initial value;
    /// the custom label / hint / error styles; each border type with the decoration rows changed; the text block
    /// styled; a fixed width with Min / Max Lines; the Icon Properties section (folded by default) opened, empty and
    /// with a prefix icon; the password field, its eye icon and keyboard traversal (with a focus border); the
    /// Additional Properties (keyboard type, capitalization, submit type, autofill, max length and its counter, mask,
    /// filter, clear icon, read only, disabled, autofocus, cursor colour); the ⚙ rows from variables.
    fn text_field_more_configurations() -> Vec<(&'static str, Node, &'static [&'static str])> {
        vec![
            ("label_hint", text_field_with(|n| {
                *n.props.label_mut() = "Email".into();
                *n.props.hint_mut() = "you@example.com".into();
                n.props.text_field_mut().initial_value = "Marie".into();
                n.props.text_field_mut().align_label_with_hint = true;
            }), &[]),
            ("custom_styles", text_field_with(|n| {
                spec(&mut n.props, &[("label.custom", "true"), ("label.style", "Title Small"), ("label.size", "12"), ("label.color", "Primary"),
                    ("hint.custom", "true"), ("hint.style", "Body Small"), ("hint.size", "11.5"), ("hint.color", "#e53935ff"),
                    ("error.custom", "true"), ("error.style", "Label Small"), ("error.size", ""), ("error.color", "")]);
            }), &[]),
            ("underline", text_field_with(|n| {
                let tf = n.props.text_field_mut();
                tf.border_type = "Underline".into();
                tf.not_filled = true;
                tf.focus_border_color = ColorRef::theme("Primary");
                tf.error_border_color = ColorRef::theme("Error");
                tf.hover_color = ColorRef::Custom([0x11, 0x22, 0x33, 0x80]);
                tf.content_padding = [8.0, 4.0, 8.0, 4.0];
                tf.dense = true;
                *n.props.border_color_mut() = ColorRef::theme("Secondary");
                *n.props.fill_mut() = ColorRef::None;
                *n.props.border_width_mut() = 1.0;
                *n.props.radius_mut() = 0.0;
            }), &[]),
            ("no_border", text_field_with(|n| { n.props.text_field_mut().border_type = "None".into(); n.props.text_field_mut().error_border_color = ColorRef::Custom([0xE5, 0x39, 0x35, 0xFF]); }), &[]),
            ("outline_chosen", text_field_with(|n| n.props.text_field_mut().border_type = "Outline".into()), &[]),
            ("text_block", text_field_with(|n| { styled_text_block(&mut n.props); n.props.button_mut().strikethrough = true; n.props.button_mut().line_height = 0.0; }), &[]),
            ("lines_width", text_field_with(|n| {
                n.props.width_mode = SizeMode::Fixed;
                n.props.width = 240.0;
                field_input(n, &[("minLines", VarType::Integer, "2"), ("maxLines", VarType::Integer, "5")]);
            }), &[]),
            ("prefix_icon", text_field_with(|n| *n.props.icon_mut() = "email".into()), &["Icon Properties"]),
            // A new TextField's icon is "star", which the export reads as none.
            ("default_icon", text_field_with(|n| *n.props.icon_mut() = "star".into()), &["Icon Properties"]),
            ("no_icon", text_field_with(|n| n.props.icon_mut().clear()), &["Icon Properties"]),
            ("password", text_field_with(|n| *n.props.obscure_mut() = true), &[]),
            ("password_toggle", text_field_with(|n| { *n.props.obscure_mut() = true; *n.props.password_toggle_mut() = true; }), &[]),
            ("password_no_traversal", text_field_with(|n| { *n.props.obscure_mut() = true; *n.props.password_toggle_mut() = true; *n.props.password_icon_traversal_mut() = false; }), &[]),
            ("password_focus_border", text_field_with(|n| {
                *n.props.obscure_mut() = true;
                *n.props.password_toggle_mut() = true;
                n.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: Some(2.0), color: ColorRef::theme("Primary"), radius: 8.0, ..Default::default() });
            }), &[]),
            ("keyboard", text_field_with(|n| field_input(n, &[("keyboardType", VarType::String, "emailAddress"), ("textCapitalization", VarType::String, "words"),
                ("textInputAction", VarType::String, "next"), ("autocomplete", VarType::Boolean, "true"), ("autofillHints", VarType::String, "AutofillHints.email")])), &[]),
            ("max_length", text_field_with(|n| field_input(n, &[("maxLength", VarType::Integer, "20"), ("maxLengthEnforcement", VarType::String, "enforced"), ("hideCounter", VarType::Boolean, "true")])), &[]),
            ("mask_filter", text_field_with(|n| field_input(n, &[("mask", VarType::String, "(###) ###-####"), ("filter", VarType::String, "[0-9]"), ("showClearIcon", VarType::Boolean, "true"),
                ("readOnly", VarType::Boolean, "true"), ("cursorColor", VarType::Color, "Primary")])), &[]),
            ("disabled_autofocus", text_field_with(|n| field_input(n, &[("enabled", VarType::Boolean, "false"), ("autofocus", VarType::Boolean, "true"), ("enableInteractiveSelection", VarType::Boolean, "false")])), &[]),
            ("bound", text_field_with(|n| {
                spec(&mut n.props, &[("label.custom", "true"), ("hint.custom", "true"), ("error.custom", "true")]);
                for (key, ty) in [("value", "Double"), ("width", "Double"), ("font_size", "Double"), ("color", "Color"), ("line_height", "Double"), ("letter_spacing", "Double"),
                    ("hint", "String"), ("label", "String"), ("label.size", "Double"), ("label.color", "Color"), ("hint.size", "Double"), ("hint.color", "Color"), ("error.size", "Double"),
                    ("error.color", "Color"), ("border_color", "Color"), ("fill", "Color"), ("border_width", "Double"), ("radius", "Double"), ("focus_border_color", "Color")] {
                    bind(&mut n.props, key, ty);
                }
            }), &["Icon Properties"]),
        ]
    }

    #[test]
    fn panel_fingerprint_text_field() {
        let mut all: Vec<(&'static str, Node, u64, &'static [&'static str])> = text_field_configurations().into_iter().map(|(name, node)| { let id = node.id; (name, node, id, &[] as &[&str]) }).collect();
        all.extend(text_field_more_configurations().into_iter().map(|(name, node, clicks)| { let id = node.id; (name, node, id, clicks) }));
        compare_clicked("textfield", all);
    }

    #[test]
    fn panel_fingerprint_text() {
        compare("text", text_configurations());
    }

    fn node(kind: Kind, f: impl FnOnce(&mut WidgetProps)) -> Node {
        let mut n = Node::new(kind);
        n.id = 4244;
        f(&mut n.props);
        n
    }

    fn bind(p: &mut WidgetProps, key: &str, ty: &str) {
        p.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap());
    }

    /// The Divider panel: new, every setting changed, Height and Color from variables.
    fn divider_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::Divider, |_| {})),
            ("styled", node(Kind::Divider, |p| {
                *p.color_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
                *p.border_width_mut() = 4.0;
                p.height = 12.0;
                p.form_mut().line_width = Some(200.0);
                p.form_mut().indent = Some(8.0);
                p.form_mut().end_indent = Some(16.5);
            })),
            ("bound", node(Kind::Divider, |p| { bind(p, "height", "Double"); bind(p, "color", "Color"); })),
        ]
    }

    /// The VerticalDivider panel: new, every setting changed, Height and Thickness from variables.
    fn vertical_divider_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::VerticalDivider, |_| {})),
            ("styled", node(Kind::VerticalDivider, |p| {
                *p.color_mut() = ColorRef::theme("Primary");
                *p.border_width_mut() = 3.0;
                p.height = 60.0;
                p.form_mut().line_width = Some(20.0);
                p.form_mut().indent = Some(4.0);
                p.form_mut().end_indent = Some(6.0);
            })),
            ("bound", node(Kind::VerticalDivider, |p| { bind(p, "height", "Double"); bind(p, "border_width", "Double"); })),
        ]
    }

    /// The Spacer panel: new, an imported flex 0 (shown as 1), flex 3, Flex from a variable.
    fn spacer_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::Spacer, |_| {})),
            ("flex_zero", node(Kind::Spacer, |p| p.flex = 0)),
            ("flex_three", node(Kind::Spacer, |p| p.flex = 3)),
            ("bound", node(Kind::Spacer, |p| bind(p, "flex", "Integer"))),
        ]
    }

    /// The Wrap panel: new, every setting changed, an imported value its dropdown doesn't list, Spacing from a
    /// variable.
    fn wrap_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::Wrap, |_| {})),
            ("styled", node(Kind::Wrap, |p| {
                *p.spacing_mut() = 12.5;
                p.form_mut().run_spacing = 4.0;
                p.form_mut().wrap_vertical = true;
                p.form_mut().wrap_alignment = "Space Between".into();
                p.form_mut().run_alignment = "Center".into();
                p.form_mut().wrap_cross = "End".into();
                p.form_mut().vertical_up = true;
                p.form_mut().clip = "Anti Alias With Save Layer".into();
            })),
            ("zero_spacing", node(Kind::Wrap, |p| { *p.spacing_mut() = 0.0; p.form_mut().wrap_alignment = "Space Evenly".into(); p.form_mut().clip = "Hard Edge".into(); })),
            ("bound", node(Kind::Wrap, |p| bind(p, "spacing", "Double"))),
        ]
    }

    /// The Stack panel: new, a fixed and an infinite size with the children at the bottom end, a % width with the
    /// children centred (empty X / Y), Width and Height from variables.
    fn stack_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::Stack, |_| {})),
            ("styled", node(Kind::Stack, |p| {
                p.width_mode = SizeMode::Fixed;
                p.width = 200.0;
                p.height_mode = SizeMode::Fill;
                *p.align_mut() = Align9 { x: 1, y: 1 };
            })),
            ("centered_percent", node(Kind::Stack, |p| {
                p.width_mode = SizeMode::Fixed;
                p.width = 50.0;
                p.spec.insert("width_unit".into(), "%".into());
                *p.align_mut() = Align9::CENTER;
            })),
            ("bound", node(Kind::Stack, |p| { bind(p, "width", "Double"); bind(p, "height", "Double"); })),
        ]
    }

    /// The Container panel in each of its states: new; fill and border colours; the gradient; a border on some
    /// sides, dashed; each corner its own radius; a shadow; a background image (open); a circle; fixed, % and ∞
    /// sizes with min / max limits; clip, animation and the safe area on some edges; variables on Fill Color,
    /// Border Width, a corner, Gradient To and Min W.
    fn container_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::Container, |_| {})),
            ("colors", node(Kind::Container, |p| {
                *p.fill_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
                *p.border_color_mut() = ColorRef::theme("Primary");
            })),
            ("gradient", node(Kind::Container, |p| {
                *p.gradient_mut() = true;
                *p.gradient_to_mut() = ColorRef::theme("Secondary");
            })),
            ("border", node(Kind::Container, |p| {
                *p.border_width_mut() = 2.5;
                *p.border_color_mut() = ColorRef::Custom([0x22, 0x33, 0x44, 0xFF]);
                p.container_mut().border_style = "Dashed".into();
                p.container_mut().border_sides = [true, false, true, false];
            })),
            ("corners", node(Kind::Container, |p| {
                *p.radius_mut() = 16.0;
                p.spec.insert("radii".into(), "4,8,12,16".into());
            })),
            ("radius", node(Kind::Container, |p| *p.radius_mut() = 12.0)),
            ("shadow", node(Kind::Container, |p| { *p.elevation_mut() = 3.0; p.container_mut().box_shadow = true; })),
            ("image", node(Kind::Container, |p| p.container_mut().background_image = "assets/images/photo.png".into())),
            ("circle", node(Kind::Container, |p| *p.circular_mut() = true)),
            ("sizes", node(Kind::Container, |p| {
                p.width_mode = SizeMode::Fixed;
                p.width = 50.0;
                p.spec.insert("width_unit".into(), "%".into());
                p.height_mode = SizeMode::Fill;
                p.container_mut().min_width = 40.0;
                p.container_mut().min_height = 25.0;
                p.spec.insert("min_height_unit".into(), "%".into());
                p.container_mut().max_width = f32::INFINITY;
                p.container_mut().max_height = 300.0;
            })),
            ("auto_size", node(Kind::Container, |p| { p.width_mode = SizeMode::Auto; p.height_mode = SizeMode::Auto; })),
            ("switches", node(Kind::Container, |p| {
                p.container_mut().clip = true;
                p.container_mut().implicit_animated = true;
                p.container_mut().safe_area = true;
                p.spec.insert("safe_edges".into(), "1,0,1,1".into());
                *p.align_mut() = Align9 { x: 1, y: 0 };
            })),
            ("safe_area_all", node(Kind::Container, |p| p.container_mut().safe_area = true)),
            ("bound", node(Kind::Container, |p| {
                bind(p, "fill", "Color");
                bind(p, "border_width", "Double");
                bind(p, "radius_tl", "Double");
                bind(p, "min_width", "Double");
                bind(p, "width", "Double");
            })),
            ("bound_gradient", node(Kind::Container, |p| { *p.gradient_mut() = true; bind(p, "gradient_to", "Color"); bind(p, "elevation", "Double"); bind(p, "radius", "Double"); })),
        ]
    }

    /// A Row, Column or Flex with two Text children, changed by `f` (props, Additional Properties fields, generated
    /// children).
    fn layout(kind: Kind, f: impl FnOnce(&mut Node)) -> Node {
        let mut n = Node::new(kind);
        n.id = 4245;
        n.children = vec![Node::new(Kind::Text), Node::new(Kind::Text)];
        f(&mut n);
        n
    }

    fn min_size(n: &mut Node) {
        n.inspector.widget_fields.insert("mainAxisSize".into(), crate::bindings::Input::literal(VarType::String, "min"));
    }

    /// Children generated from a list (Generate Dynamic Children).
    fn generated(n: &mut Node) {
        let mut value = crate::bindings::Binding::new(crate::bindings::Source::AppState, "names");
        value.ty = Some(VarType::String);
        n.inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: "name".into(), value: Some(value), max_items: 0 });
    }

    /// Variables on Main Axis Size, Main / Cross Axis Alignment, Items Spacing, Start / End Spacing.
    fn bind_layout(p: &mut WidgetProps) {
        bind(p, "main_axis_size", "String");
        bind(p, "main_axis", "String");
        bind(p, "cross_axis", "String");
        bind(p, "spacing", "Double");
        bind(p, "start_spacing", "Double");
        bind(p, "end_spacing", "Double");
    }

    /// The Row panel: new; minimum size, space between, stretch, spacing and intrinsic height; scrollable with
    /// physics and Apply to Start & End; Start / End Spacing; variables; generated children; a flex child.
    fn row_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", layout(Kind::Row, |_| {})),
            ("aligned", layout(Kind::Row, |n| {
                min_size(n);
                *n.props.main_axis_mut() = MainAxis::SpaceBetween;
                *n.props.cross_axis_mut() = CrossAxis::Stretch;
                *n.props.spacing_mut() = 12.0;
                n.props.scroll_mut().intrinsic = true;
            })),
            ("scrollable", layout(Kind::Row, |n| {
                n.props.scroll_mut().scrollable = true;
                n.props.scroll_mut().physics = ScrollPhysics::Bouncing;
                n.props.list_view_mut().apply_to_start_end = true;
                *n.props.spacing_mut() = 4.5;
            })),
            ("edges", layout(Kind::Row, |n| { n.props.list_view_mut().start_spacing = Some(8.0); n.props.list_view_mut().end_spacing = Some(4.5); })),
            ("bound", layout(Kind::Row, |n| bind_layout(&mut n.props))),
            ("generated", layout(Kind::Row, generated)),
            ("flex_child", layout(Kind::Row, |n| n.children[0].props.flex = 1)),
        ]
    }

    /// The Column panel: new; minimum size, end, centre and intrinsic width; scrollable and primary with physics;
    /// scrollable not primary; Start / End Spacing; variables; generated children.
    fn column_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", layout(Kind::Column, |_| {})),
            ("aligned", layout(Kind::Column, |n| {
                min_size(n);
                *n.props.main_axis_mut() = MainAxis::End;
                *n.props.cross_axis_mut() = CrossAxis::Center;
                *n.props.spacing_mut() = 6.0;
                n.props.scroll_mut().intrinsic = true;
            })),
            ("scrollable_primary", layout(Kind::Column, |n| {
                n.props.scroll_mut().scrollable = true;
                n.props.scroll_mut().physics = ScrollPhysics::Clamping;
            })),
            ("scrollable_not_primary", layout(Kind::Column, |n| {
                n.props.scroll_mut().scrollable = true;
                n.props.scroll_mut().primary = false;
                n.props.scroll_mut().physics = ScrollPhysics::Never;
                n.props.list_view_mut().apply_to_start_end = true;
            })),
            ("edges", layout(Kind::Column, |n| { n.props.list_view_mut().start_spacing = Some(16.0); *n.props.main_axis_mut() = MainAxis::SpaceEvenly; })),
            ("bound", layout(Kind::Column, |n| bind_layout(&mut n.props))),
            ("generated", layout(Kind::Column, generated)),
        ]
    }

    /// The Flex panel: new (vertical); horizontal with minimum size, space evenly, end and spacing; scrollable
    /// horizontal with physics and Apply to Start & End; Start / End Spacing; Is Horizontal and the others from
    /// variables; intrinsic size set (the panel doesn't show it); generated children.
    fn flex_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", layout(Kind::Flex, |_| {})),
            ("horizontal", layout(Kind::Flex, |n| {
                *n.props.flex_horizontal_mut() = true;
                min_size(n);
                *n.props.main_axis_mut() = MainAxis::SpaceEvenly;
                *n.props.cross_axis_mut() = CrossAxis::End;
                *n.props.spacing_mut() = 6.0;
            })),
            ("scrollable", layout(Kind::Flex, |n| {
                *n.props.flex_horizontal_mut() = true;
                n.props.scroll_mut().scrollable = true;
                n.props.scroll_mut().physics = ScrollPhysics::Always;
                n.props.list_view_mut().apply_to_start_end = true;
            })),
            ("edges", layout(Kind::Flex, |n| { n.props.list_view_mut().start_spacing = Some(2.0); n.props.list_view_mut().end_spacing = Some(3.0); })),
            ("bound", layout(Kind::Flex, |n| { bind(&mut n.props, "flex_horizontal", "Boolean"); bind_layout(&mut n.props); })),
            ("intrinsic", layout(Kind::Flex, |n| n.props.scroll_mut().intrinsic = true)),
            ("generated", layout(Kind::Flex, generated)),
        ]
    }

    /// A ListView with two Text children, changed by `f`.
    fn list(f: impl FnOnce(&mut Node)) -> Node {
        let mut n = Node::new(Kind::ListView);
        n.id = 4246;
        n.children = vec![Node::new(Kind::Text), Node::new(Kind::Text)];
        f(&mut n);
        n
    }

    /// An Additional Properties field of the list (Axis, Shrink Wrap, Primary, Reverse, Scroll Physics).
    fn list_field(n: &mut Node, key: &str, ty: VarType, value: &str) {
        n.inspector.widget_fields.insert(key.into(), crate::bindings::Input::literal(ty, value));
    }

    /// A list generated from a variable (one Text template), reorderable with `handle`.
    fn reorderable(n: &mut Node, handle: DragHandle, component: u64) {
        n.children.truncate(1);
        generated(n);
        n.props.list_view_mut().reorderable = true;
        n.props.list_view_mut().drag_handle = handle;
        n.props.list_view_mut().drag_component = component;
    }

    /// The ListView panel before it moved to the registry (phase 4): new; horizontal with spacing applied to the
    /// start and end; Shrink Wrap off, Primary, Reverse and a physics with Start / End Spacing; a component separator
    /// with its size; a component separator without a component; Start at End; Start at End locked by a Scroll To Index
    /// action; reorderable with each drag handle (the custom one with and without its component); reorderable over a
    /// component separator (the separator disabled); generated children; infinite scroll (Reorderable disabled) and
    /// infinite scroll already reorderable; Items / Start / End Spacing and the separator's Width / Height from
    /// variables.
    fn list_view_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", list(|_| {})),
            ("horizontal", list(|n| {
                list_field(n, "scrollDirection", VarType::String, "horizontal");
                *n.props.spacing_mut() = 12.0;
                n.props.list_view_mut().apply_to_start_end = true;
            })),
            ("scroll_fields", list(|n| {
                list_field(n, "shrinkWrap", VarType::Boolean, "false");
                list_field(n, "primary", VarType::Boolean, "true");
                list_field(n, "reverse", VarType::Boolean, "true");
                list_field(n, "physics", VarType::String, "BouncingScrollPhysics");
                n.props.list_view_mut().start_spacing = Some(8.0);
                n.props.list_view_mut().end_spacing = Some(4.5);
            })),
            ("separator", list(|n| {
                let lv = n.props.list_view_mut();
                lv.separator = SeparatorType::Component;
                lv.separator_component = 4301;
                lv.separator_width = Some(20.0);
                lv.separator_height = Some(12.0);
            })),
            ("separator_unset", list(|n| n.props.list_view_mut().separator = SeparatorType::Component)),
            ("start_at_end", list(|n| n.props.list_view_mut().start_at_end = true)),
            ("start_at_end_locked", list(|n| {
                n.children.truncate(1);
                generated(n);
                let mut call = crate::actions::new_call(crate::actions::def("scroll_to_index").unwrap());
                call.params.insert("widget".into(), n.id.to_string());
                n.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::Do(call)] });
            })),
            ("reorderable_default", list(|n| reorderable(n, DragHandle::Default, 0))),
            ("reorderable_entire_item", list(|n| reorderable(n, DragHandle::EntireItem, 0))),
            ("reorderable_custom", list(|n| reorderable(n, DragHandle::Custom, 4302))),
            ("reorderable_custom_unset", list(|n| reorderable(n, DragHandle::Custom, 0))),
            ("reorderable_separator", list(|n| {
                reorderable(n, DragHandle::Default, 0);
                n.props.list_view_mut().separator = SeparatorType::Component;
                n.props.list_view_mut().separator_component = 4301;
            })),
            ("generated", list(|n| { n.children.truncate(1); generated(n); })),
            ("infinite_scroll", list(|n| {
                n.children.truncate(1);
                generated(n);
                n.inspector.backend = Some(crate::inspector::BackendQuery { infinite_scroll: true, ..Default::default() });
            })),
            ("infinite_scroll_reorderable", list(|n| {
                reorderable(n, DragHandle::EntireItem, 0);
                n.inspector.backend = Some(crate::inspector::BackendQuery { infinite_scroll: true, ..Default::default() });
            })),
            ("bound", list(|n| {
                n.props.list_view_mut().separator = SeparatorType::Component;
                n.props.list_view_mut().separator_component = 4301;
                for (key, ty) in [("spacing", "Double"), ("start_spacing", "Double"), ("end_spacing", "Double"), ("width", "Double"), ("height", "Double")] {
                    bind(&mut n.props, key, ty);
                }
            })),
        ]
    }

    /// The ListView's Empty List Widget section (folded by default, opened by a click): off; a component with its size
    /// and centred; an image shown in the UI Builder.
    fn list_view_empty_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        let configs = vec![
            ("empty_off", list(|n| { n.children.truncate(1); generated(n); })),
            ("empty_component", list(|n| {
                n.children.truncate(1);
                generated(n);
                let lv = n.props.list_view_mut();
                lv.show_empty = true;
                lv.empty_kind = "Component".into();
                lv.empty_component = 4303;
                lv.empty_width = Some(200.0);
                lv.empty_height = Some(120.5);
                lv.empty_center = true;
            })),
            ("empty_image", list(|n| {
                n.children.truncate(1);
                generated(n);
                let lv = n.props.list_view_mut();
                lv.show_empty = true;
                lv.empty_kind = "Image".into();
                lv.empty_image = "assets/images/empty.png".into();
                lv.empty_view_in_builder = true;
                lv.empty_height = Some(80.0);
            })),
        ];
        configs.into_iter().map(|(name, node)| { let id = node.id; (name, node, id, &["Empty List Widget"] as &[&str]) }).collect()
    }

    /// Clicking in the ListView panel changes the list: Apply to Start & End, Start at End, Reorderable, Shrink Wrap.
    #[test]
    fn list_view_panel_edits_the_list() {
        let size = [1500.0, 9000.0];
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        let mut project = Project::blank("Panels");
        let mut node = list(|n| { n.children.truncate(1); generated(n); });
        node.id = crate::model::new_id();
        let id = node.id;
        declare_bound_variables(&mut project, &node);
        project.pages[0].root.children.push(node);
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(id);
        app.right = RightTab::Properties;
        fn find(shape: &egui::Shape, label: &str) -> Option<f32> {
            match shape {
                egui::Shape::Text(t) if t.galley.job.text == label => Some(t.pos.y + t.galley.size().y / 2.0),
                egui::Shape::Vec(v) => v.iter().find_map(|s| find(s, label)),
                _ => None,
            }
        }
        // The switches sit at the right end of their rows.
        let mut click = |app: &mut FlowApp, label: &str| {
            let output = crate::audit::ui_test::frame(&ctx, app, size, vec![]);
            let y = output.shapes.iter().find_map(|s| find(&s.shape, label)).unwrap_or_else(|| panic!("the {label} row"));
            crate::audit::ui_test::click_at(&ctx, app, size, egui::pos2(1475.0, y));
        };
        for label in ["Apply to Start & End", "Start at End", "Reorderable"] { click(&mut app, label); }
        let n = app.project.pages[0].root.find(id).unwrap();
        let lv = n.props.list_view();
        assert_eq!((lv.apply_to_start_end, lv.start_at_end, lv.reorderable), (true, true, true));
        // Reorderable shows the drag handle.
        let output = crate::audit::ui_test::frame(&ctx, &mut app, size, vec![]);
        assert!(output.shapes.iter().any(|s| find(&s.shape, "Drag Handle").is_some()));
        // In the page's Column, Shrink Wrap stays on (off, the list would take an unbounded height: layout_props, the
        // page selected as in the original, 07-listview/05).
        click(&mut app, "Shrink Wrap");
        let n = app.project.pages[0].root.find(id).unwrap();
        assert_eq!(n.inspector.widget_fields.get("shrinkWrap").map(|i| i.value.as_str()), Some("true"));
        assert_ne!(app.selected, Some(id));
    }

    /// A GridView or StaggeredView with two Text children, changed by `f`.
    fn grid(kind: Kind, f: impl FnOnce(&mut Node)) -> Node {
        let mut n = Node::new(kind);
        n.id = 4247;
        n.children = vec![Node::new(Kind::Text), Node::new(Kind::Text)];
        f(&mut n);
        n
    }

    /// An Additional Properties field set from a variable (Shrink Wrap ⚙, Primary ⚙ of a GridView).
    fn bound_field(n: &mut Node, key: &str) {
        let mut input = crate::bindings::Input::literal(VarType::Boolean, "true");
        input.variable = Some(Box::new(serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": "Boolean" })).unwrap()));
        n.inspector.widget_fields.insert(key.into(), input);
    }

    /// The GridView panel before it moved to the registry (phase 4): new; horizontal; Cross Axis Count, the spacings,
    /// Child Aspect Ratio and Start / End Spacing set; Shrink Wrap off, Primary and a physics; every number, Is
    /// Horizontal, Shrink Wrap and Primary from variables; Main Axis Spacing unset with another Cross Axis Spacing (it
    /// shows the cross one); generated children; infinite scroll.
    fn grid_view_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", grid(Kind::GridView, |_| {})),
            ("horizontal", grid(Kind::GridView, |n| list_field(n, "scrollDirection", VarType::String, "horizontal"))),
            ("numbers", grid(Kind::GridView, |n| {
                *n.props.columns_mut() = 3;
                *n.props.spacing_mut() = 4.5;
                n.props.form_mut().main_spacing = Some(6.0);
                *n.props.aspect_mut() = 1.5;
                n.props.list_view_mut().start_spacing = Some(8.0);
                n.props.list_view_mut().end_spacing = Some(0.0);
            })),
            ("main_unset", grid(Kind::GridView, |n| { *n.props.spacing_mut() = 12.0; n.props.form_mut().main_spacing = None; })),
            ("scroll_fields", grid(Kind::GridView, |n| {
                list_field(n, "shrinkWrap", VarType::Boolean, "false");
                list_field(n, "primary", VarType::Boolean, "true");
                list_field(n, "physics", VarType::String, "BouncingScrollPhysics");
            })),
            ("bound", grid(Kind::GridView, |n| {
                bind(&mut n.props, "columns", "Integer");
                for key in ["spacing", "main_spacing", "aspect", "start_spacing", "end_spacing"] {
                    bind(&mut n.props, key, "Double");
                }
                bind(&mut n.props, "scroll_horizontal", "Boolean");
                bound_field(n, "shrinkWrap");
                bound_field(n, "primary");
            })),
            ("generated", grid(Kind::GridView, |n| { n.children.truncate(1); generated(n); })),
            ("infinite_scroll", grid(Kind::GridView, |n| {
                n.children.truncate(1);
                generated(n);
                n.inspector.backend = Some(crate::inspector::BackendQuery { infinite_scroll: true, ..Default::default() });
            })),
        ]
    }

    /// The StaggeredView panel before it moved to the registry (phase 4): new (as the palette adds it, and bare);
    /// Cross Axis Count, the spacings and Start / End Spacing set, Shrink Wrap on and not scrollable; Shrink Wrap and
    /// Scrollable written back to their defaults; Main Axis Spacing unset with another Cross Axis Spacing; every
    /// number from a variable; generated children.
    fn staggered_view_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", grid(Kind::StaggeredView, |n| (crate::widgets::spec(Kind::StaggeredView).unwrap().new)(&mut n.props))),
            ("bare", grid(Kind::StaggeredView, |_| {})),
            ("styled", grid(Kind::StaggeredView, |n| {
                *n.props.columns_mut() = 3;
                *n.props.spacing_mut() = 4.5;
                n.props.form_mut().main_spacing = Some(6.0);
                n.props.list_view_mut().start_spacing = Some(8.0);
                n.props.list_view_mut().end_spacing = Some(2.5);
                n.props.spec.insert("shrink_wrap".into(), "true".into());
                n.props.spec.insert("scrollable".into(), "false".into());
            })),
            ("written_defaults", grid(Kind::StaggeredView, |n| {
                n.props.spec.insert("shrink_wrap".into(), "false".into());
                n.props.spec.insert("scrollable".into(), "true".into());
            })),
            ("main_unset", grid(Kind::StaggeredView, |n| { *n.props.columns_mut() = 2; *n.props.spacing_mut() = 12.0; })),
            ("bound", grid(Kind::StaggeredView, |n| {
                bind(&mut n.props, "cross_axis_count", "Integer");
                for key in ["cross_axis_spacing", "main_axis_spacing", "start_spacing", "end_spacing"] {
                    bind(&mut n.props, key, "Double");
                }
            })),
            ("generated", grid(Kind::StaggeredView, |n| { n.children.truncate(1); generated(n); })),
        ]
    }

    /// Clicking in the GridView and StaggeredView panels changes them: Shrink Wrap and Primary (GridView's Additional
    /// Properties fields), Shrink Wrap (StaggeredView's spec entry).
    #[test]
    fn grid_panels_edit_the_grids() {
        let size = [1500.0, 9000.0];
        fn find(shape: &egui::Shape, label: &str) -> Option<f32> {
            match shape {
                egui::Shape::Text(t) if t.galley.job.text == label => Some(t.pos.y + t.galley.size().y / 2.0),
                egui::Shape::Vec(v) => v.iter().find_map(|s| find(s, label)),
                _ => None,
            }
        }
        for (kind, labels) in [(Kind::GridView, &["Shrink Wrap", "Primary"][..]), (Kind::StaggeredView, &["Shrink Wrap"][..])] {
            let ctx = egui::Context::default();
            let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
            app.screenshot = None;
            let mut project = Project::blank("Panels");
            let mut node = grid(kind, |_| {});
            // As the palette drops it (08-gridview: Shrink Wrap off, Primary on).
            crate::widgets::palette_defaults(&mut node);
            node.id = crate::model::new_id();
            let id = node.id;
            declare_bound_variables(&mut project, &node);
        project.pages[0].root.children.push(node);
            app.open_project(project, None);
            app.left = LeftTab::Pages;
            app.selected = Some(id);
            app.right = RightTab::Properties;
            // The switches sit at the right end of their rows.
            for label in labels {
                let output = crate::audit::ui_test::frame(&ctx, &mut app, size, vec![]);
                let y = output.shapes.iter().find_map(|s| find(&s.shape, label)).unwrap_or_else(|| panic!("the {label} row"));
                crate::audit::ui_test::click_at(&ctx, &mut app, size, egui::pos2(1475.0, y));
            }
            let n = app.project.pages[0].root.find(id).unwrap();
            if kind == Kind::GridView {
                // Each click turns its switch over (08-gridview/05, 06).
                assert_eq!(n.inspector.widget_fields.get("shrinkWrap").map(|i| i.value.as_str()), Some("true"));
                assert_eq!(n.inspector.widget_fields.get("primary").map(|i| i.value.as_str()), Some("false"));
            } else {
                assert_eq!(n.props.spec.get("shrink_wrap").map(String::as_str), Some("true"));
            }
        }
    }

    /// A Paginated Data Table (three headers, three cells as new) changed by `f`, its children numbered from 4291
    /// (headers first, their labels from 4391).
    fn table(f: impl FnOnce(&mut Node)) -> Node {
        let mut n = Node::new(Kind::PaginatedDataTable);
        n.id = 4248;
        f(&mut n);
        for (i, c) in n.children.iter_mut().enumerate() {
            c.id = 4291 + i as u64;
            for (j, label) in c.children.iter_mut().enumerate() { label.id = 4391 + 10 * i as u64 + j as u64; }
        }
        n
    }

    /// The PaginatedDataTable panel before it moved to the registry (phase 4): new; heights, spacing, colours (unset
    /// alternate row colour), radius and dividers changed (vertical ones shown, horizontal ones off); every paginated
    /// option on with Number of Rows and UI Builder Number of Rows; Selectable alone (its checkbox colours as new);
    /// Selectable with every checkbox colour changed; Table Width in px, Table Height in % and Min Width ∞; rows
    /// generated from a list; Number of Columns from a variable (⚙), with and without UI Builder Number of Columns;
    /// five columns; no column at all.
    fn paginated_data_table_configurations() -> Vec<(&'static str, Node)> {
        let custom = |r: u8| ColorRef::Custom([r, 0x34, 0x56, 0xFF]);
        vec![
            ("plain", table(|_| {})),
            ("styled", table(|n| {
                let t = n.props.data_table_mut();
                t.heading_row_height = 64.0;
                t.data_row_height = 40.5;
                t.column_spacing = 12.0;
                t.heading_row_color = custom(0x10);
                t.row_color = ColorRef::theme("Primary Background");
                t.alternate_row_color = ColorRef::None;
                t.sort_icon_color = custom(0x20);
                t.border_radius = 12.0;
                t.add_horizontal_dividers = false;
                t.add_bottom_divider = true;
                t.hide_default_dividers = false;
                t.add_vertical_dividers = true;
                t.vertical_divider_color = custom(0x30);
                t.vertical_divider_thickness = 2.0;
            })),
            ("dividers", table(|n| {
                let t = n.props.data_table_mut();
                t.horizontal_divider_color = custom(0x40);
                t.horizontal_divider_thickness = 0.5;
                t.border_radius = 0.0;
                t.heading_row_color = ColorRef::None;
            })),
            ("options", table(|n| {
                let t = n.props.data_table_mut();
                t.paginated = false;
                t.selectable = true;
                t.rebuild_on_select = true;
                t.hide_paginator = true;
                t.show_first_last = true;
                t.num_rows = Some(120);
                t.builder_rows = 10;
            })),
            ("selectable", table(|n| n.props.data_table_mut().selectable = true)),
            ("checkbox_colors", table(|n| {
                let t = n.props.data_table_mut();
                t.selectable = true;
                t.checkbox_selected_fill = custom(0x50);
                t.checkbox_unselected_fill = ColorRef::None;
                t.checkbox_unselected_border = ColorRef::theme("Secondary Text");
                t.checkbox_selected_border = custom(0x60);
                t.checkbox_check = ColorRef::theme("Primary");
            })),
            ("sizes", table(|n| {
                let t = n.props.data_table_mut();
                t.table_width = Some(600.0);
                t.table_height = Some(50.0);
                t.min_width = Some(f32::INFINITY);
                n.props.spec.insert("table_height_unit".into(), "%".into());
            })),
            ("generated", table(generated)),
            ("columns_bound", table(|n| bind(&mut n.props, "num_columns", "Integer"))),
            ("columns_bound_builder", table(|n| { bind(&mut n.props, "num_columns", "Integer"); n.props.data_table_mut().builder_columns = Some(3); })),
            ("five_columns", table(|n| crate::widgets::data_table::resize_table_columns(n, 5))),
            ("no_columns", table(|n| n.children.clear())),
        ]
    }

    /// Clicking in the PaginatedDataTable and DataTableHeader panels changes them: Selectable and Add Vertical
    /// Dividers on the table, Sortable on a header.
    #[test]
    fn data_table_panels_edit_the_table() {
        let size = [1500.0, 9000.0];
        fn find(shape: &egui::Shape, label: &str) -> Option<egui::Pos2> {
            match shape {
                egui::Shape::Text(t) if t.galley.job.text == label => Some(egui::pos2(t.pos.x, t.pos.y + t.galley.size().y / 2.0)),
                egui::Shape::Vec(v) => v.iter().find_map(|s| find(s, label)),
                _ => None,
            }
        }
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        let mut project = Project::blank("Panels");
        let node = table(|_| {});
        declare_bound_variables(&mut project, &node);
        project.pages[0].root.children.push(node);
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(4248);
        app.right = RightTab::Properties;
        // The switches sit at the right end of their rows.
        for label in ["Selectable", "Add Vertical Dividers"] {
            let output = crate::audit::ui_test::frame(&ctx, &mut app, size, vec![]);
            let at = output.shapes.iter().find_map(|s| find(&s.shape, label)).unwrap_or_else(|| panic!("the {label} row"));
            crate::audit::ui_test::click_at(&ctx, &mut app, size, egui::pos2(1475.0, at.y));
        }
        let t = app.project.pages[0].root.find(4248).unwrap().props.data_table();
        assert!(t.selectable && t.add_vertical_dividers);
        // A header's Sortable switch sits under its label.
        app.selected = Some(4292);
        let output = crate::audit::ui_test::frame(&ctx, &mut app, size, vec![]);
        let at = output.shapes.iter().find_map(|s| find(&s.shape, "Sortable")).expect("the Sortable row");
        crate::audit::ui_test::click_at(&ctx, &mut app, size, egui::pos2(at.x + 14.0, at.y + 22.0));
        assert!(app.project.pages[0].root.find(4292).unwrap().props.sortable());
    }

    /// The DataTableHeader panel (a header selected in its table) before it moved to the registry: new (auto width,
    /// not sortable); a fixed width; sortable; both; a fixed width of 0 (agent, import).
    fn data_table_header_configurations() -> Vec<(&'static str, Node, u64)> {
        let header = |f: fn(&mut Node)| (table(|n| f(&mut n.children[1])), 4292);
        let configs = vec![
            ("plain", header(|_| {})),
            ("fixed", header(|h| { h.props.width_mode = SizeMode::Fixed; h.props.width = 120.0; })),
            ("sortable", header(|h| *h.props.sortable_mut() = true)),
            ("fixed_sortable", header(|h| { h.props.width_mode = SizeMode::Fixed; h.props.width = 80.5; *h.props.sortable_mut() = true; })),
            ("fixed_zero", header(|h| { h.props.width_mode = SizeMode::Fixed; h.props.width = 0.0; })),
        ];
        configs.into_iter().map(|(name, (node, id))| (name, node, id)).collect()
    }

    /// The DataTable panel (not in the palette: the agent, old projects) before it moved to the registry: new; its
    /// columns and row count changed; no column.
    fn data_table_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::DataTable, |_| {})),
            ("edited", node(Kind::DataTable, |p| { *p.options_mut() = vec!["Id".into(), "Name".into(), "Email".into(), "Plan".into()]; *p.columns_mut() = 7; })),
            ("empty", node(Kind::DataTable, |p| { p.options_mut().clear(); *p.columns_mut() = 1; })),
        ]
    }

    /// The Icon panel: new; another icon, size and colour; a Font Awesome icon; Icon, Icon Size and Icon Color from
    /// variables.
    fn icon_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::Icon, |_| {})),
            ("styled", node(Kind::Icon, |p| {
                *p.icon_mut() = "favorite".into();
                *p.icon_size_mut() = 32.5;
                *p.color_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
            })),
            ("no_color", node(Kind::Icon, |p| { *p.icon_mut() = "home".into(); *p.color_mut() = ColorRef::None; *p.icon_size_mut() = 18.0; })),
            ("bound", node(Kind::Icon, |p| { bind(p, "icon", "String"); bind(p, "icon_size", "Double"); bind(p, "color", "Color"); })),
        ]
    }

    /// The IconButton panel: new; every style row changed; a % size; Show Loading Indicator; Disable with its
    /// colours; Button Hover Style with its colours; a focus border and an action (the inspector's sections);
    /// every ⚙ row from a variable.
    fn icon_button_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::IconButton, |_| {})),
            ("styled", node(Kind::IconButton, |p| {
                p.width = 48.0;
                *p.fill_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
                *p.border_color_mut() = ColorRef::theme("Secondary");
                *p.border_width_mut() = 2.5;
                *p.radius_mut() = 12.0;
                *p.icon_mut() = "star".into();
                *p.icon_size_mut() = 30.0;
                *p.color_mut() = ColorRef::theme("Primary Text");
            })),
            ("percent", node(Kind::IconButton, |p| { p.width = 20.0; p.spec.insert("width_unit".into(), "%".into()); })),
            ("loading", node(Kind::IconButton, |p| p.form_mut().loading = true)),
            ("disabled", node(Kind::IconButton, |p| {
                p.button_mut().disable_options = true;
                p.button_mut().disabled_color = ColorRef::theme("Alternate");
                p.button_mut().disabled_text_color = ColorRef::Custom([0x11, 0x22, 0x33, 0xFF]);
            })),
            ("hover", node(Kind::IconButton, |p| {
                p.button_mut().hover_style = true;
                p.button_mut().hover_color = ColorRef::theme("Accent 1");
                p.button_mut().hover_text_color = ColorRef::Custom([0x44, 0x55, 0x66, 0xFF]);
            })),
            ("focus_border", {
                let mut n = node(Kind::IconButton, |_| {});
                n.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateBack] });
                n.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: Some(2.0), color: ColorRef::theme("Primary"), radius: 8.0, ..Default::default() });
                n
            }),
            ("bound", node(Kind::IconButton, |p| {
                for (key, ty) in [("width", "Double"), ("fill", "Color"), ("border_color", "Color"), ("border_width", "Double"), ("radius", "Double"), ("icon", "String"), ("icon_size", "Double"), ("color", "Color"), ("show_loading", "Boolean")] {
                    bind(p, key, ty);
                }
            })),
        ]
    }

    /// The ToggleIcon panel: new; shown on, other icons, sizes and colours; an off icon left empty (derived from
    /// the on icon) with no off size; every ⚙ from a variable.
    fn toggle_icon_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::ToggleIcon, |_| {})),
            ("styled", node(Kind::ToggleIcon, |p| {
                *p.checked_mut() = true;
                *p.icon_mut() = "favorite".into();
                *p.icon_size_mut() = 28.0;
                *p.color_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
                p.form_mut().off_icon = "favorite_border".into();
                p.form_mut().off_icon_size = Some(20.5);
                p.form_mut().off_icon_color = ColorRef::theme("Alternate");
            })),
            ("derived_off", node(Kind::ToggleIcon, |p| { *p.icon_mut() = "star".into(); p.form_mut().off_icon = String::new(); p.form_mut().off_icon_size = None; })),
            ("bound", node(Kind::ToggleIcon, |p| {
                for (key, ty) in [("checked", "Boolean"), ("icon", "String"), ("icon_size", "Double"), ("color", "Color"), ("off_icon", "String"), ("off_icon_size", "Double"), ("off_icon_color", "Color")] {
                    bind(p, key, ty);
                }
            })),
        ]
    }

    /// The Badge panel: new; every text block row and badge setting changed (hidden, colour, elevation, at the
    /// start, padding, animated); the text, its colour, size, line height, letter spacing and the elevation from
    /// variables.
    fn badge_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::Badge, |_| {})),
            ("styled", node(Kind::Badge, |p| {
                *p.text_mut() = "99+".into();
                *p.style_mut() = "Body Small".into();
                p.button_mut().font_family = "Inter".into();
                p.button_mut().font_weight = 700;
                *p.font_size_mut() = 11.0;
                *p.color_mut() = ColorRef::theme("Primary Text");
                p.button_mut().line_height = 1.2;
                p.button_mut().letter_spacing = 0.5;
                *p.text_align_mut() = TextAlignment::Center;
                p.button_mut().text_shadows = vec![[1.0, 1.0, 2.0]];
                *p.text_overflow_mut() = Some(TextOverflowMode::Clip);
                p.form_mut().show_badge = false;
                *p.fill_mut() = ColorRef::Custom([0xE5, 0x39, 0x35, 0xFF]);
                *p.elevation_mut() = 2.5;
                p.form_mut().badge_start = true;
                p.form_mut().badge_padding = [4.0, 2.0, 4.0, 2.0];
                p.form_mut().animate = true;
            })),
            ("uniform_padding", node(Kind::Badge, |p| { p.form_mut().badge_padding = [6.0; 4]; p.form_mut().show_badge = true; })),
            ("bound", node(Kind::Badge, |p| {
                for (key, ty) in [("text", "String"), ("color", "Color"), ("font_size", "Double"), ("line_height", "Double"), ("letter_spacing", "Double"), ("elevation", "Double")] {
                    bind(p, key, ty);
                }
            })),
        ]
    }

    /// An image with the sample photo (no path: the field shows the picsum.photos URL), changed by `f`.
    fn image(kind: Kind, f: impl FnOnce(&mut WidgetProps)) -> Node {
        node(kind, |p| { *p.image_path_mut() = String::new(); f(p) })
    }

    /// The Image panel: the sample photo; a network picture (loading, then failed); an asset; the path from a
    /// variable; Box Fit contain and scale down; Use Blur Hash with a short hash, with a hash and an infinite width,
    /// and from variables; Cached; Show Error Image, an alignment, Make Expandable and Use Hero Animation; % and ∞
    /// sizes; auto sizes; each corner its own radius with Mem Width / Height; every other ⚙ from a variable.
    fn image_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", image(Kind::Image, |_| {})),
            ("network", image(Kind::Image, |p| *p.image_path_mut() = "https://example.com/photo.png".into())),
            ("network_failed", image(Kind::Image, |p| *p.image_path_mut() = "https://example.com/broken.png".into())),
            ("asset", image(Kind::Image, |p| *p.image_path_mut() = "assets/images/photo.png".into())),
            ("bound_path", image(Kind::Image, |p| bind(p, "image_path", "ImagePath"))),
            ("fit_contain", image(Kind::Image, |p| *p.image_fit_mut() = ImageFit::Contain)),
            ("fit_scale_down", image(Kind::Image, |p| *p.image_fit_mut() = ImageFit::ScaleDown)),
            ("blur_short", image(Kind::Image, |p| { p.spec.insert("blur_hash".into(), "true".into()); p.spec.insert("blur_hash_string".into(), "LEH".into()); })),
            ("blur_fill", image(Kind::Image, |p| {
                p.spec.insert("blur_hash".into(), "true".into());
                p.spec.insert("blur_hash_string".into(), "LEHV6nWB2yk8".into());
                p.width_mode = SizeMode::Fill;
            })),
            ("blur_off", image(Kind::Image, |p| { p.spec.insert("blur_hash".into(), "false".into()); p.spec.insert("blur_hash_string".into(), "LEHV6nWB2yk8".into()); })),
            ("blur_bound", image(Kind::Image, |p| { bind(p, "use_blur_hash", "Boolean"); bind(p, "blur_hash_string", "String"); })),
            ("cached", image(Kind::Image, |p| { p.form_mut().cached = true; *p.image_path_mut() = "https://example.com/photo.png".into(); })),
            ("switches", image(Kind::Image, |p| {
                p.form_mut().error_image = true;
                p.form_mut().image_align = Align9 { x: 1, y: -1 };
                p.form_mut().expandable = true;
                p.form_mut().hero = true;
            })),
            ("sizes", image(Kind::Image, |p| {
                p.width = 50.0;
                p.spec.insert("width_unit".into(), "%".into());
                p.height_mode = SizeMode::Fill;
            })),
            ("auto_size", image(Kind::Image, |p| { p.width_mode = SizeMode::Auto; p.height_mode = SizeMode::Auto; })),
            ("corners_mem", image(Kind::Image, |p| {
                *p.radius_mut() = 16.0;
                p.spec.insert("radii".into(), "4,8,12,16".into());
                p.spec.insert("mem_w".into(), "300".into());
                p.spec.insert("mem_h".into(), "150.5".into());
            })),
            ("bound", image(Kind::Image, |p| {
                for (key, ty) in [("width", "Double"), ("height", "Double"), ("mem_width", "Integer"), ("mem_height", "Integer"), ("radius_tl", "Double"), ("error_image", "Boolean")] {
                    bind(p, key, ty);
                }
            })),
            ("bound_radius", image(Kind::Image, |p| bind(p, "radius", "Double"))),
        ]
    }

    /// The CircleImage panel: the sample photo; a network picture (loading, then failed); an asset; the path from a
    /// variable; a % diameter; Cached, Show Error Image and Make Expandable; Diameter and Show Error Image from
    /// variables; a height other than the diameter (the panel sets it back).
    fn circle_image_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", image(Kind::CircleImage, |_| {})),
            ("network", image(Kind::CircleImage, |p| *p.image_path_mut() = "https://example.com/photo.png".into())),
            ("network_failed", image(Kind::CircleImage, |p| *p.image_path_mut() = "https://example.com/broken.png".into())),
            ("asset", image(Kind::CircleImage, |p| *p.image_path_mut() = "assets/images/photo.png".into())),
            ("bound_path", image(Kind::CircleImage, |p| bind(p, "image_path", "ImagePath"))),
            ("percent", image(Kind::CircleImage, |p| { p.width = 30.0; p.spec.insert("width_unit".into(), "%".into()); })),
            ("switches", image(Kind::CircleImage, |p| { p.form_mut().cached = true; p.form_mut().error_image = true; p.form_mut().expandable = true; })),
            ("bound", image(Kind::CircleImage, |p| { bind(p, "width", "Double"); bind(p, "error_image", "Boolean"); })),
            ("other_height", image(Kind::CircleImage, |p| { p.width = 120.0; p.height = 80.0; *p.image_fit_mut() = ImageFit::Contain; })),
        ]
    }

    /// The Button panel: new; every text style row set; an icon at the start, then at the end with its padding; fill,
    /// border, elevation and each corner its own radius; the button's padding; fixed, % and ∞ sizes; Disable with its
    /// condition, colours and preview; the hover style with every row; no loading indicator; an action with a focus
    /// border; a theme widget style; the text and the other ⚙ from variables.
    fn button_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::Button, |_| {})),
            ("text_style", node(Kind::Button, |p| {
                *p.text_mut() = "Buy now".into();
                *p.style_mut() = "Body Large".into();
                p.button_mut().font_family = "Inter".into();
                p.button_mut().font_weight = 700;
                *p.italic_mut() = true;
                *p.underline_mut() = true;
                p.button_mut().strikethrough = true;
                *p.font_size_mut() = 18.0;
                *p.color_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
                p.button_mut().line_height = 1.4;
                p.button_mut().letter_spacing = 0.5;
                p.button_mut().text_shadows = vec![[2.0, 2.0, 4.0]];
                *p.text_overflow_mut() = Some(TextOverflowMode::Ellipsis);
            })),
            ("icon_leading", node(Kind::Button, |p| { *p.icon_mut() = "star".into(); *p.icon_size_mut() = 20.0; p.button_mut().icon_color = ColorRef::theme("Primary Text"); })),
            ("icon_trailing", node(Kind::Button, |p| { *p.icon_mut() = "add".into(); p.button_mut().icon_trailing = true; p.button_mut().icon_padding = [4.0, 0.0, 0.0, 0.0]; })),
            ("style", node(Kind::Button, |p| {
                *p.fill_mut() = ColorRef::Custom([0x11, 0x22, 0x33, 0xFF]);
                *p.border_color_mut() = ColorRef::theme("Secondary");
                *p.border_width_mut() = 2.0;
                *p.elevation_mut() = 3.0;
                *p.radius_mut() = 16.0;
                p.spec.insert("radii".into(), "4,8,12,16".into());
            })),
            ("padding", node(Kind::Button, |p| p.padding = [8.0, 4.0, 8.0, 4.0])),
            ("size_fixed", node(Kind::Button, |p| { p.width_mode = SizeMode::Fixed; p.width = 200.0; p.height = 50.0; })),
            ("size_percent", node(Kind::Button, |p| {
                p.width_mode = SizeMode::Fixed;
                p.width = 50.0;
                p.spec.insert("width_unit".into(), "%".into());
                p.height = 10.0;
                p.spec.insert("height_unit".into(), "%".into());
            })),
            ("size_infinite", node(Kind::Button, |p| p.width_mode = SizeMode::Fill)),
            ("disabled", node(Kind::Button, |p| {
                p.button_mut().disable_options = true;
                p.button_mut().disabled_color = ColorRef::theme("Alternate");
                p.button_mut().disabled_text_color = ColorRef::Custom([0x11, 0x22, 0x33, 0xFF]);
                p.button_mut().disable_preview = true;
                bind(p, "disabled", "Boolean");
            })),
            ("hover", node(Kind::Button, |p| {
                p.button_mut().hover_style = true;
                p.button_mut().hover_color = ColorRef::theme("Accent 1");
                p.button_mut().hover_border_color = ColorRef::theme("Secondary");
                p.button_mut().hover_text_color = ColorRef::Custom([0x44, 0x55, 0x66, 0xFF]);
                p.button_mut().hover_elevation = Some(2.5);
            })),
            ("no_loading", node(Kind::Button, |p| p.button_mut().show_loading = false)),
            ("focus_border", {
                let mut n = node(Kind::Button, |_| {});
                n.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateBack] });
                n.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: Some(2.0), color: ColorRef::theme("Primary"), radius: 8.0, ..Default::default() });
                n
            }),
            ("theme_style", node(Kind::Button, |p| { p.widget_theme = 777; *p.fill_mut() = ColorRef::theme("Secondary"); *p.radius_mut() = 20.0; })),
            ("bound", node(Kind::Button, |p| {
                *p.icon_mut() = "add".into();
                for (key, ty) in [("text", "String"), ("color", "Color"), ("font_size", "Double"), ("line_height", "Double"), ("letter_spacing", "Double"), ("width", "Double"), ("height", "Double"),
                    ("fill", "Color"), ("elevation", "Double"), ("border_color", "Color"), ("border_width", "Double"), ("radius", "Double"), ("show_loading", "Boolean"), ("icon", "String"),
                    ("icon_size", "Double"), ("icon_color", "Color")] {
                    bind(p, key, ty);
                }
            })),
        ]
    }

    /// The Card panel: new; colour, elevation and radius; each corner its own radius; padding; a theme widget style;
    /// Color, Elevation, the radius and a corner from variables.
    fn card_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::Card, |_| {})),
            ("styled", node(Kind::Card, |p| {
                *p.fill_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
                *p.elevation_mut() = 4.0;
                *p.radius_mut() = 16.0;
            })),
            ("theme_color", node(Kind::Card, |p| { *p.fill_mut() = ColorRef::theme("Primary"); *p.elevation_mut() = 2.5; *p.radius_mut() = 0.0; })),
            ("corners", node(Kind::Card, |p| {
                *p.radius_mut() = 16.0;
                p.spec.insert("radii".into(), "4,8,12,16".into());
            })),
            ("padding", node(Kind::Card, |p| p.padding = [8.0, 4.0, 8.0, 4.0])),
            ("theme_style", node(Kind::Card, |p| { p.widget_theme = 778; *p.fill_mut() = ColorRef::theme("Secondary"); *p.radius_mut() = 20.0; })),
            ("bound", node(Kind::Card, |p| {
                bind(p, "fill", "Color");
                bind(p, "elevation", "Double");
                bind(p, "radius", "Double");
            })),
            ("bound_corner", node(Kind::Card, |p| { bind(p, "radius_tl", "Double"); bind(p, "radius_br", "Double"); })),
        ]
    }

    /// A span of a RichText, changed by `f`.
    fn span(id: u64, text: &str, f: impl FnOnce(&mut Node)) -> Node {
        let mut n = Node::new(Kind::RichTextSpan);
        n.id = id;
        *n.props.text_mut() = text.into();
        f(&mut n);
        n
    }

    /// Three spans: plain, styled, tappable.
    fn three_spans() -> Vec<Node> {
        vec![
            span(4261, "Hello ", |_| {}),
            span(4262, "bold", |n| { *n.props.bold_mut() = true; *n.props.color_mut() = ColorRef::theme("Primary"); *n.props.font_size_mut() = 18.0; }),
            span(4263, " and tap me", |n| n.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateBack] })),
        ]
    }

    fn rich_text(f: impl FnOnce(&mut Node)) -> Node {
        let mut n = Node::new(Kind::RichText);
        n.id = 4260;
        for (i, c) in n.children.iter_mut().enumerate() { c.id = 4270 + i as u64; }
        f(&mut n);
        n
    }

    /// The RichText panel: new (seven spans); three spans, one tappable; no span; every text style row set; Primary
    /// Family and bold; an empty theme style (the panel sets Body Medium); Font Size, Text Color, Line Height,
    /// Letter Spacing and Max Lines from variables.
    fn rich_text_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", rich_text(|_| {})),
            ("three_spans", rich_text(|n| n.children = three_spans())),
            ("no_spans", rich_text(|n| n.children.clear())),
            ("styled", rich_text(|n| {
                let p = &mut n.props;
                *p.style_mut() = "Title Large".into();
                p.button_mut().font_family = "Inter".into();
                p.button_mut().font_weight = 700;
                *p.font_size_mut() = 20.0;
                *p.color_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
                p.button_mut().line_height = 1.4;
                p.button_mut().letter_spacing = 0.5;
                *p.text_align_mut() = TextAlignment::Center;
                *p.max_lines_mut() = 2;
            })),
            ("primary_family", rich_text(|n| { n.props.button_mut().font_family = "Primary Family".into(); *n.props.bold_mut() = true; *n.props.text_align_mut() = TextAlignment::Justify; })),
            ("empty_style", rich_text(|n| *n.props.style_mut() = String::new())),
            ("bound", rich_text(|n| {
                for (key, ty) in [("font_size", "Double"), ("text_color", "Color"), ("line_height", "Double"), ("letter_spacing", "Double"), ("max_lines", "Integer")] {
                    bind(&mut n.props, key, ty);
                }
            })),
        ]
    }

    /// The RichTextSpan panel, its RichText around it: a new span; every style row set; a span with an action and
    /// a focus border; a span whose text, colour and size come from variables; a Value Key.
    fn rich_text_span_configurations() -> Vec<(&'static str, Node, u64)> {
        let around = |s: Node| { let id = s.id; (rich_text(|n| n.children = vec![span(4264, "Before ", |_| {}), s]), id) };
        let configs = vec![
            ("plain", around(span(4265, "Hello World ", |_| {}))),
            ("styled", around(span(4265, "Styled", |n| {
                let p = &mut n.props;
                *p.style_mut() = "Title Medium".into();
                *p.color_mut() = ColorRef::Custom([0x11, 0x22, 0x33, 0xFF]);
                *p.font_size_mut() = 18.0;
                *p.bold_mut() = true;
                *p.italic_mut() = true;
                *p.underline_mut() = true;
            }))),
            ("action", around(span(4265, "Tap", |n| {
                n.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::ShowSnackBar { message: "Span".into(), millis: 4000 }] });
                n.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: Some(2.0), color: ColorRef::theme("Primary"), radius: 8.0, ..Default::default() });
            }))),
            ("bound", around(span(4265, "Name", |n| { bind(&mut n.props, "text", "String"); bind(&mut n.props, "color", "Color"); bind(&mut n.props, "font_size", "Double"); }))),
            ("value_key", around(span(4265, "Keyed", |n| n.inspector.testing_key = "span-key".into()))),
        ];
        configs.into_iter().map(|(name, (node, id))| (name, node, id)).collect()
    }

    /// The Checkbox panel: new; unchecked; its colours and radius; a circular, standard-density check; Disable
    /// Options on (its colour, Preview in UI Builder), then with its condition from a variable; every ⚙ from a
    /// variable; a focus border with an action.
    fn checkbox_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::Checkbox, |_| {})),
            ("unchecked", node(Kind::Checkbox, |p| *p.checked_mut() = false)),
            ("colors", node(Kind::Checkbox, |p| {
                *p.color_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
                p.form_mut().check_border_color = ColorRef::theme("Secondary");
                p.form_mut().check_color = ColorRef::Custom([0x11, 0x22, 0x33, 0x80]);
                p.form_mut().check_radius = 8.5;
            })),
            ("circular", node(Kind::Checkbox, |p| { p.form_mut().circular_check = true; p.form_mut().density = "Standard".into(); })),
            ("disabled", node(Kind::Checkbox, |p| {
                p.form_mut().disable_options = true;
                p.form_mut().disable_preview = true;
                p.form_mut().disabled_colors[0] = ColorRef::theme("Alternate");
            })),
            ("disabled_bound", node(Kind::Checkbox, |p| { p.form_mut().disable_options = true; bind(p, "disabled", "Boolean"); })),
            ("bound", node(Kind::Checkbox, |p| {
                for (key, ty) in [("checked", "Boolean"), ("color", "Color"), ("check_border", "Color"), ("check_color", "Color"), ("radius", "Double")] {
                    bind(p, key, ty);
                }
            })),
            ("focus_border", {
                let mut n = node(Kind::Checkbox, |_| {});
                n.flows.push(ActionFlow { trigger: Trigger::OnToggledOn, actions: vec![Action::NavigateBack] });
                n.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: Some(2.0), color: ColorRef::theme("Primary"), radius: 8.0, ..Default::default() });
                n
            }),
        ]
    }

    /// The Switch panel: new; off; its colours; Android; Disable Options on with its four colours, then with its
    /// condition from a variable; every ⚙ from a variable.
    fn switch_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::Switch, |_| {})),
            ("off", node(Kind::Switch, |p| *p.checked_mut() = false)),
            ("colors", node(Kind::Switch, |p| {
                *p.color_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
                p.form_mut().active_track_color = ColorRef::theme("Secondary");
                p.form_mut().inactive_track_color = ColorRef::Custom([0x11, 0x22, 0x33, 0x80]);
                p.form_mut().inactive_thumb_color = ColorRef::None;
            })),
            ("android", node(Kind::Switch, |p| p.form_mut().platform_android = true)),
            ("disabled", node(Kind::Switch, |p| {
                p.form_mut().disable_options = true;
                p.form_mut().disable_preview = true;
                p.form_mut().disabled_colors = [ColorRef::theme("Alternate"), ColorRef::theme("Secondary Text"), ColorRef::None, ColorRef::Custom([0x44, 0x55, 0x66, 0xFF])];
            })),
            ("disabled_bound", node(Kind::Switch, |p| { p.form_mut().disable_options = true; bind(p, "disabled", "Boolean"); })),
            ("bound", node(Kind::Switch, |p| {
                for (key, ty) in [("checked", "Boolean"), ("color", "Color"), ("active_track", "Color"), ("inactive_track", "Color"), ("inactive_thumb", "Color")] {
                    bind(p, key, ty);
                }
            })),
        ]
    }

    /// A list tile's Title and Subtitle with every text setting changed.
    fn styled_looks(p: &mut WidgetProps) {
        let t = &mut p.list_tile_mut().title;
        t.style = "Headline Small".into();
        t.family = "Inter".into();
        t.weight = 700;
        t.italic = true;
        t.underline = true;
        t.strike = true;
        t.size = 22.0;
        t.color = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
        t.line_height = 1.4;
        t.letter_spacing = 0.5;
        t.align = TextAlignment::Center;
        t.shadows = vec![[2.0, 2.0, 4.0]];
        t.overflow = Some(TextOverflowMode::Ellipsis);
        let s = &mut p.list_tile_mut().subtitle;
        s.style = "Body Small".into();
        s.family = "Secondary Family".into();
        s.weight = 300;
        s.size = 12.0;
        s.color = ColorRef::theme("Primary");
        s.align = TextAlignment::End;
    }

    /// The tile settings both list tiles share: Tile Color, Content Padding, corners, Dense, Leading.
    fn styled_tile(p: &mut WidgetProps) {
        *p.checked_mut() = false;
        *p.fill_mut() = ColorRef::Custom([0x12, 0x34, 0x56, 0xFF]);
        p.list_tile_mut().content_padding = Some([16.0, 4.0, 8.0, 2.0]);
        p.list_tile_mut().radius = Some([4.0, 8.0, 12.0, 16.0]);
        p.list_tile_mut().dense = true;
        p.list_tile_mut().leading = true;
    }

    /// The variables both list tiles can take: the value, Tile Color, the title and subtitle, their looks, a corner.
    fn bound_tile(p: &mut WidgetProps) {
        for (key, ty) in [("checked", "Boolean"), ("fill", "Color"), ("text", "String"), ("label", "String"), ("title_font_size", "Double"), ("title_text_color", "Color"),
            ("title_line_height", "Double"), ("title_letter_spacing", "Double"), ("subtitle_font_size", "Double"), ("subtitle_text_color", "Color"), ("subtitle_line_height", "Double"),
            ("subtitle_letter_spacing", "Double"), ("radius_tl", "Double"), ("color", "Color")] {
            bind(p, key, ty);
        }
    }

    /// The CheckboxListTile panel: new; its tile settings, circular, standard density; its colours; the Title and
    /// Subtitle styled; no subtitle, no corners; Disable Options on (its colour, Preview), then from a variable;
    /// every ⚙ from a variable.
    fn checkbox_list_tile_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::CheckboxListTile, |_| {})),
            ("styled", node(Kind::CheckboxListTile, |p| { styled_tile(p); p.form_mut().circular_check = true; p.form_mut().density = "Standard".into(); })),
            ("colors", node(Kind::CheckboxListTile, |p| {
                *p.color_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
                p.form_mut().check_border_color = ColorRef::theme("Secondary");
                p.form_mut().check_color = ColorRef::None;
                p.form_mut().check_radius = 9.0;
            })),
            ("looks", node(Kind::CheckboxListTile, styled_looks)),
            ("bare", node(Kind::CheckboxListTile, |p| { p.label_mut().clear(); *p.fill_mut() = ColorRef::None; p.list_tile_mut().radius = None; p.list_tile_mut().content_padding = None; })),
            ("disabled", node(Kind::CheckboxListTile, |p| {
                p.form_mut().disable_options = true;
                p.form_mut().disable_preview = true;
                p.form_mut().disabled_colors[0] = ColorRef::theme("Alternate");
            })),
            ("disabled_bound", node(Kind::CheckboxListTile, |p| { p.form_mut().disable_options = true; bind(p, "disabled", "Boolean"); })),
            ("bound", node(Kind::CheckboxListTile, |p| { bound_tile(p); bind(p, "check_border", "Color"); bind(p, "check_color", "Color"); })),
        ]
    }

    /// The SwitchListTile panel: new; its tile settings and Android; its colours; the Title and Subtitle styled;
    /// no subtitle; Disable Options on with its four colours, then from a variable; every ⚙ from a variable.
    fn switch_list_tile_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::SwitchListTile, |_| {})),
            ("styled", node(Kind::SwitchListTile, |p| { styled_tile(p); p.form_mut().platform_android = true; })),
            ("colors", node(Kind::SwitchListTile, |p| {
                *p.color_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
                p.form_mut().active_track_color = ColorRef::theme("Secondary");
                p.form_mut().inactive_thumb_color = ColorRef::theme("Accent 1");
                p.form_mut().inactive_track_color = ColorRef::Custom([0x11, 0x22, 0x33, 0x80]);
            })),
            ("looks", node(Kind::SwitchListTile, styled_looks)),
            ("bare", node(Kind::SwitchListTile, |p| { p.label_mut().clear(); *p.fill_mut() = ColorRef::None; })),
            ("disabled", node(Kind::SwitchListTile, |p| {
                p.form_mut().disable_options = true;
                p.form_mut().disable_preview = true;
                p.form_mut().disabled_colors = [ColorRef::theme("Alternate"), ColorRef::theme("Secondary Text"), ColorRef::Custom([0x44, 0x55, 0x66, 0xFF]), ColorRef::None];
            })),
            ("disabled_bound", node(Kind::SwitchListTile, |p| { p.form_mut().disable_options = true; bind(p, "disabled", "Boolean"); })),
            ("bound", node(Kind::SwitchListTile, |p| { bound_tile(p); bind(p, "active_track", "Color"); bind(p, "inactive_thumb", "Color"); bind(p, "inactive_track", "Color"); })),
        ]
    }

    /// The ListTile panel, whose Title and Subtitle sections the list tiles of the registry share: new; its Title
    /// and Subtitle styled; the title, subtitle and their looks from variables.
    fn list_tile_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::ListTile, |_| {})),
            ("looks", node(Kind::ListTile, styled_looks)),
            ("bound", node(Kind::ListTile, |p| {
                for (key, ty) in [("text", "String"), ("label", "String"), ("title_font_size", "Double"), ("title_text_color", "Color"), ("subtitle_line_height", "Double"), ("subtitle_letter_spacing", "Double")] {
                    bind(p, key, ty);
                }
            })),
        ]
    }

    /// More ListTile states, taken before it moved to the registry (phase 4): its tile settings (colour, padding,
    /// different corners, Dense); corners never set (the panel copies Border Radius into them); leading and trailing
    /// icons with the trailing size and colour; no icon, no subtitle, no colours; the tile's other ⚙ from variables
    /// (Color, a corner, Border Radius, Dense, both icons).
    fn list_tile_more_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("tile", node(Kind::ListTile, |p| {
                *p.fill_mut() = ColorRef::Custom([0x12, 0x34, 0x56, 0xFF]);
                p.list_tile_mut().content_padding = Some([16.0, 4.0, 8.0, 2.0]);
                p.list_tile_mut().radius = Some([4.0, 8.0, 12.0, 16.0]);
                *p.radius_mut() = 4.0;
                p.list_tile_mut().dense = true;
            })),
            ("radius_unset", node(Kind::ListTile, |p| { p.list_tile_mut().radius = None; *p.radius_mut() = 12.0; })),
            ("icons", node(Kind::ListTile, |p| {
                p.spec.insert("leading_icon".into(), "home".into());
                *p.icon_mut() = "star".into();
                *p.icon_size_mut() = 30.0;
                *p.color_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
            })),
            ("bare", node(Kind::ListTile, |p| { p.icon_mut().clear(); p.label_mut().clear(); *p.fill_mut() = ColorRef::None; *p.color_mut() = ColorRef::None; *p.icon_size_mut() = 0.0; })),
            ("bound_tile", node(Kind::ListTile, |p| {
                for (key, ty) in [("color", "Color"), ("fill", "Color"), ("radius_tl", "Double"), ("radius", "Double"), ("dense", "Boolean"), ("leading_icon", "String"), ("trailing_icon", "String")] {
                    bind(p, key, ty);
                }
            })),
        ]
    }

    /// A SlidableListTile changed by `f`, its actions numbered from 4281.
    fn slidable(f: impl FnOnce(&mut Node)) -> Node {
        let mut n = Node::new(Kind::SlidableListTile);
        n.id = 4244;
        f(&mut n);
        for (i, c) in n.children.iter_mut().enumerate() { c.id = 4281 + i as u64; }
        n
    }

    /// The SlidableListTile panel, the ListTile's since format 3 (and Slidable Properties): new (one action); its
    /// title, subtitle, their theme styles (in their looks), a trailing icon and a colour; no subtitle, icon or colour;
    /// Title, Subtitle, Icon Color, Color and Border Radius from variables; three actions; no action; a ListTile made
    /// slidable (its own props kept).
    fn slidable_list_tile_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", slidable(|_| {})),
            ("styled", slidable(|n| {
                let p = &mut n.props;
                *p.text_mut() = "Inbox".into();
                p.list_tile_mut().title.style = "Headline Small".into();
                *p.label_mut() = "Two new".into();
                p.list_tile_mut().subtitle.style = "Body Small".into();
                *p.icon_mut() = "arrow_forward_ios".into();
                *p.fill_mut() = ColorRef::Custom([0x12, 0x34, 0x56, 0xFF]);
            })),
            ("bare", slidable(|n| { n.props.label_mut().clear(); n.props.icon_mut().clear(); *n.props.fill_mut() = ColorRef::None; })),
            ("bound", slidable(|n| {
                for (key, ty) in [("text", "String"), ("label", "String"), ("color", "Color"), ("fill", "Color"), ("radius", "Double")] {
                    bind(&mut n.props, key, ty);
                }
            })),
            ("three_actions", slidable(|n| { n.children.push(Node::new(Kind::SlidableActionWidget)); n.children.push(Node::new(Kind::SlidableActionWidget)); })),
            ("no_actions", slidable(|n| n.children.clear())),
            ("from_list_tile", slidable(|n| { n.props = Node::new(Kind::ListTile).props; })),
        ]
    }

    /// The SlidableActionWidget panel (the action selected in its tile) before it moved to the registry: new; its
    /// text, colour and icon changed; no icon; no colour; an On Tap action; its text and colour from variables (the
    /// export reads them; the panel has no ⚙).
    fn slidable_action_widget_configurations() -> Vec<(&'static str, Node, u64)> {
        let action = |f: fn(&mut Node)| (slidable(|n| { n.children.insert(0, Node::new(Kind::SlidableActionWidget)); f(&mut n.children[1]); }), 4282);
        let configs = vec![
            ("plain", action(|_| {})),
            ("styled", action(|n| { *n.props.text_mut() = "Archive".into(); *n.props.color_mut() = ColorRef::Custom([0x12, 0x34, 0x56, 0xFF]); *n.props.icon_mut() = "archive".into(); })),
            ("no_icon", action(|n| n.props.icon_mut().clear())),
            ("no_color", action(|n| *n.props.color_mut() = ColorRef::None)),
            ("on_tap", action(|n| n.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateBack] }))),
            ("bound", action(|n| { bind(&mut n.props, "text", "String"); bind(&mut n.props, "color", "Color"); })),
        ];
        configs.into_iter().map(|(name, (node, id))| (name, node, id)).collect()
    }

    /// A TabBar (three tabs and their pages as new) changed by `f`, its children numbered from 4501 (each page's
    /// content from 4601).
    fn tab_bar(f: impl FnOnce(&mut Node)) -> Node {
        let mut n = Node::new(Kind::TabBar);
        n.id = 4249;
        f(&mut n);
        for (i, c) in n.children.iter_mut().enumerate() {
            c.id = 4501 + i as u64;
            for (j, content) in c.children.iter_mut().enumerate() { content.id = 4601 + 10 * i as u64 + j as u64; }
        }
        n
    }

    /// The TabBar panel before it moved to the registry (phase 4): new (indicator); the indicator's colour and weight
    /// with the label colours and Label Padding; the button style with every button setting changed; the toggle
    /// button style; the bar at the bottom, scrollable and aligned at the start, with a Tab Bar Margin, Prevent Swiping
    /// and an Initial Tab Index; Keep Tab State Alive (aligned at the end, a uniform margin); both label styles
    /// changed; a bold label without a custom unselected style; every ⚙; the second tab active; five tabs, the last
    /// active; a single tab.
    fn tab_bar_configurations() -> Vec<(&'static str, Node)> {
        let custom = |r: u8| ColorRef::Custom([r, 0x34, 0x56, 0xFF]);
        vec![
            ("plain", tab_bar(|_| {})),
            ("indicator", tab_bar(|n| {
                *n.props.color_mut() = custom(0x10);
                let t = n.props.tab_bar_mut();
                t.unselected_label_color = custom(0x20);
                t.indicator_color = custom(0x30);
                t.indicator_weight = 3.0;
                t.label_padding = Some([4.0, 2.0, 4.0, 2.0]);
            })),
            ("button", tab_bar(|n| {
                let t = n.props.tab_bar_mut();
                t.style = TabBarStyle::Button;
                t.fill_color = custom(0x40);
                t.idle_fill_color = ColorRef::theme("Secondary Background");
                t.border_color = custom(0x50);
                t.idle_border_color = ColorRef::None;
                t.border_width = 1.5;
                t.border_radius = 20.0;
                t.elevation = 2.0;
                t.button_margin = [4.0, 2.0, 4.0, 2.0];
            })),
            ("toggle_button", tab_bar(|n| { n.props.tab_bar_mut().style = TabBarStyle::ToggleButton; n.props.tab_bar_mut().border_width = 3.0; })),
            ("bottom", tab_bar(|n| {
                let t = n.props.tab_bar_mut();
                t.at_bottom = true;
                t.scrollable = true;
                t.alignment = -1.0;
                t.padding = [8.0, 0.0, 8.0, 4.0];
                t.prevent_swipe = true;
                t.initial_index = 2;
            })),
            ("keep_alive", tab_bar(|n| {
                let t = n.props.tab_bar_mut();
                t.keep_alive = true;
                t.scrollable = true;
                t.alignment = 1.0;
                t.padding = [6.0; 4];
            })),
            ("label_styles", tab_bar(|n| {
                let p = &mut n.props;
                *p.style_mut() = "Body Large".into();
                p.button_mut().font_family = "Inter".into();
                p.button_mut().font_weight = 700;
                *p.font_size_mut() = 18.0;
                p.button_mut().line_height = 1.4;
                p.button_mut().letter_spacing = 0.5;
                *p.text_align_mut() = TextAlignment::Center;
                p.button_mut().text_shadows = vec![[1.0, 2.0, 3.0]];
                *p.text_overflow_mut() = Some(TextOverflowMode::Ellipsis);
                let t = p.tab_bar_mut();
                t.unselected_style = "Label Medium".into();
                t.unselected_family = "Roboto".into();
                t.unselected_weight = 300;
                t.unselected_size = 12.0;
                t.unselected_line_height = 1.2;
                t.unselected_letter_spacing = 0.25;
                t.unselected_align = TextAlignment::End;
                t.unselected_shadows = vec![[0.0, 1.0, 2.0], [2.0, 2.0, 4.0]];
                t.unselected_overflow = Some(TextOverflowMode::Fade);
            })),
            ("bold_label", tab_bar(|n| { *n.props.bold_mut() = true; n.props.tab_bar_mut().custom_unselected_style = false; })),
            ("bound", tab_bar(|n| {
                for (key, ty) in [("color", "Color"), ("unselected_color", "Color"), ("font_size", "Double"), ("line_height", "Double"), ("letter_spacing", "Double"),
                    ("unselected_size", "Double"), ("unselected_line_height", "Double"), ("unselected_letter_spacing", "Double"), ("indicator_color", "Color"),
                    ("indicator_weight", "Double"), ("initial_tab_index", "Integer"), ("prevent_swipe", "Boolean")] {
                    bind(&mut n.props, key, ty);
                }
            })),
            ("active_tab_2", tab_bar(|n| n.props.tab_bar_mut().active = 1)),
            ("five_tabs", tab_bar(|n| {
                for i in 3..5 {
                    n.children.push(crate::widgets::tab_bar::default_tab(i));
                    n.children.push(crate::widgets::tab_bar::default_tab_page());
                }
                n.props.tab_bar_mut().active = 4;
            })),
            ("one_tab", tab_bar(|n| n.children.truncate(2))),
        ]
    }

    /// The Tab panel (the second tab selected in its TabBar) before it moved to the registry: new (no icon); an icon;
    /// an icon with its size, colour, Align Horizontally and margin; an empty label; a tab of a toggle button bar
    /// with an icon; its text from a variable (the export reads it; the panel has no ⚙).
    fn tab_configurations() -> Vec<(&'static str, Node, u64)> {
        let tab = |f: fn(&mut Node)| (tab_bar(|n| f(&mut n.children[2])), 4503);
        let configs = vec![
            ("plain", tab(|_| {})),
            ("icon", tab(|t| *t.props.icon_mut() = "home".into())),
            ("icon_styled", tab(|t| {
                *t.props.icon_mut() = "star".into();
                *t.props.icon_size_mut() = 32.0;
                *t.props.color_mut() = ColorRef::Custom([0x12, 0x34, 0x56, 0xFF]);
                *t.props.icon_inline_mut() = true;
                t.props.padding = [0.0, 0.0, 8.0, 0.0];
            })),
            ("empty_label", tab(|t| t.props.text_mut().clear())),
            ("in_toggle_bar", (tab_bar(|n| { n.props.tab_bar_mut().style = TabBarStyle::ToggleButton; *n.children[2].props.icon_mut() = "home".into(); }), 4503)),
            ("bound_text", tab(|t| bind(&mut t.props, "text", "String"))),
        ];
        configs.into_iter().map(|(name, (node, id))| (name, node, id)).collect()
    }

    /// Clicking in the TabBar and Tab panels changes them: Keep Tab State Alive and Tab Bar Scrollable on the bar;
    /// "Edit Label Style" on a tab selects its bar.
    #[test]
    fn tab_bar_panels_edit_the_bar() {
        let size = [1500.0, 9000.0];
        fn find(shape: &egui::Shape, label: &str) -> Option<egui::Pos2> {
            match shape {
                egui::Shape::Text(t) if t.galley.job.text == label && t.pos.x > 1100.0 => Some(egui::pos2(t.pos.x, t.pos.y + t.galley.size().y / 2.0)),
                egui::Shape::Vec(v) => v.iter().find_map(|s| find(s, label)),
                _ => None,
            }
        }
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        let mut project = Project::blank("Panels");
        project.pages[0].root.children.push(tab_bar(|_| {}));
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(4249);
        app.right = RightTab::Properties;
        // The switches sit at the right end of their rows.
        for label in ["Keep Tab State Alive", "Tab Bar Scrollable"] {
            let output = crate::audit::ui_test::frame(&ctx, &mut app, size, vec![]);
            let at = output.shapes.iter().find_map(|s| find(&s.shape, label)).unwrap_or_else(|| panic!("the {label} row"));
            crate::audit::ui_test::click_at(&ctx, &mut app, size, egui::pos2(1475.0, at.y));
        }
        let t = app.project.pages[0].root.find(4249).unwrap().props.tab_bar();
        assert!(t.keep_alive && t.scrollable);
        // A tab's "Edit Label Style" goes back to its bar.
        app.selected = Some(4503);
        let output = crate::audit::ui_test::frame(&ctx, &mut app, size, vec![]);
        let at = output.shapes.iter().find_map(|s| find(&s.shape, "Edit Label Style")).expect("the Edit Label Style button");
        crate::audit::ui_test::click_at(&ctx, &mut app, size, egui::pos2(at.x + 10.0, at.y));
        assert_eq!(app.selected, Some(4249));
    }

    /// A widget of `kind` (id 4244) changed by `f`, its children and their descendants numbered from 4701, so that
    /// nothing in the panel depends on the ids a new widget draws.
    fn paged(kind: Kind, f: impl FnOnce(&mut Node)) -> Node {
        let mut n = Node::new(kind);
        n.id = 4244;
        f(&mut n);
        let mut next = 4701;
        fn number(n: &mut Node, next: &mut u64) {
            for c in &mut n.children {
                c.id = *next;
                *next += 1;
                number(c, next);
            }
        }
        number(&mut n, &mut next);
        n
    }

    /// The PageView panel before it moved to the registry (phase 4): new; every option changed (vertical, swiping off,
    /// Keep Page State Alive, Update Page on Swipe, a margin, Initial Page Index); the indicator hidden; the indicator
    /// styled (alignment, padding, colours, dots, spacing, expansion factor, radius, outline); a width in % and an
    /// infinite height; every ⚙; the second page active; five pages, the last active; a single page; Indicator
    /// Properties folded.
    fn page_view_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("plain", paged(Kind::PageView, |_| {}), &[]),
            ("options", paged(Kind::PageView, |n| {
                let v = n.props.page_view_mut();
                v.vertical = true;
                v.allow_swipe = false;
                v.keep_alive = true;
                v.update_on_swipe = true;
                v.margin = [4.0, 8.0, 12.0, 16.0];
                v.initial_index = 2;
            }), &[]),
            ("no_indicator", paged(Kind::PageView, |n| n.props.page_view_mut().show_indicator = false), &[]),
            ("indicator_styled", paged(Kind::PageView, |n| {
                let v = n.props.page_view_mut();
                v.indicator_x = -1.0;
                v.indicator_y = -1.0;
                v.indicator_padding = [2.0, 4.0, 6.0, 8.0];
                v.active_color = ColorRef::Custom([0x12, 0x34, 0x56, 0xFF]);
                v.inactive_color = ColorRef::theme("Secondary");
                v.dot_width = 12.0;
                v.dot_height = 6.0;
                v.spacing = 4.5;
                v.expansion_factor = 3.0;
                v.radius = 2.0;
                v.outline = true;
            }), &[]),
            ("sized", paged(Kind::PageView, |n| {
                n.props.width_mode = SizeMode::Fixed;
                n.props.width = 80.0;
                n.props.spec.insert("width_unit".into(), "%".into());
                n.props.height_mode = SizeMode::Fill;
            }), &[]),
            ("bound", paged(Kind::PageView, |n| {
                for (key, ty) in [("width", "Double"), ("height", "Double"), ("initial_page_index", "Integer"), ("indicator_inactive", "Color"), ("indicator_active", "Color"),
                    ("dot_width", "Double"), ("dot_height", "Double"), ("dot_spacing", "Double"), ("expansion_factor", "Double"), ("dot_radius", "Double")] {
                    bind(&mut n.props, key, ty);
                }
            }), &[]),
            ("active_page_2", paged(Kind::PageView, |n| { n.props.spec.insert("active_page".into(), "1".into()); }), &[]),
            ("five_pages", paged(Kind::PageView, |n| {
                n.children.push(crate::widgets::tab_bar::default_tab_page());
                n.children.push(crate::widgets::tab_bar::default_tab_page());
                n.props.spec.insert("active_page".into(), "4".into());
            }), &[]),
            ("one_page", paged(Kind::PageView, |n| n.children.truncate(1)), &[]),
            ("indicator_folded", paged(Kind::PageView, |_| {}), &["Indicator Properties"]),
        ];
        configs.into_iter().map(|(name, node, clicks)| (name, node, 4244, clicks)).collect()
    }

    /// The Carousel panel before it moved to the registry: new; every option changed (vertical, Initial index, loop
    /// off, centred items, viewport fraction, shrink factor 0); auto play on with its duration and delay (and Replay,
    /// which has no row); a width in % and an infinite height; every ⚙; the second page active; a single page; Auto
    /// Play Properties folded.
    fn carousel_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("plain", paged(Kind::Carousel, |_| {}), &[]),
            ("options", paged(Kind::Carousel, |n| {
                let c = n.props.carousel_mut();
                c.vertical = true;
                c.initial_index = 2;
                c.loop_items = false;
                c.center_items = true;
                c.viewport_fraction = 0.8;
                c.shrink_factor = 0.0;
            }), &[]),
            ("auto_play", paged(Kind::Carousel, |n| {
                let c = n.props.carousel_mut();
                c.auto_play = true;
                c.auto_play_duration_ms = 1200;
                c.auto_play_delay_ms = 3000;
                c.replay = true;
            }), &[]),
            ("sized", paged(Kind::Carousel, |n| {
                n.props.width_mode = SizeMode::Fixed;
                n.props.width = 90.0;
                n.props.spec.insert("width_unit".into(), "%".into());
                n.props.height_mode = SizeMode::Fill;
            }), &[]),
            ("bound", paged(Kind::Carousel, |n| {
                for (key, ty) in [("width", "Double"), ("height", "Double"), ("center_items", "Boolean"), ("viewport_fraction", "Double"), ("shrink_factor", "Double"),
                    ("auto_play", "Boolean"), ("auto_play_duration", "Integer"), ("auto_play_delay", "Integer")] {
                    bind(&mut n.props, key, ty);
                }
            }), &[]),
            ("active_page_2", paged(Kind::Carousel, |n| { n.props.spec.insert("active_page".into(), "1".into()); }), &[]),
            ("one_page", paged(Kind::Carousel, |n| n.children.truncate(1)), &[]),
            ("auto_play_folded", paged(Kind::Carousel, |_| {}), &["Auto Play Properties"]),
        ];
        configs.into_iter().map(|(name, node, clicks)| (name, node, 4244, clicks)).collect()
    }

    /// The Expandable panel before it moved to the registry: new; every option changed (expanded view, initially
    /// expanded, the tap switches, a background, the header at the start, a fixed size); no icon; its icons, size and
    /// colour; an empty header; every ⚙ (the header's text, the background, the icons, their size and colour, Tap Body
    /// to Expand, the size); Icon Properties folded.
    fn expandable_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("plain", paged(Kind::Expandable, |_| {}), &[]),
            ("options", paged(Kind::Expandable, |n| {
                spec(&mut n.props, &[("view", "Expanded"), ("initial", "true"), ("tap_header", "false"), ("tap_expand", "true"), ("tap_collapse", "true"),
                    ("background", "Primary"), ("header_align", "Start")]);
                n.props.width_mode = SizeMode::Fixed;
                n.props.width = 240.0;
                n.props.height_mode = SizeMode::Fixed;
                n.props.height = 120.0;
                *n.props.text_mut() = "Details".into();
            }), &[]),
            ("no_icon", paged(Kind::Expandable, |n| spec(&mut n.props, &[("has_icon", "false")])), &[]),
            ("icons", paged(Kind::Expandable, |n| {
                spec(&mut n.props, &[("collapsed_icon", "add"), ("expanded_icon", "remove"), ("icon_size", "20"), ("icon_color", "#e53935ff"), ("header_align", "End")]);
            }), &[]),
            ("empty_header", paged(Kind::Expandable, |n| n.props.text_mut().clear()), &[]),
            ("bound", paged(Kind::Expandable, |n| {
                for (key, ty) in [("text", "String"), ("background", "Color"), ("collapsed_icon", "String"), ("expanded_icon", "String"), ("icon_size", "Double"),
                    ("icon_color", "Color"), ("tap_expand", "Boolean"), ("width", "Double"), ("height", "Double")] {
                    bind(&mut n.props, key, ty);
                }
            }), &[]),
            ("icons_folded", paged(Kind::Expandable, |_| {}), &["Icon Properties"]),
        ];
        configs.into_iter().map(|(name, node, clicks)| (name, node, 4244, clicks)).collect()
    }

    /// The StickyHeader panel before it moved to the registry: new; Allow Header Overlap on; its ⚙.
    fn sticky_header_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", paged(Kind::StickyHeader, |_| {})),
            ("overlap", paged(Kind::StickyHeader, |n| spec(&mut n.props, &[("overlap", "true")]))),
            ("bound", paged(Kind::StickyHeader, |n| bind(&mut n.props, "overlap", "Boolean"))),
        ]
    }

    /// The ProgressBar panel before it moved to the registry: new (circular); linear with a fixed width; a diameter in
    /// %; a start angle without animation; other colours and value; no centre text; the text block styled; a theme
    /// widget style; every ⚙ (circular, then linear).
    fn progress_bar_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("plain", node(Kind::ProgressBar, |_| {}), &[]),
            ("linear", node(Kind::ProgressBar, |p| {
                *p.circular_mut() = false;
                p.width_mode = SizeMode::Fixed;
                p.width = 220.0;
                p.height = 8.0;
            }), &[]),
            ("linear_fill", node(Kind::ProgressBar, |p| *p.circular_mut() = false), &[]),
            ("diameter_percent", node(Kind::ProgressBar, |p| {
                p.form_mut().diameter = 40.0;
                p.spec.insert("diameter_unit".into(), "%".into());
            }), &[]),
            ("angle", node(Kind::ProgressBar, |p| { p.form_mut().start_angle = Some(90.0); p.form_mut().animate = false; }), &[]),
            ("colors", node(Kind::ProgressBar, |p| {
                *p.value_mut() = 0.25;
                *p.color_mut() = ColorRef::Custom([0x12, 0x34, 0x56, 0xFF]);
                *p.fill_mut() = ColorRef::theme("Secondary");
                p.form_mut().diameter = 0.0;
            }), &[]),
            ("no_text", node(Kind::ProgressBar, |p| p.text_mut().clear()), &[]),
            ("styled_text", node(Kind::ProgressBar, styled_text_block), &[]),
            ("theme_style", node(Kind::ProgressBar, |p| { p.widget_theme = 781; *p.value_mut() = 0.8; }), &[]),
            ("bound", node(Kind::ProgressBar, |p| {
                for (key, ty) in [("value", "Double"), ("diameter", "Double"), ("height", "Double"), ("start_angle", "Double"), ("animate", "Boolean"), ("color", "Color"),
                    ("fill", "Color"), ("text", "String"), ("font_size", "Double"), ("line_height", "Double"), ("letter_spacing", "Double")] {
                    bind(p, key, ty);
                }
            }), &[]),
            ("bound_linear", node(Kind::ProgressBar, |p| {
                *p.circular_mut() = false;
                for (key, ty) in [("value", "Double"), ("height", "Double"), ("animate", "Boolean"), ("width", "Double")] {
                    bind(p, key, ty);
                }
            }), &[]),
        ];
        configs.into_iter().map(|(name, node, clicks)| (name, node, 4244, clicks)).collect()
    }

    /// The Timer panel before it moved to the registry: new; counting up in HH:mm:ss; another time and interval; the
    /// text block styled; every ⚙ of the text block; Timer Text Style folded.
    fn timer_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("plain", node(Kind::Timer, |_| {}), &[]),
            ("count_up", node(Kind::Timer, |p| { p.form_mut().count_up = true; p.form_mut().timer_format = "HH:mm:ss".into(); }), &[]),
            ("times", node(Kind::Timer, |p| { *p.value_mut() = 90.5; p.form_mut().update_interval_ms = 250.0; p.form_mut().timer_format = "ss".into(); }), &[]),
            ("styled_text", node(Kind::Timer, styled_text_block), &[]),
            ("bound", node(Kind::Timer, |p| {
                for (key, ty) in [("color", "Color"), ("font_size", "Double"), ("line_height", "Double"), ("letter_spacing", "Double")] {
                    bind(p, key, ty);
                }
            }), &[]),
            ("style_folded", node(Kind::Timer, |_| {}), &["Timer Text Style"]),
        ];
        configs.into_iter().map(|(name, node, clicks)| (name, node, 4244, clicks)).collect()
    }

    /// The Tooltip panel before it moved to the registry: new (an empty message, then a Text child); every option
    /// (Long Press, Above, a message); Manual; every spec row changed (on focus, tail, colour, offset, radius,
    /// elevation, durations); the text block styled; every ⚙.
    fn tooltip_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", paged(Kind::Tooltip, |_| {})),
            ("empty_message", paged(Kind::Tooltip, |n| { n.props.text_mut().clear(); let mut t = Node::new(Kind::Text); *t.props.text_mut() = "Hover".into(); n.children.push(t); })),
            ("options", paged(Kind::Tooltip, |n| { *n.props.text_mut() = "Help me".into(); n.props.form_mut().tooltip_trigger = "Long Press".into(); n.props.form_mut().prefer_above = true; })),
            ("manual", paged(Kind::Tooltip, |n| n.props.form_mut().tooltip_trigger = "Manual".into())),
            ("spec", paged(Kind::Tooltip, |n| spec(&mut n.props, &[("focus", "true"), ("tail_w", "30"), ("tail_l", "10"), ("background", "#123456ff"), ("offset", "6"),
                ("radius", "4"), ("elevation", "2"), ("wait", "200"), ("show", "3000")]))),
            ("styled_text", paged(Kind::Tooltip, |n| styled_text_block(&mut n.props))),
            ("bound", paged(Kind::Tooltip, |n| {
                for (key, ty) in [("text", "String"), ("color", "Color"), ("font_size", "Double"), ("line_height", "Double"), ("letter_spacing", "Double"), ("tail_w", "Double"),
                    ("tail_l", "Double"), ("background", "Color"), ("offset", "Double"), ("radius", "Double"), ("elevation", "Double"), ("wait", "Double"), ("show", "Double")] {
                    bind(&mut n.props, key, ty);
                }
            })),
        ]
    }

    /// The AspectRatio panel before it moved to the registry: new (Custom 1.0); a custom value; each preset kind (16:9,
    /// 3:4); the value from a variable (no ⚙ shown).
    fn aspect_ratio_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", paged(Kind::AspectRatio, |_| {})),
            ("custom", paged(Kind::AspectRatio, |n| *n.props.aspect_mut() = 1.75)),
            ("wide", paged(Kind::AspectRatio, |n| { n.props.spec.insert("ratio".into(), "16:9".into()); *n.props.aspect_mut() = 16.0 / 9.0; })),
            ("portrait", paged(Kind::AspectRatio, |n| { n.props.spec.insert("ratio".into(), "3:4".into()); *n.props.aspect_mut() = 0.75; })),
            ("bound", paged(Kind::AspectRatio, |n| bind(&mut n.props, "aspect", "Double"))),
        ]
    }

    /// The Blur panel before it moved to the registry: new; Sigma X and Y apart; Should Apply Blur off; Backdrop on;
    /// the colour, radius and sigma from variables (no ⚙ shown).
    fn blur_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", paged(Kind::Blur, |_| {})),
            ("sigmas", paged(Kind::Blur, |n| { *n.props.value_mut() = 10.0; n.props.form_mut().sigma_y = Some(2.5); })),
            ("no_blur", paged(Kind::Blur, |n| n.props.form_mut().apply_blur = false)),
            ("backdrop", paged(Kind::Blur, |n| { n.props.form_mut().backdrop = true; *n.props.radius_mut() = 0.0; *n.props.fill_mut() = ColorRef::theme("Primary"); })),
            ("bound", paged(Kind::Blur, |n| { bind(&mut n.props, "value", "Double"); bind(&mut n.props, "radius", "Double"); bind(&mut n.props, "fill", "Color"); })),
        ]
    }

    /// The Transform panel before it moved to the registry: new (Rotate 0); a rotation with its origin and animation;
    /// Scale; Translate; an old Scale slider value without a type; every ⚙.
    fn transform_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", paged(Kind::Transform, |_| {})),
            ("rotate", paged(Kind::Transform, |n| spec(&mut n.props, &[("rotate", "45"), ("origin", "Top Left"), ("animate", "true")]))),
            ("scale", paged(Kind::Transform, |n| spec(&mut n.props, &[("type", "Scale"), ("scale", "1.5"), ("origin", "Bottom Right")]))),
            ("translate", paged(Kind::Transform, |n| spec(&mut n.props, &[("type", "Translate"), ("dx", "12"), ("dy", "-4")]))),
            ("legacy_scale", paged(Kind::Transform, |n| *n.props.value_mut() = 2.0)),
            ("bound", paged(Kind::Transform, |n| {
                spec(&mut n.props, &[("type", "Translate")]);
                for key in ["rotate", "scale", "dx", "dy"] {
                    bind(&mut n.props, key, "Double");
                }
            })),
            ("bound_rotate", paged(Kind::Transform, |n| bind(&mut n.props, "rotate", "Double"))),
        ]
    }

    /// The Form panel before it moved to the registry: new (three fields, Spacing 12); another spacing; no spacing;
    /// Spacing from a variable; without children.
    fn form_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", paged(Kind::Form, |_| {})),
            ("spacing", paged(Kind::Form, |n| *n.props.spacing_mut() = 27.5)),
            ("zero", paged(Kind::Form, |n| *n.props.spacing_mut() = 0.0)),
            ("bound", paged(Kind::Form, |n| bind(&mut n.props, "spacing", "Double"))),
            ("empty", paged(Kind::Form, |n| n.children.clear())),
        ]
    }

    /// The ConditionalBuilder panel before it moved to the registry: new (IF and ELSE empty); a condition; two Else If
    /// with named branches (a Text in a slot, a Container) and the third branch shown; an Else If without its branch
    /// yet (the panel adds it); a branch more than the conditions (the panel takes it away); the first condition's
    /// menu of Boolean variables open.
    fn conditional_builder_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        let named = |n: &mut Node| {
            *n.props.label_mut() = "flag".into();
            spec(&mut n.props, &[("else_if", "ready\n"), ("cb_branches", "3"), ("cb_show", "2")]);
            let mut slot = Node::new(Kind::PlaceholderWidget);
            let mut t = Node::new(Kind::Text);
            t.name = "Greeting".into();
            slot.children.push(t);
            let mut c = Node::new(Kind::Container);
            c.name = "Panel".into();
            n.children = vec![slot, c, Node::new(Kind::PlaceholderWidget)];
        };
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("plain", paged(Kind::ConditionalBuilder, |_| {}), &[]),
            ("condition", paged(Kind::ConditionalBuilder, |n| *n.props.label_mut() = "flag".into()), &[]),
            ("else_ifs", paged(Kind::ConditionalBuilder, named), &[]),
            ("new_branch", paged(Kind::ConditionalBuilder, |n| spec(&mut n.props, &[("else_if", "ready")])), &[]),
            ("extra_branch", paged(Kind::ConditionalBuilder, |n| n.children.push(Node::new(Kind::Text))), &[]),
            ("menu", paged(Kind::ConditionalBuilder, |_| {}), &["Unset"]),
        ];
        configs.into_iter().map(|(name, node, clicks)| (name, node, 4244, clicks)).collect()
    }

    /// The MouseRegion panel before it moved to the registry: new; Opaque and another cursor; Opaque from a variable.
    fn mouse_region_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", paged(Kind::MouseRegion, |_| {})),
            ("options", paged(Kind::MouseRegion, |n| spec(&mut n.props, &[("opaque", "true"), ("cursor", "Grab")]))),
            ("click", paged(Kind::MouseRegion, |n| { spec(&mut n.props, &[("cursor", "Click")]); n.children.push(Node::new(Kind::Text)); })),
            ("bound", paged(Kind::MouseRegion, |n| bind(&mut n.props, "opaque", "Boolean"))),
        ]
    }

    /// The Draggable panel before it moved to the registry: new; each data type with a value; Child When Dragging and
    /// Use Custom Feedback on, their sections folded (by default) then opened; the value from a variable.
    fn draggable_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("plain", paged(Kind::Draggable, |_| {}), &[]),
            ("integer", paged(Kind::Draggable, |n| spec(&mut n.props, &[("type", "Integer"), ("value", "7")])), &[]),
            ("double", paged(Kind::Draggable, |n| spec(&mut n.props, &[("type", "Double"), ("value", "2.5")])), &[]),
            ("boolean", paged(Kind::Draggable, |n| spec(&mut n.props, &[("type", "Boolean"), ("value", "true")])), &[]),
            ("feedback", paged(Kind::Draggable, |n| spec(&mut n.props, &[("value", "card"), ("child_when_dragging", "true"), ("custom_feedback", "true")])), &[]),
            ("open", paged(Kind::Draggable, |_| {}), &["Child When Dragging", "Feedback"]),
            ("feedback_open", paged(Kind::Draggable, |n| spec(&mut n.props, &[("child_when_dragging", "true"), ("custom_feedback", "true")])), &["Child When Dragging", "Feedback"]),
            ("bound", paged(Kind::Draggable, |n| bind(&mut n.props, "value", "String")), &[]),
        ];
        configs.into_iter().map(|(name, node, clicks)| (name, node, 4244, clicks)).collect()
    }

    /// The DragTarget panel before it moved to the registry: new (Primary border); a custom colour; no colour; the
    /// colour, height and radius from variables.
    fn drag_target_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", paged(Kind::DragTarget, |_| {})),
            ("custom", paged(Kind::DragTarget, |n| *n.props.border_color_mut() = ColorRef::Custom([0x12, 0x34, 0x56, 0xFF]))),
            ("none", paged(Kind::DragTarget, |n| *n.props.border_color_mut() = ColorRef::None)),
            ("bound", paged(Kind::DragTarget, |n| { bind(&mut n.props, "border_color", "Color"); bind(&mut n.props, "height", "Double"); bind(&mut n.props, "radius", "Double"); })),
        ]
    }

    /// The SwipeableStack panel before it moved to the registry: new (three cards); Loop and a direction; every number
    /// and the card padding set; every ⚙; the third card active.
    fn swipeable_stack_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", paged(Kind::SwipeableStack, |_| {})),
            ("options", paged(Kind::SwipeableStack, |n| spec(&mut n.props, &[("loop", "true"), ("direction", "Vertical")]))),
            ("numbers", paged(Kind::SwipeableStack, |n| spec(&mut n.props, &[("count", "5"), ("scale", "0.8"), ("threshold", "0.3"), ("max_angle", "20"), ("offset_x", "4"),
                ("offset_y", "-8"), ("card_pad", "4,8,4,8")]))),
            ("bound", paged(Kind::SwipeableStack, |n| {
                bind(&mut n.props, "loop", "Boolean");
                bind(&mut n.props, "count", "Integer");
                for key in ["scale", "threshold", "max_angle", "offset_x", "offset_y", "height"] {
                    bind(&mut n.props, key, "Double");
                }
            })),
            ("active", paged(Kind::SwipeableStack, |n| spec(&mut n.props, &[("active_page", "2")]))),
        ]
    }

    /// The FlippableCard panel before it moved to the registry: new; the back edited; every option changed (no flip on
    /// tap, vertical, 800 ms); the ⚙ of Flip on Tap and of the duration.
    fn flippable_card_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", paged(Kind::FlippableCard, |_| {})),
            ("back", paged(Kind::FlippableCard, |n| spec(&mut n.props, &[("back", "true")]))),
            ("options", paged(Kind::FlippableCard, |n| spec(&mut n.props, &[("flip_tap", "false"), ("direction", "Vertical"), ("duration", "800")]))),
            ("bound", paged(Kind::FlippableCard, |n| { bind(&mut n.props, "flip_tap", "Boolean"); bind(&mut n.props, "duration", "Integer"); })),
        ]
    }

    /// The Markdown panel before it moved to the registry: new; another text, not selectable; no text; Data and
    /// Selectable from variables.
    fn markdown_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", paged(Kind::Markdown, |_| {})),
            ("custom", paged(Kind::Markdown, |n| { *n.props.text_mut() = "Plain *words*".into(); n.props.form_mut().selectable = false; })),
            ("empty", paged(Kind::Markdown, |n| n.props.text_mut().clear())),
            ("bound_data", paged(Kind::Markdown, |n| bind(&mut n.props, "text", "String"))),
            ("bound_selectable", paged(Kind::Markdown, |n| bind(&mut n.props, "selectable", "Boolean"))),
        ]
    }

    /// The HtmlView panel before it moved to the registry: new; other HTML; none; its text from a variable (the
    /// panel has no ⚙, the export reads it).
    fn html_view_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", paged(Kind::HtmlView, |_| {})),
            ("custom", paged(Kind::HtmlView, |n| *n.props.text_mut() = "<p>One <i>line</i></p>".into())),
            ("empty", paged(Kind::HtmlView, |n| n.props.text_mut().clear())),
            ("bound", paged(Kind::HtmlView, |n| bind(&mut n.props, "text", "String"))),
        ]
    }

    /// The Barcode panel before it moved to the registry: new (QR code); another 2D type; a 1D code without its text;
    /// a value, size and colours; a width in % and an infinite height; emptied sizes and Unset colours; every ⚙.
    fn barcode_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", paged(Kind::Barcode, |_| {})),
            ("aztec", paged(Kind::Barcode, |n| spec(&mut n.props, &[("type", "Aztec"), ("show_text", "false")]))),
            ("one_d", paged(Kind::Barcode, |n| spec(&mut n.props, &[("dims", "1D Barcode"), ("type1", "EAN-13"), ("show_text", "false")]))),
            ("styled", paged(Kind::Barcode, |n| spec(&mut n.props, &[("value", "hello"), ("w", "250"), ("h", "120"), ("fg", "#123456ff"), ("bg", "Primary")]))),
            ("percent", paged(Kind::Barcode, |n| spec(&mut n.props, &[("w", "50"), ("w_unit", "%"), ("h", "inf")]))),
            ("emptied", paged(Kind::Barcode, |n| spec(&mut n.props, &[("w", ""), ("h", ""), ("fg", ""), ("bg", ""), ("value", "")]))),
            ("bound", paged(Kind::Barcode, |n| {
                bind(&mut n.props, "value", "String");
                bind(&mut n.props, "w", "Double");
                bind(&mut n.props, "h", "Double");
                bind(&mut n.props, "fg", "Color");
                bind(&mut n.props, "bg", "Color");
                bind(&mut n.props, "show_text", "Boolean");
            })),
        ]
    }

    /// The LottieAnimation panel before it moved to the registry: new; an asset; every option changed (no Auto Animate,
    /// Once, a frame rate, a size, Cover); sizes in %; an emptied path and frame rate; every ⚙.
    fn lottie_animation_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", paged(Kind::LottieAnimation, |_| {})),
            ("asset", paged(Kind::LottieAnimation, |n| spec(&mut n.props, &[("source", "Asset"), ("path", "assets/lottie/hello.json")]))),
            ("options", paged(Kind::LottieAnimation, |n| spec(&mut n.props, &[("auto", "false"), ("type", "Once"), ("frame_rate", "30"), ("w", "120"), ("h", "90"), ("fit", "Cover")]))),
            ("percent", paged(Kind::LottieAnimation, |n| spec(&mut n.props, &[("w", "40"), ("w_unit", "%"), ("h", "25"), ("h_unit", "%")]))),
            ("emptied", paged(Kind::LottieAnimation, |n| spec(&mut n.props, &[("path", ""), ("frame_rate", "")]))),
            ("bound", paged(Kind::LottieAnimation, |n| {
                bind(&mut n.props, "path", "String");
                bind(&mut n.props, "auto", "Boolean");
                bind(&mut n.props, "w", "Double");
                bind(&mut n.props, "h", "Double");
            })),
        ]
    }

    /// The RiveAnimation panel before it moved to the registry: new (the file loading); the file read (Main Loop
    /// ticked); another artboard and its animation; an artboard without animations; a file not found; no path; every
    /// option changed and the preview playing; the Animations folded; every ⚙.
    fn rive_animation_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        const READY: &str = "https://example.com/fingerprint-ready.riv";
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("plain", paged(Kind::RiveAnimation, |_| {}), &[]),
            ("ready", paged(Kind::RiveAnimation, |n| spec(&mut n.props, &[("path", READY)])), &[]),
            ("second", paged(Kind::RiveAnimation, |n| spec(&mut n.props, &[("path", READY), ("artboard", "Second"), ("animations", "Spin, Gone")])), &[]),
            ("still", paged(Kind::RiveAnimation, |n| spec(&mut n.props, &[("path", READY), ("artboard", "Still"), ("animations", "")])), &[]),
            ("missing", paged(Kind::RiveAnimation, |n| spec(&mut n.props, &[("path", "missing-fingerprint.riv")])), &[]),
            ("no_path", paged(Kind::RiveAnimation, |n| spec(&mut n.props, &[("path", "")])), &[]),
            ("options", paged(Kind::RiveAnimation, |n| spec(&mut n.props, &[("path", READY), ("source", "Asset"), ("type", "Continuous"), ("auto", "false"), ("w", "300"),
                ("h", "inf"), ("fit", "Contain"), ("preview", "true"), ("animations", "Intro, Idle")])), &[]),
            ("folded", paged(Kind::RiveAnimation, |n| spec(&mut n.props, &[("path", READY)])), &["Animations"]),
            ("bound", paged(Kind::RiveAnimation, |n| {
                spec(&mut n.props, &[("path", READY)]);
                bind(&mut n.props, "path", "String");
                bind(&mut n.props, "auto", "Boolean");
                bind(&mut n.props, "w", "Double");
                bind(&mut n.props, "h", "Double");
            }), &[]),
        ];
        configs.into_iter().map(|(name, node, clicks)| (name, node, 4244, clicks)).collect()
    }

    /// The widget's own Width and Height as the size pair stores them (`None`: unset, ∞: Fill), a share of the screen
    /// when `percent`.
    fn sized(p: &mut WidgetProps, width: Option<f32>, height: Option<f32>, percent: bool) {
        let mode = |v: Option<f32>| match v { None => SizeMode::Auto, Some(x) if x.is_infinite() => SizeMode::Fill, Some(_) => SizeMode::Fixed };
        p.width_mode = mode(width);
        p.height_mode = mode(height);
        if let Some(w) = width.filter(|w| w.is_finite()) { p.width = w; }
        if let Some(h) = height.filter(|h| h.is_finite()) { p.height = h; }
        if percent {
            p.spec.insert("width_unit".into(), "%".into());
            p.spec.insert("height_unit".into(), "%".into());
        }
    }

    /// The VideoPlayer panel before it moved to the registry: new; every option changed (an aspect ratio, an asset,
    /// Auto Play, no loop, controls, full screen, a speed menu, no preload, no pause); a fixed width and an infinite
    /// height; sizes in %; an emptied path and aspect ratio; every ⚙.
    fn video_player_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", paged(Kind::VideoPlayer, |_| {})),
            ("options", paged(Kind::VideoPlayer, |n| spec(&mut n.props, &[("aspect", "1.78"), ("source", "Asset"), ("path", "assets/videos/intro.mp4"), ("autoplay", "true"),
                ("loop", "false"), ("controls", "false"), ("fullscreen", "false"), ("speed", "true"), ("preload", "false"), ("pause_nav", "false")]))),
            ("sized", paged(Kind::VideoPlayer, |n| sized(&mut n.props, Some(320.0), Some(f32::INFINITY), false))),
            ("percent", paged(Kind::VideoPlayer, |n| sized(&mut n.props, Some(80.0), Some(40.0), true))),
            ("emptied", paged(Kind::VideoPlayer, |n| spec(&mut n.props, &[("path", ""), ("aspect", "")]))),
            // Load on Page Load has no ⚙ and its code reads the switch: a binding of it does nothing (a warning of the
            // project, `widgets::binding_keys`), so it isn't bound here.
            ("bound", paged(Kind::VideoPlayer, |n| {
                for (key, ty) in [("width", "Double"), ("height", "Double"), ("path", "String"), ("autoplay", "Boolean"), ("loop", "Boolean"), ("controls", "Boolean"),
                    ("fullscreen", "Boolean"), ("speed", "Boolean"), ("pause_nav", "Boolean")] {
                    bind(&mut n.props, key, ty);
                }
            })),
        ]
    }

    /// The AudioPlayer panel before it moved to the registry: new; every option changed (a title, an asset, no pause,
    /// playing in background, colours, an elevation); the Title Text Style changed; the Playback Duration Text Style
    /// changed; emptied colours and size; every ⚙; Audio Options and Audio Player Properties folded.
    fn audio_player_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("plain", paged(Kind::AudioPlayer, |_| {}), &[]),
            ("options", paged(Kind::AudioPlayer, |n| spec(&mut n.props, &[("title", "Morning"), ("source", "Asset"), ("path", "assets/audios/morning.mp3"), ("pause_nav", "false"),
                ("background", "Enabled"), ("fill", "#123456ff"), ("button", "Secondary"), ("active", "Tertiary"), ("inactive", "#00ff00ff"), ("elevation", "4")])), &[]),
            ("styled", paged(Kind::AudioPlayer, |n| styled_text_block(&mut n.props)), &[]),
            ("duration", paged(Kind::AudioPlayer, |n| spec(&mut n.props, &[("duration.style", "Body Small"), ("duration.size", "13"), ("duration.color", "Primary")])), &[]),
            ("emptied", paged(Kind::AudioPlayer, |n| spec(&mut n.props, &[("fill", ""), ("button", ""), ("active", ""), ("inactive", ""), ("duration.size", ""), ("title", ""), ("path", "")])), &[]),
            ("bound", paged(Kind::AudioPlayer, |n| {
                for (key, ty) in [("title", "String"), ("path", "String"), ("pause_nav", "Boolean"), ("fill", "Color"), ("button", "Color"), ("active", "Color"), ("inactive", "Color"),
                    ("elevation", "Double"), ("font_size", "Double"), ("color", "Color"), ("line_height", "Double"), ("letter_spacing", "Double"), ("duration.size", "Double"),
                    ("duration.color", "Color")] {
                    bind(&mut n.props, key, ty);
                }
            }), &[]),
            ("folded", paged(Kind::AudioPlayer, |_| {}), &["Audio Options", "Audio Player Properties"]),
        ];
        configs.into_iter().map(|(name, node, clicks)| (name, node, 4244, clicks)).collect()
    }

    /// The YoutubePlayer panel before it moved to the registry: new; every option changed (another URL, muted, no
    /// controls, no full screen, no pause, related videos not strict); sizes; an emptied URL; every ⚙.
    fn youtube_player_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", paged(Kind::YoutubePlayer, |_| {})),
            ("options", paged(Kind::YoutubePlayer, |n| spec(&mut n.props, &[("url", "https://youtu.be/dQw4w9WgXcQ"), ("mute", "true"), ("controls", "false"), ("fullscreen", "false"),
                ("pause_nav", "false"), ("strict", "false")]))),
            ("sized", paged(Kind::YoutubePlayer, |n| sized(&mut n.props, Some(f32::INFINITY), Some(220.0), false))),
            ("percent", paged(Kind::YoutubePlayer, |n| sized(&mut n.props, Some(90.0), Some(30.0), true))),
            ("emptied", paged(Kind::YoutubePlayer, |n| spec(&mut n.props, &[("url", "")]))),
            ("bound", paged(Kind::YoutubePlayer, |n| {
                for (key, ty) in [("width", "Double"), ("height", "Double"), ("url", "String"), ("mute", "Boolean"), ("controls", "Boolean"), ("fullscreen", "Boolean"),
                    ("pause_nav", "Boolean"), ("strict", "Boolean")] {
                    bind(&mut n.props, key, ty);
                }
            })),
        ]
    }

    /// The MediaDisplay panel before it moved to the registry: new; the image options changed (a path, a size, a
    /// radius, a fit, cached); the video options changed (UI Builder View Video, an aspect ratio, every switch); sizes in
    /// % and ∞; an emptied radius and aspect ratio; every ⚙; Image Properties and Video Player Properties folded.
    fn media_display_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("plain", paged(Kind::MediaDisplay, |_| {}), &[]),
            ("image", paged(Kind::MediaDisplay, |n| {
                spec(&mut n.props, &[("path", "https://example.com/photo.jpg"), ("radius", "16"), ("fit", "Contain"), ("cached", "true")]);
                sized(&mut n.props, Some(240.0), Some(180.0), false);
            }), &[]),
            ("video", paged(Kind::MediaDisplay, |n| spec(&mut n.props, &[("path", "https://example.com/clip.mp4"), ("view", "Video Player"), ("aspect", "1.5"), ("autoplay", "true"),
                ("loop", "false"), ("controls", "false"), ("fullscreen", "false"), ("speed", "true"), ("pause_nav", "false")])), &[]),
            ("percent", paged(Kind::MediaDisplay, |n| sized(&mut n.props, Some(50.0), Some(f32::INFINITY), true)), &[]),
            ("emptied", paged(Kind::MediaDisplay, |n| spec(&mut n.props, &[("radius", ""), ("aspect", ""), ("path", "")])), &[]),
            ("bound", paged(Kind::MediaDisplay, |n| {
                for (key, ty) in [("path", "String"), ("width", "Double"), ("height", "Double"), ("radius", "Double"), ("autoplay", "Boolean"), ("loop", "Boolean"),
                    ("controls", "Boolean"), ("fullscreen", "Boolean"), ("speed", "Boolean"), ("pause_nav", "Boolean")] {
                    bind(&mut n.props, key, ty);
                }
            }), &[]),
            ("folded", paged(Kind::MediaDisplay, |_| {}), &["Image Properties", "Video Player Properties"]),
        ];
        configs.into_iter().map(|(name, node, clicks)| (name, node, 4244, clicks)).collect()
    }

    /// The WebView panel before it moved to the registry: new; content from HTML; every other option changed (a URL,
    /// bypass, both scrolls); sizes (no ∞) and in %; an emptied URL; every ⚙ (the HTML's shown).
    fn web_view_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", paged(Kind::WebView, |_| {})),
            ("html", paged(Kind::WebView, |n| spec(&mut n.props, &[("html_on", "true"), ("html", "<h1>Hello</h1>\n<p>It's here</p>")]))),
            ("options", paged(Kind::WebView, |n| spec(&mut n.props, &[("url", "https://example.com/docs"), ("bypass", "true"), ("vertical", "true"), ("horizontal", "true")]))),
            ("sized", paged(Kind::WebView, |n| sized(&mut n.props, Some(360.0), Some(f32::INFINITY), false))),
            ("percent", paged(Kind::WebView, |n| sized(&mut n.props, Some(100.0), Some(60.0), true))),
            ("emptied", paged(Kind::WebView, |n| spec(&mut n.props, &[("url", "")]))),
            ("bound", paged(Kind::WebView, |n| {
                spec(&mut n.props, &[("html_on", "true")]);
                for (key, ty) in [("width", "Double"), ("height", "Double"), ("url", "String"), ("html", "String"), ("bypass", "Boolean"), ("vertical", "Boolean"),
                    ("horizontal", "Boolean")] {
                    bind(&mut n.props, key, ty);
                }
            })),
        ]
    }

    /// The PdfViewer panel before it moved to the registry: new; an asset scrolled horizontally without proxy; a custom
    /// proxy URL; a custom proxy without its URL; sizes; an emptied path; every ⚙ (the proxy URL's shown); Proxy
    /// Settings folded.
    fn pdf_viewer_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("plain", paged(Kind::PdfViewer, |_| {}), &[]),
            ("options", paged(Kind::PdfViewer, |n| spec(&mut n.props, &[("source", "Asset"), ("path", "assets/pdfs/guide.pdf"), ("horizontal", "true"), ("proxy", "false")])), &[]),
            ("custom_proxy", paged(Kind::PdfViewer, |n| spec(&mut n.props, &[("custom_proxy", "true"), ("proxy_url", "https://proxy.example/?url=")])), &[]),
            ("no_proxy_url", paged(Kind::PdfViewer, |n| spec(&mut n.props, &[("custom_proxy", "true")])), &[]),
            ("sized", paged(Kind::PdfViewer, |n| sized(&mut n.props, Some(f32::INFINITY), Some(70.0), true)), &[]),
            ("emptied", paged(Kind::PdfViewer, |n| spec(&mut n.props, &[("path", "")])), &[]),
            ("bound", paged(Kind::PdfViewer, |n| {
                spec(&mut n.props, &[("custom_proxy", "true")]);
                // Use Proxy has no ⚙ and its code reads the switch: not bound (`widgets::binding_keys`).
                for (key, ty) in [("width", "Double"), ("height", "Double"), ("path", "String"), ("horizontal", "Boolean"), ("proxy_url", "String")] {
                    bind(&mut n.props, key, ty);
                }
            }), &[]),
            ("folded", paged(Kind::PdfViewer, |_| {}), &["Proxy Settings"]),
        ];
        configs.into_iter().map(|(name, node, clicks)| (name, node, 4244, clicks)).collect()
    }

    /// The Calendar panel before it moved to the registry: new; every option changed (Classic, a date range, an initial
    /// date, colours, every switch, a row height, the header hidden, two months, a cell radius, booked dates); every
    /// style changed; emptied colours, initial date and numbers; every ⚙.
    fn calendar_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", paged(Kind::Calendar, |_| {})),
            ("options", paged(Kind::Calendar, |n| spec(&mut n.props, &[("style", "Material"), ("selection", "Date Range"), ("initial", "2026-11-13"), ("color", "#123456ff"),
                ("icon_color", "Tertiary"), ("week", "true"), ("monday", "true"), ("row_h", "48"), ("header", "Hidden"), ("months", "2"), ("cell_radius", "4.5"), ("outside", "false"),
                ("fixed", "true"), ("week_numbers", "true"), ("nav", "false"), ("booked", "2026-11-20, 2026-11-21")]))),
            ("styles", paged(Kind::Calendar, |n| spec(&mut n.props, &[("title_style", "Headline Small"), ("dow_style", "Label Small"), ("date_style", "Body Large"),
                ("selected_style", "Title Large"), ("today_style", "Body Small"), ("booked_style", "Label Large"), ("inactive_style", "Body Small")]))),
            ("emptied", paged(Kind::Calendar, |n| spec(&mut n.props, &[("color", ""), ("icon_color", ""), ("initial", ""), ("row_h", ""), ("months", ""), ("cell_radius", "")]))),
            ("bound", paged(Kind::Calendar, |n| {
                for (key, ty) in [("initial", "String"), ("color", "Color"), ("icon_color", "Color"), ("week", "Boolean"), ("monday", "Boolean"), ("row_h", "Double"),
                    ("months", "Integer"), ("cell_radius", "Double"), ("outside", "Boolean"), ("fixed", "Boolean"), ("week_numbers", "Boolean"), ("nav", "Boolean"), ("booked", "String")] {
                    bind(&mut n.props, key, ty);
                }
            })),
        ]
    }

    /// The LanguageSelector panel before it moved to the registry: new; every option changed (colours, a radius, a flag
    /// size and gap, flags shown); the text block changed; a fixed width and an infinite height; sizes in %; emptied
    /// colours and numbers; every ⚙; Text Style folded.
    fn language_selector_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("plain", paged(Kind::LanguageSelector, |_| {}), &[]),
            ("options", paged(Kind::LanguageSelector, |n| spec(&mut n.props, &[("background", "#123456ff"), ("radius", "12"), ("border", "Primary"), ("items", "Secondary Background"),
                ("icon", "Tertiary"), ("flag", "28"), ("gap", "6"), ("hide_flags", "false")])), &[]),
            ("styled", paged(Kind::LanguageSelector, |n| styled_text_block(&mut n.props)), &[]),
            ("sized", paged(Kind::LanguageSelector, |n| sized(&mut n.props, Some(240.0), Some(f32::INFINITY), false)), &[]),
            ("percent", paged(Kind::LanguageSelector, |n| sized(&mut n.props, Some(60.0), Some(10.0), true)), &[]),
            ("emptied", paged(Kind::LanguageSelector, |n| spec(&mut n.props, &[("background", ""), ("border", ""), ("radius", ""), ("flag", ""), ("gap", "")])), &[]),
            ("bound", paged(Kind::LanguageSelector, |n| {
                for (key, ty) in [("width", "Double"), ("height", "Double"), ("background", "Color"), ("radius", "Double"), ("border", "Color"), ("items", "Color"), ("icon", "Color"),
                    ("flag", "Double"), ("gap", "Double"), ("hide_flags", "Boolean"), ("font_size", "Double"), ("color", "Color"), ("line_height", "Double"), ("letter_spacing", "Double")] {
                    bind(&mut n.props, key, ty);
                }
            }), &[]),
            ("folded", paged(Kind::LanguageSelector, |_| {}), &["Text Style"]),
        ];
        configs.into_iter().map(|(name, node, clicks)| (name, node, 4244, clicks)).collect()
    }

    /// The GoogleMap panel before it moved to the registry: new; each Num Markers / Marker Type pair (a single LatLng,
    /// Document and Data Type; multiple of each); every other option changed (an asset icon, a colour, the map type and
    /// style, the centre, the zoom, every switch); an emptied centre and zoom; every ⚙ (its section has no size row);
    /// the marker's variable menu open (Marker LatLngs is a variable box, « Unset » in red, without ⚙: a click on the
    /// box lists the variables; the harness gives this widget LatLng variables); an asset icon with
    /// its Marker Image chosen (decided 17/11); Marker Document from a variable (17/11: Marker Document(s) is a variable
    /// box, "Unset" in red while it has none, as the original's).
    fn google_map_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("plain", paged(Kind::GoogleMap, |_| {}), &[]),
            ("single_latlng", paged(Kind::GoogleMap, |n| spec(&mut n.props, &[("markers", "Single"), ("marker_type", "LatLng"), ("marker_latlng", "13.1, -59.6")])), &[]),
            ("single_document", paged(Kind::GoogleMap, |n| spec(&mut n.props, &[("markers", "Single")])), &[]),
            ("single_data", paged(Kind::GoogleMap, |n| spec(&mut n.props, &[("markers", "Single"), ("marker_type", "Data Type"), ("marker_data", "place")])), &[]),
            ("multiple_latlng", paged(Kind::GoogleMap, |n| spec(&mut n.props, &[("markers", "Multiple"), ("marker_type", "LatLng"), ("marker_latlngs", "13.1, -59.6\n13.2, -59.7")])), &[]),
            ("multiple_document", paged(Kind::GoogleMap, |n| spec(&mut n.props, &[("markers", "Multiple"), ("marker_documents", "a\nb")])), &[]),
            ("multiple_data", paged(Kind::GoogleMap, |n| spec(&mut n.props, &[("markers", "Multiple"), ("marker_type", "Data Type"), ("marker_datas", "places")])), &[]),
            ("options", paged(Kind::GoogleMap, |n| spec(&mut n.props, &[("marker_icon", "Image"), ("marker_color", "Azure"), ("map_type", "Hybrid"), ("map_style", "Night"),
                ("lat", "48.8566"), ("lng", "2.3522"), ("zoom", "11"), ("interact", "false"), ("zooming", "false"), ("zoom_buttons", "false"), ("gestures", "true"),
                ("user_location", "true"), ("compass", "true"), ("toolbar", "true"), ("traffic", "true"), ("center_tap", "false"), ("update_move", "true")])), &[]),
            ("emptied", paged(Kind::GoogleMap, |n| spec(&mut n.props, &[("lat", ""), ("lng", ""), ("zoom", "")])), &[]),
            ("bound", paged(Kind::GoogleMap, |n| {
                spec(&mut n.props, &[("markers", "Multiple"), ("marker_type", "LatLng")]);
                for (key, ty) in [("width", "Double"), ("height", "Double"), ("marker_latlngs", "String"), ("lat", "Double"), ("lng", "Double"), ("zoom", "Double"),
                    ("user_location", "Boolean"), ("compass", "Boolean"), ("traffic", "Boolean"), ("center_tap", "Boolean")] {
                    bind(&mut n.props, key, ty);
                }
            }), &[]),
            ("marker_menu", paged(Kind::GoogleMap, |n| spec(&mut n.props, &[("markers", "Multiple"), ("marker_type", "LatLng")])), &["Unset"]),
            ("marker_image", paged(Kind::GoogleMap, |n| spec(&mut n.props, &[("marker_icon", "Image"), ("marker_image", "assets/pin_0123456789abcdef.png")])), &[]),
            // Marker Document from a variable (17/11: a variable box, as the original's).
            ("document_bound", paged(Kind::GoogleMap, |n| {
                spec(&mut n.props, &[("markers", "Single")]);
                bind(&mut n.props, "marker_document", "Document");
            }), &[]),
        ];
        configs.into_iter().map(|(name, node, clicks)| (name, node, 4244, clicks)).collect()
    }

    /// The StaticMap panel before it moved to the registry: new; every option changed (a key, the location, a style,
    /// zoom, tilt, rotation, a marker colour and URL, a radius, Cached, a fit); sizes and in %; emptied numbers and
    /// colour; every ⚙; Static Map Image folded.
    fn static_map_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("plain", paged(Kind::StaticMap, |_| {}), &[]),
            ("options", paged(Kind::StaticMap, |n| spec(&mut n.props, &[("key", "pk.test"), ("lat", "48.8566"), ("lng", "2.3522"), ("style", "Dark"), ("zoom", "14"), ("tilt", "30"),
                ("rotation", "45"), ("marker_color", "#ff0000ff"), ("marker_url", "https://example.com/pin.png"), ("radius", "12"), ("cached", "true"), ("fit", "Contain")])), &[]),
            ("sized", paged(Kind::StaticMap, |n| sized(&mut n.props, Some(400.0), Some(250.0), false)), &[]),
            ("percent", paged(Kind::StaticMap, |n| sized(&mut n.props, Some(80.0), Some(30.0), true)), &[]),
            ("emptied", paged(Kind::StaticMap, |n| spec(&mut n.props, &[("lat", ""), ("zoom", ""), ("marker_color", ""), ("radius", "")])), &[]),
            ("bound", paged(Kind::StaticMap, |n| {
                for (key, ty) in [("key", "String"), ("lat", "Double"), ("lng", "Double"), ("zoom", "Integer"), ("tilt", "Double"), ("rotation", "Double"), ("marker_color", "Color"),
                    ("marker_url", "String"), ("width", "Double"), ("height", "Double"), ("radius", "Double")] {
                    bind(&mut n.props, key, ty);
                }
            }), &[]),
            ("folded", paged(Kind::StaticMap, |_| {}), &["Static Map Image"]),
        ];
        configs.into_iter().map(|(name, node, clicks)| (name, node, 4244, clicks)).collect()
    }

    /// The PlacePicker panel before it moved to the registry: new; every option changed (a size, colours, elevation,
    /// border, radius, the text, the icon's size, colour and padding); the text block changed with Max Lines; no icon;
    /// an infinite width and a height in %; emptied colours and size; every ⚙; Button Text folded.
    fn place_picker_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("plain", paged(Kind::PlacePicker, |_| {}), &[]),
            ("options", paged(Kind::PlacePicker, |n| {
                spec(&mut n.props, &[("w", "250"), ("h", "48"), ("fill", "#123456ff"), ("elevation", "2"), ("border", "Primary"), ("border_w", "2"), ("radius", "12"),
                    ("icon", "map"), ("icon_size", "20"), ("icon_color", "Secondary"), ("btn_pad", "4,0,8,0")]);
                *n.props.text_mut() = "Pick a place".into();
            }), &[]),
            ("styled", paged(Kind::PlacePicker, |n| {
                styled_text_block(&mut n.props);
                spec(&mut n.props, &[("max_lines", "2")]);
            }), &[]),
            ("no_icon", paged(Kind::PlacePicker, |n| spec(&mut n.props, &[("icon", "")])), &[]),
            ("sized", paged(Kind::PlacePicker, |n| spec(&mut n.props, &[("w", "inf"), ("h", "30"), ("h_unit", "%")])), &[]),
            ("emptied", paged(Kind::PlacePicker, |n| spec(&mut n.props, &[("fill", ""), ("border", ""), ("w", ""), ("h", ""), ("max_lines", "")])), &[]),
            ("bound", paged(Kind::PlacePicker, |n| {
                for (key, ty) in [("w", "Double"), ("h", "Double"), ("fill", "Color"), ("elevation", "Double"), ("border", "Color"), ("border_w", "Double"), ("radius", "Double"),
                    ("icon", "String"), ("icon_size", "Double"), ("icon_color", "Color"), ("font_size", "Double"), ("color", "Color"), ("line_height", "Double"),
                    ("letter_spacing", "Double"), ("max_lines", "Integer")] {
                    bind(&mut n.props, key, ty);
                }
            }), &[]),
            ("folded", paged(Kind::PlacePicker, |_| {}), &["Button Text"]),
        ];
        configs.into_iter().map(|(name, node, clicks)| (name, node, 4244, clicks)).collect()
    }

    /// A Data Source set to the list variable `name` (the harness gives this widget `points` and `counts`).
    fn chart_source(p: &mut WidgetProps, key: &str, name: &str, ty: &str) {
        p.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
    }

    /// The Chart panel before it moved to the registry: new; Bar and Pie; an old chart (its type in `hint`, its points in
    /// `options`); the line's settings changed (curved off, dashed, dots, no fill); overshooting prevented; a fill colour;
    /// every chart setting changed (size, legend, background, grid, border, tooltip, the four bounds); a size in ∞ and %;
    /// typed values; a list variable; the Data Source menu open; two series, three (one from a variable); the series' ⋮
    /// menu; a series, its Line Properties and Chart Data folded; both axes open (new, every setting changed); emptied
    /// numbers and colours; every ⚙.
    fn chart_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        const AXES: &[&str] = &["X Axis Properties", "Y Axis Properties"];
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("plain", paged(Kind::Chart, |_| {}), &[]),
            ("bar", paged(Kind::Chart, |n| spec(&mut n.props, &[("type", "Bar")])), &[]),
            ("pie", paged(Kind::Chart, |n| spec(&mut n.props, &[("type", "Pie"), ("values", "30, 50, 20")])), &[]),
            ("legacy", paged(Kind::Chart, |n| {
                *n.props.hint_mut() = "Pie".into();
                *n.props.options_mut() = vec!["1".into(), "2".into(), "5".into()];
            }), &[]),
            ("line_options", paged(Kind::Chart, |n| spec(&mut n.props, &[("legend", "Sales"), ("color", "#123456ff"), ("thickness", "3"), ("curved", "false"),
                ("dashed", "true"), ("dots", "true"), ("fill_below", "false")])), &[]),
            ("overshoot", paged(Kind::Chart, |n| spec(&mut n.props, &[("overshoot", "true"), ("fill", "Tertiary")])), &[]),
            ("chart_options", paged(Kind::Chart, |n| spec(&mut n.props, &[("w", "300"), ("h", "180"), ("legend_on", "true"), ("background", "#ffffffff"), ("grid", "true"),
                ("border", "true"), ("tooltip", "true"), ("min_x", "0"), ("min_y", "-1.5"), ("max_x", "10"), ("max_y", "100")])), &[]),
            ("sized", paged(Kind::Chart, |n| spec(&mut n.props, &[("w", "inf"), ("h", "50"), ("h_unit", "%")])), &[]),
            ("typed", paged(Kind::Chart, |n| spec(&mut n.props, &[("values", "3, 7, 4")])), &[]),
            ("variable", paged(Kind::Chart, |n| chart_source(&mut n.props, "values", "points", "Double")), &[]),
            ("source_menu", paged(Kind::Chart, |_| {}), &["Unset"]),
            ("two_series", paged(Kind::Chart, |n| spec(&mut n.props, &[("series", "2"), ("values", "1, 2, 3"), ("values@1", "3, 2, 1"), ("legend", "A"), ("legend@1", "B"),
                ("color@1", "Secondary"), ("curved@1", "false"), ("dashed@1", "true"), ("fill_below@1", "false")])), &[]),
            ("three_series", paged(Kind::Chart, |n| {
                spec(&mut n.props, &[("series", "3"), ("color@2", "#00ff00ff"), ("thickness@2", "5"), ("overshoot@2", "true"), ("fill@2", "Alternate")]);
                chart_source(&mut n.props, "values@1", "counts", "Integer");
            }), &[]),
            ("series_menu", paged(Kind::Chart, |n| spec(&mut n.props, &[("series", "2")])), &["\u{e0b7}"]),
            ("folded_series", paged(Kind::Chart, |n| spec(&mut n.props, &[("series", "2")])), &["[Line] Chart Data 1"]),
            ("folded_line", paged(Kind::Chart, |_| {}), &["Line Properties"]),
            ("folded_data", paged(Kind::Chart, |_| {}), &["Chart Data"]),
            ("axes", paged(Kind::Chart, |_| {}), AXES),
            ("axes_options", paged(Kind::Chart, |n| spec(&mut n.props, &[("x_title", "Month"), ("x_title_style", "Title Small"), ("x_title_family", "Primary Family"),
                ("x_title_weight", "700 - Bold"), ("x_title_size", "16"), ("x_title_color", "Primary"), ("x_title_align", "Center"), ("x_title_shadows", "2,2,4;1,1,0"),
                ("x_title_overflow", "Ellipsis"), ("x_labels", "true"), ("x_interval", "5"), ("x_reserved", "40"), ("x_label_style", "Label Small"),
                ("x_label_family", "Primary Family"), ("x_label_weight", "300 - Light"), ("x_label_size", "10"), ("x_label_color", "#ff0000ff"), ("x_label_align", "Right"),
                ("x_label_shadows", "1,1,2"), ("x_label_overflow", "Clip"), ("y_title", "Sales"), ("y_title_style", "Body Small"), ("y_title_weight", "900 - Black"),
                ("y_title_size", "12"), ("y_title_color", "Secondary"), ("y_title_align", "Justify"), ("y_title_overflow", "Fade"), ("y_labels", "true"), ("y_interval", "20"),
                ("y_reserved", "44"), ("y_label_size", "9"), ("y_label_color", "Tertiary"), ("y_label_align", "Center"), ("y_label_overflow", "Visible")])), AXES),
            ("emptied", paged(Kind::Chart, |n| spec(&mut n.props, &[("color", ""), ("thickness", ""), ("fill", ""), ("w", ""), ("h", ""), ("background", ""), ("min_x", ""),
                ("x_title_size", ""), ("x_interval", ""), ("y_label_color", "")])), AXES),
            ("bound", paged(Kind::Chart, |n| {
                spec(&mut n.props, &[("series", "2"), ("overshoot", "true")]);
                for (key, ty) in [("legend", "String"), ("color", "Color"), ("thickness", "Double"), ("overshoot", "Boolean"), ("fill", "Color"), ("w", "Double"), ("h", "Double"),
                    ("background", "Color"), ("grid", "Boolean"), ("x_title", "String"), ("x_title_size", "Double"), ("x_title_color", "Color"), ("x_interval", "Double"),
                    ("x_reserved", "Double"), ("x_label_size", "Double"), ("x_label_color", "Color"), ("y_title", "String"), ("y_title_size", "Double"), ("y_title_color", "Color"),
                    ("y_interval", "Double"), ("y_reserved", "Double"), ("y_label_size", "Double"), ("y_label_color", "Color"), ("legend@1", "String"), ("color@1", "Color"),
                    ("thickness@1", "Double")] {
                    bind(&mut n.props, key, ty);
                }
            }), AXES),
        ];
        configs.into_iter().map(|(name, node, clicks)| (name, node, 4244, clicks)).collect()
    }

    /// The MuxBroadcast panel before it moved to the registry: a note only (live streaming is online); new; another
    /// height and its ⚙ (not shown).
    fn mux_broadcast_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", paged(Kind::MuxBroadcast, |_| {})),
            ("sized", paged(Kind::MuxBroadcast, |n| { n.props.height = 320.0; bind(&mut n.props, "height", "Double"); })),
        ]
    }

    /// The AdBanner panel before it moved to the registry: a note only (ads are online); new; another size and its ⚙
    /// (not shown).
    fn ad_banner_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", paged(Kind::AdBanner, |_| {})),
            ("sized", paged(Kind::AdBanner, |n| { n.props.height = 90.0; bind(&mut n.props, "height", "Double"); })),
        ]
    }

    /// The ChatPage panel before it moved to the registry: new; another hint and bubble colour; an emptied hint and no
    /// colour; the hint and colour from variables (the panel has no ⚙).
    fn chat_page_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", paged(Kind::ChatPage, |_| {})),
            ("custom", paged(Kind::ChatPage, |n| { *n.props.hint_mut() = "Say hi".into(); *n.props.fill_mut() = ColorRef::Custom([0x12, 0x34, 0x56, 0xFF]); })),
            ("emptied", paged(Kind::ChatPage, |n| { n.props.hint_mut().clear(); *n.props.fill_mut() = ColorRef::None; })),
            ("bound", paged(Kind::ChatPage, |n| { bind(&mut n.props, "hint", "String"); bind(&mut n.props, "fill", "Color"); })),
        ]
    }

    /// The GenUIChat panel before it moved to the registry (ChatPage's rows): new; another hint and bubble colour; an
    /// emptied hint and no colour.
    fn gen_ui_chat_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", paged(Kind::GenUIChat, |_| {})),
            ("custom", paged(Kind::GenUIChat, |n| { *n.props.hint_mut() = "Ask the agent".into(); *n.props.fill_mut() = ColorRef::theme("Tertiary"); })),
            ("emptied", paged(Kind::GenUIChat, |n| { n.props.hint_mut().clear(); *n.props.fill_mut() = ColorRef::None; })),
        ]
    }

    /// The ChatPreview panel before it moved to the registry: new; another name and message; both emptied; the name,
    /// message and tile colour from variables (the panel has no ⚙; the export reads them).
    fn chat_preview_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", paged(Kind::ChatPreview, |_| {})),
            ("custom", paged(Kind::ChatPreview, |n| { *n.props.text_mut() = "Ada Lovelace".into(); *n.props.label_mut() = "It's done".into(); *n.props.fill_mut() = ColorRef::theme("Primary"); })),
            ("emptied", paged(Kind::ChatPreview, |n| { n.props.text_mut().clear(); n.props.label_mut().clear(); })),
            ("bound", paged(Kind::ChatPreview, |n| { bind(&mut n.props, "text", "String"); bind(&mut n.props, "label", "String"); bind(&mut n.props, "fill", "Color"); })),
        ]
    }

    /// A shader widget with its settings changed by `f` (crate::shaders::ShaderSettings).
    fn shaded(kind: Kind, f: impl FnOnce(&mut crate::shaders::ShaderSettings)) -> Node {
        paged(kind, |n| f(n.props.shader_mut()))
    }

    /// The Tap Animation of a tap preset, every field set.
    fn tapped(s: &mut crate::shaders::ShaderSettings) {
        s.interactive = Some(false);
        s.persist_taps = Some(true);
        s.tap = crate::shaders::TapAnimation { curve: Some("Ease In Out".into()), duration_ms: Some(800.0), delay_ms: Some(120.0), reverse: Some(true), invert: Some(false),
            range_start: Some(0.2), range_end: Some(0.9) };
    }

    /// Explicit animation, every field set.
    fn explicit(s: &mut crate::shaders::ShaderSettings) {
        s.animation_mode = crate::shaders::AnimationMode::Explicit;
        s.curve = Some("Bounce Out".into());
        s.duration_ms = Some(1500.0);
        s.delay_ms = Some(250.0);
        s.looping = true;
        s.reverse = true;
        s.invert = true;
        s.range_start = Some(0.1);
        s.range_end = Some(0.8);
    }

    /// The ShaderWrapper panel before it moved to the registry: new (Ripple, a background colour); presets without a
    /// background colour (Burn) or without colours (Pixel Dissolve); a tap preset with a background colour (Clickable
    /// Ripple), a tap preset with Interactive, Persist Taps and every Tap Animation row set; parameters and colour
    /// changed; a preset set without its parameters (Ripple's kept: rows named by key, without a range); Implicit (Time);
    /// Explicit unset and set; Cache on and off; Shader Asset without a file and with one and uniforms; an unknown preset;
    /// the preset and animation menus open; ⚙ bindings (the panel shows none).
    fn shader_wrapper_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        use crate::shaders::{set_preset, AnimationMode};
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("plain", shaded(Kind::ShaderWrapper, |_| {}), &[]),
            ("burn", shaded(Kind::ShaderWrapper, |s| set_preset(s, "BURN")), &[]),
            ("pixel_dissolve", shaded(Kind::ShaderWrapper, |s| set_preset(s, "PIXEL_DISSOLVE")), &[]),
            ("clickable_ripple", shaded(Kind::ShaderWrapper, |s| set_preset(s, "CLICKABLE_RIPPLE")), &[]),
            ("tappable_set", shaded(Kind::ShaderWrapper, |s| { set_preset(s, "TAPPABLE_SMOKE"); tapped(s); }), &[]),
            ("params_changed", shaded(Kind::ShaderWrapper, |s| {
                s.values[0].1 = 3.0;
                s.values[1].1 = 8.0;
                s.colors[0].1 = ColorRef::theme("Primary");
            }), &[]),
            ("kept_params", shaded(Kind::ShaderWrapper, |s| s.preset = "TAPPABLE_BURN".into()), &[]),
            ("implicit", shaded(Kind::ShaderWrapper, |s| { s.animation_mode = AnimationMode::Implicit; s.time = 2.5; }), &[]),
            ("explicit", shaded(Kind::ShaderWrapper, |s| s.animation_mode = AnimationMode::Explicit), &[]),
            ("explicit_set", shaded(Kind::ShaderWrapper, explicit), &[]),
            ("cache_on", shaded(Kind::ShaderWrapper, |s| s.cache = Some(true)), &[]),
            ("cache_off", shaded(Kind::ShaderWrapper, |s| s.cache = Some(false)), &[]),
            ("custom", shaded(Kind::ShaderWrapper, |s| s.custom = true), &[]),
            ("custom_asset", shaded(Kind::ShaderWrapper, |s| { s.custom = true; s.asset = "/tmp/glow.frag".into(); s.uniforms = vec![0.5, 2.0]; }), &[]),
            ("unknown", shaded(Kind::ShaderWrapper, |s| set_preset(s, "")), &[]),
            ("preset_menu", shaded(Kind::ShaderWrapper, |_| {}), &["Ripple"]),
            ("animation_menu", shaded(Kind::ShaderWrapper, |_| {}), &["Continuous"]),
            // Time and Cache have no ⚙ and the code reads neither from a variable: the panel draws as without them, and a
            // binding of either is a warning of the project (`widgets::binding_keys`); the size's is one the panel shows.
            ("bound", paged(Kind::ShaderWrapper, |n| { bind(&mut n.props, "width", "Double"); }), &[]),
        ];
        configs.into_iter().map(|(name, node, clicks)| (name, node, 4244, clicks)).collect()
    }

    /// The ShaderFill panel before it moved to the registry: new (Gritty Gradient, Cache on); a preset with a value
    /// without a range (Perlin Gradient's edgeFadeMode); a tap preset with a background colour (Fur), then with
    /// Interactive, Persist Taps and every Tap Animation row set; parameters and colours changed (Metal Smoke); Implicit;
    /// Explicit set; Cache off and unset; another size (no row); Shader Asset with a file and a uniform; the preset menu
    /// open.
    fn shader_fill_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        use crate::shaders::{set_preset, AnimationMode};
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("plain", shaded(Kind::ShaderFill, |_| {}), &[]),
            ("perlin", shaded(Kind::ShaderFill, |s| set_preset(s, "PERLIN_GRADIENT")), &[]),
            ("fur", shaded(Kind::ShaderFill, |s| set_preset(s, "FUR_PLANAR")), &[]),
            ("fur_set", shaded(Kind::ShaderFill, |s| { set_preset(s, "FUR_PLANAR"); tapped(s); }), &[]),
            ("metal_smoke", shaded(Kind::ShaderFill, |s| {
                set_preset(s, "METAL_SMOKE");
                s.values[0].1 = 0.25;
                s.colors[0].1 = ColorRef::None;
                s.colors[1].1 = ColorRef::Custom([0x12, 0x34, 0x56, 0x80]);
            }), &[]),
            ("implicit", shaded(Kind::ShaderFill, |s| { s.animation_mode = AnimationMode::Implicit; s.time = 7.25; }), &[]),
            ("explicit_set", shaded(Kind::ShaderFill, explicit), &[]),
            ("cache_off", shaded(Kind::ShaderFill, |s| s.cache = Some(false)), &[]),
            ("cache_unset", shaded(Kind::ShaderFill, |s| s.cache = None), &[]),
            ("sized", paged(Kind::ShaderFill, |n| { n.props.width_mode = SizeMode::Fixed; n.props.width = 320.0; n.props.height = 120.0; }), &[]),
            ("custom_asset", shaded(Kind::ShaderFill, |s| { s.custom = true; s.asset = "/tmp/glow.frag".into(); s.uniforms = vec![1.5]; }), &[]),
            ("preset_menu", shaded(Kind::ShaderFill, |_| {}), &["Gritty Gradient"]),
        ];
        configs.into_iter().map(|(name, node, clicks)| (name, node, 4244, clicks)).collect()
    }

    /// The components the instances of the panels below place: ProductCard (4311) with a parameter of each kind the panel
    /// edits (a text, numbers, a switch, a list, a colour, a callback, a Child Widget that the panel leaves out), and
    /// EmptyBadge (4312) without any.
    fn panel_components() -> Vec<Component> {
        let mut card = Node::new(Kind::Column);
        card.id = 4411;
        let mut tags = Variable::new("tags", VarType::String, "[\"new\"]");
        tags.is_list = true;
        let mut on_buy = Variable::new("onBuy", VarType::Action, "");
        on_buy.required = false;
        card.inspector.component_parameters = vec![
            Variable::new("title", VarType::String, "Product"), Variable::new("price", VarType::Double, "9.5"), Variable::new("count", VarType::Integer, "1"),
            Variable::new("featured", VarType::Boolean, "false"), tags, Variable::new("tint", VarType::Color, "#FF5722"), Variable::new("content", VarType::ChildWidget, ""), on_buy,
        ];
        let mut badge = Node::new(Kind::Container);
        badge.id = 4412;
        vec![Component { id: 4311, name: "ProductCard".into(), root: card }, Component { id: 4312, name: "EmptyBadge".into(), root: badge }]
    }

    /// The custom code widgets of the panels below: RatingCard with a parameter of each kind the panel edits (a text,
    /// numbers, a switch, a nullable value, a list, two callbacks), Blank without any, Hidden left out of compilation.
    fn panel_custom_widgets() -> Vec<crate::sources::SourceFile> {
        use crate::custom::Parameter;
        let file = |name: &str, parameters: Vec<Parameter>, exclude: bool| {
            let mut f = crate::sources::SourceFile { name: name.into(), category: "Widgets".into(), parameters, exclude, ..Default::default() };
            f.source.clear();
            crate::custom::update_signature(&mut f);
            f
        };
        let param = |name: &str, ty: &str, is_list: bool, nullable: bool| Parameter { name: name.into(), ty: ty.into(), is_list, nullable };
        vec![
            file("RatingCard", vec![param("caption", "String", false, false), param("stars", "int", false, false), param("ratio", "double", false, false),
                param("enabled", "bool", false, false), param("note", "String", false, true), param("labels", "String", true, false),
                param("onRate", "Action", false, false), param("onClear", "Action", false, true)], false),
            file("Blank", vec![], false),
            file("Hidden", vec![param("caption", "String", false, false)], true),
        ]
    }

    /// The ComponentRef panel before it moved to the registry: a deleted component (Missing); ProductCard with no
    /// value given (its defaults), with a value of each kind given, with a value from a variable, with values an
    /// import left in `custom_args` (not shown); EmptyBadge (no parameters); a ⚙ binding (none shown). The component
    /// menu can't be opened by the harness (its label is also the component's in the page list).
    fn component_ref_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        use crate::bindings::{Binding, Input, Source};
        let instance = |component: u64, f: fn(&mut Node)| paged(Kind::ComponentRef, |n| { n.name = "Featured".into(); *n.props.component_mut() = component; f(n); });
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("missing", instance(0, |_| {}), &[]),
            ("plain", instance(4311, |_| {}), &[]),
            ("given", instance(4311, |n| {
                let args = &mut n.inspector.component_arguments;
                args.insert("title".into(), Input::literal(VarType::String, "Lamp"));
                args.insert("price".into(), Input::literal(VarType::Double, "24.9"));
                args.insert("count".into(), Input::literal(VarType::Integer, "3"));
                args.insert("featured".into(), Input::literal(VarType::Boolean, "true"));
                args.insert("tags".into(), Input::literal(VarType::String, "[\"sale\",\"lamp\"]"));
                args.insert("tint".into(), Input::literal(VarType::Color, "#123456"));
            }), &[]),
            ("empty_title", instance(4311, |n| { n.inspector.component_arguments.insert("title".into(), Input::literal(VarType::String, "")); }), &[]),
            ("variable", instance(4311, |n| {
                let mut input = Input::literal(VarType::String, "");
                input.variable = Some(Box::new(Binding::new(Source::AppState, "name")));
                n.inspector.component_arguments.insert("title".into(), input);
            }), &[]),
            ("imported", instance(4311, |n| { n.props.custom_args_mut().insert("title".into(), "Imported".into()); }), &[]),
            ("no_parameters", instance(4312, |_| {}), &[]),
            ("bound", instance(4311, |n| bind(&mut n.props, "width", "Double")), &[]),
        ];
        configs.into_iter().map(|(name, node, clicks)| (name, node, 4244, clicks)).collect()
    }

    /// The Custom Widget panel before it moved to the registry: no widget named (new), a name without a definition;
    /// Blank (no parameters); RatingCard with no value, with every value given (a callback connected to On Tap, the
    /// other not), with a variable; a definition left out of compilation; Enforce Width and Height off; a size in %
    /// and from a variable; a callback's trigger menu open (the widget menu can't be: its label is also the code's).
    fn custom_widget_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        let widget = |name: &'static str, f: fn(&mut WidgetProps)| paged(Kind::CustomWidget, |n| {
            n.name = "Rater".into();
            *n.props.custom_name_mut() = name.into();
            n.props.width_mode = SizeMode::Fixed;
            n.props.width = 220.0;
            n.props.height_mode = SizeMode::Fixed;
            n.props.height = 100.0;
            f(&mut n.props);
        });
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("new", paged(Kind::CustomWidget, |_| {}), &[]),
            ("missing", widget("Gone", |_| {}), &[]),
            ("blank", widget("Blank", |_| {}), &[]),
            ("plain", widget("RatingCard", |_| {}), &[]),
            ("given", widget("RatingCard", |p| {
                for (k, v) in [("caption", "Rate us"), ("stars", "4"), ("ratio", "0.75"), ("enabled", "true"), ("note", ""), ("labels", "[\"a\",\"b\"]"), ("onRate", "On Tap"), ("onClear", "")] {
                    p.custom_args_mut().insert(k.into(), v.into());
                }
            }), &[]),
            ("variable", widget("RatingCard", |p| { p.custom_args_mut().insert("caption".into(), "{{name}}".into()); p.custom_args_mut().insert("onClear".into(), "On Long Press".into()); }), &[]),
            ("excluded", widget("Hidden", |p| { p.custom_args_mut().insert("caption".into(), "Hi".into()); }), &[]),
            ("not_enforced", widget("Blank", |p| *p.enforce_custom_widget_dimensions_mut() = false), &[]),
            ("sized", widget("Blank", |p| {
                p.width = 50.0;
                p.spec.insert("width_unit".into(), "%".into());
                p.height_mode = SizeMode::Auto;
                bind(p, "height", "Double");
            }), &[]),
        ];
        configs.into_iter().map(|(name, node, clicks)| (name, node, 4244, clicks)).collect()
    }

    /// The ChildSlot panel before it moved to the registry (it replaces the whole panel): new (100 × 100), named;
    /// another size; a ⚙ binding (the panel shows none).
    fn child_slot_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("plain", paged(Kind::ChildSlot, |_| {}), &[]),
            ("named", paged(Kind::ChildSlot, |n| *n.props.label_mut() = "content".into()), &[]),
            ("sized", paged(Kind::ChildSlot, |n| { *n.props.label_mut() = "footer".into(); n.props.width = 240.0; n.props.height = 64.5; }), &[]),
            ("bound", paged(Kind::ChildSlot, |n| bind(&mut n.props, "width", "Double")), &[]),
        ];
        configs.into_iter().map(|(name, node, clicks)| (name, node, 4244, clicks)).collect()
    }

    /// The PlaceholderWidget panel before it moved to the registry: alone on the page, empty and holding a Text; its
    /// colour changed, none, from a variable; a page of a PageView, of a TabBar, of a Carousel, a branch of a
    /// ConditionalBuilder; in a Column (the Expansion row).
    fn placeholder_widget_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        let first_slot = |n: &Node| n.children.iter().find(|c| c.kind == Kind::PlaceholderWidget).map(|c| c.id).unwrap();
        let mut configs: Vec<(&'static str, Node, u64, &'static [&'static str])> = vec![
            ("plain", paged(Kind::PlaceholderWidget, |_| {}), 4244, &[]),
            ("filled", paged(Kind::PlaceholderWidget, |n| n.children.push(Node::new(Kind::Text))), 4244, &[]),
            ("color", paged(Kind::PlaceholderWidget, |n| *n.props.color_mut() = ColorRef::theme("Primary")), 4244, &[]),
            ("no_color", paged(Kind::PlaceholderWidget, |n| *n.props.color_mut() = ColorRef::None), 4244, &[]),
            ("bound", paged(Kind::PlaceholderWidget, |n| bind(&mut n.props, "color", "Color")), 4244, &[]),
        ];
        for (name, kind) in [("page_view", Kind::PageView), ("tab_bar", Kind::TabBar), ("carousel", Kind::Carousel), ("conditional", Kind::ConditionalBuilder)] {
            let n = paged(kind, |_| {});
            let id = first_slot(&n);
            configs.push((name, n, id, &[]));
        }
        let column = paged(Kind::Column, |n| n.children = vec![Node::new(Kind::PlaceholderWidget)]);
        configs.push(("in_column", column, 4701, &[]));
        configs
    }

    /// Entries of the widget's spec rows (widget_specs.rs), as the panel stores them.
    fn spec(p: &mut WidgetProps, entries: &[(&str, &str)]) {
        for (key, value) in entries {
            p.spec.insert((*key).into(), (*value).into());
        }
    }

    /// The text block's settings changed (Theme Text Style, family, weight, styling, size, colour, spacing, align,
    /// shadows, overflow).
    fn styled_text_block(p: &mut WidgetProps) {
        *p.style_mut() = "Title Medium".into();
        p.button_mut().font_family = "Inter".into();
        p.button_mut().font_weight = 700;
        *p.italic_mut() = true;
        *p.underline_mut() = true;
        *p.font_size_mut() = 18.0;
        *p.color_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
        p.button_mut().line_height = 1.4;
        p.button_mut().letter_spacing = 0.5;
        *p.text_align_mut() = TextAlignment::Center;
        p.button_mut().text_shadows = vec![[2.0, 2.0, 4.0]];
        *p.text_overflow_mut() = Some(TextOverflowMode::Ellipsis);
    }

    /// The DropDown panel: new; written options with their labels, an initial option and a hint; options from a
    /// variable; multi select, search and disabled; every style row changed (text style, size, max height in %,
    /// margin, colours, border, menu offset, icon); no icon; the ⚙ rows from variables.
    fn drop_down_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::DropDown, |_| {})),
            ("labels", node(Kind::DropDown, |p| {
                *p.options_mut() = vec!["Red".into(), "Green".into(), "Blue".into(), "It's".into()];
                spec(p, &[("option_labels", "true"), ("option_label_list", "Rouge\nVert\n\nC'est")]);
                p.form_mut().initial_option = "Green".into();
                *p.hint_mut() = "Pick one".into();
            })),
            ("options_bound", node(Kind::DropDown, |p| bind(p, "options", "String"))),
            ("multi_search", node(Kind::DropDown, |p| {
                spec(p, &[("multi", "true"), ("search", "true"), ("search_hint", "Find…")]);
                p.form_mut().disabled = true;
            })),
            ("styled", node(Kind::DropDown, |p| {
                styled_text_block(p);
                p.width = 50.0;
                p.spec.insert("width_unit".into(), "%".into());
                spec(p, &[("max_h", "40"), ("max_h_unit", "%"), ("margin", "4,2,4,2"), ("fill", "Accent 1"), ("elevation", "6.5"), ("border_w", "1.5"), ("focus_border", "#e53935ff"),
                    ("hides_underline", "true"), ("fix_position", "true"), ("offset_x", "4"), ("offset_y", "8"), ("icon", "expand_more"), ("icon_size", "18"), ("icon_color", "Primary")]);
                *p.border_color_mut() = ColorRef::theme("Secondary");
                *p.radius_mut() = 12.0;
            })),
            ("no_icon", node(Kind::DropDown, |p| spec(p, &[("icon", ""), ("search", "true"), ("max_h", "")]))),
            ("bound", node(Kind::DropDown, |p| {
                for (key, ty) in [("hint", "String"), ("initial_option", "String"), ("font_size", "Double"), ("text_color", "Color"), ("line_height", "Double"), ("letter_spacing", "Double"),
                    ("border_color", "Color"), ("radius", "Double"), ("max_height", "Double"), ("fill", "Color"), ("elevation", "Double"), ("border_w", "Double"), ("focus_border", "Color"),
                    ("search_hint", "String"), ("icon_size", "Double"), ("icon_color", "Color"), ("width", "Double"), ("option_0", "String")] {
                    bind(p, key, ty);
                }
                spec(p, &[("search", "true")]);
            })),
        ]
    }

    /// The RadioButton panel: new; options from a variable; the text block styled and another initial option; the
    /// selected text style off; every layout row changed (option sizes, spacing, margin, horizontal, centred, button
    /// on the right, colours, Allow Unselected, Disable); the ⚙ rows from variables.
    fn radio_button_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::RadioButton, |_| {})),
            ("options_bound", node(Kind::RadioButton, |p| bind(p, "options", "String"))),
            ("styled", node(Kind::RadioButton, |p| {
                styled_text_block(p);
                p.options_mut().push("It's".into());
                p.form_mut().initial_option = "It's".into();
                spec(p, &[("selected.style", "Title Small"), ("selected.size", "17"), ("selected.color", "#11223380")]);
            })),
            ("selected_off", node(Kind::RadioButton, |p| { p.form_mut().initial_option.clear(); spec(p, &[("selected.custom", "false")]); })),
            ("layout", node(Kind::RadioButton, |p| {
                spec(p, &[("height", "40.0"), ("width", "120"), ("spacing", "6"), ("margin", "8,4,8,4"), ("axis", "Horizontal"), ("align", "Center"), ("position", "Right"),
                    ("selected_color", "Secondary"), ("unselected_color", ""), ("allow_unselected", "true"), ("disable", "true")]);
            })),
            ("bound", node(Kind::RadioButton, |p| {
                for (key, ty) in [("font_size", "Double"), ("line_height", "Double"), ("letter_spacing", "Double"), ("color", "Color"), ("selected.size", "Double"), ("selected.color", "Color"),
                    ("height", "Double"), ("width", "Double"), ("spacing", "Double"), ("selected_color", "Color"), ("unselected_color", "Color"), ("option_1", "String")] {
                    bind(p, key, ty);
                }
            })),
        ]
    }

    /// The ChoiceChips panel: new; options from a variable; icons on options, another initial option, multiselect
    /// and Require Selection; the layout (spacing, row spacing unset, alignment) and Disable; both chip styles
    /// changed; the ⚙ rows from variables.
    fn choice_chips_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::ChoiceChips, |_| {})),
            ("options_bound", node(Kind::ChoiceChips, |p| bind(p, "options", "String"))),
            ("icons", node(Kind::ChoiceChips, |p| {
                spec(p, &[("option_icons", "star\n\nfavorite")]);
                p.chips_mut().initial_option = "Option 2".into();
                p.chips_mut().multiselect = true;
                p.chips_mut().require_selection = true;
            })),
            ("layout", node(Kind::ChoiceChips, |p| {
                *p.spacing_mut() = 12.0;
                p.chips_mut().row_spacing = None;
                p.chips_mut().alignment = "Space Between".into();
                p.chips_mut().disabled = true;
            })),
            ("styles", node(Kind::ChoiceChips, |p| {
                *p.fill_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
                let s = &mut p.chips_mut().selected;
                s.icon_color = ColorRef::theme("Info");
                s.icon_size = Some(16.0);
                s.elevation = 2.5;
                s.border_color = ColorRef::theme("Primary");
                s.border_width = Some(2.0);
                s.radius = 16.0;
                s.padding = [8.0, 4.0, 8.0, 4.0];
                let u = &mut p.chips_mut().unselected;
                u.color = ColorRef::None;
                u.icon_color = ColorRef::Custom([0x11, 0x22, 0x33, 0x80]);
                u.border_color = ColorRef::None;
                u.border_width = None;
                u.radius = 0.0;
            })),
            ("bound", node(Kind::ChoiceChips, |p| {
                for (key, ty) in [("initial_option", "String"), ("require_selection", "Boolean"), ("spacing", "Double"), ("row_spacing", "Double"), ("option_0", "String")] {
                    bind(p, key, ty);
                }
                for selected in [true, false] {
                    for (key, ty) in crate::widgets::choice_chips::chip_keys(selected).into_iter().zip(["Color", "Color", "Double", "Double", "Color", "Double"]) {
                        bind(p, key, ty);
                    }
                }
            })),
        ]
    }

    /// The CheckboxGroup panel: new; options from a variable; options initially selected; Disable, the paddings,
    /// the checkbox colours and radius, the label's text block and the unchecked label's style; the ⚙ rows from
    /// variables.
    fn checkbox_group_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::CheckboxGroup, |_| {})),
            ("options_bound", node(Kind::CheckboxGroup, |p| bind(p, "options", "String"))),
            ("initial", node(Kind::CheckboxGroup, |p| spec(p, &[("initial", "Option 1\nOption 3")]))),
            ("styled", node(Kind::CheckboxGroup, |p| {
                styled_text_block(p);
                spec(p, &[("disabled", "true"), ("item_pad", "4,0,4,0"), ("checked", "Secondary"), ("border", "#11223380"), ("check", ""), ("radius", "8.5"),
                    ("label_pad", "8,2,8,2"), ("unchecked.style", "Label Large"), ("unchecked.size", "15"), ("unchecked.color", "Error")]);
            })),
            ("bound", node(Kind::CheckboxGroup, |p| {
                for (key, ty) in [("checked", "Color"), ("border", "Color"), ("check", "Color"), ("radius", "Double"), ("unchecked.size", "Double"), ("unchecked.color", "Color"),
                    ("font_size", "Double"), ("line_height", "Double"), ("letter_spacing", "Double"), ("option_2", "String")] {
                    bind(p, key, ty);
                }
            })),
        ]
    }

    /// The Slider panel before it moved to the registry (phase 4): new (Android, as a new Slider is); its values,
    /// limits, step and a fixed width; colours (one unset); an automatic width; Show Value with Round Value off; more
    /// decimal places; disabled; every ⚙ from a variable; the Platform section (folded by default) opened, Android
    /// then Adaptive.
    fn slider_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        let slider = |f: fn(&mut WidgetProps)| node(Kind::Slider, f);
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("plain", slider(|_| {}), &[]),
            ("values", slider(|p| {
                *p.value_mut() = 2.5;
                *p.min_mut() = -5.0;
                *p.max_mut() = 20.0;
                p.form_mut().step = Some(0.5);
                p.width_mode = SizeMode::Fixed;
                p.width = 240.0;
            }), &[]),
            ("colors", slider(|p| { *p.color_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]); p.form_mut().inactive_color = ColorRef::None; }), &[]),
            ("auto_width", slider(|p| p.width_mode = SizeMode::Auto), &[]),
            ("show_value", slider(|p| { p.form_mut().show_value = true; p.form_mut().round_value = false; }), &[]),
            ("decimals", slider(|p| { p.form_mut().show_value = true; p.form_mut().decimals = 4; }), &[]),
            ("disabled", slider(|p| p.form_mut().disabled = true), &[]),
            ("bound", slider(|p| {
                for (key, ty) in [("value", "Double"), ("min", "Double"), ("max", "Double"), ("width", "Double"), ("color", "Color"), ("inactive_color", "Color")] {
                    bind(p, key, ty);
                }
            }), &[]),
            ("platform_android", slider(|_| {}), &["Platform"]),
            ("platform_adaptive", slider(|p| p.form_mut().platform_android = false), &["Platform"]),
        ];
        configs.into_iter().map(|(name, node, clicks)| { let id = node.id; (name, node, id, clicks) }).collect()
    }

    /// The RatingBar panel before it moved to the registry: new; every setting changed (rating, not interactive, icon
    /// count and size, icon, colours, icon padding, vertical axis); no icon chosen (the star shows); every ⚙ from a
    /// variable.
    fn rating_bar_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::RatingBar, |_| {})),
            ("styled", node(Kind::RatingBar, |p| {
                *p.value_mut() = 2.5;
                p.form_mut().interactive = false;
                *p.max_mut() = 7.0;
                *p.icon_size_mut() = 32.0;
                *p.icon_mut() = "favorite".into();
                *p.color_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
                p.form_mut().unrated_color = ColorRef::None;
                p.form_mut().icon_padding = [4.0, 0.0, 4.0, 0.0];
                p.form_mut().vertical = true;
            })),
            ("no_icon", node(Kind::RatingBar, |p| p.icon_mut().clear())),
            ("bound", node(Kind::RatingBar, |p| {
                for (key, ty) in [("value", "Double"), ("max", "Integer"), ("icon_size", "Double"), ("color", "Color"), ("unrated_color", "Color")] {
                    bind(p, key, ty);
                }
            })),
        ]
    }

    /// The CountController panel before it moved to the registry: new; the count, step and limits; the older
    /// projects' limits (min / max behind `limit`); the icons, their size and colours; the Count Text Style changed;
    /// the Container Properties changed (size, colours, corners, elevation, border); the content padding; every ⚙
    /// from a variable; Style Properties, Count Text Style and Container Properties folded.
    fn count_controller_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        let counter = |f: fn(&mut WidgetProps)| node(Kind::CountController, f);
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("plain", counter(|_| {}), &[]),
            ("values", counter(|p| { *p.value_mut() = 3.0; *p.step_mut() = 2.0; p.form_mut().count_min = Some(1.0); p.form_mut().count_max = Some(9.0); }), &[]),
            ("legacy_limits", counter(|p| { *p.limit_mut() = true; *p.min_mut() = 2.0; *p.max_mut() = 8.0; }), &[]),
            ("icons", counter(|p| {
                p.form_mut().decrement_icon = "arrow_back".into();
                p.form_mut().increment_icon = String::new();
                p.form_mut().control_icon_size = 18.0;
                p.form_mut().decrement_color = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
                p.form_mut().increment_color = ColorRef::None;
                p.form_mut().disabled_icon_color = ColorRef::theme("Secondary");
            }), &[]),
            ("text_style", counter(|p| { styled_text_block(p); p.button_mut().strikethrough = true; }), &[]),
            ("container", counter(|p| {
                p.width_mode = SizeMode::Fixed;
                p.width = 160.0;
                p.height_mode = SizeMode::Fixed;
                p.height = 48.0;
                *p.fill_mut() = ColorRef::None;
                *p.border_color_mut() = ColorRef::theme("Secondary");
                *p.radius_mut() = 12.0;
                *p.elevation_mut() = 3.0;
                *p.border_width_mut() = 1.5;
                p.form_mut().content_padding = [8.0, 2.0, 8.0, 2.0];
            }), &[]),
            ("bound", counter(|p| {
                for (key, ty) in [("value", "Integer"), ("count_min", "Integer"), ("count_max", "Integer"), ("decrement_icon", "String"), ("increment_icon", "String"),
                    ("control_icon_size", "Double"), ("decrement_color", "Color"), ("increment_color", "Color"), ("disabled_icon_color", "Color"), ("font_size", "Double"),
                    ("color", "Color"), ("line_height", "Double"), ("letter_spacing", "Double"), ("fill", "Color"), ("border_color", "Color"), ("elevation", "Double"),
                    ("width", "Double"), ("height", "Double")] {
                    bind(p, key, ty);
                }
            }), &[]),
            ("folded", counter(|_| {}), &["Style Properties", "Count Text Style", "Container Properties"]),
        ];
        configs.into_iter().map(|(name, node, clicks)| { let id = node.id; (name, node, id, clicks) }).collect()
    }

    /// The PinCode panel before it moved to the registry (phase 4): new; every Pin Code Properties row changed (Pin
    /// Length, keyboard, animation, its curve and duration, obscuring, blink, hint character, focus, autofill,
    /// alignment, shape, field and border sizes, colours, error rows, Read Only, haptic, active fill, cursor and its
    /// colour); hint and cursor off (their rows hidden) and the duration emptied; the Pin Code Text Style changed;
    /// every ⚙ from a variable; Pin Code Text Style folded.
    fn pin_code_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        let pin = |f: fn(&mut WidgetProps)| node(Kind::PinCode, f);
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("plain", pin(|_| {}), &[]),
            ("styled", pin(|p| {
                *p.columns_mut() = 4;
                spec(p, &[("keyboard", "Phone"), ("animation", "Fade"), ("curve", "Ease In"), ("duration", "300"), ("obscure", "true"), ("obscuring", "•"), ("blink", "true"),
                    ("blink_ms", "700"), ("hint", "true"), ("hint_char", "*"), ("autofocus", "false"), ("autofill", "true"), ("align", "Center"), ("shape", "Circle"), ("field_h", "56"),
                    ("field_w", "48.5"), ("radius", "8"), ("border_w", "1.5"), ("active", "#e53935ff"), ("inactive", "Secondary"), ("selected", ""), ("background", "Accent 1"),
                    ("error_h", "20"), ("error_w", "3"), ("error_color", "Error"), ("read_only", "true"), ("haptic", "true"), ("active_fill", "true"), ("cursor", "true"),
                    ("cursor_color", "Primary")]);
            }), &[]),
            ("hidden_rows", pin(|p| spec(p, &[("hint", "false"), ("cursor", "false"), ("duration", ""), ("error_w", "")])), &[]),
            ("text_style", pin(|p| { styled_text_block(p); p.button_mut().strikethrough = true; }), &[]),
            ("bound", pin(|p| {
                for (key, ty) in [("columns", "Integer"), ("duration", "Double"), ("obscure", "Boolean"), ("blink", "Boolean"), ("blink_ms", "Integer"), ("field_h", "Double"),
                    ("field_w", "Double"), ("radius", "Double"), ("border_w", "Double"), ("active", "Color"), ("inactive", "Color"), ("selected", "Color"), ("background", "Color"),
                    ("error_h", "Double"), ("error_w", "Double"), ("error_color", "Color"), ("read_only", "Boolean"), ("haptic", "Boolean"), ("active_fill", "Boolean"),
                    ("cursor_color", "Color"), ("font_size", "Double"), ("color", "Color"), ("line_height", "Double"), ("letter_spacing", "Double")] {
                    bind(p, key, ty);
                }
            }), &[]),
            ("folded", pin(|_| {}), &["Pin Code Text Style"]),
        ];
        configs.into_iter().map(|(name, node, clicks)| { let id = node.id; (name, node, id, clicks) }).collect()
    }

    /// The CreditCardForm panel before it moved to the registry: new; every row changed (obscuring, line spacing,
    /// border type, filled, colours, one unset, border width and radius, content padding, dense); the Text Style
    /// changed; every ⚙ from a variable; Text Style and Input Decoration Properties folded.
    fn credit_card_form_configurations() -> Vec<(&'static str, Node, u64, &'static [&'static str])> {
        let card = |f: fn(&mut WidgetProps)| node(Kind::CreditCardForm, f);
        let configs: Vec<(&'static str, Node, &'static [&'static str])> = vec![
            ("plain", card(|_| {}), &[]),
            ("styled", card(|p| {
                spec(p, &[("obscure_number", "false"), ("obscure_cvv", "true"), ("spacing", "16"), ("border_type", "Underline"), ("filled", "false"), ("border", "#e53935ff"),
                    ("fill", ""), ("border_w", "2"), ("radius", "12.5"), ("content_pad", "8,4,8,4"), ("dense", "true")]);
            }), &[]),
            ("text_style", card(|p| { styled_text_block(p); p.button_mut().strikethrough = true; }), &[]),
            ("bound", card(|p| {
                for (key, ty) in [("obscure_number", "Boolean"), ("spacing", "Double"), ("border", "Color"), ("fill", "Color"), ("border_w", "Double"), ("radius", "Double"),
                    ("font_size", "Double"), ("color", "Color"), ("line_height", "Double"), ("letter_spacing", "Double")] {
                    bind(p, key, ty);
                }
            }), &[]),
            ("folded", card(|_| {}), &["Text Style", "Input Decoration Properties"]),
        ];
        configs.into_iter().map(|(name, node, clicks)| { let id = node.id; (name, node, id, clicks) }).collect()
    }

    /// The Signature panel before it moved to the registry: new; every setting changed (a fixed size, pen colour and
    /// width, no background, a theme export background); automatic sizes and a pen width of 0 (drawn at 2); a width
    /// in %; every ⚙ from a variable.
    fn signature_configurations() -> Vec<(&'static str, Node)> {
        vec![
            ("plain", node(Kind::Signature, |_| {})),
            ("styled", node(Kind::Signature, |p| {
                p.width_mode = SizeMode::Fixed;
                p.width = 300.0;
                p.height = 200.0;
                *p.color_mut() = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
                *p.pen_stroke_width_mut() = 3.5;
                *p.fill_mut() = ColorRef::None;
                *p.export_background_mut() = ColorRef::theme("Primary");
            })),
            ("auto", node(Kind::Signature, |p| {
                p.width_mode = SizeMode::Auto;
                p.height_mode = SizeMode::Auto;
                *p.pen_stroke_width_mut() = 0.0;
                *p.export_background_mut() = ColorRef::None;
            })),
            ("percent", node(Kind::Signature, |p| {
                p.width_mode = SizeMode::Fixed;
                p.width = 50.0;
                p.spec.insert("width_unit".into(), "%".into());
            })),
            ("bound", node(Kind::Signature, |p| {
                for (key, ty) in [("width", "Double"), ("height", "Double"), ("color", "Color"), ("fill", "Color")] {
                    bind(p, key, ty);
                }
            })),
        ]
    }

    /// Clicking in the registry's PinCode and CreditCardForm panels changes their spec rows: Auto Fill and Read Only
    /// (a switch with ⚙), Dense and Obscure CVV.
    #[test]
    fn panel_edits_reach_the_pin_code_and_the_credit_card_form() {
        let size = [1500.0, 9000.0];
        fn find(shape: &egui::Shape, label: &str) -> Option<f32> {
            match shape {
                egui::Shape::Text(t) if t.galley.job.text == label => Some(t.pos.y + t.galley.size().y / 2.0),
                egui::Shape::Vec(v) => v.iter().find_map(|s| find(s, label)),
                _ => None,
            }
        }
        for (kind, labels, keys) in [(Kind::PinCode, &["Auto Fill", "Read Only"][..], &["autofill", "read_only"][..]), (Kind::CreditCardForm, &["Obscure CVV", "Dense"][..], &["obscure_cvv", "dense"][..])] {
            let ctx = egui::Context::default();
            let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
            app.screenshot = None;
            let mut project = Project::blank("Panels");
            let node = Node::new(kind);
            let id = node.id;
            declare_bound_variables(&mut project, &node);
        project.pages[0].root.children.push(node);
            app.open_project(project, None);
            app.left = LeftTab::Pages;
            app.selected = Some(id);
            app.right = RightTab::Properties;
            for label in labels {
                let output = crate::audit::ui_test::frame(&ctx, &mut app, size, vec![]);
                let y = output.shapes.iter().find_map(|s| find(&s.shape, label)).unwrap_or_else(|| panic!("the {label} row"));
                crate::audit::ui_test::click_at(&ctx, &mut app, size, egui::pos2(1475.0, y));
            }
            let spec = props(&app, id).spec;
            for key in keys {
                assert_eq!(spec.get(*key).map(String::as_str), Some("true"), "{kind:?} {key}");
            }
        }
    }

    #[test]
    fn panel_fingerprint_pin_code() {
        compare_clicked("pin_code", pin_code_configurations());
    }

    #[test]
    fn panel_fingerprint_credit_card_form() {
        compare_clicked("credit_card_form", credit_card_form_configurations());
    }

    #[test]
    fn panel_fingerprint_signature() {
        compare("signature", signature_configurations());
    }

    /// Clicking in the registry's Slider and RatingBar panels changes them: Show Value, Round Value and Disable (switches
    /// through the props), Interactive (its inverse, ignoreGestures).
    #[test]
    fn panel_edits_reach_the_slider_and_the_rating_bar() {
        let size = [1500.0, 9000.0];
        fn find(shape: &egui::Shape, label: &str) -> Option<f32> {
            match shape {
                egui::Shape::Text(t) if t.galley.job.text == label => Some(t.pos.y + t.galley.size().y / 2.0),
                egui::Shape::Vec(v) => v.iter().find_map(|s| find(s, label)),
                _ => None,
            }
        }
        for (kind, labels) in [(Kind::Slider, &["Show Value", "Round Value", "Disable"][..]), (Kind::RatingBar, &["Interactive"][..])] {
            let ctx = egui::Context::default();
            let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
            app.screenshot = None;
            let mut project = Project::blank("Panels");
            let node = Node::new(kind);
            let id = node.id;
            declare_bound_variables(&mut project, &node);
        project.pages[0].root.children.push(node);
            app.open_project(project, None);
            app.left = LeftTab::Pages;
            app.selected = Some(id);
            app.right = RightTab::Properties;
            // The switches sit at the right end of their rows.
            for label in labels {
                let output = crate::audit::ui_test::frame(&ctx, &mut app, size, vec![]);
                let y = output.shapes.iter().find_map(|s| find(&s.shape, label)).unwrap_or_else(|| panic!("the {label} row"));
                crate::audit::ui_test::click_at(&ctx, &mut app, size, egui::pos2(1475.0, y));
            }
            let pr = props(&app, id);
            let f = pr.form();
            match kind {
                Kind::Slider => assert_eq!((f.show_value, f.round_value, f.disabled), (true, false, true)),
                _ => assert!(!f.interactive),
            }
        }
    }

    #[test]
    fn panel_fingerprint_slider() {
        compare_clicked("slider", slider_configurations());
    }

    #[test]
    fn panel_fingerprint_rating_bar() {
        compare("rating_bar", rating_bar_configurations());
    }

    #[test]
    fn panel_fingerprint_count_controller() {
        compare_clicked("count_controller", count_controller_configurations());
    }

    #[test]
    fn panel_fingerprint_drop_down() {
        compare("drop_down", drop_down_configurations());
    }

    #[test]
    fn panel_fingerprint_radio_button() {
        compare("radio_button", radio_button_configurations());
    }

    #[test]
    fn panel_fingerprint_choice_chips() {
        compare("choice_chips", choice_chips_configurations());
    }

    #[test]
    fn panel_fingerprint_checkbox_group() {
        compare("checkbox_group", checkbox_group_configurations());
    }

    #[test]
    fn panel_fingerprint_list_view() {
        compare("list_view", list_view_configurations());
        compare_clicked("list_view", list_view_empty_configurations());
    }

    #[test]
    fn panel_fingerprint_grid_view() {
        compare("grid_view", grid_view_configurations());
    }

    #[test]
    fn panel_fingerprint_staggered_view() {
        compare("staggered_view", staggered_view_configurations());
    }

    #[test]
    fn panel_fingerprint_paginated_data_table() {
        compare("paginated_data_table", paginated_data_table_configurations());
    }

    #[test]
    fn panel_fingerprint_data_table_header() {
        compare_selected("data_table_header", data_table_header_configurations());
    }

    #[test]
    fn panel_fingerprint_data_table() {
        compare("data_table", data_table_configurations());
    }

    #[test]
    fn panel_fingerprint_list_tile() {
        compare("list_tile", list_tile_configurations());
        compare("list_tile", list_tile_more_configurations());
    }

    #[test]
    fn panel_fingerprint_slidable_list_tile() {
        compare("slidable_list_tile", slidable_list_tile_configurations());
    }

    #[test]
    fn panel_fingerprint_slidable_action_widget() {
        compare_selected("slidable_action_widget", slidable_action_widget_configurations());
    }

    #[test]
    fn panel_fingerprint_tab_bar() {
        compare("tab_bar", tab_bar_configurations());
    }

    #[test]
    fn panel_fingerprint_tab() {
        compare_selected("tab", tab_configurations());
    }

    #[test]
    fn panel_fingerprint_page_view() {
        compare_clicked("page_view", page_view_configurations());
    }

    #[test]
    fn panel_fingerprint_carousel() {
        compare_clicked("carousel", carousel_configurations());
    }

    #[test]
    fn panel_fingerprint_expandable() {
        compare_clicked("expandable", expandable_configurations());
    }

    #[test]
    fn panel_fingerprint_sticky_header() {
        compare("sticky_header", sticky_header_configurations());
    }

    #[test]
    fn panel_fingerprint_progress_bar() {
        compare_clicked("progress_bar", progress_bar_configurations());
    }

    #[test]
    fn panel_fingerprint_timer() {
        compare_clicked("timer", timer_configurations());
    }

    #[test]
    fn panel_fingerprint_tooltip() {
        compare("tooltip", tooltip_configurations());
    }

    #[test]
    fn panel_fingerprint_aspect_ratio() {
        compare("aspect_ratio", aspect_ratio_configurations());
    }

    /// A variable the export reads shows on its row's ⚙, which removes it: AspectRatio's Value, HtmlView's HTML, Blur's
    /// Sigma X, Sigma Y and Should Apply Blur, Barcode's Show Text, VideoPlayer's Auto Play, YoutubePlayer's Show Full
    /// Screen Control, ProgressBar's Text Color (PLAN_MIGRATION.md, bugs; nothing showed them).
    #[test]
    fn a_variable_the_export_reads_shows_on_its_row() {
        for (kind, key, ty) in [(Kind::AspectRatio, "aspect", "Double"), (Kind::HtmlView, "text", "String"), (Kind::Blur, "value", "Double"), (Kind::Blur, "sigma_y", "Double"),
            (Kind::Blur, "apply_blur", "Boolean"), (Kind::Barcode, "show_text", "Boolean"), (Kind::VideoPlayer, "autoplay", "Boolean"), (Kind::YoutubePlayer, "fullscreen", "Boolean"),
            (Kind::ProgressBar, "text_color", "Color")] {
            let n = paged(kind, |n| bind(&mut n.props, key, ty));
            let id = n.id;
            let print = fingerprint_selected(n, id, &[]);
            assert!(print.contains("df8959ff \"value\""), "{kind:?} {key}");
        }
    }

    #[test]
    fn panel_fingerprint_blur() {
        compare("blur", blur_configurations());
    }

    #[test]
    fn panel_fingerprint_transform() {
        compare("transform", transform_configurations());
    }

    #[test]
    fn panel_fingerprint_form() {
        compare("form", form_configurations());
    }

    #[test]
    fn panel_fingerprint_conditional_builder() {
        compare_clicked("conditional_builder", conditional_builder_configurations());
    }

    #[test]
    fn panel_fingerprint_mouse_region() {
        compare("mouse_region", mouse_region_configurations());
    }

    #[test]
    fn panel_fingerprint_draggable() {
        compare_clicked("draggable", draggable_configurations());
    }

    #[test]
    fn panel_fingerprint_drag_target() {
        compare("drag_target", drag_target_configurations());
    }

    #[test]
    fn panel_fingerprint_swipeable_stack() {
        compare("swipeable_stack", swipeable_stack_configurations());
    }

    #[test]
    fn panel_fingerprint_flippable_card() {
        compare("flippable_card", flippable_card_configurations());
    }

    #[test]
    fn panel_fingerprint_markdown() {
        compare("markdown", markdown_configurations());
    }

    #[test]
    fn panel_fingerprint_html_view() {
        compare("html_view", html_view_configurations());
    }

    #[test]
    fn panel_fingerprint_barcode() {
        compare("barcode", barcode_configurations());
    }

    #[test]
    fn panel_fingerprint_lottie_animation() {
        compare("lottie_animation", lottie_animation_configurations());
    }

    #[test]
    fn panel_fingerprint_rive_animation() {
        compare_clicked("rive_animation", rive_animation_configurations());
    }

    #[test]
    fn panel_fingerprint_video_player() {
        compare("video_player", video_player_configurations());
    }

    #[test]
    fn panel_fingerprint_audio_player() {
        compare_clicked("audio_player", audio_player_configurations());
    }

    #[test]
    fn panel_fingerprint_youtube_player() {
        compare("youtube_player", youtube_player_configurations());
    }

    #[test]
    fn panel_fingerprint_media_display() {
        compare_clicked("media_display", media_display_configurations());
    }

    #[test]
    fn panel_fingerprint_web_view() {
        compare("web_view", web_view_configurations());
    }

    #[test]
    fn panel_fingerprint_pdf_viewer() {
        compare_clicked("pdf_viewer", pdf_viewer_configurations());
    }

    #[test]
    fn panel_fingerprint_calendar() {
        compare("calendar", calendar_configurations());
    }

    #[test]
    fn panel_fingerprint_language_selector() {
        compare_clicked("language_selector", language_selector_configurations());
    }

    #[test]
    fn panel_fingerprint_google_map() {
        compare_clicked("google_map", google_map_configurations());
    }

    #[test]
    fn panel_fingerprint_static_map() {
        compare_clicked("static_map", static_map_configurations());
    }

    #[test]
    fn panel_fingerprint_place_picker() {
        compare_clicked("place_picker", place_picker_configurations());
    }

    #[test]
    fn panel_fingerprint_chart() {
        compare_clicked("chart", chart_configurations());
    }

    #[test]
    fn panel_fingerprint_mux_broadcast() {
        compare("mux_broadcast", mux_broadcast_configurations());
    }

    #[test]
    fn panel_fingerprint_ad_banner() {
        compare("ad_banner", ad_banner_configurations());
    }

    #[test]
    fn panel_fingerprint_chat_page() {
        compare("chat_page", chat_page_configurations());
    }

    #[test]
    fn panel_fingerprint_gen_ui_chat() {
        compare("gen_ui_chat", gen_ui_chat_configurations());
    }

    #[test]
    fn panel_fingerprint_chat_preview() {
        compare("chat_preview", chat_preview_configurations());
    }

    #[test]
    fn panel_fingerprint_shader_wrapper() {
        compare_clicked("shader_wrapper", shader_wrapper_configurations());
    }

    #[test]
    fn panel_fingerprint_shader_fill() {
        compare_clicked("shader_fill", shader_fill_configurations());
    }

    #[test]
    fn panel_fingerprint_component_ref() {
        compare_clicked("component_ref", component_ref_configurations());
    }

    #[test]
    fn panel_fingerprint_custom_widget() {
        compare_clicked("custom_widget", custom_widget_configurations());
    }

    #[test]
    fn panel_fingerprint_child_slot() {
        compare_clicked("child_slot", child_slot_configurations());
    }

    #[test]
    fn panel_fingerprint_placeholder_widget() {
        compare_clicked("placeholder_widget", placeholder_widget_configurations());
    }

    #[test]
    fn panel_fingerprint_checkbox() {
        compare("checkbox", checkbox_configurations());
    }

    #[test]
    fn panel_fingerprint_switch() {
        compare("switch", switch_configurations());
    }

    #[test]
    fn panel_fingerprint_checkbox_list_tile() {
        compare("checkbox_list_tile", checkbox_list_tile_configurations());
    }

    #[test]
    fn panel_fingerprint_switch_list_tile() {
        compare("switch_list_tile", switch_list_tile_configurations());
    }

    #[test]
    fn panel_fingerprint_card() {
        compare("card", card_configurations());
    }

    #[test]
    fn panel_fingerprint_rich_text() {
        compare("rich_text", rich_text_configurations());
    }

    #[test]
    fn panel_fingerprint_rich_text_span() {
        compare_selected("rich_text_span", rich_text_span_configurations());
    }

    #[test]
    fn panel_fingerprint_button() {
        compare("button", button_configurations());
    }

    #[test]
    fn panel_fingerprint_image() {
        compare("image", image_configurations());
    }

    #[test]
    fn panel_fingerprint_circle_image() {
        compare("circle_image", circle_image_configurations());
    }

    #[test]
    fn panel_fingerprint_icon() {
        compare("icon", icon_configurations());
    }

    #[test]
    fn panel_fingerprint_icon_button() {
        compare("icon_button", icon_button_configurations());
    }

    #[test]
    fn panel_fingerprint_toggle_icon() {
        compare("toggle_icon", toggle_icon_configurations());
    }

    #[test]
    fn panel_fingerprint_badge() {
        compare("badge", badge_configurations());
    }

    #[test]
    fn panel_fingerprint_row() {
        compare("row", row_configurations());
    }

    #[test]
    fn panel_fingerprint_column() {
        compare("column", column_configurations());
    }

    #[test]
    fn panel_fingerprint_flex() {
        compare("flex", flex_configurations());
    }

    #[test]
    fn panel_fingerprint_container() {
        compare("container", container_configurations());
    }

    #[test]
    fn panel_fingerprint_wrap() {
        compare("wrap", wrap_configurations());
    }

    #[test]
    fn panel_fingerprint_stack() {
        compare("stack", stack_configurations());
    }

    #[test]
    fn panel_fingerprint_divider() {
        compare("divider", divider_configurations());
    }

    #[test]
    fn panel_fingerprint_vertical_divider() {
        compare("vertical_divider", vertical_divider_configurations());
    }

    #[test]
    fn panel_fingerprint_spacer() {
        compare("spacer", spacer_configurations());
    }

    fn compare(widget: &str, configurations: Vec<(&'static str, Node)>) {
        compare_selected(widget, configurations.into_iter().map(|(name, node)| { let id = node.id; (name, node, id) }).collect());
    }

    /// `compare` with the widget selected in each configuration (a span of the RichText).
    fn compare_selected(widget: &str, configurations: Vec<(&'static str, Node, u64)>) {
        compare_clicked(widget, configurations.into_iter().map(|(name, node, id)| (name, node, id, &[] as &[&str])).collect());
    }

    /// `compare_selected` with labels clicked before the panel is taken (a folded section opened).
    fn compare_clicked(widget: &str, configurations: Vec<(&'static str, Node, u64, &'static [&'static str])>) {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("golden/panels").join(widget);
        let update = std::env::var("UPDATE_PANELS").is_ok();
        let mut differ = vec![];
        for (name, node, id, clicks) in configurations {
            let now = fingerprint_selected(node, id, clicks);
            let path = dir.join(format!("{name}.txt"));
            if cfg!(not(target_os = "macos")) {
                // `<case>.txt` is macOS's panel (the reference platform). Elsewhere a panel can draw differently: no
                // Pick button (the screen colour sampler is AppKit's), and the characters Inter lacks (✕…) from
                // egui's fallback fonts instead of macOS's Arial Unicode. Such a panel has its own reference,
                // `<case>.<os>.txt`, kept only where it differs from macOS's.
                let os_path = dir.join(format!("{name}.{}.txt", std::env::consts::OS));
                let mac = std::fs::read_to_string(&path).ok();
                if update {
                    std::fs::create_dir_all(&dir).unwrap();
                    if mac.as_deref() == Some(now.as_str()) {
                        let _ = std::fs::remove_file(&os_path);
                    } else {
                        std::fs::write(&os_path, &now).unwrap();
                    }
                    continue;
                }
                let reference = std::fs::read_to_string(&os_path).ok().or(mac).unwrap_or_else(|| panic!("no reference {}: run with UPDATE_PANELS=1", os_path.display()));
                if now != reference {
                    let first = now.lines().zip(reference.lines()).position(|(a, b)| a != b).unwrap_or(now.lines().count().min(reference.lines().count()));
                    differ.push(format!("{name}: line {}\n  now:       {}\n  reference: {}", first + 1, now.lines().nth(first).unwrap_or("(end)"), reference.lines().nth(first).unwrap_or("(end)")));
                }
                continue;
            }
            if update {
                std::fs::create_dir_all(&dir).unwrap();
                std::fs::write(&path, &now).unwrap();
                continue;
            }
            let reference = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("no reference {}: run with UPDATE_PANELS=1", path.display()));
            if now != reference {
                let first = now.lines().zip(reference.lines()).position(|(a, b)| a != b).unwrap_or(now.lines().count().min(reference.lines().count()));
                differ.push(format!("{name}: line {}\n  now:       {}\n  reference: {}", first + 1, now.lines().nth(first).unwrap_or("(end)"), reference.lines().nth(first).unwrap_or("(end)")));
            }
        }
        assert!(differ.is_empty(), "the {widget} panel draws differently:\n{}", differ.join("\n"));
    }
    /// The app state variables a widget (and its children) is set from exist in the bench's project, of the bindings'
    /// types: an unknown one is an error of the project (crate::diagnostics), which the status bar under the panel shows.
    fn declare_bound_variables(project: &mut crate::model::Project, node: &crate::model::Node) {
        node.walk(&mut |n| {
            for b in n.props.bindings.values().filter(|b| b.source == crate::bindings::Source::AppState) {
                if !project.app_state.iter().any(|v| v.name == b.name) {
                    project.app_state.push(crate::model::Variable::new(&b.name, b.ty.unwrap_or(crate::model::VarType::String), ""));
                }
            }
        });
    }
}

#[cfg(test)]
mod icon_size_zero {
    use crate::app::*;
    use crate::model::*;

    /// An Icon of size 0 (an emptied Icon Size field, or an agent's `size: 0`) crashed the editor while drawing the
    /// canvas (egui: "Bad px_scale_factor: 0"), every time the page was opened.
    #[test]
    fn a_zero_size_icon_draws_without_crashing() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        let mut project = Project::blank("Icons");
        for kind in [Kind::Icon, Kind::IconButton, Kind::ToggleIcon, Kind::Button] {
            let mut n = Node::new(kind);
            if n.props.icon().is_empty() { *n.props.icon_mut() = "star".into(); }
            *n.props.icon_size_mut() = 0.0;
            project.pages[0].root.children.push(n);
        }
        let mut text = Node::new(Kind::Text);
        *text.props.style_mut() = "Tiny".into();
        project.pages[0].root.children.push(text);
        // A theme text style of size 0.
        let mut tiny = project.theme.styles[0].clone();
        tiny.name = "Tiny".into();
        tiny.size = 0.0;
        project.theme.styles.push(tiny);
        app.open_project(project, None);
        for _ in 0..3 {
            crate::audit::ui_test::frame(&ctx, &mut app, [1500.0, 1000.0], vec![]);
        }
    }

}
