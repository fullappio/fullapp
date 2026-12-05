pub use fullapp_build_core::editor::data::schema::*;
use crate::core::model::*;
use egui::{vec2, RichText, Stroke, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use crate::editor::tone::ff;
use std::sync::{Arc, Mutex};
use crate::editor::Editor;

#[derive(Clone, Debug)]
pub struct EventDraft {
    pub name: String,
    pub description: String,
    pub has_data: bool,
    pub data_type: String,
    pub nullable: bool,
    pub scope: String,
}

impl Default for EventDraft {
    fn default() -> EventDraft {
        EventDraft { name: String::new(), description: String::new(), has_data: false, data_type: String::new(), nullable: true, scope: "LOCAL".into() }
    }
}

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
    pub event_new: Option<EventDraft>,
    pub agent_open: Option<usize>,
    pub test_sel: Option<(usize, usize)>,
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
    pub new_folder: Option<String>,
    pub settings_sel: usize,
    pub settings_focus: Option<String>,
    pub settings_backend: Option<String>,
    pub settings_search: String,
    pub settings_tabs: std::collections::HashMap<String, usize>,
    pub walkthrough_preview: usize,
    pub skills: crate::ai::skills::SkillsUi,
    pub selected_type: usize,
    pub theme_tab: usize,
}

pub(crate) fn tabs(ui: &mut Ui, sel: &mut usize, names: &[&str]) {
    ui.horizontal(|ui| {
        for (i, n) in names.iter().enumerate() {
            let on = *sel == i;
            let b = egui::Button::new(RichText::new(*n).size(12.5).color(if on { color(ui, Role::AccentText) } else { color(ui, Role::Text) })).fill(if on { color(ui, Role::Accent) } else { color(ui, Role::SurfaceRaised) }).corner_radius(6.0);
            if ui.add(b).clicked() {
                *sel = i;
            }
        }
    });
    ui.add_space(6.0);
}

pub(crate) fn boxed(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new().fill(color(ui, Role::SurfaceRaised)).stroke(Stroke::new(1.0, color(ui, Role::Line))).corner_radius(8).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
}

pub(crate) fn error_text(ui: &mut Ui, e: &str) {
    ui.label(RichText::new(format!("⚠ {e}")).color(color(ui, Role::BuildEditorRed)).size(12.0));
}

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
    egui::ComboBox::from_id_salt(id).width(96.0).selected_text(ff(ty.label())).show_ui(ui, |ui| {
        for t in VarType::ALL {
            ui.selectable_value(ty, t, ff(t.label()));
        }
    });
}

pub fn data_schema(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    ui.label(RichText::new(t!("build-data-data-schema")).strong().size(12.5).color(color(ui, Role::Text)));
    ui.add_space(4.0);
    let mut t = schema.schema_tab;
    tabs(ui, &mut t, &[t!("build-data-data-types").as_str(), t!("build-data-enums").as_str()]);
    schema.schema_tab = t;
    if t == 0 {
        crate::editor::left::data_types(schema, editor, ui);
    } else {
        enums(schema, editor, ui);
    }
}

pub fn enum_editor(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    let project = editor.project.scope();
    if project.enums.is_empty() {
        ui.add_space((ui.available_height() / 2.0 - 150.0).max(20.0));
        ui.vertical_centered(|ui| {
            let path = &*crate::repo::root().join("asset/empty-enums-reference.png").to_string_lossy().into_owned();
            let (rect, _) = ui.allocate_exact_size(vec2(238.0, 200.0), egui::Sense::hover());
            crate::render::media::paint(ui.painter(), path, rect, ImageFit::Contain, 0.0);
            ui.label(RichText::new(t!("build-data-no-enums-created")).family(egui::FontFamily::Name("storyboard-bold".into())).size(12.5));
            ui.add_space(18.0);
            if ui.add(egui::Button::new(t!("build-data-create-new-enum")).fill(color(ui, Role::Accent)).min_size(vec2(170.0, 32.0))).clicked() {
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
        ui.label(RichText::new(t!("build-data-enums")).strong().size(12.5));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(t!("build-data-create")).clicked() {
                let n = project.enums.len() + 1;
                project.enums.push(EnumDef { name: format!("Status{n}"), values: vec!["active".into(), "inactive".into()], ..Default::default() });
                schema.enum_sel = project.enums.len() - 1;
            }
        });
    });
    ui.label(RichText::new(t!("build-data-enums-help")).color(color(ui, Role::TextMuted)).size(12.0));
    ui.add_space(6.0);
    if project.enums.is_empty() {
        ui.label(RichText::new(t!("build-data-no-enums-yet")).color(color(ui, Role::TextMuted)));
        return;
    }
    ui.horizontal_wrapped(|ui| {
        for (i, e) in project.enums.iter().enumerate() {
            let bad = enum_error(e, &project.enums).is_some();
            if ui.selectable_label(schema.enum_sel == i, RichText::new(&e.name).color(if bad { color(ui, Role::BuildEditorRed) } else { color(ui, Role::Text) })).clicked() {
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
            ui.label(t!("build-data-enum-name"));
            ui.text_edit_singleline(&mut e.name);
            if ui.small_button("🗑").on_hover_text(t!("build-data-delete-enum")).clicked() {
                remove = true;
            }
        });
        if let Some(err) = &err {
            error_text(ui, err);
        }
        ui.add_space(4.0);
        ui.label(RichText::new(t!("build-data-values")).strong().size(13.0));
        let mut del = None;
        let mut up = None;
        let n = e.values.len();
        for (k, v) in e.values.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{}", k + 1)).color(color(ui, Role::TextMuted)).size(12.0));
                ui.add(egui::TextEdit::singleline(v).desired_width((ui.available_width() - 90.0).max(60.0)));
                if k > 0 && ui.small_button("↑").on_hover_text(t!("build-data-move-up")).clicked() {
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
        if ui.button(t!("build-data-add-value")).clicked() {
            e.values.push(format!("value{}", e.values.len() + 1));
        }
    }
    if remove {
        project.enums.remove(i);
        schema.enum_sel = 0;
    }
}

pub fn app_values(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    let mut t = schema.values_tab;
    tabs(ui, &mut t, &[t!("build-data-app-state").as_str(), t!("build-data-environment-values").as_str()]);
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
        ui.label(RichText::new(t!("build-data-environment-values")).strong().size(14.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(t!("build-data-add")).clicked() {
                let n = project.env_values.len() + 1;
                project.env_values.push(EnvValue { name: format!("value{n}"), ..Default::default() });
            }
        });
    });
    ui.label(RichText::new(t!("build-data-environment-values-help")).color(color(ui, Role::TextMuted)).size(12.0));
    ui.horizontal(|ui| {
        ui.label(RichText::new(t!("build-data-current-environment")).color(color(ui, Role::TextMuted)).size(12.0));
        let cur = env_name(&project.current_env).to_string();
        egui::ComboBox::from_id_salt("cur_env").selected_text(cur).show_ui(ui, |ui| {
            for e in &environments {
                ui.selectable_value(&mut project.current_env, e.to_string(), e);
            }
        });
    });
    ui.add_space(6.0);
    if project.env_values.is_empty() {
        ui.label(RichText::new(t!("build-data-no-environment-values")).color(color(ui, Role::TextMuted)));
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
                    ui.checkbox(&mut v.private, t!("build-data-private")).on_hover_text(
                        t!("build-data-private-help"),
                    );
                    if ui.small_button("🗑").clicked() {
                        del = Some(i);
                    }
                });
                for (k, e) in environments.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(e).color(color(ui, Role::TextMuted)).size(12.0));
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

