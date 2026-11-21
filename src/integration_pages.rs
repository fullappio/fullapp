//! Seven settings screens transcribed from official FlutterFlow captures.
//! Sources are retained in evidence/integrations-reference and dart-integrations.
use crate::{
    app::*,
    deployment_pages::{
        choice, current_environment, heading, note, pair, primary, section, text, toggle, upload,
    },
    model::*,
    project_settings::{self, connection_key, connection_value, remote, request},
    settings::{get, Section},
};
use egui::{vec2, RichText, Ui};
use serde_json::{json, Value};

const ACCOUNT_HELP: &str = "FlutterFlow cloud session unavailable in this standalone editor.";
pub(crate) const CLEAR_SCHEMA_DIALOG: &str = "supabase-clear-schema-dialog";

/// Original FirebaseProjectIdWidgetState.canSubmit, ARM64 0x1952d78.
fn firebase_can_submit(project_id: &str) -> bool {
    project_id.trim().encode_utf16().count() > 5
}

pub(crate) fn cloud(ui: &mut Ui, label: &str) {
    ui.add_enabled_ui(false, |ui| crate::settings_ui::primary(ui, None, label)).response.on_disabled_hover_text(ACCOUNT_HELP);
}

pub(crate) fn secret(p: &mut Project, ui: &mut Ui, key: &str, label: &str) {
    ui.label(RichText::new(label).color(MUTED).size(12.0));
    let id = ui.id().with(("show-integration-key", key));
    let mut show = ui
        .ctx()
        .data_mut(|d| d.get_temp::<bool>(id).unwrap_or(false));
    let mut value = get(p, key, "");
    ui.horizontal(|ui| {
        let width = (ui.available_width() - 60.0).max(40.0);
        if ui
            .add_sized(
                [width, 34.0],
                egui::TextEdit::singleline(&mut value)
                    .id_salt(key)
                    .password(!show),
            )
            .changed()
        {
            p.settings.insert(key.into(), value);
        }
        if ui
            .small_button(if show { "Hide" } else { "Show" })
            .clicked()
        {
            show = !show;
        }
    });
    ui.ctx().data_mut(|d| d.insert_temp(id, show));
    ui.add_space(8.0);
}

pub fn page(app: &mut FlowApp, ui: &mut Ui, s: &Section) -> bool {
    // DYNAMIC LINKS and IN APP PURCHASES as FlutterFlow Studio 7.2.44 draws them.
    if crate::dynamic_links_page::page(app, ui, s) || crate::payments_page::page(app, ui, s.name) { return true; }
    let (title, description, docs) = match s.name {
        "Firebase" => ("Firebase", "Connect your Firebase project (or let us make one for you!) and generate config files.", "integrations/firebase/connect-to-firebase/"),
        "Supabase" => ("Supabase", "Connect to your Supabase project and fetch your database schemas.", "integrations/supabase/setup/"),
        _ => match crate::provider_pages::metadata(s.name) {
            Some(metadata) => metadata,
            None => return false,
        },
    };
    crate::settings_ui::page(ui, ("integration-page", s.name), |ui| {
        if !crate::settings_ui::header(ui, s.name, s.group) {
            ui.label(RichText::new(title).strong().size(22.0));
            ui.hyperlink_to(RichText::new("Docs").color(ACCENT_HI), format!("https://docs.flutterflow.io/{docs}"));
            note(ui, description);
            ui.add_space(18.0);
        }
        match s.name {
            "Firebase" => firebase(&mut app.project, ui),
            "Supabase" => supabase(app, ui),
            _ => crate::provider_pages::content(app, ui, s.name),
        }
    });
    if s.name == "Firebase" {
        firebase_dialog(&mut app.project, ui.ctx());
    }
    if s.name == "Supabase" {
        clear_schema_dialog(&mut app.project, ui.ctx());
    }
    true
}

