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
    let firebase_on = firebase > 0 || crate::setting::integration::admin::enabled(&app.project, crate::setting::integration::admin::Kind::Firebase);
    if firebase_on {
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
    }
    let edge = crate::action::online::EDGE;
    let supabase = app.project.custom_code.iter().filter(|f| f.category == edge).count();
    let supabase_on = supabase > 0 || crate::action::online::supabase(&app.project);
    if supabase_on {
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

const EDIT_COLLECTION: &str = "edit_collection_index";

pub fn open_create_collection(ctx: &egui::Context) {
    ctx.data_mut(|d| {
        d.insert_temp(egui::Id::new(CREATE_COLLECTION), (String::new(), false, String::new()));
        d.remove::<String>(egui::Id::new(CREATE_COLLECTION_ERROR));
        d.remove::<usize>(egui::Id::new(EDIT_COLLECTION));
    });
}

fn open_edit_collection(ctx: &egui::Context, project: &Project, i: usize) {
    let Some(c) = project.collections.get(i) else { return };
    let sub = crate::core::project_setting::collection::subcollection(&c.name).on(project);
    let description = crate::core::project_setting::collection::description(&c.name).get(project);
    ctx.data_mut(|d| {
        d.insert_temp(egui::Id::new(CREATE_COLLECTION), (c.name.clone(), sub, description));
        d.remove::<String>(egui::Id::new(CREATE_COLLECTION_ERROR));
        d.insert_temp(egui::Id::new(EDIT_COLLECTION), i);
    });
}

fn collection_row(ui: &mut Ui, on: bool, name: &str) -> egui::Response {
    use fullapp_ui::control::{self as kit, icon};
    let (r, response) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
    if on { ui.painter().rect_filled(r, 6, color(ui, Role::BuildLeftRowSelected)); } else if response.hovered() { ui.painter().rect_filled(r, 6, color(ui, Role::BuildLeftRowHovered)); }
    let ink = color(ui, if on { Role::BuildLeftRowSelectedText } else { Role::BuildLeftRowText });
    kit::glyph(ui, pos2(r.left() + 24.0, r.center().y), icon::DATABASE, 13.0, ink);
    kit::text_at(ui, r.left() + 38.0, r.center().y, name, if on { kit::semibold(kit::BODY) } else { kit::regular(kit::BODY) }, ink);
    response
}

fn settings_open(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(egui::Id::new(FIRESTORE_SETTINGS)).unwrap_or(false))
}