fn import_api_dialog(project: &mut Project, ctx: &egui::Context) {
    let key = egui::Id::new(IMPORT_API);
    let Some(mut message) = ctx.data(|d| d.get_temp::<String>(key)) else { return };
    let mut close = false;
    let mut picked = None;
    let dropped: Vec<std::path::PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
    if let Some(path) = dropped.into_iter().next() { picked = Some(path); }
    let frame = egui::Frame::new().fill(color(ctx, Role::SurfacePanel)).stroke(egui::Stroke::new(1.0, color(ctx, Role::Line))).corner_radius(12).inner_margin(egui::Margin::same(22));
    egui::Modal::new(egui::Id::new("import_api_modal")).frame(frame).show(ctx, |ui| {
        ui.set_width(556.0);
        ui.label(RichText::new(t!("build-data-import-api-definitions")).strong().size(14.0));
        ui.add_space(4.0);
        ui.label(RichText::new(t!("build-data-import-api-help")).size(13.0).color(color(ui, Role::TextMuted)));
        ui.add_space(8.0);
        let (zone, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 276.0), egui::Sense::hover());
        ui.painter().rect(zone, 10, color(ui, Role::BuildDataDropFill),
            egui::Stroke::new(1.0, color(ui, Role::BuildDataDropEdge)), egui::StrokeKind::Inside);
        let icon_box = egui::Rect::from_center_size(zone.center() - egui::vec2(0.0, 47.0), egui::vec2(34.0, 34.0));
        ui.painter().rect(icon_box, 8, color(ui, Role::FormSurface),
            egui::Stroke::new(1.0, color(ui, Role::BuildDataDropEdge)), egui::StrokeKind::Inside);
        ui.painter().text(icon_box.center(), egui::Align2::CENTER_CENTER, "\u{e26e}",
            egui::FontId::new(16.0, egui::FontFamily::Name("material".into())), color(ui, Role::Text));
        ui.painter().text(zone.center() - egui::vec2(0.0, 4.0), egui::Align2::CENTER_CENTER, t!("build-data-drag-api-definition"), egui::FontId::new(13.0, crate::render::bold_family()), color(ui, Role::Text));
        ui.painter().text(zone.center() + egui::vec2(0.0, 29.0), egui::Align2::CENTER_CENTER, t!("build-data-api-definition-formats"), egui::FontId::proportional(12.5), color(ui, Role::TextMuted));
        let browse = egui::Rect::from_center_size(zone.center() + egui::vec2(0.0, 59.0), egui::vec2(124.0, 30.0));
        let mut browse_job = egui::text::LayoutJob::default();
        browse_job.append("\u{e2a3}", 0.0, egui::TextFormat::simple(
            egui::FontId::new(14.0, egui::FontFamily::Name("material".into())), color(ui, Role::Text)));
        browse_job.append(&format!("  {}", t!("build-data-browse-files")), 0.0, egui::TextFormat::simple(
            egui::FontId::new(13.0, egui::FontFamily::Name("storyboard".into())), color(ui, Role::Text)));
        if ui.put(browse, egui::Button::new(browse_job).corner_radius(6)).clicked() {
            picked = crate::studio::file_dialog::FileDialog::new().add_filter(&t!("build-data-api-definition"), &["json", "yaml", "yml"]).pick_file();
        }
        ui.add_space(14.0);
        egui::Frame::new().fill(color(ui, Role::BuildDataInfoFill)).stroke(egui::Stroke::new(1.0, color(ui, Role::Accent).gamma_multiply(0.7)))
            .corner_radius(8).inner_margin(egui::Margin::symmetric(12, 9)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new("\u{e4d2}").family(egui::FontFamily::Name("material".into())).size(14.5).color(color(ui, Role::AccentHover)));
                ui.vertical(|ui| {
                    ui.label(RichText::new(t!("build-data-import-first-api-calls")).strong().size(13.0));
                    ui.label(RichText::new(if message.is_empty() { t!("build-data-import-api-note") } else { message.clone() }).size(12.5).color(color(ui, Role::TextMuted)));
                });
            });
        });
        ui.add_space(22.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(egui::Button::new(t!("cancel")).corner_radius(6).min_size(egui::vec2(86.0, 30.0))).clicked() { close = true; }
        });
    });
    if let Some(path) = picked {
        let text = std::fs::read_to_string(&path).unwrap_or_default();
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
                if added > 0 { close = true; } else { message = t!("build-data-no-api-calls-found"); }
            }
            Err(_) => message = t!("build-data-unreadable-swagger"),
        }
    }
    if close || ctx.input(|i| i.key_pressed(egui::Key::Escape)) { ctx.data_mut(|d| d.remove::<String>(key)); } else { ctx.data_mut(|d| d.insert_temp(key, message)); }
}