fn firebase(p: &mut Project, ui: &mut Ui) {
    current_environment(p, ui);
    ui.add_space(13.0);
    // Original strings 0x3ca8c60 and 0x3fd3de0 (settings/firebase.png).
    crate::settings_ui::row(ui, 20.0, |ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(RichText::new("Create a new project or connect an existing one").font(crate::settings_ui::bold(14.0)).color(TEXT));
        crate::settings_ui::info(ui, ACCOUNT_HELP);
    });
    note(ui, "Sign in with Google to create a Firebase project or pick one you already have.");
    ui.add_space(6.0);
    if crate::settings_ui::outlined(ui, None, "Sign in with Google", 32.0).on_hover_text(ACCOUNT_HELP).clicked() {
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("firebase-create-dialog"), true));
    }
    ui.add_space(4.0);
    let wizard_id = ui.make_persistent_id("firebase-setup-wizard");
    let mut wizard = ui.data(|d| d.get_temp::<bool>(wizard_id).unwrap_or(false));
    crate::settings_ui::row(ui, 32.0, |ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        note(ui, "Or use our setup wizard");
        if crate::settings_ui::icon_button(ui, '\u{e246}', "Setup wizard").clicked() {
            wizard = !wizard;
            ui.data_mut(|d| d.insert_temp(wizard_id, wizard));
        }
    });
    if wizard {
        ui.add_space(8.0);
        crate::settings_ui::card(ui, "firebase-connect", "Connect Your Own Firebase Project", None, "Connect an existing Firebase project or use our setup wizard.", |_| {}, |ui| {
            let key = connection_key(p, "firebase.project_id");
            text(p, ui, &key, "Firebase Project ID", "");
            let project_id = connection_value(p, "firebase.project_id");
            let can_submit = firebase_can_submit(&project_id);
            if !project_id.trim().is_empty() && !can_submit {
                note(ui, "Enter at least 6 characters for the Firebase Project ID.");
            }
            ui.horizontal_wrapped(|ui| {
                ui.add_enabled_ui(can_submit, |ui| cloud(ui, "Connect"));
                cloud(ui, "Auto Generate Config Files");
                if !project_id.is_empty() {
                    ui.hyperlink_to("Open Firebase Console", format!("https://console.firebase.google.com/project/{project_id}/overview"));
                }
            });
            ui.add_space(8.0);
            note(ui, ACCOUNT_HELP);
        });
    } else {
        ui.add_space(12.0);
    }
    let rows_list: [(char, &str); 5] = [
        ('\u{e154}', "Advanced Settings"),
        (LUCIDE_SLIDERS_HORIZONTAL, "Remote Config"),
        ('\u{e20c}', "Crashlytics"),
        ('\u{e1ff}', "App Check"),
        ('\u{e4e1}', "Performance Monitoring"),
    ];
    for (glyph, title) in rows_list {
        let id = ui.make_persistent_id(("firebase-row", title));
        let mut open = ui.data(|d| d.get_temp::<bool>(id).unwrap_or(false));
        if crate::settings_ui::link_row(ui, glyph, title, open).clicked() {
            open = !open;
            ui.data_mut(|d| d.insert_temp(id, open));
        }
        if !open { continue; }
        ui.add_space(4.0);
        ui.push_id(title, |ui| match title {
            "Advanced Settings" => {
                upload(p, ui, "firebase.android_config", "google-services.json", "Select file", &["json"]);
                upload(p, ui, "firebase.ios_config", "GoogleService-Info.plist", "Select file", &["plist"]);
            }
            "Remote Config" => {
                toggle(p, ui, "firebase.remote_config", "Enable Remote Config", false);
                if get(p, "firebase.remote_config", "false") == "true" {
                    crate::variable_sources::variables_editor(ui, "Remote Config Parameters", &mut p.remote_config, true);
                }
            }
            "Crashlytics" => toggle(p, ui, "firebase.crashlytics", "Enable Crashlytics", false),
            "App Check" => toggle(p, ui, "firebase.app_check", "Enable App Check", false),
            _ => toggle(p, ui, "firebase.perf", "Enable Performance Monitoring", false),
        });
        ui.add_space(8.0);
    }
    crate::settings_ui::rule(ui);
}

