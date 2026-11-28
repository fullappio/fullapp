pub use fullapp_build_core::editor::data::sources::*;
use crate::studio::*;
use crate::core::model::*;
use egui::{pos2, vec2, Align2, Color32, FontFamily, FontId, Rect, RichText, Sense, Stroke, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use crate::run::dart_preview::DartPreview;
use crate::editor::Editor;
use crate::run::localrun::LocalRun;
use crate::editor::data::schema::SchemaUi;

pub use crate::core::model::sources::{CloudSettings, SourceFile};

pub fn list(app: &mut FlowApp, ui: &mut Ui) {
    let cloud = app.editor.left == LeftTab::CloudFunctions;
    let add = if cloud { crate::editor::canvas::workspace::nav_header_docs_tip(ui, &t!("build-data-cloud-functions"), "https://docs.flutterflow.io/", &t!("build-data-custom-code-docs"), &t!("build-data-create-custom-code")) } else { crate::editor::canvas::workspace::nav_header(ui, &t!("build-data-custom-code")) };
    egui::Popup::menu(&add).show(|ui| {
        let categories: &[&str] = if cloud {
            &["Cloud Functions"]
        } else {
            &["Actions", "Functions", "Widgets"]
        };
        for category in categories {
            if ui.button(if cloud { t!("build-data-firebase-cloud-function") } else { crate::editor::code::custom::label(category).to_string() }).clicked() {
                let file = crate::editor::code::custom::new_file(&app.editor.project, category);
                app.editor.project.scope().custom_code.push(file);
                app.schema.code_sel = app.editor.project.custom_code.len() - 1;
                app.schema.cloud_package_open = false;
                ui.close();
            }
        }
        if cloud {
            let supabase = crate::action::online::supabase(&app.editor.project);
            if ui.add_enabled(supabase, egui::Button::new(t!("build-data-supabase-edge-function"))).on_disabled_hover_text(t!("build-data-supabase-edge-help")).clicked() {
                let file = crate::editor::code::custom::new_file(&app.editor.project, crate::action::online::EDGE);
                app.editor.project.scope().custom_code.push(file);
                app.schema.code_sel = app.editor.project.custom_code.len() - 1;
                app.schema.cloud_package_open = false;
                ui.close();
            }
        }
    });
    crate::editor::left::search_box(ui, &mut app.schema.code_search, &if cloud { t!("build-data-search-cloud-functions") } else { t!("build-data-search-custom-code") });
    ui.add_space(if cloud { -1.0 } else { 8.0 });
    let query = app.schema.code_search.to_lowercase();
    if cloud {
        cloud_list(app, ui, &query);
    } else {
        for category in ["Actions", "Functions", "Widgets", CODE_FILES] {
            egui::CollapsingHeader::new(format!("{}  {}", crate::editor::code::custom::label(category), app.editor.project.custom_code.iter().filter(|f| f.category == category).count()))
                .default_open(true)
                .show(ui, |ui| {
                    for (i, file) in app.editor.project.custom_code.iter().enumerate().filter(|(_, f)| {
                        f.category == category && f.name.to_lowercase().contains(&query)
                    }) {
                        if ui.selectable_label(app.schema.code_sel == i, &file.name).clicked() {
                            app.schema.code_sel = i;
                        }
                    }
                });
        }
    }
}

fn cloud_list(app: &mut FlowApp, ui: &mut Ui, query: &str) {
    ui.spacing_mut().item_spacing.y = 0.0;
    let firebase = app.project.custom_code.iter().filter(|f| f.category == "Cloud Functions").count();
    cloud_category(app, ui, "cloud_firebase_open", &t!("build-data-firebase-cloud-functions"), firebase, CloudMark::Firebase, |app, ui| {
        if "package.json".contains(query) {
            if cloud_row(ui, "package.json", 18.0, app.schema.cloud_package_open) {
                app.schema.cloud_package_open = true;
            }
        }
        let indices: Vec<usize> = app.project.custom_code.iter().enumerate()
            .filter(|(_, f)| f.category == "Cloud Functions" && f.name.to_lowercase().contains(query)).map(|(i, _)| i).collect();
        for i in indices {
            let name = app.project.custom_code[i].name.clone();
            if cloud_row(ui, &name, 18.0, app.schema.code_sel == i && !app.schema.cloud_package_open) {
                app.schema.code_sel = i;
                app.schema.cloud_package_open = false;
            }
        }
    });
    let edge = crate::action::online::EDGE;
    let supabase = app.project.custom_code.iter().filter(|f| f.category == edge).count();
    cloud_category(app, ui, "cloud_supabase_open", &t!("build-data-supabase-edge-functions"), supabase, CloudMark::Supabase, |app, ui| {
        let indices: Vec<usize> = app.project.custom_code.iter().enumerate()
            .filter(|(_, f)| f.category == edge && f.name.to_lowercase().contains(query)).map(|(i, _)| i).collect();
        for i in indices {
            let name = app.project.custom_code[i].name.clone();
            if cloud_row(ui, &name, 18.0, app.schema.code_sel == i && !app.schema.cloud_package_open) {
                app.schema.code_sel = i;
                app.schema.cloud_package_open = false;
            }
        }
    });
}

fn cloud_category(app: &mut FlowApp, ui: &mut Ui, id: &str, title: &str, count: usize, mark: CloudMark, body: impl FnOnce(&mut FlowApp, &mut Ui)) {
    let open_id = egui::Id::new(id);
    let open = ui.ctx().data_mut(|d| *d.get_temp_mut_or_insert_with(open_id, || true));
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 31.0), Sense::click());
    let c = rect.left_center();
    if response.hovered() { ui.painter().rect_filled(rect, 5, color(ui, Role::FormHover)); }
    let (cx, cy) = (c.x + 11.0, c.y);
    let triangle = if open { vec![pos2(cx - 4.0, cy - 2.0), pos2(cx + 4.0, cy - 2.0), pos2(cx, cy + 3.0)] }
        else { vec![pos2(cx - 2.0, cy - 4.0), pos2(cx - 2.0, cy + 4.0), pos2(cx + 3.0, cy)] };
    ui.painter().add(egui::Shape::convex_polygon(triangle, color(ui, Role::TextMuted), Stroke::NONE));
    match mark {
        CloudMark::Firebase => firebase_flame(ui, pos2(c.x + 23.0, cy), 13.0),
        CloudMark::Supabase => { ui.painter().text(pos2(c.x + 23.0, cy), Align2::CENTER_CENTER, '\u{eedd}', FontId::new(17.0, FontFamily::Name("material".into())), color(ui, Role::BuildDataArtSupabase)); }
    }
    let mut job = egui::text::LayoutJob::default();
    let font = FontId::new(13.0, FontFamily::Name("storyboard-bold".into()));
    job.append(title, 0.0, egui::TextFormat::simple(font, color(ui, Role::Text)));
    job.append(&format!(" {count}"), 0.0, egui::TextFormat::simple(FontId::new(13.0, FontFamily::Name("storyboard".into())), color(ui, Role::Text)));
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(pos2(c.x + 39.0, cy - galley.size().y / 2.0), galley, color(ui, Role::Text));
    if response.clicked() {
        ui.ctx().data_mut(|d| d.insert_temp(open_id, !open));
    }
    if open { body(app, ui); }
    ui.add_space(2.0);
}

