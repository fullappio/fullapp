//! The rest of the left rail, as the original has it: Data Schema (Data Types and Enums), App Values (App State
//! and Environment Values), API Calls, App Events, AI Agents and Test Pilot. Texts, limits and rules come from
//! the original's program (see MECHANICS.md, "Left rail sections").

pub use fullapp_build_core::editor::data::schema::*;
use crate::studio::*;
use crate::core::model::*;
use egui::{vec2, Color32, RichText, Stroke, Ui};
use std::sync::{Arc, Mutex};
use crate::editor::Editor;


#[derive(Default)]
pub struct SchemaUi {
    pub api_open: Option<usize>,
    pub api_tab: usize,
    pub api_query: String,
    pub api_result: Arc<Mutex<ApiResult>>,
    pub group_open: Option<usize>,
    pub event_sel: usize,
    pub event_query: String,
    pub event_delete: Option<usize>,
    pub agent_open: Option<usize>,
    pub test_sel: Option<(usize, usize)>,
    /// Groups, project parameters, run history, legacy automated tests.
    pub pilot_page: usize,
    pub pilot_group: usize,
    pub theme_editor: Option<crate::core::model::WidgetTheme>,
    pub theme_preview_dark: bool,
    pub enum_sel: usize,
    pub schema_tab: usize,
    pub schema_query: String,
    pub values_tab: usize,
    pub values_search: String,
    pub theme_search: String,
    pub theme_dark: bool,
    pub collection_sel: usize,
    pub collection_query: String,
    pub code_sel: usize,
    pub code_search: String,
    pub code_tab: usize,
    pub cloud_package_open: bool,
    pub code_return: Option<crate::action::FlowEditor>,
    /// "New Folder Name..." being typed in the Data Schema.
    pub new_folder: Option<String>,
    /// Selected section of the App Settings page.
    pub settings_sel: usize,
    pub settings_search: String,
    pub settings_tabs: std::collections::HashMap<String, usize>,
    pub walkthrough_preview: usize,
    pub skills: crate::ai::skills::SkillsUi,
    pub selected_type: usize,
    pub theme_tab: usize,
}

// ---------------------------------------------------------------- small widgets

pub(crate) fn tabs(ui: &mut Ui, sel: &mut usize, names: &[&str]) {
    ui.horizontal(|ui| {
        for (i, n) in names.iter().enumerate() {
            let on = *sel == i;
            let b = egui::Button::new(RichText::new(*n).size(12.5).color(if on { Color32::WHITE } else { TEXT })).fill(if on { ACCENT } else { PANEL2 }).corner_radius(6.0);
            if ui.add(b).clicked() {
                *sel = i;
            }
        }
    });
    ui.add_space(6.0);
}

pub(crate) fn boxed(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new().fill(PANEL2).stroke(Stroke::new(1.0, BORDER)).corner_radius(8).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
}

pub(crate) fn error_text(ui: &mut Ui, e: &str) {
    ui.label(RichText::new(format!("⚠ {e}")).color(RED).size(12.0));
}

/// Rows of key / value pairs with delete buttons and an add button.
pub(crate) fn kv_rows(ui: &mut Ui, rows: &mut Vec<KeyValue>, key_hint: &str, value_hint: &str, add: &str) {
    let mut del = None;
    for (i, r) in rows.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut r.key).hint_text(key_hint).desired_width((ui.available_width() * 0.35).clamp(70.0, 140.0)));
            ui.add(egui::TextEdit::singleline(&mut r.value).hint_text(value_hint).desired_width((ui.available_width() - 44.0).max(60.0)));
            if ui.small_button("🗑").clicked() {
                del = Some(i);
            }
        });
    }
    if let Some(i) = del {
        rows.remove(i);
    }
    if ui.small_button(add).clicked() {
        rows.push(KeyValue::default());
    }
}

pub(crate) fn type_combo(ui: &mut Ui, id: impl std::hash::Hash, ty: &mut VarType) {
    egui::ComboBox::from_id_salt(id).width(96.0).selected_text(ty.label()).show_ui(ui, |ui| {
        for t in VarType::ALL {
            ui.selectable_value(ty, t, t.label());
        }
    });
}

// ---------------------------------------------------------------- Data Schema

/// "Data Schema" (0x3ec49b0): Data Types and Enums.
pub fn data_schema(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    ui.label(RichText::new("Data Schema").strong().size(15.0).color(TEXT));
    ui.add_space(4.0);
    let mut t = schema.schema_tab;
    tabs(ui, &mut t, &["Data Types", "Enums"]);
    schema.schema_tab = t;
    if t == 0 {
        crate::editor::left::data_types(schema, editor, ui);
    } else {
        enums(schema, editor, ui);
    }
}

/// The selected enum's name and values (the original's enums_view).
pub fn enum_editor(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    let project = editor.project.scope();
    if project.enums.is_empty() {
        ui.add_space((ui.available_height() / 2.0 - 150.0).max(20.0));
        ui.vertical_centered(|ui| {
            let path = &*crate::repo::root().join("asset/empty-enums-reference.png").to_string_lossy().into_owned();
            let (rect, _) = ui.allocate_exact_size(vec2(238.0, 200.0), egui::Sense::hover());
            crate::render::media::paint(ui.painter(), path, rect, ImageFit::Contain, 0.0);
            ui.label(RichText::new("No Enums Created").family(egui::FontFamily::Name("storyboard-bold".into())).size(15.0));
            ui.add_space(18.0);
            if ui.add(egui::Button::new("+ Create New Enum").fill(ACCENT).min_size(vec2(170.0, 32.0))).clicked() {
                project.enums.push(EnumDef { name: "Status1".into(), ..Default::default() });
                schema.enum_sel = 0;
            }
        });
        return;
    }
    let i = schema.enum_sel.min(project.enums.len() - 1);
    enum_body(ui, project, schema, i);
}

fn enums(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    let project = editor.project.scope();
    ui.horizontal(|ui| {
        ui.label(RichText::new("Enums").strong().size(14.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("+ Create").clicked() {
                let n = project.enums.len() + 1;
                project.enums.push(EnumDef { name: format!("Status{n}"), values: vec!["active".into(), "inactive".into()], ..Default::default() });
                schema.enum_sel = project.enums.len() - 1;
            }
        });
    });
    ui.label(RichText::new("A fixed set of named values, such as a status. Use them as the type of a field, an app state value or a page state value.").color(MUTED).size(12.0));
    ui.add_space(6.0);
    if project.enums.is_empty() {
        ui.label(RichText::new("No enums yet.").color(MUTED));
        return;
    }
    ui.horizontal_wrapped(|ui| {
        for (i, e) in project.enums.iter().enumerate() {
            let bad = enum_error(e, &project.enums).is_some();
            if ui.selectable_label(schema.enum_sel == i, RichText::new(&e.name).color(if bad { RED } else { TEXT })).clicked() {
                schema.enum_sel = i;
            }
        }
    });
    ui.separator();
    let i = schema.enum_sel.min(project.enums.len() - 1);
    enum_body(ui, project, schema, i);
}

