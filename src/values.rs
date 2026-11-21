//! App State and schema field tables aligned with captures 202–206.
use crate::app::*;
use crate::model::*;
use egui::{vec2, RichText, Ui};

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(if app.schema.values_tab == 2 {
                "App Constants"
            } else {
                "App State"
            })
            .strong()
            .size(20.0),
        );
        let mut tab = usize::from(app.schema.values_tab == 2);
        crate::workspace::segmented(ui, &mut tab, &["App State", "Constants"]);
        if app.schema.values_tab != 1 {
            app.schema.values_tab = if tab == 1 { 2 } else { 0 };
        }
        ui.hyperlink_to(
            "Docs",
            "https://docs.flutterflow.io/resources/data-representation/app-state/",
        );
        ui.menu_button("⋮", |ui| {
            if ui.button("Environment Values").clicked() {
                app.schema.values_tab = 1;
                ui.close();
            }
            if app.schema.values_tab == 1 && ui.button("App State").clicked() {
                app.schema.values_tab = 0;
                ui.close();
            }
        });
    });
    if app.schema.values_tab == 1 {
        crate::schema::env_values(app, ui);
        return;
    }
    let constant = app.schema.values_tab == 2;
    ui.label(
        RichText::new(if constant {
            "Add app-wide constant values that can be used throughout your project."
        } else {
            "Set up your elements that you want to keep stored in your local device."
        })
        .color(MUTED),
    );
    if !constant {
        ui.horizontal(|ui| {
            let mut secure =
                crate::settings::get(&app.project, "state.secure_persisted", "false") == "true";
            if crate::right::toggle(ui, &mut secure).changed() {
                app.project
                    .settings
                    .insert("state.secure_persisted".into(), secure.to_string());
            }
            ui.label("Secure persisted fields");
            // ⚠ with the original's text (panels/08-appvalues/hover-warn).
            ui.label(RichText::new("⚠").color(crate::app::YELLOW)).on_hover_text("Enable encrypted local storage for persisted app state fields.\n\nWarning: This only secures storage - values are exposed during network requests and should not contain API keys or secrets. This does not apply to Custom Authentication session data - see \"Store Auth Session Securely\" in Authentication settings.");
        });
    }
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let button_width = 132.0;
        ui.add_sized(
            [ui.available_width() - button_width - 12.0, 32.0],
            egui::TextEdit::singleline(&mut app.schema.values_search).hint_text(if constant {
                "Search for app constant..."
            } else {
                "Search for app state variable..."
            }),
        );
        if ui
            .add_sized(
                [button_width, 32.0],
                egui::Button::new(if constant {
                    "+ Add Constant"
                } else {
                    "+ Add Variable"
                })
                .fill(ACCENT),
            )
            .clicked()
        {
            let values = if constant {
                &mut app.project.constants
            } else {
                &mut app.project.app_state
            };
            let base = if constant { "constant" } else { "variable" };
            let n = (1..)
                .find(|n| !values.iter().any(|v| v.name == format!("{base}{n}")))
                .unwrap();
            values.push(Variable::new(&format!("{base}{n}"), VarType::String, ""));
        }
    });
    ui.add_space(12.0);
    let names = type_names(&app.project);
    let others: Vec<_> = if constant {
        &app.project.app_state
    } else {
        &app.project.constants
    }
    .iter()
    .map(|v| v.name.clone())
    .collect();
    let values = if constant {
        &mut app.project.constants
    } else {
        &mut app.project.app_state
    };
    if constant && values.is_empty() {
        // panels/08-appvalues/02-constants.
        ui.add_space((ui.available_height() / 2.0 - 60.0).max(20.0));
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("No App Constants").strong().size(15.0));
            ui.label(RichText::new("Add a constant to use across your app.").color(MUTED));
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
        &app.schema.values_search,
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

