//! Integration settings with recovered Dart AOT rules documented in MECHANICS.md.
//! See evidence/eleven-integrations and INTEGRATIONS_REVIEW.md for provenance/limits.
use crate::{app::*, deployment_pages::{choice, heading, note, pair, primary, section, text, toggle, upload}, integration_pages::{cloud, secret}, model::*, settings::{get, rows, set_rows}};
use egui::{vec2, RichText, Ui};
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};

/// Original _kAllowedSQLiteParameterTypes, 0x1a0bd74, in insertion order.
const SQLITE_TYPES: [&str; 9] = [
    "Integer", "Double", "String", "ImagePath", "VideoPath", "AudioPath",
    "Boolean", "DateTime", "JSON",
];

/// Dart String.trim includes BOM and excludes Unicode NEXT LINE (U+0085).
fn dart_trim(value: &str) -> &str {
    value.trim_matches(|c: char| (c.is_whitespace() && c != '\u{0085}') || c == '\u{feff}')
}

pub(crate) const NAMES: [&str; 11] = ["Braintree", "Razorpay", "SQLite", "GitHub", "Google Analytics", "Google Maps", "AdMob", "Algolia", "Mux Livestream", "OneSignal", "Gemini"];

pub(crate) fn metadata(name: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match name {
        "Braintree" => ("Braintree", "Accept payments in your app with Braintree/Paypal integration.", "integrations/payments/braintree/"),
        "Razorpay" => ("Razorpay", "Accept payments in your app with Razorpay integration.", "integrations/payments/razorpay/"),
        "SQLite" => ("SQLite", "Configure your local SQLite database below to enhance your app's offline experience.", "integrations/database/sqlite/"),
        "GitHub" => ("GitHub", "Connect a GitHub repository to your project. You will have to install the FlutterFlow GitHub App to the repository. Adding a repository will allow you to push the code from this project to a separate branch in your chosen repository.", "exporting/push-to-github/"),
        "Google Analytics" => ("Google Analytics", "Add Google Analytics to your project to track user events.", "integrations/google-analytics/"),
        "Google Maps" => ("Google Maps", "Configure your Google Maps keys to use Google Map widgets.", "integrations/google-maps/generate-maps-keys/"),
        "AdMob" => ("AdMob", "Configure your AdMob settings.", "integrations/ads/admob/"),
        "Algolia" => ("Algolia", "Add search to your app with Algolia. Algolia search in FlutterFlow is tied to your Firestore collections. In order to use it you must configure your Firestore settings and add at least one collection.", "integrations/search/algolia-search/"),
        "Mux Livestream" => ("Mux Livestream", "Configure your Mux access tokens for streaming live videos using MuxBroadcast widget.", "integrations/mux/"),
        "OneSignal" => ("OneSignal", "Send email and SMS notifications with OneSignal.", "concepts/notifications/one-signal/"),
        "Gemini" => ("Gemini", "With the Gemini action, you can generate text, process text-and-image inputs, and count tokens.", "integrations/gemini/"),
        _ => return None,
    })
}

pub(crate) fn content(app: &mut FlowApp, ui: &mut Ui, name: &str) {
    match name {
        "Braintree" | "Razorpay" => payment(&mut app.project, ui, name),
        "SQLite" => sqlite(app, ui),
        "GitHub" => github(&mut app.project, ui),
        "Google Analytics" => google_analytics(&mut app.project, ui),
        "Google Maps" => maps(&mut app.project, ui),
        "AdMob" => admob(&mut app.project, ui),
        "Algolia" => algolia(app, ui),
        "Mux Livestream" => mux(&mut app.project, ui),
        "OneSignal" => onesignal(&mut app.project, ui),
        "Gemini" => gemini(&mut app.project, ui),
        _ => {},
    }
}

fn enabled(p: &mut Project, ui: &mut Ui, key: &str, label: &str) -> bool {
    crate::deployment_pages::enable(p, ui, key, label)
}

/// Original credential order and SHA-1 chain at 0x25778a4 / 0x263be2c /
/// 0x2634304 / 0x2635c0c -> 0x24bb3c -> 0xd6d34.
fn deployment_hash(p: &Project, prefix: &str) -> String {
    let keys: &[&str] = match prefix {
        "braintree" => &[
            "braintree.sandbox.merchant",
            "braintree.sandbox.public_key",
            "braintree.sandbox.private_key",
            "braintree.production.merchant",
            "braintree.production.public_key",
            "braintree.production.private_key",
        ],
        "razorpay" => &[
            "razorpay.test.key", "razorpay.test.secret",
            "razorpay.production.key", "razorpay.production.secret",
        ],
        "mux" => &["mux.token_id", "mux.token_secret"],
        "onesignal" => &["onesignal.app_id", "onesignal.api_key", "onesignal.organization_key"],
        _ => unreachable!("unsupported deployment provider"),
    };
    let mut input = String::new();
    for key in keys {
        input.push_str(dart_trim(&get(p, key, "")));
    }
    if prefix == "onesignal" {
        // Original fourth input is the ordered list's full Dart string, including [].
        let tags: Vec<String> = serde_json::from_str(&get(p, "onesignal.tags", "[]")).unwrap_or_default();
        input.push_str(dart_trim(&format!("[{}]", tags.join(", "))));
    }
    format!("{:x}", Sha1::digest(input.as_bytes()))
}

