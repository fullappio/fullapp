//! Local schema and source editors corresponding to report captures 201, 208 and 360–361.
use crate::app::*;
use crate::model::*;
use egui::{pos2, vec2, Align2, Color32, FontFamily, FontId, Rect, RichText, Sense, Stroke, Ui};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CloudSettings {
    pub memory: String,
    pub timeout_seconds: u32,
    pub require_authentication: bool,
    pub region: String,
}

impl Default for CloudSettings {
    fn default() -> Self {
        // 0x2294884 emits only configured options; 0x2294b40 omits an empty region.
        Self { memory: String::new(), timeout_seconds: 0, require_authentication: false, region: String::new() }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SourceFile {
    pub name: String,
    pub category: String,
    pub description: String,
    pub source: String,
    pub parameters: Vec<crate::custom::Parameter>,
    pub return_type: String,
    pub return_list: bool,
    pub return_nullable: bool,
    pub include_context: bool,
    pub cloud: CloudSettings,
    /// "Exclude from compilation" (actions and widgets, orig/08-custom-items/29): left out of the build.
    pub exclude: bool,
}

impl Default for SourceFile {
    fn default() -> Self {
        Self { name: "customAction".into(), category: "Actions".into(), description: String::new(), source: "import 'package:flutter/material.dart';\n\nFuture<dynamic> customAction(BuildContext context) async {\n  return null;\n}\n".into(), parameters: vec![], return_type: "dynamic".into(), return_list: false, return_nullable: false, include_context: true, cloud: CloudSettings::default(), exclude: false }
    }
}

pub const CLOUD_PACKAGE_KEY: &str = "cloud.package_json";
pub const DEFAULT_CLOUD_PACKAGE: &str = "{\n  \"name\": \"cloud-functions\",\n  \"private\": true,\n  \"main\": \"index.js\",\n  \"engines\": { \"node\": \"22\" },\n  \"dependencies\": { \"firebase-admin\": \"*\", \"firebase-functions\": \"*\" }\n}\n";

pub fn cloud_package(project: &Project) -> String {
    project.settings.get(CLOUD_PACKAGE_KEY).cloned().unwrap_or_else(|| DEFAULT_CLOUD_PACKAGE.into())
}

pub fn cloud_package_error(project: &Project) -> Option<String> {
    let value = project.settings.get(CLOUD_PACKAGE_KEY)?;
    match serde_json::from_str::<serde_json::Value>(value) {
        Ok(value) if value.is_object() => None,
        Ok(_) => Some("Cloud Functions package.json must contain a JSON object.".into()),
        Err(error) => Some(format!("Cloud Functions package.json: {error}")),
    }
}

/// Whether the source runs on a server (a Firebase Cloud Function or a Supabase Edge Function), not in the app.
/// The category of the custom code's own Dart files (FlutterFlow's « Add Code File »): classes, services and helpers
/// its widgets and actions import (`/custom_code/intl_phone_field.dart`). Its name is its path under lib/custom_code
/// (`providers/chat_provider.dart`).
pub const CODE_FILES: &str = "Files";

/// Whether a name is a code file's: path segments of letters, digits and `_`, the last one a `.dart` file.
pub fn code_file_name_ok(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".dart") else { return false };
    !stem.is_empty() && stem.split('/').all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !part.starts_with(|c: char| c.is_ascii_digit()))
}

/// Whether `name` may be this source's name: a code file's path, else a Dart identifier.
pub fn valid_name(file: &SourceFile, name: &str) -> bool {
    if file.category == CODE_FILES { code_file_name_ok(name) } else { valid_identifier(name) }
}

pub fn is_server(file: &SourceFile) -> bool {
    file.category == "Cloud Functions" || file.category == crate::online_actions::EDGE
}

pub fn source_path(file: &SourceFile) -> String {
    let name = crate::codegen::snake(&file.name);
    match file.category.as_str() {
        "Cloud Functions" => format!("functions/{name}.js"),
        crate::online_actions::EDGE => crate::online_actions::edge_path(file),
        CODE_FILES => format!("lib/custom_code/{}", file.name.trim_start_matches('/')),
        "Functions" => format!("lib/custom_code/functions/{name}.dart"),
        "Widgets" => format!("lib/custom_code/widgets/{name}.dart"),
        _ => format!("lib/custom_code/actions/{name}.dart"),
    }
}

pub fn source_error(file: &SourceFile, all: &[SourceFile]) -> Option<&'static str> {
    if file.category == CODE_FILES {
        if !code_file_name_ok(&file.name) { return Some("Use a file name ending in .dart, of letters, numbers and underscores (folders with /)."); }
        if all.iter().filter(|f| source_path(f) == source_path(file)).count() > 1 { return Some("Another source has the same file name."); }
        return None;
    }
    if !valid_identifier(&file.name) {
        return Some("Use a valid Dart identifier for this source.");
    }
    let mut chars = file.name.chars();
    if !chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        || !chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Some(
            "Use a name starting with a letter, followed by letters, numbers or underscores.",
        );
    }
    if crate::codegen::snake(&file.name) == "index" {
        return Some("Choose a name other than index.");
    }
    if all
        .iter()
        .filter(|f| source_path(f) == source_path(file))
        .count()
        > 1
    {
        return Some("Another source has the same file name.");
    }
    crate::custom::definition_error(file)
}