pub fn collections_list(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    use fullapp_ui::control::{self as kit, icon};
    let top = ui.cursor().top();
    let (left, right) = (ui.max_rect().left(), ui.max_rect().right());
    ui.allocate_exact_size(vec2(right - left, 88.0), Sense::hover());
    crate::setting::app_setting::backend::logo(ui, "Firestore", Rect::from_min_size(pos2(left - 2.0, top + 7.0), vec2(22.0, 22.0)));
    kit::text_at(ui, left + 27.0, top + 18.5, "Firestore", kit::semibold(14.0), color(ui, Role::BuildLeftRowSelectedText));
    let plus = Rect::from_min_size(pos2(right - 32.0, top + 2.0), vec2(32.0, 32.0));
    let add = ui.interact(plus, egui::Id::new("firestore-add-collection"), Sense::click());
    ui.painter().rect(plus, 6, if add.hovered() { color(ui, Role::BuildLeftRowHovered) } else { Color32::TRANSPARENT }, Stroke::new(1.0, color(ui, Role::BuildLeftSearchEdge)), egui::StrokeKind::Inside);
    kit::glyph(ui, plus.center(), icon::PLUS, 17.0, color(ui, Role::BuildLeftPlusGlyph));
    fullapp_ui::control::hover_tip_at(ui, &add, pos2(add.rect.center().x, add.rect.bottom() + 11.0), Align2::CENTER_TOP, &[(&t!("build-data-add-new-collection"), color(ui, Role::FormText))], 365.0);
    if add.clicked() { open_create_collection(ui.ctx()); }
    let open = settings_open(ui.ctx());
    let gear_rect = Rect::from_center_size(pos2(right - 56.0, top + 19.0), vec2(30.0, 30.0));
    let gear = ui.interact(gear_rect, egui::Id::new("firestore-settings-gear"), Sense::click());
    if open || gear.hovered() { ui.painter().rect_filled(gear_rect, 6, color(ui, if open { Role::BuildLeftRowSelected } else { Role::BuildLeftRowHovered })); }
    kit::glyph(ui, gear_rect.center(), icon::SETTINGS, 15.0, color(ui, Role::BuildLeftRowText));
    fullapp_ui::control::hover_tip_at(ui, &gear, pos2(gear.rect.center().x, gear.rect.bottom() + 11.0), Align2::CENTER_TOP, &[(&t!("build-data-firestore-settings"), color(ui, Role::FormText))], 365.0);
    if gear.clicked() { ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(FIRESTORE_SETTINGS), true)); }
    ui.painter().hline((left - 12.0)..=(right + 12.0), top + 46.5, Stroke::new(1.0, color(ui, Role::BuildLeftScopeWell)));
    let search = Rect::from_min_max(pos2(left, top + 55.0), pos2(right, top + 88.0));
    let search_id = egui::Id::new("firestore-search-collections");
    let focused = ui.memory(|m| m.has_focus(search_id));
    ui.painter().rect_stroke(search, 6, Stroke::new(1.0, color(ui, if focused { Role::BuildLeftSearchFocus } else { Role::BuildLeftSearchEdge })), egui::StrokeKind::Inside);
    kit::glyph(ui, pos2(left + 15.5, search.center().y), icon::SEARCH, 15.5, color(ui, Role::BuildLeftRowText));
    let field = Rect::from_min_max(pos2(left + 31.0, search.top() + 1.0), pos2(right - 8.0, search.bottom() - 1.0));
    kit::line_edit(ui, field, search_id, &mut schema.collection_query, Some(&t!("build-data-search-collections")), (0, 0), false);
    create_collection_dialog(schema, editor, ui.ctx());
    ui.add_space(12.0);
    let selected = schema.collection_sel.min(editor.project.collections.len().saturating_sub(1));
    let query = schema.collection_query.to_lowercase();
    let mut chosen = None;
    let mut menu = None;
    for (i, collection) in editor.project.collections.iter().enumerate().filter(|(_, c)| c.name.to_lowercase().contains(&query)) {
        let row = collection_row(ui, !open && selected == i, &collection.name);
        if row.clicked() { chosen = Some(i); }
        row.context_menu(|ui| {
            let [text, red] = fullapp_theme::colors(ui, [Role::Text, Role::BuildEditorRed]);
            if crate::editor::canvas::workspace::menu_item(ui, '\u{e21a}', &t!("build-data-edit-collection"), text).clicked() { menu = Some((i, false)); ui.close(); }
            if crate::editor::canvas::workspace::menu_item(ui, '\u{e1b9}', &t!("build-data-delete-collection"), red).clicked() { menu = Some((i, true)); ui.close(); }
        });
        ui.add_space(2.0);
    }
    if let Some(i) = chosen {
        schema.collection_sel = i;
        ui.ctx().data_mut(|d| d.remove::<bool>(egui::Id::new(FIRESTORE_SETTINGS)));
    }
    match menu {
        Some((i, false)) => open_edit_collection(ui.ctx(), &editor.project, i),
        Some((i, true)) => { editor.project.setup().collections.remove(i); schema.collection_sel = 0; }
        None => {}
    }
}

