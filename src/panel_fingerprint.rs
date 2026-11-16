//! Gate T4 for panels moved to the registry (PLAN_MIGRATION.md, phase 3): the properties panel of a widget is drawn
//! headless in several configurations, and every shape it draws (text, position, size, colour) is compared with
//! the reference in golden/panels/. A panel built from the registry must draw exactly what the hand-written one did.
//!
//!     cargo test panel_fingerprint                         compare
//!     UPDATE_PANELS=1 cargo test panel_fingerprint         rewrite the reference (only for a wanted change)

#[cfg(test)]
mod tests {
    use crate::app::*;
    use crate::model::*;

    /// The panel's shapes, one a line, in drawing order: kind, rounded geometry, colour and text.
    fn fingerprint(node: Node) -> String {
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        let mut project = Project::blank("Panels");
        let id = node.id;
        project.pages[0].root.children.push(node);
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(id);
        app.right = RightTab::Properties;
        let size = [1500.0, 9000.0];
        let mut output = crate::audit::ui_test::frame(&ctx, &mut app, size, vec![]);
        for _ in 0..3 {
            output = crate::audit::ui_test::frame(&ctx, &mut app, size, vec![]);
        }
        fn walk(shape: &egui::Shape, clip: egui::Rect, out: &mut Vec<String>) {
            let r = |v: f32| (v * 10.0).round() / 10.0;
            let c = |c: egui::Color32| format!("{:02x}{:02x}{:02x}{:02x}", c.r(), c.g(), c.b(), c.a());
            match shape {
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, out)),
                // Only the properties panel, on the right of the window.
                egui::Shape::Text(t) if t.pos.x < 1100.0 => {}
                egui::Shape::Rect(s) if s.rect.min.x < 1100.0 => {}
                egui::Shape::LineSegment { points, .. } if points[0].x < 1100.0 => {}
                egui::Shape::Circle(s) if s.center.x < 1100.0 => {}
                egui::Shape::Text(t) => out.push(format!("text {} {} {} {:?}", r(t.pos.x), r(t.pos.y), c(t.fallback_color), t.galley.job.text)),
                egui::Shape::Rect(s) => out.push(format!("rect {} {} {} {} fill {} stroke {} {}", r(s.rect.min.x), r(s.rect.min.y), r(s.rect.width()), r(s.rect.height()), c(s.fill), r(s.stroke.width), c(s.stroke.color))),
                egui::Shape::LineSegment { points, stroke } => out.push(format!("line {} {} {} {} {} {}", r(points[0].x), r(points[0].y), r(points[1].x), r(points[1].y), r(stroke.width), c(stroke.color))),
                egui::Shape::Circle(s) => out.push(format!("circle {} {} {} {}", r(s.center.x), r(s.center.y), r(s.radius), c(s.fill))),
                other if other.visual_bounding_rect().min.x < 1100.0 => {}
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

    fn text(f: impl FnOnce(&mut Props)) -> Node {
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
                p.font_size = 20.0;
                p.color = ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]);
                p.button.font_weight = 700;
                p.button.font_family = "Inter".into();
                p.italic = true;
                p.underline = true;
                p.button.strikethrough = true;
                p.button.letter_spacing = 1.5;
                p.button.line_height = 1.4;
                p.text_align = TextAlignment::Center;
                p.max_lines = 2;
                p.button.text_shadows = vec![[2.0, 2.0, 4.0]];
                p.text_overflow = Some(TextOverflowMode::Ellipsis);
            })),
            ("auto_size", text(|p| { p.auto_size = true; p.min_font_size = Some(10.0); })),
            ("gradient_linear", text(|p| set_text_gradient(p, true))),
            ("gradient_radial", text(|p| { set_text_gradient(p, true); if let Some(g) = p.text_gradient.as_mut() { g.radial = true; g.radius = 1.5; } })),
            ("animation", text(|p| p.text_animation = Some(TextAnimation { duration_ms: 900.0, curve: Some("Ease In".into()) }))),
            ("selectable", text(|p| p.selectable = true)),
            ("bound_font_size", text(|p| {
                p.bindings.insert("font_size".into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "size", "ty": "Double" })).unwrap());
            })),
        ]
    }

    #[test]
    fn panel_fingerprint_text() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("golden/panels/text");
        let update = std::env::var("UPDATE_PANELS").is_ok();
        let mut differ = vec![];
        for (name, node) in text_configurations() {
            let now = fingerprint(node);
            let path = dir.join(format!("{name}.txt"));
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
        assert!(differ.is_empty(), "the Text panel draws differently:\n{}", differ.join("\n"));
    }
}