pub fn list(app: &mut FlowApp, ui: &mut Ui) {
    let cloud = app.left == LeftTab::CloudFunctions;
    let add = if cloud { crate::workspace::nav_header_docs_tip(ui, "Cloud Functions", "https://docs.flutterflow.io/", "Read the documentation on custom code", "Create a new resource defined in custom code") } else { crate::workspace::nav_header(ui, "Custom Code") };
    egui::Popup::menu(&add).show(|ui| {
        let categories: &[&str] = if cloud {
            &["Cloud Functions"]
        } else {
            &["Actions", "Functions", "Widgets"]
        };
        for category in categories {
            if ui.button(if cloud { "Firebase Cloud Function" } else { crate::custom::label(category) }).clicked() {
                let file = crate::custom::new_file(&app.project, category);
                app.project.scope().custom_code.push(file);
                app.schema.code_sel = app.project.custom_code.len() - 1;
                app.schema.cloud_package_open = false;
                ui.close();
            }
        }
        if cloud {
            // Supabase Edge Function is listed after it (panels/11-cloudfunctions/01-plus); it needs Supabase.
            let supabase = crate::online_actions::supabase(&app.project);
            if ui.add_enabled(supabase, egui::Button::new("Supabase Edge Function")).on_disabled_hover_text("Supabase Edge Functions run on a Supabase project: enable Supabase in Settings -> Supabase.").clicked() {
                let file = crate::custom::new_file(&app.project, crate::online_actions::EDGE);
                app.project.scope().custom_code.push(file);
                app.schema.code_sel = app.project.custom_code.len() - 1;
                app.schema.cloud_package_open = false;
                ui.close();
            }
        }
    });
    crate::left::search_box(ui, &mut app.schema.code_search, if cloud { "Search cloud functions..." } else { "Search custom code..." });
    // The original's first category sits 25 under the search field (its text at 152 after the search's 122).
    ui.add_space(if cloud { -1.0 } else { 8.0 });
    let query = app.schema.code_search.to_lowercase();
    if cloud {
        cloud_list(app, ui, &query);
    } else {
        for category in ["Actions", "Functions", "Widgets", CODE_FILES] {
            egui::CollapsingHeader::new(format!("{}  {}", crate::custom::label(category), app.project.custom_code.iter().filter(|f| f.category == category).count()))
                .default_open(true)
                .show(ui, |ui| {
                    for (i, file) in app.project.custom_code.iter().enumerate().filter(|(_, f)| {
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

/// Which mark a Cloud Functions category header carries.
#[derive(Clone, Copy)]
enum CloudMark { Firebase, Supabase }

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
    let edge = crate::online_actions::EDGE;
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
    job.append(title, 0.0, egui::TextFormat::simple(font, crate::app::TEXT));
    job.append(&format!(" {count}"), 0.0, egui::TextFormat::simple(FontId::new(13.0, FontFamily::Name("storyboard".into())), crate::app::TEXT));
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(pos2(c.x + 39.0, cy - galley.size().y / 2.0), galley, crate::app::TEXT);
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
        FontId::new(13.0, FontFamily::Name("storyboard".into())), crate::app::TEXT);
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
fn cloud_package_editor(app: &mut FlowApp, ui: &mut Ui) {
    let area = ui.available_rect_before_wrap();
    let p = ui.painter().clone();
    let label_font = FontId::new(11.5, FontFamily::Name("storyboard".into()));
    let text_font = FontId::new(13.0, FontFamily::Name("storyboard".into()));
    p.text(pos2(area.left(), area.top() + 16.0), Align2::LEFT_CENTER, "File Name", label_font, MUTED);
    let field = Rect::from_min_size(pos2(area.left() + 6.0, area.top() + 28.0), vec2(290.0, 32.0));
    p.rect(field, 6, Color32::TRANSPARENT, Stroke::new(1.0, crate::app::BORDER), egui::StrokeKind::Inside);
    p.text(pos2(field.left() + 12.0, field.center().y), Align2::LEFT_CENTER, "package.json", text_font.clone(), crate::app::TEXT);
    // The package mark and Save, at the card's right edge.
    package_mark(&p, pos2(area.right() - 90.0, area.top() + 36.0), 16.0);
    let save = Rect::from_min_size(pos2(area.right() - 64.0, area.top() + 17.0), vec2(60.0, 30.0));
    if ui.put(save, egui::Button::new(RichText::new("Save").color(Color32::WHITE)).fill(ACCENT).corner_radius(6)).clicked() { app.save(); }
    // The code area: its top rule, the gutter's numbers, the two tools at its top right.
    let rule = area.top() + 67.0;
    p.line_segment([pos2(area.left(), rule), pos2(area.right(), rule)], Stroke::new(1.0, crate::app::BORDER));
    let tools = Rect::from_min_size(pos2(area.right() - 68.0, rule + 8.0), vec2(58.0, 30.0));
    p.rect(tools, 8, Color32::TRANSPARENT, Stroke::new(1.0, crate::app::BORDER), egui::StrokeKind::Inside);
    let clear = pos2(tools.left() + 15.0, tools.center().y);
    p.line_segment([pos2(clear.x - 5.0, clear.y - 4.0), pos2(clear.x + 5.0, clear.y - 4.0)], Stroke::new(1.5, MUTED));
    p.line_segment([pos2(clear.x, clear.y - 4.0), pos2(clear.x, clear.y + 5.0)], Stroke::new(1.5, MUTED));
    p.line_segment([pos2(clear.x - 7.0, clear.y + 6.0), pos2(clear.x + 7.0, clear.y - 6.0)], Stroke::new(1.5, MUTED));
    p.text(pos2(tools.left() + 42.0, tools.center().y), Align2::CENTER_CENTER, crate::nav_icons::glyph("vertical_split"), crate::nav_icons::font(16.0), MUTED);
    let mut package = cloud_package(&app.project);
    let code = Rect::from_min_max(pos2(area.left() + 44.0, rule + 8.0), pos2(area.right() - 10.0, area.bottom() - 6.0));
    let response = ui.put(code, egui::TextEdit::multiline(&mut package).code_editor().frame(false).desired_width(code.width()));
    if response.changed() { app.project.scope().settings.insert(CLOUD_PACKAGE_KEY.into(), package.clone()); }
    let lines = package.lines().count().max(1) as f32;
    for i in 0..lines as usize {
        p.text(pos2(area.left() + 14.0, rule + 20.0 + i as f32 * 15.0), Align2::LEFT_CENTER, (i + 1).to_string(),
            FontId::monospace(12.0), MUTED);
    }
    if !package.trim().is_empty() {
        if let Some(error) = cloud_package_error(&app.project) {
            p.text(pos2(area.left() + 6.0, area.bottom() - 8.0), Align2::LEFT_BOTTOM, error, text_font, RED);
        }
    }
}

pub fn editor(app: &mut FlowApp, ui: &mut Ui) {
    let cloud = app.left == LeftTab::CloudFunctions;
    if cloud && app.schema.cloud_package_open {
        cloud_package_editor(app, ui);
        return;
    }
    let visible: Vec<_> = app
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
            crate::workspace::code_empty_image(ui);
            ui.add_space(18.0);
            ui.label(RichText::new(if cloud { "No Cloud Functions" } else { "No Custom Code" }).strong().size(15.0));
            ui.label(RichText::new(if cloud { "Create your first cloud function in order to add any additional" } else { "Create your first custom function, action or widget." }).color(MUTED));
            if cloud { ui.label(RichText::new("functionality your app needs!").color(MUTED)); }
        });
        return;
    }
    if !visible.contains(&app.schema.code_sel) {
        app.schema.code_sel = visible[0];
    }
    let i = app.schema.code_sel;
    if app.schema.code_return.is_some() && ui.button("← Back to Action Flow Editor").clicked() {
        app.flow_editor = app.schema.code_return.take();
        app.left = LeftTab::Pages;
        app.right = RightTab::Actions;
        return;
    }
    let uses = crate::custom::editor_usages(app, &app.project.custom_code[i]);
    let mut remove = false;
    let mut duplicate = false;
    let mut use_in_flow = false;
    let mut insert_widget = false;
    let mut renamed = None;
    let mut dart_preview = false;
    let error = source_error(&app.project.custom_code[i], &app.project.custom_code);
    let others = app.project.custom_code.clone();
    let project_region = crate::settings::get(&app.project, "firebase.region", "");
    let area = ui.available_rect_before_wrap();
    let inspector_width = 340.0_f32.min(area.width() * 0.44);
    let inspector_rect = if cloud { area } else { egui::Rect::from_min_max(egui::pos2(area.right() - inspector_width, area.top()), area.max) };
    let source_rect = egui::Rect::from_min_max(area.min, egui::pos2(inspector_rect.left() - 24.0, area.bottom()));
    let file = &mut app.project.scope().custom_code[i];
    let old_name = file.name.clone();
    ui.scope_builder(egui::UiBuilder::new().id_salt("source_inspector").max_rect(inspector_rect), |ui| {
    ui.set_max_width(inspector_rect.width());
    let name_id = ui.id().with(("source_name", i, &old_name));
    let mut draft = ui.ctx().data_mut(|d| {
        d.get_temp::<String>(name_id)
            .unwrap_or_else(|| old_name.clone())
    });
    let edge = file.category == crate::online_actions::EDGE;
    ui.label(RichText::new(if edge { "Edge Function" } else if cloud { "Cloud Function" } else { crate::custom::label(&file.category) }).strong().size(15.0));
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
                    &crate::codegen::pascal(&old_name),
                    &crate::codegen::pascal(&file.name),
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
            crate::right::toggle(ui, &mut file.cloud.require_authentication);
        }).response.on_hover_text("When enabled, the Edge Function will verify the JWT token from the request header. Disable to allow unauthenticated access.");
        ui.horizontal(|ui| {
            if ui.button("Copy Boilerplate").clicked() { ui.ctx().copy_text(crate::online_actions::edge_boilerplate(file)); }
            if ui.add_enabled(source_error(file, &others).is_none(), egui::Button::new("Copy to Editor")).clicked() { file.source = crate::online_actions::edge_boilerplate(file); }
            ui.add_enabled(false, egui::Button::new("Deploy")).on_disabled_hover_text("Deploying runs on your Supabase project: use `supabase functions deploy` on the exported code.");
        });
        crate::custom::definition_ui(ui, file);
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
        crate::custom::definition_ui(ui, file);
    }
    if !cloud && file.category != CODE_FILES {
        ui.horizontal_wrapped(|ui| {
            dart_preview = ui.button("▶ Dart Preview").clicked();
            if file.category == "Widgets" {
                insert_widget = ui.button("+ Add to current page").clicked();
            } else {
                use_in_flow = ui.button("⚡ Use in Action Flow Editor").clicked();
            }
            ui.add(egui::Label::new(RichText::new(format!("{} use(s)", uses.len())).color(MUTED)).extend());
        });
        crate::schema::tabs(
            ui,
            &mut app.schema.code_tab,
            &["Code", "Definition", "Used by"],
        );
        if app.schema.code_tab != 2 {
            egui::ScrollArea::vertical().id_salt("custom_definition").show(ui, |ui| {
                crate::custom::definition_ui(ui, file);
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
                        ui.fonts_mut(|fonts| fonts.layout_job(crate::dialogs::highlight_editable(text.as_str())))
                    };
                    ui.add(egui::TextEdit::multiline(&mut file.source).code_editor().font(egui::FontId::monospace(13.0)).layouter(&mut layouter).desired_width((source_rect.width() - 40.0).max(200.0)).desired_rows(35));
                });
            });
        });
    }
    if let Some((category, old, new)) = renamed {
        crate::custom::rename_references(app.project.scope(), &category, &old, &new);
        crate::file_editor::rename_editor_references(&mut app.file_editor, &category, &old, &new);
    }
    if dart_preview { app.dart_preview.show(&app.local.custom_sdk); }
    if app.schema.code_tab == 2 && !cloud {
        ui.scope_builder(egui::UiBuilder::new().max_rect(egui::Rect::from_min_max(inspector_rect.min + egui::vec2(0.0, 240.0), inspector_rect.max)), |ui| {
        if uses.is_empty() {
            ui.label(RichText::new("No uses yet. Add this source to a flow or page.").color(MUTED));
        }
        for usage in uses {
            if ui.button(&usage.label).clicked() {
                crate::custom::open_usage(app, usage);
                break;
            }
        }
            });
    }
    if insert_widget {
        let file = app.project.custom_code[i].clone();
        crate::custom::insert_widget(app, &file);
    }
    if use_in_flow {
        crate::file_editor::close(app);
        let file = &app.project.custom_code[i];
        let mut call = crate::actions::new_call(
            crate::actions::def(if file.category == "Functions" {
                "custom_function"
            } else {
                "custom_action"
            })
            .unwrap(),
        );
        call.params.insert("name".into(), file.name.clone());
        let (target, trigger) = if let Some(id) = app
            .selected
            .filter(|id| app.root().and_then(|r| r.find(*id)).is_some())
        {
            if let Some(n) = app.root_mut().and_then(|r| r.find_mut(id)) {
                if let Some(flow) = n.flows.iter_mut().find(|f| f.trigger == Trigger::OnTap) {
                    flow.actions.push(Action::Do(call));
                } else {
                    n.flows.push(ActionFlow {
                        trigger: Trigger::OnTap,
                        actions: vec![Action::Do(call)],
                    });
                }
            }
            (crate::actions::FlowTarget::Widget(id), Trigger::OnTap)
        } else {
            let id = match app.editing {
                Editing::Page(id) => id,
                _ => app.project.initial_page,
            };
            if let Some(page) = app.project.scope().pages.iter_mut().find(|p| p.id == id) {
                page.on_load.push(Action::Do(call));
            }
            (crate::actions::FlowTarget::PageLoad(id), Trigger::OnTap)
        };
        let mut ed = crate::actions::FlowEditor::new(target, trigger);
        ed.sel = Some(crate::actions::Sel {
            path: vec![],
            idx: match target {
                crate::actions::FlowTarget::Widget(id) => app
                    .root()
                    .and_then(|r| r.find(id))
                    .and_then(|n| n.flows.iter().find(|f| f.trigger == trigger))
                    .map(|f| f.actions.len().saturating_sub(1))
                    .unwrap_or(0),
                crate::actions::FlowTarget::PageLoad(id) => app
                    .project
                    .page(id)
                    .map(|p| p.on_load.len().saturating_sub(1))
                    .unwrap_or(0),
                crate::actions::FlowTarget::Block(_) => 0,
            },
        });
        app.schema.code_return = None;
        app.flow_editor = Some(ed);
        app.left = LeftTab::Pages;
        app.right = RightTab::Actions;
    }
    if duplicate {
        let mut copy = app.project.custom_code[i].clone();
        let mut n = 1;
        while app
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
                &crate::codegen::pascal(&old),
                &crate::codegen::pascal(&copy.name),
            );
        }
        app.project.scope().custom_code.push(copy);
        app.schema.code_sel = app.project.custom_code.len() - 1;
    }
    if remove {
        app.project.scope().custom_code.remove(i);
        app.schema.code_sel = 0;
    }
}

