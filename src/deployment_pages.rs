//! Settings structure transcribed from official FlutterFlow captures.
//! See evidence/deployment-reference and DEPLOYMENT_REVIEW.md for sources and limits.
use crate::{app::*, model::*, project_settings, schema, settings::{get, rows, set_rows}};
use egui::{vec2, RichText, Ui};

const CLOUD_HELP: &str = "Requires a connected FlutterFlow account and its deployment service. This standalone editor saves configuration; it cannot submit deployments.";
const DOCS: &str = "https://docs.flutterflow.io/";

pub(crate) fn note(ui: &mut Ui, text: &str) { crate::settings_ui::note(ui, text); }
pub(crate) fn heading(ui: &mut Ui, text: &str) { ui.label(RichText::new(text).font(crate::settings_ui::bold(15.0)).color(TEXT)); }
/// A filled button; a leading "+" becomes the Lucide plus as on the captures.
pub(crate) fn primary(ui: &mut Ui, text: &str) -> egui::Response {
    match text.strip_prefix("+  ").or_else(|| text.strip_prefix("+ ")) {
        Some(label) => crate::settings_ui::primary(ui, Some('\u{e13d}'), label),
        None => crate::settings_ui::primary(ui, None, text),
    }
}
fn cloud(ui: &mut Ui, text: &str) {
    ui.add_enabled_ui(false, |ui| crate::settings_ui::primary(ui, None, text)).response.on_disabled_hover_text(CLOUD_HELP);
}
/// A section of a settings page: a card with "Title ⌄".
pub(crate) fn section(ui: &mut Ui, title: &str, open: bool, content: impl FnOnce(&mut Ui)) {
    ui.push_id(title, |ui| crate::settings_ui::card(ui, title, title, Some(open), "", |_| {}, content));
}
pub(crate) fn text(p: &mut Project, ui: &mut Ui, key: &str, label: &str, default: &str) {
    let mut value = get(p, key, default);
    if crate::settings_ui::field(ui, ui.available_width(), label, false, &mut value, "") { p.settings.insert(key.into(), value); }
    ui.add_space(3.0);
}
fn multiline(p: &mut Project, ui: &mut Ui, key: &str, label: &str, hint: &str, width: f32) {
    if !label.is_empty() {
        ui.label(RichText::new(label).color(MUTED).size(13.0));
        ui.add_space(2.0);
    }
    let mut value = get(p, key, "");
    if ui.add_sized([width.min(ui.available_width()), 70.0], egui::TextEdit::multiline(&mut value).hint_text(hint)).changed() {
        p.settings.insert(key.into(), value);
    }
    ui.add_space(6.0);
}
/// A switch left of its label.
pub(crate) fn toggle(p: &mut Project, ui: &mut Ui, key: &str, label: &str, default: bool) {
    crate::settings_ui::switch_setting(p, ui, key, label, default, false);
    ui.add_space(12.0);
}
/// The page's first "Enable …" row: switch, then a muted label.
pub(crate) fn enable(p: &mut Project, ui: &mut Ui, key: &str, label: &str) -> bool {
    ui.add_space(6.0);
    let on = crate::settings_ui::switch_setting(p, ui, key, label, false, true);
    ui.add_space(8.0);
    on
}
pub(crate) fn choice(p: &mut Project, ui: &mut Ui, key: &str, label: &str, default: &str, options: &[&str]) {
    ui.label(RichText::new(label).color(MUTED).size(13.0));
    let mut value = get(p, key, default);
    egui::ComboBox::from_id_salt(key).width(ui.available_width()).selected_text(&value).show_ui(ui, |ui| {
        for option in options { ui.selectable_value(&mut value, option.to_string(), *option); }
    });
    if value != get(p, key, default) { p.settings.insert(key.into(), value); }
    ui.add_space(6.0);
}
/// A label and a full-width outlined "⇪ Upload …" button (App Store Connect's Private Key).
pub(crate) fn upload(p: &mut Project, ui: &mut Ui, key: &str, label: &str, button: &str, extensions: &[&str]) {
    upload_labelled(p, ui, key, |ui| { ui.label(RichText::new(label).color(MUTED).size(13.0)); }, label, button, extensions);
}
fn upload_labelled(p: &mut Project, ui: &mut Ui, key: &str, header: impl FnOnce(&mut Ui), label: &str, button: &str, extensions: &[&str]) {
    crate::settings_ui::row(ui, 16.0, header);
    ui.add_space(2.0);
    let path = get(p, key, "");
    if path.is_empty() {
        if crate::settings_ui::wide_button(ui, ui.available_width(), Some('\u{e19e}'), button).clicked() {
            if let Some(file) = crate::file_dialog::FileDialog::new().add_filter(label, extensions).pick_file() {
                p.settings.insert(key.into(), file.display().to_string());
            }
        }
    } else {
        // Never show key file contents or claim that a local file has been uploaded.
        ui.horizontal(|ui| {
            ui.label(std::path::Path::new(&path).file_name().unwrap_or_default().to_string_lossy());
            if ui.small_button("×").on_hover_text("Remove file").clicked() { p.settings.remove(key); }
        });
    }
    ui.add_space(6.0);
}
pub(crate) fn pair(ui: &mut Ui, p: &mut Project, first: impl FnOnce(&mut Project, &mut Ui), second: impl FnOnce(&mut Project, &mut Ui)) {
    if ui.available_width() >= 600.0 {
        crate::settings_ui::columns(ui, 2, |cols| { first(p, &mut cols[0]); second(p, &mut cols[1]); });
    } else { first(p, ui); second(p, ui); }
}
pub(crate) fn current_environment(p: &mut Project, ui: &mut Ui) {
    if visible_environments(p).len() < 2 { return; }
    ui.horizontal_wrapped(|ui| {
        note(ui, "Current Environment");
        let names = visible_environments(p);
        let current = schema::env_name(&p.current_env).to_string();
        egui::ComboBox::from_id_salt("deployment-current-environment").selected_text(current).show_ui(ui, |ui| {
            for name in names { ui.selectable_value(&mut p.current_env, name.clone(), &name); }
        });
    });
}