fn cloud_row(ui: &mut Ui, label: &str, indent: f32, selected: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
    if selected || response.hovered() {
        ui.painter().rect_filled(rect, 5, color(ui, Role::FormHover));
    }
    ui.painter().text(rect.left_center() + vec2(indent, 0.0), Align2::LEFT_CENTER, label,
        FontId::new(13.0, FontFamily::Name("storyboard".into())), color(ui, Role::Text));
    response.clicked()
}

fn package_mark(p: &egui::Painter, c: egui::Pos2, s: f32, muted: Color32) {
    let pt = |x: f32, y: f32| pos2(c.x + x * s, c.y + y * s);
    let outline = vec![pt(0.0, -0.5), pt(0.5, -0.22), pt(0.5, 0.24), pt(0.0, 0.5), pt(-0.5, 0.24), pt(-0.5, -0.22)];
    p.add(egui::Shape::closed_line(outline, Stroke::new(1.5, muted)));
    p.line_segment([pt(0.0, -0.5), pt(0.0, 0.0)], Stroke::new(1.5, muted));
    p.line_segment([pt(-0.5, -0.22), pt(0.0, 0.0)], Stroke::new(1.5, muted));
    p.line_segment([pt(0.5, -0.22), pt(0.0, 0.0)], Stroke::new(1.5, muted));
}

fn cloud_package_editor(editor: &mut Editor, ui: &mut Ui) {
    let area = ui.available_rect_before_wrap();
    let p = ui.painter().clone();
    let label_font = FontId::new(11.5, FontFamily::Name("storyboard".into()));
    let text_font = FontId::new(13.0, FontFamily::Name("storyboard".into()));
    p.text(pos2(area.left(), area.top() + 16.0), Align2::LEFT_CENTER, t!("build-data-file-name"), label_font, color(ui, Role::TextMuted));
    let field = Rect::from_min_size(pos2(area.left() + 6.0, area.top() + 28.0), vec2(290.0, 32.0));
    p.rect(field, 6, Color32::TRANSPARENT, Stroke::new(1.0, color(ui, Role::Line)), egui::StrokeKind::Inside);
    let package_name = "package.json";
    p.text(pos2(field.left() + 12.0, field.center().y), Align2::LEFT_CENTER, package_name, text_font.clone(), color(ui, Role::Text));
    package_mark(&p, pos2(area.right() - 90.0, area.top() + 36.0), 16.0, color(ui, Role::TextMuted));
    let save = Rect::from_min_size(pos2(area.right() - 64.0, area.top() + 17.0), vec2(60.0, 30.0));
    if ui.put(save, egui::Button::new(RichText::new(t!("save")).color(color(ui, Role::AccentText))).fill(color(ui, Role::Accent)).corner_radius(6)).clicked() { editor.save(); }
    let rule = area.top() + 67.0;
    p.line_segment([pos2(area.left(), rule), pos2(area.right(), rule)], Stroke::new(1.0, color(ui, Role::Line)));
    let tools = Rect::from_min_size(pos2(area.right() - 68.0, rule + 8.0), vec2(58.0, 30.0));
    p.rect(tools, 8, Color32::TRANSPARENT, Stroke::new(1.0, color(ui, Role::Line)), egui::StrokeKind::Inside);
    let clear = pos2(tools.left() + 15.0, tools.center().y);
    p.line_segment([pos2(clear.x - 5.0, clear.y - 4.0), pos2(clear.x + 5.0, clear.y - 4.0)], Stroke::new(1.5, color(ui, Role::TextMuted)));
    p.line_segment([pos2(clear.x, clear.y - 4.0), pos2(clear.x, clear.y + 5.0)], Stroke::new(1.5, color(ui, Role::TextMuted)));
    p.line_segment([pos2(clear.x - 7.0, clear.y + 6.0), pos2(clear.x + 7.0, clear.y - 6.0)], Stroke::new(1.5, color(ui, Role::TextMuted)));
    let split = crate::render::nav_icons::glyph("vertical_split");
    p.text(pos2(tools.left() + 42.0, tools.center().y), Align2::CENTER_CENTER, split, crate::render::nav_icons::font(16.0), color(ui, Role::TextMuted));
    let mut package = cloud_package(&editor.project);
    let code = Rect::from_min_max(pos2(area.left() + 44.0, rule + 8.0), pos2(area.right() - 10.0, area.bottom() - 6.0));
    let response = ui.put(code, egui::TextEdit::multiline(&mut package).code_editor().frame(false).desired_width(code.width()));
    if response.changed() { crate::core::project_setting::cloud::PACKAGE_JSON.set(editor.project.scope(), package.clone()); }
    let lines = package.lines().count().max(1) as f32;
    for i in 0..lines as usize {
        p.text(pos2(area.left() + 14.0, rule + 20.0 + i as f32 * 15.0), Align2::LEFT_CENTER, (i + 1).to_string(),
            FontId::monospace(12.0), color(ui, Role::TextMuted));
    }
    if !package.trim().is_empty() {
        if let Some(error) = cloud_package_error(&editor.project) {
            p.text(pos2(area.left() + 6.0, area.bottom() - 8.0), Align2::LEFT_BOTTOM, error, text_font, color(ui, Role::BuildEditorRed));
        }
    }
}

