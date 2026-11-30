use crate::core::model::*;
use egui::{vec2, RichText, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use crate::editor::tone::ff;
use crate::editor::Editor;
use crate::editor::data::schema::SchemaUi;

pub fn page(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(if schema.values_tab == 2 {
                t!("build-data-app-constants")
            } else {
                t!("build-data-app-state")
            })
            .strong()
            .size(20.0),
        );
        let mut tab = usize::from(schema.values_tab == 2);
        crate::editor::canvas::workspace::segmented(ui, &mut tab, &[t!("build-data-app-state").as_str(), t!("build-data-constants").as_str()]);
        if schema.values_tab != 1 {
            schema.values_tab = if tab == 1 { 2 } else { 0 };
        }
        ui.add_space(4.0);
        crate::editor::canvas::workspace::docs_pill(ui, "https://docs.flutterflow.io/resources/data-representation/app-state/");
    });
    if schema.values_tab == 1 {
        crate::editor::data::schema::env_values(editor, ui);
        return;
    }
    let constant = schema.values_tab == 2;
    ui.label(
        RichText::new(if constant {
            t!("build-data-constants-help")
        } else {
            t!("build-data-app-state-help")
        })
        .color(color(ui, Role::TextMuted)),
    );
    if !constant {
        let interact = ui.spacing().interact_size.y;
        ui.spacing_mut().interact_size.y = 20.0;
        ui.horizontal(|ui| {
            let mut secure = crate::core::project_setting::state::SECURE_PERSISTED.on(&editor.project);
            if crate::editor::property::toggle(ui, &mut secure).changed() {
                crate::core::project_setting::state::SECURE_PERSISTED.set(editor.project.scope(), secure);
            }
            ui.label(t!("build-data-secure-persisted-fields"));
            ui.label(RichText::new("⚠").color(color(ui, Role::BuildEditorYellow))).on_hover_ui(|ui| {
                ui.set_max_width(334.0);
                ui.label(RichText::new(t!("build-data-secure-persisted-help")).size(13.0));
                ui.add_space(6.0);
                ui.label(RichText::new(t!("build-data-secure-persisted-warning")).size(13.0));
                ui.style_mut().visuals.hyperlink_color = color(ui, Role::BuildDataLinkWarm);
                ui.hyperlink_to(t!("build-data-secure-api-practices"),
                    "https://docs.flutterflow.io/resources/backend-logic/security-best-practices/");
            });
        });
        ui.spacing_mut().interact_size.y = interact;
    }
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let button_width = 132.0;
        let search_width = (ui.available_width() - button_width - 12.0).max(80.0);
        ui.allocate_ui_with_layout(vec2(search_width, 32.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_width(search_width);
            crate::editor::left::search_box(ui, &mut schema.values_search, &if constant {
                t!("build-data-search-app-constant")
            } else {
                t!("build-data-search-app-state")
            });
        });
        if ui
            .add_sized(
                [button_width, 32.0],
                egui::Button::new(if constant {
                    t!("build-data-add-constant")
                } else {
                    t!("build-data-add-variable")
                })
                .fill(color(ui, Role::Accent)),
            )
            .clicked()
        {
            let values = if constant {
                &mut *editor.project.part(|p| &mut p.constants)
            } else {
                &mut *editor.project.part(|p| &mut p.app_state)
            };
            let base = if constant { "constant" } else { "variable" };
            let n = (1..)
                .find(|n| !values.iter().any(|v| v.name == format!("{base}{n}")))
                .unwrap();
            values.push(Variable::new(&format!("{base}{n}"), VarType::String, ""));
        }
    });
    let names = type_names(&editor.project);
    let others: Vec<_> = if constant {
        &editor.project.app_state
    } else {
        &editor.project.constants
    }
    .iter()
    .map(|v| v.name.clone())
    .collect();
    let values = if constant {
        &mut *editor.project.part(|p| &mut p.constants)
    } else {
        &mut *editor.project.part(|p| &mut p.app_state)
    };
    if constant && values.is_empty() {
        ui.add_space((ui.available_height() / 2.0 - 120.0).max(20.0));
        ui.vertical_centered(|ui| {
            let path = &*crate::repo::root().join("asset/empty-app-constants.png").to_string_lossy().into_owned();
            let (rect, _) = ui.allocate_exact_size(vec2(240.0, 195.0), egui::Sense::hover());
            crate::render::media::paint(ui.painter(), path, rect, ImageFit::Contain, 0.0);
            ui.add_space(15.0);
            ui.label(RichText::new(t!("build-data-no-app-constants")).strong().size(15.0));
            ui.add_space(2.0);
            ui.label(RichText::new(t!("build-data-add-constant-help")).color(color(ui, Role::TextMuted)));
        });
        return;
    }
    field_table(
        ui,
        values,
        !constant,
        false,
        &names,
        &others,
        &schema.values_search,
    );
}