fn enum_body(ui: &mut Ui, project: &mut Project, schema: &mut SchemaUi, i: usize) {
    let err = enum_error(&project.enums[i], &project.enums);
    let mut remove = false;
    {
        let e = &mut project.enums[i];
        ui.horizontal(|ui| {
            ui.label("Enum Name");
            ui.text_edit_singleline(&mut e.name);
            if ui.small_button("🗑").on_hover_text("Delete enum").clicked() {
                remove = true;
            }
        });
        if let Some(err) = &err {
            error_text(ui, err);
        }
        ui.add_space(4.0);
        ui.label(RichText::new("Values").strong().size(13.0));
        let mut del = None;
        let mut up = None;
        let n = e.values.len();
        for (k, v) in e.values.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{}", k + 1)).color(MUTED).size(12.0));
                ui.add(egui::TextEdit::singleline(v).desired_width((ui.available_width() - 90.0).max(60.0)));
                if k > 0 && ui.small_button("↑").on_hover_text("Move up").clicked() {
                    up = Some(k);
                }
                if n > 1 && ui.small_button("🗑").clicked() {
                    del = Some(k);
                }
            });
        }
        if let Some(k) = up {
            e.values.swap(k, k - 1);
        }
        if let Some(k) = del {
            e.values.remove(k);
        }
        if ui.button("+ Add Value").clicked() {
            e.values.push(format!("value{}", e.values.len() + 1));
        }
    }
    if remove {
        project.enums.remove(i);
        schema.enum_sel = 0;
    }
}

// ---------------------------------------------------------------- App Values

/// App State and Environment Values ("Environment Values", 0x4238540).
pub fn app_values(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    let mut t = schema.values_tab;
    tabs(ui, &mut t, &["App State", "Environment Values"]);
    schema.values_tab = t;
    if t == 0 {
        crate::editor::left::app_state(editor, ui);
    } else {
        env_values(editor, ui);
    }
}

pub(crate) fn env_values(editor: &mut Editor, ui: &mut Ui) {
    let project = editor.project.scope();
    let environments = crate::setting::project_setup::environment::model::environments(project);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Environment Values").strong().size(14.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("+ Add").clicked() {
                let n = project.env_values.len() + 1;
                project.env_values.push(EnvValue { name: format!("value{n}"), ..Default::default() });
            }
        });
    });
    ui.label(RichText::new("Values that change with the environment, such as an API address for Production and one for Development.").color(MUTED).size(12.0));
    ui.horizontal(|ui| {
        ui.label(RichText::new("Current environment").color(MUTED).size(12.0));
        let cur = env_name(&project.current_env).to_string();
        egui::ComboBox::from_id_salt("cur_env").selected_text(cur).show_ui(ui, |ui| {
            for e in &environments {
                ui.selectable_value(&mut project.current_env, e.to_string(), e);
            }
        });
    });
    ui.add_space(6.0);
    if project.env_values.is_empty() {
        ui.label(RichText::new("No environment values yet.").color(MUTED));
        return;
    }
    let mut del = None;
    egui::ScrollArea::vertical().id_salt("env_vals").show(ui, |ui| {
        for (i, v) in project.env_values.iter_mut().enumerate() {
            v.values.resize(environments.len(), String::new());
            boxed(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut v.name).desired_width(120.0));
                    type_combo(ui, ("env_ty", i), &mut v.ty);
                    ui.checkbox(&mut v.private, "Private").on_hover_text(
                        "Private values are excluded from the compiled application code and remain hidden from end users. However, if used in a private API call, the value may appear in the generated cloud function code.",
                    );
                    if ui.small_button("🗑").clicked() {
                        del = Some(i);
                    }
                });
                for (k, e) in environments.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(e).color(MUTED).size(12.0));
                        ui.add(egui::TextEdit::singleline(&mut v.values[k]).password(v.private).desired_width(f32::INFINITY));
                    });
                }
            });
            ui.add_space(4.0);
        }
    });
    if let Some(i) = del {
        project.env_values.remove(i);
    }
}