pub fn page(app: &mut FlowApp, ui: &mut Ui, name: &str) -> bool {
    if crate::app_settings_pages::page(app, ui, name) { return true; }
    let (title, description, path) = match name {
        "Dev Environments" => ("Dev Environments", "Configure development environments for your project.", "testing/dev-environments/"),
        "Authentication" => (name, "Set up authentication in your app to allow users to create an account and sign in.", "integrations/authentication/firebase/initial-setup/"),
        "Push Notifications" => (name, "Allow users to receive push notifications inside of your app. Setup is easy and only requires a few steps to get started.", "concepts/notifications/push-notifications/"),
        "Mobile Deployment" => (name, "Deploy your app to the App Store and Play Store.", "deployment/apple-app-store-deployment/"),
        "Web Deployment" => ("Web Publishing", "Publish your FlutterFlow project to the web.", "deployment/web-publishing/"),
        "Publish as Library" => (name, "Publish your project to be used in other FlutterFlow projects.", "resources/projects/libraries/"),
        _ => return false,
    };
    crate::settings_ui::page(ui, ("deployment-page", name), |ui| {
        {
            let _ = (title, description, path);
            if !crate::settings_ui::header(ui, name, "") { ui.horizontal_wrapped(|ui| {
                let icon = match name { "Dev Environments" => "tune", "Authentication" => "person", "Push Notifications" => "notifications", "Mobile Deployment" => "rocket_launch", "Web Deployment" => "language", _ => "language" };
                if let Some(ch) = crate::left::material_icon(icon) {
                    ui.label(RichText::new(ch.to_string()).family(egui::FontFamily::Name("material".into())).size(23.0));
                }
                ui.label(RichText::new(title).strong().size(22.0));
                ui.hyperlink_to(RichText::new("Docs").color(ACCENT_HI), format!("{DOCS}{path}"));
            });
            ui.add_space(6.0);
            note(ui, description); ui.add_space(18.0); }
            match name {
                "Dev Environments" => environments(&mut app.project, ui),
                "Authentication" => authentication(&mut app.project, ui),
                "Push Notifications" => push(&mut app.project, ui),
                "Mobile Deployment" => mobile(&mut app.project, ui),
                "Web Deployment" => web(app, ui),
                _ => library(&mut app.project, ui),
            }
        }
    });
    value_dialog(&mut app.project, ui.ctx());
    environment_dialog(&mut app.project, ui.ctx());
    true
}

/// Keep the historical Development value at index 1, without inventing an environment
/// in a fresh project. New names still occupy index 2 onward in existing exports.
pub fn visible_environments(p: &Project) -> Vec<String> {
    project_settings::environments(p).into_iter().filter(|name| name != "Development"
        || p.current_env == "Development"
        || rows(p, "env.manage").iter().any(|r| r.first().is_some_and(|n| n == name))
        || p.env_values.iter().any(|v| v.values.get(1).is_some_and(|v| !v.is_empty()))
        || p.settings.keys().any(|k| k.starts_with("environment.Development."))).collect()
}
pub fn add_environment(p: &mut Project, name: &str) -> bool {
    let name = name.trim();
    if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || " _-".contains(c))
        || visible_environments(p).iter().any(|n| n.eq_ignore_ascii_case(name)) { return false; }
    let mut managed = rows(p, "env.manage");
    managed.push(vec![name.into(), String::new()]);
    set_rows(p, "env.manage", &managed);
    let count = project_settings::environments(p).len();
    for value in &mut p.env_values { if value.values.len() < count { value.values.resize(count, String::new()); } }
    p.current_env = name.into();
    true
}
fn environments(p: &mut Project, ui: &mut Ui) {
    let names = visible_environments(p);
    // The plan line the original shows (this account's plan allows 2 environments).
    crate::settings_ui::banner(ui, '\u{e0f9}', ACCENT_HI, &format!("Your project has used {} of 2 Development Environments.", names.len()), |ui| {
        if ui.add(egui::Label::new(RichText::new("Upgrade").font(crate::settings_ui::bold(13.0)).color(ACCENT_HI)).sense(egui::Sense::click())).clicked() {
            ui.ctx().open_url(egui::OpenUrl::new_tab("https://www.flutterflow.io/pricing"));
        }
    });
    ui.add_space(crate::settings_ui::BLOCK_GAP);
    crate::settings_ui::card(ui, "environments", "Environments", None, "Environment-specific settings and values you edit apply to the selected environment.", |ui| {
        if crate::settings_ui::outlined(ui, Some('\u{e13d}'), "Add Environment", 32.0).clicked() {
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("new-environment-dialog"), String::new()));
        }
    }, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            for name in &names {
                let selected = schema::env_name(&p.current_env) == name;
                let response = crate::settings_ui::radio_card(ui, selected, name);
                if response.clicked() { p.current_env = name.clone(); }
                if name != "Production" && name != "Development" {
                    response.context_menu(|ui| {
                        if ui.button("Delete Environment").clicked() { project_settings::remove_environment(p, name); ui.close(); }
                    });
                }
            }
        });
    });
    let current = schema::env_name(&p.current_env).to_string();
    // Original App.framework data 0x4039a40 and 0x3fd75a0.
    crate::settings_ui::card_badge(ui, "environment-values", "Environment Values", &current, "Names and types are shared by every environment; each environment sets its own value.", |ui| {
        if crate::settings_ui::outlined(ui, Some('\u{e13d}'), "Add Value", 32.0).clicked() { open_value(ui.ctx(), "environment", None, vec![]); }
    }, |ui| {
        ui.add_space(4.0);
        let all = project_settings::environments(p);
        let index = all.iter().position(|n| n == schema::env_name(&p.current_env)).unwrap_or(0);
        let width = ui.available_width();
        let mut remove = None;
        if !p.env_values.is_empty() {
            egui::Grid::new("environment-values-table").spacing([12.0, 12.0]).show(ui, |ui| {
                for (label, w) in [("Name", width * 0.16), ("Data Type", 96.0), ("Value", width * 0.40), ("Is Private", 58.0), ("Actions", 40.0)] {
                    ui.add_sized([w, 24.0], egui::Label::new(RichText::new(label).color(MUTED).size(12.0)));
                }
                ui.end_row();
                for (i, value) in p.env_values.iter_mut().enumerate() {
                    ui.add_sized([width * 0.16, 32.0], egui::TextEdit::singleline(&mut value.name).id_salt(("env-name", i)));
                    schema::type_combo(ui, ("environment-type", i), &mut value.ty);
                    if value.values.len() < all.len() { value.values.resize(all.len(), String::new()); }
                    ui.add_sized([(width * 0.40).max(100.0), 32.0], egui::TextEdit::singleline(&mut value.values[index]).id_salt(("env-value", i)).password(value.private));
                    ui.push_id(("env-private", i), |ui| crate::setup_pages::switch(ui, &mut value.private, "Is Private"));
                    if ui.push_id(("env-delete", i), |ui| ui.small_button("×")).inner.on_hover_text("Delete Value").clicked() { remove = Some(i); }
                    ui.end_row();
                }
            });
        } else {
            ui.label(RichText::new("No environment values yet.").size(13.0).color(MUTED));
        }
        if let Some(i) = remove { p.env_values.remove(i); }
    });
}
fn environment_dialog(p: &mut Project, ctx: &egui::Context) {
    let id = egui::Id::new("new-environment-dialog");
    let Some(mut name) = ctx.data_mut(|d| d.get_temp::<String>(id)) else { return; };
    let mut close = false;
    egui::Modal::new(egui::Id::new("environment-modal")).show(ctx, |ui| {
        ui.set_width(360.0); heading(ui, "New Environment"); ui.add_space(12.0);
        ui.add(egui::TextEdit::singleline(&mut name).hint_text("Environment Name (required)").desired_width(f32::INFINITY));
        let duplicate = visible_environments(p).iter().any(|n| n.eq_ignore_ascii_case(name.trim()));
        if duplicate { note(ui, "An environment with this name already exists."); }
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if ui.button("Cancel").clicked() { close = true; }
            if ui.add_enabled(!name.trim().is_empty() && !duplicate, egui::Button::new("Create").fill(ACCENT)).clicked() {
                close = add_environment(p, &name);
            }
        });
    });
    ctx.data_mut(|d| if close { d.remove::<String>(id); } else { d.insert_temp(id, name); });
}