fn firebase_dialog(p: &mut Project, ctx: &egui::Context) {
    let id = egui::Id::new("firebase-create-dialog");
    if !ctx.data_mut(|d| d.get_temp::<bool>(id).unwrap_or(false)) {
        return;
    }
    let mut close = false;
    let response = egui::Modal::new(id.with("modal")).show(ctx, |ui| {
        ui.set_width(460.0_f32.min(ctx.content_rect().width() - 60.0));
        heading(ui, "Create Firebase Project");
        ui.add_space(14.0);
        let name = p.name.clone();
        text(p, ui, "firebase.create_name", "Project Name", &name);
        choice(
            p,
            ui,
            "firebase.region",
            "Project Region",
            "us-central1",
            &[
                "us-central1",
                "us-east1",
                "europe-west1",
                "europe-west3",
                "asia-northeast1",
                "asia-south1",
            ],
        );
        note(ui, ACCOUNT_HELP);
        ui.horizontal(|ui| {
            if ui.button("Cancel").clicked() {
                close = true;
            }
            cloud(ui, "Create Project");
        });
    });
    let open = !(close || response.should_close());
    ctx.data_mut(|d| d.insert_temp(id, open));
}

fn supabase(app: &mut FlowApp, ui: &mut Ui) {
    crate::settings_ui::card(ui, "supabase-connection", "Connection", Some(true), "", |_| {}, |ui| {
        let p = &mut app.project;
        let id = ui.id().with("supabase-connection-method");
        let mut method = ui.ctx().data_mut(|d| {
            d.get_temp::<usize>(id)
                .unwrap_or(usize::from(get(p, "supabase.enabled", "false") == "true"))
        });
        ui.add_space(20.0);
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            crate::settings_ui::tabs(ui, &mut method, &["Supabase OAuth", "Self-hosted"]);
        });
        ui.ctx().data_mut(|d| d.insert_temp(id, method));
        ui.add_space(14.0);
        if method == 0 {
            note(ui, "Sign in to Supabase to pick or create a project.");
            ui.add_space(9.0);
            ui.add_enabled_ui(false, |ui| crate::settings_ui::primary(ui, Some(LUCIDE_ZAP), "Connect to Supabase"))
                .response.on_disabled_hover_text(ACCOUNT_HELP);
        } else {
            toggle(p, ui, "supabase.enabled", "Enable Supabase", false);
            if get(p, "supabase.enabled", "false") == "true" {
                current_environment(p, ui);
                ui.add_space(12.0);
                let url_key = connection_key(p, "supabase.url");
                let anon_key = connection_key(p, "supabase.anon_key");
                pair(
                    ui,
                    p,
                    |p, ui| text(p, ui, &url_key, "API URL", ""),
                    |p, ui| secret(p, ui, &anon_key, "Anon Key"),
                );
                note(ui, "For self-hosted Supabase that you reach with API keys.");
                ui.add_space(10.0);
                let url = connection_value(p, "supabase.url")
                    .trim_end_matches('/')
                    .to_string();
                let key = connection_value(p, "supabase.anon_key");
                let schema = get(p, "supabase.schema", "public");
                let ready = !url.is_empty() && !key.is_empty();
                let job_id = format!(
                    "supabase-schema-{}",
                    crate::localization::key(&format!("{url}{key}{schema}"))
                );
                ui.add_enabled_ui(ready, |ui| {
                    if let Some(value) = remote(ui, &job_id, "Get Schema", move || {
                        request(
                            &format!("{url}/rest/v1/"),
                            &[
                                ("apikey".into(), key.clone()),
                                ("Authorization".into(), format!("Bearer {key}")),
                                ("Accept".into(), "application/openapi+json".into()),
                                ("Accept-Profile".into(), schema),
                            ],
                            None,
                        )
                    }) {
                        let status = match project_settings::apply_schema(p, &value) {
                            Ok(count) => format!("Imported {count} tables."),
                            Err(error) => error,
                        };
                        project_settings::message(ui, status);
                    }
                });
                let table_count = p
                    .data_types
                    .iter()
                    .filter(|t| t.folder == "Supabase")
                    .count();
                if table_count > 0 {
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Clear Schema").clicked() {
                            ui.ctx().data_mut(|d| {
                                d.insert_temp(egui::Id::new(CLEAR_SCHEMA_DIALOG), true)
                            });
                        }
                        note(ui, &format!("{table_count} tables imported"));
                    });
                }
            }
        }
    });
    if get(&app.project, "supabase.enabled", "false") == "true" {
        section(ui, "Storage", false, |ui| {
            text(
                &mut app.project,
                ui,
                "supabase.bucket",
                "Default storage bucket",
                "",
            );
            toggle(
                &mut app.project,
                ui,
                "supabase.private_bucket",
                "Private bucket",
                true,
            );
            text(
                &mut app.project,
                ui,
                "supabase.signed_expiry",
                "Signed URL expiry (seconds)",
                "3600",
            );
        });
        section(ui, "Authentication", false, |ui| {
            if primary(ui, "Use Supabase Auth").clicked() {
                app.project
                    .settings
                    .insert("auth.enabled".into(), "true".into());
                app.project
                    .settings
                    .insert("auth.type".into(), "Supabase".into());
            }
            text(
                &mut app.project,
                ui,
                "supabase.users_table",
                "User profile table",
                "users",
            );
            text(
                &mut app.project,
                ui,
                "supabase.user_id",
                "User ID column",
                "id",
            );
            text(
                &mut app.project,
                ui,
                "supabase.auth_redirect",
                "OAuth / magic-link redirect URL",
                "",
            );
            if ui.button("Open Authentication settings").clicked() {
                select_settings(app, "Authentication");
            }
        });
        supabase_tables(&mut app.project, ui);
    }
    let message_id = egui::Id::new("project-setup-message");
    if let Some(message) = ui.ctx().data_mut(|d| d.get_temp::<String>(message_id)) {
        ui.add_space(12.0);
        note(ui, &message);
        if ui.small_button("Dismiss").clicked() {
            ui.ctx().data_mut(|d| d.remove::<String>(message_id));
        }
    }
}