fn deployment(p: &mut Project, ui: &mut Ui, prefix: &str) {
    let hash = deployment_hash(p, prefix);
    // Local adapter for the original deployment record's configuration hash.
    // A deployment record is only read here, never manufactured by the editor.
    let deployed_hash = get(p, &format!("{prefix}.deployed_hash"), "");
    let status = match deployed_hash.as_str() {
        "" => "Not deployed",
        saved if saved == hash => "Deployed",
        _ => "Configuration changed",
    };
    section(ui, "Deployment Status", true, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(status).color(MUTED));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| cloud(ui, "Deploy"));
        });
        note(ui, "Deployment requires a connected FlutterFlow account.");
    });
}

/// Preserve legacy credentials once, without overwriting either newly separated pair.
fn migrate_payment(p: &mut Project, prefix: &str, mode: &str, fields: &[&str]) {
    let marker = format!("{prefix}.credentials_migrated");
    if get(p, &marker, "false") == "true" { return; }
    for field in fields {
        if let Some(value) = p.settings.get(&format!("{prefix}.{field}")).cloned() {
            p.settings.entry(format!("{prefix}.{mode}.{field}")).or_insert(value);
        }
    }
    p.settings.insert(marker, "true".into());
}

fn payment(p: &mut Project, ui: &mut Ui, name: &str) {
    let braintree = name == "Braintree";
    let prefix = if braintree { "braintree" } else { "razorpay" };
    let fields: &[&str] = if braintree { &["merchant", "tokenization", "public_key", "private_key", "apple_merchant_id", "google_merchant_id"] } else { &["key", "secret"] };
    let mut production = if braintree { get(p, "braintree.sandbox", "true") != "true" } else { get(p, "razorpay.production", "false") == "true" };
    let sandbox = if braintree { "sandbox" } else { "test" };
    migrate_payment(p, prefix, if production { "production" } else { sandbox }, fields);
    if !enabled(p, ui, &format!("{prefix}.enabled"), if braintree { "Enable Braintree/PayPal" } else { "Enable Razorpay payments" }) { return; }
    if !braintree {
        note(ui, "Razorpay is currently only available for Indian businesses and allows them to accept payments from local and global customers. Supports a wide range of payment methods, including credit and debit cards, net banking, UPI, and digital wallets.");
        ui.add_space(12.0);
    }
    let mut value = production;
    ui.horizontal(|ui| {
        if ui.add(egui::Label::new(RichText::new("Is Production").strong()).sense(egui::Sense::click())).clicked() { value = !value; }
        crate::setup_pages::switch(ui, &mut value, "Is Production");
    });
    production = value;
    if braintree { p.settings.insert("braintree.sandbox".into(), (!production).to_string()); }
    else { p.settings.insert("razorpay.production".into(), production.to_string()); }
    deployment(p, ui, prefix);
    if braintree {
        pair(ui, p, |p, ui| braintree_credentials(p, ui, "sandbox", "Credentials (Sandbox)"), |p, ui| braintree_credentials(p, ui, "production", "Credentials (Production)"));
    } else {
        for (mode, label) in [("test", "Test Credentials"), ("production", "Production Credentials")] {
            ui.add_space(18.0); heading(ui, label); ui.add_space(10.0);
            pair(ui, p, |p, ui| text(p, ui, &format!("razorpay.{mode}.key"), "Key ID", ""), |p, ui| secret(p, ui, &format!("razorpay.{mode}.secret"), "Key Secret"));
        }
    }
    let mode = if production { "production" } else { sandbox };
    for field in fields {
        if let Some(value) = p.settings.get(&format!("{prefix}.{mode}.{field}")).cloned() { p.settings.insert(format!("{prefix}.{field}"), value); }
        else { p.settings.remove(&format!("{prefix}.{field}")); }
    }
}

fn braintree_credentials(p: &mut Project, ui: &mut Ui, mode: &str, title: &str) {
    ui.add_space(18.0); heading(ui, title); ui.add_space(12.0);
    for (field, label) in [("merchant", "Merchant ID"), ("tokenization", "Tokenization Key"), ("public_key", "Public Key")] {
        text(p, ui, &format!("braintree.{mode}.{field}"), label, "");
    }
    secret(p, ui, &format!("braintree.{mode}.private_key"), "Private Key");
    text(p, ui, &format!("braintree.{mode}.apple_merchant_id"), "Apple Merchant ID (Optional)", "");
    text(p, ui, &format!("braintree.{mode}.google_merchant_id"), "Google Merchant ID (Optional)", "");
}