fn page_picker(p: &mut Project, ui: &mut Ui, logged_in: bool) {
    ui.label(RichText::new(if logged_in { "Logged In Page" } else { "Entry Page" }).color(MUTED).size(12.0));
    let before = if logged_in { get(p, "app.logged_in_page", "0").parse().unwrap_or(0) } else { p.initial_page };
    let mut selected = before;
    let name = p.page(before).map(|p| p.name.as_str()).unwrap_or("Select Page");
    egui::ComboBox::from_id_salt(("authentication-page", logged_in)).width(ui.available_width()).selected_text(name).show_ui(ui, |ui| {
        if logged_in { ui.selectable_value(&mut selected, 0, "Select Page"); }
        for page in &p.pages { ui.selectable_value(&mut selected, page.id, &page.name); }
    });
    if selected != before {
        if logged_in { p.settings.insert("app.logged_in_page".into(), selected.to_string()); }
        else { p.initial_page = selected; }
    }
}
fn authentication(p: &mut Project, ui: &mut Ui) {
    if !enable(p, ui, "auth.enabled", "Enable Authentication") { return; }
    ui.add_space(8.0);
    ui.label(RichText::new("Authentication Type").color(MUTED).size(12.0));
    let mut value = get(p, "auth.type", "Firebase Auth");
    egui::ComboBox::from_id_salt("authentication-type").width(280.0_f32.min(ui.available_width()))
        .selected_text(if value == "Firebase Auth" { "Firebase" } else { &value }).show_ui(ui, |ui| {
            for (stored, label) in [("Firebase Auth", "Firebase"), ("Supabase", "Supabase"), ("Custom", "Custom")] {
                ui.selectable_value(&mut value, stored.into(), label);
            }
        });
    if value != get(p, "auth.type", "Firebase Auth") { p.settings.insert("auth.type".into(), value.clone()); }
    section(ui, "Initial Page", true, |ui| pair(ui, p, |p, ui| page_picker(p, ui, false), |p, ui| page_picker(p, ui, true)));
    if value == "Custom" {
        ui.add_space(12.0);
        toggle(p, ui, "auth.persist", "Persist Auth Sessions", true);
        toggle(p, ui, "auth.associate_data", "Associate User Data Type", false);
        if get(p, "auth.associate_data", "false") == "true" {
            let names: Vec<String> = p.data_types.iter().map(|d| d.name.clone()).collect();
            let refs: Vec<&str> = names.iter().map(String::as_str).collect();
            choice(p, ui, "auth.user_data_type", "User Data Type", "Select Data Type", &refs);
        }
    } else if value == "Firebase Auth" {
        section(ui, "Users Collection", true, |ui| text(p, ui, "auth.users_collection", "Users Collection", "users"));
    }
    for warning in crate::settings::warnings(p, "Authentication") { note(ui, warning); }
}
fn push(p: &mut Project, ui: &mut Ui) {
    if !enable(p, ui, "push.enabled", "Enable Push Notifications") { return; }
    ui.add_space(8.0);
    toggle(p, ui, "push.scheduling", "Allow Scheduling", false);
    toggle(p, ui, "push.permission_on_launch", "Automatically Prompt Users for Permission", true);
    section(ui, "Deployment Status", true, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Not Deployed").color(egui::Color32::from_rgb(208, 87, 87)).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| cloud(ui, "Deploy"));
        });
        for warning in crate::settings::warnings(p, "Push Notifications") { note(ui, warning); }
    });
}