/// Original confirmSupabaseClearSchemaV2, ARM64 0x1a1c794.
fn clear_schema_dialog(p: &mut Project, ctx: &egui::Context) {
    let id = egui::Id::new(CLEAR_SCHEMA_DIALOG);
    if !ctx.data_mut(|d| d.get_temp::<bool>(id).unwrap_or(false)) {
        return;
    }
    let mut close = false;
    let response = egui::Modal::new(id.with("modal")).show(ctx, |ui| {
        ui.set_width(420.0_f32.min(ctx.content_rect().width() - 60.0));
        heading(ui, "Clear the schema?");
        ui.add_space(12.0);
        note(
            ui,
            "Removes the imported tables from this project. Your Supabase project is unchanged.",
        );
        ui.add_space(18.0);
        ui.horizontal(|ui| {
            if ui.button("Cancel").clicked() {
                close = true;
            }
            if primary(ui, "Clear schema").clicked() {
                p.data_types.retain(|t| t.folder != "Supabase");
                p.settings.remove("supabase.schema_json");
                close = true;
            }
        });
    });
    if close || response.should_close() {
        ctx.data_mut(|d| d.remove::<bool>(id));
    }
}

fn supabase_tables(p: &mut Project, ui: &mut Ui) {
    let tables: Vec<_> = p
        .data_types
        .iter()
        .filter(|t| t.folder == "Supabase")
        .cloned()
        .collect();
    if tables.is_empty() {
        return;
    }
    ui.add_space(24.0);
    ui.separator();
    let id = ui.id().with("supabase-selected-table");
    let mut selected = ui.ctx().data_mut(|d| {
        d.get_temp::<String>(id)
            .unwrap_or_else(|| tables[0].name.clone())
    });
    if !tables.iter().any(|t| t.name == selected) {
        selected = tables[0].name.clone();
    }
    let schema: Value =
        serde_json::from_str(&get(p, "supabase.schema_json", "{}")).unwrap_or(json!({}));
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            vec2(170.0, 100.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                heading(ui, "Supabase Tables");
                note(ui, "Below are your tables from Supabase.");
                for table in &tables {
                    ui.selectable_value(&mut selected, table.name.clone(), &table.name);
                }
            },
        );
        ui.separator();
        ui.vertical(|ui| {
            if let Some(table) = tables.iter().find(|t| t.name == selected) {
                heading(ui, &table.name);
                ui.add_space(12.0);
                egui::Grid::new("supabase-schema-grid")
                    .num_columns(3)
                    .spacing(vec2(28.0, 14.0))
                    .show(ui, |ui| {
                        for label in ["Field Name", "Data Type", "PostgreSQL Type"] {
                            ui.label(RichText::new(label).color(MUTED));
                        }
                        ui.end_row();
                        for field in &table.fields {
                            ui.label(&field.name);
                            if field.is_list {
                                let mut ty = field.ty;
                                egui::ComboBox::from_id_salt((&table.name, &field.name))
                                    .selected_text(format!("{}[]", ty.label()))
                                    .show_ui(ui, |ui| {
                                        for option in VarType::ALL {
                                            ui.selectable_value(&mut ty, option, option.label());
                                        }
                                    });
                                if ty != field.ty {
                                    if let Some(saved) = p
                                        .data_types
                                        .iter_mut()
                                        .find(|t| t.folder == "Supabase" && t.name == table.name)
                                        .and_then(|t| {
                                            t.fields.iter_mut().find(|f| f.name == field.name)
                                        })
                                    {
                                        saved.ty = ty;
                                    }
                                }
                            } else {
                                ui.label(field.ty.label());
                            }
                            let spec = schema
                                .get("definitions")
                                .or_else(|| schema.pointer("/components/schemas"))
                                .and_then(|defs| defs.get(&table.name))
                                .and_then(|def| def.get("properties"))
                                .and_then(|props| props.get(&field.name));
                            ui.label(
                                spec.and_then(|v| v.get("format").or_else(|| v.get("type")))
                                    .and_then(Value::as_str)
                                    .unwrap_or("—"),
                            );
                            ui.end_row();
                        }
                    });
            }
        });
    });
    ui.ctx().data_mut(|d| d.insert_temp(id, selected));
}

