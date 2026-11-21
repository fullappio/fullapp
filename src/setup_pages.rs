//! Project setup screens based on FlutterFlow's published screenshots and AOT labels.
use crate::{app::*, model::*, project_settings, settings::{get, rows, set_rows}};
use egui::{vec2, RichText, Ui};

const PERMISSION_ROWS: &[(&str, &str)] = &[
    ("Bluetooth", "Bluetooth"), ("Face ID", "Biometrics"), ("Calendar", "Calendar"),
    ("Camera", "Camera"), ("Contacts", "Contacts"), ("Location", "Location"),
    ("Microphone", "Microphone"), ("Notifications", "Notifications"), ("Photo Library", "Photo Library"),
];
/// The alpha warning triangle beside the desktop platforms (sampled on settings/platforms.png).
const ORANGE: egui::Color32 = egui::Color32::from_rgb(0xF8, 0x79, 0x39);
const DEPENDENCY_TABS: &[&str] = &[
    "FlutterFlow Libraries", "Custom Pub Dependencies", "Custom Class Sources", "FlutterFlow Pub Dependencies",
];

fn note(ui: &mut Ui, text: &str) {
    crate::settings_ui::note(ui, text);
}
fn row_label(ui: &mut Ui, text: impl Into<egui::WidgetText>, width: f32, height: f32) -> egui::Response {
    ui.allocate_ui_with_layout(vec2(width, height), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_min_size(vec2(width, height));
        ui.add(egui::Label::new(text).sense(egui::Sense::click()))
    }).inner
}
/// The original's 30×17 switch (settings_ui).
pub(crate) fn switch(ui: &mut Ui, on: &mut bool, label: &str) -> egui::Response {
    crate::settings_ui::switch(ui, on, label)
}
/// A switch left of its label, 36 apart as the Platforms capture.
pub(crate) fn toggle(p: &mut Project, ui: &mut Ui, key: &str, label: &str, default: bool) {
    crate::settings_ui::switch_setting(p, ui, key, label, default, false);
    ui.add_space(8.0);
}
fn field(p: &mut Project, ui: &mut Ui, key: &str, label: &str, hint: &str) {
    crate::settings_ui::field_setting(p, ui, crate::settings_ui::COLUMN, key, label, hint);
    ui.add_space(12.0);
}

pub fn page(app: &mut FlowApp, ui: &mut Ui, section: &str) -> bool {
    // The pages redrawn at the pixel after FlutterFlow Studio 7.2.44, each in its own file.
    match section {
        "Platforms" => { crate::platforms_page::page(app, ui); return true; }
        "Permissions" => { crate::permissions_page::page(app, ui); return true; }
        "Project Dependencies" => { crate::dependencies_page::page(app, ui); return true; }
        "Dev Environments" => { crate::environments_page::page(app, ui); return true; }
        "Best practices" => { crate::best_practices_page::page(app, ui); return true; }
        _ => return false,
    }
}

/// The previous drawing of Platforms, Permissions and Project Dependencies (kept while the new pages replace it).
pub(crate) fn old_page(app: &mut FlowApp, ui: &mut Ui, section: &str) -> bool {
    if !matches!(section, "Platforms" | "Permissions" | "Project Dependencies") { return false; }
    crate::settings_ui::page(ui, ("setup-page", section), |ui| {
        if section == "Project Dependencies" {
            // "Dependencies are up to date" sits at the right of the header.
            let top = ui.cursor().min;
            let right = ui.max_rect().right();
            crate::settings_ui::header(ui, section, "");
            let galley = ui.painter().layout_no_wrap("Dependencies are up to date".into(), egui::FontId::proportional(13.0), MUTED);
            let y = top.y + 38.0;
            ui.painter().text(egui::pos2(right - galley.size().x - 20.0, y), egui::Align2::CENTER_CENTER, LUCIDE_CIRCLE_CHECK.to_string(),
                egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), GREEN);
            ui.painter().galley(egui::pos2(right - galley.size().x, y - galley.size().y / 2.0), galley, MUTED);
        } else {
            crate::settings_ui::header(ui, section, "");
        }
        match section {
            "Platforms" => platforms(&mut app.project, ui),
            "Permissions" => permissions(&mut app.project, ui),
            _ => dependencies(app, ui),
        }
    });
    dependency_dialog(&mut app.project, ui.ctx());
    true
}