pub fn api_calls(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    let project = editor.project.scope();
    let add = crate::editor::canvas::workspace::nav_header_tip(ui, &t!("build-data-api-calls"), &t!("build-data-add-api-call-or-group"));
    egui::Popup::menu(&add).show(|ui| {
                let text = color(ui, Role::Text);
                if crate::editor::canvas::workspace::menu_item(ui, '\u{e2a3}', &t!("build-data-create-api-group"), text).clicked() {
                    let n = project.api_groups.len() + 1;
                    project.api_groups.push(ApiGroup { name: format!("NewGroup{n}"), ..Default::default() });
                    schema.group_open = Some(project.api_groups.len() - 1);
                    schema.api_open = None;
                    ui.close();
                }
                if crate::editor::canvas::workspace::menu_item(ui, '\u{e050}', &t!("build-data-create-api-call"), text).clicked() {
                    let n = project.api_calls.len() + 1;
                    project.api_calls.push(ApiCall { name: format!("NewApiCall{n}"), ..Default::default() });
                    schema.api_open = Some(project.api_calls.len() - 1);
                    schema.group_open = None;
                    schema.api_tab = 0;
                    ui.close();
                }
    });
    let import_rect = egui::Rect::from_min_size(add.rect.min - egui::vec2(30.0, 0.0), egui::vec2(26.0, 26.0));
    if ui.put(import_rect, egui::Button::new(RichText::new("\u{e26a}").family(egui::FontFamily::Name("material".into())).size(15.0).color(color(ui, Role::TextMuted))).frame(false)).on_hover_text(t!("build-data-import-openapi")).clicked() {
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(IMPORT_API), String::new()));
    }
    import_api_dialog(project, ui.ctx());
    crate::editor::left::search_box(ui, &mut schema.api_query, &t!("build-data-search-api-calls"));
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
            let row_w = ui.available_width();
            ui.allocate_ui_with_layout(vec2(row_w, 24.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button(t!("edit")).clicked() {
                    schema.group_open = g;
                    schema.api_open = None;
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("▤ {}", grp.name)).strong().size(12.0));
                    ui.add(egui::Label::new(RichText::new(&grp.base_url).color(color(ui, Role::TextMuted)).size(11.0)).truncate());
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
        if schema.api_open == Some(i) || r.hovered() { ui.painter().rect_filled(rect, 5, color(ui, Role::SurfaceRaised)); }
        ui.painter().text(rect.left_center() + vec2(8.0, 0.0), egui::Align2::LEFT_CENTER, format!("{indent}{}", c.name), egui::FontId::new(12.0, egui::FontFamily::Name("storyboard".into())), if schema.api_open == Some(i) { color(ui, Role::Text) } else { color(ui, Role::TextMuted) });
        ui.painter().text(rect.right_center() - vec2(8.0, 0.0), egui::Align2::RIGHT_CENTER, &c.method, egui::FontId::new(10.5, egui::FontFamily::Name("storyboard".into())), if c.method == "GET" { color(ui, Role::BuildEditorGreen) } else { color(ui, Role::AccentHover) });
        if r.clicked() {
            schema.api_open = Some(i);
            schema.group_open = None;
        }
        r.context_menu(|ui| {
            if ui.button(t!("duplicate")).clicked() {
                action = Some(("dup", i));
            }
            if ui.button(t!("delete")).clicked() {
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
    let muted = color(ui, Role::TextMuted);
    ui.label(RichText::new(t!("build-data-api-call-name")).color(muted));
    ui.add(egui::TextEdit::singleline(&mut c.name).desired_width(f32::INFINITY).min_size(vec2(0.0, 32.0)));
    ui.add_space(12.0);
    ui.columns(2, |cols| {
        cols[0].label(RichText::new(t!("build-data-method-type")).color(muted));
        cols[0].horizontal(|ui| {
            egui::ComboBox::from_id_salt("api_method").selected_text(&c.method).width(120.0).show_ui(ui, |ui| {
                for m in API_METHODS { ui.selectable_value(&mut c.method, m.to_string(), m); }
            });
            if let Some(group) = groups.iter().find(|g| g.name == c.group) { ui.add(egui::Label::new(RichText::new(&group.base_url).color(muted).size(11.0)).truncate()); }
        });
        cols[1].label(RichText::new(t!("build-data-api-endpoint")).color(muted));
        let endpoint = if c.group.is_empty() { "https://api.example.com/users/[userId]" } else { "/users/[userId]" };
        cols[1].add(egui::TextEdit::singleline(&mut c.url).desired_width(f32::INFINITY).min_size(vec2(0.0, 32.0)).hint_text(endpoint));
    });
    ui.add_space(18.0);
    let body = !matches!(c.method.as_str(), "GET" | "HEAD");
    let mut selected = match *tab { 1 => 2, 3 => 3, 4 => 1, _ => 0 };
    let second = if body { t!("build-data-body") } else { t!("build-data-query-parameters") };
    let (headers, variables, advanced) = (t!("build-data-headers"), t!("build-data-variables"), t!("build-data-advanced-settings"));
    underline_tabs(ui, &mut selected, &[headers.as_str(), second.as_str(), variables.as_str(), advanced.as_str()]);
    *tab = [0, 4, 1, 3][selected];
    ui.add_space(18.0);
    match selected {
        0 => { ui.label(RichText::new(t!("build-data-additional-headers")).family(egui::FontFamily::Name("storyboard-bold".into())).size(12.5)); kv_rows(ui, &mut c.headers, &t!("build-data-header-name"), &t!("build-data-header-value"), &t!("build-data-add-header")); }
        1 if !body => { ui.label(RichText::new(t!("build-data-query-parameters")).strong().size(12.5)); kv_rows(ui, &mut c.query, "page", "[page]", &t!("build-data-add-query-parameter")); }
        1 => {
            ui.horizontal(|ui| {
                ui.label(t!("build-data-body-type"));
                egui::ComboBox::from_id_salt("api_body_type").selected_text(&c.body_type).show_ui(ui, |ui| {
                    for ty in BODY_TYPES { ui.selectable_value(&mut c.body_type, ty.to_string(), ty); }
                });
            });
            if c.body_type != "None" { ui.add(egui::TextEdit::multiline(&mut c.body).code_editor().desired_rows(10).desired_width(f32::INFINITY).min_size(vec2(0.0, 32.0))); }
            if !c.query.is_empty() { egui::CollapsingHeader::new(t!("build-data-query-parameters")).id_salt("api_query_parameters").show(ui, |ui| kv_rows(ui, &mut c.query, "page", "[page]", &t!("build-data-add-query-parameter"))); }
        }
        2 => variables_tab(ui, c),
        _ => advanced_api_tab(ui, c),
    }
}

pub(crate) fn underline_tabs(ui: &mut Ui, selected: &mut usize, names: &[&str]) {
    ui.horizontal(|ui| {
        for (index, name) in names.iter().enumerate() {
            let response = ui.add(egui::Button::new(RichText::new(*name).color(if *selected == index { color(ui, Role::Text) } else { color(ui, Role::TextMuted) })).frame(false));
            if response.clicked() { *selected = index; }
            if *selected == index { ui.painter().hline(response.rect.x_range(), response.rect.bottom(), Stroke::new(2.0, color(ui, Role::Accent))); }
        }
    });
}

fn advanced_api_tab(ui: &mut Ui, call: &mut ApiCall) {
    ui.label(RichText::new(t!("build-data-advanced-settings")).family(egui::FontFamily::Name("storyboard-bold".into())).size(12.5));
    ui.checkbox(&mut call.private, t!("build-data-make-private"));
    if call.private {
        ui.label(RichText::new(t!("build-data-private-api-note")).color(color(ui, Role::BuildEditorYellow)));
    }
    ui.checkbox(&mut call.cache, t!("build-data-cache-api-results"));
    ui.checkbox(&mut call.decode_json, t!("build-data-decode-json"));
    ui.checkbox(&mut call.escape, t!("build-data-escape-special"));
    ui.checkbox(&mut call.streaming, t!("build-data-streaming")).on_hover_text(t!("build-data-streaming-help"));
}

fn variables_tab(ui: &mut Ui, c: &mut ApiCall) {
    ui.label(RichText::new(t!("build-data-variables-help")).color(color(ui, Role::TextMuted)).size(12.0));
    let mut del = None;
    for (k, v) in c.variables.iter_mut().enumerate() {
        boxed(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut v.name).hint_text(t!("build-data-name-hint")).desired_width(130.0));
                type_combo(ui, ("api_var", k), &mut v.ty);
                ui.checkbox(&mut v.is_list, t!("build-data-is-list"));
                ui.label(RichText::new(t!("build-data-default-value")).color(color(ui, Role::TextMuted)).size(12.0));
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
    if ui.button(t!("build-data-add-variable")).clicked() {
        c.variables.push(ApiVariable { name: format!("var{}", c.variables.len() + 1), ..Default::default() });
    }
    let all = format!("{}{}{:?}{:?}", c.url, c.body, c.headers, c.query);
    let unused: Vec<String> = c.variables.iter().filter(|v| !all.contains(&format!("[{}]", v.name))).map(|v| v.name.clone()).collect();
    if !unused.is_empty() {
        ui.label(RichText::new(t!("build-data-not-used-yet", names = unused.join(", "))).color(color(ui, Role::BuildEditorYellow)).size(12.0));
    }
}

fn response_tab(ui: &mut Ui, ctx: &egui::Context, project: &mut Project, i: usize, result: &Arc<Mutex<ApiResult>>) {
    let res = result.lock().unwrap().clone();
    {
        let c = &mut project.api_calls[i];
        ui.label(RichText::new(t!("build-data-test-values-help")).color(color(ui, Role::TextMuted)).size(12.0));
        for v in c.variables.iter_mut() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&v.name).strong());
                let hint = if v.default.is_empty() { t!("build-data-test-value") } else { v.default.clone() };
                ui.add(egui::TextEdit::singleline(&mut v.test).hint_text(hint).desired_width(260.0));
            });
        }
    }
    let mut c = project.api_calls[i].clone();
    let mut g = project.api_groups.iter().find(|g| g.name == c.group).cloned();
    c.url = env_text(project, &c.url);
    if let Some(g) = &mut g { g.base_url = env_text(project, &g.base_url); }
    ui.horizontal(|ui| {
        if ui.add_enabled(!res.running, egui::Button::new(RichText::new(t!("build-data-test-api-call")).color(color(ui, Role::AccentText))).fill(color(ui, Role::Accent))).clicked() {
            run_test(&c, g.as_ref(), result, ctx);
        }
        if res.running {
            ui.spinner();
        }
        if let Some(s) = res.status {
            let col = if (200..300).contains(&s) { color(ui, Role::BuildEditorGreen) } else { color(ui, Role::BuildEditorRed) };
            ui.label(RichText::new(t!("build-data-status", status = s.to_string())).color(col).strong());
            ui.label(RichText::new(t!("build-data-milliseconds", ms = res.millis.to_string())).color(color(ui, Role::TextMuted)));
        }
    });
    if !res.url.is_empty() {
        ui.label(RichText::new(&res.url).color(color(ui, Role::TextMuted)).size(11.5));
    }
    if !res.error.is_empty() {
        error_text(ui, &res.error);
    }
    let json: Option<serde_json::Value> = serde_json::from_str(res.body.trim()).ok();
    if !res.body.is_empty() {
        ui.label(RichText::new(t!("build-data-response")).strong());
        let shown = json.as_ref().and_then(|j| serde_json::to_string_pretty(j).ok()).unwrap_or_else(|| res.body.clone());
        egui::Frame::new().fill(color(ui, Role::BuildDataResponseFill)).corner_radius(8).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("api_resp").max_height(220.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(shown.chars().take(20000).collect::<String>()).monospace().size(11.5));
            });
        });
    }
    let c = &mut project.api_calls[i];
    ui.add_space(8.0);
    ui.label(RichText::new(t!("build-data-json-paths")).strong());
    ui.label(RichText::new(t!("build-data-selected")).color(color(ui, Role::TextMuted)).size(12.0));
    let mut del = None;
    for (k, p) in c.json_paths.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            let example = "$.data[:].name";
            ui.add(egui::TextEdit::singleline(&mut p.key).hint_text(t!("build-data-name-hint")).desired_width(140.0));
            ui.add(egui::TextEdit::singleline(&mut p.value).hint_text(example).desired_width(240.0));
            if let Some(j) = &json {
                let v = eval_path(j, &p.value).map(|v| v.to_string().chars().take(40).collect::<String>()).unwrap_or_else(|| "—".into());
                ui.label(RichText::new(v).color(color(ui, Role::TextMuted)).size(11.5));
            }
            if ui.small_button("🗑").clicked() {
                del = Some(k);
            }
        });
    }
    if let Some(k) = del {
        c.json_paths.remove(k);
    }
    if ui.small_button(t!("build-data-add-json-path")).clicked() {
        c.json_paths.push(kv("", "$."));
    }
    if let Some(j) = &json {
        ui.add_space(4.0);
        ui.label(RichText::new(t!("build-data-recommended")).color(color(ui, Role::TextMuted)).size(12.0));
        for (path, sample) in recommend_paths(j) {
            if c.json_paths.iter().any(|p| p.value == path) {
                continue;
            }
            ui.horizontal(|ui| {
                if ui.small_button("+").on_hover_text(t!("build-data-add-to-selected")).clicked() {
                    let name = path.rsplit('.').next().unwrap_or("value").replace("[:]", "").replace(['[', ']', '$'], "");
                    c.json_paths.push(kv(if name.is_empty() { "value" } else { &name }, &path));
                }
                ui.label(RichText::new(&path).monospace().size(11.5));
                ui.label(RichText::new(sample).color(color(ui, Role::TextMuted)).size(11.0));
            });
        }
    }
}

