//! Seven settings screens transcribed from official FlutterFlow captures.
//! Sources are retained in evidence/integrations-reference and dart-integrations.
use crate::{
    app::*,
    deployment_pages::{
        choice, current_environment, heading, note, pair, primary, section, text, toggle, upload,
    },
    model::*,
    project_settings::{self, connection_key, connection_value, remote, request},
    settings::{get, rows, set_rows, Section},
};
use egui::{vec2, RichText, Ui};
use serde_json::{json, Value};

const ACCOUNT_HELP: &str = "FlutterFlow cloud session unavailable in this standalone editor.";
pub(crate) const CLEAR_SCHEMA_DIALOG: &str = "supabase-clear-schema-dialog";

/// Original FirebaseProjectIdWidgetState.canSubmit, ARM64 0x1952d78.
fn firebase_can_submit(project_id: &str) -> bool {
    project_id.trim().encode_utf16().count() > 5
}

/// Original _CreateDynamicLinkDialogState._canSubmit, ARM64 0x1916530.
fn link_can_submit(name: &str, has_destination: bool, submitting: bool) -> bool {
    !submitting && has_destination && !name.trim().is_empty()
}

/// Original formatRate, ARM64 0x25e8634; _Double.round is 0x2d4b210.
fn format_rate(rate: Option<f64>) -> String {
    rate.filter(|value| value.is_finite())
        .map(|value| format!("{:.0}%", (value * 100.0).round()))
        .unwrap_or_else(|| "—".into())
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
    let (title, description, docs) = match s.name {
        "Firebase" => ("Firebase", "Connect your Firebase project (or let us make one for you!) and generate config files.", "integrations/firebase/connect-to-firebase/"),
        "Supabase" => ("Supabase", "Connect to your Supabase project and fetch your database schemas.", "integrations/supabase/setup/"),
        "Setup" if s.group == "DYNAMIC LINKS" => ("Dynamic Links", "Create links that open a specific page in your app.", "concepts/navigation/flutterflow-dynamic-links/"),
        "Links" if s.group == "DYNAMIC LINKS" => ("Links", "Create and manage links to pages in your app.", "concepts/navigation/flutterflow-dynamic-links/"),
        "Analytics" if s.group == "DYNAMIC LINKS" => ("Analytics", "Clicks on your links, how many opened your app, and how many went to an app store instead.", "concepts/navigation/flutterflow-dynamic-links/"),
        "Stripe" => ("Stripe", "Accept payments in your app with Stripe integration. This also enables credit card, Google Pay, and Apple Pay.", "integrations/payments/stripe/"),
        "RevenueCat" => ("RevenueCat", "Implement in-app purchasing and subscriptions in your app with RevenueCat integration.", "integrations/payments/revenuecat/"),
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
            "Setup" => dynamic_setup(app, ui),
            "Links" => links(app, ui),
            "Analytics" => analytics(&app.project, ui),
            "Stripe" => stripe(&mut app.project, ui),
            "RevenueCat" => revenuecat(&mut app.project, ui),
            _ => crate::provider_pages::content(app, ui, s.name),
        }
    });
    if s.name == "Firebase" {
        firebase_dialog(&mut app.project, ui.ctx());
    }
    if s.name == "Links" {
        link_dialog(&app.project, ui.ctx());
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

fn dynamic_setup(app: &mut FlowApp, ui: &mut Ui) {
    let blocks = crate::actions::custom_code_names(&app.project).1;
    let p = &mut app.project;
    let mut enabled = get(p, "dl.enabled", "false") == "true";
    ui.add_space(6.0);
    crate::settings_ui::row(ui, 20.0, |ui| {
        if crate::settings_ui::switch_label(ui, &mut enabled, "Enable FlutterFlow Dynamic Links", true) {
            p.settings.insert("dl.enabled".into(), enabled.to_string());
        }
        ui.add_space(4.0);
        crate::settings_ui::addon_badge(ui).on_hover_text("FlutterFlow Dynamic Links is a paid add-on of FlutterFlow accounts.");
    });
    if !enabled {
        return;
    }
    ui.add_space(8.0);
    ui.label(RichText::new("Link domain").color(MUTED));
    let domain = get(p, "dl.domain", "");
    note(
        ui,
        if domain.is_empty() {
            "Assigned when you register your app."
        } else {
            &domain
        },
    );
    ui.add_space(16.0);
    heading(ui, "Platforms");
    for (key, label, default) in [
        ("android", "Android", true),
        ("ios", "iOS", true),
        ("macos", "macOS", false),
        ("web", "Web", true),
    ] {
        if key == "macos" && get(p, "platform.macos", "false") != "true" {
            continue;
        }
        ui.add_space(12.0);
        egui::Frame::new()
            .stroke(egui::Stroke::new(1.0, BORDER))
            .corner_radius(8)
            .inner_margin(16)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let setting = format!("dl.platform.{key}");
                crate::setup_pages::toggle(p, ui, &setting, label, default);
                if get(p, &setting, if default { "true" } else { "false" }) != "true" {
                    return;
                }
                match key {
                    "android" => {
                        note(ui, "Package name");
                        ui.label(crate::model::bundle_id(p));
                        ui.add_space(12.0);
                        note(ui, "SHA-256 fingerprints");
                        let before = rows(p, "dl.sha256");
                        let draft_id = ui.id().with("fingerprint-drafts");
                        let mut fingerprints = ui
                            .ctx()
                            .data_mut(|d| d.get_temp::<Vec<Vec<String>>>(draft_id))
                            .unwrap_or_else(|| before.clone());
                        let mut remove = None;
                        for (i, row) in fingerprints.iter_mut().enumerate() {
                            row.resize(1, String::new());
                            ui.push_id(i, |ui| {
                                ui.horizontal(|ui| {
                                    let width = (ui.available_width() - 40.0).min(650.0).max(80.0);
                                    ui.add_sized(
                                        [width, 32.0],
                                        egui::TextEdit::singleline(&mut row[0]),
                                    );
                                    if ui
                                        .small_button("×")
                                        .on_hover_text("Remove fingerprint")
                                        .clicked()
                                    {
                                        remove = Some(i);
                                    }
                                });
                                if !row[0].trim().is_empty() {
                                    if let Some(error) = fingerprint_error(row[0].trim()) {
                                        ui.label(RichText::new(error).color(YELLOW).size(12.0));
                                    }
                                }
                            });
                        }
                        if let Some(i) = remove {
                            fingerprints.remove(i);
                        }
                        if ui.button("Add fingerprint").clicked() {
                            fingerprints.push(vec![String::new()]);
                        }
                        // Empty editing rows stay in UI memory and never become build settings.
                        ui.ctx()
                            .data_mut(|d| d.insert_temp(draft_id, fingerprints.clone()));
                        let saved: Vec<_> = fingerprints
                            .into_iter()
                            .filter(|r| !r[0].trim().is_empty())
                            .collect();
                        if saved != before {
                            set_rows(p, "dl.sha256", &saved);
                        }
                    }
                    "ios" => {
                        note(ui, "Bundle ID");
                        ui.label(crate::model::bundle_id(p));
                        ui.scope(|ui| {
                            ui.set_max_width(320.0);
                            text(p, ui, "dl.team_id", "Apple Team ID", "");
                            text(p, ui, "dl.app_store_id", "App Store ID (optional)", "");
                        });
                        let team = get(p, "dl.team_id", "");
                        if !team.is_empty()
                            && (team.len() != 10
                                || !team.bytes().all(|c| c.is_ascii_alphanumeric()))
                        {
                            ui.label(
                                RichText::new("Enter your 10-character Apple Team ID.")
                                    .color(YELLOW),
                            );
                        }
                        toggle(p, ui, "dl.skip_preview", "Skip Preview Page", false);
                    }
                    "macos" => {
                        text(p, ui, "dl.team_id", "Apple Team ID", "");
                        note(ui, "Only release builds open links in your Mac app.");
                    }
                    _ => text(p, ui, "dl.web_url", "Web app URL", ""),
                }
            });
    }
    section(ui, "When a link opens the app", true, |ui| {
        ui.label(RichText::new("Action Block").color(MUTED));
        let mut selected = get(p, "dl.action_block", "");
        egui::ComboBox::from_id_salt("dynamic-link-action-block")
            .selected_text(if selected.is_empty() {
                "None"
            } else {
                &selected
            })
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut selected, String::new(), "None");
                for block in blocks {
                    ui.selectable_value(&mut selected, block.clone(), block);
                }
            });
        if selected != get(p, "dl.action_block", "") {
            p.settings.insert("dl.action_block".into(), selected);
        }
    });
    ui.add_space(16.0);
    cloud(ui, "Register app");
    ui.add_space(8.0);
    note(ui, ACCOUNT_HELP);
}