fn scoped_text(p: &mut Project, ui: &mut Ui, key: &str, label: &str, default: &str) {
    let key = project_settings::connection_key(p, key); text(p, ui, &key, label, default);
}
/// A rule across the page (Mobile Deployment separates its parts with them).
fn page_rule(ui: &mut Ui) {
    let r = ui.available_rect_before_wrap();
    ui.painter().line_segment([egui::pos2(r.left() - 20.0, r.top()), egui::pos2(r.right() + 20.0, r.top())], egui::Stroke::new(1.0, crate::settings_ui::CARD_BORDER));
    ui.add_space(1.0);
}
/// "App Store ⌄  Tutorial  Docs  ……  Deploy to App Store", then "Not deployed yet".
fn store_header(ui: &mut Ui, id: &str, title: &str, docs: &str, deploy: &str) -> bool {
    let key = ui.make_persistent_id(("store-section", id));
    let mut open = ui.data(|d| d.get_temp::<bool>(key).unwrap_or(true));
    crate::settings_ui::row(ui, 32.0, |ui| {
        ui.add_space(30.0);
        ui.spacing_mut().item_spacing.x = 8.0;
        let title_resp = ui.add(egui::Label::new(RichText::new(title).font(crate::settings_ui::bold(18.0)).color(TEXT)).sense(egui::Sense::click()));
        let (rect, chevron) = ui.allocate_exact_size(vec2(14.0, 20.0), egui::Sense::click());
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT }.to_string(),
            egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
        if title_resp.clicked() || chevron.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(key, open)); }
        let _ = crate::settings_ui::outlined(ui, Some('\u{e13c}'), "Tutorial", 24.0).on_hover_text("Video tutorial (online)");
        if crate::settings_ui::outlined(ui, Some('\u{e05f}'), "Docs", 24.0).clicked() {
            ui.ctx().open_url(egui::OpenUrl::new_tab(format!("{DOCS}{docs}")));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_enabled_ui(false, |ui| crate::settings_ui::primary(ui, Some('\u{e286}'), deploy)).response.on_disabled_hover_text(CLOUD_HELP);
        });
    });
    crate::settings_ui::row(ui, 18.0, |ui| {
        ui.add_space(30.0);
        ui.label(RichText::new("Not deployed yet").size(14.0).color(MUTED));
    });
    ui.add_space(4.0);
    open
}
fn mobile(p: &mut Project, ui: &mut Ui) {
    current_environment(p, ui);
    let source_key = ui.make_persistent_id("deployment-source-open");
    let mut source_open = ui.data(|d| d.get_temp::<bool>(source_key).unwrap_or(false));
    crate::settings_ui::row(ui, 22.0, |ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let title = ui.add(egui::Label::new(RichText::new("Deployment Source").font(crate::settings_ui::bold(15.0)).color(TEXT)).sense(egui::Sense::click()));
        let (rect, chevron) = ui.allocate_exact_size(vec2(12.0, 20.0), egui::Sense::click());
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, if source_open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT }.to_string(),
            egui::FontId::new(12.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
        if title.clicked() || chevron.clicked() { source_open = !source_open; ui.data_mut(|d| d.insert_temp(source_key, source_open)); }
    });
    if source_open {
        let key = project_settings::connection_key(p, "deploy.source");
        choice(p, ui, &key, "Deployment Source", "FlutterFlow", &["FlutterFlow", "GitHub"]);
        if get(p, &key, "FlutterFlow") == "GitHub" {
            scoped_text(p, ui, "deploy.github_branch", "GitHub Branch", "main");
        }
    }
    ui.add_space(4.0);
    page_rule(ui);
    ui.add_space(8.0);
    crate::settings_ui::row(ui, 22.0, |ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(RichText::new("Version").font(crate::settings_ui::bold(15.0)).color(TEXT));
        crate::settings_ui::info(ui, "The version shown in the stores.");
    });
    note(ui, "Leave the build number empty to increment it automatically on each deployment.");
    ui.add_space(8.0);
    let version = get(p, "deploy.ios_version", &get(p, "app.version", "1.0.0"));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 16.0;
        let key = project_settings::connection_key(p, "deploy.version");
        let mut value = get(p, &key, "");
        if crate::settings_ui::field(ui, 241.0, "App Version (Version Name)", false, &mut value, &version) { p.settings.insert(key, value); }
        let key = project_settings::connection_key(p, "deploy.build");
        let mut value = get(p, &key, "");
        if crate::settings_ui::field(ui, 241.0, "Build Number (Version Code)", false, &mut value, "") { p.settings.insert(key, value); }
    });
    ui.add_space(21.0);
    page_rule(ui);
    ui.add_space(4.0);
    if store_header(ui, "app-store", "App Store", "deployment/apple-app-store-deployment/", "Deploy to App Store") {
        crate::settings_ui::card_with(ui, "app-store-connect", Some('\u{e0fd}'), "App Store Connect", Some(true),
            "The API key FullApp uses to upload builds to App Store Connect.", |ui| { crate::settings_ui::not_set_up(ui); }, |ui| {
                ui.add_space(6.0);
                pair(ui, p,
                    |p, ui| scoped_text(p, ui, "deploy.asc_issuer", "Issuer ID", ""),
                    |p, ui| { let key = project_settings::connection_key(p, "deploy.asc_private_key"); upload(p, ui, &key, "Private Key", "Upload Private Key", &["p8"]); });
                pair(ui, p,
                    |p, ui| scoped_text(p, ui, "deploy.asc_key_id", "Key ID", ""),
                    |p, ui| scoped_text(p, ui, "deploy.app_id", "App ID", ""));
            });
        let declared = ["privacy.domains", "privacy.data", "privacy.apis"].iter().any(|k| !rows(p, k).is_empty());
        crate::settings_ui::folded_card(ui, "privacy-manifest", Some('\u{e1ff}'), "Privacy Manifest", if declared { "" } else { "No APIs declared" }, |ui| {
            toggle(p, ui, "privacy.tracking", "App Uses Tracking", false);
            for (key, columns) in [("privacy.domains", &["Domain"][..]), ("privacy.data", &["Type", "Purpose", "Linked to User"][..]), ("privacy.apis", &["Category", "Reason"][..])] {
                crate::settings::edit_table(p, ui, key, columns);
            }
        });
        crate::settings_ui::folded_card(ui, "app-store-history", Some('\u{e1f5}'), "Deployment History", "", |ui| note(ui, "No deployments yet"));
        ui.add_space(10.0);
    }
    page_rule(ui);
    ui.add_space(4.0);
    if store_header(ui, "play-store", "Google Play Store", "deployment/google-playstore-deployment/", "Deploy to Play Store") {
        crate::settings_ui::banner(ui, '\u{e0f9}', ACCENT_HI, "Make sure the package name matches in FullApp and the Google Play Console.", |_| {});
        ui.add_space(2.0);
        crate::settings_ui::card_with(ui, "google-play-console", Some('\u{e0fd}'), "Google Play Console", Some(true),
            "Where to publish and the service account FullApp uses to upload builds.", |ui| { crate::settings_ui::not_set_up(ui); }, |ui| {
                ui.add_space(6.0);
                pair(ui, p,
                    |p, ui| { let key = project_settings::connection_key(p, "deploy.track"); choice(p, ui, &key, "Google Play Track", "Unset", &["internal", "alpha", "beta", "production"]); },
                    |p, ui| {
                        let key = project_settings::connection_key(p, "deploy.play_service_account");
                        upload_labelled(p, ui, &key, |ui| {
                            ui.label(RichText::new("Service Account Credentials").color(MUTED).size(13.0));
                            if ui.add(egui::Label::new(RichText::new("Instructions").size(13.0).color(ACCENT_HI)).sense(egui::Sense::click())).clicked() {
                                ui.ctx().open_url(egui::OpenUrl::new_tab(format!("{DOCS}deployment/google-playstore-deployment/")));
                            }
                        }, "Service Account Credentials", "Upload Credentials", &["json"]);
                    });
            });
        crate::settings_ui::folded_card(ui, "play-advanced", Some(LUCIDE_SLIDERS_HORIZONTAL), "Advanced Settings", "", |ui| {
            let key = project_settings::connection_key(p, "deploy.upload_keystore");
            toggle(p, ui, &key, "Upload Keystore", false);
            if get(p, &key, "false") == "true" {
                let key = project_settings::connection_key(p, "deploy.keystore"); upload(p, ui, &key, "Keystore", "Upload Keystore", &["jks", "keystore"]);
            }
        });
        crate::settings_ui::folded_card(ui, "play-history", Some('\u{e1f5}'), "Deployment History", "", |ui| note(ui, "No deployments yet"));
    }
}

