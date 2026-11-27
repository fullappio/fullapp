//! Reading YAML: API definitions given as .yaml / .yml (as the original's "Swagger or OpenAPI, as
//! .json, .yaml or .yml"), and "Project YAMLs" — the project's YAML files in a tree, each viewed
//! and edited in place with its validation errors, the edits applied back to the project ("Edit
//! your project YAMLs directly.", "Pick a file from the tree to view and edit its YAML.",
//! "YAML Validation Errors", "No YAML errors" in the original's strings).

pub use fullapp_build_core::editor::data::yaml_edit::*;
use crate::studio::{ACCENT, BORDER, MUTED, RED, TEXT};
use egui::RichText;
use crate::editor::Editor;

fn state_id() -> egui::Id { egui::Id::new("project_yamls") }
pub fn open(ctx: &egui::Context) { ctx.data_mut(|d| d.insert_temp(state_id(), State { open: true, ..Default::default() })); }

/// "Project YAMLs": a file tree on the left, the chosen file's YAML on the right with its errors.
pub fn window(editor: &mut Editor, ctx: &egui::Context) {
    let mut st: State = ctx.data(|d| d.get_temp(state_id())).unwrap_or_default();
    if !st.open { return; }
    let files = crate::export::project_yaml::files(&editor.project);
    let current = st.path.as_ref().and_then(|p| files.iter().find(|(f, _)| f == p)).map(|(_, t)| t.clone());
    let text = st.draft.clone().or(current.clone()).unwrap_or_default();
    let errors: Vec<String> = match &st.path { Some(p) => validate(p, &text), None => vec![] };
    let mut close = false;
    let size = ctx.content_rect().size() * egui::vec2(0.86, 0.84);
    let frame = egui::Frame::new().fill(crate::studio::PANEL).stroke(egui::Stroke::new(1.0, BORDER)).corner_radius(12).inner_margin(egui::Margin::same(16));
    egui::Modal::new(egui::Id::new("project_yamls_modal")).frame(frame).show(ctx, |ui| {
        ui.set_width(size.x);
        ui.set_height(size.y);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new("Project YAMLs").font(egui::FontId::new(17.0, crate::render::bold_family())).color(TEXT));
                ui.label(RichText::new("Edit your project YAMLs directly.").size(12.5).color(MUTED));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new(crate::studio::LUCIDE_X.to_string()).family(egui::FontFamily::Name("lucide-light".into())).size(16.0).color(MUTED)).frame(false)).clicked() { close = true; }
                if ui.button("Download Project YAMLs").clicked() { editor.download_yamls(); }
                let label = if errors.is_empty() { "No YAML errors".to_string() } else { format!("{} YAML error{}", errors.len(), if errors.len() == 1 { "" } else { "s" }) };
                let b = ui.add(egui::Button::new(RichText::new(label).color(if errors.is_empty() { MUTED } else { RED })));
                if b.clicked() { st.errors_open = !st.errors_open; }
            });
        });
        ui.add_space(10.0);
        let body = ui.available_rect_before_wrap();
        let tree = egui::Rect::from_min_size(body.min, egui::vec2(300.0_f32.min(body.width() * 0.32), body.height()));
        let editor_rect = egui::Rect::from_min_max(egui::pos2(tree.right() + 12.0, body.top()), body.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(tree), |ui| {
            crate::editor::left::search_box(ui, &mut st.query, "Search files...");
            ui.add_space(6.0);
            egui::ScrollArea::vertical().id_salt("yaml_tree").auto_shrink([false, false]).show(ui, |ui| {
                let q = st.query.to_lowercase();
                let mut last_dir = String::new();
                for (path, _) in files.iter().filter(|(p, _)| q.is_empty() || p.to_lowercase().contains(&q)) {
                    let (dir, name) = path.rsplit_once('/').map(|(d, n)| (d.to_string(), n.to_string())).unwrap_or((String::new(), path.clone()));
                    if dir != last_dir && !dir.is_empty() {
                        ui.add_space(4.0);
                        ui.label(RichText::new(format!("\u{e0d8}  {dir}")).family(egui::FontFamily::Name("lucide-light".into())).size(11.5).color(MUTED));
                        last_dir = dir.clone();
                    }
                    let selected = st.path.as_deref() == Some(path.as_str());
                    let indent = if dir.is_empty() { 0.0 } else { 12.0 };
                    ui.horizontal(|ui| {
                        ui.add_space(indent);
                        if ui.selectable_label(selected, RichText::new(&name).size(12.5)).clicked() && !selected {
                            st.path = Some(path.clone());
                            st.draft = None;
                            st.message = None;
                        }
                    });
                }
            });
        });
        ui.scope_builder(egui::UiBuilder::new().max_rect(editor_rect), |ui| {
            let Some(path) = st.path.clone() else {
                ui.centered_and_justified(|ui| ui.label(RichText::new("Pick a file from the tree to view and edit its YAML.").color(MUTED)));
                return;
            };
            ui.horizontal(|ui| {
                ui.label(RichText::new(&path).monospace().size(12.0).color(TEXT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let dirty = st.draft.as_ref().is_some_and(|d| Some(d) != current.as_ref());
                    if ui.add_enabled(dirty && errors.is_empty(), egui::Button::new(RichText::new("Save").color(egui::Color32::WHITE)).fill(ACCENT))
                        .on_disabled_hover_text(if errors.is_empty() { "No changes" } else { "Fix YAML errors first." }).clicked() {
                        match apply(editor.project.scope(), &path, &text) {
                            Ok(message) => { st.message = Some((true, message)); st.draft = None; }
                            Err(message) => st.message = Some((false, message)),
                        }
                    }
                    if dirty && ui.button("Cancel").clicked() { st.draft = None; st.message = None; }
                });
            });
            if let Some((ok, message)) = &st.message { ui.colored_label(if *ok { egui::Color32::from_rgb(0x39, 0xD2, 0xC0) } else { RED }, message); }
            if st.errors_open || !errors.is_empty() {
                egui::Frame::new().stroke(egui::Stroke::new(1.0, if errors.is_empty() { BORDER } else { RED })).corner_radius(8).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("YAML Validation Errors").strong().color(TEXT));
                    if errors.is_empty() { ui.label(RichText::new("There are currently no YAML validation errors.").size(12.0).color(MUTED)); }
                    for e in &errors { ui.label(RichText::new(e).size(12.0).color(RED)); }
                });
            }
            ui.add_space(6.0);
            let mut draft = text.clone();
            egui::ScrollArea::both().id_salt(("yaml_editor", &path)).auto_shrink([false, false]).show(ui, |ui| {
                let numbers = (1..=draft.lines().count().max(1)).map(|n| format!("{n:>3}")).collect::<Vec<_>>().join("\n");
                ui.horizontal_top(|ui| {
                    let mut job = egui::text::LayoutJob::simple(numbers, egui::FontId::monospace(12.0), MUTED, f32::INFINITY);
                    job.sections[0].format.line_height = Some(18.0);
                    ui.label(job);
                    if ui.add(egui::TextEdit::multiline(&mut draft).code_editor().font(egui::FontId::monospace(13.0)).desired_width(f32::INFINITY).desired_rows(30).frame(false)).changed() {
                        st.draft = Some(draft.clone());
                        st.message = None;
                    }
                });
            });
        });
    });
    if close || ctx.input(|i| i.key_pressed(egui::Key::Escape)) { st.open = false; }
    ctx.data_mut(|d| d.insert_temp(state_id(), st));
}