pub fn cloud_boilerplate(file: &SourceFile) -> String {
    cloud_boilerplate_with_region(file, "")
}

pub fn cloud_boilerplate_with_region(file: &SourceFile, project_region: &str) -> String {
    // Original generator 0x2293f8c, config 0x2294884, region 0x2294b40.
    let selected_region = if file.cloud.region.is_empty() { project_region } else { &file.cloud.region };
    let region = if selected_region.is_empty() { String::new() } else {
        format!("region({}).", serde_json::to_string(selected_region).unwrap())
    };
    let mut options = Vec::new();
    if file.cloud.timeout_seconds != 0 { options.push(format!("timeoutSeconds: {}", file.cloud.timeout_seconds)); }
    if !file.cloud.memory.is_empty() {
        // Migrate the earlier v2 adapter's saved unit spellings for the v1 generator.
        let memory = file.cloud.memory.replace("MiB", "MB").replace("GiB", "GB");
        options.push(format!("memory: {}", serde_json::to_string(&memory).unwrap()));
    }
    let config = if options.is_empty() { String::new() } else {
        format!("runWith({{\n    {}\n  }}).", options.join(",\n    "))
    };
    let auth = if file.cloud.require_authentication {
        "    if (!context.auth.uid) {\n      return;\n    }\n"
    } else { "" };
    let params = file.parameters.iter().filter(|parameter| valid_identifier(&parameter.name))
        .map(|parameter| format!("    const {} = data.{};\n", parameter.name, parameter.name)).collect::<String>();
    // _getReturnTypeCode 0x2294324 deliberately seeds lists with one value.
    let scalar = match file.return_type.as_str() {
        "String" => Some("''"), "bool" => Some("false"), "int" => Some("0"),
        "double" => Some("0.0"), "JSON" => Some("{}"), _ => None,
    };
    let result = scalar.map(|value| {
        let value = if file.return_list { format!("[{value}]") } else { value.into() };
        format!("    return {value};\n")
    }).unwrap_or_default();
    format!("const functions = require('firebase-functions/v1');\n\nexports.{} = functions.{region}{config}https.onCall(\n  (data, context) => {{\n{params}{auth}    // Write your code below!\n\n    // Write your code above!\n{result}  }}\n);\n", file.name)
}