/// The site name the original suggests: the project's name in lower case with dashes.
fn site_hint(name: &str) -> String {
    let mut out = String::new();
    for c in name.trim().chars() {
        if c.is_ascii_alphanumeric() { out.push(c.to_ascii_lowercase()); }
        else if !out.ends_with('-') && !out.is_empty() { out.push('-'); }
    }
    out.trim_end_matches('-').to_string()
}

fn web(app: &mut FlowApp, ui: &mut Ui) {
    current_environment(&mut app.project, ui);
    if get(&app.project, "platform.web", "true") != "true" {
        crate::settings_ui::banner(ui, LUCIDE_TRIANGLE_ALERT, egui::Color32::from_rgb(0xE8, 0x9B, 0x3A), "Enable web support before publishing.", |_| {});
        ui.add_space(4.0);
        if crate::settings_ui::outlined(ui, None, "Open platform settings", 32.0).clicked() {
            app.schema.settings_sel = crate::settings::SECTIONS.iter().position(|s| s.name == "Platforms").unwrap_or(0);
        }
        ui.add_space(crate::settings_ui::BLOCK_GAP);
    } else {
        ui.horizontal(|ui| {
            note(ui, "Latest Message:  N/A");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| cloud(ui, "Publish"));
        });
        ui.add_space(8.0);
    }
    let p = &mut app.project;
    crate::settings_ui::card(ui, "web-site", "Site", Some(true), "Host your web app with FullApp and test it easily.", |_| {}, |ui| {
        ui.add_space(6.0);
        pair(ui, p, |p, ui| {
            let key = project_settings::connection_key(p, "web.subdomain");
            ui.label(RichText::new("Site URL").color(MUTED).size(13.0));
            ui.add_space(2.0);
            let mut value = get(p, &key, "");
            let field = ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut value).hint_text(site_hint(&p.name))
                .vertical_align(egui::Align::Center).margin(egui::Margin { left: 8, right: 120, top: 0, bottom: 0 }));
            if field.changed() { p.settings.insert(key, value.clone()); }
            ui.painter().text(field.rect.right_center() - vec2(30.0, 0.0), egui::Align2::RIGHT_CENTER, ".flutterflow.app", egui::FontId::proportional(13.0), MUTED);
            let copy = egui::Rect::from_center_size(field.rect.right_center() - vec2(15.0, 0.0), vec2(18.0, 18.0));
            ui.painter().text(copy.center(), egui::Align2::CENTER_CENTER, LUCIDE_COPY.to_string(), egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
            if ui.interact(copy, ui.id().with("copy-site"), egui::Sense::click()).clicked() && !value.is_empty() { ui.ctx().copy_text(format!("{value}.flutterflow.app")); }
            ui.add_space(6.0);
            scoped_text(p, ui, "web.title", "Page Title", "");
        }, |p, ui| scoped_text(p, ui, "web.seo_title", "SEO Title", ""));
        scoped_text(p, ui, "web.description", "Site Description", "");
    });
    crate::settings_ui::card(ui, "web-branding", "Branding", Some(true), "How your site looks in browser tabs, on mobile devices, and in social share links.", |_| {}, |ui| {
        ui.add_space(6.0);
        crate::settings_ui::columns(ui, 3, |cols| {
            let key = project_settings::connection_key(p, "assets.favicon");
            crate::settings_ui::asset_picker(p, &mut cols[0], &key, "Favicon", &["png", "ico"]);
            let key = project_settings::connection_key(p, "web.status_bar_color");
            crate::settings_ui::color_field(p, &mut cols[1], &key, "Status Bar Color", "#f1f4f8");
            let key = project_settings::connection_key(p, "web.social_image");
            crate::settings_ui::asset_picker(p, &mut cols[2], &key, "Social Share Image", &["png", "jpg", "jpeg"]);
        });
    });
    crate::settings_ui::card(ui, "web-options", "Options", Some(true), "", |_| {}, |ui| {
        ui.add_space(14.0);
        crate::settings_ui::columns(ui, 3, |cols| {
            for (col, (key, label, default)) in [("web.individual_titles", "Individual Page Titles", false), ("web.watermark", "Show Watermark", true), ("web.showcasing", "Allow Showcasing", false)].iter().enumerate() {
                let key = project_settings::connection_key(p, key);
                crate::settings_ui::switch_setting(p, &mut cols[col], &key, label, *default, false);
            }
        });
        ui.add_space(20.0);
        crate::settings_ui::columns(ui, 3, |cols| {
            for (col, (key, label)) in [("web.indexing", "Allow Search Engine Indexing"), ("web.pwa", "Enable PWA (progressive web app)")].iter().enumerate() {
                let key = project_settings::connection_key(p, key);
                crate::settings_ui::switch_setting(p, &mut cols[col], &key, label, false, false);
            }
        });
        ui.add_space(10.0);
    });
    crate::settings_ui::card(ui, "web-build", "Build", Some(true), "", |_| {}, |ui| {
        ui.add_space(6.0);
        ui.allocate_ui(vec2(330.0, 60.0), |ui| {
            let key = project_settings::connection_key(p, "web.cors_proxy");
            if crate::settings::get(p, &key, "None") == "CanvasKit CORS Proxy" { p.settings.insert(key.clone(), "None".into()); }
            choice(p, ui, &key, "CORS Proxy for Images (Optional)", "None", &["None", "Deploy with Firebase", "Custom Proxy URL"]);
        });
        let strategy_key = project_settings::connection_key(p, "web.cors_proxy");
        if crate::settings::get(p, &strategy_key, "None") == "Custom Proxy URL" {
            ui.add_space(8.0);
            crate::settings_ui::note(ui, "Enter the URL of your custom proxy. If you don't have one, you can create one following the steps below and paste in the URL:");
            let key = project_settings::connection_key(p, "web.cors_proxy_url");
            ui.allocate_ui(vec2(520.0, 60.0), |ui| { text(p, ui, &key, "Custom Proxy URL", ""); });
        }
        ui.add_space(14.0);
        for (key, label, default) in [("web.emoji", "Import Emoji Library", true), ("web.bundle_canvaskit", "Bundle CanvasKit for Offline Use", false), ("web.wasm", "Use WASM (beta)", false)] {
            let key = project_settings::connection_key(p, key);
            crate::settings_ui::switch_setting(p, ui, &key, label, default, false);
            ui.add_space(12.0);
        }
    });
    crate::settings_ui::folded_card(ui, "web-custom-headers", None, "Custom Headers", "", |ui| {
        let key = project_settings::connection_key(p, "web.custom_headers"); multiline(p, ui, &key, "Custom Headers", "", f32::INFINITY);
    });
    crate::settings_ui::folded_card(ui, "web-custom-domain", None, "Custom Domain", "", |ui| {
        for warning in crate::settings::warnings(p, "Custom Domain") { note(ui, warning); }
        scoped_text(p, ui, "web.domain", "Custom Domain URL", "");
        let key = project_settings::connection_key(p, "web.include_www"); toggle(p, ui, &key, "Also www", true);
        cloud(ui, "Connect");
    });
    crate::settings_ui::folded_card(ui, "web-history", Some('\u{e1f5}'), "Deployment History", "", |ui| note(ui, "No deployments yet"));
}