#[derive(Clone, Default)]
struct LinkDraft {
    name: String,
    page: u64,
    parameters: std::collections::BTreeMap<String, String>,
    title: String,
    description: String,
    campaign: [String; 5],
}

fn links(app: &mut FlowApp, ui: &mut Ui) {
    if get(&app.project, "dl.enabled", "false") != "true" {
        crate::settings_ui::empty_card(ui, '\u{e102}', "Dynamic Links is off", "Turn on FlutterFlow Dynamic Links in the Setup tab to start creating links.", None);
        return;
    }
    ui.horizontal_wrapped(|ui| {
        if primary(ui, "Create a link").clicked() {
            open_link_editor(ui.ctx());
        }
        if ui.button("Set up Dynamic Links").clicked() {
            select_settings(app, "Setup");
        }
    });
    ui.add_space(16.0);
    note(ui, ACCOUNT_HELP);
    ui.add_space(16.0);
    let links = rows(&app.project, "dl.links");
    if links.is_empty() {
        heading(ui, "No links yet");
        note(
            ui,
            "Register your app on the Setup tab before you create links.",
        );
        return;
    }
    egui::Grid::new("dynamic-links-list")
        .num_columns(4)
        .spacing(vec2(32.0, 16.0))
        .show(ui, |ui| {
            for label in ["Name", "Destination", "Clicks", "Opens"] {
                ui.label(RichText::new(label).color(MUTED));
            }
            ui.end_row();
            for link in links {
                ui.label(link.first().map(String::as_str).unwrap_or(""));
                ui.label(link.get(1).map(String::as_str).unwrap_or(""));
                ui.label("—");
                ui.label("—");
                ui.end_row();
            }
        });
}

