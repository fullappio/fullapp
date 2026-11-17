//! Review aid: draws the Properties panel of every palette widget in a tall window and writes the
//! texts it shows, by widget, to target/rebuild-panel-labels.json, to compare with the labels read
//! off the original's captures (evidence/original-screens20261113/right/panel_labels.json).
//! Run with `cargo test dump_panel_labels -- --ignored`.

#[cfg(test)]
mod tests {
    use crate::app::*;
    use crate::model::*;

    #[test]
    #[ignore = "review aid: writes target/rebuild-panel-labels.json"]
    fn dump_panel_labels() {
        let mut out = serde_json::Map::new();
        let kinds: Vec<Kind> = {
            let mut seen = std::collections::HashSet::new();
            PALETTE.iter().flat_map(|c| c.kinds.iter().copied()).filter(|k| seen.insert(*k)).collect()
        };
        for kind in kinds {
            let ctx = egui::Context::default();
            let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
            app.screenshot = None;
            let mut project = Project::blank("Panels");
            let node = Node::new(kind);
            let id = node.id;
            project.pages[0].root.children.push(node);
            app.open_project(project, None);
            app.left = LeftTab::Pages;
            app.selected = Some(id);
            app.right = RightTab::Properties;
            let size = [1500.0, 9000.0];
            let mut texts: Vec<(f32, f32, String)> = vec![];
            for _ in 0..3 {
                let output = crate::audit::ui_test::frame(&ctx, &mut app, size, vec![]);
                texts.clear();
                fn walk(shape: &egui::Shape, clip: egui::Rect, out: &mut Vec<(f32, f32, String)>) {
                    match shape {
                        egui::Shape::Text(t) if clip.contains(t.pos) => out.push((t.pos.y, t.pos.x, t.galley.job.text.clone())),
                        egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, out)),
                        _ => {}
                    }
                }
                for s in &output.shapes { walk(&s.shape, s.clip_rect, &mut texts); }
            }
            texts.retain(|(_, x, t)| *x > 1150.0 && !t.trim().is_empty());
            texts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
            let mut seen = std::collections::HashSet::new();
            let labels: Vec<serde_json::Value> = texts.into_iter().map(|(_, _, t)| t).filter(|t| seen.insert(t.clone())).map(serde_json::Value::String).collect();
            out.insert(kind.label().to_string(), serde_json::Value::Array(labels));
        }
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/rebuild-panel-labels.json");
        std::fs::write(&path, serde_json::to_string_pretty(&out).unwrap()).unwrap();
    }
}