fn select_settings(app: &mut FlowApp, name: &str) {
    if let Some(index) = crate::settings::SECTIONS
        .iter()
        .position(|s| s.name == name)
    {
        app.schema.settings_sel = index;
    }
}

/// Original _fingerprintError 0x19280c0 and _sha256Pattern 0x419c10.
pub(crate) fn fingerprint_error(value: &str) -> Option<String> {
    let value = value.trim();
    let pairs: Vec<_> = value.split(':').collect();
    if value.is_empty()
        || (pairs.len() == 32
            && pairs
                .iter()
                .all(|pair| pair.len() == 2 && pair.bytes().all(|c| c.is_ascii_hexdigit())))
    {
        None
    } else if pairs.len() == 20 {
        Some("That is a SHA-1 fingerprint. App Links need the SHA-256 one.".into())
    } else {
        Some(format!(
            "Expected 32 colon-separated hex pairs, got {}.",
            pairs.len()
        ))
    }
}

/// Copy the historical single key pair to its selected mode once. Existing pairs win.
pub(crate) fn migrate_stripe_keys(p: &mut Project) {
    if get(p, "stripe.credentials_migrated", "false") == "true" {
        return;
    }
    let mode = if get(p, "stripe.test_mode", "true") == "true" {
        "test"
    } else {
        "production"
    };
    for field in ["publishable", "secret"] {
        let old = get(p, &format!("stripe.{field}"), "");
        if !old.is_empty() {
            p.settings
                .entry(format!("stripe.{mode}.{field}"))
                .or_insert(old);
        }
    }
    if p.settings.contains_key("stripe.publishable") || p.settings.contains_key("stripe.secret") {
        p.settings
            .insert("stripe.credentials_migrated".into(), "true".into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audit::ui_test::{click, frame};

    #[test]
    fn stripe_migration_preserves_both_modes_and_legacy_consumers() {
        let mut p = Project::blank("Payments");
        p.settings.insert("stripe.test_mode".into(), "false".into());
        p.settings
            .insert("stripe.publishable".into(), "pk_live_fixture".into());
        p.settings
            .insert("stripe.secret".into(), "sk_live_fixture".into());
        p.settings
            .insert("stripe.test.publishable".into(), "pk_test_fixture".into());
        migrate_stripe_keys(&mut p);
        assert_eq!(
            get(&p, "stripe.production.publishable", ""),
            "pk_live_fixture"
        );
        assert_eq!(get(&p, "stripe.production.secret", ""), "sk_live_fixture");
        assert_eq!(get(&p, "stripe.test.publishable", ""), "pk_test_fixture");
        p.settings
            .insert("stripe.publishable".into(), "later_legacy_value".into());
        migrate_stripe_keys(&mut p);
        assert_eq!(
            get(&p, "stripe.production.publishable", ""),
            "pk_live_fixture"
        );
    }

    #[test]
    fn fingerprint_validation_matches_original_colon_pair_rules() {
        assert!(fingerprint_error("").is_none());
        assert!(fingerprint_error("  \n ").is_none());
        assert!(fingerprint_error(&vec!["AB"; 32].join(":")).is_none());
        assert!(fingerprint_error(&format!(" {} ", vec!["ab"; 32].join(":"))).is_none());
        assert!(fingerprint_error(&vec!["ab"; 20].join(":"))
            .unwrap()
            .contains("SHA-1"));
        // The original diagnoses any 20 segments as SHA-1 after regex failure.
        assert!(fingerprint_error(&vec!["zz"; 20].join(":"))
            .unwrap()
            .contains("SHA-1"));
        assert_eq!(
            fingerprint_error(&"AB".repeat(32)).unwrap(),
            "Expected 32 colon-separated hex pairs, got 1."
        );
        assert_eq!(
            fingerprint_error(&vec!["AB"; 31].join(":")).unwrap(),
            "Expected 32 colon-separated hex pairs, got 31."
        );
        assert_eq!(
            fingerprint_error(&vec!["GG"; 32].join(":")).unwrap(),
            "Expected 32 colon-separated hex pairs, got 32."
        );
        assert!(fingerprint_error(&vec!["A"; 32].join(":")).is_some());
    }

    #[test]
    fn firebase_sign_in_opens_the_wizard_and_skip_closes_it() {
        // Firebase (firebase_page): Sign in with Google opens the wizard's Firebase step; Back, then Skip, closes it.
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.left = LeftTab::Settings;
        select_settings(&mut app, "Firebase");
        click(&ctx, &mut app, [1600.0, 1000.0], "Sign in with Google");
        assert_eq!(crate::firebase_page::wizard_step(&ctx), Some(2));
        click(&ctx, &mut app, [1600.0, 1000.0], "Back");
        assert_eq!(crate::firebase_page::wizard_step(&ctx), Some(1));
        click(&ctx, &mut app, [1600.0, 1000.0], "Skip");
        assert_eq!(crate::firebase_page::wizard_step(&ctx), None);
    }

    #[test]
    fn supabase_schema_button_imports_the_current_environments_real_response() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        listener.set_nonblocking(true).unwrap();
        let server = std::thread::spawn(move || {
            // Long: the builder is made after this thread starts, slow under a full test run (the request came later than
            // 3 s and the test failed now and then); the loops end as soon as the request is there.
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
            let mut stream = loop {
                if let Ok((stream, _)) = listener.accept() {
                    break stream;
                }
                assert!(
                    std::time::Instant::now() < deadline,
                    "Schema request did not reach the fixture"
                );
                std::thread::sleep(std::time::Duration::from_millis(10));
            };
            // On macOS (BSD) an accepted socket keeps the listener's non-blocking mode, unlike Linux: a read before the
            // request arrived failed with WouldBlock (the test failed now and then on the Mac only).
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(std::time::Duration::from_secs(30)))
                .unwrap();
            let mut buffer = [0; 8192];
            let mut length = 0;
            while !buffer[..length].windows(4).any(|w| w == b"\r\n\r\n") && length < buffer.len() {
                let read = stream.read(&mut buffer[length..]).unwrap();
                if read == 0 {
                    break;
                }
                length += read;
            }
            let headers = String::from_utf8_lossy(&buffer[..length]).to_lowercase();
            assert!(headers.starts_with("get /rest/v1/ "));
            assert!(headers.contains("apikey: development-key"));
            let body = json!({"definitions":{"profiles":{"properties":{
                "created_at":{"type":"string","format":"timestamptz"},
                "scores":{"type":"array","items":{"type":"integer"}}
            }}}})
            .to_string();
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/openapi+json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body).unwrap();
        });
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.left = LeftTab::Settings;
        app.project.current_env = "Development".into();
        app.project
            .settings
            .insert("supabase.enabled".into(), "true".into());
        app.project.settings.insert(
            connection_key(&app.project, "supabase.url"),
            format!("http://{address}"),
        );
        app.project.settings.insert(
            connection_key(&app.project, "supabase.anon_key"),
            "development-key".into(),
        );
        let existing_count = app.project.data_types.len();
        select_settings(&mut app, "Supabase");
        click(&ctx, &mut app, [1600.0, 1400.0], "Get Schema");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while !app
            .project
            .data_types
            .iter()
            .any(|t| t.folder == "Supabase" && t.name == "profiles")
            && std::time::Instant::now() < deadline
        {
            frame(&ctx, &mut app, [1600.0, 1400.0], vec![]);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        server.join().unwrap();
        let fields = &app
            .project
            .data_types
            .iter()
            .find(|t| t.folder == "Supabase" && t.name == "profiles")
            .unwrap()
            .fields;
        assert_eq!(
            fields.iter().find(|f| f.name == "created_at").unwrap().ty,
            VarType::DateTime
        );
        let array = fields.iter().find(|f| f.name == "scores").unwrap();
        assert_eq!(array.ty, VarType::Integer);
        assert!(array.is_list);
        click(&ctx, &mut app, [1600.0, 1400.0], "Clear Schema");
        assert!(app
            .project
            .data_types
            .iter()
            .any(|t| t.folder == "Supabase"));
        click(&ctx, &mut app, [1600.0, 1400.0], "Cancel");
        assert!(app
            .project
            .data_types
            .iter()
            .any(|t| t.folder == "Supabase"));
        assert!(app.project.settings.contains_key("supabase.schema_json"));
        click(&ctx, &mut app, [1600.0, 1400.0], "Clear Schema");
        click(&ctx, &mut app, [1600.0, 1400.0], "Clear schema");
        assert_eq!(app.project.data_types.len(), existing_count);
        assert!(!app
            .project
            .data_types
            .iter()
            .any(|t| t.folder == "Supabase"));
    }
}