pub fn editor(local: &mut LocalRun, schema: &mut SchemaUi, dart_preview: &mut DartPreview, editor: &mut Editor, ui: &mut Ui) {
    let cloud = editor.left == LeftTab::CloudFunctions;
    if cloud && schema.cloud_package_open {
        cloud_package_editor(editor, ui);
        return;
    }
    let visible: Vec<_> = editor
        .project
        .custom_code
        .iter()
        .enumerate()
        .filter(|(_, f)| is_server(f) == cloud)
        .map(|(i, _)| i)
        .collect();
    if visible.is_empty() {
        ui.add_space((ui.available_height() / 2.0 - 126.0).max(20.0));
        ui.vertical_centered(|ui| {
            crate::editor::canvas::workspace::code_empty_image(ui);
            ui.add_space(18.0);
            ui.label(RichText::new(if cloud { t!("build-data-no-cloud-functions") } else { t!("build-data-no-custom-code") }).strong().size(15.0));
            ui.label(RichText::new(if cloud { t!("build-data-first-cloud-function") } else { t!("build-data-first-custom-code") }).color(color(ui, Role::TextMuted)));
            if cloud { ui.label(RichText::new(t!("build-data-first-cloud-function-end")).color(color(ui, Role::TextMuted))); }
        });
        return;
    }
    if !visible.contains(&schema.code_sel) {
        schema.code_sel = visible[0];
    }
    let i = schema.code_sel;
    if schema.code_return.is_some() && ui.button(t!("build-data-back-to-flow-editor")).clicked() {
        editor.flow_editor = schema.code_return.take();
        editor.left = LeftTab::Pages;
        editor.right = RightTab::Actions;
        return;
    }
    let uses = crate::editor::code::custom::editor_usages(editor, &editor.project.custom_code[i]);
    let mut remove = false;
    let mut duplicate = false;
    let mut use_in_flow = false;
    let mut insert_widget = false;
    let mut renamed = None;
    let mut run_dart_preview = false;
    let error = source_error(&editor.project.custom_code[i], &editor.project.custom_code);
    let others = editor.project.custom_code.clone();
    let project_region = crate::core::project_setting::firebase::REGION.get(&editor.project);
    let area = ui.available_rect_before_wrap();
    let inspector_width = 340.0_f32.min(area.width() * 0.44);
    let inspector_rect = if cloud { area } else { egui::Rect::from_min_max(egui::pos2(area.right() - inspector_width, area.top()), area.max) };
    let source_rect = egui::Rect::from_min_max(area.min, egui::pos2(inspector_rect.left() - 24.0, area.bottom()));
    let file = &mut editor.project.scope().custom_code[i];
    let old_name = file.name.clone();
    ui.scope_builder(egui::UiBuilder::new().id_salt("source_inspector").max_rect(inspector_rect), |ui| {
    ui.set_max_width(inspector_rect.width());
    let name_id = ui.id().with(("source_name", i, &old_name));
    let mut draft = ui.ctx().data_mut(|d| {
        d.get_temp::<String>(name_id)
            .unwrap_or_else(|| old_name.clone())
    });
    let edge = file.category == crate::action::online::EDGE;
    ui.label(RichText::new(if edge { t!("build-data-edge-function") } else if cloud { t!("build-data-cloud-function") } else { crate::editor::code::custom::label(&file.category).to_string() }).strong().size(15.0));
    let response = ui.add(egui::TextEdit::singleline(&mut draft)
        .id(egui::Id::new(("source_name_input", i))).desired_width(f32::INFINITY));
    let commit_name = response.lost_focus();
    ui.horizontal(|ui| {
        if ui.small_button(t!("duplicate")).clicked() { duplicate = true; }
        let button=ui.add_enabled(uses.is_empty(), egui::Button::new(t!("delete")).small());
        ui.ctx().data_mut(|data|data.insert_temp(egui::Id::new("source_delete_control"),(button.rect,button.enabled())));
        if button.on_hover_text(t!("build-data-remove-uses-first")).clicked() { remove = true; }
    });
    ui.ctx().data_mut(|d| d.insert_temp(name_id, draft.clone()));
    if commit_name && draft != old_name && valid_name(file, &draft) {
        let mut candidate = file.clone();
        candidate.name = draft.clone();
        if !others
            .iter()
            .enumerate()
            .any(|(j, f)| j != i && source_path(f) == source_path(&candidate))
        {
            renamed = Some((file.category.clone(), old_name.clone(), draft.clone()));
            file.name = draft.clone();
            if file.category != CODE_FILES { file.source = rename_identifier(&file.source, &old_name, &file.name); }
            if file.category == "Widgets" {
                file.source = rename_identifier(
                    &file.source,
                    &crate::export::codegen::pascal(&old_name),
                    &crate::export::codegen::pascal(&file.name),
                );
            }
            ui.ctx().data_mut(|data|data.remove::<String>(name_id));
        }
    }
    ui.label(
        RichText::new(source_path(file))
            .monospace()
            .size(11.0)
            .color(color(ui, Role::TextMuted)),
    );
    ui.add(
        egui::TextEdit::singleline(&mut file.description)
            .id(egui::Id::new(("source_description_input",i)))
            .hint_text(t!("build-data-description-hint"))
            .desired_width(f32::INFINITY),
    );
    if let Some(error) = error {
        ui.label(RichText::new(error).color(color(ui, Role::BuildEditorRed)));
    }
    if !valid_name(file, &draft) {
        ui.label(RichText::new(t!("build-data-valid-source-name")).color(color(ui, Role::BuildEditorRed)));
    }
    if edge {
        ui.label(RichText::new(t!("build-data-edge-function-help")).color(color(ui, Role::TextMuted)).size(12.0));
        ui.horizontal(|ui| {
            ui.label(t!("build-data-verify-jwt"));
            crate::editor::property::toggle(ui, &mut file.cloud.require_authentication);
        }).response.on_hover_text(t!("build-data-verify-jwt-help"));
        ui.horizontal(|ui| {
            if ui.button(t!("build-data-copy-boilerplate")).clicked() { ui.ctx().copy_text(crate::action::online::edge_boilerplate(file)); }
            if ui.add_enabled(source_error(file, &others).is_none(), egui::Button::new(t!("build-data-copy-to-editor"))).clicked() { file.source = crate::action::online::edge_boilerplate(file); }
            ui.add_enabled(false, egui::Button::new(t!("build-data-deploy"))).on_disabled_hover_text(t!("build-data-deploy-supabase-help"));
        });
        crate::editor::code::custom::definition_ui(ui, file);
    }
    if cloud && !edge {
        ui.label(
            RichText::new(
                t!("build-data-cloud-source-note"),
            )
            .color(color(ui, Role::TextMuted))
            .size(12.0),
        );
        egui::CollapsingHeader::new(t!("build-data-boilerplate-settings")).id_salt("cloud_boilerplate_settings").default_open(true).show(ui, |ui| {
            egui::Grid::new("cloud_options").num_columns(2).spacing([18.0, 8.0]).show(ui, |ui| {
                ui.label(t!("build-data-memory-allocation"));
                egui::ComboBox::from_id_salt("cloud_memory").selected_text(if file.cloud.memory.is_empty() { t!("build-data-default") } else { file.cloud.memory.clone() }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut file.cloud.memory, String::new(), t!("build-data-default"));
                    for memory in ["128MB", "256MB", "512MB", "1GB", "2GB", "4GB", "8GB"] {
                        ui.selectable_value(&mut file.cloud.memory, memory.into(), memory);
                    }
                });
                ui.end_row();
                ui.label(t!("build-data-timeout"));
                ui.horizontal(|ui| {
                    let mut configured = file.cloud.timeout_seconds != 0;
                    if ui.checkbox(&mut configured, t!("build-data-custom")).changed() {
                        file.cloud.timeout_seconds = if configured { 60 } else { 0 };
                    }
                    if configured { ui.add(egui::DragValue::new(&mut file.cloud.timeout_seconds).range(1..=u32::MAX)); }
                });
                ui.end_row();
                ui.label(t!("build-data-cloud-function-region"));
                ui.add(egui::TextEdit::singleline(&mut file.cloud.region).hint_text(t!("build-data-project-default")));
                ui.end_row();
                ui.label(t!("build-data-require-authentication"));
                ui.checkbox(&mut file.cloud.require_authentication, "");
                ui.end_row();
            });
        });
        ui.horizontal(|ui| {
            if ui.button(t!("build-data-copy-boilerplate")).clicked() {
                ui.ctx().copy_text(cloud_boilerplate_with_region(file, &project_region));
            }
            if ui.add_enabled(source_error(file, &others).is_none(), egui::Button::new(t!("build-data-copy-to-editor"))).clicked() {
                file.source = cloud_boilerplate_with_region(file, &project_region);
            }
            ui.add_enabled(false, egui::Button::new(t!("build-data-deploy")))
                .on_disabled_hover_text(t!("build-data-deploy-firebase-help"));
        });
        crate::editor::code::custom::definition_ui(ui, file);
    }
    if !cloud && file.category != CODE_FILES {
        ui.horizontal_wrapped(|ui| {
            run_dart_preview = ui.button(t!("build-data-dart-preview")).clicked();
            if file.category == "Widgets" {
                insert_widget = ui.button(t!("build-data-add-to-current-page")).clicked();
            } else {
                use_in_flow = ui.button(t!("build-data-use-in-flow-editor")).clicked();
            }
            ui.add(egui::Label::new(RichText::new(t!("build-data-uses", count = uses.len().to_string())).color(color(ui, Role::TextMuted))).extend());
        });
        crate::editor::data::schema::tabs(
            ui,
            &mut schema.code_tab,
            &[t!("build-data-code").as_str(), t!("build-data-definition").as_str(), t!("build-data-used-by").as_str()],
        );
        if schema.code_tab != 2 {
            egui::ScrollArea::vertical().id_salt("custom_definition").show(ui, |ui| {
                crate::editor::code::custom::definition_ui(ui, file);
            });
        }
    }
    if cloud {
        ui.separator();
        egui::ScrollArea::both().id_salt(("source_editor", i)).auto_shrink([false, false]).show(ui, |ui| {
            ui.add(egui::TextEdit::multiline(&mut file.source).code_editor().desired_width(f32::INFINITY).desired_rows(35));
        });
    }
    });
    if !cloud {
        ui.painter().vline(inspector_rect.left() - 12.0, area.y_range(), egui::Stroke::new(1.0, color(ui, Role::Line)));
        ui.scope_builder(egui::UiBuilder::new().id_salt("custom_source_code").max_rect(source_rect), |ui| {
            ui.set_max_width(source_rect.width());
            let title = match file.category.as_str() { "Widgets" => t!("build-data-widget-code"), "Functions" => t!("build-data-function-code"), _ => t!("build-data-action-code") };
            ui.label(RichText::new(title).strong());
            ui.separator();
            egui::ScrollArea::both().id_salt(("custom_code", i)).auto_shrink([false, false]).show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    let numbers = (1..=file.source.lines().count().max(1)).map(|n| n.to_string()).collect::<Vec<_>>().join("\n");
                    ui.label(RichText::new(numbers).monospace().size(12.5).color(color(ui, Role::TextMuted)));
                    let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, _wrap_width: f32| {
                        ui.fonts_mut(|fonts| fonts.layout_job(crate::studio::dialogs::highlight_editable(text.as_str())))
                    };
                    ui.add(egui::TextEdit::multiline(&mut file.source).code_editor().font(egui::FontId::monospace(13.0)).layouter(&mut layouter).desired_width((source_rect.width() - 40.0).max(200.0)).desired_rows(35));
                });
            });
        });
    }
    if let Some((category, old, new)) = renamed {
        crate::editor::code::custom::rename_references(editor.project.scope(), &category, &old, &new);
        crate::editor::code::file_editor::rename_editor_references(&mut editor.file_editor, &category, &old, &new);
    }
    if run_dart_preview { dart_preview.show(&local.custom_sdk); }
    if schema.code_tab == 2 && !cloud {
        ui.scope_builder(egui::UiBuilder::new().max_rect(egui::Rect::from_min_max(inspector_rect.min + egui::vec2(0.0, 240.0), inspector_rect.max)), |ui| {
        if uses.is_empty() {
            ui.label(RichText::new(t!("build-data-no-uses-yet")).color(color(ui, Role::TextMuted)));
        }
        for usage in uses {
            if ui.button(&usage.label).clicked() {
                crate::editor::code::custom::open_usage(schema, editor, usage);
                break;
            }
        }
            });
    }
    if insert_widget {
        let file = editor.project.custom_code[i].clone();
        crate::editor::code::custom::insert_widget(schema, editor, &file);
    }
    if use_in_flow {
        crate::editor::code::file_editor::close(editor);
        let file = &editor.project.custom_code[i];
        let mut call = crate::action::new_call(
            crate::action::def(if file.category == "Functions" {
                "custom_function"
            } else {
                "custom_action"
            })
            .unwrap(),
        );
        call.params.insert("name".into(), file.name.clone());
        let (target, trigger) = if let Some(id) = editor
            .selected
            .filter(|id| editor.root().and_then(|r| r.find(*id)).is_some())
        {
            if let Some(n) = editor.root_mut().and_then(|r| r.find_mut(id)) {
                if let Some(flow) = n.flows.iter_mut().find(|f| f.trigger == Trigger::OnTap) {
                    flow.actions.push(Action::Do(call));
                } else {
                    n.flows.push(ActionFlow {
                        trigger: Trigger::OnTap,
                        actions: vec![Action::Do(call)],
                    });
                }
            }
            (crate::action::FlowTarget::Widget(id), Trigger::OnTap)
        } else {
            let id = match editor.editing {
                Editing::Page(id) => id,
                _ => editor.project.initial_page,
            };
            if let Some(page) = editor.project.scope().pages.iter_mut().find(|p| p.id == id) {
                page.on_load.push(Action::Do(call));
            }
            (crate::action::FlowTarget::PageLoad(id), Trigger::OnTap)
        };
        let mut ed = crate::action::FlowEditor::new(target, trigger);
        ed.sel = Some(crate::action::Sel {
            path: vec![],
            idx: match target {
                crate::action::FlowTarget::Widget(id) => editor
                    .root()
                    .and_then(|r| r.find(id))
                    .and_then(|n| n.flows.iter().find(|f| f.trigger == trigger))
                    .map(|f| f.actions.len().saturating_sub(1))
                    .unwrap_or(0),
                crate::action::FlowTarget::PageLoad(id) => editor
                    .project
                    .page(id)
                    .map(|p| p.on_load.len().saturating_sub(1))
                    .unwrap_or(0),
                crate::action::FlowTarget::Block(_) => 0,
            },
        });
        schema.code_return = None;
        editor.flow_editor = Some(ed);
        editor.left = LeftTab::Pages;
        editor.right = RightTab::Actions;
    }
    if duplicate {
        let mut copy = editor.project.custom_code[i].clone();
        let mut n = 1;
        while editor
            .project
            .custom_code
            .iter()
            .any(|f| f.name == format!("{}Copy{n}", copy.name))
        {
            n += 1;
        }
        let old = copy.name.clone();
        copy.name = format!("{}Copy{n}", old);
        copy.source = rename_identifier(&copy.source, &old, &copy.name);
        if copy.category == "Widgets" {
            copy.source = rename_identifier(
                &copy.source,
                &crate::export::codegen::pascal(&old),
                &crate::export::codegen::pascal(&copy.name),
            );
        }
        editor.project.scope().custom_code.push(copy);
        schema.code_sel = editor.project.custom_code.len() - 1;
    }
    if remove {
        editor.project.scope().custom_code.remove(i);
        schema.code_sel = 0;
    }
}