pub fn valid_identifier(name: &str) -> bool {
    if [
        "class", "return", "void", "null", "true", "false", "import", "export", "async", "await",
        "if", "else", "for", "while", "switch", "case", "break", "const", "final", "var", "new",
        "this", "super", "extends", "enum", "try", "catch", "throw", "in", "is", "as", "assert",
        "continue", "default", "do", "rethrow", "with",
    ]
    .contains(&name)
    {
        return false;
    }
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub(crate) fn rename_identifier(source: &str, old: &str, new: &str) -> String {
    if old.is_empty() {
        return source.into();
    }
    let mut output = String::new();
    let mut chars = source.chars().peekable();
    while let Some(ch) = chars.next() {
        if matches!(ch, '\'' | '"' | '`') {
            output.push(ch);
            while let Some(next) = chars.next() {
                output.push(next);
                if next == '\\' {
                    if let Some(escaped) = chars.next() {
                        output.push(escaped);
                    }
                } else if next == ch {
                    break;
                }
            }
        } else if ch == '/' && chars.peek() == Some(&'/') {
            output.push(ch);
            for next in chars.by_ref() {
                output.push(next);
                if next == '\n' {
                    break;
                }
            }
        } else if ch == '/' && chars.peek() == Some(&'*') {
            output.push(ch);
            output.push(chars.next().unwrap());
            while let Some(next) = chars.next() {
                output.push(next);
                if next == '*' && chars.peek() == Some(&'/') {
                    output.push(chars.next().unwrap());
                    break;
                }
            }
        } else if ch.is_ascii_alphanumeric() || ch == '_' {
            let mut token = ch.to_string();
            while chars
                .peek()
                .is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_')
            {
                token.push(chars.next().unwrap());
            }
            output.push_str(if token == old { new } else { &token });
        } else {
            output.push(ch);
        }
    }
    output
}

/// Whether a source goes into the build: valid, not excluded from compilation, and holding its
/// definition (a new action or widget is only comments until its boilerplate is copied in).
pub fn exportable(file: &SourceFile, all: &[SourceFile]) -> bool {
    if file.exclude || source_error(file, all).is_some() { return false; }
    // A code file holds what it holds (classes, helpers): no definition to look for.
    if file.category == CODE_FILES { return true; }
    let name = if file.category == "Widgets" { crate::codegen::pascal(&file.name) } else { file.name.clone() };
    file.category == "Cloud Functions" || file.source.contains(&format!("{name}("))
}

/// The source as exported: the original's editor imports FlutterFlow paths ('/flutter_flow/…',
/// '/backend/…') and packages this export doesn't generate; those lines are left out.
pub fn exported_source(names: &crate::codegen::Names, source: &str) -> String {
    // google_mobile_ads has an `AppState` of its own (its app's foreground state): the app's state class keeps the name
    // the code reads (`AppState.instance`), the package's is hidden.
    const ADS: &str = "import 'package:google_mobile_ads/google_mobile_ads.dart';";
    let hide_ads = source.contains(ADS) && source.contains(&format!("{}.", names.app_state));
    let source = if hide_ads { source.replace(ADS, "import 'package:google_mobile_ads/google_mobile_ads.dart' hide AppState;") } else { source.to_string() };
    if !source.lines().any(|line| unresolved_import(names, line)) { return source; }
    source.split_inclusive('\n').filter(|line| !unresolved_import(names, line)).collect()
}
/// The relative imports of a Dart file at `path` (lib/…) said from lib's root (`'../../custom_code/x.dart'` →
/// `'/custom_code/x.dart'`), as FlutterFlow's own files say them: an import climbing above lib (a widget FlutterFlow
/// kept in a folder of its own, `'../../../custom_code/intl_phone_field.dart'`) stops at lib, and a code file's
/// imports of its neighbours (`'../models/message.dart'`) are kept wherever the file is.
pub fn rooted_imports(path: &str, source: &str) -> String {
    let dir: Vec<&str> = path.strip_prefix("lib/").unwrap_or(path).rsplit_once('/').map(|(d, _)| d.split('/').collect()).unwrap_or_default();
    let mut changed = false;
    let out: String = source.split_inclusive('\n').map(|line| {
        let l = line.trim_start();
        let Some(rest) = l.strip_prefix("import '").or_else(|| l.strip_prefix("export '")) else { return line.to_string() };
        let Some((target, tail)) = rest.split_once('\'') else { return line.to_string() };
        if target.starts_with('/') || target.contains(':') || !target.ends_with(".dart") { return line.to_string() }
        let mut parts: Vec<&str> = dir.clone();
        for segment in target.split('/') {
            match segment { "." | "" => {} ".." => { parts.pop(); } s => parts.push(s) }
        }
        changed = true;
        let keyword = if l.starts_with("import") { "import" } else { "export" };
        format!("{}{keyword} '/{}'{tail}", &line[..line.len() - l.len()], parts.join("/"))
    }).collect();
    if changed { out } else { source.to_string() }
}

/// An import line `exported_source` leaves out.
fn unresolved_import(names: &crate::codegen::Names, line: &str) -> bool {
    // These the export does generate (codegen): a widget brought from the original keeps them.
    let support = [names.theme_file, names.util_file, names.widgets_file, "lat_lng.dart", "internationalization.dart"].map(|f| format!("import '{}'", names.support_import(f)));
    let generated: Vec<&str> = support.iter().map(String::as_str).chain(["import '/app_state.dart'", "import '/app_constants.dart'", "import '/custom_code/widgets/index.dart'", "import '/custom_code/actions/index.dart'", "import '/backend/schema/structs/", "import '/backend/schema/enums/enums.dart'", "import '/custom_code/ff_uploaded_file.dart'", "import '/library_values.dart'"]).collect();
    let l = line.trim_start();
    // Another custom code file (`import '../widgets/circulat_indicator.dart' as custom_widgets;`): the export writes it.
    if ["import '/custom_code/", "import '../widgets/", "import '../actions/", "import '../functions/"].iter().any(|p| l.starts_with(p)) { return false; }
    // google_fonts stays: every export depends on it (the theme's fonts, codegen::theme), and a custom widget naming
    // GoogleFonts didn't compile without its import (Smart Utilities Pack, Content Creator Toolkit).
    ((l.starts_with("import '/") || l.starts_with("import '../")) && (!generated.iter().any(|g| l.starts_with(g)) || l.contains("/structs/index.dart"))) || l.starts_with("import 'package:timeago/")
}
/// For each line of `exported_source(names, source)`, the line of `source` it comes from (1-based): an error the
/// analyzer finds in the exported file is shown at its line in the editor. `source` is the code in the export's style
/// (`exported_custom_code`, which keeps the lines).
pub fn exported_lines(names: &crate::codegen::Names, source: &str) -> Vec<usize> {
    source.split_inclusive('\n').enumerate().filter(|(_, line)| !unresolved_import(names, line)).map(|(i, _)| i + 1).collect()
}

/// For each line of `exported` (the custom code file as the export wrote it, 1-based), the line of `code` (the file in
/// export, `exported_custom_code`) it comes from: the export leaves out some imports, removes
/// the unused ones, adds those of the files it splits and says some lines another way (codegen::standard). A line
/// found again within the next lines is that one; one that isn't is a line added (when the next one is the line
/// expected) or said another way.
pub fn line_origins(code: &str, exported: &str) -> Vec<usize> {
    let code: Vec<&str> = code.lines().map(str::trim).collect();
    let exported: Vec<&str> = exported.lines().map(str::trim).collect();
    let mut out = Vec::with_capacity(exported.len());
    let mut next = 0;
    for (i, line) in exported.iter().enumerate() {
        let window = &code[next.min(code.len())..(next + 60).min(code.len())];
        match window.iter().position(|c| c == line) {
            Some(k) => { out.push(next + k + 1); next += k + 1; }
            None if exported.get(i + 1).is_some_and(|after| code.get(next) == Some(after)) => out.push(next.max(1)),
            None => { out.push((next + 1).min(code.len().max(1))); next += 1; }
        }
    }
    out
}

/// A custom code file's Dart as the export says it, line for line: the project's custom code says the standard names
/// (codegen::custom_rewrite), and what is left over is said in them (`codegen::standard::custom_code`).
pub fn exported_custom_code(project: &Project, source: &str) -> String {
    crate::codegen::standard::custom_code(project, source)
}

/// The imports custom code needs that its own lines don't give (an import's code: FlutterFlow writes every function in
/// one file, custom_functions.dart, under the same imports, and an action or a widget under its automatic imports,
/// which export `Uint8List`, `DocumentReference`, `FFUploadedFile`…): the ones its code uses, and for a function the
/// other functions (`index.dart`), which it may call (Autocomplete's parseValue and parsePartialArray, thetrailmix's
/// getLimit). Without them `json`, `math`, `Uint8List`, the structs, the enums and the documents were undefined.
fn custom_imports(project: &Project, file: &SourceFile, text: &str) -> String {
    let word = |w: &str| text.match_indices(w).any(|(i, _)| {
        let before = text[..i].chars().next_back();
        let after = text[i + w.len()..].chars().next();
        !before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.') && !after.is_some_and(|c| c.is_alphanumeric() || c == '_')
    });
    let any = |words: &[&str]| words.iter().any(|w| word(w));
    let names = &crate::codegen::Names::STANDARD;
    let function = file.category == "Functions";
    let mut wanted: Vec<String> = vec![];
    if any(&["json", "jsonEncode", "jsonDecode", "utf8", "base64", "base64Encode", "base64Decode"]) { wanted.push("import 'dart:convert';".into()); }
    if text.contains("math.") { wanted.push("import 'dart:math' as math;".into()); }
    if any(&["Uint8List", "ByteData", "Int32List", "Float64List"]) { wanted.push("import 'dart:typed_data';".into()); }
    if any(&["Timer", "Completer", "StreamSubscription", "StreamController"]) { wanted.push("import 'dart:async';".into()); }
    if function { wanted.push("import 'package:flutter/material.dart';".into()); }
    if any(&["DateFormat", "NumberFormat"]) { wanted.push("import 'package:intl/intl.dart';".into()); }
    // package:collection's extensions and equalities, which FlutterFlow's automatic imports give its custom code
    // (Kumquat's PopupMenu: `values.mapIndexed`).
    let extension = |m: &str| text.contains(&format!(".{m}("));
    if ["mapIndexed", "forEachIndexed", "whereIndexed", "expandIndexed", "firstWhereOrNull", "lastWhereOrNull", "singleWhereOrNull", "sortedBy", "sortedByCompare", "groupListsBy", "groupFoldBy", "whereNotIndexed", "slices", "splitBefore", "splitAfter"].iter().any(|m| extension(m))
        || any(&["ListEquality", "DeepCollectionEquality", "MapEquality", "SetEquality", "IterableEquality", "PriorityQueue", "HeapPriorityQueue", "groupBy", "mergeSort", "lowerBound", "binarySearch"]) {
        wanted.push("import 'package:collection/collection.dart';".into());
    }
    // What FlutterFlow's util file gives through Flutter's services and material.dart doesn't (a phone field's
    // TextInputFormatter, the clipboard).
    if any(&["TextInputFormatter", "FilteringTextInputFormatter", "LengthLimitingTextInputFormatter", "Clipboard", "ClipboardData", "HapticFeedback",
        "SystemChrome", "SystemUiOverlayStyle", "DeviceOrientation", "MethodChannel", "EventChannel", "PlatformException", "rootBundle", "LogicalKeyboardKey", "SystemNavigator", "SystemSound"]) {
        wanted.push("import 'package:flutter/services.dart';".into());
    }
    let firestore = crate::project_settings::detected_dependencies(project).iter().any(|d| d.name == "cloud_firestore");
    if firestore && any(&["DocumentReference", "FirebaseFirestore", "Timestamp", "DocumentSnapshot", "QuerySnapshot", "FieldValue", "GeoPoint", "SetOptions"]) {
        wanted.push("import 'package:cloud_firestore/cloud_firestore.dart';".into());
    }
    if word("LatLng") { wanted.push(format!("import '{}';", names.support_import("lat_lng.dart"))); }
    if word("FFUploadedFile") && !text.contains("class FFUploadedFile") { wanted.push(format!("import '{UPLOADED_FILE_IMPORT}';")); }
    for d in project.data_types.iter().filter(|d| word(&format!("{}Struct", crate::codegen::pascal(&d.name)))) {
        wanted.push(format!("import '/backend/schema/structs/{}_struct.dart';", crate::codegen::snake(&d.name)));
    }
    if project.enums.iter().any(|e| word(&crate::codegen::pascal(&e.name))) { wanted.push("import '/backend/schema/enums/enums.dart';".into()); }
    // The records of the project's collections (`List<ProductsRecord>`) and the rows of its Supabase tables
    // (`ProductsRow`), as FlutterFlow's automatic imports give them (ElectroStock's exportProductsToCSV).
    if crate::action_exports::uses_records(project) && project.collections.iter().any(|c| word(&crate::action_exports::record_class(&c.name))) {
        wanted.push("import '/backend/backend.dart';".into());
    }
    if project.data_types.iter().any(|t| t.folder == "Supabase" && (word(&format!("{}Row", crate::codegen::pascal(&t.name))) || word(&format!("{}Table", crate::codegen::pascal(&t.name))))) {
        wanted.push("import '/backend/supabase/supabase.dart';".into());
    }
    // The util file's helpers FlutterFlow's custom code calls (`dateTimeFormat`, `launchURL`: Voyago's date pickers).
    if any(&["dateTimeFormat", "launchURL", "showSnackbar", "isMobileWidth", "responsiveVisibility", "getCurrentTimestamp", "safeSetState"]) {
        wanted.push(format!("import '{}';", names.support_import(names.util_file)));
    }
    // A component or page the code builds (`Sonner(…)`, Aumadi's customSonner): its file.
    if !function {
        for c in &project.components {
            let class = names.component_class(&c.name);
            if text.contains(&format!("{class}(")) && word(&class) && !text.contains(&format!("class {class} ")) { wanted.push(format!("import '/{}';", names.component_path(&c.name))); }
        }
        for page in &project.pages {
            let class = names.page_class(&page.name);
            if (text.contains(&format!("{class}(")) || text.contains(&format!("{class}.route"))) && word(&class) && !text.contains(&format!("class {class} ")) { wanted.push(format!("import '/{}';", names.page_path(&page.name))); }
        }
    }
    if function {
        let mut others = project.custom_code.iter().filter(|f| f.category == "Functions" && f.name != file.name && exportable(f, &project.custom_code));
        if others.any(|f| text.contains(&format!("{}(", f.name)) && word(&f.name)) { wanted.push("import 'index.dart';".into()); }
    }
    // A package or a file imported already (by another path, or with a prefix) isn't again.
    let target = |line: &str| line.split('\'').nth(1).map(str::to_string).unwrap_or_default();
    let have: Vec<String> = text.lines().filter(|l| l.trim_start().starts_with("import ")).map(|l| target(l.trim())).collect();
    let lines: String = wanted.into_iter().filter(|l| !have.contains(&target(l))).map(|l| l + "\n").collect();
    if lines.is_empty() { lines } else { lines + "\n" }
}

/// The top-level types a code file declares (`class GroqModelRegistry`, `enum MessageRole`, `mixin`, `typedef`,
/// `extension type`).
fn declared_types(source: &str) -> Vec<String> {
    let mut out = vec![];
    for line in source.lines().filter(|l| !l.starts_with(char::is_whitespace)) {
        let mut words = line.split(|c: char| !(c.is_alphanumeric() || c == '_')).filter(|w| !w.is_empty());
        let mut kind = false;
        for w in words.by_ref() {
            match w {
                "abstract" | "sealed" | "final" | "base" | "interface" if !kind => continue,
                "class" | "enum" | "mixin" | "typedef" | "type" => { kind = true; continue }
                "extension" => { kind = true; continue }
                name if kind => { if name.starts_with(|c: char| c.is_ascii_uppercase()) { out.push(name.to_string()) } break }
                _ => break,
            }
        }
    }
    out
}

/// The code files (« Add Code File ») imported by the generated files that name their classes (a page calling
/// `GroqModelRegistry.getMultiModalModels()`, a component's parameter of custom class `Message`), as FlutterFlow imports
/// them into its generated code. A class named like a page or a component is that page's or component's there.
pub fn import_code_files(project: &Project, files: &mut [crate::codegen::CodeFile]) {
    let names = &crate::codegen::Names::STANDARD;
    let taken: std::collections::HashSet<String> = project.pages.iter().map(|p| names.page_class(&p.name))
        .chain(project.components.iter().map(|c| names.component_class(&c.name))).collect();
    let code: Vec<(String, Vec<String>)> = project.custom_code.iter().filter(|f| f.category == CODE_FILES && exportable(f, &project.custom_code))
        .map(|f| (source_path(f), declared_types(&f.source).into_iter().filter(|n| !taken.contains(n)).collect::<Vec<_>>()))
        .filter(|(_, types)| !types.is_empty()).collect();
    if code.is_empty() { return }
    for file in files.iter_mut().filter(|f| f.path.ends_with(".dart") && f.path.starts_with("lib/") && !f.path.starts_with("lib/custom_code/")) {
        let text = &file.text;
        let word = |w: &str| text.match_indices(w).any(|(i, _)| {
            let before = text[..i].chars().next_back();
            let after = text[i + w.len()..].chars().next();
            !before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.') && !after.is_some_and(|c| c.is_alphanumeric() || c == '_')
        });
        let imports: String = code.iter().filter(|(path, types)| types.iter().any(|t| word(t)) && !text.contains(&format!("'/{}'", path.trim_start_matches("lib/"))))
            .map(|(path, _)| format!("import '/{}';\n", path.trim_start_matches("lib/"))).collect();
        if imports.is_empty() { continue }
        let at = file.text.find("import ").unwrap_or(0);
        file.text.insert_str(at, &imports);
    }
}

/// FlutterFlow's `FFUploadedFile` for the custom code naming it (its automatic imports give it): a file's name and
/// bytes, as FlutterFlow's uploaded_file.dart declares it (dkCS « Legacy »'s convertAudioPathToUploadedFile).
const UPLOADED_FILE_IMPORT: &str = "/custom_code/ff_uploaded_file.dart";
const UPLOADED_FILE: &str = "import 'dart:typed_data';\n\nclass FFUploadedFile {\n  const FFUploadedFile({this.name, this.bytes, this.height, this.width, this.blurHash});\n\n  final String? name;\n  final Uint8List? bytes;\n  final double? height;\n  final double? width;\n  final String? blurHash;\n}\n";

pub fn export_files(project: &Project) -> Vec<crate::codegen::CodeFile> {
    use crate::codegen::CodeFile;
    let mut files = vec![];
    for file in project.custom_code.iter().filter(|f| f.category != crate::online_actions::EDGE) {
        if exportable(file, &project.custom_code) {
            // A Cloud Function is JavaScript: as it is.
            let text = if crate::codegen::custom_rewrite::is_dart(file) { exported_custom_code(project, &file.source) } else { file.source.clone() };
            let text = if crate::codegen::custom_rewrite::is_dart(file) { rooted_imports(&source_path(file), &text) } else { text };
            // The imports it needs, after the original's that don't resolve are left out (`exported_source`): those
            // name the export's own files (its records, components, pages), which that filter takes for the original's.
            let text = if crate::codegen::custom_rewrite::is_dart(file) { custom_imports(project, file, &text) + &exported_source(&crate::codegen::Names::STANDARD, &text) } else { exported_source(&crate::codegen::Names::STANDARD, &text) };
            files.push(CodeFile { path: source_path(file), text });
        }
    }
    // FFUploadedFile, for the custom code naming it without declaring it (`custom_imports`).
    let uploaded = project.custom_code.iter().filter(|f| exportable(f, &project.custom_code) && crate::codegen::custom_rewrite::is_dart(f))
        .any(|f| f.source.contains("FFUploadedFile") && !f.source.contains("class FFUploadedFile"));
    if uploaded { files.push(CodeFile { path: format!("lib{UPLOADED_FILE_IMPORT}"), text: UPLOADED_FILE.into() }); }
    for category in ["Functions", "Widgets"] {
        let exports = project
            .custom_code
            .iter()
            .filter(|f| f.category == category && exportable(f, &project.custom_code))
            .map(|f| format!("export '{}.dart';\n", crate::codegen::snake(&f.name)))
            .collect::<String>();
        {
            files.push(CodeFile {
                path: format!("lib/custom_code/{}/index.dart", category.to_lowercase()),
                text: exports,
            });
        }
    }
    let cloud = project
        .custom_code
        .iter()
        .filter(|f| {
            f.category == "Cloud Functions" && source_error(f, &project.custom_code).is_none()
        })
        .map(|f| {
            format!(
                "Object.assign(exports, require('./{}.js'));\n",
                crate::codegen::snake(&f.name)
            )
        })
        .collect::<String>();
    // The Cloud Functions the actions call (crate::action_exports: payments, push notifications, OneSignal, AI agents),
    // with their npm packages.
    let modules = crate::action_exports::function_modules(project);
    let cloud = cloud + &modules.iter().map(|m| format!("Object.assign(exports, require('./{m}.js'));\n")).collect::<String>();
    if !cloud.is_empty() || project.settings.contains_key(CLOUD_PACKAGE_KEY) {
        files.push(CodeFile {
            path: "functions/index.js".into(),
            text: cloud,
        });
        let mut package = cloud_package(project);
        if let Ok(serde_json::Value::Object(mut json)) = serde_json::from_str::<serde_json::Value>(&package) {
            let deps = crate::action_exports::function_dependencies(project);
            if !deps.is_empty() {
                let entry = json.entry("dependencies").or_insert_with(|| serde_json::json!({}));
                if let Some(map) = entry.as_object_mut() {
                    for (name, version) in deps {
                        map.entry(name.to_string()).or_insert_with(|| version.into());
                    }
                }
                package = serde_json::to_string_pretty(&json).unwrap_or(package) + "\n";
            }
        }
        files.push(CodeFile { path: "functions/package.json".into(), text: package });
    }
    if !project.collections.is_empty() {
        files.push(CodeFile {
            path: "lib/backend/schema/firestore_schema.json".into(),
            text: serde_json::to_string_pretty(&project.collections).unwrap_or_default(),
        });
    }
    files
}

#[cfg(test)]
mod tests {
    #[test]
    fn relative_imports_are_said_from_lib() {
        let widget = "import '../../../custom_code/intl_phone_field.dart';\nimport 'package:flutter/material.dart';\n  import '../actions/x.dart' as a;\n";
        assert_eq!(super::rooted_imports("lib/custom_code/widgets/w.dart", widget),
            "import '/custom_code/intl_phone_field.dart';\nimport 'package:flutter/material.dart';\n  import '/custom_code/actions/x.dart' as a;\n");
        assert_eq!(super::rooted_imports("lib/custom_code/services/s.dart", "export './m.dart';\n"), "export '/custom_code/services/m.dart';\n");
        assert!(super::code_file_name_ok("providers/chat_provider.dart") && super::code_file_name_ok("ElevenLabsAudioSource.dart"));
        assert!(!super::code_file_name_ok("a.txt") && !super::code_file_name_ok("../x.dart") && !super::code_file_name_ok(".dart"));
        assert_eq!(super::declared_types("abstract class A {}\nenum MessageRole { user }\n  class Inner {}\nfinal class B {}\nvoid f() {}\n"), ["A", "MessageRole", "B"]);
    }

    /// Custom functions imported without imports (FlutterFlow writes them all in one file under the same imports): the
    /// imports their code uses, the other functions they call; a struct's enum field typed with its enum. And an action
    /// naming FlutterFlow's FFUploadedFile and Uint8List.
    #[test]
    fn imported_custom_code_gets_the_imports_it_uses() {
        use super::*;
        let mut p = Project::blank("Functions");
        p.enums.push(crate::schema::EnumDef { name: "Mode".into(), values: vec!["A".into(), "B".into()], folder: String::new() });
        let mut field = crate::model::Variable::new("mode", crate::model::VarType::Enum, "");
        field.data_type = "Mode".into();
        p.data_types.push(crate::model::DataType { name: "item".into(), fields: vec![field], folder: String::new() });
        p.custom_code.push(SourceFile { name: "first".into(), category: "Functions".into(), return_type: "String".into(),
            source: "String first(String s) {\n  final m = Mode.A;\n  return jsonEncode([second(s).mode?.name, m.name, math.max(1, 2)]);\n}\n".into(), ..Default::default() });
        p.custom_code.push(SourceFile { name: "second".into(), category: "Functions".into(), return_type: "String".into(),
            source: "ItemStruct second(String s) {\n  return ItemStruct(mode: Mode.B);\n}\n".into(), ..Default::default() });
        p.custom_code.push(SourceFile { name: "toFile".into(), category: "Actions".into(), return_type: "void".into(),
            source: "Future<FFUploadedFile?> toFile(String path) async {\n  Uint8List? bytes;\n  return FFUploadedFile(name: path, bytes: bytes);\n}\n".into(), ..Default::default() });
        let files = crate::codegen::all_files(&p);
        let text = |path: &str| files.iter().find(|f| f.path == path).map(|f| f.text.clone()).unwrap_or_else(|| panic!("{path}: {:?}", files.iter().map(|f| &f.path).collect::<Vec<_>>()));
        let first = text("lib/custom_code/functions/first.dart");
        for line in ["import 'dart:convert';", "import 'dart:math' as math;", "import '/backend/schema/enums/enums.dart';", "import 'index.dart';"] { assert!(first.contains(line), "{line}\n{first}"); }
        assert!(text("lib/custom_code/functions/second.dart").contains("import '/backend/schema/structs/item_struct.dart';"));
        let item = text("lib/backend/schema/structs/item_struct.dart");
        assert!(item.contains("Mode? mode;") && item.contains("deserializeEnum<Mode>") && item.contains("mode?.serialize()"), "{item}");
        let action = text("lib/custom_code/actions/to_file.dart");
        assert!(action.contains("import 'dart:typed_data';") && action.contains("import '/custom_code/ff_uploaded_file.dart';"), "{action}");
        assert!(text("lib/custom_code/ff_uploaded_file.dart").contains("class FFUploadedFile {"));
    }

    #[test]
    fn cloud_package_edits_are_persisted_and_invalid_json_blocks_export() {
        use super::*;
        let mut project = Project::blank("Cloud package");
        let package = "{\"name\":\"functions\",\"dependencies\":{\"firebase-functions\":\"6.0.0\"}}";
        project.settings.insert(CLOUD_PACKAGE_KEY.into(), package.into());
        let restored: Project = serde_json::from_str(&serde_json::to_string(&project).unwrap()).unwrap();
        assert_eq!(cloud_package(&restored), package);
        assert!(cloud_package_error(&restored).is_none());
        assert_eq!(crate::codegen::all_files(&restored).into_iter().find(|file| file.path == "functions/package.json").unwrap().text, package);
        project.settings.insert(CLOUD_PACKAGE_KEY.into(), "{".into());
        assert!(cloud_package_error(&project).is_some());
        let destination = std::env::temp_dir().join(format!("invalid-cloud-package-{}", crate::model::new_id()));
        assert!(crate::codegen::export(&project, &destination).is_err());
        assert!(!destination.exists());
    }

    use super::*;

    #[test]
    fn export_cloud_runtime_fixtures_for_browser() {
        let mut project = Project::blank("Cloud mechanics");
        let mut fixtures = Vec::new();
        for (ty, value) in [("String", serde_json::json!("")), ("bool", serde_json::json!(false)),
            ("int", serde_json::json!(0)), ("double", serde_json::json!(0.0)), ("JSON", serde_json::json!({}))] {
            for is_list in [false, true] {
                let mut file = SourceFile { name: format!("probe{}", fixtures.len()), category: "Cloud Functions".into(),
                    return_type: ty.into(), return_list: is_list, include_context: false,
                    parameters: vec![crate::custom::Parameter { name: "message".into(), ..Default::default() }], ..Default::default() };
                file.source = cloud_boilerplate(&file);
                fixtures.push(serde_json::json!({"name": file.name, "expected": if is_list { serde_json::json!([value.clone()]) } else { value.clone() }, "region": null, "options": {}, "auth": false}));
                project.custom_code.push(file);
            }
        }
        for (region, project_region, configured) in [("", "", false), ("", "europe-west3", false), ("us-east1", "europe-west3", true)] {
            let mut file = SourceFile { name: format!("probe{}", fixtures.len()), category: "Cloud Functions".into(),
                return_type: "String".into(), include_context: false, ..Default::default() };
            file.cloud.region = region.into();
            if configured { file.cloud.memory = "256MiB".into(); file.cloud.timeout_seconds = 90; file.cloud.require_authentication = true; }
            file.source = cloud_boilerplate_with_region(&file, project_region);
            let selected = if region.is_empty() { project_region } else { region };
            fixtures.push(serde_json::json!({"name": file.name, "expected": "", "region": if selected.is_empty() { None } else { Some(selected) },
                "options": if configured { serde_json::json!({"memory":"256MB", "timeoutSeconds":90}) } else { serde_json::json!({}) }, "auth": configured}));
            project.custom_code.push(file);
        }
        let files = export_files(&project);
        for (fixture, source) in fixtures.iter_mut().zip(&project.custom_code) {
            let exported = files.iter().find(|file| file.path == source_path(source)).unwrap();
            fixture["source"] = exported.text.clone().into();
        }
        let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/left-pages-deep");
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join("cloud-fixtures.json"), serde_json::to_string_pretty(&fixtures).unwrap()).unwrap();
        assert_eq!(fixtures.len(), 13);
    }

    #[test]
    fn edited_actions_export_without_duplicate_stubs() {
        let mut p = Project::blank("Code");
        let source = SourceFile {
            name: "premiumCheck".into(),
            source: "Future<dynamic> premiumCheck(context) async => true;".into(),
            ..Default::default()
        };
        p.custom_code.push(source.clone());
        let files = crate::codegen::all_files(&p);
        assert_eq!(
            files
                .iter()
                .find(|f| f.path == source_path(&source))
                .unwrap()
                .text,
            source.source
        );
        let index = &files
            .iter()
            .find(|f| f.path == "lib/custom_code/actions/index.dart")
            .unwrap()
            .text;
        assert!(index.contains("export 'premium_check.dart';"));
        assert!(!index.contains("Future<dynamic> premiumCheck"));
    }

    #[test]
    fn invalid_paths_and_normalized_collisions_are_rejected() {
        let bad = SourceFile {
            name: "../index".into(),
            ..Default::default()
        };
        assert!(source_error(&bad, &[bad.clone()]).is_some());
        let a = SourceFile {
            name: "myAction".into(),
            ..Default::default()
        };
        let b = SourceFile {
            name: "my_action".into(),
            ..Default::default()
        };
        assert!(source_error(&a, &[a.clone(), b]).is_some());
        assert_eq!(
            rename_identifier("myAction(myActionValue)", "myAction", "copyAction"),
            "copyAction(myActionValue)"
        );
        assert_eq!(
            rename_identifier(
                "// myAction\nmyAction('myAction') /* myAction */",
                "myAction",
                "copyAction"
            ),
            "// myAction\ncopyAction('myAction') /* myAction */"
        );
        assert_eq!(rename_identifier("a()", "", "copy"), "a()");
    }
}