pub(crate) fn open_link_editor(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("dynamic-link-editor"), LinkDraft::default()));
}

fn link_dialog(p: &Project, ctx: &egui::Context) {
    let id = egui::Id::new("dynamic-link-editor");
    let Some(mut draft) = ctx.data_mut(|d| d.get_temp::<LinkDraft>(id)) else {
        return;
    };
    let mut close = false;
    let response = egui::Modal::new(id.with("modal")).show(ctx, |ui| {
        ui.set_width(500.0_f32.min(ctx.content_rect().width() - 60.0));
        ui.horizontal(|ui| {
            heading(ui, "Create a link");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("×").on_hover_text("Close").clicked() {
                    close = true;
                }
            });
        });
        ui.add_space(12.0);
        egui::ScrollArea::vertical()
            .max_height((ctx.content_rect().height() - 210.0).max(150.0))
            .show(ui, |ui| {
                note(ui, "Name *");
                ui.add(egui::TextEdit::singleline(&mut draft.name).desired_width(f32::INFINITY));
                ui.add_space(12.0);
                note(ui, "Destination");
                let page = p
                    .pages
                    .iter()
                    .find(|page| page.id == draft.page && !page.route.is_empty());
                egui::ComboBox::from_id_salt("link-destination")
                    .width(ui.available_width())
                    .selected_text(
                        page.map(|page| page.name.as_str())
                            .unwrap_or("Choose a page"),
                    )
                    .show_ui(ui, |ui| {
                        for page in p.pages.iter().filter(|page| !page.route.is_empty()) {
                            if ui
                                .selectable_value(&mut draft.page, page.id, &page.name)
                                .changed()
                            {
                                draft.parameters.clear();
                            }
                        }
                    });
                ui.add_space(12.0);
                note(ui, "Parameters");
                if let Some(page) = p.pages.iter().find(|page| page.id == draft.page) {
                    if page.params.is_empty() {
                        note(ui, "This page takes no parameters.");
                    }
                    for param in &page.params {
                        ui.label(&param.name);
                        ui.add(
                            egui::TextEdit::singleline(
                                draft.parameters.entry(param.name.clone()).or_default(),
                            )
                            .desired_width(f32::INFINITY),
                        );
                    }
                }
                ui.add_space(16.0);
                note(ui, "Preview when shared");
                ui.add(
                    egui::TextEdit::singleline(&mut draft.title)
                        .hint_text("Title")
                        .desired_width(f32::INFINITY),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut draft.description)
                        .hint_text("Description")
                        .desired_width(f32::INFINITY),
                );
                egui::CollapsingHeader::new("Campaign tracking (optional)")
                    .default_open(true)
                    .show(ui, |ui| {
                        for (i, name) in ["Source", "Medium", "Campaign", "Term", "Content"]
                            .iter()
                            .enumerate()
                        {
                            ui.label(*name);
                            ui.add(
                                egui::TextEdit::singleline(&mut draft.campaign[i])
                                    .desired_width(f32::INFINITY),
                            );
                        }
                    });
            });
        ui.add_space(12.0);
        let has_destination = p
            .pages
            .iter()
            .any(|page| page.id == draft.page && !page.route.is_empty());
        let can_submit = link_can_submit(&draft.name, has_destination, false);
        if !can_submit {
            note(ui, "Enter a name and choose a destination.");
        }
        note(ui, ACCOUNT_HELP);
        ui.horizontal(|ui| {
            if ui.button("Cancel").clicked() {
                close = true;
            }
            ui.add_enabled_ui(can_submit, |ui| cloud(ui, "Create link"));
        });
    });
    if close || response.should_close() {
        ctx.data_mut(|d| d.remove::<LinkDraft>(id));
    } else {
        ctx.data_mut(|d| d.insert_temp(id, draft));
    }
}