pub fn api_editor(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    let Some(i) = schema.api_open.filter(|i| *i < editor.project.api_calls.len()) else { return };
    ui.horizontal(|ui| {
        ui.label(RichText::new(t!("build-data-define-api-call")).family(egui::FontFamily::Name("storyboard-bold".into())).size(15.0));
        ui.hyperlink_to(t!("build-data-docs"), "https://docs.flutterflow.io/resources/backend-logic/rest-api/");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let menu = ui.button(RichText::new(fullapp_ui::control::icon::ELLIPSIS_VERTICAL.to_string()).font(fullapp_ui::control::lucide_light(14.0)));
            egui::Popup::menu(&menu).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                let groups: Vec<String> = editor.project.api_groups.iter().map(|g| g.name.clone()).collect();
                let c = &mut editor.project.scope().api_calls[i];
                ui.label(t!("build-data-api-group"));
                ui.selectable_value(&mut c.group, String::new(), t!("build-data-none"));
                for group in groups { ui.selectable_value(&mut c.group, group.clone(), group); }

            });
        });
    });
    ui.label(RichText::new(t!("build-data-define-api-call-help")).color(color(ui, Role::TextMuted)));
    ui.add_space(8.0);
    let mut mode = usize::from(schema.api_tab == 2);
    let previous = mode;
    crate::editor::canvas::workspace::segmented(ui, &mut mode, &[t!("build-data-call-definition").as_str(), t!("build-data-response-and-test").as_str()]);
    if mode != previous { schema.api_tab = if mode == 1 { 2 } else { 0 }; }
    ui.add_space(16.0);
    let ctx = ui.ctx().clone();
    let body_w = ui.available_width();
    egui::ScrollArea::vertical().id_salt("api_body").auto_shrink([false, false]).show(ui, |ui| {
        ui.set_max_width(body_w);
        if schema.api_tab == 2 {
            response_tab(ui, &ctx, editor.project.scope(), i, &schema.api_result);
        } else {
            define_tab(ui, editor.project.scope(), i, &mut schema.api_tab);
        }
        ui.add_space(20.0);
        let mut delete = false;
        let mut save = false;
        ui.allocate_ui_with_layout(vec2(body_w, 30.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            delete = ui.button(RichText::new(t!("delete")).color(color(ui, Role::BuildEditorRed))).clicked();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                save = ui.add_sized([96.0, 28.0], egui::Button::new(RichText::new(t!("save")).color(color(ui, Role::AccentText))).fill(color(ui, Role::Accent))).clicked();
            });
        });
        if delete { editor.project.scope().api_calls.remove(i); schema.api_open = None; }
        if save { editor.save(); }
    });
}