fn platform_switch(p: &mut Project, ui: &mut Ui, key: &str, label: &str, default: bool, alpha: bool) {
    let key = format!("platform.{key}");
    let mut on = get(p, &key, if default { "true" } else { "false" }) == "true";
    let before = on;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.set_min_height(20.0);
        switch(ui, &mut on, label);
        if ui.add(egui::Label::new(RichText::new(label).size(14.0)).sense(egui::Sense::click())).clicked() { on = !on; }
        if alpha {
            ui.label(RichText::new('\u{e193}'.to_string()).font(egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into()))).color(ORANGE))
                .on_hover_text("Desktop platforms are in alpha.");
        }
    });
    if on != before { p.settings.insert(key, on.to_string()); }
}

fn platforms(p: &mut Project, ui: &mut Ui) {
    crate::settings_ui::card(ui, "target-platforms", "Target Platforms", Some(true), "Android and iOS are always included.", |_| {}, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.add_space(6.0);
        crate::settings_ui::caps(ui, "MOBILE");
        ui.add_space(12.0);
        crate::settings_ui::columns(ui, 3, |cols| {
            platform_switch(p, &mut cols[0], "android", "Android", true, false);
            platform_switch(p, &mut cols[1], "ios", "iOS", true, false);
        });
        ui.add_space(34.0);
        crate::settings_ui::caps(ui, "WEB");
        ui.add_space(12.0);
        platform_switch(p, ui, "web", "Web (enables deep linking)", true, false);
        ui.add_space(34.0);
        crate::settings_ui::caps(ui, "DESKTOP");
        ui.add_space(12.0);
        crate::settings_ui::columns(ui, 3, |cols| {
            platform_switch(p, &mut cols[0], "macos", "macOS (alpha)", false, true);
            platform_switch(p, &mut cols[1], "windows", "Windows (alpha)", false, true);
            platform_switch(p, &mut cols[2], "linux", "Linux", false, true);
        });
    });
    crate::settings_ui::folded_card(ui, "android-settings", None, "Advanced Android Settings", "", |ui| {
        field(p, ui, "android.kotlin", "Kotlin Version", "2.2.20");
        field(p, ui, "android.min_sdk", "Minimum SDK Version", "24");
        field(p, ui, "android.compile_sdk", "Compile SDK Version", "Flutter default");
        field(p, ui, "android.target_sdk", "Target SDK Version", "Flutter default");
        toggle(p, ui, "android.broad_media", "Request Broad Access to Media", false);
        note(ui, &format!("Android API {} and later require this option to request broad photo-library access. Legacy storage access ends at API {}.",
            crate::platform_settings::ANDROID_BROAD_PHOTO_MIN_API,
            crate::platform_settings::ANDROID_LEGACY_PHOTO_MAX_API));
    });
    crate::settings_ui::folded_card(ui, "ios-settings", None, "Advanced iOS Settings", "", |ui| {
        // Preserve the positive Support iPad key used in existing projects.
        let mut disabled = get(p, "ios.ipad", "true") != "true";
        if crate::settings_ui::switch_label(ui, &mut disabled, "Disable iPad Support", false) {
            p.settings.insert("ios.ipad".into(), (!disabled).to_string());
        }
        ui.add_space(8.0);
        field(p, ui, "ios.deployment_target", "Minimum iOS Version", "15.0");
        toggle(p, ui, "ios.disable_spm", "Disable Swift Package Manager", false);
    });
    for warning in crate::platform_settings::warnings(p) {
        ui.add(egui::Label::new(RichText::new(warning).color(YELLOW).size(12.0)).wrap());
        ui.add_space(8.0);
    }
}