fn github(p: &mut Project, ui: &mut Ui) {
    crate::settings_ui::card(ui, "github-repository", "Repository", Some(true), "", |_| {}, |ui| {
        ui.add_space(14.0);
        ui.label(RichText::new("Repository URL").size(13.0).color(MUTED));
        ui.add_space(2.0);
        let mut repo = get(p, "github.repo", "");
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let width = (ui.available_width() - 92.0).max(120.0);
            if ui.add_sized([width, 30.0], egui::TextEdit::singleline(&mut repo).hint_text("https://github.com/owner/repository")
                .vertical_align(egui::Align::Center)).changed() {
                p.settings.insert("github.repo".into(), repo.clone());
            }
            ui.add_enabled_ui(false, |ui| crate::settings_ui::primary(ui, Some('\u{e102}'), "Connect"))
                .response.on_disabled_hover_text("Repository association and pushing require a connected FlutterFlow account.");
        });
        if !repo.is_empty() && !valid_repository(&repo) { note(ui, "Use a URL like https://github.com/owner/repository"); }
    });
    crate::settings_ui::card(ui, "github-advanced", "Advanced Settings", Some(true), "", |_| {}, |ui| {
        ui.add_space(20.0);
        crate::settings_ui::row(ui, 20.0, |ui| {
            crate::settings_ui::switch_setting(p, ui, "github.dart_fix", "Run \"dart fix\"", true, false);
            crate::settings_ui::info(ui, "Runs \"dart fix --apply\" on the code before it is pushed.");
        });
        ui.add_space(4.0);
    });
}

fn valid_repository(url: &str) -> bool {
    // Original canSubmit 0x19b57dc, splitPath 0x19b5960 and repoName 0x19b587c.
    const PREFIX: &str = "https://github.com/";
    if !url.starts_with(PREFIX) { return false; }
    let path = url.replace(PREFIX, "");
    let parts: Vec<_> = path.split('/').collect();
    parts.len() == 2 && !dart_trim(parts[0]).is_empty()
        && !dart_trim(&parts[1].replace(".git", "")).is_empty()
}

fn google_analytics(p: &mut Project, ui: &mut Ui) {
    if !enabled(p, ui, "ga.enabled", "Enable Google Analytics") { return; }
    note(ui, "Go to the Analytics Dashboard tab in Firebase to enable!"); ui.add_space(14.0);
    ui.separator(); ui.add_space(14.0); heading(ui, "Automatically Log Events"); ui.add_space(12.0);
    for (key, label, default, help) in [
        ("ga.page_view", "On Page Load", false, "Logs a \"screen_view\" event with the page name."),
        ("ga.action_start", "On Actions Start", false, "Logs \"{WIDGET_NAME}_{TRIGGER_TYPE}\" when a widget starts its actions, e.g. on tap."),
        ("ga.actions", "On Each Individual Action", false, "Logs \"{WIDGET_NAME}_{ACTION_NAME}\" for every action a widget runs."),
        ("ga.auth", "On Authentication", false, "Logs sign up, login, logout and other auth events as \"{ACTION_TYPE}\"."),
    ] { ui.push_id(key, |ui| { toggle(p, ui, key, label, default); }).response.on_hover_text(help); }
}

fn maps(p: &mut Project, ui: &mut Ui) {
    crate::settings_ui::card(ui, "maps-api-keys", "API Keys", Some(true), "Google Cloud keys that load maps on each platform.", |_| {}, |ui| {
        let fields = [("maps.android", "Android API Key"), ("maps.ios", "iOS API Key"), ("maps.web", "Web API Key")];
        if ui.available_width() >= 720.0 {
            crate::settings_ui::columns(ui, 3, |cols| for (col, (key, label)) in cols.iter_mut().zip(fields) { text(p, col, key, label, ""); });
        } else { for (key, label) in fields { text(p, ui, key, label, ""); } }
    });
}

fn admob(p: &mut Project, ui: &mut Ui) {
    if !enabled(p, ui, "admob.enabled", "Enable AdMob") { return; }
    pair(ui, p, |p, ui| text(p, ui, "admob.android_app", "AdMob Android App Key", ""), |p, ui| text(p, ui, "admob.ios_app", "AdMob iOS App Key", ""));
    ui.add_space(12.0);
    for (key, label, default) in [
        ("admob.test_ads", "Show Test Ads", true),
        ("admob.consent_at_launch", "Show GDPR Consent Dialog at App Launch", false),
        ("admob.child_directed", "Child-directed setting", false),
        ("admob.under_age", "Users under the age of consent", false),
    ] { toggle(p, ui, key, label, default); }
    choice(p, ui, "admob.content_rating", "Ad content filtering", "Unset", &["Unset", "G", "PG", "T", "MA"]);
}