pub fn group_editor(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    let Some(g) = schema.group_open.filter(|g| *g < editor.project.api_groups.len()) else { return };
    let mut delete = false;
    let old = editor.project.api_groups[g].name.clone();
    {
        let grp = &mut editor.project.scope().api_groups[g];
        ui.label(RichText::new(t!("build-data-define-api-group")).family(egui::FontFamily::Name("storyboard-bold".into())).size(15.0));
        ui.label(RichText::new(t!("build-data-define-api-group-help")).color(color(ui, Role::TextMuted)));
        ui.add_space(8.0);
        ui.label(RichText::new(t!("build-data-api-group-name")).color(color(ui, Role::TextMuted)));
        ui.add(egui::TextEdit::singleline(&mut grp.name).desired_width(f32::INFINITY));
        ui.add_space(12.0);
        ui.label(RichText::new(t!("build-data-api-base-url")).color(color(ui, Role::TextMuted)));
        ui.add(egui::TextEdit::singleline(&mut grp.base_url).desired_width(f32::INFINITY));
        ui.add_space(8.0);
        ui.label(RichText::new(t!("build-data-group-headers")).strong());
        kv_rows(ui, &mut grp.headers, "Authorization", "Bearer [token]", &t!("build-data-add-header"));
        ui.separator();
        if ui.button(t!("build-data-delete-group")).clicked() {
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

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EventListener {
    pub owner: String,
    pub trigger: String,
    pub block: String,
}

fn collect_event_listeners(event: &str, owner: &str, trigger: &str, actions: &[Action], out: &mut Vec<EventListener>) {
    fullapp_build_core::action::walk(actions, &mut |a| {
        if let Action::Do(c) = a {
            if c.kind == "add_local_app_event_handler" && c.get("event") == event {
                out.push(EventListener { owner: owner.into(), trigger: trigger.into(), block: c.get("block").into() });
            }
        }
    });
}

pub(crate) fn app_event_listeners(project: &Project, event: &str) -> Vec<EventListener> {
    let mut out = vec![];
    for page in &project.pages {
        collect_event_listeners(event, &page.name, &t!("build-action-on-page-load"), &page.on_load, &mut out);
        if !page.on_dispose.is_empty() {
            collect_event_listeners(event, &page.name, &t!("build-action-on-dispose"), &page.on_dispose, &mut out);
        }
        page.walk_all(&mut |n| {
            for flow in &n.flows {
                collect_event_listeners(event, &format!("{} · {}", page.name, n.display_name()), flow.trigger.label(), &flow.actions, &mut out);
            }
        });
    }
    for component in &project.components {
        component.root.walk(&mut |n| {
            for flow in &n.flows {
                collect_event_listeners(event, &format!("{} · {}", component.name, n.display_name()), flow.trigger.label(), &flow.actions, &mut out);
            }
        });
    }
    out
}

fn handler_problem(handler: &str, data_type: &str, params: &[(String, Option<(VarType, String)>)]) -> Option<String> {
    if handler.trim().is_empty() {
        return Some(t!("build-data-handler-required"));
    }
    let Some((_, data)) = params.iter().find(|(name, _)| name == handler) else {
        return Some(t!("build-data-handler-missing"));
    };
    if data_type.is_empty() {
        return None;
    }
    if let Some((ty, structure)) = data {
        if *ty != VarType::DataType || structure != data_type {
            return Some(t!("build-data-handler-data-mismatch"));
        }
    }
    None
}

fn create_event_handler(project: &mut Project, i: usize) -> Option<String> {
    let event = project.app_events.get(i)?;
    let base = crate::action::ident_public(&format!("handle {}", event.name));
    let mut name = base.clone();
    let mut n = 1;
    while project.action_blocks.iter().any(|b| b.name == name) {
        n += 1;
        name = format!("{base}{n}");
    }
    let mut params = vec![];
    if !event.data_type.is_empty() {
        let mut data = Variable::new("data", VarType::DataType, "");
        data.data_type = event.data_type.clone();
        data.required = !event.nullable;
        params.push(data);
    }
    let id = crate::core::model::new_id();
    project.action_blocks.push(ActionBlock { id, name: name.clone(), params, ..Default::default() });
    if let Some(event) = project.app_events.get_mut(i) {
        event.handler = name.clone();
    }
    Some(name)
}

fn new_event_data_type(project: &mut Project) -> String {
    let mut name = "EventData".to_string();
    let mut n = 1;
    while project.data_types.iter().any(|d| d.name == name) {
        n += 1;
        name = format!("EventData{n}");
    }
    project.data_types.push(DataType { name: name.clone(), fields: vec![], folder: String::new() });
    name
}

fn event_create_dialog(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    let Some(mut draft) = schema.event_new.take() else { return };
    let names: Vec<String> = editor.project.app_events.iter().map(|e| e.name.clone()).collect();
    let types: Vec<String> = editor.project.data_types.iter().map(|d| d.name.clone()).collect();
    let mut keep = true;
    let mut create = false;
    let mut create_type = false;
    egui::Modal::new(egui::Id::new("new_app_event_modal")).show(ui.ctx(), |ui| {
        ui.set_width(430.0);
        ui.label(RichText::new(t!("build-data-create-app-event")).family(egui::FontFamily::Name("storyboard-bold".into())).size(14.0));
        ui.add_space(8.0);
        ui.label(RichText::new(t!("build-data-app-event-name")).color(color(ui, Role::TextMuted)));
        ui.add(egui::TextEdit::singleline(&mut draft.name).hint_text(t!("build-data-new-event-name-hint")).desired_width(f32::INFINITY));
        if let Some(err) = event_name_error(&draft.name, &names) {
            error_text(ui, &err);
        }
        ui.add_space(8.0);
        ui.label(RichText::new(t!("build-data-description")).color(color(ui, Role::TextMuted)));
        ui.add(egui::TextEdit::multiline(&mut draft.description).hint_text(t!("build-data-new-event-description-hint")).desired_rows(3).desired_width(f32::INFINITY));
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.add(egui::Label::new(RichText::new(t!("build-data-include-event-data")).color(color(ui, Role::TextMuted))).sense(egui::Sense::click())).clicked() {
                draft.has_data = !draft.has_data;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                crate::editor::property::toggle(ui, &mut draft.has_data);
            });
        });
        if draft.has_data {
            if types.is_empty() {
                ui.label(RichText::new(t!("build-data-create-data-type-help")).color(color(ui, Role::TextMuted)).size(12.0));
                if ui.button(t!("build-data-create-data-type")).clicked() {
                    create_type = true;
                }
            } else {
                if draft.data_type.is_empty() {
                    draft.data_type = types[0].clone();
                }
                egui::ComboBox::from_id_salt("new_event_data").selected_text(&draft.data_type).show_ui(ui, |ui| {
                    for ty in &types {
                        ui.selectable_value(&mut draft.data_type, ty.clone(), ty);
                    }
                });
                ui.checkbox(&mut draft.nullable, t!("build-data-nullable"));
            }
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(t!("build-data-scope")).color(color(ui, Role::TextMuted)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut scope = usize::from(draft.scope == "LOCAL");
                crate::editor::canvas::workspace::segmented(ui, &mut scope, &[t!("build-data-global").as_str(), t!("build-data-local").as_str()]);
                draft.scope = if scope == 0 { "GLOBAL".into() } else { "LOCAL".into() };
            });
        });
        ui.add_space(12.0);
        let ready = event_name_error(&draft.name, &names).is_none() && (!draft.has_data || types.contains(&draft.data_type));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add_enabled(ready, egui::Button::new(RichText::new(t!("build-data-create-app-event")).color(color(ui, Role::AccentText))).fill(color(ui, Role::Accent))).clicked() {
                create = true;
                keep = false;
            }
            if ui.button(t!("cancel")).clicked() {
                keep = false;
            }
        });
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            keep = false;
        }
    });
    if create_type {
        let name = new_event_data_type(editor.project.scope());
        draft.data_type = name;
        draft.has_data = true;
        keep = true;
    }
    if create {
        let mut event = AppEvent {
            name: draft.name.clone(),
            scope: draft.scope.clone(),
            description: draft.description.clone(),
            nullable: draft.nullable,
            ..Default::default()
        };
        if draft.has_data {
            event.data_type = draft.data_type.clone();
        }
        let project = editor.project.scope();
        project.app_events.push(event);
        schema.event_sel = project.app_events.len() - 1;
    } else if keep {
        schema.event_new = Some(draft);
    }
}