/// Permission table geometry from the capture: rows 52 apart, the switch 16 inside the card,
/// the name at 58, the message field at 256 (650 wide, 32 high).
const PERMISSION_ROW: f32 = 52.0;
const PERMISSION_NAME_X: f32 = 58.0;
const PERMISSION_FIELD_X: f32 = 256.0;
const PERMISSION_FIELD_W: f32 = 650.0;

fn permission_row(p: &mut Project, ui: &mut Ui, key: &str, label: &str) {
    let required = project_settings::required_permissions(p).contains(&key);
    let on_key = format!("perm.{key}");
    let message_key = format!("perm.{key}.message");
    let mut on = required || get(p, &on_key, "false") == "true";
    let mut message = get(p, &message_key, "");
    let before = on;
    let full = ui.available_width();
    ui.allocate_ui_with_layout(vec2(full, PERMISSION_ROW), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_min_height(PERMISSION_ROW);
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(16.0);
        ui.add_enabled_ui(!required, |ui| { switch(ui, &mut on, &format!("Enable {label}")); })
            .response.on_hover_text(if required { "Required by a feature in this project" } else { "" });
        ui.add_space(PERMISSION_NAME_X - 16.0 - crate::settings_ui::SWITCH_SIZE.x);
        let (name_rect, name) = ui.allocate_exact_size(vec2(PERMISSION_FIELD_X - PERMISSION_NAME_X, 32.0), egui::Sense::click());
        ui.painter().text(name_rect.left_center(), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(14.0), if on { TEXT } else { MUTED });
        if name.clicked() && !required { on = !on; }
        let width = PERMISSION_FIELD_W.min(full - PERMISSION_FIELD_X - 16.0).max(120.0);
        if ui.add_sized([width, 32.0], egui::TextEdit::singleline(&mut message).hint_text(RichText::new("Enter a permission message").color(MUTED))
            .vertical_align(egui::Align::Center)).changed() {
            p.settings.insert(message_key.clone(), message);
        }
    });
    if on != before { p.settings.insert(on_key, on.to_string()); }
}