/// "Import API Definitions": a Swagger / OpenAPI file's paths become API calls.
fn import_api_dialog(project: &mut Project, ctx: &egui::Context) {
    let key = egui::Id::new(IMPORT_API);
    let Some(mut message) = ctx.data(|d| d.get_temp::<String>(key)) else { return };
    let mut close = false;
    let mut picked = None;
    let dropped: Vec<std::path::PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
    if let Some(path) = dropped.into_iter().next() { picked = Some(path); }
    let frame = egui::Frame::new().fill(crate::studio::PANEL).stroke(egui::Stroke::new(1.0, crate::studio::BORDER)).corner_radius(12).inner_margin(egui::Margin::same(22));
    egui::Modal::new(egui::Id::new("import_api_modal")).frame(frame).show(ctx, |ui| {
        ui.set_width(556.0);
        ui.label(RichText::new("Import API Definitions").strong().size(15.0));
        ui.add_space(4.0);
        ui.label(RichText::new("Upload a Swagger or OpenAPI file to add your first API calls.").size(13.0).color(MUTED));
        ui.add_space(8.0);
        let (zone, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 276.0), egui::Sense::hover());
        ui.painter().rect(zone, 10, egui::Color32::from_rgb(0x23, 0x28, 0x30),
            egui::Stroke::new(1.0, egui::Color32::from_rgb(0x2E, 0x33, 0x3B)), egui::StrokeKind::Inside);
        let icon_box = egui::Rect::from_center_size(zone.center() - egui::vec2(0.0, 47.0), egui::vec2(34.0, 34.0));
        ui.painter().rect(icon_box, 8, egui::Color32::from_rgb(0x16, 0x18, 0x1B),
            egui::Stroke::new(1.0, egui::Color32::from_rgb(0x2E, 0x33, 0x3B)), egui::StrokeKind::Inside);
        ui.painter().text(icon_box.center(), egui::Align2::CENTER_CENTER, "\u{e26e}",
            egui::FontId::new(20.0, egui::FontFamily::Name("material".into())), crate::studio::TEXT);
        ui.painter().text(zone.center() - egui::vec2(0.0, 4.0), egui::Align2::CENTER_CENTER, "Drag and drop your API definition", egui::FontId::new(13.0, crate::render::bold_family()), crate::studio::TEXT);
        ui.painter().text(zone.center() + egui::vec2(0.0, 29.0), egui::Align2::CENTER_CENTER, "Swagger or OpenAPI, as .json, .yaml or .yml", egui::FontId::proportional(12.5), MUTED);
        let browse = egui::Rect::from_center_size(zone.center() + egui::vec2(0.0, 59.0), egui::vec2(124.0, 30.0));
        let mut browse_job = egui::text::LayoutJob::default();
        browse_job.append("\u{e2a3}", 0.0, egui::TextFormat::simple(
            egui::FontId::new(14.0, egui::FontFamily::Name("material".into())), crate::studio::TEXT));
        browse_job.append("  Browse files", 0.0, egui::TextFormat::simple(
            egui::FontId::new(13.0, egui::FontFamily::Name("storyboard".into())), crate::studio::TEXT));
        if ui.put(browse, egui::Button::new(browse_job).corner_radius(6)).clicked() {
            picked = crate::studio::file_dialog::FileDialog::new().add_filter("API definition", &["json", "yaml", "yml"]).pick_file();
        }
        ui.add_space(14.0);
        egui::Frame::new().fill(egui::Color32::from_rgb(0x1A, 0x1D, 0x2E)).stroke(egui::Stroke::new(1.0, crate::studio::ACCENT.gamma_multiply(0.7)))
            .corner_radius(8).inner_margin(egui::Margin::symmetric(12, 9)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new("\u{e4d2}").family(egui::FontFamily::Name("material".into())).size(17.0).color(crate::studio::ACCENT_HI));
                ui.vertical(|ui| {
                    ui.label(RichText::new("Import your first API calls").strong().size(13.0));
                    ui.label(RichText::new(if message.is_empty() { "Upload a file to add its API calls to this project." } else { message.as_str() }).size(12.5).color(MUTED));
                });
            });
        });
        ui.add_space(22.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(egui::Button::new("Cancel").corner_radius(6).min_size(egui::vec2(86.0, 30.0))).clicked() { close = true; }
        });
    });
    if let Some(path) = picked {
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        // JSON or YAML, as the original reads them ("Swagger or OpenAPI, as .json, .yaml or .yml").
        match crate::editor::data::yaml_edit::to_json(&text) {
            Ok(spec) => {
                let base = spec.pointer("/servers/0/url").and_then(|v| v.as_str()).map(str::to_string)
                    .or_else(|| spec.get("host").and_then(|h| h.as_str()).map(|h| format!("https://{h}{}", spec.get("basePath").and_then(|b| b.as_str()).unwrap_or(""))))
                    .unwrap_or_default();
                let mut added = 0;
                if let Some(paths) = spec.get("paths").and_then(|p| p.as_object()) {
                    for (route, methods) in paths {
                        for (method, op) in methods.as_object().into_iter().flatten() {
                            if !["get", "post", "put", "patch", "delete"].contains(&method.as_str()) { continue; }
                            let name = op.get("operationId").and_then(|o| o.as_str()).map(str::to_string)
                                .unwrap_or_else(|| format!("{method}{}", route.replace(['/', '{', '}', '-'], "_")));
                            project.api_calls.push(ApiCall { name, method: method.to_uppercase(), url: format!("{base}{route}"), ..Default::default() });
                            added += 1;
                        }
                    }
                }
                if added > 0 { close = true; } else { message = "No API calls were found in this file.".into(); }
            }
            Err(_) => message = "Unable to read this Swagger file. Try a valid JSON or YAML file.".into(),
        }
    }
    if close || ctx.input(|i| i.key_pressed(egui::Key::Escape)) { ctx.data_mut(|d| d.remove::<String>(key)); } else { ctx.data_mut(|d| d.insert_temp(key, message)); }
}

/// "API Calls" (0x3e2aef0): calls and API groups.
pub fn api_calls(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    let project = editor.project.scope();
    // "+" reads "Add API call or group": Create API Group, Create API Call (panels/09-api).
    let add = crate::editor::canvas::workspace::nav_header_tip(ui, "API Calls", "Add API call or group");
    egui::Popup::menu(&add).show(|ui| {
                if crate::editor::canvas::workspace::menu_item(ui, '\u{e2a3}', "Create API Group", TEXT).clicked() {
                    let n = project.api_groups.len() + 1;
                    project.api_groups.push(ApiGroup { name: format!("NewGroup{n}"), ..Default::default() });
                    schema.group_open = Some(project.api_groups.len() - 1);
                    schema.api_open = None;
                    ui.close();
                }
                if crate::editor::canvas::workspace::menu_item(ui, '\u{e050}', "Create API Call", TEXT).clicked() {
                    let n = project.api_calls.len() + 1;
                    project.api_calls.push(ApiCall { name: format!("NewApiCall{n}"), ..Default::default() });
                    schema.api_open = Some(project.api_calls.len() - 1);
                    schema.group_open = None;
                    schema.api_tab = 0;
                    ui.close();
                }
    });
    // "Import OpenAPI" left of "+" (panels/09-api/hover-import, 02-import).
    let import_rect = egui::Rect::from_min_size(add.rect.min - egui::vec2(36.0, 0.0), egui::vec2(28.0, 32.0));
    if ui.put(import_rect, egui::Button::new(RichText::new("\u{e26a}").family(egui::FontFamily::Name("material".into())).size(19.0).color(MUTED)).frame(false)).on_hover_text("Import OpenAPI").clicked() {
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(IMPORT_API), String::new()));
    }
    import_api_dialog(project, ui.ctx());
    crate::editor::left::search_box(ui, &mut schema.api_query, "Search API calls...");
    ui.add_space(6.0);
    if project.api_calls.is_empty() && project.api_groups.is_empty() {
        return;
    }
    let q = schema.api_query.to_lowercase();
    let mut action: Option<(&str, usize)> = None;
    let mut rows: Vec<(Option<usize>, usize)> = project.api_calls.iter().enumerate().filter(|(_, c)| c.group.is_empty()).map(|(i, _)| (None, i)).collect();
    for (g, grp) in project.api_groups.iter().enumerate() {
        rows.push((Some(g), usize::MAX));
        rows.extend(project.api_calls.iter().enumerate().filter(|(_, c)| c.group == grp.name).map(|(i, _)| (Some(g), i)));
    }
    for (g, i) in rows {
        if i == usize::MAX {
            let grp = &project.api_groups[g.unwrap_or(0)];
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("▤ {}", grp.name)).strong());
                ui.label(RichText::new(&grp.base_url).color(MUTED).size(11.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Edit").clicked() {
                        schema.group_open = g;
                        schema.api_open = None;
                    }
                });
            });
            continue;
        }
        let c = &project.api_calls[i];
        if !q.is_empty() && !c.name.to_lowercase().contains(&q) {
            continue;
        }
        let indent = if g.is_some() { "    " } else { "" };
        let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), egui::Sense::click());
        if schema.api_open == Some(i) || r.hovered() { ui.painter().rect_filled(rect, 5, PANEL2); }
        ui.painter().text(rect.left_center() + vec2(8.0, 0.0), egui::Align2::LEFT_CENTER, format!("{indent}{}", c.name), egui::FontId::new(13.0, egui::FontFamily::Name("storyboard".into())), if schema.api_open == Some(i) { TEXT } else { MUTED });
        ui.painter().text(rect.right_center() - vec2(5.0, 0.0), egui::Align2::RIGHT_CENTER, &c.method, egui::FontId::new(11.0, egui::FontFamily::Name("storyboard".into())), if c.method == "GET" { GREEN } else { ACCENT_HI });
        if r.clicked() {
            schema.api_open = Some(i);
            schema.group_open = None;
        }
        r.context_menu(|ui| {
            if ui.button("Duplicate").clicked() {
                action = Some(("dup", i));
            }
            if ui.button("Delete").clicked() {
                action = Some(("del", i));
            }
        });
    }
    match action {
        Some(("dup", i)) => {
            let mut c = project.api_calls[i].clone();
            c.name = format!("{}Copy", c.name);
            project.api_calls.insert(i + 1, c);
        }
        Some(("del", i)) => {
            project.api_calls.remove(i);
            schema.api_open = None;
        }
        _ => {}
    }
}