fn algolia(app: &mut FlowApp, ui: &mut Ui) {
    if app.project.collections.is_empty() {
        if crate::settings_ui::empty_card(ui, '\u{e0ad}', "No Collections Created", "Create a Firestore collection to index it with Algolia.", Some((None, "Configure Firestore"))) {
            app.left = LeftTab::Firestore;
        }
        return;
    }
    let p = &mut app.project;
    if !enabled(p, ui, "algolia.enabled", "Enable Algolia") { return; }
    // Original clearNonExistentCollections 0x256c21c and predicate 0x256c34c.
    let mut indexes = rows(p, "algolia.indexes");
    let count = indexes.len();
    indexes.retain(|row| row.first().is_some_and(|name| p.collections.iter().any(|c| c.name == *name)));
    if indexes.len() != count { set_rows(p, "algolia.indexes", &indexes); }
    pair(ui, p, |p, ui| text(p, ui, "algolia.app_id", "Application ID", ""), |p, ui| text(p, ui, "algolia.search_key", "Search API Key", ""));
    section(ui, "Indexed Collections", true, |ui| {
        note(ui, "The collections in your Firebase are listed below. Please check the collections you want to search."); ui.add_space(12.0);
        if p.collections.is_empty() { note(ui, "No collections available."); }
        let mut entries = rows(p, "algolia.indexes"); let before = entries.clone();
        for collection in &p.collections {
            let mut selected = entries.iter().any(|r| r.first() == Some(&collection.name));
            if ui.checkbox(&mut selected, RichText::new(&collection.name).strong()).changed() {
                if selected { entries.push(vec![collection.name.clone(), collection.name.clone()]); }
                else { entries.retain(|r| r.first() != Some(&collection.name)); }
            }
            ui.separator();
        }
        if entries != before { set_rows(p, "algolia.indexes", &entries); }
    });
}

fn mux(p: &mut Project, ui: &mut Ui) {
    if !enabled(p, ui, "mux.enabled", "Enable Mux Broadcast") { return; }
    deployment(p, ui, "mux"); ui.add_space(18.0); heading(ui, "Mux Access Tokens"); ui.add_space(12.0);
    pair(ui, p, |p, ui| secret(p, ui, "mux.token_id", "Token ID"), |p, ui| secret(p, ui, "mux.token_secret", "Token Secret"));
}

fn onesignal(p: &mut Project, ui: &mut Ui) {
    if !enabled(p, ui, "onesignal.enabled", "Enable OneSignal") { return; }
    deployment(p, ui, "onesignal"); ui.add_space(18.0); heading(ui, "OneSignal Credentials"); ui.add_space(12.0);
    text(p, ui, "onesignal.app_id", "App ID", "");
    pair(ui, p, |p, ui| secret(p, ui, "onesignal.api_key", "API Key"), |p, ui| secret(p, ui, "onesignal.organization_key", "Organization API Key"));
}

fn gemini(p: &mut Project, ui: &mut Ui) {
    if !enabled(p, ui, "gemini.enabled", "Enable Gemini") { return; }
    section(ui, "API Keys", true, |ui| {
        let previous = get(p, "gemini.api_key", "");
        secret(p, ui, "gemini.api_key", "API Key (Web)");
        normalize_gemini_web_key(p, &previous);
        pair(ui, p, |p, ui| secret(p, ui, "gemini.android_key", "Android API Key"), |p, ui| secret(p, ui, "gemini.ios_key", "API Key (iOS)"));
        note(ui, "Used in Android and iOS builds. Falls back to the web API key when empty.");
        toggle(p, ui, "gemini.web_key_restricted", "I have restricted my Gemini API Key (Web)", false);
    });
    for message in gemini_errors(p) {
        ui.add_space(8.0);
        note(ui, message);
    }
}

/// Original updateGeminiWebApiKey 0x26018c8 and clearGeminiWebApiKey 0x2601834.
fn normalize_gemini_web_key(p: &mut Project, previous: &str) {
    let edited = get(p, "gemini.api_key", "");
    if edited == previous {
        return;
    }
    let value = dart_trim(&edited).to_string();
    if value != previous {
        p.settings.insert("gemini.web_key_restricted".into(), "false".into());
    }
    p.settings.insert("gemini.api_key".into(), value);
}

/// Original geminiConfigErrors 0x41add4 and trimmed-key predicate 0x419194.
pub(crate) fn gemini_errors(p: &Project) -> Vec<&'static str> {
    if get(p, "gemini.enabled", "false") != "true" {
        return vec![];
    }
    let keys = ["gemini.api_key", "gemini.android_key", "gemini.ios_key"];
    if keys.iter().all(|key| dart_trim(&get(p, key, "")).is_empty()) {
        return vec!["Missing API Key for Gemini"];
    }
    if !dart_trim(&get(p, "gemini.api_key", "")).is_empty()
        && get(p, "gemini.web_key_restricted", "false") != "true"
    {
        return vec!["Verify that your Gemini API Key is restricted to the domains your app runs on. Tap this error and check \"I have restricted my Gemini API Key (Web)\" in settings to dismiss."];
    }
    vec![]
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub(crate) struct SqlQuery {
    pub name: String,
    pub sql: String,
    pub variables: Vec<Vec<String>>,
    pub columns: Vec<Vec<String>>,
}

#[derive(Clone, Default)]
pub(crate) struct SqlDraft { pub index: Option<usize>, pub query: SqlQuery }
pub(crate) const SQL_DRAFT: &str = "sqlite-query-draft";

fn queries(p: &Project, key: &str) -> Vec<SqlQuery> { serde_json::from_str(&get(p, key, "[]")).unwrap_or_default() }