fn permissions(p: &mut Project, ui: &mut Ui) {
    let mut custom = rows(p, "perm.custom");
    let before = custom.clone();
    let mut remove = None;
    ui.add_space(5.0);
    egui::Frame::new().fill(crate::settings_ui::CARD_FILL).stroke(egui::Stroke::new(1.0, crate::settings_ui::CARD_BORDER))
        .corner_radius(12).inner_margin(egui::Margin { left: 0, right: 0, top: 0, bottom: 10 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), egui::Sense::hover());
            ui.painter().rect_filled(head, egui::CornerRadius { nw: 12, ne: 12, sw: 0, se: 0 }, PANEL2);
            ui.painter().text(head.left_center() + vec2(PERMISSION_NAME_X, 0.0), egui::Align2::LEFT_CENTER, "Permission", egui::FontId::proportional(13.0), MUTED);
            let message = ui.painter().text(head.left_center() + vec2(PERMISSION_FIELD_X, 0.0), egui::Align2::LEFT_CENTER, "Permission Message", egui::FontId::proportional(13.0), MUTED);
            ui.painter().text(egui::pos2(message.right() + 13.0, head.center().y), egui::Align2::CENTER_CENTER, '\u{e0f9}'.to_string(),
                egui::FontId::new(12.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
            ui.add_space(9.0);
            for (key, label) in PERMISSION_ROWS { permission_row(p, ui, key, label); }
            // Keep enabled permissions from earlier saved projects visible and editable.
            for key in project_settings::PERMISSION_NAMES {
                if !PERMISSION_ROWS.iter().any(|(name, _)| name == key) && get(p, &format!("perm.{key}"), "false") == "true" {
                    permission_row(p, ui, key, key);
                }
            }
            // The custom permissions in the same table, as FlutterFlow 7.2.44 lists them (the user's VocoStar,
            // evidence/vocostar-panels-20261120/flutterflow/10): « Custom », then its iOS key, Android name and message
            // as text under their labels, a bin at the right.
            for (index, row) in custom.iter_mut().enumerate() {
                row.resize(row.len().max(5), String::new());
                ui.push_id(("custom-permission", index), |ui| {
                    ui.add_space(12.0);
                    let top = ui.cursor().min;
                    let full = ui.available_width();
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        let (name, _) = ui.allocate_exact_size(vec2(PERMISSION_FIELD_X, 20.0), egui::Sense::hover());
                        ui.painter().text(name.left_top() + vec2(PERMISSION_NAME_X, 2.0), egui::Align2::LEFT_TOP, "Custom", egui::FontId::new(14.0, crate::render::bold_family()), TEXT);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            let width = PERMISSION_FIELD_W.min(full - PERMISSION_FIELD_X - 60.0).max(120.0);
                            for (column, label, hint) in [
                                (1, "iOS Permission Key", "NSSpeechRecognitionUsageDescription"),
                                (2, "Android Permission Name", "android.permission.RECORD_AUDIO"),
                                (3, "Permission Message", "Enter a permission message"),
                            ] {
                                ui.label(RichText::new(label).size(12.0).color(MUTED));
                                ui.add_sized([width, 20.0], egui::TextEdit::singleline(&mut row[column]).frame(false).margin(egui::Margin::ZERO).hint_text(RichText::new(hint).color(MUTED)));
                                ui.add_space(12.0);
                            }
                        });
                    });
                    let bottom = ui.cursor().min.y;
                    let bin = egui::Rect::from_center_size(egui::pos2(top.x + PERMISSION_FIELD_X + PERMISSION_FIELD_W.min(full - PERMISSION_FIELD_X - 16.0) - 20.0, (top.y + bottom) / 2.0), vec2(24.0, 24.0));
                    let hit = ui.interact(bin, ui.id().with("bin"), egui::Sense::click()).on_hover_text("Delete");
                    ui.painter().text(bin.center(), egui::Align2::CENTER_CENTER, crate::app::LUCIDE_TRASH.to_string(), egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), if hit.hovered() { TEXT } else { MUTED });
                    if hit.clicked() { remove = Some(index); }
                    ui.add_space(6.0);
                });
            }
        });
    ui.add_space(crate::settings_ui::BLOCK_GAP);
    if let Some(index) = remove { custom.remove(index); }
    if crate::settings_ui::outlined(ui, Some('\u{e13d}'), "Add Permission", 30.0).clicked() {
        custom.push(vec!["Custom".into(), String::new(), String::new(), String::new(), String::new()]);
    }
    if custom != before { set_rows(p, "perm.custom", &custom); }
}

fn open_dependency(ctx: &egui::Context, kind: &str, index: Option<usize>, values: Vec<String>) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("dependency-dialog"), (kind.to_string(), index, values)));
}

fn dependency_rows(p: &mut Project, ui: &mut Ui, key: &str, kind: &str, add: &str) {
    let mut entries = rows(p, key);
    let mut remove = None;
    if !entries.is_empty() {
        ui.horizontal(|ui| {
            row_label(ui, RichText::new("Name").color(MUTED), ui.available_width() * 0.52, 24.0);
            ui.label(RichText::new(if kind == "class" { "Import Path" } else { "Version" }).color(MUTED));
        });
        ui.separator();
    }
    for (index, row) in entries.iter().enumerate() {
        ui.push_id((key, index), |ui| {
            ui.horizontal(|ui| {
                let name = row.first().map(String::as_str).unwrap_or("");
                ui.allocate_ui_with_layout(vec2((ui.available_width() * 0.52).max(140.0), 36.0),
                    egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.label(name);
                        if kind == "pub" { ui.hyperlink_to("↗", format!("https://pub.dev/packages/{name}")); }
                    });
                let version = if kind == "library" { row.get(2) } else { row.get(1) };
                ui.add_sized([(ui.available_width() - 110.0).max(40.0), 36.0], egui::Label::new(version.map(String::as_str).unwrap_or("")));
                if ui.small_button("Edit").clicked() { open_dependency(ui.ctx(), kind, Some(index), row.clone()); }
                if ui.small_button("×").on_hover_text("Delete dependency").clicked() { remove = Some(index); }
            });
            if kind == "library" {
                note(ui, "Saved library reference. Cloud library downloads require a connected FlutterFlow account.");
            }
            ui.separator();
        });
    }
    if let Some(index) = remove { entries.remove(index); set_rows(p, key, &entries); }
    if !entries.is_empty() { ui.add_space(10.0); }
    if crate::settings_ui::primary(ui, Some('\u{e13d}'), add).clicked() { open_dependency(ui.ctx(), kind, None, vec![String::new(); 3]); }
}