pub(crate) fn type_names(project: &Project) -> Vec<String> {
    project
        .data_types
        .iter()
        .map(|d| d.name.clone())
        .chain(project.enums.iter().map(|e| format!("enum:{}", e.name)))
        .collect()
}

fn default_cell(ui: &mut Ui, value: &mut Variable, width: f32) {
    let editing_id = ui.id().with("editing-default");
    let compound = value.is_list || value.ty == VarType::DataType;
    let editing = ui.data(|d| d.get_temp::<bool>(editing_id)).unwrap_or(false);
    let (rect, response) = ui.allocate_exact_size(vec2(width, 32.0), egui::Sense::click());
    ui.painter().rect(rect, 6, color(ui, Role::SurfacePanel), egui::Stroke::new(1.0, color(ui, Role::Line)), egui::StrokeKind::Inside);
    let lucide = |_: char| egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into()));
    let icon = |ui: &Ui, glyph: &str, font: egui::FontId| { ui.painter().text(rect.left_center() + vec2(14.0, 0.0), egui::Align2::CENTER_CENTER, glyph, font, color(ui, Role::TextMuted)); };
    if compound && !editing {
        if value.is_list {
            let c = rect.left_center() + vec2(14.0, 0.0);
            for dy in [-4.0, 0.0, 4.0] { ui.painter().line_segment([c + vec2(-5.0, dy), c + vec2(5.0, dy)], egui::Stroke::new(1.2, color(ui, Role::TextMuted))); }
            ui.painter().text(rect.right_center() - vec2(14.0, 0.0), egui::Align2::CENTER_CENTER, '\u{e06f}'.to_string(), lucide('\u{e06f}'), color(ui, Role::TextMuted));
            ui.painter().text(rect.left_center() + vec2(28.0, 0.0), egui::Align2::LEFT_CENTER, type_label(value), egui::FontId::proportional(13.0), color(ui, Role::Text));
        } else {
            icon(ui, "+", egui::FontId::proportional(15.0));
            ui.painter().text(rect.left_center() + vec2(28.0, 0.0), egui::Align2::LEFT_CENTER, t!("build-data-tap-to-edit-fields"), egui::FontId::proportional(13.0), color(ui, Role::Text));
        }
        if response.clicked() { ui.data_mut(|d| d.insert_temp(editing_id, true)); }
        return;
    }
    let glyph = match value.ty { VarType::Integer | VarType::Double => "#", VarType::DateTime => "▦", _ => "T" };
    icon(ui, glyph, egui::FontId::proportional(13.0));
    let inner = egui::Rect::from_min_max(rect.min + vec2(26.0, 0.0), rect.max - vec2(8.0, 0.0));
    let hint = RichText::new(if compound { "JSON".to_string() } else { type_label(value) }).color(color(ui, Role::TextMuted));
    let edit = ui.put(inner, egui::TextEdit::singleline(&mut value.default).frame(false).hint_text(hint).vertical_align(egui::Align::Center));
    if compound && edit.lost_focus() { ui.data_mut(|d| d.insert_temp(editing_id, false)); }
}

pub(crate) fn type_label(value: &Variable) -> String {
    let base = match value.ty {
        VarType::DataType => format!("{} ({})", ff("Data"), value.data_type),
        VarType::Enum => format!("{} ({})", ff("Enum"), value.data_type),
        VarType::ImagePath => t!("build-data-image-path"),
        _ => ff(value.ty.label()),
    };
    if value.is_list {
        format!("{} < {base} >", ff("List"))
    } else {
        base
    }
}