fn run_test(call: &ApiCall, group: Option<&ApiGroup>, result: &Arc<Mutex<ApiResult>>, ctx: &egui::Context) {
    let vars: Vec<(String, String)> = call.variables.iter().map(|v| (v.name.clone(), if v.test.is_empty() { v.default.clone() } else { v.test.clone() })).collect();
    let url = full_url(call, group, &vars);
    let mut args: Vec<String> = vec!["-sS".into(), "-m".into(), "30".into(), "-X".into(), call.method.clone(), "-w".into(), "\n__FF__%{http_code} %{time_total}".into()];
    let mut headers: Vec<KeyValue> = group.map(|g| g.headers.clone()).unwrap_or_default();
    headers.extend(call.headers.iter().cloned());
    let has_ct = headers.iter().any(|h| h.key.eq_ignore_ascii_case("content-type"));
    for h in headers.iter().filter(|h| !h.key.is_empty()) {
        args.push("-H".into());
        args.push(format!("{}: {}", h.key, fill_vars(&h.value, &vars)));
    }
    if !matches!(call.method.as_str(), "GET" | "HEAD") && call.body_type != "None" {
        let ct = match call.body_type.as_str() {
            "JSON" => "application/json",
            "X-WWW-FORM-URL-ENCODED" => "application/x-www-form-urlencoded",
            "Multipart" => "multipart/form-data",
            _ => "text/plain",
        };
        if !has_ct {
            args.push("-H".into());
            args.push(format!("Content-Type: {ct}"));
        }
        args.push("--data-binary".into());
        args.push(fill_vars(&call.body, &vars));
    }
    if call.method == "HEAD" {
        args.push("-I".into());
    }
    args.push(url.clone());
    *result.lock().unwrap() = ApiResult { running: true, url, ..Default::default() };
    let (result, ctx) = (result.clone(), ctx.clone());
    std::thread::spawn(move || {
        let out = std::process::Command::new("/usr/bin/curl").args(&args).output();
        let mut r = result.lock().unwrap();
        r.running = false;
        match out {
            Err(e) => r.error = format!("Could not send the request: {e}"),
            Ok(o) => {
                let text = String::from_utf8_lossy(&o.stdout).to_string();
                if let Some(pos) = text.rfind("\n__FF__") {
                    let mut it = text[pos + 7..].split_whitespace();
                    r.status = it.next().and_then(|s| s.parse().ok()).filter(|s| *s > 0);
                    r.millis = it.next().and_then(|s| s.parse::<f64>().ok()).map(|s| (s * 1000.0) as u64).unwrap_or(0);
                    r.body = text[..pos].to_string();
                } else {
                    r.body = text;
                }
                if !o.status.success() {
                    r.error = String::from_utf8_lossy(&o.stderr).trim().to_string();
                }
            }
        }
        ctx.request_repaint();
    });
}

fn define_tab(ui: &mut Ui, project: &mut Project, i: usize, tab: &mut usize) {
    let groups = project.api_groups.clone();
    let c = &mut project.api_calls[i];
    ui.label(RichText::new("API Call Name").color(MUTED));
    ui.add(egui::TextEdit::singleline(&mut c.name).desired_width(f32::INFINITY).min_size(vec2(0.0, 32.0)));
    ui.add_space(12.0);
    ui.columns(2, |cols| {
        cols[0].label(RichText::new("Method Type").color(MUTED));
        cols[0].horizontal(|ui| {
            egui::ComboBox::from_id_salt("api_method").selected_text(&c.method).width(120.0).show_ui(ui, |ui| {
                for m in API_METHODS { ui.selectable_value(&mut c.method, m.to_string(), m); }
            });
            if let Some(group) = groups.iter().find(|g| g.name == c.group) { ui.label(RichText::new(&group.base_url).color(MUTED)); }
        });
        cols[1].label(RichText::new("API Endpoint").color(MUTED));
        cols[1].add(egui::TextEdit::singleline(&mut c.url).desired_width(f32::INFINITY).min_size(vec2(0.0, 32.0)).hint_text(if c.group.is_empty() { "https://api.example.com/users/[userId]" } else { "/users/[userId]" }));
    });
    ui.add_space(18.0);
    let body = !matches!(c.method.as_str(), "GET" | "HEAD");
    let mut selected = match *tab { 1 => 2, 3 => 3, 4 => 1, _ => 0 };
    underline_tabs(ui, &mut selected, &["Headers", if body { "Body" } else { "Query Parameters" }, "Variables", "Advanced Settings"]);
    *tab = [0, 4, 1, 3][selected];
    ui.add_space(18.0);
    match selected {
        0 => { ui.label(RichText::new("Additional Headers").family(egui::FontFamily::Name("storyboard-bold".into())).size(15.0)); kv_rows(ui, &mut c.headers, "Header name", "Header value", "+ Add Header"); }
        1 if !body => { ui.label(RichText::new("Query Parameters").strong().size(15.0)); kv_rows(ui, &mut c.query, "page", "[page]", "+ Add Query Parameter"); }
        1 => {
            ui.horizontal(|ui| {
                ui.label("Body Type");
                egui::ComboBox::from_id_salt("api_body_type").selected_text(&c.body_type).show_ui(ui, |ui| {
                    for ty in BODY_TYPES { ui.selectable_value(&mut c.body_type, ty.to_string(), ty); }
                });
            });
            if c.body_type != "None" { ui.add(egui::TextEdit::multiline(&mut c.body).code_editor().desired_rows(10).desired_width(f32::INFINITY).min_size(vec2(0.0, 32.0))); }
            // Existing query parameters remain editable for requests with a body.
            if !c.query.is_empty() { egui::CollapsingHeader::new("Query Parameters").show(ui, |ui| kv_rows(ui, &mut c.query, "page", "[page]", "+ Add Query Parameter")); }
        }
        2 => variables_tab(ui, c),
        _ => advanced_api_tab(ui, c),
    }
}

