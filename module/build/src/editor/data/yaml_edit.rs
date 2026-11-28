pub use fullapp_build_core::editor::data::yaml_edit::*;
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use egui::RichText;
use crate::editor::Editor;

fn state_id() -> egui::Id { egui::Id::new("project_yamls") }
pub fn open(ctx: &egui::Context) { ctx.data_mut(|d| d.insert_temp(state_id(), State { open: true, ..Default::default() })); }

pub fn window(editor: &mut Editor, ctx: &egui::Context) {
    let mut st: State = ctx.data(|d| d.get_temp(state_id())).unwrap_or_default();
    if !st.open { return; }
    let files = crate::export::project_yaml::files(&editor.project);
    let current = st.path.as_ref().and_then(|p| files.iter().find(|(f, _)| f == p)).map(|(_, t)| t.clone());
    let text = st.draft.clone().or(current.clone()).unwrap_or_default();
    let errors: Vec<String> = match &st.path { Some(p) => validate(p, &text), None => vec![] };
    let mut close = false;
    let size = ctx.content_rect().size() * egui::vec2(0.86, 0.84);
    let frame = egui::Frame::new().fill(color(ctx, Role::SurfacePanel)).stroke(egui::Stroke::new(1.0, color(ctx, Role::Line))).corner_radius(12).inner_margin(egui::Margin::same(16));
    egui::Modal::new(egui::Id::new("project_yamls_modal")).frame(frame).show(ctx, |ui| {
        ui.set_width(size.x);
        ui.set_height(size.y);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(t!("build-data-project-yamls")).font(egui::FontId::new(17.0, crate::render::bold_family())).color(color(ui, Role::Text)));
                ui.label(RichText::new(t!("build-data-project-yamls-help")).size(12.5).color(color(ui, Role::TextMuted)));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new(crate::studio::LUCIDE_X.to_string()).family(egui::FontFamily::Name("lucide-light".into())).size(16.0).color(color(ui, Role::TextMuted))).frame(false)).clicked() { close = true; }
                if ui.button(t!("build-data-download-project-yamls")).clicked() { editor.download_yamls(); }
                let label = if errors.is_empty() { t!("build-data-no-yaml-errors") } else if errors.len() == 1 { t!("build-data-one-yaml-error") } else { t!("build-data-yaml-errors", count = errors.len().to_string()) };
                let b = ui.add(egui::Button::new(RichText::new(label).color(if errors.is_empty() { color(ui, Role::TextMuted) } else { color(ui, Role::BuildEditorRed) })));
                if b.clicked() { st.errors_open = !st.errors_open; }
            });
        });
        ui.add_space(10.0);
        let body = ui.available_rect_before_wrap();
        let tree = egui::Rect::from_min_size(body.min, egui::vec2(300.0_f32.min(body.width() * 0.32), body.height()));
        let editor_rect = egui::Rect::from_min_max(egui::pos2(tree.right() + 12.0, body.top()), body.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(tree), |ui| {
            crate::editor::left::search_box(ui, &mut st.query, &t!("build-data-search-files"));
            ui.add_space(6.0);
            egui::ScrollArea::vertical().id_salt("yaml_tree").auto_shrink([false, false]).show(ui, |ui| {
                let q = st.query.to_lowercase();
                let mut last_dir = String::new();
                for (path, _) in files.iter().filter(|(p, _)| q.is_empty() || p.to_lowercase().contains(&q)) {
                    let (dir, name) = path.rsplit_once('/').map(|(d, n)| (d.to_string(), n.to_string())).unwrap_or((String::new(), path.clone()));
                    if dir != last_dir && !dir.is_empty() {
                        ui.add_space(4.0);
                        let folder = format!("\u{e0d8}  {dir}");
                        ui.label(RichText::new(folder).family(egui::FontFamily::Name("lucide-light".into())).size(11.5).color(color(ui, Role::TextMuted)));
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
                ui.centered_and_justified(|ui| ui.label(RichText::new(t!("build-data-pick-yaml-file")).color(color(ui, Role::TextMuted))));
                return;
            };
            ui.horizontal(|ui| {
                ui.label(RichText::new(&path).monospace().size(12.0).color(color(ui, Role::Text)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let dirty = st.draft.as_ref().is_some_and(|d| Some(d) != current.as_ref());
                    if ui.add_enabled(dirty && errors.is_empty(), egui::Button::new(RichText::new(t!("save")).color(color(ui, Role::AccentText))).fill(color(ui, Role::Accent)))
                        .on_disabled_hover_text(if errors.is_empty() { t!("build-data-no-changes") } else { t!("build-data-fix-yaml-errors") }).clicked() {
                        match apply(editor.project.scope(), &path, &text) {
                            Ok(message) => { st.message = Some((true, message)); st.draft = None; }
                            Err(message) => st.message = Some((false, message)),
                        }
                    }
                    if dirty && ui.button(t!("cancel")).clicked() { st.draft = None; st.message = None; }
                });
            });
            if let Some((ok, message)) = &st.message { ui.colored_label(if *ok { color(ui, Role::BuildDataSuccess) } else { color(ui, Role::BuildEditorRed) }, message); }
            if st.errors_open || !errors.is_empty() {
                egui::Frame::new().stroke(egui::Stroke::new(1.0, if errors.is_empty() { color(ui, Role::Line) } else { color(ui, Role::BuildEditorRed) })).corner_radius(8).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(t!("build-data-yaml-validation-errors")).strong().color(color(ui, Role::Text)));
                    if errors.is_empty() { ui.label(RichText::new(t!("build-data-no-yaml-validation-errors")).size(12.0).color(color(ui, Role::TextMuted))); }
                    for e in &errors { ui.label(RichText::new(e).size(12.0).color(color(ui, Role::BuildEditorRed))); }
                });
            }
            ui.add_space(6.0);
            let mut draft = text.clone();
            egui::ScrollArea::both().id_salt(("yaml_editor", &path)).auto_shrink([false, false]).show(ui, |ui| {
                let numbers = (1..=draft.lines().count().max(1)).map(|n| format!("{n:>3}")).collect::<Vec<_>>().join("\n");
                ui.horizontal_top(|ui| {
                    let mut job = egui::text::LayoutJob::simple(numbers, egui::FontId::monospace(12.0), color(ui, Role::TextMuted), f32::INFINITY);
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