fn sql_error(draft: &SqlDraft, all: &[SqlQuery]) -> Option<&'static str> {
    if draft.query.name.trim().is_empty() { return Some("Enter a query name."); }
    if all.iter().enumerate().any(|(i, q)| Some(i) != draft.index && q.name == draft.query.name.trim()) { return Some("A query with this name already exists."); }
    if draft.query.sql.trim().is_empty() { return Some("Enter a SQL query."); }
    None
}

fn sqlite(app: &mut FlowApp, ui: &mut Ui) {
    migrate_sqlite(&mut app.project);
    if !enabled(&mut app.project, ui, "sqlite.enabled", "Enable SQLite") { return; }
    ui.add_space(12.0); ui.separator(); ui.add_space(14.0);
    let mut tab = app.schema.settings_tabs.get("SQLite").copied().unwrap_or(0).min(2);
    let labels = ["Database Configuration", "Read Queries", "Update Queries"];
    if ui.available_width() >= 680.0 {
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(vec2(210.0, 150.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                heading(ui, "SQLite Settings"); ui.add_space(14.0);
                for (i, label) in labels.iter().enumerate() { if ui.selectable_value(&mut tab, i, *label).clicked() { ui.ctx().data_mut(|d| d.remove::<SqlDraft>(egui::Id::new(SQL_DRAFT))); } ui.add_space(12.0); }
            });
            ui.separator();
            ui.vertical(|ui| { ui.set_width(ui.available_width()); sqlite_tab(&mut app.project, ui, tab); });
        });
    } else {
        heading(ui, "SQLite Settings");
        ui.horizontal_wrapped(|ui| for (i, label) in labels.iter().enumerate() { if ui.selectable_value(&mut tab, i, *label).clicked() { ui.ctx().data_mut(|d| d.remove::<SqlDraft>(egui::Id::new(SQL_DRAFT))); } });
        ui.add_space(18.0); sqlite_tab(&mut app.project, ui, tab);
    }
    app.schema.settings_tabs.insert("SQLite".into(), tab);
}

fn migrate_sqlite(p: &mut Project) {
    if get(p, "sqlite.queries_migrated", "false") == "true" { return; }
    let old = rows(p, "sqlite.queries");
    for (key, read) in [("sqlite.read_queries", true), ("sqlite.update_queries", false)] {
        let mut entries = queries(p, key);
        for row in &old {
            let sql = row.get(1).cloned().unwrap_or_default();
            let first = sql.split_whitespace().next().unwrap_or("").to_ascii_uppercase();
            let is_read = matches!(first.as_str(), "SELECT" | "WITH" | "PRAGMA" | "EXPLAIN");
            let name = row.first().cloned().unwrap_or_default();
            if is_read == read && !entries.iter().any(|q| q.name == name && q.sql == sql) {
                entries.push(SqlQuery { name, sql, ..Default::default() });
            }
        }
        if !entries.is_empty() { p.settings.insert(key.into(), serde_json::to_string(&entries).unwrap()); }
    }
    // Keep the historical list intact as well as the migrated, editable queries.
    p.settings.insert("sqlite.queries_migrated".into(), "true".into());
}

fn sqlite_tab(p: &mut Project, ui: &mut Ui, tab: usize) {
    if tab == 0 {
        heading(ui, "Database Configuration"); note(ui, "Set up your database details and initialization file below."); ui.add_space(18.0);
        pair(ui, p, |p, ui| text(p, ui, "sqlite.name", "Database Name", ""), |p, ui| upload(p, ui, "sqlite.database", "Database File (.db)", "Upload database", &["db", "sqlite", "sqlite3"]));
        return;
    }
    let key = if tab == 1 { "sqlite.read_queries" } else { "sqlite.update_queries" };
    heading(ui, if tab == 1 { "Read Queries" } else { "Update Queries" }); ui.add_space(12.0);
    let id = egui::Id::new(SQL_DRAFT);
    let mut all = queries(p, key);
    let mut draft = ui.ctx().data_mut(|d| d.get_temp::<SqlDraft>(id));
    let mut remove = None;
    for (i, query) in all.iter().enumerate() {
        ui.push_id(i, |ui| ui.horizontal(|ui| {
            if ui.selectable_label(draft.as_ref().is_some_and(|d| d.index == Some(i)), &query.name).clicked() { draft = Some(SqlDraft { index: Some(i), query: query.clone() }); }
            if ui.small_button("×").on_hover_text("Delete query").clicked() { remove = Some(i); }
        }));
    }
    if let Some(i) = remove {
        all.remove(i);
        if let Some(d) = draft.as_mut() { if d.index == Some(i) { draft = None; } else if let Some(index) = d.index.as_mut() { if *index > i { *index -= 1; } } }
        p.settings.insert(key.into(), serde_json::to_string(&all).unwrap());
    }
    if primary(ui, "+ Add Query").clicked() { draft = Some(SqlDraft::default()); }
    if let Some(d) = draft.as_mut() {
        ui.add_space(18.0); ui.separator(); ui.label("Query Name");
        ui.add(egui::TextEdit::singleline(&mut d.query.name).id_salt("sql-query-name").desired_width(f32::INFINITY));
        ui.label("SQL Query");
        ui.add(egui::TextEdit::multiline(&mut d.query.sql).id_salt("sql-query-statement").code_editor().desired_rows(5).desired_width(f32::INFINITY));
        ui.add_space(12.0); heading(ui, "Variables"); sql_fields(ui, "variables", &mut d.query.variables);
        if tab == 1 { ui.add_space(12.0); heading(ui, "Output Columns"); sql_fields(ui, "columns", &mut d.query.columns); }
        let error = sql_error(d, &all);
        if let Some(error) = error { note(ui, error); }
        let mut close = false;
        ui.horizontal(|ui| {
            if ui.button("Cancel").clicked() { close = true; }
            if ui.add_enabled(error.is_none(), egui::Button::new("Save Query").fill(ACCENT)).clicked() {
                d.query.name = d.query.name.trim().into();
                if let Some(index) = d.index { all[index] = d.query.clone(); } else { all.push(d.query.clone()); }
                p.settings.insert(key.into(), serde_json::to_string(&all).unwrap()); close = true;
            }
        });
        if close { draft = None; }
    }
    ui.ctx().data_mut(|d| if let Some(draft) = draft { d.insert_temp(id, draft); } else { d.remove::<SqlDraft>(id); });
}