pub(crate) fn underline_tabs(ui: &mut Ui, selected: &mut usize, names: &[&str]) {
    ui.horizontal(|ui| {
        for (index, name) in names.iter().enumerate() {
            let response = ui.add(egui::Button::new(RichText::new(*name).color(if *selected == index { TEXT } else { MUTED })).frame(false));
            if response.clicked() { *selected = index; }
            if *selected == index { ui.painter().hline(response.rect.x_range(), response.rect.bottom(), Stroke::new(2.0, ACCENT)); }
        }
    });
}

fn advanced_api_tab(ui: &mut Ui, call: &mut ApiCall) {
    ui.heading("Advanced Settings");
    ui.checkbox(&mut call.private, "Make Private");
    if call.private {
        ui.label(RichText::new("Private APIs require a deployed Firebase Cloud Function. This local build exports the configuration.").color(YELLOW));
    }
    ui.checkbox(&mut call.cache, "Cache API Results");
    ui.checkbox(&mut call.decode_json, "Decode Response as JSON");
    ui.checkbox(&mut call.escape, "Escape Special Characters in variables");
    ui.checkbox(&mut call.streaming, "Process Streaming Response").on_hover_text("Set to true if this endpoint is configured to return responses to a stream. This will allow API calls to define callback actions to process the response stream.");
}

fn variables_tab(ui: &mut Ui, c: &mut ApiCall) {
    ui.label(RichText::new("Variables are the values you pass when you call the API. Use them as [name].").color(MUTED).size(12.0));
    let mut del = None;
    for (k, v) in c.variables.iter_mut().enumerate() {
        boxed(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut v.name).hint_text("name").desired_width(130.0));
                type_combo(ui, ("api_var", k), &mut v.ty);
                ui.checkbox(&mut v.is_list, "Is List");
                ui.label(RichText::new("Default Value").color(MUTED).size(12.0));
                ui.add(egui::TextEdit::singleline(&mut v.default).desired_width(120.0));
                if ui.small_button("🗑").clicked() {
                    del = Some(k);
                }
            });
        });
        ui.add_space(4.0);
    }
    if let Some(k) = del {
        c.variables.remove(k);
    }
    if ui.button("+ Add Variable").clicked() {
        c.variables.push(ApiVariable { name: format!("var{}", c.variables.len() + 1), ..Default::default() });
    }
    let all = format!("{}{}{:?}{:?}", c.url, c.body, c.headers, c.query);
    let unused: Vec<String> = c.variables.iter().filter(|v| !all.contains(&format!("[{}]", v.name))).map(|v| v.name.clone()).collect();
    if !unused.is_empty() {
        ui.label(RichText::new(format!("Not used yet: {}", unused.join(", "))).color(YELLOW).size(12.0));
    }
}

fn response_tab(ui: &mut Ui, ctx: &egui::Context, project: &mut Project, i: usize, result: &Arc<Mutex<ApiResult>>) {
    let res = result.lock().unwrap().clone();
    {
        let c = &mut project.api_calls[i];
        ui.label(RichText::new("Add test values for your variables and test your API call").color(MUTED).size(12.0));
        for v in c.variables.iter_mut() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&v.name).strong());
                let hint = if v.default.is_empty() { "test value".to_string() } else { v.default.clone() };
                ui.add(egui::TextEdit::singleline(&mut v.test).hint_text(hint).desired_width(260.0));
            });
        }
    }
    let mut c = project.api_calls[i].clone();
    let mut g = project.api_groups.iter().find(|g| g.name == c.group).cloned();
    // A URL taken from an environment value ({{env.apiBaseUrl}}) is tested with the active environment's value.
    c.url = env_text(project, &c.url);
    if let Some(g) = &mut g { g.base_url = env_text(project, &g.base_url); }
    ui.horizontal(|ui| {
        if ui.add_enabled(!res.running, egui::Button::new(RichText::new("Test API Call").color(Color32::WHITE)).fill(ACCENT)).clicked() {
            run_test(&c, g.as_ref(), result, ctx);
        }
        if res.running {
            ui.spinner();
        }
        if let Some(s) = res.status {
            let col = if (200..300).contains(&s) { GREEN } else { RED };
            ui.label(RichText::new(format!("Status {s}")).color(col).strong());
            ui.label(RichText::new(format!("{} ms", res.millis)).color(MUTED));
        }
    });
    if !res.url.is_empty() {
        ui.label(RichText::new(&res.url).color(MUTED).size(11.5));
    }
    if !res.error.is_empty() {
        error_text(ui, &res.error);
    }
    let json: Option<serde_json::Value> = serde_json::from_str(res.body.trim()).ok();
    if !res.body.is_empty() {
        ui.label(RichText::new("Response").strong());
        let shown = json.as_ref().and_then(|j| serde_json::to_string_pretty(j).ok()).unwrap_or_else(|| res.body.clone());
        egui::Frame::new().fill(Color32::from_rgb(0x0B, 0x0C, 0x0E)).corner_radius(8).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("api_resp").max_height(220.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(shown.chars().take(20000).collect::<String>()).monospace().size(11.5));
            });
        });
    }
    let c = &mut project.api_calls[i];
    ui.add_space(8.0);
    ui.label(RichText::new("JSON Paths").strong());
    ui.label(RichText::new("Selected").color(MUTED).size(12.0));
    let mut del = None;
    for (k, p) in c.json_paths.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut p.key).hint_text("name").desired_width(140.0));
            ui.add(egui::TextEdit::singleline(&mut p.value).hint_text("$.data[:].name").desired_width(240.0));
            if let Some(j) = &json {
                let v = eval_path(j, &p.value).map(|v| v.to_string().chars().take(40).collect::<String>()).unwrap_or_else(|| "—".into());
                ui.label(RichText::new(v).color(MUTED).size(11.5));
            }
            if ui.small_button("🗑").clicked() {
                del = Some(k);
            }
        });
    }
    if let Some(k) = del {
        c.json_paths.remove(k);
    }
    if ui.small_button("+ Add JSON Path").clicked() {
        c.json_paths.push(kv("", "$."));
    }
    if let Some(j) = &json {
        ui.add_space(4.0);
        ui.label(RichText::new("Recommended").color(MUTED).size(12.0));
        for (path, sample) in recommend_paths(j) {
            if c.json_paths.iter().any(|p| p.value == path) {
                continue;
            }
            ui.horizontal(|ui| {
                if ui.small_button("+").on_hover_text("Add to Selected").clicked() {
                    let name = path.rsplit('.').next().unwrap_or("value").replace("[:]", "").replace(['[', ']', '$'], "");
                    c.json_paths.push(kv(if name.is_empty() { "value" } else { &name }, &path));
                }
                ui.label(RichText::new(&path).monospace().size(11.5));
                ui.label(RichText::new(sample).color(MUTED).size(11.0));
            });
        }
    }
}