pub(crate) fn field_table(
    ui: &mut Ui,
    values: &mut Vec<Variable>,
    persisted: bool,
    duplicate: bool,
    types: &[String],
    other_names: &[String],
    query: &str,
) {
    let query = query.to_lowercase();
    let names: Vec<_> = values.iter().map(|v| v.name.clone()).collect();
    let editor_id = ui.id().with(("field_editor", persisted, duplicate));
    let mut editing = ui.ctx().data_mut(|data| data.get_temp::<usize>(editor_id));
    let mut remove = None;
    let mut copy = None;
    egui::ScrollArea::horizontal()
        .id_salt("field_table_scroll")
        .show(ui, |ui| {
            if persisted { ui.add_space(12.0); }
            let available = ui.available_width().max(680.0);
            let table_width = if duplicate { (available - 28.0).max(680.0) } else { available };
            let columns = if persisted { 5.0 } else { 4.0 };
            let usable = table_width - 8.0 * (columns - 1.0);
            let name_width = usable * if persisted { 0.33 } else { 0.40 };
            let type_width = usable * if persisted { 0.16 } else { 0.245 };
            let persisted_width = if persisted { usable * 0.075 } else { 0.0 };
            let actions_width = if duplicate { 75.0 } else { 60.0 };
            let default_width = usable - name_width - type_width - persisted_width - actions_width;
            let table_x = ui.max_rect().x_range();
            egui::Grid::new("resource_fields")
                .num_columns(if persisted { 5 } else { 4 })
                .min_row_height(if persisted { 32.0 } else { 36.0 })
                .spacing(vec2(8.0, 8.0))
                .show(ui, |ui| {
                    let muted = color(ui, Role::TextMuted);
                    let name_label = table_header(ui, name_width, &t!("build-data-field-name"), duplicate, false);
                    if duplicate { name_label.on_hover_text(t!("build-data-rename-field-help")); }
                    table_label(ui, type_width, RichText::new(t!("build-data-data-type")).color(muted));
                    if persisted {
                        table_label(ui, persisted_width, RichText::new(t!("build-data-persisted")).color(muted));
                    }
                    let default_label = table_header(ui, default_width, &t!("build-data-default-value"), duplicate, false);
                    if duplicate { default_label.on_hover_text(t!("build-data-default-value-help")); }
                    table_header(ui, actions_width, &t!("build-data-actions"), false, true);
                    ui.end_row();
                    for (i, value) in values.iter_mut().enumerate() {
                        if !value.name.to_lowercase().contains(&query) {
                            continue;
                        }
                        ui.push_id(i, |ui| {
                            let (rect, response) = ui.allocate_exact_size(vec2(name_width, 32.0), egui::Sense::click());
                            ui.painter().text(rect.left_center() + vec2(6.0, 0.0), egui::Align2::CENTER_CENTER,
                                '\u{eff6}', egui::FontId::new(14.0, egui::FontFamily::Name("material".into())), color(ui, Role::TextMuted));
                            ui.painter().text(rect.left_center() + vec2(21.0, 0.0), egui::Align2::LEFT_CENTER,
                                &value.name, egui::FontId::new(13.0, egui::FontFamily::Name("storyboard-bold".into())), color(ui, Role::Text));
                            if response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                editing = Some(i);
                                ui.ctx().data_mut(|d| d.insert_temp(editor_id.with("anchor"), rect.center_bottom() + vec2(0.0, 4.0)));
                            }
                        });
                        let type_response = table_label(
                            ui,
                            type_width,
                            RichText::new(type_label(value)).color(muted),
                        );
                        if ui.interact(type_response.rect, type_response.id.with("edit"), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            editing = Some(i);
                            ui.ctx().data_mut(|d| d.insert_temp(editor_id.with("anchor"), type_response.rect.center_bottom() + vec2(0.0, 4.0)));
                        }
                        if persisted {
                            table_label(
                                ui,
                                persisted_width,
                                RichText::new(value.persisted.to_string()).color(muted),
                            );
                        }
                        ui.push_id(("default", i), |ui| {
                            ui.set_width(default_width);
                            if value.ty == VarType::Boolean && !value.is_list {
                                let mut enabled = value.default == "true";
                                if crate::editor::property::toggle(ui, &mut enabled).changed() {
                                    value.default = enabled.to_string();
                                }
                            } else if !duplicate {
                                default_cell(ui, value, default_width);
                            } else {
                                ui.add_sized([default_width - 32.0, 32.0], egui::TextEdit::singleline(&mut value.default));
                            }
                        });
                        ui.push_id(("actions", i), |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 12.0;
                                if duplicate
                                    && ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new('\u{ef7f}'.to_string())
                                                    .family(egui::FontFamily::Name(
                                                        "material".into(),
                                                    ))
                                                    .size(15.0),
                                            )
                                            .small()
                                            .frame(false),
                                        )
                                        .on_hover_text(t!("build-data-duplicate-field"))
                                        .clicked()
                                {
                                    copy = Some(i);
                                }
                                let edit = ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new('\u{f00d}'.to_string())
                                                .family(egui::FontFamily::Name("material".into()))
                                                .size(15.0),
                                        )
                                        .small()
                                        .frame(false),
                                    )
                                    .on_hover_text(if duplicate { t!("build-data-edit-field-properties") } else { t!("build-data-edit-variable-properties") });
                                if edit.clicked() {
                                    editing = Some(i);
                                    ui.ctx().data_mut(|d| d.insert_temp(editor_id.with("anchor"), edit.rect.center_bottom() + vec2(0.0, 4.0)));
                                }
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new('\u{efaa}'.to_string())
                                                .family(egui::FontFamily::Name("material".into()))
                                                .size(15.0),
                                        )
                                        .small()
                                        .frame(false),
                                    )
                                    .on_hover_text(if duplicate { t!("build-data-delete-field") } else { t!("build-data-delete-variable") })
                                    .clicked()
                                {
                                    remove = Some(i);
                                }
                            });
                        });
                        ui.end_row();
                        let y = ui.cursor().top() - 4.0;
                        ui.painter().hline(
                            table_x,
                            y,
                            egui::Stroke::new(1.0, color(ui, Role::BuildDataRule)),
                        );
                    }
                });
        });
    if let Some(i) = editing.filter(|index| *index < values.len()) {
        let value = &mut values[i];
        let mut open = true;
        let mut done = false;
        let mut error: Option<String> = None;
        let anchor = ui.ctx().data_mut(|d| d.remove_temp::<egui::Pos2>(editor_id.with("anchor")));
        let mut window = egui::Window::new(t!("build-data-edit-field"))
            .id(editor_id.with("window"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(320.0)
            .pivot(egui::Align2::CENTER_TOP)
            .constrain(true);
        if let Some(anchor) = anchor { window = window.current_pos(anchor); }
        window.show(ui.ctx(), |ui| {
                crate::editor::canvas::workspace::resource_style(ui);
                ui.set_width(300.0);
                ui.label(RichText::new(t!("build-data-field-name")).size(12.0).color(color(ui, Role::TextMuted)));
                if ui.add(
                    egui::TextEdit::singleline(&mut value.name)
                        .hint_text(t!("build-data-field-name"))
                        .desired_width(f32::INFINITY),
                ).changed() {
                    value.name = crate::editor::property::inspector::variable_name_text(&value.name);
                }
                ui.add_space(2.0);
                ui.label(RichText::new(t!("build-data-data-type")).size(12.0).color(color(ui, Role::TextMuted)));
                crate::editor::data::schema::type_combo(ui, ("field_type", i), &mut value.ty);
                if matches!(value.ty, VarType::DataType | VarType::Enum) {
                    egui::ComboBox::from_id_salt(("field_data_type", i))
                        .selected_text(&value.data_type)
                        .show_ui(ui, |ui| {
                            for name in types.iter().filter(|name| {
                                name.starts_with("enum:") == (value.ty == VarType::Enum)
                            }) {
                                let name = name.trim_start_matches("enum:");
                                ui.selectable_value(&mut value.data_type, name.to_owned(), name);
                            }
                        });
                }
                ui.checkbox(&mut value.is_list, t!("build-data-is-list"));
                if persisted {
                    ui.checkbox(&mut value.persisted, t!("build-data-persisted"));
                }
                ui.add_space(2.0);
                ui.label(RichText::new(t!("build-data-default-value")).size(12.0).color(color(ui, Role::TextMuted)));
                ui.push_id(("edit-default", i), |ui| default_cell(ui, value, 300.0));
                let others: Vec<&str> = other_names.iter().map(String::as_str)
                    .chain(names.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, n)| n.as_str())).collect();
                error = crate::editor::property::inspector::variable_name_error(&value.name, &others);
                if let Some(error) = &error {
                    ui.colored_label(color(ui, Role::BuildEditorRed), error.as_str());
                }
                if ui.add_enabled(error.is_none(), egui::Button::new(t!("done"))).clicked() {
                    done = true;
                }
            });
        let original = editor_id.with("original");
        if !open || done {
            if error.is_some() {
                if let Some(name) = ui.ctx().data(|d| d.get_temp::<String>(original)) { values[i].name = name; }
            }
            ui.ctx().data_mut(|d| d.remove::<String>(original));
            editing = None;
        } else if ui.ctx().data(|d| d.get_temp::<String>(original)).is_none() {
            let name = values[i].name.clone();
            ui.ctx().data_mut(|d| d.insert_temp(original, name));
        }
    } else {
        editing = None;
    }
    if let Some(i) = copy {
        let mut value = values[i].clone();
        let base = value.name.clone();
        value.name = (1..)
            .map(|n| format!("{base}Copy{n}"))
            .find(|name| !names.contains(name) && !other_names.contains(name))
            .unwrap();
        values.insert(i + 1, value);
    }
    if let Some(i) = remove {
        values.remove(i);
        editing = None;
    }
    ui.ctx().data_mut(|data| {
        if let Some(index) = editing {
            data.insert_temp(editor_id, index);
        } else {
            data.remove::<usize>(editor_id);
        }
    });
    if values.is_empty() {
        ui.label(RichText::new(t!("build-data-no-fields-created")).color(color(ui, Role::TextMuted)));
    }
}