fn dependencies(app: &mut FlowApp, ui: &mut Ui) {
    let mut tab = app.schema.settings_tabs.get("Project Dependencies").copied().unwrap_or(0).min(3);
    ui.add_space(13.0);
    ui.horizontal(|ui| {
        ui.add_space(12.0);
        crate::settings_ui::tabs(ui, &mut tab, DEPENDENCY_TABS);
    });
    app.schema.settings_tabs.insert("Project Dependencies".into(), tab);
    ui.add_space(23.0);
    let p = &mut app.project;
    match tab {
        0 => dependency_rows(p, ui, "deps.libraries", "library", "Add Library"),
        1 => dependency_rows(p, ui, "deps.custom", "pub", "Add Pub Dependency"),
        2 => {
            for file in p.custom_code.iter().filter(|f| f.category == "Classes") {
                ui.label(&file.name);
                note(ui, &crate::sources::source_path(file));
            }
            dependency_rows(p, ui, "deps.classes", "class", "Add Custom Class Source");
        }
        _ => {
            ui.menu_button("⋯", |ui| {
                if ui.button("Detect dependencies from current code…").clicked() {
                    if let Some(path) = crate::file_dialog::FileDialog::new().pick_folder() {
                        match project_settings::scan_dependencies(&path) {
                            Ok(entries) => {
                                set_rows(p, "deps.detected", &entries);
                                p.settings.insert("deps.scan_path".into(), path.display().to_string());
                            }
                            Err(error) => { app.toasts.push((error, ui.input(|i| i.time) + 3.0)); }
                        }
                    }
                    ui.close();
                }
                if ui.button("Clear local scan").clicked() { p.settings.remove("deps.detected"); ui.close(); }
            });
            ui.horizontal(|ui| {
                row_label(ui, "Name", ui.available_width() * 0.52, 24.0);
                ui.label("Version");
            });
            ui.separator();
            for dep in project_settings::detected_dependencies(p) {
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(vec2(ui.available_width() * 0.52, 32.0),
                        egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.hyperlink_to(&dep.name, format!("https://pub.dev/packages/{}", dep.name));
                        });
                    ui.label(dep.version).on_hover_text(dep.sources.join("\n"));
                });
                ui.separator();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audit::ui_test::{click, frame};

    #[test]
    fn original_table_and_dependency_tabs_edit_saved_data() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.left = LeftTab::Settings;
        app.schema.settings_sel = crate::settings::SECTIONS.iter().position(|s| s.name == "Platforms").unwrap();
        click(&ctx, &mut app, [1600.0, 1400.0], "Windows (alpha)");
        assert_eq!(get(&app.project, "platform.windows", "false"), "true");
        click(&ctx, &mut app, [1600.0, 1400.0], "Advanced iOS Settings");
        click(&ctx, &mut app, [1600.0, 1400.0], "Disable iPad Support");
        assert_eq!(get(&app.project, "ios.ipad", "true"), "false");
        app.schema.settings_sel = crate::settings::SECTIONS.iter().position(|s| s.name == "Project Dependencies").unwrap();
        click(&ctx, &mut app, [1600.0, 1400.0], "Custom Pub Dependencies");
        click(&ctx, &mut app, [1600.0, 1400.0], "Add Pub Dependency");
        let dialog = egui::Id::new("dependency-dialog");
        assert!(ctx.data_mut(|d| d.get_temp::<(String, Option<usize>, Vec<String>)>(dialog)).is_some());
        // The modal uses this same draft for typing and save validation.
        open_dependency(&ctx, "pub", None, vec!["dotted_border".into(), "^2.1.0".into()]);
        click(&ctx, &mut app, [1600.0, 1400.0], "Save");
        assert_eq!(rows(&app.project, "deps.custom"), vec![vec!["dotted_border", "^2.1.0"]]);
        let saved = serde_json::to_string(&app.project).unwrap();
        let restored: Project = serde_json::from_str(&saved).unwrap();
        assert!(crate::codegen::pubspec(&restored).text.contains("dotted_border: ^2.1.0"));
        assert!(!package_name_valid("1package"));
        open_dependency(&ctx, "pub", None, vec!["dotted_border".into(), "^3.0.0".into()]);
        frame(&ctx, &mut app, [1600.0, 1400.0], vec![]);
        click(&ctx, &mut app, [1600.0, 1400.0], "Save");
        assert_eq!(rows(&app.project, "deps.custom").len(), 1);
        click(&ctx, &mut app, [1600.0, 1400.0], "Cancel");
    }
}