/// The API call editor: Define, Variables, Response & Test.
/// The API call editor, shown in the API Calls page (the original's api_endpoint_editor_widget):
/// Define, Variables, Response & Test.
pub fn api_editor(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    let Some(i) = schema.api_open.filter(|i| *i < editor.project.api_calls.len()) else { return };
    ui.horizontal(|ui| {
        ui.label(RichText::new("Define API Call").family(egui::FontFamily::Name("storyboard-bold".into())).size(20.0));
        ui.hyperlink_to("Docs", "https://docs.flutterflow.io/resources/backend-logic/rest-api/");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let menu = ui.button("⋮");
            egui::Popup::menu(&menu).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                let groups: Vec<String> = editor.project.api_groups.iter().map(|g| g.name.clone()).collect();
                let c = &mut editor.project.scope().api_calls[i];
                ui.label("API Group");
                ui.selectable_value(&mut c.group, String::new(), "None");
                for group in groups { ui.selectable_value(&mut c.group, group.clone(), group); }

            });
        });
    });
    ui.label(RichText::new("Provide the name and configuration for this API call.").color(MUTED));
    ui.add_space(8.0);
    let mut mode = usize::from(schema.api_tab == 2);
    let previous = mode;
    crate::editor::canvas::workspace::segmented(ui, &mut mode, &["Call Definition", "Response & Test"]);
    if mode != previous { schema.api_tab = if mode == 1 { 2 } else { 0 }; }
    ui.add_space(16.0);
    let ctx = ui.ctx().clone();
    egui::ScrollArea::vertical().id_salt("api_body").auto_shrink([false, false]).show(ui, |ui| {
        if schema.api_tab == 2 {
            response_tab(ui, &ctx, editor.project.scope(), i, &schema.api_result);
        } else {
            define_tab(ui, editor.project.scope(), i, &mut schema.api_tab);
        }
        ui.add_space(20.0);
        let mut delete = false;
        let mut save = false;
        ui.horizontal(|ui| {
            delete = ui.button(RichText::new("Delete").color(RED)).clicked();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { save = ui.add_sized([120.0, 32.0], egui::Button::new("Save").fill(ACCENT)).clicked(); });
        });
        if delete { editor.project.scope().api_calls.remove(i); schema.api_open = None; }
        if save { editor.save(); }
    });
}

/// The API group editor (the original's api_group_editor_widget).
pub fn group_editor(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    let Some(g) = schema.group_open.filter(|g| *g < editor.project.api_groups.len()) else { return };
    let mut delete = false;
    let old = editor.project.api_groups[g].name.clone();
    {
        let grp = &mut editor.project.scope().api_groups[g];
        ui.label(RichText::new("Define API Group").family(egui::FontFamily::Name("storyboard-bold".into())).size(20.0));
        ui.label(RichText::new("Provide the name and configuration for this API group.").color(MUTED));
        ui.add_space(8.0);
        ui.label(RichText::new("API Group Name").color(MUTED));
        ui.add(egui::TextEdit::singleline(&mut grp.name).desired_width(f32::INFINITY));
        ui.add_space(12.0);
        ui.label(RichText::new("API Base URL").color(MUTED));
        ui.add(egui::TextEdit::singleline(&mut grp.base_url).desired_width(f32::INFINITY));
        ui.add_space(8.0);
        ui.label(RichText::new("Headers (sent with every call of the group)").strong());
        kv_rows(ui, &mut grp.headers, "Authorization", "Bearer [token]", "+ Add Header");
        ui.separator();
        if ui.button("🗑 Delete group").clicked() {
            delete = true;
        }
    }
    let new = editor.project.api_groups[g].name.clone();
    if new != old {
        for c in editor.project.scope().api_calls.iter_mut().filter(|c| c.group == old) {
            c.group = new.clone();
        }
    }
    if delete {
        let name = editor.project.scope().api_groups.remove(g).name;
        for c in editor.project.scope().api_calls.iter_mut().filter(|c| c.group == name) {
            c.group.clear();
        }
        schema.group_open = None;
    }
}

// ---------------------------------------------------------------- App Events

