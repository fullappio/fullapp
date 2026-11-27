//! Local schema and source editors corresponding to report captures 201, 208 and 360–361.
pub use fullapp_build_core::editor::data::sources::*;
use crate::studio::*;
use crate::core::model::*;
use egui::{pos2, vec2, Align2, Color32, FontFamily, FontId, Rect, RichText, Sense, Stroke, Ui};
use crate::run::dart_preview::DartPreview;
use crate::editor::Editor;
use crate::run::localrun::LocalRun;
use crate::editor::data::schema::SchemaUi;

pub use crate::core::model::sources::{CloudSettings, SourceFile};

pub fn list(app: &mut FlowApp, ui: &mut Ui) {
    let cloud = app.editor.left == LeftTab::CloudFunctions;
    let add = if cloud { crate::editor::canvas::workspace::nav_header_docs_tip(ui, "Cloud Functions", "https://docs.flutterflow.io/", "Read the documentation on custom code", "Create a new resource defined in custom code") } else { crate::editor::canvas::workspace::nav_header(ui, "Custom Code") };
    egui::Popup::menu(&add).show(|ui| {
        let categories: &[&str] = if cloud {
            &["Cloud Functions"]
        } else {
            &["Actions", "Functions", "Widgets"]
        };
        for category in categories {
            if ui.button(if cloud { "Firebase Cloud Function" } else { crate::editor::code::custom::label(category) }).clicked() {
                let file = crate::editor::code::custom::new_file(&app.editor.project, category);
                app.editor.project.scope().custom_code.push(file);
                app.schema.code_sel = app.editor.project.custom_code.len() - 1;
                app.schema.cloud_package_open = false;
                ui.close();
            }
        }
        if cloud {
            // Supabase Edge Function is listed after it (panels/11-cloudfunctions/01-plus); it needs Supabase.
            let supabase = crate::action::online::supabase(&app.editor.project);
            if ui.add_enabled(supabase, egui::Button::new("Supabase Edge Function")).on_disabled_hover_text("Supabase Edge Functions run on a Supabase project: enable Supabase in Settings -> Supabase.").clicked() {
                let file = crate::editor::code::custom::new_file(&app.editor.project, crate::action::online::EDGE);
                app.editor.project.scope().custom_code.push(file);
                app.schema.code_sel = app.editor.project.custom_code.len() - 1;
                app.schema.cloud_package_open = false;
                ui.close();
            }
        }
    });
    crate::editor::left::search_box(ui, &mut app.schema.code_search, if cloud { "Search cloud functions..." } else { "Search custom code..." });
    // The original's first category sits 25 under the search field (its text at 152 after the search's 122).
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

/// The Cloud Functions list (panels/11-cloudfunctions): the original's rows are 31 high, the Firebase and Supabase
/// marks before their bold titles, `package.json` under Firebase and the function files under their category.
fn cloud_list(app: &mut FlowApp, ui: &mut Ui, query: &str) {
    // The original's rows touch: 31 high, 30 for package.json (panels/11-cloudfunctions/00-page).
    ui.spacing_mut().item_spacing.y = 0.0;
    let firebase = app.project.custom_code.iter().filter(|f| f.category == "Cloud Functions").count();
    cloud_category(app, ui, "cloud_firebase_open", "Firebase Cloud Functions", firebase, CloudMark::Firebase, |app, ui| {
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
    cloud_category(app, ui, "cloud_supabase_open", "Supabase Edge Functions", supabase, CloudMark::Supabase, |app, ui| {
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
    if response.hovered() { ui.painter().rect_filled(rect, 5, Color32::from_rgb(0x23, 0x28, 0x2E)); }
    // The chevron of a collapsed list, the original's small filled triangle.
    let (cx, cy) = (c.x + 11.0, c.y);
    let triangle = if open { vec![pos2(cx - 4.0, cy - 2.0), pos2(cx + 4.0, cy - 2.0), pos2(cx, cy + 3.0)] }
        else { vec![pos2(cx - 2.0, cy - 4.0), pos2(cx - 2.0, cy + 4.0), pos2(cx + 3.0, cy)] };
    ui.painter().add(egui::Shape::convex_polygon(triangle, MUTED, Stroke::NONE));
    match mark {
        CloudMark::Firebase => firebase_flame(ui, pos2(c.x + 23.0, cy), 13.0),
        CloudMark::Supabase => { ui.painter().text(pos2(c.x + 23.0, cy), Align2::CENTER_CENTER, '\u{eedd}', FontId::new(17.0, FontFamily::Name("material".into())), Color32::from_rgb(0x3E, 0xCF, 0x8E)); }
    }
    let mut job = egui::text::LayoutJob::default();
    let font = FontId::new(13.0, FontFamily::Name("storyboard-bold".into()));
    job.append(title, 0.0, egui::TextFormat::simple(font, crate::studio::TEXT));
    job.append(&format!(" {count}"), 0.0, egui::TextFormat::simple(FontId::new(13.0, FontFamily::Name("storyboard".into())), crate::studio::TEXT));
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(pos2(c.x + 39.0, cy - galley.size().y / 2.0), galley, crate::studio::TEXT);
    if response.clicked() {
        ui.ctx().data_mut(|d| d.insert_temp(open_id, !open));
    }
    if open { body(app, ui); }
    ui.add_space(2.0);
}

/// One full-width row of the Cloud Functions list; true when clicked. The original lights the whole row.
fn cloud_row(ui: &mut Ui, label: &str, indent: f32, selected: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
    if selected || response.hovered() {
        ui.painter().rect_filled(rect, 5, Color32::from_rgb(0x23, 0x28, 0x2E));
    }
    ui.painter().text(rect.left_center() + vec2(indent, 0.0), Align2::LEFT_CENTER, label,
        FontId::new(13.0, FontFamily::Name("storyboard".into())), crate::studio::TEXT);
    response.clicked()
}

/// A small isometric package, the mark left of Save in `package.json`'s editor.
fn package_mark(p: &egui::Painter, c: egui::Pos2, s: f32) {
    let pt = |x: f32, y: f32| pos2(c.x + x * s, c.y + y * s);
    let outline = vec![pt(0.0, -0.5), pt(0.5, -0.22), pt(0.5, 0.24), pt(0.0, 0.5), pt(-0.5, 0.24), pt(-0.5, -0.22)];
    p.add(egui::Shape::closed_line(outline, Stroke::new(1.5, MUTED)));
    p.line_segment([pt(0.0, -0.5), pt(0.0, 0.0)], Stroke::new(1.5, MUTED));
    p.line_segment([pt(-0.5, -0.22), pt(0.0, 0.0)], Stroke::new(1.5, MUTED));
    p.line_segment([pt(0.5, -0.22), pt(0.0, 0.0)], Stroke::new(1.5, MUTED));
}

/// `package.json`'s editor (panels/11-cloudfunctions/04-click-package): the File Name field, the package mark, Save,
/// the code area's line number and its two tools, as the original draws them.
fn cloud_package_editor(editor: &mut Editor, ui: &mut Ui) {
    let area = ui.available_rect_before_wrap();
    let p = ui.painter().clone();
    let label_font = FontId::new(11.5, FontFamily::Name("storyboard".into()));
    let text_font = FontId::new(13.0, FontFamily::Name("storyboard".into()));
    p.text(pos2(area.left(), area.top() + 16.0), Align2::LEFT_CENTER, "File Name", label_font, MUTED);
    let field = Rect::from_min_size(pos2(area.left() + 6.0, area.top() + 28.0), vec2(290.0, 32.0));
    p.rect(field, 6, Color32::TRANSPARENT, Stroke::new(1.0, crate::studio::BORDER), egui::StrokeKind::Inside);
    p.text(pos2(field.left() + 12.0, field.center().y), Align2::LEFT_CENTER, "package.json", text_font.clone(), crate::studio::TEXT);
    // The package mark and Save, at the card's right edge.
    package_mark(&p, pos2(area.right() - 90.0, area.top() + 36.0), 16.0);
    let save = Rect::from_min_size(pos2(area.right() - 64.0, area.top() + 17.0), vec2(60.0, 30.0));
    if ui.put(save, egui::Button::new(RichText::new("Save").color(Color32::WHITE)).fill(ACCENT).corner_radius(6)).clicked() { editor.save(); }
    // The code area: its top rule, the gutter's numbers, the two tools at its top right.
    let rule = area.top() + 67.0;
    p.line_segment([pos2(area.left(), rule), pos2(area.right(), rule)], Stroke::new(1.0, crate::studio::BORDER));
    let tools = Rect::from_min_size(pos2(area.right() - 68.0, rule + 8.0), vec2(58.0, 30.0));
    p.rect(tools, 8, Color32::TRANSPARENT, Stroke::new(1.0, crate::studio::BORDER), egui::StrokeKind::Inside);
    let clear = pos2(tools.left() + 15.0, tools.center().y);
    p.line_segment([pos2(clear.x - 5.0, clear.y - 4.0), pos2(clear.x + 5.0, clear.y - 4.0)], Stroke::new(1.5, MUTED));
    p.line_segment([pos2(clear.x, clear.y - 4.0), pos2(clear.x, clear.y + 5.0)], Stroke::new(1.5, MUTED));
    p.line_segment([pos2(clear.x - 7.0, clear.y + 6.0), pos2(clear.x + 7.0, clear.y - 6.0)], Stroke::new(1.5, MUTED));
    p.text(pos2(tools.left() + 42.0, tools.center().y), Align2::CENTER_CENTER, crate::render::nav_icons::glyph("vertical_split"), crate::render::nav_icons::font(16.0), MUTED);
    let mut package = cloud_package(&editor.project);
    let code = Rect::from_min_max(pos2(area.left() + 44.0, rule + 8.0), pos2(area.right() - 10.0, area.bottom() - 6.0));
    let response = ui.put(code, egui::TextEdit::multiline(&mut package).code_editor().frame(false).desired_width(code.width()));
    if response.changed() { crate::core::project_setting::cloud::PACKAGE_JSON.set(editor.project.scope(), package.clone()); }
    let lines = package.lines().count().max(1) as f32;
    for i in 0..lines as usize {
        p.text(pos2(area.left() + 14.0, rule + 20.0 + i as f32 * 15.0), Align2::LEFT_CENTER, (i + 1).to_string(),
            FontId::monospace(12.0), MUTED);
    }
    if !package.trim().is_empty() {
        if let Some(error) = cloud_package_error(&editor.project) {
            p.text(pos2(area.left() + 6.0, area.bottom() - 8.0), Align2::LEFT_BOTTOM, error, text_font, RED);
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
            ui.label(RichText::new(if cloud { "No Cloud Functions" } else { "No Custom Code" }).strong().size(15.0));
            ui.label(RichText::new(if cloud { "Create your first cloud function in order to add any additional" } else { "Create your first custom function, action or widget." }).color(MUTED));
            if cloud { ui.label(RichText::new("functionality your app needs!").color(MUTED)); }
        });
        return;
    }
    if !visible.contains(&schema.code_sel) {
        schema.code_sel = visible[0];
    }
    let i = schema.code_sel;
    if schema.code_return.is_some() && ui.button("← Back to Action Flow Editor").clicked() {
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
    ui.label(RichText::new(if edge { "Edge Function" } else if cloud { "Cloud Function" } else { crate::editor::code::custom::label(&file.category) }).strong().size(15.0));
    let response = ui.add(egui::TextEdit::singleline(&mut draft)
        .id(egui::Id::new(("source_name_input", i))).desired_width(f32::INFINITY));
    let commit_name = response.lost_focus();
    ui.horizontal(|ui| {
        if ui.small_button("Duplicate").clicked() { duplicate = true; }
        let button=ui.add_enabled(uses.is_empty(), egui::Button::new("Delete").small());
        ui.ctx().data_mut(|data|data.insert_temp(egui::Id::new("source_delete_control"),(button.rect,button.enabled())));
        if button.on_hover_text("Remove existing uses, including unsaved main.dart startup actions, before deleting this source.").clicked() { remove = true; }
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
            // A code file's name is its path, not a name its code says.
            if file.category != CODE_FILES { file.source = rename_identifier(&file.source, &old_name, &file.name); }
            if file.category == "Widgets" {
                file.source = rename_identifier(
                    &file.source,
                    &crate::export::codegen::pascal(&old_name),
                    &crate::export::codegen::pascal(&file.name),
                );
            }
            // An accepted name is now in the project. Keeping the old field's
            // buffer would redisplay that name after Undo restored its key.
            ui.ctx().data_mut(|data|data.remove::<String>(name_id));
        }
    }
    ui.label(
        RichText::new(source_path(file))
            .monospace()
            .size(11.0)
            .color(MUTED),
    );
    ui.add(
        egui::TextEdit::singleline(&mut file.description)
            .id(egui::Id::new(("source_description_input",i)))
            .hint_text("Description…")
            .desired_width(f32::INFINITY),
    );
    if let Some(error) = error {
        ui.label(RichText::new(error).color(RED));
    }
    if !valid_name(file, &draft) {
        ui.label(RichText::new("Enter a valid source name.").color(RED));
    }
    if edge {
        // The original's Edge Function settings: its identifier, description, JWT verification, parameters (the body).
        ui.label(RichText::new("The unique identifier (key, name) of the Edge Function. Exported to supabase/functions/; deploy it with the Supabase CLI.").color(MUTED).size(12.0));
        ui.horizontal(|ui| {
            ui.label("Verify JWT");
            crate::editor::property::toggle(ui, &mut file.cloud.require_authentication);
        }).response.on_hover_text("When enabled, the Edge Function will verify the JWT token from the request header. Disable to allow unauthenticated access.");
        ui.horizontal(|ui| {
            if ui.button("Copy Boilerplate").clicked() { ui.ctx().copy_text(crate::action::online::edge_boilerplate(file)); }
            if ui.add_enabled(source_error(file, &others).is_none(), egui::Button::new("Copy to Editor")).clicked() { file.source = crate::action::online::edge_boilerplate(file); }
            ui.add_enabled(false, egui::Button::new("Deploy")).on_disabled_hover_text("Deploying runs on your Supabase project: use `supabase functions deploy` on the exported code.");
        });
        crate::editor::code::custom::definition_ui(ui, file);
    }
    if cloud && !edge {
        ui.label(
            RichText::new(
                "Source is exported to functions/. Deployment uses your Firebase project.",
            )
            .color(MUTED)
            .size(12.0),
        );
        egui::CollapsingHeader::new("Boilerplate Settings").default_open(true).show(ui, |ui| {
            egui::Grid::new("cloud_options").num_columns(2).spacing([18.0, 8.0]).show(ui, |ui| {
                ui.label("Memory Allocation");
                egui::ComboBox::from_id_salt("cloud_memory").selected_text(if file.cloud.memory.is_empty() { "Default" } else { &file.cloud.memory }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut file.cloud.memory, String::new(), "Default");
                    for memory in ["128MB", "256MB", "512MB", "1GB", "2GB", "4GB", "8GB"] {
                        ui.selectable_value(&mut file.cloud.memory, memory.into(), memory);
                    }
                });
                ui.end_row();
                ui.label("Timeout (s)");
                ui.horizontal(|ui| {
                    let mut configured = file.cloud.timeout_seconds != 0;
                    if ui.checkbox(&mut configured, "Custom").changed() {
                        file.cloud.timeout_seconds = if configured { 60 } else { 0 };
                    }
                    if configured { ui.add(egui::DragValue::new(&mut file.cloud.timeout_seconds).range(1..=u32::MAX)); }
                });
                ui.end_row();
                ui.label("Cloud Function Region");
                ui.add(egui::TextEdit::singleline(&mut file.cloud.region).hint_text("Project default"));
                ui.end_row();
                ui.label("Require Authentication");
                ui.checkbox(&mut file.cloud.require_authentication, "");
                ui.end_row();
            });
        });
        ui.horizontal(|ui| {
            if ui.button("Copy Boilerplate").clicked() {
                ui.ctx().copy_text(cloud_boilerplate_with_region(file, &project_region));
            }
            if ui.add_enabled(source_error(file, &others).is_none(), egui::Button::new("Copy to Editor")).clicked() {
                file.source = cloud_boilerplate_with_region(file, &project_region);
            }
            ui.add_enabled(false, egui::Button::new("Deploy"))
                .on_disabled_hover_text("Connect a Firebase deployment service to deploy this function.");
        });
        crate::editor::code::custom::definition_ui(ui, file);
    }
    if !cloud && file.category != CODE_FILES {
        ui.horizontal_wrapped(|ui| {
            run_dart_preview = ui.button("▶ Dart Preview").clicked();
            if file.category == "Widgets" {
                insert_widget = ui.button("+ Add to current page").clicked();
            } else {
                use_in_flow = ui.button("⚡ Use in Action Flow Editor").clicked();
            }
            ui.add(egui::Label::new(RichText::new(format!("{} use(s)", uses.len())).color(MUTED)).extend());
        });
        crate::editor::data::schema::tabs(
            ui,
            &mut schema.code_tab,
            &["Code", "Definition", "Used by"],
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
        ui.painter().vline(inspector_rect.left() - 12.0, area.y_range(), egui::Stroke::new(1.0, BORDER));
        ui.scope_builder(egui::UiBuilder::new().id_salt("custom_source_code").max_rect(source_rect), |ui| {
            ui.set_max_width(source_rect.width());
            ui.label(RichText::new(match file.category.as_str() { "Widgets" => "Widget code", "Functions" => "Function code", _ => "Action code" }).strong());
            ui.separator();
            egui::ScrollArea::both().id_salt(("custom_code", i)).auto_shrink([false, false]).show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    let numbers = (1..=file.source.lines().count().max(1)).map(|n| n.to_string()).collect::<Vec<_>>().join("\n");
                    ui.label(RichText::new(numbers).monospace().size(12.5).color(MUTED));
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
            ui.label(RichText::new("No uses yet. Add this source to a flow or page.").color(MUTED));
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
    let add = crate::editor::canvas::workspace::nav_header_tip(ui, "Firestore", "Add new collection");
    if add.clicked() {
        ui.ctx().data_mut(|d| {
            d.insert_temp(egui::Id::new(CREATE_COLLECTION), (String::new(), false, String::new()));
            d.remove::<String>(egui::Id::new(CREATE_COLLECTION_ERROR));
        });
    }
    let settings_rect = egui::Rect::from_min_size(add.rect.min - egui::vec2(36.0, 0.0), egui::vec2(28.0, 32.0));
    let gear = ui.put(settings_rect, egui::Button::new(RichText::new("\u{f36e}").family(egui::FontFamily::Name("material".into())).size(18.0)).frame(false));
    fullapp_ui::control::hover_tip(ui, &gear, "Firestore Settings");
    if gear.clicked() { ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(FIRESTORE_SETTINGS), true)); }
    create_collection_dialog(schema, editor, ui.ctx());
    crate::editor::left::search_box(ui, &mut schema.collection_query, "Search collections...");
    ui.add_space(8.0);
    for (i, collection) in editor.project.collections.iter().enumerate().filter(|(_, c)| c.name.to_lowercase().contains(&schema.collection_query.to_lowercase())) {
        if ui.add_sized([ui.available_width(), 30.0], egui::Button::new(&collection.name).selected(schema.collection_sel == i)).clicked() {
            schema.collection_sel = i;
            ui.ctx().data_mut(|d| d.remove::<bool>(egui::Id::new(FIRESTORE_SETTINGS)));
        }
    }
}

/// "Create Collection" (panels/06-firestore/01-plus).
fn create_collection_dialog(schema: &mut SchemaUi, editor: &mut Editor, ctx: &egui::Context) {
    let key = egui::Id::new(CREATE_COLLECTION);
    let Some((mut name, mut sub, mut description)) = ctx.data(|d| d.get_temp::<(String, bool, String)>(key)) else { return };
    let error_id = egui::Id::new(CREATE_COLLECTION_ERROR);
    let current_error = ctx.data(|d| d.get_temp::<String>(error_id));
    let mut new_error = None;
    let mut done = None;
    let frame = egui::Frame::new().fill(crate::studio::PANEL).stroke(egui::Stroke::new(1.0, crate::studio::BORDER)).corner_radius(12).inner_margin(egui::Margin::same(22));
    egui::Modal::new(egui::Id::new("create_collection_modal")).frame(frame).show(ctx, |ui| {
        // The original's dialog is 480 wide and 405 high (panels/06-firestore/01-plus: 511..988, 471..876).
        ui.set_width(436.0);
        ui.label(RichText::new("Create Collection").strong().size(15.0));
        ui.add_space(12.0);
        // An info box, as in panels/06-firestore/01-plus.
        egui::Frame::new().fill(crate::studio::PANEL2).stroke(egui::Stroke::new(1.0, crate::studio::ACCENT.gamma_multiply(0.4))).corner_radius(6).inner_margin(egui::Margin::symmetric(10, 10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("ⓘ  This name should exactly match your collection name in\n     Firestore.").color(crate::studio::TEXT));
        });
        ui.add_space(14.0);
        ui.label(RichText::new("Collection Name").strong());
        let field = ui.add_sized([ui.available_width(), 32.0], egui::TextEdit::singleline(&mut name).hint_text("collection_name"));
        if ui.memory(|m| m.focused().is_none()) { field.request_focus(); }
        if let Some(error) = &current_error { ui.label(RichText::new(error).color(RED)); }
        ui.add_space(8.0);
        ui.horizontal(|ui| { ui.label("Is Subcollection"); ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { crate::editor::property::toggle(ui, &mut sub); }); });
        ui.add_space(8.0);
        ui.horizontal(|ui| { ui.label(RichText::new("Description (optional)").strong()); ui.label(RichText::new("ⓘ").color(MUTED)).on_hover_text("A note for you and your team; it isn't part of Firestore."); });
        // The original's description field is 78 high (panels/06-firestore/01-plus).
        ui.add_sized([ui.available_width(), 64.0], egui::TextEdit::multiline(&mut description).hint_text("Description (optional)"));
        ui.add_space(12.0);
        ui.spacing_mut().item_spacing.x = 25.0;
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // The original's Create is the full accent, even on the empty field; clicking it reports the name.
            if ui.add(egui::Button::new(RichText::new("Create").color(egui::Color32::WHITE)).fill(crate::studio::ACCENT).corner_radius(8).min_size(vec2(81.0, 30.0))).clicked() {
                if name.trim().is_empty() { new_error = Some("Enter a collection name.".to_string()); }
                else if editor.project.collections.iter().any(|c| c.name == name.trim()) { new_error = Some("A collection with this name already exists.".to_string()); }
                else { done = Some(true); }
            }
            if ui.add(egui::Button::new("Cancel").corner_radius(8).min_size(vec2(60.0, 30.0))).clicked() { done = Some(false); }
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

/// The Firebase flame of "Firestore Settings", 16 wide: the orange/yellow mark of the original's first step.
fn firebase_flame(ui: &Ui, c: egui::Pos2, s: f32) {
    let p = ui.painter();
    let pt = |x: f32, y: f32| pos2(c.x + x * s, c.y + y * s);
    let outer = vec![pt(0.0, -0.52), pt(0.28, -0.18), pt(0.34, 0.14), pt(0.20, 0.44), pt(0.0, 0.52), pt(-0.22, 0.40), pt(-0.30, 0.10), pt(-0.18, -0.20)];
    p.add(egui::Shape::convex_polygon(outer, Color32::from_rgb(0xF2, 0x82, 0x0B), Stroke::NONE));
    let inner = vec![pt(0.0, -0.16), pt(0.16, 0.10), pt(0.10, 0.36), pt(0.0, 0.46), pt(-0.12, 0.32), pt(-0.14, 0.10)];
    p.add(egui::Shape::convex_polygon(inner, Color32::from_rgb(0xFF, 0xC4, 0x00), Stroke::NONE));
    let base = vec![pt(-0.18, 0.16), pt(0.18, 0.16), pt(0.14, 0.42), pt(-0.10, 0.44)];
    p.add(egui::Shape::convex_polygon(base, Color32::from_rgb(0xE0, 0x3A, 0x00), Stroke::NONE));
    let core = vec![pt(0.0, 0.10), pt(0.08, 0.26), pt(0.04, 0.40), pt(-0.02, 0.42), pt(-0.07, 0.26)];
    p.add(egui::Shape::convex_polygon(core, Color32::from_rgb(0xFF, 0xE0, 0x82), Stroke::NONE));
}

/// "Firestore Settings" (panels/06-firestore/02-gear): the two setup steps, their icons and the line between them.
fn firestore_settings(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    ui.add_space(14.0);
    ui.spacing_mut().item_spacing.y = 2.0;
    ui.label(RichText::new("Firestore Settings").strong().size(16.0));
    ui.label(RichText::new("Two steps before Firestore can manage your users.").color(MUTED));
    ui.spacing_mut().item_spacing.y = 8.0;
    ui.add_space(29.0);
    let mut circles: Vec<Rect> = vec![];
    for (step, (title, body, button, section)) in [
        ("Connect a Firebase project", "Create a new Firebase project or connect one you already have.\nFirestore stores your data there.", "Open Firebase settings", "Firebase"),
        ("Turn on authentication", "Enable Firebase Authentication so new users can be added to a users\ncollection when they sign up.", "Open Authentication settings", "Authentication"),
    ].into_iter().enumerate() {
        ui.horizontal_top(|ui| {
            // The original's circles sit 10 right of the content edge, the titles 17 after them
            // (panels/06-firestore/02-gear: circles 409..440, titles at 458).
            ui.add_space(10.0);
            let (rect, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
            circles.push(rect);
            ui.painter().circle_filled(rect.center(), 14.0, crate::studio::BG);
            ui.painter().circle_stroke(rect.center(), 14.0, Stroke::new(1.5, if step == 0 { crate::studio::ACCENT } else { crate::studio::BORDER }));
            if step == 0 { firebase_flame(ui, rect.center(), 15.0); }
            else { ui.painter().text(rect.center(), Align2::CENTER_CENTER, crate::render::nav_icons::glyph("person_outline"), crate::render::nav_icons::font(15.0), MUTED); }
            ui.add_space(17.0);
            ui.vertical(|ui| {
                ui.label(RichText::new(title).strong());
                ui.label(RichText::new(body).color(MUTED));
                ui.add_space(7.0);
                let b = if step == 0 { egui::Button::new(RichText::new(button).color(egui::Color32::WHITE)).fill(crate::studio::ACCENT) } else { egui::Button::new(button) };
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
    // The two steps' link, drawn between the circles (the original's line at x 424, from 171 to 274).
    if let [first, second] = circles.as_slice() {
        let x = first.center().x;
        ui.painter().line_segment([pos2(x, first.bottom() + 1.0), pos2(x, second.top() - 1.0)], Stroke::new(1.0, crate::studio::BORDER));
    }
}

/// The empty Firestore's picture (panels/06-firestore/00-page): a document on a ladder, a worker, a laptop and its
/// cable, over a soft dark blob. Drawn in a 320 × 200 box.
fn firestore_empty_illustration(ui: &Ui, b: Rect) {
    let p = ui.painter().with_clip_rect(b.expand(24.0));
    let x = |v: f32| b.left() + v;
    let y = |v: f32| b.top() + v;
    let pt = |xx: f32, yy: f32| pos2(x(xx), y(yy));
    let blob = vec![pt(28.0, 88.0), pt(42.0, 42.0), pt(82.0, 22.0), pt(250.0, 18.0), pt(288.0, 46.0), pt(300.0, 120.0),
        pt(282.0, 174.0), pt(232.0, 192.0), pt(88.0, 194.0), pt(45.0, 158.0)];
    p.add(egui::Shape::convex_polygon(blob, Color32::from_rgb(0x1B, 0x1E, 0x22), Stroke::NONE));
    // Page and its shadow.
    p.add(egui::Shape::convex_polygon(vec![pt(86.0, 22.0), pt(236.0, 16.0), pt(232.0, 156.0), pt(82.0, 162.0)],
        Color32::from_rgb(0x10, 0x12, 0x15), Stroke::NONE));
    p.add(egui::Shape::convex_polygon(vec![pt(82.0, 16.0), pt(232.0, 10.0), pt(228.0, 150.0), pt(78.0, 156.0)],
        Color32::from_rgb(0xF4, 0xC6, 0xA6), Stroke::new(1.0, Color32::from_rgb(0xE8, 0xB0, 0x8A))));
    // The page's columns and its writing.
    for i in 0..5 {
        p.line_segment([pt(94.0 + i as f32 * 26.0, 24.0), pt(92.0 + i as f32 * 26.0, 146.0)], Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xD9, 0x9A, 0x7A, 90)));
    }
    let lengths = [46.0, 72.0, 38.0, 88.0, 54.0, 66.0, 32.0, 78.0, 60.0, 44.0, 84.0, 50.0, 68.0, 36.0, 58.0];
    for (i, length) in lengths.iter().take(14).enumerate() {
        let yy = 32.0 + i as f32 * 8.4;
        p.rect_filled(Rect::from_min_size(pos2(x(96.0), y(yy)), vec2(*length, 4.0)), 1.0, Color32::from_rgb(0xD3, 0x88, 0x67));
    }
    // Ladder, its rungs leaning with it.
    p.line_segment([pt(42.0, 184.0), pt(62.0, 54.0)], Stroke::new(2.5, Color32::from_rgb(0x6C, 0x5B, 0xFA)));
    p.line_segment([pt(60.0, 184.0), pt(80.0, 54.0)], Stroke::new(2.5, Color32::from_rgb(0x6C, 0x5B, 0xFA)));
    for i in 0..10 {
        let f = i as f32 / 9.0;
        let ly = 178.0 - f * 118.0;
        let lx = 44.0 - f * 18.0;
        p.line_segment([pt(lx, ly), pt(lx + 18.0, ly - 1.0)], Stroke::new(2.0, Color32::from_rgb(0x6C, 0x5B, 0xFA)));
    }
    // The worker.
    p.circle_filled(pt(72.0, 46.0), 5.5, Color32::from_rgb(0xC9, 0x7A, 0x4A));
    p.add(egui::Shape::convex_polygon(vec![pt(67.0, 52.0), pt(78.0, 52.0), pt(77.0, 82.0), pt(68.0, 82.0)],
        Color32::from_rgb(0xD9, 0x8A, 0x4F), Stroke::NONE));
    p.line_segment([pt(76.0, 58.0), pt(92.0, 42.0)], Stroke::new(3.0, Color32::from_rgb(0xD9, 0x8A, 0x4F)));
    p.line_segment([pt(70.0, 82.0), pt(64.0, 106.0)], Stroke::new(3.0, Color32::from_rgb(0x3D, 0x4C, 0x6B)));
    p.line_segment([pt(75.0, 82.0), pt(80.0, 106.0)], Stroke::new(3.0, Color32::from_rgb(0x3D, 0x4C, 0x6B)));
    // The laptop and the cable looping to the page.
    p.add(egui::Shape::convex_polygon(vec![pt(158.0, 160.0), pt(190.0, 160.0), pt(194.0, 180.0), pt(154.0, 180.0)],
        Color32::from_rgb(0x2F, 0x2A, 0x94), Stroke::new(1.0, Color32::from_rgb(0x6A, 0x5C, 0xF5))));
    p.add(egui::Shape::convex_polygon(vec![pt(150.0, 180.0), pt(194.0, 180.0), pt(202.0, 190.0), pt(144.0, 190.0)],
        Color32::from_rgb(0x4B, 0x39, 0xEF), Stroke::NONE));
    let cable = vec![pt(194.0, 175.0), pt(214.0, 168.0), pt(236.0, 154.0), pt(242.0, 136.0), pt(232.0, 124.0)];
    p.add(egui::Shape::line(cable, Stroke::new(2.5, Color32::from_rgb(0x4B, 0x39, 0xEF))));
    // A small blue eraser at the page's foot.
    p.add(egui::Shape::convex_polygon(vec![pt(228.0, 150.0), pt(240.0, 146.0), pt(244.0, 158.0), pt(232.0, 162.0)],
        Color32::from_rgb(0x4B, 0x39, 0xEF), Stroke::NONE));
}

pub fn collection_editor(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    if ui.ctx().data(|d| d.get_temp::<bool>(egui::Id::new(FIRESTORE_SETTINGS)).unwrap_or(false)) {
        firestore_settings(schema, editor, ui);
        return;
    }
    if editor.project.collections.is_empty() {
        // The original's block: picture from 505 to 705, title at 734, two lines at 760/780, button at 820
        // (panels/06-firestore/00-page, 1600 × 1000 window).
        let area = ui.available_rect_before_wrap();
        let c = area.center();
        let top = c.y - 172.0;
        firestore_empty_illustration(ui, Rect::from_min_size(pos2(c.x - 160.0, top), vec2(320.0, 200.0)));
        let font = |size: f32, bold: bool| FontId::new(size, FontFamily::Name(if bold { "storyboard-bold" } else { "storyboard" }.into()));
        ui.painter().text(pos2(c.x, top + 229.0), Align2::CENTER_CENTER, "No Collections Created", font(15.0, true), crate::studio::TEXT);
        ui.painter().text(pos2(c.x, top + 255.0), Align2::CENTER_CENTER, "Define schema that mirrors your Firestore collections. This allows", font(13.0, false), MUTED);
        ui.painter().text(pos2(c.x, top + 275.0), Align2::CENTER_CENTER, "you to query the data and connect it to your UI in the Builder.", font(13.0, false), MUTED);
        let button = Rect::from_center_size(pos2(c.x, top + 315.0), vec2(158.0, 32.0));
        let create = ui.put(button, egui::Button::new(RichText::new("+ Create Collection").color(Color32::WHITE)).fill(ACCENT).corner_radius(8)).clicked();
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
        if ui.small_button("Delete Collection").clicked() {
            remove = true;
        }
    });
    ui.label(
        RichText::new("Schema saved locally and included with exported code.")
            .color(MUTED)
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
            if ui.button("+ Add Field").clicked() {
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