fn analytics(p: &Project, ui: &mut Ui) {
    if get(p, "dl.enabled", "false") != "true" {
        crate::settings_ui::empty_card(ui, '\u{e2a5}', "Dynamic Links is off", "Turn on FlutterFlow Dynamic Links in the Setup tab to start collecting analytics.", None);
        return;
    }
    ui.columns(4, |cols| {
        for (col, (name, detail)) in cols.iter_mut().zip([
            ("Clicks", "Last 30 days"),
            ("Opens", "Reported by the app"),
            ("Fallbacks", "Sent to a store or preview"),
            ("Fallback rate", "Sent to a store instead"),
        ]) {
            egui::Frame::new()
                .fill(BG)
                .corner_radius(6)
                .inner_margin(14)
                .show(col, |ui| {
                    ui.set_width(ui.available_width());
                    note(ui, name);
                    let value = if name == "Fallback rate" {
                        format_rate(None)
                    } else {
                        "—".into()
                    };
                    ui.label(RichText::new(value).size(23.0).strong());
                    note(ui, detail);
                });
        }
    });
    ui.add_space(22.0);
    heading(ui, "Clicks and opens");
    note(ui, "Daily totals over the last 30 days, in UTC.");
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 190.0), egui::Sense::hover());
    for i in 0..5 {
        let y = rect.top() + 12.0 + (rect.height() - 24.0) * i as f32 / 4.0;
        ui.painter().line_segment(
            [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
            egui::Stroke::new(1.0, BORDER),
        );
    }
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        "No analytics available",
        egui::FontId::proportional(14.0),
        MUTED,
    );
    ui.horizontal(|ui| {
        ui.label(RichText::new("━ Clicks").color(ACCENT_HI));
        ui.label(RichText::new("━ Opens").color(GREEN));
    });
    ui.add_space(12.0);
    note(ui, "Analytics require the connected Dynamic Links service.");
    for title in ["By platform", "By link"] {
        ui.add_space(24.0);
        heading(ui, title);
        note(
            ui,
            if title == "By platform" {
                "The same 30 days as the chart, in UTC."
            } else {
                "All time"
            },
        );
        egui::Grid::new(title)
            .num_columns(4)
            .spacing(vec2(45.0, 16.0))
            .show(ui, |ui| {
                for label in [
                    if title == "By platform" {
                        "Platform"
                    } else {
                        "Link"
                    },
                    "Clicks",
                    "Opens",
                    "Fallbacks",
                ] {
                    ui.label(RichText::new(label).color(MUTED));
                }
                ui.end_row();
                let labels: Vec<_> = if title == "By platform" {
                    vec!["iOS".into(), "Android".into(), "Web".into()]
                } else {
                    rows(p, "dl.links")
                        .iter()
                        .filter_map(|row| row.first().cloned())
                        .collect()
                };
                for name in labels {
                    ui.label(name);
                    for _ in 0..3 {
                        ui.label("—");
                    }
                    ui.end_row();
                }
            });
        ui.separator();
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

fn stripe(p: &mut Project, ui: &mut Ui) {
    migrate_stripe_keys(p);
    if !crate::deployment_pages::enable(p, ui, "stripe.enabled", "Enable Stripe payments") {
        return;
    }
    let mut production = get(p, "stripe.test_mode", "true") != "true";
    let before = production;
    ui.horizontal(|ui| {
        if ui
            .add(
                egui::Label::new(RichText::new("Is Production").strong())
                    .sense(egui::Sense::click()),
            )
            .clicked()
        {
            production = !production;
        }
        crate::setup_pages::switch(ui, &mut production, "Is Production");
    });
    if before != production {
        p.settings
            .insert("stripe.test_mode".into(), (!production).to_string());
    }
    section(ui, "Deployment Status", true, |ui| {
        ui.label(RichText::new("Not deployed").color(MUTED));
        note(ui, ACCOUNT_HELP);
        cloud(ui, "Deploy");
    });
    for (mode, title) in [
        ("test", "Test Credentials"),
        ("production", "Production Credentials"),
    ] {
        ui.add_space(18.0);
        heading(ui, title);
        ui.add_space(10.0);
        pair(
            ui,
            p,
            |p, ui| {
                text(
                    p,
                    ui,
                    &format!("stripe.{mode}.publishable"),
                    "Publishable Key",
                    "",
                )
            },
            |p, ui| secret(p, ui, &format!("stripe.{mode}.secret"), "Secret Key"),
        );
    }
    ui.add_space(18.0);
    heading(ui, "Additional Settings");
    ui.add_space(10.0);
    pair(
        ui,
        p,
        |p, ui| {
            text(
                p,
                ui,
                "stripe.merchant",
                "Merchant Display Name (Required)",
                "",
            )
        },
        |p, ui| {
            text(
                p,
                ui,
                "stripe.country",
                "Merchant Country Code (Required)",
                "US",
            )
        },
    );
    text(
        p,
        ui,
        "stripe.apple_merchant_id",
        "Apple Merchant ID (Optional)",
        "",
    );
    // Keep the legacy active-pair keys synchronized for existing consumers.
    let mode = if production { "production" } else { "test" };
    for field in ["publishable", "secret"] {
        let value = get(p, &format!("stripe.{mode}.{field}"), "");
        p.settings.insert(format!("stripe.{field}"), value);
    }
}

fn revenuecat(p: &mut Project, ui: &mut Ui) {
    if !crate::deployment_pages::enable(p, ui, "revenuecat.enabled", "Enable RevenueCat") {
        return;
    }
    toggle(p, ui, "revenuecat.debug", "Enable Debug Logging", false);
    toggle(
        p,
        ui,
        "revenuecat.load_on_launch",
        "Load Data after App Launch",
        true,
    );
    ui.add_space(12.0);
    ui.separator();
    heading(ui, "RevenueCat Keys");
    ui.add_space(12.0);
    pair(
        ui,
        p,
        |p, ui| secret(p, ui, "revenuecat.apple", "App Store Key"),
        |p, ui| secret(p, ui, "revenuecat.google", "Play Store Key"),
    );
    secret(p, ui, "revenuecat.web_billing", "Web Billing Key");
    note(
        ui,
        "Starts with rcb_ or rcb_sb_. Needed for web, after you connect Stripe in RevenueCat.",
    );
    ui.add_space(12.0);
    text(p, ui, "revenuecat.web_paywall", "Web Paywall Link", "");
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
    fn recovered_submission_and_rate_boundaries() {
        assert!(!firebase_can_submit("  abcde  "));
        assert!(firebase_can_submit("  abcdef  "));
        assert!(firebase_can_submit("😀😀😀")); // Dart length counts UTF-16 code units.
        assert!(!link_can_submit("   ", true, false));
        assert!(!link_can_submit("A", false, false));
        assert!(!link_can_submit("A", true, true));
        assert!(link_can_submit(" A ", true, false));
        assert_eq!(format_rate(None), "—");
        assert_eq!(format_rate(Some(0.0)), "0%");
        assert_eq!(format_rate(Some(0.124)), "12%");
        assert_eq!(format_rate(Some(0.125)), "13%");
        assert_eq!(format_rate(Some(1.0)), "100%");
    }

    #[test]
    fn payment_switches_and_link_dialog_use_the_normal_settings_entry() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.left = LeftTab::Settings;
        select_settings(&mut app, "Stripe");
        click(&ctx, &mut app, [1600.0, 1400.0], "Enable Stripe payments");
        assert_eq!(get(&app.project, "stripe.enabled", "false"), "true");
        app.project
            .settings
            .insert("stripe.test.publishable".into(), "pk_test_fixture".into());
        app.project.settings.insert(
            "stripe.production.publishable".into(),
            "pk_live_fixture".into(),
        );
        click(&ctx, &mut app, [1600.0, 1400.0], "Is Production");
        assert_eq!(get(&app.project, "stripe.test_mode", "true"), "false");
        assert_eq!(
            get(&app.project, "stripe.publishable", ""),
            "pk_live_fixture"
        );
        select_settings(&mut app, "RevenueCat");
        click(&ctx, &mut app, [1600.0, 1400.0], "Enable RevenueCat");
        click(&ctx, &mut app, [1600.0, 1400.0], "Enable Debug Logging");
        click(
            &ctx,
            &mut app,
            [1600.0, 1400.0],
            "Load Data after App Launch",
        );
        assert_eq!(get(&app.project, "revenuecat.debug", "false"), "true");
        assert_eq!(
            get(&app.project, "revenuecat.load_on_launch", "true"),
            "false"
        );
        select_settings(&mut app, "Links");
        app.project.settings.insert("dl.enabled".into(), "true".into());
        click(&ctx, &mut app, [1100.0, 700.0], "Create a link");
        assert!(ctx
            .data_mut(|d| d.get_temp::<LinkDraft>(egui::Id::new("dynamic-link-editor")))
            .is_some());
        click(&ctx, &mut app, [1100.0, 700.0], "Cancel");
        assert!(ctx
            .data_mut(|d| d.get_temp::<LinkDraft>(egui::Id::new("dynamic-link-editor")))
            .is_none());
        frame(&ctx, &mut app, [1100.0, 700.0], vec![]);
        assert!(rows(&app.project, "dl.links").is_empty());
        app.project.settings.remove("dl.enabled");
        select_settings(&mut app, "Setup");
        click(
            &ctx,
            &mut app,
            [1600.0, 1400.0],
            "Enable FlutterFlow Dynamic Links",
        );
        click(&ctx, &mut app, [1600.0, 1400.0], "Add fingerprint");
        assert!(rows(&app.project, "dl.sha256").is_empty());
        // Firebase (firebase_page): Sign in with Google opens the wizard's Firebase step; Back, then Skip, closes it.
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