/// "App Events": named events the app triggers (Trigger App Event) and handles, LOCAL or GLOBAL.
/// `editor`: false draws the list, true the selected event's settings (the original's app_event_configuration_view).
pub fn app_events(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui, detail: bool) {
    let blocks = crate::action::custom_code_names(&editor.project).1;
    let project = editor.project.scope();
    if !detail {
        if crate::editor::canvas::workspace::nav_header_docs_tip(ui, "App Events", "https://docs.flutterflow.io/concepts/app-events", "App events docs", "New app event").clicked() {
            let names: Vec<_> = project.app_events.iter().map(|e| e.name.clone()).collect();
            let name = (1..).map(|n| format!("New app event {n}")).find(|name| event_name_error(name, &names).is_none()).unwrap();
            project.app_events.push(AppEvent { name, ..Default::default() });
            schema.event_sel = project.app_events.len() - 1;
        }
        // With no events the panel holds only its header (panels/14-appevents/00-page).
        if project.app_events.is_empty() { return; }
        crate::editor::left::search_box(ui, &mut schema.event_query, "Search app events...");
        ui.add_space(8.0);
    }
    if project.app_events.is_empty() {
        return;
    }
    let names: Vec<String> = project.app_events.iter().map(|e| e.name.clone()).collect();
    let others_of = |i: usize| -> Vec<String> { names.iter().enumerate().filter(|(k, _)| *k != i).map(|(_, n)| n.clone()).collect() };
    if !detail {
    for (i, e) in project.app_events.iter().enumerate().filter(|(_, e)| e.name.to_lowercase().contains(&schema.event_query.to_lowercase())) {
        let bad = event_name_error(&e.name, &others_of(i)).is_some();
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), egui::Sense::click());
        if schema.event_sel == i || response.hovered() { ui.painter().rect_filled(rect, 5, PANEL2); }
        ui.painter().text(rect.left_center() + vec2(8.0, 0.0), egui::Align2::LEFT_CENTER, format!("ϟ  {}", e.name), egui::FontId::new(13.0, egui::FontFamily::Name("storyboard".into())), if bad { RED } else if schema.event_sel == i { TEXT } else { MUTED });
        ui.painter().text(rect.right_center() - vec2(5.0, 0.0), egui::Align2::RIGHT_CENTER, if e.scope == "GLOBAL" { "Global" } else { "Local" }, egui::FontId::new(12.0, egui::FontFamily::Name("storyboard".into())), MUTED);
        if response.clicked() { schema.event_sel = i; }
    }
    return;
    }
    let i = schema.event_sel.min(project.app_events.len() - 1);
    let others = others_of(i);
    let types: Vec<String> = project.data_types.iter().map(|d| d.name.clone()).collect();
    let mut action = None;
    {
        let e = &mut project.app_events[i];
        ui.horizontal(|ui| {
            ui.label(RichText::new(&e.name).family(egui::FontFamily::Name("storyboard-bold".into())).size(20.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let menu = ui.button("⋮");
            egui::Popup::menu(&menu).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                    ui.label("App Event Name");
                    ui.text_edit_singleline(&mut e.name);
                    if ui.button("Duplicate app event").clicked() { action = Some("dup"); ui.close(); }
                    if ui.button("Delete App Event").clicked() { schema.event_delete = Some(i); ui.close(); }
                });
            });
        });
        ui.label(RichText::new(if e.scope == "GLOBAL" { "Global event" } else { "Local event" }).color(MUTED).size(12.0));
        if let Some(err) = event_name_error(&e.name, &others) { error_text(ui, &err); }
        ui.add_space(12.0);
        ui.separator();
        ui.add_space(22.0);
        ui.vertical(|ui| {
            ui.set_max_width(640.0);
            ui.label(RichText::new("Event").family(egui::FontFamily::Name("storyboard-bold".into())).size(15.0));
            ui.label(RichText::new("Describe the event and the data it sends.").color(MUTED));
            ui.add_space(8.0);
            ui.label(RichText::new("Description").color(MUTED));
            ui.add(egui::TextEdit::multiline(&mut e.description).hint_text("What this event signals. Added as a doc comment in the generated code.").desired_rows(3).desired_width(f32::INFINITY));
            ui.add_space(14.0);
            let mut include_data = !e.data_type.is_empty();
            let mut data_changed = false;
            ui.horizontal(|ui| {
                if ui.add(egui::Label::new(RichText::new("Include event data").color(MUTED)).sense(egui::Sense::click())).clicked() {
                    include_data = !include_data;
                    data_changed = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    data_changed |= crate::editor::property::toggle(ui, &mut include_data).changed();
                });
            });
            if data_changed { e.data_type = if include_data { types.first().cloned().unwrap_or_else(|| "Unset".into()) } else { String::new() }; }
            ui.label(RichText::new("Pass a data type value to handlers when the event fires.").color(MUTED).size(12.0));
            if include_data {
                egui::ComboBox::from_id_salt("ev_data").selected_text(&e.data_type).show_ui(ui, |ui| {
                    for ty in &types { ui.selectable_value(&mut e.data_type, ty.clone(), ty); }
                });
                ui.checkbox(&mut e.nullable, "Nullable");
                if !types.contains(&e.data_type) { error_text(ui, "Select a data type from Data Schema."); }
            }
            ui.add_space(22.0);
            ui.separator();
            ui.add_space(22.0);
            ui.label(RichText::new("Handling").family(egui::FontFamily::Name("storyboard-bold".into())).size(15.0));
            ui.label(RichText::new("Choose where this event is handled.").color(MUTED));
            ui.horizontal(|ui| {
                ui.label(RichText::new("Scope").color(MUTED));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut scope = usize::from(e.scope == "LOCAL");
                    crate::editor::canvas::workspace::segmented(ui, &mut scope, &["Global", "Local"]);
                    e.scope = if scope == 0 { "GLOBAL".into() } else { "LOCAL".into() };
                });
            });
            ui.label(RichText::new(if e.scope == "GLOBAL" { "Handled once at the app level by an action block." } else { "Pages and components listen with a Local App Event Handler." }).color(MUTED).size(12.0));
            if e.scope == "GLOBAL" {
                ui.add_space(8.0);
                ui.label(RichText::new("Action block").color(MUTED));
                egui::ComboBox::from_id_salt("ev_handler").width((ui.available_width() - 40.0).max(120.0)).selected_text(if e.handler.is_empty() { "Select action block" } else { &e.handler }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut e.handler, String::new(), "None");
                    for block in &blocks { ui.selectable_value(&mut e.handler, block.clone(), block); }
                });
                if e.handler.is_empty() { error_text(ui, "Valid App event global handler action block is required"); }
                egui::CollapsingHeader::new("Advanced Settings").show(ui, |ui| { ui.checkbox(&mut e.wait, "Wait for Completion"); });
            }
        });
    }
    if let Some(d) = schema.event_delete {
        let name = project.app_events.get(d).map(|e| e.name.clone()).unwrap_or_default();
        boxed(ui, |ui| {
            ui.label(format!("Are you sure you want to delete the app event \"{name}\"?"));
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(RichText::new("Delete App Event").color(Color32::WHITE)).fill(RED)).clicked() {
                    action = Some("del");
                }
                if ui.button("Cancel").clicked() {
                    schema.event_delete = None;
                }
            });
        });
    }
    match action {
        Some("dup") => {
            let mut e = project.app_events[i].clone();
            let base = e.name.chars().take(40).collect::<String>();
            e.name = (1..).map(|n| format!("{base} copy {n}"))
                .find(|name| event_name_error(name, &names).is_none()).unwrap();
            project.app_events.insert(i + 1, e);
            schema.event_sel = i + 1;
        }
        Some("del") => {
            if let Some(d) = schema.event_delete.take() {
                if d < project.app_events.len() {
                    project.app_events.remove(d);
                }
            }
            schema.event_sel = 0;
        }
        _ => {}
    }
}