pub fn collections_list(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    let add = crate::editor::canvas::workspace::nav_header_tip(ui, "Firestore", &t!("build-data-add-new-collection"));
    if add.clicked() {
        ui.ctx().data_mut(|d| {
            d.insert_temp(egui::Id::new(CREATE_COLLECTION), (String::new(), false, String::new()));
            d.remove::<String>(egui::Id::new(CREATE_COLLECTION_ERROR));
        });
    }
    let settings_rect = egui::Rect::from_min_size(add.rect.min - egui::vec2(36.0, 0.0), egui::vec2(28.0, 32.0));
    let gear = ui.put(settings_rect, egui::Button::new(RichText::new("\u{f36e}").family(egui::FontFamily::Name("material".into())).size(18.0)).frame(false));
    fullapp_ui::control::hover_tip(ui, &gear, &t!("build-data-firestore-settings"));
    if gear.clicked() { ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(FIRESTORE_SETTINGS), true)); }
    create_collection_dialog(schema, editor, ui.ctx());
    crate::editor::left::search_box(ui, &mut schema.collection_query, &t!("build-data-search-collections"));
    ui.add_space(8.0);
    for (i, collection) in editor.project.collections.iter().enumerate().filter(|(_, c)| c.name.to_lowercase().contains(&schema.collection_query.to_lowercase())) {
        if ui.add_sized([ui.available_width(), 30.0], egui::Button::new(&collection.name).selected(schema.collection_sel == i)).clicked() {
            schema.collection_sel = i;
            ui.ctx().data_mut(|d| d.remove::<bool>(egui::Id::new(FIRESTORE_SETTINGS)));
        }
    }
}