fn package_name_valid(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_lowercase()) && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

fn dependency_dialog(p: &mut Project, ctx: &egui::Context) {
    let id = egui::Id::new("dependency-dialog");
    let Some((kind, index, mut values)) = ctx.data_mut(|d| d.get_temp::<(String, Option<usize>, Vec<String>)>(id)) else { return; };
    values.resize(values.len().max(3), String::new());
    let (key, title, labels) = match kind.as_str() {
        "library" => ("deps.libraries", "Add Library", vec!["Name", "Project ID", "Version"]),
        "class" => ("deps.classes", "Custom Class Source", vec!["Name", "Import Path"]),
        _ => ("deps.custom", "Add Pub Dependency", vec!["Name", "Version"]),
    };
    let mut close = false;
    egui::Modal::new(egui::Id::new("dependency-modal")).show(ctx, |ui| {
        ui.set_width(420.0);
        ui.heading(title);
        ui.add_space(12.0);
        for (column, label) in labels.iter().enumerate() {
            ui.label(*label);
            ui.add(egui::TextEdit::singleline(&mut values[column]).desired_width(f32::INFINITY));
            ui.add_space(8.0);
        }
        let name = values[0].trim();
        let duplicate = rows(p, key).iter().enumerate().any(|(i, row)| Some(i) != index && row.first().is_some_and(|n| n == name));
        let valid = !name.is_empty() && !duplicate && !values[1].trim().is_empty()
            && (kind != "pub" || package_name_valid(name))
            && !values.iter().any(|v| v.contains(['\n', '\r']));
        if duplicate { note(ui, "A dependency with this name already exists."); }
        if kind == "library" { note(ui, "This stores a project ID and version. The standalone editor cannot download cloud library contents."); }
        ui.horizontal(|ui| {
            if ui.add_enabled(valid, egui::Button::new("Save").fill(ACCENT)).clicked() {
                let mut entries = rows(p, key);
                let mut row = values.iter().map(|v| v.trim().to_string()).collect::<Vec<_>>();
                row.truncate(labels.len());
                if let Some(index) = index { if let Some(old) = entries.get_mut(index) { *old = row; } }
                else { entries.push(row); }
                set_rows(p, key, &entries);
                close = true;
            }
            if ui.button("Cancel").clicked() { close = true; }
        });
    });
    ctx.data_mut(|d| {
        if close { d.remove::<(String, Option<usize>, Vec<String>)>(id); }
        else { d.insert_temp(id, (kind, index, values)); }
    });
}