/// An app value's default as the original's App State shows it (the user's VocoStar, FlutterFlow 7.2.44:
/// evidence/vocostar-panels-20261120/flutterflow/09): a field with its type's icon (# for a number, T for a text, a
/// calendar for a date) and the type in grey until a value is typed; a list « ≡ List < String > › » and a struct
/// « + Tap to Edit Fields », opening their value (JSON) in place when clicked.
fn default_cell(ui: &mut Ui, value: &mut Variable, width: f32) {
    let editing_id = ui.id().with("editing-default");
    let compound = value.is_list || value.ty == VarType::DataType;
    let editing = ui.data(|d| d.get_temp::<bool>(editing_id)).unwrap_or(false);
    let (rect, response) = ui.allocate_exact_size(vec2(width, 32.0), egui::Sense::click());
    ui.painter().rect(rect, 6, PANEL, egui::Stroke::new(1.0, BORDER), egui::StrokeKind::Inside);
    let lucide = |_: char| egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into()));
    let icon = |ui: &Ui, glyph: &str, font: egui::FontId| { ui.painter().text(rect.left_center() + vec2(14.0, 0.0), egui::Align2::CENTER_CENTER, glyph, font, MUTED); };
    if compound && !editing {
        if value.is_list {
            // Three lines (the list icon).
            let c = rect.left_center() + vec2(14.0, 0.0);
            for dy in [-4.0, 0.0, 4.0] { ui.painter().line_segment([c + vec2(-5.0, dy), c + vec2(5.0, dy)], egui::Stroke::new(1.2, MUTED)); }
            ui.painter().text(rect.right_center() - vec2(14.0, 0.0), egui::Align2::CENTER_CENTER, '\u{e06f}'.to_string(), lucide('\u{e06f}'), MUTED);
            ui.painter().text(rect.left_center() + vec2(28.0, 0.0), egui::Align2::LEFT_CENTER, type_label(value), egui::FontId::proportional(13.0), TEXT);
        } else {
            icon(ui, "+", egui::FontId::proportional(15.0));
            ui.painter().text(rect.left_center() + vec2(28.0, 0.0), egui::Align2::LEFT_CENTER, "Tap to Edit Fields", egui::FontId::proportional(13.0), TEXT);
        }
        if response.clicked() { ui.data_mut(|d| d.insert_temp(editing_id, true)); }
        return;
    }
    let glyph = match value.ty { VarType::Integer | VarType::Double => "#", VarType::DateTime => "▦", _ => "T" };
    icon(ui, glyph, egui::FontId::proportional(13.0));
    let inner = egui::Rect::from_min_max(rect.min + vec2(26.0, 0.0), rect.max - vec2(8.0, 0.0));
    let hint = RichText::new(if compound { "JSON".to_string() } else { type_label(value) }).color(MUTED);
    let edit = ui.put(inner, egui::TextEdit::singleline(&mut value.default).frame(false).hint_text(hint).vertical_align(egui::Align::Center));
    if compound && edit.lost_focus() { ui.data_mut(|d| d.insert_temp(editing_id, false)); }
}