const CREATE_COLLECTION: &str = "create_collection_dialog";
const CREATE_COLLECTION_ERROR: &str = "create_collection_error";
const FIRESTORE_SETTINGS: &str = "firestore_settings_view";

pub fn collections_list(app: &mut FlowApp, ui: &mut Ui) {
    let add = crate::workspace::nav_header_tip(ui, "Firestore", "Add new collection");
    if add.clicked() {
        ui.ctx().data_mut(|d| {
            d.insert_temp(egui::Id::new(CREATE_COLLECTION), (String::new(), false, String::new()));
            d.remove::<String>(egui::Id::new(CREATE_COLLECTION_ERROR));
        });
    }
    let settings_rect = egui::Rect::from_min_size(add.rect.min - egui::vec2(36.0, 0.0), egui::vec2(28.0, 32.0));
    let gear = ui.put(settings_rect, egui::Button::new(RichText::new("\u{f36e}").family(egui::FontFamily::Name("material".into())).size(18.0)).frame(false));
    crate::setup_kit::hover_tip(ui, &gear, "Firestore Settings");
    if gear.clicked() { ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(FIRESTORE_SETTINGS), true)); }
    create_collection_dialog(app, ui.ctx());
    crate::left::search_box(ui, &mut app.schema.collection_query, "Search collections...");
    ui.add_space(8.0);
    for (i, collection) in app.project.collections.iter().enumerate().filter(|(_, c)| c.name.to_lowercase().contains(&app.schema.collection_query.to_lowercase())) {
        if ui.add_sized([ui.available_width(), 30.0], egui::Button::new(&collection.name).selected(app.schema.collection_sel == i)).clicked() {
            app.schema.collection_sel = i;
            ui.ctx().data_mut(|d| d.remove::<bool>(egui::Id::new(FIRESTORE_SETTINGS)));
        }
    }
}