fn create_collection_dialog(schema: &mut SchemaUi, editor: &mut Editor, ctx: &egui::Context) {
    let key = egui::Id::new(CREATE_COLLECTION);
    let Some((mut name, mut sub, mut description)) = ctx.data(|d| d.get_temp::<(String, bool, String)>(key)) else { return };
    let error_id = egui::Id::new(CREATE_COLLECTION_ERROR);
    let current_error = ctx.data(|d| d.get_temp::<String>(error_id));
    let mut new_error = None;
    let mut done = None;
    let frame = egui::Frame::new().fill(color(ctx, Role::SurfacePanel)).stroke(egui::Stroke::new(1.0, color(ctx, Role::Line))).corner_radius(12).inner_margin(egui::Margin::same(22));
    egui::Modal::new(egui::Id::new("create_collection_modal")).frame(frame).show(ctx, |ui| {
        ui.set_width(436.0);
        ui.label(RichText::new(t!("build-data-create-collection")).strong().size(15.0));
        ui.add_space(12.0);
        egui::Frame::new().fill(color(ui, Role::SurfaceRaised)).stroke(egui::Stroke::new(1.0, color(ui, Role::Accent).gamma_multiply(0.4))).corner_radius(6).inner_margin(egui::Margin::symmetric(10, 10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(t!("build-data-collection-name-note")).color(color(ui, Role::Text)));
        });
        ui.add_space(14.0);
        ui.label(RichText::new(t!("build-data-collection-name")).strong());
        let placeholder = "collection_name";
        let field = ui.add_sized([ui.available_width(), 32.0], egui::TextEdit::singleline(&mut name).hint_text(placeholder));
        if ui.memory(|m| m.focused().is_none()) { field.request_focus(); }
        if let Some(error) = &current_error { ui.label(RichText::new(error).color(color(ui, Role::BuildEditorRed))); }
        ui.add_space(8.0);
        ui.horizontal(|ui| { ui.label(t!("build-data-is-subcollection")); ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { crate::editor::property::toggle(ui, &mut sub); }); });
        ui.add_space(8.0);
        ui.horizontal(|ui| { ui.label(RichText::new(t!("build-data-description-optional")).strong()); ui.label(RichText::new("ⓘ").color(color(ui, Role::TextMuted))).on_hover_text(t!("build-data-collection-description-help")); });
        ui.add_sized([ui.available_width(), 64.0], egui::TextEdit::multiline(&mut description).hint_text(t!("build-data-description-optional")));
        ui.add_space(12.0);
        ui.spacing_mut().item_spacing.x = 25.0;
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(egui::Button::new(RichText::new(t!("build-data-create-button")).color(color(ui, Role::AccentText))).fill(color(ui, Role::Accent)).corner_radius(8).min_size(vec2(81.0, 30.0))).clicked() {
                if name.trim().is_empty() { new_error = Some(t!("build-data-enter-collection-name")); }
                else if editor.project.collections.iter().any(|c| c.name == name.trim()) { new_error = Some(t!("build-data-collection-exists")); }
                else { done = Some(true); }
            }
            if ui.add(egui::Button::new(t!("cancel")).corner_radius(8).min_size(vec2(60.0, 30.0))).clicked() { done = Some(false); }
        });
    });
    if let Some(error) = new_error { ctx.data_mut(|d| d.insert_temp(error_id, error)); }
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { done = Some(false); }
    match done {
        Some(true) => {
            let name = name.trim().to_string();
            if sub { crate::core::project_setting::collection::subcollection(&name).set(editor.project.setup(), true); }
            if !description.trim().is_empty() { crate::core::project_setting::collection::description(&name).set(editor.project.setup(), description.trim().to_string()); }
            editor.project.setup().collections.push(DataType { name, fields: vec![], folder: String::new() });
            schema.collection_sel = editor.project.collections.len() - 1;
            ctx.data_mut(|d| { d.remove::<(String, bool, String)>(key); d.remove::<bool>(egui::Id::new(FIRESTORE_SETTINGS)); d.remove::<String>(error_id); });
        }
        Some(false) => ctx.data_mut(|d| { d.remove::<(String, bool, String)>(key); d.remove::<String>(error_id); }),
        None => ctx.data_mut(|d| d.insert_temp(key, (name, sub, description))),
    }
}