fn library(p: &mut Project, ui: &mut Ui) {
    crate::settings_ui::card(ui, "library-new-version", "New Version", Some(true), "Publish the latest commit as a new version of this library.", |_| {}, |ui| {
        ui.add_space(6.0);
        let mut version = get(p, "lib.version", "0.0.1");
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            if crate::settings_ui::field(ui, 480.0_f32.min(ui.available_width() - 40.0), "Version", true, &mut version, "0.0.1") {
                p.settings.insert("lib.version".into(), version.clone());
            }
            ui.vertical(|ui| {
                ui.add_space(20.0);
                let (rect, reset) = ui.allocate_exact_size(vec2(20.0, 30.0), egui::Sense::click());
                ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, LUCIDE_ROTATE_CW.to_string(),
                    egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
                if reset.on_hover_text("Next version").clicked() { p.settings.insert("lib.version".into(), next_version(&version)); }
            });
        });
        ui.add_space(13.0);
        multiline(p, ui, "lib.description", "Description", "Enter description of changes...", 480.0_f32.min(ui.available_width()));
        ui.add_space(10.0);
        // Published on this computer: the projects here can depend on this version (Project Dependencies).
        let result_id = egui::Id::new("library-publish-result");
        if crate::settings_ui::primary(ui, None, "Commit Changes and Publish").clicked() {
            let result = crate::dependencies_model::publish(p, &version, &get(p, "lib.description", ""))
                .map(|_| format!("Version {version} published: projects on this computer can add it under Project Dependencies."));
            if result.is_ok() { p.settings.insert("lib.version".into(), next_version(&version)); p.settings.remove("lib.description"); }
            ui.ctx().data_mut(|d| d.insert_temp(result_id, result.unwrap_or_else(|e| e)));
        }
        if let Some(message) = ui.ctx().data(|d| d.get_temp::<String>(result_id)) { ui.add_space(6.0); note(ui, &message); }
    });
    crate::settings_ui::card(ui, "library-values", "Library Values", Some(true), "Values that each project using this library sets for itself.", |_| {}, |ui| {
        let mut values = rows(p, "lib.values");
        let mut remove = None;
        if values.is_empty() {
            let mut clicked = false;
            ui.add_space(14.0);
            crate::settings_ui::empty_state(ui, '\u{e473}', "No library values yet", "Add a value that projects using this library can configure.", Some((Some('\u{e13d}'), "Add Value")), &mut clicked);
            if clicked { open_value(ui.ctx(), "library", None, vec![]); }
            return;
        }
        for (index, value) in values.iter_mut().enumerate() {
            value.resize(value.len().max(4), String::new());
            ui.push_id(index, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&value[0]).strong()); note(ui, &value[1]);
                    if ui.small_button("Edit").clicked() { open_value(ui.ctx(), "library", Some(index), value.clone()); }
                    if ui.small_button("×").on_hover_text("Delete Library Value").clicked() { remove = Some(index); }
                });
                ui.label(RichText::new("Default Value").color(MUTED).size(12.0));
                ui.add(egui::TextEdit::singleline(&mut value[2]).desired_width(f32::INFINITY));
                ui.add_space(8.0);
            });
        }
        if let Some(index) = remove { values.remove(index); }
        if values != rows(p, "lib.values") { set_rows(p, "lib.values", &values); }
        if crate::settings_ui::outlined(ui, Some('\u{e13d}'), "Add Value", 30.0).clicked() { open_value(ui.ctx(), "library", None, vec![]); }
    });
    crate::settings_ui::folded_card(ui, "library-history", Some('\u{e1f5}'), "Publish History", "", |ui| {
        let published = crate::dependencies_model::published_versions(p);
        if published.is_empty() { note(ui, "No published versions yet"); }
        for v in published { ui.label(RichText::new(v).color(TEXT).size(13.0)); }
    });
}