pub(crate) fn type_label(value: &Variable) -> String {
    let base = match value.ty {
        VarType::DataType => format!("Data ({})", value.data_type),
        VarType::Enum => format!("Enum ({})", value.data_type),
        VarType::ImagePath => "Image Path".into(),
        _ => value.ty.label().into(),
    };
    if value.is_list {
        format!("List < {base} >")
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
            let width = ui.available_width().max(680.0);
            let name_width = width * if persisted { 0.33 } else { 0.36 };
            let type_width = width * if persisted { 0.16 } else { 0.25 };
            let persisted_width = if persisted { width * 0.06 } else { 0.0 };
            let actions_width = if duplicate { 100.0 } else { 72.0 };
            let default_width = width
                - name_width
                - type_width
                - persisted_width
                - actions_width
                - if persisted { 40.0 } else { 32.0 };
            egui::Grid::new("resource_fields")
                .num_columns(if persisted { 5 } else { 4 })
                .min_row_height(36.0)
                .spacing(vec2(8.0, 8.0))
                .show(ui, |ui| {
                    // panels/07-datatypes/hover-fieldinfo.
                    // Data types show ⓘ beside Field Name and Default Value (panels/07-datatypes); app values don't (panels/08-appvalues).
                    let name_label = table_label(ui, name_width, RichText::new(if duplicate { "Field Name  ⓘ" } else { "Field Name" }).color(MUTED));
                    if duplicate { name_label.on_hover_text("Double click the field name to rename it."); }
                    table_label(ui, type_width, RichText::new("Data Type").color(MUTED));
                    if persisted {
                        table_label(ui, persisted_width, RichText::new("Persisted").color(MUTED));
                    }
                    let default_label = table_label(
                        ui,
                        default_width,
                        RichText::new(if duplicate { "Default Value  ⓘ" } else { "Default Value" }).color(MUTED),
                    );
                    if duplicate { default_label.on_hover_text("The default value returned when you try to read\na field that does not exist in the data.\nNote: This does not actually set the field when a\ndata type item is created."); }
                    table_label(ui, actions_width, RichText::new("Actions").color(MUTED));
                    ui.end_row();
                    for (i, value) in values.iter_mut().enumerate() {
                        if !value.name.to_lowercase().contains(&query) {
                            continue;
                        }
                        ui.push_id(i, |ui| {
                            ui.allocate_ui_with_layout(
                                vec2(name_width, 32.0),
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    ui.set_min_width(name_width);
                                    ui.label(
                                        RichText::new("\u{eff6}")
                                            .family(egui::FontFamily::Name("material".into()))
                                            .size(14.0)
                                            .color(MUTED),
                                    );
                                    ui.label(
                                        RichText::new(&value.name).family(egui::FontFamily::Name(
                                            "storyboard-bold".into(),
                                        )),
                                    );
                                },
                            );
                        });
                        table_label(
                            ui,
                            type_width,
                            RichText::new(type_label(value)).color(MUTED),
                        );
                        if persisted {
                            table_label(
                                ui,
                                persisted_width,
                                RichText::new(value.persisted.to_string()).color(MUTED),
                            );
                        }
                        ui.push_id(("default", i), |ui| {
                            ui.set_width(default_width);
                            if value.ty == VarType::Boolean && !value.is_list {
                                let mut enabled = value.default == "true";
                                if crate::right::toggle(ui, &mut enabled).changed() {
                                    value.default = enabled.to_string();
                                }
                            } else if !duplicate {
                                default_cell(ui, value, default_width);
                            } else {
                                ui.add_sized([default_width, 32.0], egui::TextEdit::singleline(&mut value.default));
                            }
                        });
                        ui.push_id(("actions", i), |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 2.0;
                                if duplicate
                                    && ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new("\u{ef7f}")
                                                    .family(egui::FontFamily::Name(
                                                        "material".into(),
                                                    ))
                                                    .size(15.0),
                                            )
                                            .small()
                                            .frame(false),
                                        )
                                        .on_hover_text("Duplicate this field")
                                        .clicked()
                                {
                                    copy = Some(i);
                                }
                                let edit = ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new("\u{f00d}")
                                                .family(egui::FontFamily::Name("material".into()))
                                                .size(15.0),
                                        )
                                        .small()
                                        .frame(false),
                                    )
                                    .on_hover_text(if duplicate { "Edit the field properties" } else { "Edit this variable's properties" });
                                if edit.clicked() {
                                    editing = Some(i);
                                }
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new("\u{efaa}")
                                                .family(egui::FontFamily::Name("material".into()))
                                                .size(15.0),
                                        )
                                        .small()
                                        .frame(false),
                                    )
                                    .on_hover_text(if duplicate { "Delete this field" } else { "Delete this variable" })
                                    .clicked()
                                {
                                    remove = Some(i);
                                }
                            });
                        });
                        ui.end_row();
                        let y = ui.cursor().top() - 4.0;
                        ui.painter().hline(
                            ui.max_rect().x_range(),
                            y,
                            egui::Stroke::new(1.0, BORDER.gamma_multiply(0.5)),
                        );
                    }
                });
        });
    if let Some(i) = editing.filter(|index| *index < values.len()) {
        let value = &mut values[i];
        let mut open = true;
        let mut done = false;
        let mut error: Option<String> = None;
        egui::Window::new("Edit Field")
            .id(editor_id.with("window"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(320.0)
            .show(ui.ctx(), |ui| {
                crate::workspace::resource_style(ui);
                ui.set_width(300.0);
                // As FlutterFlow's name field: what isn't a letter, a digit or `_` is dropped as it is typed.
                if ui.add(
                    egui::TextEdit::singleline(&mut value.name)
                        .hint_text("Field Name")
                        .desired_width(f32::INFINITY),
                ).changed() {
                    value.name = crate::inspector::variable_name_text(&value.name);
                }
                crate::schema::type_combo(ui, ("field_type", i), &mut value.ty);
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
                ui.checkbox(&mut value.is_list, "Is List");
                if persisted {
                    ui.checkbox(&mut value.persisted, "Persisted");
                }
                // FlutterFlow's check and messages (variableNameValidator, 7.2.41: shots/chasse-bugs/ff/C8): « class »
                // was taken here ("Enter a valid field name" for less), and its export didn't compile.
                let others: Vec<&str> = other_names.iter().map(String::as_str)
                    .chain(names.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, n)| n.as_str())).collect();
                error = crate::inspector::variable_name_error(&value.name, &others);
                if let Some(error) = &error {
                    ui.colored_label(RED, error.as_str());
                }
                if ui.add_enabled(error.is_none(), egui::Button::new("Done")).clicked() {
                    done = true;
                }
            });
        // A name FlutterFlow refuses isn't kept: closed with one, the field gets back the name it had.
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
        ui.label(RichText::new("No fields created").color(MUTED));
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
        let code = crate::codegen::app_state_file(&p).text;
        assert!(code.contains("String get apiVersion => 'v1';"));
        assert!(!code.contains("set apiVersion"));
        let rt = crate::render::Runtime::from_project(&p);
        assert_eq!(rt.resolve("API {{apiVersion}}"), "API v1");
        let mut list = Variable::new("versions", VarType::Integer, "[1,2,3]");
        list.is_list = true;
        p.constants.push(list);
        assert!(crate::codegen::app_state_file(&p)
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
        let shared = crate::codegen::app_state_file(&project).text;
        assert!(shared.contains("List<int> _counts = [1, 2, 3]"));
        assert!(shared.contains("prefs.setString('counts', jsonEncode("));
        // The key of the apps exported before (`ff_counts`) is read when the new one is absent.
        assert!(shared.contains("prefs.get('counts') ?? prefs.get('ff_counts')"), "{shared}");
        assert!(shared.contains("(value as List).map((item) => (item as num).toInt()).toList()"));
        project
            .app_state
            .push(Variable::new("precise", VarType::Double, "1.23456789"));
        assert!(crate::codegen::app_state_file(&project)
            .text
            .contains("double _precise = 1.23456789"));
        project
            .settings
            .insert("state.secure_persisted".into(), "true".into());
        let secure = crate::codegen::app_state_file(&project).text;
        assert!(secure.contains("FlutterSecureStorage"));
        assert!(secure.contains("_persistSecure('counts', jsonEncode("));
        assert!(secure.contains("await _secureStorage.read(key: 'counts') ?? await _secureStorage.read(key: 'ff_counts')"));
        assert!(!secure.contains("prefs.setString("));
        assert!(crate::codegen::pubspec(&project)
            .text
            .contains("flutter_secure_storage:"));
        let empty = DataType {
            name: "Empty".into(),
            fields: vec![],
            folder: String::new(),
        };
        assert!(crate::codegen::struct_file(&crate::codegen::Names::STANDARD, &empty)
            .text
            .contains("EmptyStruct();"));
        let restored: Project =
            serde_json::from_str(&serde_json::to_string(&project).unwrap()).unwrap();
        assert_eq!(restored, project);
    }
}