pub fn create_collection_dialog(schema: &mut SchemaUi, editor: &mut Editor, ctx: &egui::Context) {
    use fullapp_ui::control::{self as kit, icon};
    let key = egui::Id::new(CREATE_COLLECTION);
    let Some((mut name, mut sub, mut description)) = ctx.data(|d| d.get_temp::<(String, bool, String)>(key)) else { return };
    let error_id = egui::Id::new(CREATE_COLLECTION_ERROR);
    let current_error = ctx.data(|d| d.get_temp::<String>(error_id));
    let editing = ctx.data(|d| d.get_temp::<usize>(egui::Id::new(EDIT_COLLECTION))).filter(|i| *i < editor.project.collections.len());
    let mut new_error = None;
    let mut done = None;
    let shift = if current_error.is_some() { 18.0 } else { 0.0 };
    let frame = egui::Frame::new().fill(color(ctx, Role::SurfacePanel)).stroke(Stroke::new(1.0, color(ctx, Role::Line))).corner_radius(12).inner_margin(egui::Margin::same(24));
    egui::Modal::new(egui::Id::new("create_collection_modal")).frame(frame).show(ctx, |ui| {
        let (area, _) = ui.allocate_exact_size(vec2(430.0, 357.0 + shift), Sense::hover());
        let (x, y, right) = (area.left(), area.top(), area.right());
        let (ink, muted, label_ink) = (color(ui, Role::FormText), color(ui, Role::FormTextMuted), color(ui, Role::BuildLeftRowText));
        kit::text_at(ui, x, y + 11.0, &if editing.is_some() { t!("build-data-edit-collection") } else { t!("build-data-create-collection") }, kit::semibold(14.0), ink);
        let banner = Rect::from_min_max(pos2(x, y + 32.0), pos2(right, y + 93.0));
        ui.painter().rect(banner, 6, fullapp_theme::Paint::Faded(Role::Accent, 0.06).on(ui), Stroke::new(1.0, fullapp_theme::Paint::Faded(Role::Accent, 0.22).on(ui)), egui::StrokeKind::Inside);
        kit::glyph(ui, pos2(x + 21.0, y + 53.0), icon::INFO, 14.0, color(ui, Role::Accent));
        kit::paragraph(ui, pos2(x + 39.0, y + 43.5), &t!("build-data-collection-name-note"), kit::regular(kit::BODY), ink, right - x - 56.0, 19.0);
        kit::text_at(ui, x, y + 118.0, &t!("build-data-collection-name"), kit::regular(kit::BODY), label_ink);
        let field = Rect::from_min_max(pos2(x, y + 132.0), pos2(right, y + 164.0));
        let field_id = egui::Id::new("create-collection-name");
        let focused = ui.memory(|m| m.has_focus(field_id));
        kit::field_frame(ui, field, focused, current_error.is_some());
        let response = kit::line_edit(ui, field, field_id, &mut name, Some("collection_name"), (10, 10), false);
        if ui.memory(|m| m.focused().is_none()) { response.request_focus(); }
        if let Some(error) = &current_error { kit::text_at(ui, x, y + 176.0, error, kit::regular(12.0), color(ui, Role::BuildEditorRed)); }
        let y = y + shift;
        kit::text_at(ui, x, y + 192.0, &t!("build-data-is-subcollection"), kit::regular(kit::BODY), label_ink);
        if let Some(on) = kit::switch_at(ui, right - 30.0, y + 192.0, egui::Id::new("create-collection-sub"), sub) { sub = on; }
        let label = kit::text_at(ui, x, y + 234.0, &t!("build-data-description-optional"), kit::regular(kit::BODY), label_ink);
        let info = kit::glyph(ui, pos2(label.right() + 11.0, y + 234.0), icon::INFO, 13.0, muted);
        kit::tip(ui, egui::Id::new("create-collection-description-tip"), info, &t!("build-data-collection-description-help"));
        let area_rect = Rect::from_min_max(pos2(x, y + 249.0), pos2(right, y + 313.0));
        let area_id = egui::Id::new("create-collection-description");
        kit::field_frame(ui, area_rect, ui.memory(|m| m.has_focus(area_id)), false);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area_rect));
        child.add_sized(area_rect.size(), egui::TextEdit::multiline(&mut description).id(area_id).frame(false)
            .margin(egui::Margin { left: 10, right: 10, top: 8, bottom: 8 }).font(kit::regular(kit::BODY)).text_color(ink)
            .hint_text(RichText::new(t!("build-data-description-optional")).font(kit::regular(kit::BODY)).color(muted)));
        let create = Rect::from_min_max(pos2(right - 81.0, y + 325.0), pos2(right, y + 357.0));
        let cancel = Rect::from_min_max(pos2(create.left() - 91.0, y + 325.0), pos2(create.left() - 8.0, y + 357.0));
        let cancel_response = ui.interact(cancel, egui::Id::new("create-collection-cancel"), Sense::click());
        kit::outlined(ui, cancel, cancel_response.hovered(), color(ui, Role::FormFieldEdge));
        ui.painter().text(cancel.center(), Align2::CENTER_CENTER, t!("cancel"), kit::semibold(kit::BODY), ink);
        if cancel_response.clicked() { done = Some(false); }
        let label = if editing.is_some() { t!("build-data-save-button") } else { t!("build-data-create-button") };
        if kit::primary(ui, create, None, &label, true, "create-collection-create").clicked() {
            if name.trim().is_empty() { new_error = Some(t!("build-data-enter-collection-name")); }
            else if editor.project.collections.iter().enumerate().any(|(i, c)| c.name == name.trim() && Some(i) != editing) { new_error = Some(t!("build-data-collection-exists")); }
            else { done = Some(true); }
        }
    });
    if let Some(error) = new_error { ctx.data_mut(|d| d.insert_temp(error_id, error)); }
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { done = Some(false); }
    match done {
        Some(true) => {
            use crate::core::project_setting::collection;
            let name = name.trim().to_string();
            let p = editor.project.setup();
            if let Some(i) = editing {
                let old = p.collections[i].name.clone();
                collection::subcollection(&old).clear(p);
                collection::description(&old).clear(p);
                p.collections[i].name = name.clone();
                schema.collection_sel = i;
            } else {
                p.collections.push(DataType { name: name.clone(), fields: vec![], folder: String::new() });
                schema.collection_sel = p.collections.len() - 1;
            }
            if sub { collection::subcollection(&name).set(p, true); }
            if !description.trim().is_empty() { collection::description(&name).set(p, description.trim().to_string()); }
            ctx.data_mut(|d| { d.remove::<(String, bool, String)>(key); d.remove::<bool>(egui::Id::new(FIRESTORE_SETTINGS)); d.remove::<String>(error_id); d.remove::<usize>(egui::Id::new(EDIT_COLLECTION)); });
        }
        Some(false) => ctx.data_mut(|d| { d.remove::<(String, bool, String)>(key); d.remove::<String>(error_id); d.remove::<usize>(egui::Id::new(EDIT_COLLECTION)); }),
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
    use fullapp_ui::control as kit;
    let top = ui.cursor().top();
    let x = ui.max_rect().left() + 8.0;
    ui.allocate_exact_size(vec2(ui.available_width(), 400.0), Sense::hover());
    let (ink, muted) = (color(ui, Role::FormText), color(ui, Role::FormTextMuted));
    kit::text_at(ui, x, top + 23.0, &t!("build-data-firestore-settings"), kit::semibold(15.0), ink);
    kit::text_at(ui, x, top + 43.0, &t!("build-data-firestore-steps"), kit::regular(kit::BODY), muted);
    let circle = |ui: &Ui, cy: f32, accent: bool| {
        let c = pos2(x + 15.5, cy);
        ui.painter().circle_stroke(c, 15.0, Stroke::new(if accent { 1.5 } else { 1.0 }, color(ui, if accent { Role::Accent } else { Role::FormFieldEdge })));
        c
    };
    let first = circle(ui, top + 93.0, true);
    firebase_flame(ui, first, 15.0);
    let second = circle(ui, top + 226.0, false);
    kit::glyph(ui, second, '\u{e19f}', 13.0, muted);
    ui.painter().vline(first.x, (first.y + 20.0)..=(second.y - 20.0), Stroke::new(1.0, color(ui, Role::Line).gamma_multiply(0.4)));
    let tx = x + 48.0;
    let steps = [
        (top + 90.0, t!("build-data-connect-firebase"), t!("build-data-connect-firebase-help"), t!("build-data-open-firebase-settings"), "Firebase", true),
        (top + 223.0, t!("build-data-turn-on-auth"), t!("build-data-turn-on-auth-help"), t!("build-data-open-auth-settings"), "Authentication", false),
    ];
    for (cy, title, body, button, section, accent) in steps {
        kit::text_at(ui, tx, cy, &title, kit::semibold(kit::BODY), ink);
        kit::paragraph(ui, pos2(tx, cy + 14.5), &body, kit::regular(kit::BODY), muted, 432.0, 19.0);
        let width = ui.painter().layout_no_wrap(button.clone(), kit::regular(kit::BODY), ink).size().x + 32.0;
        let rect = Rect::from_min_size(pos2(tx, cy + 63.0), vec2(width.round(), 33.0));
        let response = ui.interact(rect, egui::Id::new(("firestore-settings-step", section)), Sense::click());
        if accent {
            ui.painter().rect_filled(rect, 6, color(ui, if response.hovered() { Role::AccentHover } else { Role::Accent }));
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, &button, kit::regular(kit::BODY), color(ui, Role::AccentText));
        } else {
            kit::outlined(ui, rect, response.hovered(), color(ui, Role::FormFieldEdge));
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, &button, kit::regular(kit::BODY), ink);
        }
        if response.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if response.clicked() && crate::setting::go_to(schema, section) { editor.left = LeftTab::Settings; }
    }
}