fn firebase_flame(ui: &Ui, c: egui::Pos2, s: f32) {
    let p = ui.painter();
    let pt = |x: f32, y: f32| pos2(c.x + x * s, c.y + y * s);
    let outer = vec![pt(0.0, -0.52), pt(0.28, -0.18), pt(0.34, 0.14), pt(0.20, 0.44), pt(0.0, 0.52), pt(-0.22, 0.40), pt(-0.30, 0.10), pt(-0.18, -0.20)];
    p.add(egui::Shape::convex_polygon(outer, color(ui, Role::BuildDataArtFlame), Stroke::NONE));
    let inner = vec![pt(0.0, -0.16), pt(0.16, 0.10), pt(0.10, 0.36), pt(0.0, 0.46), pt(-0.12, 0.32), pt(-0.14, 0.10)];
    p.add(egui::Shape::convex_polygon(inner, color(ui, Role::BuildDataArtFlameInner), Stroke::NONE));
    let base = vec![pt(-0.18, 0.16), pt(0.18, 0.16), pt(0.14, 0.42), pt(-0.10, 0.44)];
    p.add(egui::Shape::convex_polygon(base, color(ui, Role::BuildDataArtFlameBase), Stroke::NONE));
    let core = vec![pt(0.0, 0.10), pt(0.08, 0.26), pt(0.04, 0.40), pt(-0.02, 0.42), pt(-0.07, 0.26)];
    p.add(egui::Shape::convex_polygon(core, color(ui, Role::BuildDataArtFlameCore), Stroke::NONE));
}