fn table_label(ui: &mut Ui, width: f32, text: RichText) -> egui::Response {
    ui.allocate_ui_with_layout(
        vec2(width, 32.0),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_min_width(width);
            ui.set_max_width(width);
            ui.label(text)
        },
    ).inner
}

fn table_header(ui: &mut Ui, width: f32, text: &str, info: bool, centre: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 32.0), egui::Sense::hover());
    let font = egui::FontId::new(13.0, egui::FontFamily::Name("storyboard".into()));
    let left = if text == t!("build-data-field-name") { 22.0 } else { 0.0 };
    let galley = ui.painter().layout_no_wrap(text.to_string(), font.clone(), color(ui, Role::TextMuted));
    let x = if centre { rect.center().x - galley.size().x / 2.0 } else { rect.left() + left };
    let at = egui::pos2(x, rect.center().y - galley.size().y / 2.0);
    let text_rect = egui::Rect::from_min_size(at, galley.size());
    ui.painter().galley(at, galley, color(ui, Role::TextMuted));
    if info {
        ui.painter().text(egui::pos2(text_rect.right() + 6.0, rect.center().y), egui::Align2::LEFT_CENTER,
            "\u{e33d}", egui::FontId::new(14.0, egui::FontFamily::Name("material".into())), color(ui, Role::TextMuted));
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_projects_load_without_constants() {
        let mut json = serde_json::to_value(Project::blank("Legacy")).unwrap();
        json.as_object_mut().unwrap().remove("constants");
        let p: Project = serde_json::from_value(json).unwrap();
        assert!(p.constants.is_empty());
    }

    #[test]
    fn constants_export_as_read_only_values() {
        let mut p = Project::blank("Constants");
        p.constants
            .push(Variable::new("apiVersion", VarType::String, "v1"));
        let code = crate::export::codegen::app_state_file(&p).text;
        assert!(code.contains("String get apiVersion => 'v1';"));
        assert!(!code.contains("set apiVersion"));
        let rt = crate::render::Runtime::from_project(&p);
        assert_eq!(rt.resolve("API {{apiVersion}}"), "API v1");
        let mut list = Variable::new("versions", VarType::Integer, "[1,2,3]");
        list.is_list = true;
        p.constants.push(list);
        assert!(crate::export::codegen::app_state_file(&p)
            .text
            .contains("List<int>.unmodifiable([1, 2, 3])"));
    }

    #[test]
    fn persisted_lists_and_secure_state_generate_working_storage_paths() {
        let mut project = Project::blank("Persisted state");
        let mut values = Variable::new("counts", VarType::Integer, "[1,2,3]");
        values.is_list = true;
        values.persisted = true;
        project.app_state.push(values);
        let shared = crate::export::codegen::app_state_file(&project).text;
        assert!(shared.contains("List<int> _counts = [1, 2, 3]"));
        assert!(shared.contains("prefs.setString('counts', jsonEncode("));
        assert!(shared.contains("prefs.get('counts') ?? prefs.get('ff_counts')"), "{shared}");
        assert!(shared.contains("(value as List).map((item) => (item as num).toInt()).toList()"));
        project
            .app_state
            .push(Variable::new("precise", VarType::Double, "1.23456789"));
        assert!(crate::export::codegen::app_state_file(&project)
            .text
            .contains("double _precise = 1.23456789"));
        crate::core::project_setting::state::SECURE_PERSISTED.set(&mut project, true);
        let secure = crate::export::codegen::app_state_file(&project).text;
        assert!(secure.contains("FlutterSecureStorage"));
        assert!(secure.contains("_persistSecure('counts', jsonEncode("));
        assert!(secure.contains("await _secureStorage.read(key: 'counts') ?? await _secureStorage.read(key: 'ff_counts')"));
        assert!(!secure.contains("prefs.setString("));
        assert!(crate::export::codegen::pubspec(&project)
            .text
            .contains("flutter_secure_storage:"));
        let empty = DataType {
            name: "Empty".into(),
            fields: vec![],
            folder: String::new(),
        };
        assert!(crate::export::codegen::struct_file(&crate::export::codegen::Names::STANDARD, &empty)
            .text
            .contains("EmptyStruct();"));
        let restored: Project =
            serde_json::from_str(&serde_json::to_string(&project).unwrap()).unwrap();
        assert_eq!(restored, project);
    }
}