/// "Create Collection" (panels/06-firestore/01-plus).
fn create_collection_dialog(app: &mut FlowApp, ctx: &egui::Context) {
    let key = egui::Id::new(CREATE_COLLECTION);
    let Some((mut name, mut sub, mut description)) = ctx.data(|d| d.get_temp::<(String, bool, String)>(key)) else { return };
    let error_id = egui::Id::new(CREATE_COLLECTION_ERROR);
    let current_error = ctx.data(|d| d.get_temp::<String>(error_id));
    let mut new_error = None;
    let mut done = None;
    let frame = egui::Frame::new().fill(crate::app::PANEL).stroke(egui::Stroke::new(1.0, crate::app::BORDER)).corner_radius(12).inner_margin(egui::Margin::same(22));
    egui::Modal::new(egui::Id::new("create_collection_modal")).frame(frame).show(ctx, |ui| {
        // The original's dialog is 480 wide and 405 high (panels/06-firestore/01-plus: 511..988, 471..876).
        ui.set_width(436.0);
        ui.label(RichText::new("Create Collection").strong().size(15.0));
        ui.add_space(12.0);
        // An info box, as in panels/06-firestore/01-plus.
        egui::Frame::new().fill(crate::app::PANEL2).stroke(egui::Stroke::new(1.0, crate::app::ACCENT.gamma_multiply(0.4))).corner_radius(6).inner_margin(egui::Margin::symmetric(10, 10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("ⓘ  This name should exactly match your collection name in\n     Firestore.").color(crate::app::TEXT));
        });
        ui.add_space(14.0);
        ui.label(RichText::new("Collection Name").strong());
        let field = ui.add_sized([ui.available_width(), 32.0], egui::TextEdit::singleline(&mut name).hint_text("collection_name"));
        if ui.memory(|m| m.focused().is_none()) { field.request_focus(); }
        if let Some(error) = &current_error { ui.label(RichText::new(error).color(RED)); }
        ui.add_space(8.0);
        ui.horizontal(|ui| { ui.label("Is Subcollection"); ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { crate::right::toggle(ui, &mut sub); }); });
        ui.add_space(8.0);
        ui.horizontal(|ui| { ui.label(RichText::new("Description (optional)").strong()); ui.label(RichText::new("ⓘ").color(MUTED)).on_hover_text("A note for you and your team; it isn't part of Firestore."); });
        // The original's description field is 78 high (panels/06-firestore/01-plus).
        ui.add_sized([ui.available_width(), 64.0], egui::TextEdit::multiline(&mut description).hint_text("Description (optional)"));
        ui.add_space(12.0);
        ui.spacing_mut().item_spacing.x = 25.0;
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // The original's Create is the full accent, even on the empty field; clicking it reports the name.
            if ui.add(egui::Button::new(RichText::new("Create").color(egui::Color32::WHITE)).fill(crate::app::ACCENT).corner_radius(8).min_size(vec2(81.0, 30.0))).clicked() {
                if name.trim().is_empty() { new_error = Some("Enter a collection name.".to_string()); }
                else if app.project.collections.iter().any(|c| c.name == name.trim()) { new_error = Some("A collection with this name already exists.".to_string()); }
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
            if sub { app.project.setup().settings.insert(format!("collection.{name}.subcollection"), "true".into()); }
            if !description.trim().is_empty() { app.project.setup().settings.insert(format!("collection.{name}.description"), description.trim().to_string()); }
            app.project.setup().collections.push(DataType { name, fields: vec![], folder: String::new() });
            app.schema.collection_sel = app.project.collections.len() - 1;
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
fn firestore_settings(app: &mut FlowApp, ui: &mut Ui) {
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
            ui.painter().circle_filled(rect.center(), 14.0, crate::app::BG);
            ui.painter().circle_stroke(rect.center(), 14.0, Stroke::new(1.5, if step == 0 { crate::app::ACCENT } else { crate::app::BORDER }));
            if step == 0 { firebase_flame(ui, rect.center(), 15.0); }
            else { ui.painter().text(rect.center(), Align2::CENTER_CENTER, crate::nav_icons::glyph("person_outline"), crate::nav_icons::font(15.0), MUTED); }
            ui.add_space(17.0);
            ui.vertical(|ui| {
                ui.label(RichText::new(title).strong());
                ui.label(RichText::new(body).color(MUTED));
                ui.add_space(7.0);
                let b = if step == 0 { egui::Button::new(RichText::new(button).color(egui::Color32::WHITE)).fill(crate::app::ACCENT) } else { egui::Button::new(button) };
                if ui.add(b.corner_radius(8).min_size(vec2(0.0, 28.0))).clicked() {
                    if let Some(index) = crate::settings::SECTIONS.iter().position(|s| s.name == section) {
                        app.left = LeftTab::Settings;
                        app.schema.settings_sel = index;
                    }
                }
            });
        });
        ui.add_space(if step == 0 { 22.0 } else { 18.0 });
    }
    // The two steps' link, drawn between the circles (the original's line at x 424, from 171 to 274).
    if let [first, second] = circles.as_slice() {
        let x = first.center().x;
        ui.painter().line_segment([pos2(x, first.bottom() + 1.0), pos2(x, second.top() - 1.0)], Stroke::new(1.0, crate::app::BORDER));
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

pub fn collection_editor(app: &mut FlowApp, ui: &mut Ui) {
    if ui.ctx().data(|d| d.get_temp::<bool>(egui::Id::new(FIRESTORE_SETTINGS)).unwrap_or(false)) {
        firestore_settings(app, ui);
        return;
    }
    if app.project.collections.is_empty() {
        // The original's block: picture from 505 to 705, title at 734, two lines at 760/780, button at 820
        // (panels/06-firestore/00-page, 1600 × 1000 window).
        let area = ui.available_rect_before_wrap();
        let c = area.center();
        let top = c.y - 172.0;
        firestore_empty_illustration(ui, Rect::from_min_size(pos2(c.x - 160.0, top), vec2(320.0, 200.0)));
        let font = |size: f32, bold: bool| FontId::new(size, FontFamily::Name(if bold { "storyboard-bold" } else { "storyboard" }.into()));
        ui.painter().text(pos2(c.x, top + 229.0), Align2::CENTER_CENTER, "No Collections Created", font(15.0, true), crate::app::TEXT);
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
    let names = app
        .project
        .data_types
        .iter()
        .map(|d| d.name.clone())
        .collect::<Vec<_>>();
    let i = app
        .schema
        .collection_sel
        .min(app.project.collections.len() - 1);
    let collection = &mut app.project.setup().collections[i];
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
                    if crate::left::var_row(ui, field, false, false, &names) {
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
        app.project.setup().collections.remove(i);
        app.schema.collection_sel = 0;
    }
}