fn firestore_settings(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    ui.add_space(14.0);
    ui.spacing_mut().item_spacing.y = 2.0;
    ui.label(RichText::new(t!("build-data-firestore-settings")).strong().size(16.0));
    ui.label(RichText::new(t!("build-data-firestore-steps")).color(color(ui, Role::TextMuted)));
    ui.spacing_mut().item_spacing.y = 8.0;
    ui.add_space(29.0);
    let mut circles: Vec<Rect> = vec![];
    for (step, (title, body, button, section)) in [
        (t!("build-data-connect-firebase"), t!("build-data-connect-firebase-help"), t!("build-data-open-firebase-settings"), "Firebase"),
        (t!("build-data-turn-on-auth"), t!("build-data-turn-on-auth-help"), t!("build-data-open-auth-settings"), "Authentication"),
    ].into_iter().enumerate() {
        ui.horizontal_top(|ui| {
            ui.add_space(10.0);
            let (rect, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
            circles.push(rect);
            ui.painter().circle_filled(rect.center(), 14.0, color(ui, Role::BgWindow));
            ui.painter().circle_stroke(rect.center(), 14.0, Stroke::new(1.5, if step == 0 { color(ui, Role::Accent) } else { color(ui, Role::Line) }));
            if step == 0 { firebase_flame(ui, rect.center(), 15.0); }
            else { let person = crate::render::nav_icons::glyph("person_outline"); ui.painter().text(rect.center(), Align2::CENTER_CENTER, person, crate::render::nav_icons::font(15.0), color(ui, Role::TextMuted)); }
            ui.add_space(17.0);
            ui.vertical(|ui| {
                ui.label(RichText::new(title).strong());
                ui.label(RichText::new(body).color(color(ui, Role::TextMuted)));
                ui.add_space(7.0);
                let b = if step == 0 { egui::Button::new(RichText::new(button).color(color(ui, Role::AccentText))).fill(color(ui, Role::Accent)) } else { egui::Button::new(button) };
                if ui.add(b.corner_radius(8).min_size(vec2(0.0, 28.0))).clicked() {
                    if let Some(index) = crate::setting::SECTIONS.iter().position(|s| s.name == section) {
                        editor.left = LeftTab::Settings;
                        schema.settings_sel = index;
                    }
                }
            });
        });
        ui.add_space(if step == 0 { 22.0 } else { 18.0 });
    }
    if let [first, second] = circles.as_slice() {
        let x = first.center().x;
        ui.painter().line_segment([pos2(x, first.bottom() + 1.0), pos2(x, second.top() - 1.0)], Stroke::new(1.0, color(ui, Role::Line)));
    }
}

fn firestore_empty_illustration(ui: &Ui, b: Rect) {
    let p = ui.painter().with_clip_rect(b.expand(24.0));
    let x = |v: f32| b.left() + v;
    let y = |v: f32| b.top() + v;
    let pt = |xx: f32, yy: f32| pos2(x(xx), y(yy));
    let blob = vec![pt(28.0, 88.0), pt(42.0, 42.0), pt(82.0, 22.0), pt(250.0, 18.0), pt(288.0, 46.0), pt(300.0, 120.0),
        pt(282.0, 174.0), pt(232.0, 192.0), pt(88.0, 194.0), pt(45.0, 158.0)];
    p.add(egui::Shape::convex_polygon(blob, color(ui, Role::BuildDataArtBlob), Stroke::NONE));
    p.add(egui::Shape::convex_polygon(vec![pt(86.0, 22.0), pt(236.0, 16.0), pt(232.0, 156.0), pt(82.0, 162.0)],
        color(ui, Role::BuildDataArtSheetShadow), Stroke::NONE));
    p.add(egui::Shape::convex_polygon(vec![pt(82.0, 16.0), pt(232.0, 10.0), pt(228.0, 150.0), pt(78.0, 156.0)],
        color(ui, Role::BuildDataArtSheet), Stroke::new(1.0, color(ui, Role::BuildDataArtSheetEdge))));
    for i in 0..5 {
        p.line_segment([pt(94.0 + i as f32 * 26.0, 24.0), pt(92.0 + i as f32 * 26.0, 146.0)], Stroke::new(1.0, color(ui, Role::BuildDataArtSheetLine)));
    }
    let lengths = [46.0, 72.0, 38.0, 88.0, 54.0, 66.0, 32.0, 78.0, 60.0, 44.0, 84.0, 50.0, 68.0, 36.0, 58.0];
    for (i, length) in lengths.iter().take(14).enumerate() {
        let yy = 32.0 + i as f32 * 8.4;
        p.rect_filled(Rect::from_min_size(pos2(x(96.0), y(yy)), vec2(*length, 4.0)), 1.0, color(ui, Role::BuildDataArtSheetText));
    }
    p.line_segment([pt(42.0, 184.0), pt(62.0, 54.0)], Stroke::new(2.5, color(ui, Role::BuildDataArtLadder)));
    p.line_segment([pt(60.0, 184.0), pt(80.0, 54.0)], Stroke::new(2.5, color(ui, Role::BuildDataArtLadder)));
    for i in 0..10 {
        let f = i as f32 / 9.0;
        let ly = 178.0 - f * 118.0;
        let lx = 44.0 - f * 18.0;
        p.line_segment([pt(lx, ly), pt(lx + 18.0, ly - 1.0)], Stroke::new(2.0, color(ui, Role::BuildDataArtLadder)));
    }
    p.circle_filled(pt(72.0, 46.0), 5.5, color(ui, Role::BuildDataArtSkin));
    p.add(egui::Shape::convex_polygon(vec![pt(67.0, 52.0), pt(78.0, 52.0), pt(77.0, 82.0), pt(68.0, 82.0)],
        color(ui, Role::BuildDataArtBody), Stroke::NONE));
    p.line_segment([pt(76.0, 58.0), pt(92.0, 42.0)], Stroke::new(3.0, color(ui, Role::BuildDataArtBody)));
    p.line_segment([pt(70.0, 82.0), pt(64.0, 106.0)], Stroke::new(3.0, color(ui, Role::BuildDataArtLegs)));
    p.line_segment([pt(75.0, 82.0), pt(80.0, 106.0)], Stroke::new(3.0, color(ui, Role::BuildDataArtLegs)));
    p.add(egui::Shape::convex_polygon(vec![pt(158.0, 160.0), pt(190.0, 160.0), pt(194.0, 180.0), pt(154.0, 180.0)],
        color(ui, Role::BuildDataArtStand), Stroke::new(1.0, color(ui, Role::BuildDataArtStandEdge))));
    p.add(egui::Shape::convex_polygon(vec![pt(150.0, 180.0), pt(194.0, 180.0), pt(202.0, 190.0), pt(144.0, 190.0)],
        color(ui, Role::BuildDataArtBase), Stroke::NONE));
    let cable = vec![pt(194.0, 175.0), pt(214.0, 168.0), pt(236.0, 154.0), pt(242.0, 136.0), pt(232.0, 124.0)];
    p.add(egui::Shape::line(cable, Stroke::new(2.5, color(ui, Role::BuildDataArtBase))));
    p.add(egui::Shape::convex_polygon(vec![pt(228.0, 150.0), pt(240.0, 146.0), pt(244.0, 158.0), pt(232.0, 162.0)],
        color(ui, Role::BuildDataArtBase), Stroke::NONE));
}

pub fn collection_editor(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    if ui.ctx().data(|d| d.get_temp::<bool>(egui::Id::new(FIRESTORE_SETTINGS)).unwrap_or(false)) {
        firestore_settings(schema, editor, ui);
        return;
    }
    if editor.project.collections.is_empty() {
        let area = ui.available_rect_before_wrap();
        let c = area.center();
        let top = c.y - 172.0;
        firestore_empty_illustration(ui, Rect::from_min_size(pos2(c.x - 160.0, top), vec2(320.0, 200.0)));
        let font = |size: f32, bold: bool| FontId::new(size, FontFamily::Name(if bold { "storyboard-bold" } else { "storyboard" }.into()));
        ui.painter().text(pos2(c.x, top + 229.0), Align2::CENTER_CENTER, t!("build-data-no-collections"), font(15.0, true), color(ui, Role::Text));
        ui.painter().text(pos2(c.x, top + 255.0), Align2::CENTER_CENTER, t!("build-data-no-collections-help"), font(13.0, false), color(ui, Role::TextMuted));
        ui.painter().text(pos2(c.x, top + 275.0), Align2::CENTER_CENTER, t!("build-data-no-collections-help-end"), font(13.0, false), color(ui, Role::TextMuted));
        let button = Rect::from_center_size(pos2(c.x, top + 315.0), vec2(158.0, 32.0));
        let create = ui.put(button, egui::Button::new(RichText::new(t!("build-data-create-collection-plus")).color(color(ui, Role::AccentText))).fill(color(ui, Role::Accent)).corner_radius(8)).clicked();
        if create {
            ui.ctx().data_mut(|d| {
                d.insert_temp(egui::Id::new(CREATE_COLLECTION), (String::new(), false, String::new()));
                d.remove::<String>(egui::Id::new(CREATE_COLLECTION_ERROR));
            });
        }
        return;
    }
    let names = editor
        .project
        .data_types
        .iter()
        .map(|d| d.name.clone())
        .collect::<Vec<_>>();
    let i = schema
        .collection_sel
        .min(editor.project.collections.len() - 1);
    let collection = &mut editor.project.setup().collections[i];
    let mut remove = false;
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut collection.name).desired_width(240.0));
        if ui.small_button(t!("build-data-delete-collection")).clicked() {
            remove = true;
        }
    });
    ui.label(
        RichText::new(t!("build-data-schema-saved-note"))
            .color(color(ui, Role::TextMuted))
            .size(12.0),
    );
    ui.add_space(12.0);
    let mut delete_field = None;
    egui::ScrollArea::vertical()
        .id_salt("collection_fields")
        .show(ui, |ui| {
            for (j, field) in collection.fields.iter_mut().enumerate() {
                ui.push_id(j, |ui| {
                    if crate::editor::left::var_row(ui, field, false, false, &names) {
                        delete_field = Some(j);
                    }
                });
                ui.separator();
            }
            if ui.button(t!("build-data-add-field")).clicked() {
                collection.fields.push(Variable::new(
                    &format!("field{}", collection.fields.len() + 1),
                    VarType::String,
                    "",
                ));
            }
        });
    if let Some(j) = delete_field {
        collection.fields.remove(j);
    }
    if remove {
        editor.project.setup().collections.remove(i);
        schema.collection_sel = 0;
    }
}