fn sql_fields(ui: &mut Ui, salt: &str, fields: &mut Vec<Vec<String>>) {
    ui.push_id(salt, |ui| {
        let mut remove = None;
        for (i, row) in fields.iter_mut().enumerate() {
            row.resize(2, String::new());
            ui.push_id(i, |ui| ui.horizontal(|ui| {
                let width = (ui.available_width() - 150.0).max(60.0);
                ui.add_sized([width, 28.0], egui::TextEdit::singleline(&mut row[0]).hint_text("Name"));
                egui::ComboBox::from_id_salt("type").selected_text(if row[1].is_empty() { "String" } else { &row[1] }).show_ui(ui, |ui| {
                    for ty in SQLITE_TYPES { ui.selectable_value(&mut row[1], ty.into(), ty); }
                });
                if ui.small_button("×").clicked() { remove = Some(i); }
            }));
        }
        if let Some(i) = remove { fields.remove(i); }
        if ui.small_button("+ Add").clicked() { fields.push(vec![String::new(), "String".into()]); }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audit::ui_test::{click, frame};

    fn app(ctx: &egui::Context, name: &str) -> FlowApp {
        let mut app = FlowApp::new_with_context(ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.left = LeftTab::Settings;
        app.schema.settings_sel = crate::settings::SECTIONS.iter().position(|s| s.name == name).unwrap();
        app
    }

    #[test]
    fn payment_mode_migration_and_switch_preserve_both_pairs() {
        for (name, prefix, legacy_key, mode, enable) in [
            ("Braintree", "braintree", "merchant", "sandbox", "Enable Braintree/PayPal"),
            ("Razorpay", "razorpay", "key", "test", "Enable Razorpay payments"),
        ] {
            let ctx = egui::Context::default(); let mut app = app(&ctx, name);
            app.project.settings.insert(format!("{prefix}.{legacy_key}"), "legacy-test".into());
            app.project.settings.insert(format!("{prefix}.production.{legacy_key}"), "saved-live".into());
            click(&ctx, &mut app, [1600.0, 1400.0], enable);
            assert_eq!(get(&app.project, &format!("{prefix}.{mode}.{legacy_key}"), ""), "legacy-test");
            click(&ctx, &mut app, [1600.0, 1400.0], "Is Production");
            assert_eq!(get(&app.project, &format!("{prefix}.{legacy_key}"), ""), "saved-live");
            click(&ctx, &mut app, [1600.0, 1400.0], "Is Production");
            assert_eq!(get(&app.project, &format!("{prefix}.{legacy_key}"), ""), "legacy-test");
            let saved = serde_json::to_string(&app.project).unwrap();
            let loaded: Project = serde_json::from_str(&saved).unwrap();
            assert_eq!(get(&loaded, &format!("{prefix}.production.{legacy_key}"), ""), "saved-live");
        }
    }

    #[test]
    fn sqlite_legacy_queries_remain_available_after_upgrade() {
        let mut p = Project::blank("SQLite");
        set_rows(&mut p, "sqlite.queries", &[vec!["GetNotes".into(), "SELECT * FROM Notes".into()], vec!["AddNote".into(), "INSERT INTO Notes VALUES (1)".into()]]);
        migrate_sqlite(&mut p); migrate_sqlite(&mut p);
        assert_eq!(queries(&p, "sqlite.read_queries").len(), 1);
        assert_eq!(queries(&p, "sqlite.update_queries").len(), 1);
        assert_eq!(rows(&p, "sqlite.queries").len(), 2);
    }

    #[test]
    fn sqlite_editor_validates_saves_edits_cancels_and_separates_query_types() {
        let ctx = egui::Context::default(); let mut app = app(&ctx, "SQLite");
        let size = [1600.0, 1400.0];
        click(&ctx, &mut app, size, "Enable SQLite");
        click(&ctx, &mut app, size, "Read Queries");
        click(&ctx, &mut app, size, "Add Query");
        let id = egui::Id::new(SQL_DRAFT);
        let mut draft = ctx.data_mut(|d| d.get_temp::<SqlDraft>(id)).unwrap();
        assert!(sql_error(&draft, &[]).is_some());
        draft.query = SqlQuery { name: "GetNotes".into(), sql: "SELECT * FROM Notes".into(), variables: vec![vec!["noteId".into(), "String".into()]], columns: vec![vec!["Title".into(), "String".into()]] };
        ctx.data_mut(|d| d.insert_temp(id, draft));
        click(&ctx, &mut app, size, "String");
        click(&ctx, &mut app, size, "ImagePath");
        assert_eq!(ctx.data_mut(|d| d.get_temp::<SqlDraft>(id)).unwrap().query.variables[0][1], "ImagePath");
        click(&ctx, &mut app, size, "Save Query");
        assert_eq!(queries(&app.project, "sqlite.read_queries").len(), 1);
        assert!(queries(&app.project, "sqlite.update_queries").is_empty());
        click(&ctx, &mut app, size, "GetNotes");
        let mut draft = ctx.data_mut(|d| d.get_temp::<SqlDraft>(id)).unwrap();
        draft.query.sql = "SELECT Title FROM Notes".into();
        ctx.data_mut(|d| d.insert_temp(id, draft));
        click(&ctx, &mut app, size, "Save Query");
        assert_eq!(queries(&app.project, "sqlite.read_queries")[0].sql, "SELECT Title FROM Notes");
        click(&ctx, &mut app, size, "Add Query");
        let duplicate = SqlDraft { query: queries(&app.project, "sqlite.read_queries")[0].clone(), ..Default::default() };
        assert!(sql_error(&duplicate, &queries(&app.project, "sqlite.read_queries")).unwrap().contains("already exists"));
        ctx.data_mut(|d| d.insert_temp(id, duplicate));
        click(&ctx, &mut app, size, "Cancel");
        assert_eq!(queries(&app.project, "sqlite.read_queries").len(), 1);
        click(&ctx, &mut app, size, "Update Queries");
        frame(&ctx, &mut app, size, vec![]);
        assert!(ctx.data_mut(|d| d.get_temp::<SqlDraft>(id)).is_none());
        let restored: Project = serde_json::from_str(&serde_json::to_string(&app.project).unwrap()).unwrap();
        assert_eq!(queries(&restored, "sqlite.read_queries")[0].columns[0][0], "Title");
    }

    #[test]
    fn analytics_defaults_and_admob_controls_persist_through_real_ui() {
        let ctx = egui::Context::default(); let mut app = app(&ctx, "Google Analytics"); let size = [1600.0, 1400.0];
        click(&ctx, &mut app, size, "Enable Google Analytics");
        click(&ctx, &mut app, size, "On Page Load");
        click(&ctx, &mut app, size, "On Actions Start");
        assert_eq!(get(&app.project, "ga.page_view", "false"), "true");
        assert_eq!(get(&app.project, "ga.action_start", "false"), "true");
        app.schema.settings_sel = crate::settings::SECTIONS.iter().position(|s| s.name == "AdMob").unwrap();
        click(&ctx, &mut app, size, "Enable AdMob");
        for label in ["Show GDPR Consent Dialog at App Launch", "Child-directed setting", "Users under the age of consent"] { click(&ctx, &mut app, size, label); }
        for key in ["admob.consent_at_launch", "admob.child_directed", "admob.under_age"] { assert_eq!(get(&app.project, key, "false"), "true"); }
    }

    #[test]
    fn algolia_selection_uses_project_collections_and_preserves_existing_mapping() {
        let ctx = egui::Context::default(); let mut app = app(&ctx, "Algolia"); let size = [1600.0, 1400.0];
        app.project.collections = ["users", "products"].into_iter().map(|name| DataType { name: name.into(), fields: vec![], folder: String::new() }).collect();
        set_rows(&mut app.project, "algolia.indexes", &[vec!["products".into(), "existing_index".into()]]);
        click(&ctx, &mut app, size, "Enable Algolia");
        click(&ctx, &mut app, size, "users");
        assert!(rows(&app.project, "algolia.indexes").contains(&vec!["products".into(), "existing_index".into()]));
        assert!(rows(&app.project, "algolia.indexes").contains(&vec!["users".into(), "users".into()]));
        click(&ctx, &mut app, size, "products");
        assert_eq!(rows(&app.project, "algolia.indexes"), vec![vec!["users", "users"]]);
    }

    #[test]
    fn recovered_github_gate_matches_original_boundaries() {
        for url in ["https://github.com/owner/repo", "https://github.com/ owner / repo.git ", "https://github.com/owner/rep.git.o.git", "https://github.com/owner/repo?value=1"] {
            assert!(valid_repository(url), "{url}");
        }
        for url in [" https://github.com/owner/repo", "https://github.com/owner/repo/", "http://github.com/owner/repo", "https://github.com//repo", "https://github.com/owner/.git", "https://github.com/owner/repo/tree/main"] {
            assert!(!valid_repository(url), "{url}");
        }
    }

    #[test]
    fn recovered_deployment_hashes_use_trimmed_ordered_credentials() {
        let mut p = Project::blank("Hash");
        for (key, value) in [("braintree.sandbox.merchant", " a "), ("braintree.sandbox.public_key", "b"), ("braintree.sandbox.private_key", "c"), ("braintree.production.merchant", "d"), ("braintree.production.public_key", "e"), ("braintree.production.private_key", " f ")] {
            p.settings.insert(key.into(), value.into());
        }
        let hash = deployment_hash(&p, "braintree");
        assert_eq!(hash, "1f8ac10f23c5b5bc1167bda84b833e5c057a77d2");
        p.settings.insert("braintree.sandbox.tokenization".into(), "ignored-by-original-hash".into());
        p.settings.insert("braintree.sandbox".into(), "false".into());
        assert_eq!(deployment_hash(&p, "braintree"), hash);
        p.settings.insert("braintree.production.private_key".into(), "changed".into());
        assert_ne!(deployment_hash(&p, "braintree"), hash);
        for (prefix, fields) in [("razorpay", vec!["test.key", "test.secret", "production.key", "production.secret"]), ("mux", vec!["token_id", "token_secret"]), ("onesignal", vec!["app_id", "api_key", "organization_key"])] {
            let input: String = fields.iter().enumerate().map(|(i, field)| {
                let value = char::from(b'a' + i as u8).to_string();
                p.settings.insert(format!("{prefix}.{field}"), format!(" {value} "));
                value
            }).collect();
            let expected_input = if prefix == "onesignal" { format!("{input}[]") } else { input };
            assert_eq!(deployment_hash(&p, prefix), format!("{:x}", Sha1::digest(expected_input.as_bytes())));
        }
        p.settings.insert("onesignal.tags".into(), "[\"first\",\"second\"]".into());
        assert_eq!(deployment_hash(&p, "onesignal"), format!("{:x}", Sha1::digest(b"abc[first, second]")));
        assert_eq!(dart_trim("\u{feff} key \u{feff}"), "key");
        assert_eq!(dart_trim("\u{0085}key\u{0085}"), "\u{0085}key\u{0085}");
    }

    #[test]
    fn gemini_key_changes_reset_confirmation_and_report_original_errors() {
        let ctx = egui::Context::default();
        let mut ui_app = app(&ctx, "Gemini");
        ui_app.project.settings.insert("gemini.enabled".into(), "true".into());
        let output = frame(&ctx, &mut ui_app, [1100.0, 700.0], vec![]);
        assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.job.text == "Missing API Key for Gemini")));
        let mut p = Project::blank("Gemini");
        assert!(gemini_errors(&p).is_empty());
        p.settings.insert("gemini.enabled".into(), "true".into());
        assert_eq!(crate::settings::warnings(&p, "Gemini"), vec!["Missing API Key for Gemini"]);
        p.settings.insert("gemini.android_key".into(), "android-only".into());
        assert!(gemini_errors(&p).is_empty());
        p.settings.insert("gemini.api_key".into(), "web".into());
        p.settings.insert("gemini.web_key_restricted".into(), "true".into());
        p.settings.insert("gemini.api_key".into(), " web ".into());
        normalize_gemini_web_key(&mut p, "web");
        assert_eq!(get(&p, "gemini.api_key", ""), "web");
        assert!(gemini_errors(&p).is_empty());
        p.settings.insert("gemini.api_key".into(), " changed ".into());
        normalize_gemini_web_key(&mut p, "web");
        assert_eq!(get(&p, "gemini.api_key", ""), "changed");
        assert_eq!(get(&p, "gemini.web_key_restricted", "true"), "false");
        assert!(gemini_errors(&p)[0].contains("Verify that your Gemini API Key"));
        p.settings.insert("gemini.web_key_restricted".into(), "true".into());
        p.settings.insert("gemini.api_key".into(), "".into());
        normalize_gemini_web_key(&mut p, "changed");
        assert_eq!(get(&p, "gemini.web_key_restricted", "true"), "false");
        assert!(gemini_errors(&p).is_empty());
    }

    #[test]
    fn sqlite_types_and_algolia_pruning_follow_original_rules() {
        assert_eq!(SQLITE_TYPES, ["Integer", "Double", "String", "ImagePath", "VideoPath", "AudioPath", "Boolean", "DateTime", "JSON"]);
        let ctx = egui::Context::default(); let mut app = app(&ctx, "Algolia");
        app.project.collections = vec![DataType { name: "users".into(), fields: vec![], folder: String::new() }];
        set_rows(&mut app.project, "algolia.indexes", &[vec!["deleted".into(), "old".into()], vec!["users".into(), "custom_index".into()]]);
        click(&ctx, &mut app, [1600.0, 1400.0], "Enable Algolia");
        assert_eq!(rows(&app.project, "algolia.indexes"), vec![vec!["users", "custom_index"]]);
        let loaded: Project = serde_json::from_str(&serde_json::to_string(&app.project).unwrap()).unwrap();
        assert_eq!(rows(&loaded, "algolia.indexes"), vec![vec!["users", "custom_index"]]);
    }
}