fn firestore_empty_illustration(ui: &Ui, b: Rect) {
    let p = ui.painter().with_clip_rect(b.expand(24.0));
    let pt = |xx: f32, yy: f32| pos2(b.left() + xx, b.top() + yy);
    let blob = vec![pt(60.0, 190.0), pt(55.0, 150.0), pt(70.0, 110.0), pt(95.0, 95.0), pt(150.0, 90.0), pt(230.0, 82.0), pt(255.0, 95.0),
        pt(266.0, 140.0), pt(260.0, 180.0), pt(235.0, 198.0), pt(150.0, 200.0), pt(90.0, 200.0)];
    p.add(egui::Shape::convex_polygon(blob, color(ui, Role::BuildDataArtBlob), Stroke::NONE));
    let sheet = Rect::from_min_max(pt(92.0, 17.0), pt(229.0, 155.0));
    let (warm, pale) = (color(ui, Role::BuildDataArtSheet), color(ui, Role::BuildDataArtSheet).lerp_to_gamma(Color32::WHITE, 0.55));
    let mut mesh = egui::Mesh::default();
    for (corner, tint) in [(sheet.left_top(), warm.lerp_to_gamma(pale, 0.5)), (sheet.right_top(), warm), (sheet.right_bottom(), warm.lerp_to_gamma(pale, 0.5)), (sheet.left_bottom(), pale)] {
        mesh.colored_vertex(corner, tint);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.rect_filled(sheet.expand(0.5), 6, warm);
    p.add(egui::Shape::mesh(mesh));
    let (dark, light) = (color(ui, Role::BuildDataArtSheetText), color(ui, Role::BuildDataArtSheetText).lerp_to_gamma(pale, 0.45));
    for (x, y, w, faint) in [(107.0, 24.0, 27.3, false), (107.0, 29.3, 16.7, false), (130.3, 29.3, 50.7, true), (186.3, 29.3, 29.3, false), (116.0, 35.0, 22.0, false), (122.7, 40.0, 27.3, false), (151.0, 40.0, 22.7, true), (122.7, 45.3, 20.7, false), (145.7, 45.3, 42.7, false), (192.3, 45.3, 9.3, false), (203.7, 45.3, 20.7, false), (122.7, 50.7, 46.7, true), (116.0, 55.7, 14.0, true), (116.0, 60.7, 14.0, false), (122.7, 65.7, 30.7, true), (156.0, 65.7, 6.0, false), (131.0, 71.0, 27.3, false), (162.7, 71.0, 26.7, true), (193.0, 71.0, 26.7, false), (139.7, 75.7, 27.3, false), (171.7, 75.7, 26.7, true), (139.7, 80.7, 19.3, false), (162.7, 80.7, 19.3, false), (185.0, 80.7, 19.3, false), (131.0, 85.7, 27.3, true), (124.0, 91.0, 14.7, false), (124.0, 96.0, 14.7, true), (142.0, 96.0, 14.7, false), (163.0, 96.0, 18.7, false), (131.0, 101.3, 13.3, false), (124.0, 106.3, 14.7, false), (124.0, 111.7, 14.7, false), (142.0, 111.7, 14.7, true), (116.0, 117.0, 14.7, false), (135.0, 117.0, 47.3, false), (122.7, 122.3, 30.7, false), (131.0, 127.0, 16.7, false), (151.0, 127.0, 16.7, false), (139.0, 132.0, 16.0, false), (158.3, 132.0, 16.7, false), (139.0, 137.3, 22.0, false), (165.0, 137.3, 6.0, false), (173.0, 137.3, 36.7, false), (131.0, 142.3, 16.0, false), (124.0, 147.3, 10.7, false)] {
        p.rect_filled(Rect::from_min_size(pt(x, y - 1.2), vec2(w, 2.4)), 1.0, if faint { light } else { dark });
    }
    let ladder = color(ui, Role::BuildDataArtLadder);
    let on_sheet = color(ui, Role::BuildDataArtSheetLine);
    let segment = |a: egui::Pos2, c: egui::Pos2, width: f32| {
        let steps = 24;
        for i in 0..steps {
            let (t0, t1) = (i as f32 / steps as f32, (i + 1) as f32 / steps as f32);
            let (s, e) = (a.lerp(c, t0), a.lerp(c, t1));
            let tint = if sheet.contains(s.lerp(e, 0.5)) { on_sheet } else { ladder };
            p.line_segment([s, e], Stroke::new(width, tint));
        }
    };
    let (left_foot, left_top, right_foot, right_top) = (pt(71.7, 176.7), pt(95.0, 55.0), pt(84.3, 176.7), pt(108.3, 55.0));
    segment(left_foot, left_top, 1.4);
    segment(right_foot, right_top, 1.4);
    for i in 0..12 {
        let t = 0.06 + i as f32 * 0.083;
        segment(left_foot.lerp(left_top, t), right_foot.lerp(right_top, t), 1.2);
    }
    p.line_segment([pt(86.0, 83.0), pt(77.5, 112.0)], Stroke::new(3.2, color(ui, Role::BuildDataArtLegs)));
    p.line_segment([pt(90.0, 83.0), pt(90.5, 113.0)], Stroke::new(3.2, color(ui, Role::BuildDataArtLegs)));
    p.add(egui::Shape::convex_polygon(vec![pt(82.0, 62.0), pt(95.0, 60.0), pt(99.0, 70.0), pt(93.0, 84.0), pt(84.0, 84.0), pt(80.0, 72.0)],
        color(ui, Role::BuildDataArtBody), Stroke::NONE));
    p.line_segment([pt(95.0, 63.0), pt(103.0, 56.0)], Stroke::new(3.0, color(ui, Role::BuildDataArtBody)));
    p.circle_filled(pt(104.0, 55.0), 1.8, color(ui, Role::BuildDataArtSkin));
    p.circle_filled(pt(91.5, 58.0), 3.6, color(ui, Role::BuildDataArtLegs));
    let cable = vec![pt(196.7, 172.0), pt(220.0, 170.0), pt(241.7, 165.0), pt(246.0, 152.0), pt(238.0, 146.5), pt(229.0, 146.5)];
    p.add(egui::Shape::line(cable, Stroke::new(2.2, ladder)));
    p.add(egui::Shape::convex_polygon(vec![pt(163.3, 183.0), pt(178.0, 170.0), pt(198.0, 170.0), pt(191.7, 183.0)], ladder, Stroke::NONE));
    p.add(egui::Shape::convex_polygon(vec![pt(178.3, 171.7), pt(181.0, 156.7), pt(196.7, 156.7), pt(194.0, 171.7)], ladder, Stroke::NONE));
    p.add(egui::Shape::convex_polygon(vec![pt(180.0, 170.2), pt(182.3, 158.2), pt(195.0, 158.2), pt(192.6, 170.2)], pale, Stroke::NONE));
}

pub fn collection_editor(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    if settings_open(ui.ctx()) {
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
        let create = fullapp_ui::control::accent_button(ui, button, fullapp_ui::control::icon::PLUS, &t!("build-data-create-collection"), egui::Id::new("firestore-empty-create"), true, fullapp_ui::control::regular(fullapp_ui::control::BODY));
        if create.clicked() { open_create_collection(ui.ctx()); }
        return;
    }
    let names = crate::editor::data::values::type_names(&editor.project);
    let i = schema.collection_sel.min(editor.project.collections.len() - 1);
    let mut action = None;
    let name = editor.project.collections[i].name.clone();
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(&name).size(24.0).family(FontFamily::Name("storyboard-bold".into())));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let menu = ui.add(egui::Button::new(RichText::new("\u{e404}").family(FontFamily::Name("material".into())).size(18.0).color(color(ui, Role::TextMuted))).frame(false));
            egui::Popup::menu(&menu).show(|ui| {
                let [text, red] = fullapp_theme::colors(ui, [Role::Text, Role::BuildEditorRed]);
                if crate::editor::canvas::workspace::menu_item(ui, '\u{e21a}', &t!("build-data-edit-collection"), text).clicked() { action = Some(false); ui.close(); }
                if crate::editor::canvas::workspace::menu_item(ui, '\u{e1b9}', &t!("build-data-delete-collection"), red).clicked() { action = Some(true); ui.close(); }
            });
        });
    });
    let collection = &mut editor.project.setup().collections[i];
    crate::editor::data::values::field_table(ui, &mut collection.fields, false, true, &names, &[], "");
    ui.add_space(12.0);
    if ui.button(t!("build-canvas-add-field")).clicked() {
        let name = (1..).map(|n| format!("field{n}")).find(|name| !collection.fields.iter().any(|f| &f.name == name)).unwrap();
        collection.fields.push(Variable::new(&name, VarType::String, ""));
    }
    match action {
        Some(false) => open_edit_collection(ui.ctx(), &editor.project, i),
        Some(true) => { editor.project.setup().collections.remove(i); schema.collection_sel = 0; }
        None => {}
    }
}