pub fn app_events(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui, detail: bool) {
    if !detail {
        event_create_dialog(schema, editor, ui);
    }
    let blocks: Vec<String> = editor.project.action_blocks.iter().filter(|b| b.page.is_none()).map(|b| b.name.clone()).collect();
    let project = editor.project.scope();
    if !detail {
        if crate::editor::canvas::workspace::nav_header_docs_tip(ui, &t!("build-data-app-events"), "https://docs.flutterflow.io/concepts/app-events", &t!("build-data-app-events-docs"), &t!("build-data-new-app-event")).clicked() {
            schema.event_new = Some(EventDraft::default());
        }
        if project.app_events.is_empty() { return; }
        crate::editor::left::search_box(ui, &mut schema.event_query, &t!("build-data-search-app-events"));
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
        if schema.event_sel == i || response.hovered() { ui.painter().rect_filled(rect, 5, color(ui, Role::SurfaceRaised)); }
        ui.painter().text(rect.left_center() + vec2(8.0, 0.0), egui::Align2::LEFT_CENTER, format!("ϟ  {}", e.name), egui::FontId::new(12.0, egui::FontFamily::Name("storyboard".into())), if bad { color(ui, Role::BuildEditorRed) } else if schema.event_sel == i { color(ui, Role::Text) } else { color(ui, Role::TextMuted) });
        ui.painter().text(rect.right_center() - vec2(5.0, 0.0), egui::Align2::RIGHT_CENTER, if e.scope == "GLOBAL" { t!("build-data-global") } else { t!("build-data-local") }, egui::FontId::new(11.0, egui::FontFamily::Name("storyboard".into())), color(ui, Role::TextMuted));
        if response.clicked() { schema.event_sel = i; }
    }
    return;
    }
    let i = schema.event_sel.min(project.app_events.len() - 1);
    let others = others_of(i);
    let types: Vec<String> = project.data_types.iter().map(|d| d.name.clone()).collect();
    let original_name = project.app_events[i].name.clone();
    let listeners = app_event_listeners(project, &original_name);
    let handler_params: Vec<(String, Option<(VarType, String)>)> = project.action_blocks.iter()
        .filter(|b| b.page.is_none())
        .map(|b| (b.name.clone(), b.params.iter().find(|p| p.name == "data").map(|p| (p.ty, p.data_type.clone()))))
        .collect();
    let mut action = None;
    let mut open_handler: Option<String> = None;
    let mut create_handler = false;
    let mut create_data_type = false;
    {
        let e = &mut project.app_events[i];
        ui.horizontal(|ui| {
            ui.label(RichText::new(&e.name).family(egui::FontFamily::Name("storyboard-bold".into())).size(15.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let menu = ui.button(RichText::new(fullapp_ui::control::icon::ELLIPSIS_VERTICAL.to_string()).font(fullapp_ui::control::lucide_light(14.0))).on_hover_text(t!("build-data-app-event-options"));
            egui::Popup::menu(&menu).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                    if ui.button(t!("build-data-duplicate-app-event")).clicked() { action = Some("dup"); ui.close(); }
                    if ui.button(t!("build-data-delete-app-event")).clicked() { schema.event_delete = Some(i); ui.close(); }
                });
            });
        });
        ui.label(RichText::new(if e.scope == "GLOBAL" { t!("build-data-global-event") } else { t!("build-data-local-event") }).color(color(ui, Role::TextMuted)).size(12.0));
        ui.add_space(12.0);
        ui.separator();
        ui.add_space(22.0);
        ui.vertical(|ui| {
            ui.set_max_width(640.0);
            ui.label(RichText::new(t!("build-data-event")).family(egui::FontFamily::Name("storyboard-bold".into())).size(13.0));
            ui.label(RichText::new(t!("build-data-event-help")).color(color(ui, Role::TextMuted)));
            ui.add_space(8.0);
            ui.label(RichText::new(t!("build-data-app-event-name")).color(color(ui, Role::TextMuted)));
            ui.add(egui::TextEdit::singleline(&mut e.name).desired_width(f32::INFINITY));
            if let Some(err) = event_name_error(&e.name, &others) { error_text(ui, &err); }
            if e.name != original_name {
                ui.label(RichText::new(t!("build-data-event-rename-warning")).color(color(ui, Role::BuildEditorYellow)).size(12.0));
            }
            ui.add_space(10.0);
            ui.label(RichText::new(t!("build-data-description")).color(color(ui, Role::TextMuted)));
            ui.add(egui::TextEdit::multiline(&mut e.description).hint_text(t!("build-data-event-description-hint")).desired_rows(3).desired_width(f32::INFINITY));
            ui.add_space(14.0);
            let mut include_data = !e.data_type.is_empty();
            let mut data_changed = false;
            ui.horizontal(|ui| {
                if ui.add(egui::Label::new(RichText::new(t!("build-data-include-event-data")).color(color(ui, Role::TextMuted))).sense(egui::Sense::click())).clicked() {
                    include_data = !include_data;
                    data_changed = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    data_changed |= crate::editor::property::toggle(ui, &mut include_data).changed();
                });
            });
            if data_changed { e.data_type = if include_data { types.first().cloned().unwrap_or_else(|| "Unset".into()) } else { String::new() }; }
            ui.label(RichText::new(t!("build-data-include-event-data-help")).color(color(ui, Role::TextMuted)).size(12.0));
            if include_data {
                if types.is_empty() {
                    ui.label(RichText::new(t!("build-data-create-data-type-help")).color(color(ui, Role::TextMuted)).size(12.0));
                    if ui.button(t!("build-data-create-data-type")).clicked() {
                        create_data_type = true;
                    }
                } else {
                    egui::ComboBox::from_id_salt("ev_data").selected_text(&e.data_type).show_ui(ui, |ui| {
                        for ty in &types { ui.selectable_value(&mut e.data_type, ty.clone(), ty); }
                    });
                    ui.checkbox(&mut e.nullable, t!("build-data-nullable"));
                    if !types.contains(&e.data_type) { error_text(ui, &t!("build-data-select-data-type")); }
                }
            }
            ui.add_space(22.0);
            ui.separator();
            ui.add_space(22.0);
            ui.label(RichText::new(t!("build-data-handling")).family(egui::FontFamily::Name("storyboard-bold".into())).size(13.0));
            ui.label(RichText::new(t!("build-data-handling-help")).color(color(ui, Role::TextMuted)));
            ui.horizontal(|ui| {
                ui.label(RichText::new(t!("build-data-scope")).color(color(ui, Role::TextMuted)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut scope = usize::from(e.scope == "LOCAL");
                    crate::editor::canvas::workspace::segmented(ui, &mut scope, &[t!("build-data-global").as_str(), t!("build-data-local").as_str()]);
                    e.scope = if scope == 0 { "GLOBAL".into() } else { "LOCAL".into() };
                });
            });
            ui.label(RichText::new(if e.scope == "GLOBAL" { t!("build-data-global-handling") } else { t!("build-data-local-handling") }).color(color(ui, Role::TextMuted)).size(12.0));
            if e.scope == "GLOBAL" {
                ui.add_space(10.0);
                ui.label(RichText::new(t!("build-data-app-event-handler-settings")).family(egui::FontFamily::Name("storyboard-bold".into())).size(13.0));
                ui.label(RichText::new(t!("build-data-action-block")).color(color(ui, Role::TextMuted)));
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("ev_handler").width((ui.available_width() - 140.0).max(120.0)).selected_text(if e.handler.is_empty() { t!("build-data-select-action-block") } else { e.handler.clone() }).show_ui(ui, |ui| {
                        ui.selectable_value(&mut e.handler, String::new(), t!("build-data-none"));
                        for block in &blocks { ui.selectable_value(&mut e.handler, block.clone(), block); }
                    });
                    if !e.handler.is_empty() && handler_params.iter().any(|(name, _)| name == &e.handler) {
                        if ui.small_button(t!("build-action-open-action-block")).clicked() {
                            open_handler = Some(e.handler.clone());
                        }
                    }
                });
                if e.handler.is_empty() || !handler_params.iter().any(|(name, _)| name == &e.handler) {
                    if ui.button(t!("build-data-create-handler-block")).clicked() {
                        create_handler = true;
                    }
                }
                if let Some(err) = handler_problem(&e.handler, &e.data_type, &handler_params) {
                    error_text(ui, &err);
                }
                if !e.data_type.is_empty() {
                    ui.label(RichText::new(t!("build-data-handler-data-help")).color(color(ui, Role::TextMuted)).size(12.0));
                }
                ui.checkbox(&mut e.wait, t!("build-data-wait-for-completion"));
            } else {
                ui.add_space(22.0);
                ui.separator();
                ui.add_space(22.0);
                ui.label(RichText::new(t!("build-data-app-event-listeners")).family(egui::FontFamily::Name("storyboard-bold".into())).size(13.0));
                ui.label(RichText::new(t!("build-data-app-event-listeners-help")).color(color(ui, Role::TextMuted)));
                ui.add_space(8.0);
                if listeners.is_empty() {
                    ui.label(RichText::new(t!("build-data-no-app-event-listeners")).color(color(ui, Role::TextMuted)).size(12.0));
                } else {
                    for listener in &listeners {
                        boxed(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(&listener.owner).strong());
                                    ui.label(RichText::new(format!("{} · {}", listener.trigger, listener.block)).color(color(ui, Role::TextMuted)).size(11.5));
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button(t!("build-action-open-action-block")).clicked() {
                                        open_handler = Some(listener.block.clone());
                                    }
                                });
                            });
                        });
                        ui.add_space(4.0);
                    }
                }
            }
        });
    }
    if create_data_type {
        let name = new_event_data_type(project);
        if let Some(e) = project.app_events.get_mut(i) {
            e.data_type = name;
        }
    }
    if create_handler {
        if let Some(name) = create_event_handler(project, i) {
            open_handler = Some(name);
        }
    }
    if let Some(d) = schema.event_delete {
        let name = project.app_events.get(d).map(|e| e.name.clone()).unwrap_or_default();
        boxed(ui, |ui| {
            ui.label(t!("build-data-delete-app-event-confirm", name = name.clone()));
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(RichText::new(t!("build-data-delete-app-event")).color(color(ui, Role::AccentText))).fill(color(ui, Role::BuildEditorRed))).clicked() {
                    action = Some("del");
                }
                if ui.button(t!("cancel")).clicked() {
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
    if let Some(name) = open_handler {
        if let Some(id) = project.action_blocks.iter().find(|b| b.name == name).map(|b| b.id) {
            editor.flow_editor = Some(crate::action::FlowEditor::new(crate::action::FlowTarget::Block(id), crate::core::model::Trigger::OnTap));
        }
    }
}

pub fn ai_agents(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    let project = editor.project.scope();
    if crate::editor::canvas::workspace::nav_header_docs_tip(ui, &t!("build-data-ai-agents"), "https://docs.flutterflow.io/integrations/ai-agents", &t!("build-data-ai-agents-docs"), &t!("build-data-new-agent")).clicked() {
        let name = unused_agent_name(&project.ai_agents);
        project.ai_agents.push(AiAgent { name, ..Default::default() });
        schema.agent_open = Some(project.ai_agents.len() - 1);
    }
    if project.ai_agents.is_empty() { return; }
    let mut del = None;
    for (i, a) in project.ai_agents.iter().enumerate() {
        boxed(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("✦").size(13.5).color(color(ui, Role::AccentHover)));
                ui.vertical(|ui| {
                    ui.label(RichText::new(&a.name).strong());
                    ui.label(RichText::new(format!("{} · {} · {}", provider_label(&a.provider), a.model, a.response_type)).color(color(ui, Role::TextMuted)).size(11.5));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("🗑").clicked() {
                        del = Some(i);
                    }
                    if ui.small_button(t!("edit")).clicked() {
                        schema.agent_open = Some(i);
                    }
                    if schema.agent_open == Some(i) {
                        ui.label(RichText::new("●").color(color(ui, Role::AccentHover)));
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
        ui.label(t!("build-data-agent-name"));
        ui.text_edit_singleline(&mut a.name);
        ui.end_row();
        ui.label(t!("build-data-description"));
        ui.add(egui::TextEdit::singleline(&mut a.description).desired_width(380.0));
        ui.end_row();
        ui.label(t!("build-data-model"));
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
    ui.label(RichText::new(t!("build-data-system-message")).strong());
    ui.add(egui::TextEdit::multiline(&mut a.system_message).desired_rows(4).desired_width(f32::INFINITY));
    ui.add_space(8.0);
    ui.label(RichText::new(t!("build-data-preloaded-messages")).strong());
    ui.label(RichText::new(t!("build-data-preloaded-messages-help")).color(color(ui, Role::TextMuted)).size(12.0));
    let mut del = None;
    for (k, m) in a.preloaded.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt(("role", k)).width(90.0).selected_text(m.key.clone()).show_ui(ui, |ui| {
                let (user, assistant) = ("user".to_string(), "assistant".to_string());
                ui.selectable_value(&mut m.key, user, t!("build-data-role-user"));
                ui.selectable_value(&mut m.key, assistant, t!("build-data-role-assistant"));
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
    if ui.small_button(t!("build-data-add-message")).clicked() {
        a.preloaded.push(kv("user", ""));
    }
    ui.add_space(8.0);
    ui.label(RichText::new(t!("build-data-model-parameters")).strong());
    egui::Grid::new("agent_params").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        ui.label(t!("build-data-temperature"));
        ui.add_enabled(!a.model.contains("gpt-5"), egui::Slider::new(&mut a.temperature, 0.0..=1.0).step_by(0.1));
        ui.end_row();
        ui.label(t!("build-data-top-p"));
        ui.add_enabled(!a.model.contains("gpt-5"), egui::Slider::new(&mut a.top_p, 0.0..=1.0).step_by(0.05));
        ui.end_row();
        ui.label(t!("build-data-max-tokens"));
        ui.add(egui::DragValue::new(&mut a.max_tokens).range(1..=128000));
        ui.end_row();
    });
    if a.model.contains("gpt-5") {
        ui.label(RichText::new(t!("build-data-gpt5-note")).color(color(ui, Role::TextMuted)).size(12.0));
    }
    ui.add_space(8.0);
    ui.label(RichText::new(t!("build-data-request-options")).strong());
    ui.horizontal(|ui| {
        let mut text = true;
        ui.add_enabled(false, egui::Checkbox::new(&mut text, t!("build-data-text")));
        ui.checkbox(&mut a.image, t!("build-data-image"));
        ui.add_enabled(a.provider == "GOOGLE", egui::Checkbox::new(&mut a.audio, t!("build-data-audio")))
            .on_disabled_hover_text(t!("build-data-google-only"));
        ui.add_enabled(a.provider == "GOOGLE", egui::Checkbox::new(&mut a.video, t!("build-data-video")))
            .on_disabled_hover_text(t!("build-data-google-only"));
        ui.add_enabled(a.provider != "OPENAI", egui::Checkbox::new(&mut a.pdf, "PDF"))
            .on_disabled_hover_text(t!("build-data-anthropic-google-only"));
    });
    ui.add_space(8.0);
    ui.label(RichText::new(t!("build-data-response-options")).strong());
    ui.horizontal(|ui| {
        for r in RESPONSE_TYPES {
            let label = match r {
                "MARKDOWN" => t!("build-data-markdown"),
                "JSON" => t!("build-data-json"),
                _ => t!("build-data-text"),
            };
            ui.radio_value(&mut a.response_type, r.to_string(), label);
        }
    });
    ui.add_space(10.0);
    ui.label(RichText::new(if a.provider == "GOOGLE" {
        t!("build-data-google-agents-note")
    } else {
        t!("build-data-cloud-agents-note")
    }).color(color(ui, Role::TextMuted)).size(12.0));
    ui.label(RichText::new(t!("build-data-agent-config-note")).color(color(ui, Role::BuildEditorYellow)).size(12.0));
}

pub fn agent_editor(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    if schema.agent_open.is_none() && !editor.project.ai_agents.is_empty() {
        schema.agent_open = Some(0);
    }
    let Some(i) = schema.agent_open.filter(|i| *i < editor.project.ai_agents.len()) else { return };
    ui.label(RichText::new(t!("build-data-ai-agent-title", name = editor.project.ai_agents[i].name.clone())).strong().size(15.0));
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(t!("build-data-provider")).color(color(ui, Role::TextMuted)));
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

pub fn test_pilot(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui, detail: bool) {
    crate::editor::test_pilot::show(schema, editor, ui, detail);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::{Action, Component, Node, Project};

    fn handler(event: &str, block: &str) -> Action {
        let mut call = crate::action::new_call(crate::action::def("add_local_app_event_handler").unwrap());
        call.params.insert("event".into(), event.into());
        call.params.insert("block".into(), block.into());
        Action::Do(call)
    }

    #[test]
    fn a_new_global_handler_matches_the_event_data() {
        let mut project = Project::blank("Handlers");
        project.data_types.push(DataType { name: "Cart".into(), fields: vec![], folder: String::new() });
        project.app_events.push(crate::editor::data::schema::AppEvent { name: "cart updated".into(), scope: "GLOBAL".into(), data_type: "Cart".into(), nullable: false, ..Default::default() });
        let name = create_event_handler(&mut project, 0).unwrap();
        assert_eq!(project.app_events[0].handler, name);
        let block = project.action_blocks.iter().find(|b| b.name == name).unwrap();
        assert_eq!((block.params[0].name.as_str(), block.params[0].ty, block.params[0].data_type.as_str()), ("data", VarType::DataType, "Cart"));
        let params = vec![(name.clone(), Some((VarType::DataType, "Cart".into())))];
        assert!(handler_problem(&name, "Cart", &params).is_none());
        assert!(handler_problem(&name, "User", &params).is_some());
        assert!(handler_problem("missing", "Cart", &params).is_some());
    }

    #[test]
    fn local_listeners_list_pages_widgets_and_components() {
        let mut project = Project::blank("Listeners");
        project.pages[0].on_load = vec![handler("cart updated", "refreshCart")];
        let mut button = Node::new(Kind::Button).on_tap(handler("cart updated", "toast"));
        button.name = "Save".into();
        project.pages[0].root.children.push(button);
        project.components.push(Component {
            id: crate::core::model::new_id(),
            name: "CartBadge".into(),
            root: Node::new(Kind::Column).on_tap(handler("cart updated", "badge")),
        });
        let found = app_event_listeners(&project, "cart updated");
        assert_eq!(found.len(), 3, "{found:?}");
        assert!(found.iter().any(|l| l.owner == "HomePage" && l.trigger == fullapp_i18n::t!("build-action-on-page-load") && l.block == "refreshCart"), "{found:?}");
        assert!(found.iter().any(|l| l.owner.contains("Save") && l.block == "toast"), "{found:?}");
        assert!(found.iter().any(|l| l.owner == "CartBadge · Column" && l.block == "badge"), "{found:?}");
        assert!(app_event_listeners(&project, "other").is_empty());
    }
}