/// The version after this one (patch number + 1), as the refresh button next to Version.
fn next_version(version: &str) -> String {
    let mut parts: Vec<u64> = version.split('.').map(|part| part.trim().parse().unwrap_or(0)).collect();
    parts.resize(3, 0);
    parts[2] += 1;
    format!("{}.{}.{}", parts[0], parts[1], parts[2])
}

type ValueDraft = (String, Option<usize>, Vec<String>);
fn open_value(ctx: &egui::Context, kind: &str, index: Option<usize>, values: Vec<String>) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("deployment-value-dialog"), (kind.to_string(), index, values)));
}
fn valid_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic()) && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}
fn value_dialog(p: &mut Project, ctx: &egui::Context) {
    let id = egui::Id::new("deployment-value-dialog");
    let Some((kind, index, mut values)) = ctx.data_mut(|d| d.get_temp::<ValueDraft>(id)) else { return; };
    values.resize(values.len().max(4), String::new());
    if values[1].is_empty() { values[1] = "String".into(); }
    if values[3].is_empty() { values[3] = "true".into(); }
    let mut close = false;
    egui::Modal::new(egui::Id::new("deployment-value-modal")).show(ctx, |ui| {
        ui.set_width(380.0);
        heading(ui, if kind == "library" { "Add Library Value" } else { "Add Environment Value" });
        note(ui, "Provide the name and type for this constant"); ui.add_space(16.0);
        ui.label("Name"); ui.add(egui::TextEdit::singleline(&mut values[0]).desired_width(f32::INFINITY));
        ui.add_space(12.0); ui.label("Data Type");
        egui::ComboBox::from_id_salt("deployment-value-type").selected_text(&values[1]).width(ui.available_width()).show_ui(ui, |ui| {
            for ty in VarType::ALL { ui.selectable_value(&mut values[1], ty.label().to_string(), ty.label()); }
        });
        if kind == "library" {
            ui.add_space(12.0); let mut nullable = values[3] == "true";
            ui.horizontal(|ui| { ui.label("Nullable"); crate::setup_pages::switch(ui, &mut nullable, "Nullable"); });
            values[3] = nullable.to_string();
        }
        let duplicate = if kind == "library" { rows(p, "lib.values").iter().enumerate().any(|(i, v)| Some(i) != index && v.first() == Some(&values[0])) }
            else { p.env_values.iter().any(|v| v.name == values[0]) };
        let valid = valid_name(&values[0]) && !duplicate;
        if duplicate { note(ui, "A value with this name already exists."); }
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            if ui.button("Cancel").clicked() { close = true; }
            if ui.add_enabled(valid, egui::Button::new(if index.is_some() { "Save" } else { "Create" }).fill(ACCENT)).clicked() {
                if kind == "library" {
                    let mut entries = rows(p, "lib.values");
                    if let Some(i) = index.filter(|i| *i < entries.len()) { entries[i] = values.clone(); }
                    else { entries.push(values.clone()); }
                    set_rows(p, "lib.values", &entries);
                } else {
                    let ty = VarType::ALL.into_iter().find(|ty| ty.label() == values[1]).unwrap_or(VarType::String);
                    p.env_values.push(schema::EnvValue { name: values[0].clone(), ty, private: false, values: vec![String::new(); project_settings::environments(p).len()] });
                }
                close = true;
            }
        });
    });
    ctx.data_mut(|d| if close { d.remove::<ValueDraft>(id); } else { d.insert_temp(id, (kind, index, values)); });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audit::ui_test::{click, frame};

    fn app(section: &str) -> (egui::Context, FlowApp) {
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.project = Project::blank("Settings");
        app.editing = Editing::Page(app.project.pages[0].id);
        app.left = LeftTab::Settings;
        app.schema.settings_sel = crate::settings::SECTIONS.iter().position(|s| s.name == section).unwrap();
        (ctx, app)
    }

    fn open_auth_type(ctx: &egui::Context, app: &mut FlowApp) {
        // Firebase also appears in settings navigation. Target the later combo label.
        let output = frame(ctx, app, [1600.0, 1100.0], vec![]);
        fn locate(shape: &egui::Shape) -> Option<egui::Pos2> {
            match shape {
                egui::Shape::Text(t) if t.galley.job.text == "Firebase" => Some(t.pos + t.galley.size() / 2.0),
                egui::Shape::Vec(v) => v.iter().rev().find_map(locate), _ => None,
            }
        }
        let pos = output.shapes.iter().rev().find_map(|s| locate(&s.shape)).unwrap();
        for pressed in [true, false] {
            frame(ctx, app, [1600.0, 1100.0], vec![egui::Event::PointerMoved(pos), egui::Event::PointerButton {
                pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE,
            }]);
        }
    }

    #[test]
    fn environment_switching_and_removal_keep_legacy_columns_and_secrets() {
        let mut p = Project::blank("Environments");
        assert_eq!(visible_environments(&p), ["Production"]);
        p.env_values.push(schema::EnvValue { name: "apiKey".into(), private: true, values: vec!["prod-secret".into(), String::new()], ..Default::default() });
        assert!(add_environment(&mut p, "Development"));
        p.env_values[0].values[1] = "dev-secret".into();
        assert!(add_environment(&mut p, "Staging"));
        p.env_values[0].values[2] = "stage-secret".into();
        assert!(add_environment(&mut p, "QA"));
        p.env_values[0].values[3] = "qa-secret".into();
        assert!(!add_environment(&mut p, " staging "));
        project_settings::remove_environment(&mut p, "Staging");
        assert_eq!(p.env_values[0].values, ["prod-secret", "dev-secret", "qa-secret"]);
        assert_eq!(visible_environments(&p), ["Production", "Development", "QA"]);
        let reloaded: Project = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(reloaded.env_values, p.env_values);
        assert!(!crate::schema::env_file(&reloaded).unwrap().text.contains("qa-secret"));
    }

    #[test]
    fn authentication_and_push_controls_persist_without_destroying_hidden_settings() {
        let (ctx, mut app) = app("Authentication");
        app.project.settings.insert("auth.google".into(), "true".into());
        click(&ctx, &mut app, [1600.0, 1100.0], "Enable Authentication");
        assert_eq!(get(&app.project, "auth.enabled", ""), "true");
        open_auth_type(&ctx, &mut app);
        click(&ctx, &mut app, [1600.0, 1100.0], "Custom");
        click(&ctx, &mut app, [1600.0, 1100.0], "Persist Auth Sessions");
        click(&ctx, &mut app, [1600.0, 1100.0], "Associate User Data Type");
        assert_eq!(get(&app.project, "auth.type", ""), "Custom");
        assert_eq!(get(&app.project, "auth.persist", ""), "false");
        assert_eq!(get(&app.project, "auth.associate_data", ""), "true");
        click(&ctx, &mut app, [1600.0, 1100.0], "Enable Authentication");
        assert_eq!(get(&app.project, "auth.google", ""), "true");
        app.schema.settings_sel = crate::settings::SECTIONS.iter().position(|s| s.name == "Push Notifications").unwrap();
        click(&ctx, &mut app, [1600.0, 1100.0], "Enable Push Notifications");
        click(&ctx, &mut app, [1600.0, 1100.0], "Allow Scheduling");
        click(&ctx, &mut app, [1600.0, 1100.0], "Automatically Prompt Users for Permission");
        assert_eq!(get(&app.project, "push.scheduling", ""), "true");
        assert_eq!(get(&app.project, "push.permission_on_launch", ""), "false");
        assert!(!app.project.settings.keys().any(|k| k.contains("deployed")));
    }

    #[test]
    fn library_values_edit_legacy_rows_and_modal_rejects_duplicates() {
        let (ctx, mut app) = app("Publish as Library");
        set_rows(&mut app.project, "lib.values", &[vec!["APIKey".into(), "String".into(), "existing-value".into()]]);
        open_value(&ctx, "library", Some(0), vec!["APIKey".into(), "String".into(), "existing-value".into(), "false".into()]);
        click(&ctx, &mut app, [1600.0, 1100.0], "Save");
        assert_eq!(rows(&app.project, "lib.values")[0], ["APIKey", "String", "existing-value", "false"]);
        open_value(&ctx, "library", None, vec!["APIKey".into(), "String".into(), String::new(), "true".into()]);
        click(&ctx, &mut app, [1600.0, 1100.0], "Create");
        assert_eq!(rows(&app.project, "lib.values").len(), 1);
        click(&ctx, &mut app, [1600.0, 1100.0], "Cancel");
        // A normal draw never turns a project into a published library.
        frame(&ctx, &mut app, [1600.0, 1100.0], vec![]);
        assert_eq!(get(&app.project, "lib.enabled", "false"), "false");
    }

    #[test]
    fn deployment_configuration_is_isolated_by_environment() {
        let mut p = Project::blank("Deployment");
        p.settings.insert("deploy.asc_issuer".into(), "production-issuer".into());
        p.settings.insert("web.domain".into(), "production.example.com".into());
        add_environment(&mut p, "Staging");
        assert!(project_settings::connection_value(&p, "deploy.asc_issuer").is_empty());
        assert!(project_settings::connection_value(&p, "web.domain").is_empty());
        let key = project_settings::connection_key(&p, "web.domain");
        p.settings.insert(key, "staging.example.com".into());
        assert_eq!(crate::settings::warnings(&p, "Custom Domain"), [
            "Custom Domain Publishing is only available on main branch and in production environment.",
        ]);
        p.current_env = "Production".into();
        assert_eq!(project_settings::connection_value(&p, "web.domain"), "production.example.com");
        assert!(crate::settings::warnings(&p, "Custom Domain").is_empty());
        p.settings.insert("collab.current_branch".into(), "feature".into());
        assert_eq!(crate::settings::warnings(&p, "Custom Domain").len(), 1);
        p.current_env = "Staging".into();
        assert_eq!(crate::settings::warnings(&p, "Custom Domain").len(), 1);
        p.settings.insert("collab.current_branch".into(), "main".into());
        p.current_env = "Production".into();
        assert!(crate::settings::warnings(&p, "Custom Domain").is_empty());
    }
}