pub fn ai_agents(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    let project = editor.project.scope();
    if crate::editor::canvas::workspace::nav_header_docs_tip(ui, "AI Agents", "https://docs.flutterflow.io/integrations/ai-agents", "AI agents docs", "New agent").clicked() {
        let name = unused_agent_name(&project.ai_agents);
        project.ai_agents.push(AiAgent { name, ..Default::default() });
        schema.agent_open = Some(project.ai_agents.len() - 1);
    }
    if project.ai_agents.is_empty() { return; }
    let mut del = None;
    for (i, a) in project.ai_agents.iter().enumerate() {
        boxed(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("✦").size(16.0).color(ACCENT_HI));
                ui.vertical(|ui| {
                    ui.label(RichText::new(&a.name).strong());
                    ui.label(RichText::new(format!("{} · {} · {}", provider_label(&a.provider), a.model, a.response_type)).color(MUTED).size(11.5));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("🗑").clicked() {
                        del = Some(i);
                    }
                    if ui.small_button("Edit").clicked() {
                        schema.agent_open = Some(i);
                    }
                    if schema.agent_open == Some(i) {
                        ui.label(RichText::new("●").color(ACCENT_HI));
                    }
                });
            });
        });
        ui.add_space(4.0);
    }
    if let Some(i) = del {
        project.ai_agents.remove(i);
        schema.agent_open = None;
    }
}

pub(crate) fn agent_form(ui: &mut Ui, a: &mut AiAgent) {
    egui::Grid::new("agent_main").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
        ui.label("Agent Name");
        ui.text_edit_singleline(&mut a.name);
        ui.end_row();
        ui.label("Description");
        ui.add(egui::TextEdit::singleline(&mut a.description).desired_width(380.0));
        ui.end_row();
        ui.label("Model");
        let models = provider_models(&a.provider);
        egui::ComboBox::from_id_salt("agent_model").width(260.0).selected_text(a.model.clone()).show_ui(ui, |ui| {
            for m in models {
                ui.selectable_value(&mut a.model, m.to_string(), *m);
            }
        });
        ui.end_row();
    });
    if let Some(error) = agent_name_error(&a.name) { error_text(ui, error); }
    ui.add_space(8.0);
    ui.label(RichText::new("System Message").strong());
    ui.add(egui::TextEdit::multiline(&mut a.system_message).desired_rows(4).desired_width(f32::INFINITY));
    ui.add_space(8.0);
    ui.label(RichText::new("Preloaded Messages").strong());
    ui.label(RichText::new("Example turns the conversation starts with.").color(MUTED).size(12.0));
    let mut del = None;
    for (k, m) in a.preloaded.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt(("role", k)).width(90.0).selected_text(m.key.clone()).show_ui(ui, |ui| {
                ui.selectable_value(&mut m.key, "user".to_string(), "user");
                ui.selectable_value(&mut m.key, "assistant".to_string(), "assistant");
            });
            ui.add(egui::TextEdit::singleline(&mut m.value).desired_width((ui.available_width() - 44.0).max(100.0)));
            if ui.small_button("🗑").clicked() {
                del = Some(k);
            }
        });
    }
    if let Some(k) = del {
        a.preloaded.remove(k);
    }
    if ui.small_button("+ Add Message").clicked() {
        a.preloaded.push(kv("user", ""));
    }
    ui.add_space(8.0);
    ui.label(RichText::new("Model Parameters").strong());
    egui::Grid::new("agent_params").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        ui.label("Temperature");
        ui.add_enabled(!a.model.contains("gpt-5"), egui::Slider::new(&mut a.temperature, 0.0..=1.0).step_by(0.1));
        ui.end_row();
        ui.label("Top P");
        ui.add_enabled(!a.model.contains("gpt-5"), egui::Slider::new(&mut a.top_p, 0.0..=1.0).step_by(0.05));
        ui.end_row();
        ui.label("Max Tokens");
        ui.add(egui::DragValue::new(&mut a.max_tokens).range(1..=128000));
        ui.end_row();
    });
    if a.model.contains("gpt-5") {
        ui.label(RichText::new("GPT-5 models don't take a temperature or Top P: they aren't sent.").color(MUTED).size(12.0));
    }
    ui.add_space(8.0);
    ui.label(RichText::new("Request Options").strong());
    ui.horizontal(|ui| {
        let mut text = true;
        ui.add_enabled(false, egui::Checkbox::new(&mut text, "Text"));
        ui.checkbox(&mut a.image, "Image");
        ui.add_enabled(a.provider == "GOOGLE", egui::Checkbox::new(&mut a.audio, "Audio"))
            .on_disabled_hover_text("Available for Google agents.");
        ui.add_enabled(a.provider == "GOOGLE", egui::Checkbox::new(&mut a.video, "Video"))
            .on_disabled_hover_text("Available for Google agents.");
        ui.add_enabled(a.provider != "OPENAI", egui::Checkbox::new(&mut a.pdf, "PDF"))
            .on_disabled_hover_text("Available for Anthropic and Google agents.");
    });
    ui.add_space(8.0);
    ui.label(RichText::new("Response Options").strong());
    ui.horizontal(|ui| {
        for r in RESPONSE_TYPES {
            let label = match r {
                "MARKDOWN" => "Markdown",
                "JSON" => "JSON",
                _ => "Text",
            };
            ui.radio_value(&mut a.response_type, r.to_string(), label);
        }
    });
    ui.add_space(10.0);
    ui.label(RichText::new(if a.provider == "GOOGLE" {
        "Google agents use Firebase Authentication and Vertex AI."
    } else {
        "OpenAI and Anthropic agents use a Firebase Cloud Function."
    }).color(MUTED).size(12.0));
    ui.label(RichText::new("Agent configuration is saved locally and exported. Provider deployment is not connected.").color(YELLOW).size(12.0));
}

/// The selected agent's settings (the original's agent_configuration_view).
pub fn agent_editor(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    if schema.agent_open.is_none() && !editor.project.ai_agents.is_empty() {
        schema.agent_open = Some(0);
    }
    let Some(i) = schema.agent_open.filter(|i| *i < editor.project.ai_agents.len()) else { return };
    ui.label(RichText::new(format!("AI Agent · {}", editor.project.ai_agents[i].name)).strong().size(18.0));
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Provider").color(MUTED));
        let agent = &mut editor.project.scope().ai_agents[i];
        for provider in PROVIDERS {
            if ui.selectable_value(&mut agent.provider, provider.to_string(), provider_label(provider)).changed() {
                agent.model = provider_models(provider)[0].to_string();
                agent.audio &= provider == "GOOGLE";
                agent.video &= provider == "GOOGLE";
                agent.pdf &= provider != "OPENAI";
            }
        }
    });
    ui.add_space(8.0);
    egui::ScrollArea::vertical().id_salt("agent_body").auto_shrink([false, false]).show(ui, |ui| agent_form(ui, &mut editor.project.scope().ai_agents[i]));
}

// ---------------------------------------------------------------- Test Pilot

/// Resource navigation and editor for Test Pilot (reference captures 212–216).
pub fn test_pilot(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui, detail: bool) {
    crate::editor::test_pilot::show(schema, editor, ui, detail);
}
