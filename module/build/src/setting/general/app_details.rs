//! GENERAL › App Details as FlutterFlow Studio 7.2.44 draws it, measured on its captures
//! (evidence/settings-parite-20261121/flutterflow/01-general/01-app-details, 1600×1000): every row's place, the
//! fields' validation while typing and on leaving, the lists, the folding sections and the label tooltips.
//! The settings are the project's (`project.settings`); their effect on the exported code is in codegen and
//! file_editor (routes, deep linking, transitions, text scaling, names per platform).
use crate::studio::FlowApp;
use fullapp_ui::control::{any, bold, chip, decimal, digits, edit, button, icon, label, lucide, regular, row, section, select, semibold, space, switch, switch_row, text,
    tip, Border, BODY, CARD_BORDER, ERROR_TEXT, FIELD, MUTED, NOTE, SUBTITLE, TEXT, TITLE, WIDE};
use crate::core::project_setting as setting;
use egui::{pos2, vec2, Align2, Id, Rect, Sense, Stroke, StrokeKind, Ui};

/// A field column (409…745), the gap between two.
pub const COLUMN: f32 = 336.0;
pub const GAP: f32 = 16.0;

pub const DOCS: &str = "https://docs.flutterflow.io/settings-and-integrations/general-settings/app-details";
pub const PINNED_DOCS: &str = "https://docs.flutterflow.io/resources/projects/settings/flutterflow-version-management";
// The original's TutorialLinkWidget beside « Routing & Deep Linking » (pp+0x12e8e8).
pub const ROUTING_TUTORIAL: &str = "https://www.youtube.com/watch?v=WHSe-fzhREI";

pub const TRANSITIONS: &[&str] = &["Default", "Instant", "Fade", "Slide Up", "Slide Down", "Slide Left", "Slide Right", "Scale"];
pub const VERSIONS: &[&str] = &["Latest Version (Unpinned)", "Next stable release"];

pub const TIP_DESCRIPTION: &str = "An optional description for your app.\n\nThis will appear in the description field of your project's generated pubspec.yaml file. Maximum 1000 characters.";
pub const TIP_PACKAGE: &str = "This is the package name for your app.\n\nIt is used to uniquely identify your app on the Play Store and the App Store and must be unique across all apps in the Play Store and the App Store.";
pub const TIP_DISPLAY_NAME: &str = "The display name that will appear in the App Store and Play Store, as well as on the user's device. If empty, the project name will be used.";
pub const TIP_PLATFORM_NAMES: &str = "Give Android and iOS their own package name or display name. Use this when the same app is listed differently on the Play Store and the App Store.";
pub const TIP_PIN: &str = "Select the FullApp version you want to use for this project. Useful for locking a version to avoid breaking changes.";
pub const TIP_ENTRY_PAGE: &str = "Select the home page for your app.\n\nIf Authentication is enabled, then this property is automatically set to your Authentication home page.";
pub const TIP_DART_FIX: &str = "Run \"dart fix\" when downloading code.\n\nThis makes generated code cleaner and potentially more performant. However, download will take longer.";
pub const TIP_UNUSED_ASSETS: &str = "Whether to download assets that are not directly used in the project when you generate the code. This is useful if you want to use the assets in custom code.\n\nTeam assets are not affected by this setting and are only downloaded if used in the project.\n\nYou should delete unused assets if they are no longer needed to avoid reaching project size limit.";
pub const TIP_ROUTE_OBSERVERS: &str = "Generates a route observer for this app, letting custom widgets implement RouteAware and letting you register custom navigator observers below.\n\nAnalytics and monitoring SDKs typically need one to see screen changes.";
pub const TIP_SUBROUTES: &str = "If true, any time you load any particular page, the root (home) page will load behind it and be available to Navigate back to.\n\nFor example, imagine a social app where the user opens a Deep Link to a Post Page. If this setting is true, the normal back button will still work and navigate to the home page. Otherwise you will have to manage the logic yourself in the Navigate action by enabling \"Navigate to Root Page on Failure\" in the cases where there is no page to go \"back\" to.";
pub const TIP_DEEPLINK: &str = "Turn this on if your app handles deep links with a third-party plugin (Branch, AppsFlyer, app_links) instead of letting FullApp route them. Flutter enables its own deep link handling by default, which conflicts with those plugins and can stop links from opening the right page.\n\nEnabling this sets flutter_deeplinking_enabled to false in AndroidManifest.xml and FlutterDeepLinkingEnabled to false in Info.plist. Leave this off if you use FullApp navigation to handle your deep links.";
pub const TIP_COMPONENT_PREVIEW: &str = "Whether to show the component preview in the palette.\n\nConsider disabling this if you have a lot of components in your project and the palette takes too long to load.";
pub const TIP_TEXT_SELECTION: &str = "Whether to make all text in the app selectable by wrapping the app in a SelectionArea.\n\nWhen enabled, the \"Selectable\" option on individual Text widgets has no additional effect.\n\nOn pages with a large amount of text, especially long non-scrolling layouts, enabling this can add rendering overhead, most noticeably on web and desktop. Test your text-heavy pages after turning it on, or consider lazy-loading long layouts with ListView/GridView.";

// The original's messages (pp+0x14d028, pp+0x14d048).
pub const SCHEME_ERROR: &str = "Can only contain letters, numbers, +, ., or -";
pub const HOST_ERROR: &str = "Invalid host name.";


// ------------------------------------------------------------------------------------------------ the settings

/// The URL scheme: the one set, else the project's name in lower case without what a scheme can't hold (« mytesta »).
pub fn url_scheme(p: &crate::core::model::Project) -> String {
    setting::routing::SCHEME.or(p, &default_scheme(&p.name))
}
pub fn default_scheme(name: &str) -> String {
    let s: String = name.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    if s.is_empty() || !s.starts_with(|c: char| c.is_ascii_alphabetic()) { format!("app{s}") } else { s }
}
/// The deep links' host: the one set, else `<scheme>.com` (« mytesta.com »).
pub fn url_host(p: &crate::core::model::Project) -> String {
    setting::routing::HOST.or(p, &format!("{}.com", default_scheme(&p.name)))
}
pub fn scheme_valid(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphabetic()) && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}
pub fn host_valid(s: &str) -> bool {
    !s.is_empty() && s.len() <= 253 && s.split('.').all(|l| !l.is_empty() && l.len() <= 63 && !l.starts_with('-') && !l.ends_with('-')
        && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
}
/// A package name / bundle id: two segments or more, each a letter then letters, digits or underscores.
pub fn package_valid(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    parts.len() >= 2 && parts.iter().all(|p| p.starts_with(|c: char| c.is_ascii_alphabetic()) && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
}
/// The transition chosen, as the list names it (older projects kept the previous list's names).
pub fn transition(p: &crate::core::model::Project) -> &'static str {
    match setting::routing::TRANSITION.str(p) {
        "Instant" | "None" => "Instant",
        "Fade" => "Fade",
        "Slide Up" | "Bottom to Top" => "Slide Up",
        "Slide Down" | "Top to Bottom" => "Slide Down",
        "Slide Left" | "Right to Left" => "Slide Left",
        "Slide Right" | "Left to Right" => "Slide Right",
        "Scale" => "Scale",
        _ => "Default",
    }
}
/// A text scaling factor as the field shows it once left: « 5 » → « 5.0 ».
pub fn scale_text(s: &str) -> String {
    match s.trim().parse::<f64>() {
        Ok(v) if v.is_finite() => if v.fract() == 0.0 { format!("{v:.1}") } else { format!("{v}") },
        _ => String::new(),
    }
}
/// The custom navigator observers of the custom code: each top-level `NavigatorObserver name()` without
/// parameters (« NavigatorObserver myObserver() => MyNavigatorObserver(); »), with the file that declares it.
pub fn navigator_observers(p: &crate::core::model::Project) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = vec![];
    for file in p.custom_code.iter().filter(|f| !crate::editor::data::sources::is_server(f) && !f.exclude) {
        for line in file.source.lines() {
            let Some(rest) = line.strip_prefix("NavigatorObserver ") else { continue };
            let name: String = rest.trim_start().chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
            let after = rest.trim_start()[name.len()..].trim_start();
            if name.is_empty() || !after.starts_with("()") || out.iter().any(|(n, _)| *n == name) { continue; }
            out.push((name, crate::editor::data::sources::source_path(file)));
        }
    }
    out
}
/// The name the app shows: Display Name, else the project's name (« If empty, the project name will be used. »).
pub fn display_name(p: &crate::core::model::Project) -> String {
    let d = setting::app::DISPLAY_NAME.get(p);
    if d.trim().is_empty() { p.name.clone() } else { d }
}
fn per_platform(p: &crate::core::model::Project, key: &setting::Key) -> Option<String> {
    setting::app::PLATFORM_NAMES.on(p).then(|| key.get(p)).filter(|v| !v.trim().is_empty())
}
/// Android's application id and label (« Use different names per platform », else the names above).
pub fn android_package(p: &crate::core::model::Project) -> String {
    per_platform(p, &setting::app::ANDROID_PACKAGE).filter(|v| package_valid(v)).unwrap_or_else(|| crate::core::model::bundle_id(p))
}
pub fn android_label(p: &crate::core::model::Project) -> String { per_platform(p, &setting::app::ANDROID_NAME).unwrap_or_else(|| display_name(p)) }
/// iOS's bundle id and display name.
pub fn ios_bundle(p: &crate::core::model::Project) -> String {
    per_platform(p, &setting::app::IOS_BUNDLE).filter(|v| package_valid(v)).unwrap_or_else(|| crate::core::model::bundle_id(p))
}
pub fn ios_display_name(p: &crate::core::model::Project) -> String { per_platform(p, &setting::app::IOS_NAME).unwrap_or_else(|| display_name(p)) }
/// Flutter routes deep links itself unless « Disable Flutter's Built-In Deep Link Handling » is on.
pub fn flutter_deep_linking(p: &crate::core::model::Project) -> bool { !setting::routing::DISABLE_DEEPLINKING.on(p) }

/// App Details' default transition as the `TransitionInfo` the routes take (None: the platform's own, when the
/// override is off or its type is Default).
pub fn default_transition_dart(p: &crate::core::model::Project) -> Option<String> {
    if !setting::routing::OVERRIDE_TRANSITION.on(p) { return None; }
    let ms: u32 = setting::routing::TRANSITION_MS.num(p);
    let kind = match transition(p) {
        "Instant" => return Some("const TransitionInfo(hasTransition: true, duration: Duration.zero)".into()),
        "Fade" => "fade", "Slide Up" => "bottomToTop", "Slide Down" => "topToBottom", "Slide Left" => "rightToLeft",
        "Slide Right" => "leftToRight", "Scale" => "scale",
        _ => return None,
    };
    Some(format!("const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.{kind}, duration: Duration(milliseconds: {ms}))"))
}

/// `.clamp(minScaleFactor: …, maxScaleFactor: …)` for App Details' Min and Max Text Scaling Factor (None without
/// either). A maximum under the minimum is raised to it, as Flutter asks.
pub fn text_scale_clamp(p: &crate::core::model::Project) -> Option<String> {
    let read = |k: &setting::Key| k.str(p).trim().parse::<f64>().ok().filter(|v| v.is_finite() && *v >= 0.0);
    let (min, max) = (read(&setting::display::MIN_TEXT_SCALE), read(&setting::display::MAX_TEXT_SCALE_FACTOR));
    if min.is_none() && max.is_none() { return None; }
    let lo = min.unwrap_or(0.0);
    let hi = max.map(|m| m.max(lo));
    let f = |v: f64| if v.fract() == 0.0 { format!("{v:.1}") } else { format!("{v}") };
    Some(format!(".clamp(minScaleFactor: {}{})", f(lo), hi.map(|h| format!(", maxScaleFactor: {}", f(h))).unwrap_or_default()))
}

/// Run « dart fix --apply » in the downloaded code (`flutter pub get` first, so that the packages resolve).
pub fn dart_fix(sdk: Option<&std::path::Path>, dir: &std::path::Path) -> Result<(), String> {
    let sdk = sdk.ok_or("no Flutter SDK found")?;
    for (tool, args) in [("flutter", &["pub", "get"][..]), ("dart", &["fix", "--apply"][..])] {
        let out = std::process::Command::new(sdk.join("bin").join(tool)).args(args).current_dir(dir).output().map_err(|e| e.to_string())?;
        if !out.status.success() { return Err(String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or("failed").to_string()); }
    }
    Ok(())
}

fn xml(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }

/// The deep linking part of the main activity in AndroidManifest.xml, as the original writes it
/// (pp+0xb238…0xb230): Flutter's handling flag and the `<scheme>://<host>` intent filter.
pub fn android_deep_link(p: &crate::core::model::Project) -> String {
    format!("            <!-- Deep linking -->\n            <meta-data android:name=\"flutter_deeplinking_enabled\" android:value=\"{}\" />\n            <intent-filter android:autoVerify=\"true\">\n                <action android:name=\"android.intent.action.VIEW\" />\n                <category android:name=\"android.intent.category.DEFAULT\" />\n                <category android:name=\"android.intent.category.BROWSABLE\" />\n                <data android:scheme=\"{}\" android:host=\"{}\" />\n            </intent-filter>\n",
        flutter_deep_linking(p), xml(&url_scheme(p)), xml(&url_host(p)))
}

/// The deep linking keys of Info.plist (pp+0x7718…0x7740): the URL type of `<scheme>://<host>` and Flutter's flag.
pub fn ios_deep_link(p: &crate::core::model::Project) -> String {
    format!("    <key>CFBundleURLTypes</key>\n    <array>\n        <dict>\n        <key>CFBundleTypeRole</key>\n        <string>Editor</string>\n        <key>CFBundleURLName</key>\n        <string>{}</string>\n        <key>CFBundleURLSchemes</key>\n        <array>\n        <string>{}</string>\n        </array>\n        </dict>\n    </array>\n    <key>FlutterDeepLinkingEnabled</key>\n    <{}/>\n",
        xml(&url_host(p)), xml(&url_scheme(p)), flutter_deep_linking(p))
}

fn package_char(c: char) -> bool { c.is_ascii_alphanumeric() || c == '.' || c == '_' }

/// A label row (16 high, its centre 8 down) then a 32-high field 5.5 under it, for one column of a row.
const LABEL_ROW: f32 = 16.0;
const LABEL_GAP: f32 = 5.5;

// ------------------------------------------------------------------------------------------------ the page

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    fullapp_ui::control::page(ui, "app-details-scroll", |ui, inner, x| content(app, ui, inner, x));
}

fn content(app: &mut FlowApp, ui: &mut Ui, card: Rect, x: f32) {
    // The header: « App Details » and its Docs chip (centre 41.5 under the card's top), the subtitle under it.
    space(ui, 28.5);
    let r = row(ui, 25.0);
    let t = text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, "App Details", bold(TITLE), TEXT);
    let (_, docs) = chip(ui, t.right() + 10.5, r.center().y, icon::BOOK_OPEN, "Docs", Id::new("app-details-docs"));
    if docs { ui.ctx().open_url(egui::OpenUrl::new_tab(DOCS)); }
    space(ui, 4.0);
    let r = row(ui, 17.0);
    text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, "Edit the metadata and settings for your project.", regular(SUBTITLE), MUTED);
    space(ui, 19.5);
    names_row(app, ui, x);
    space(ui, 20.0);
    section(ui, card, x, "App Names", false, true, &[], |ui| app_names(app, ui, x));
    section(ui, card, x, "Pinned FullApp Version", true, true, &[(icon::BOOK_OPEN, "Docs", PINNED_DOCS)], |ui| pinned(app, ui, x));
    section(ui, card, x, "Initial Page", true, true, &[], |ui| initial_page(app, ui, x));
    section(ui, card, x, "Download Settings", true, true, &[], |ui| {
        let p = app.project.scope();
        for (i, (key, name, t)) in [(setting::download::DART_FIX, "Run \"dart fix\"", TIP_DART_FIX), (setting::download::UNUSED_ASSETS, "Download Unused Project Assets", TIP_UNUSED_ASSETS)].into_iter().enumerate() {
            if i > 0 { space(ui, 6.0); }
            if let Some(v) = switch_row(ui, x, Id::new(key.name()), name, key.on(p), Some(t)) { key.set(p, v); }
        }
        space(ui, 1.0);
    });
    section(ui, card, x, "Routing & Deep Linking", true, true, &[(icon::PLAY, "Tutorial", ROUTING_TUTORIAL)], |ui| routing(app, ui, x));
    section(ui, card, x, "Display Settings", true, true, &[], |ui| display(app, ui, x));
    section(ui, card, x, "UI Settings", true, false, &[], |ui| {
        space(ui, 0.5);
        let p = app.project.scope();
        if let Some(v) = switch_row(ui, x, Id::new(setting::app::COMPONENT_PREVIEW.name()), "Show Component Preview in Palette", setting::app::COMPONENT_PREVIEW.on(p), Some(TIP_COMPONENT_PREVIEW)) {
            setting::app::COMPONENT_PREVIEW.set(p, v);
        }
        space(ui, 2.0);
    });
    space(ui, 17.5);
}

/// Project Name (checked as it is typed, kept while valid, the last valid name back when left) and Project
/// Description (1000 characters at most).
fn names_row(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let id = Id::new("app-details-project-name");
    let enter_id = id.with("enter");
    let shown = ui.ctx().data(|d| d.get_temp::<String>(id.with("draft"))).unwrap_or_else(|| app.project.name.clone());
    let mut error = crate::core::model::project_name_error(&shown);
    if error.is_some() && shown.trim().is_empty() && ui.ctx().data(|d| d.get_temp::<bool>(enter_id).unwrap_or(false)) {
        error = Some("Project name must be at least 4 characters long.".into());
    }
    let r = row(ui, LABEL_ROW);
    label(ui, x, r.center().y, "Project Name", true);
    let dl = label(ui, x + COLUMN + GAP, r.center().y, "Project Description", false);
    tip(ui, Id::new("tip-description"), dl, TIP_DESCRIPTION);
    space(ui, LABEL_GAP);
    let r = row(ui, FIELD);
    let field = Rect::from_min_size(pos2(x, r.top()), vec2(COLUMN, FIELD));
    let e = edit(ui, field, id, &app.project.name, "", any, if error.is_some() { Border::Error } else { Border::Normal });
    if e.changed {
        ui.ctx().data_mut(|d| d.remove::<bool>(enter_id));
        if crate::core::model::project_name_error(&e.text).is_none() {
            app.project.scope().name = e.text.trim().to_string();
            app.project.scope().package_name = crate::core::model::package_for(&app.project.name);
        }
    }
    if e.enter { ui.ctx().data_mut(|d| d.insert_temp(enter_id, true)); }
    if e.left { ui.ctx().data_mut(|d| d.remove::<bool>(enter_id)); }
    let desc_rect = Rect::from_min_max(pos2(x + COLUMN + GAP, r.top()), pos2(x + WIDE, r.bottom()));
    let saved = setting::app::DESCRIPTION.get(&app.project);
    let d = edit(ui, desc_rect, Id::new(setting::app::DESCRIPTION.name()), &saved, "", any, Border::Normal);
    if d.changed {
        let text: String = d.text.chars().take(1000).collect();
        setting::app::DESCRIPTION.set(app.project.scope(), text);
    }
    if let Some(error) = error.filter(|_| e.focused || shown != app.project.name) {
        let r = row(ui, 23.0);
        text(ui, pos2(x + 10.0, r.top() + 14.5), Align2::LEFT_CENTER, &error, regular(NOTE), ERROR_TEXT);
    }
}

/// Package Name (letters, digits, dots and underscores only; an invalid one is shown red and dropped when left) and
/// Display Name; then « Use different names per platform » and, on, Android's and iOS's own names.
fn app_names(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let r = row(ui, LABEL_ROW);
    let pl = label(ui, x, r.center().y, "Package Name", true);
    tip(ui, Id::new("tip-package"), pl, TIP_PACKAGE);
    let dl = label(ui, x + COLUMN + GAP, r.center().y, "Display Name", false);
    tip(ui, Id::new("tip-display"), dl, TIP_DISPLAY_NAME);
    space(ui, LABEL_GAP);
    let r = row(ui, FIELD);
    let package = crate::core::model::bundle_id(&app.project);
    let pid = Id::new(setting::app::PACKAGE_ID.name());
    let shown = ui.ctx().data(|d| d.get_temp::<String>(pid.with("draft"))).unwrap_or_else(|| package.clone());
    let e = edit(ui, Rect::from_min_size(pos2(x, r.top()), vec2(COLUMN, FIELD)), pid, &package, "", package_char,
        if package_valid(&shown) { Border::Normal } else { Border::Error });
    // Kept when left (or Enter) valid; an invalid one is dropped when left, the previous one back.
    if (e.left || e.enter) && package_valid(&e.text) && e.text != package { setting::app::PACKAGE_ID.set(app.project.scope(), e.text.clone()); }
    let display = setting::app::DISPLAY_NAME.get(&app.project);
    let d = edit(ui, Rect::from_min_size(pos2(x + COLUMN + GAP, r.top()), vec2(COLUMN, FIELD)), Id::new(setting::app::DISPLAY_NAME.name()), &display, "", any, Border::Normal);
    if d.changed { setting::app::DISPLAY_NAME.set(app.project.scope(), d.text); }
    space(ui, 17.5);
    let platform = setting::app::PLATFORM_NAMES.on(&app.project);
    if let Some(v) = switch_row(ui, x, Id::new(setting::app::PLATFORM_NAMES.name()), "Use different names per platform", platform, Some(TIP_PLATFORM_NAMES)) {
        setting::app::PLATFORM_NAMES.set(app.project.scope(), v);
    }
    if !platform { space(ui, 1.0); return; }
    let fallback_name = { let d = setting::app::DISPLAY_NAME.get(&app.project); if d.trim().is_empty() { app.project.name.clone() } else { d } };
    let fallback_package = crate::core::model::bundle_id(&app.project);
    for (i, (platform, first, first_key, second, second_key)) in [
        ("Android", "Package Name", setting::app::ANDROID_PACKAGE, "App Label", setting::app::ANDROID_NAME),
        ("iOS", "Bundle ID", setting::app::IOS_BUNDLE, "Display Name", setting::app::IOS_NAME),
    ].into_iter().enumerate() {
        space(ui, 17.0);
        let r = row(ui, 16.0);
        text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, platform, semibold(12.0), MUTED);
        space(ui, if i == 0 { 14.0 } else { 13.0 });
        let r = row(ui, LABEL_ROW);
        label(ui, x, r.center().y, first, false);
        label(ui, x + COLUMN + GAP, r.center().y, second, false);
        space(ui, LABEL_GAP);
        let r = row(ui, FIELD);
        let id = Id::new(first_key.name());
        let saved = first_key.get(&app.project);
        let shown = ui.ctx().data(|d| d.get_temp::<String>(id.with("draft"))).unwrap_or_else(|| saved.clone());
        let e = edit(ui, Rect::from_min_size(pos2(x, r.top()), vec2(COLUMN, FIELD)), id, &saved, &fallback_package, package_char,
            if shown.is_empty() || package_valid(&shown) { Border::Normal } else { Border::Error });
        if (e.left || e.enter) && (e.text.is_empty() || package_valid(&e.text)) { first_key.set(app.project.scope(), e.text); }
        let saved = second_key.get(&app.project);
        let e = edit(ui, Rect::from_min_size(pos2(x + COLUMN + GAP, r.top()), vec2(COLUMN, FIELD)), Id::new(second_key.name()), &saved, &fallback_name, any, Border::Normal);
        if e.changed { second_key.set(app.project.scope(), e.text); }
    }
    space(ui, 12.5);
    let r = row(ui, 15.0);
    text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, "Empty fields fall back to the package name and display name above, which macOS, Windows, Linux, and web always use.", regular(NOTE), MUTED);
    space(ui, 3.0);
}

fn pinned(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let r = row(ui, LABEL_ROW);
    let l = label(ui, x, r.center().y, "Pin project to specific version", false);
    tip(ui, Id::new("tip-pin"), l, TIP_PIN);
    space(ui, LABEL_GAP);
    let r = row(ui, FIELD);
    let current = VERSIONS.iter().position(|v| *v == setting::app::PINNED_VERSION.or(&app.project, VERSIONS[0])).unwrap_or(0);
    if let Some(i) = select(ui, Rect::from_min_size(pos2(x, r.top()), vec2(300.0, FIELD)), Id::new(setting::app::PINNED_VERSION.name()), current, VERSIONS) {
        setting::app::PINNED_VERSION.set(app.project.scope(), VERSIONS[i]);
    }
    space(ui, 9.5);
    let r = row(ui, 15.0);
    text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, "Upgrading a pinned project can break things. Reverting discards edits made after the upgrade.", regular(NOTE), MUTED);
    space(ui, 1.0);
}

fn initial_page(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let auth = setting::auth::ENABLED.on(&app.project);
    let r = row(ui, LABEL_ROW);
    let l = label(ui, x, r.center().y, "Entry Page", false);
    tip(ui, Id::new("tip-entry"), l, TIP_ENTRY_PAGE);
    if auth { label(ui, x + COLUMN + GAP, r.center().y, "Logged In Page", false); }
    space(ui, LABEL_GAP);
    let r = row(ui, FIELD);
    let names: Vec<String> = app.project.pages.iter().map(|p| p.name.clone()).collect();
    let options: Vec<&str> = names.iter().map(String::as_str).collect();
    let current = app.project.pages.iter().position(|p| p.id == app.project.initial_page).unwrap_or(0);
    if let Some(i) = select(ui, Rect::from_min_size(pos2(x, r.top()), vec2(COLUMN, FIELD)), Id::new("app.entry_page"), current, &options) {
        app.project.scope().initial_page = app.project.pages[i].id;
    }
    if auth {
        let logged = setting::app::LOGGED_IN_PAGE.get(&app.project);
        let current = app.project.pages.iter().position(|p| p.id.to_string() == logged || p.name == logged).unwrap_or(current);
        if let Some(i) = select(ui, Rect::from_min_size(pos2(x + COLUMN + GAP, r.top()), vec2(COLUMN, FIELD)), Id::new(setting::app::LOGGED_IN_PAGE.name()), current, &options) {
            let id = app.project.pages[i].id.to_string();
            setting::app::LOGGED_IN_PAGE.set(app.project.scope(), id);
        }
    }
}

fn routing(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let p = app.editor.project.scope();
    let overridden = setting::routing::OVERRIDE_TRANSITION.on(p);
    if let Some(v) = switch_row(ui, x, Id::new(setting::routing::OVERRIDE_TRANSITION.name()), "Override Default Transition", overridden, None) {
        setting::routing::OVERRIDE_TRANSITION.set(p, v);
    }
    if overridden {
        space(ui, 14.0);
        let r = row(ui, LABEL_ROW);
        label(ui, x, r.center().y, "Transition Type", false);
        label(ui, x + COLUMN + GAP, r.center().y, "Transition Duration (ms)", false);
        space(ui, LABEL_GAP);
        let r = row(ui, FIELD);
        let current = TRANSITIONS.iter().position(|t| *t == transition(p)).unwrap_or(0);
        if let Some(i) = select(ui, Rect::from_min_size(pos2(x, r.top()), vec2(COLUMN, FIELD)), Id::new(setting::routing::TRANSITION.name()), current, TRANSITIONS) {
            setting::routing::TRANSITION.set(p, TRANSITIONS[i]);
        }
        let saved = setting::routing::TRANSITION_MS.get(p);
        let e = edit(ui, Rect::from_min_size(pos2(x + COLUMN + GAP, r.top()), vec2(COLUMN, FIELD)), Id::new(setting::routing::TRANSITION_MS.name()), &saved, "", digits, Border::Normal);
        if e.changed { setting::routing::TRANSITION_MS.set(p, e.text); }
        space(ui, 17.5);
    } else {
        space(ui, 6.0);
    }
    let observers = setting::routing::OBSERVERS.on(p);
    if let Some(v) = switch_row(ui, x, Id::new(setting::routing::OBSERVERS.name()), "Enable Route Observers", observers, Some(TIP_ROUTE_OBSERVERS)) {
        setting::routing::OBSERVERS.set(p, v);
    }
    if observers { route_observers(app, ui, x); }
    let p = app.editor.project.scope();
    space(ui, 18.0);
    let r = row(ui, 16.0);
    text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, "Links that open your app on the right page, and fall back to the store or your web app when it is not installed.", regular(BODY), MUTED);
    space(ui, 9.0);
    let r = row(ui, 32.0);
    if button(ui, Rect::from_min_size(pos2(x, r.top()), vec2(187.0, 32.0)), icon::LINK, "Set up Dynamic Links", Id::new("setup-dynamic-links")) {
        app.schema.settings_sel = crate::setting::SECTIONS.iter().position(|s| s.name == "Setup" && s.group == "DYNAMIC LINKS").unwrap_or(app.schema.settings_sel);
    }
    space(ui, 22.0);
    let r = row(ui, LABEL_ROW);
    label(ui, x, r.center().y, "URL Scheme", false);
    space(ui, LABEL_GAP + 0.5);
    url_row(p, ui, x);
    space(ui, 16.0);
    advanced(app, ui, x);
    space(ui, 1.0);
}

/// « Custom Navigator Observers » with Rescan, the observers found in the custom code, and how to declare one.
fn route_observers(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    space(ui, 13.0);
    let r = row(ui, 32.0);
    label(ui, x, r.center().y, "Custom Navigator Observers", false);
    let rescan = button(ui, Rect::from_min_size(pos2(x + 300.0, r.top()), vec2(100.0, 32.0)), icon::REFRESH_CW, "Rescan", Id::new("rescan-observers"));
    if rescan || !setting::routing::CUSTOM_OBSERVERS.is_set(&app.project) {
        let found = navigator_observers(&app.project).into_iter().map(|(n, _)| n).collect::<Vec<_>>().join(",");
        setting::routing::CUSTOM_OBSERVERS.set(app.project.scope(), found);
    }
    let found: Vec<String> = setting::routing::CUSTOM_OBSERVERS.str(&app.project).split(',').filter(|s| !s.is_empty()).map(String::from).collect();
    for name in &found {
        space(ui, 8.0);
        let r = row(ui, 19.0);
        text(ui, pos2(x + 15.0, r.center().y), Align2::LEFT_CENTER, &format!("{name}()"), regular(BODY), TEXT);
    }
    let para = |ui: &mut Ui, s: &str| {
        let galley = ui.painter().layout(s.to_string(), regular(BODY), MUTED, 560.0);
        let mut job = (*galley.job).clone();
        for section in &mut job.sections { section.format.line_height = Some(19.0); }
        let galley = ui.fonts_mut(|f| f.layout_job(job));
        let r = row(ui, galley.size().y);
        ui.painter().galley(pos2(x, r.top()), galley, MUTED);
    };
    space(ui, 9.5);
    para(ui, "To add a custom navigator observer, declare a top-level function in a custom code file (here or in a library this project depends on) that takes no arguments and returns a NavigatorObserver. For example:");
    space(ui, 18.0);
    let r = row(ui, 19.0);
    // « => » as the original's Inter draws it (its ligature): an arrow.
    text(ui, pos2(x + 15.0, r.center().y), Align2::LEFT_CENTER, "NavigatorObserver myObserver() \u{21D2} MyNavigatorObserver();", regular(BODY), MUTED);
    space(ui, 21.0);
    para(ui, "Return your own observer, or one from a package you have added as a dependency. Save the file, then use Rescan above to pick it up.");
    space(ui, -4.5);
}

/// « scheme :// host », each checked as typed (its message under it), the last valid value back when left.
fn url_row(p: &mut crate::core::model::Project, ui: &mut Ui, x: f32) {
    let sid = Id::new(setting::routing::SCHEME.name());
    let hid = Id::new(setting::routing::HOST.name());
    let scheme = url_scheme(p);
    let host = url_host(p);
    let draft = |ui: &Ui, id: Id, saved: &str| ui.ctx().data(|d| d.get_temp::<String>(id.with("draft"))).unwrap_or_else(|| saved.to_string());
    let (s_shown, h_shown) = (draft(ui, sid, &scheme), draft(ui, hid, &host));
    let s_error = !s_shown.is_empty() && !scheme_valid(&s_shown);
    let h_error = !h_shown.is_empty() && !host_valid(&h_shown);
    let s_border = if s_shown.is_empty() || s_error { Border::Error } else { Border::Normal };
    let h_border = if h_shown.is_empty() || h_error { Border::Error } else { Border::Normal };
    let tall = s_error || h_error;
    let r = row(ui, if tall { FIELD + 22.0 } else { FIELD });
    let place = |left: f32, has_error: bool| {
        let top = if !tall || has_error { r.top() } else { r.top() + 11.0 };
        Rect::from_min_size(pos2(left, top), vec2(230.0, FIELD))
    };
    let sr = place(x, s_error);
    let hr = place(x + 259.0, h_error);
    text(ui, pos2(x + 244.5, r.center().y), Align2::CENTER_CENTER, "://", regular(BODY), MUTED);
    let e = edit(ui, sr, sid, &scheme, "", any, s_border);
    if (e.left || e.enter) && scheme_valid(&e.text) && e.text != scheme { setting::routing::SCHEME.set(p, e.text); }
    let e = edit(ui, hr, hid, &host, "", any, h_border);
    if (e.left || e.enter) && host_valid(&e.text) && e.text != host { setting::routing::HOST.set(p, e.text); }
    for (error, rect, message) in [(s_error, sr, SCHEME_ERROR), (h_error, hr, HOST_ERROR)] {
        if !error { continue; }
        // The message is cut to the field's width, as the original's « Can only contain letters, numbers, ... ».
        let galley = ui.painter().layout_job({
            let mut job = egui::text::LayoutJob::simple_singleline(message.to_string(), regular(NOTE), ERROR_TEXT);
            job.wrap = egui::text::TextWrapping { max_width: rect.width() - 20.0, max_rows: 1, break_anywhere: false, overflow_character: Some('…') };
            job
        });
        ui.painter().galley(pos2(rect.left() + 10.0, rect.bottom() + 16.0 - galley.size().y / 2.0), galley, ERROR_TEXT);
    }
}

/// The « Advanced Route Settings » card, folded at first.
fn advanced(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let id = Id::new("advanced-route-settings");
    let mut open = ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(false));
    let top = ui.cursor().top();
    let height = if open { 147.0 } else { 51.0 };
    let r = row(ui, height);
    let cardr = Rect::from_min_max(pos2(x, top), pos2(x + WIDE, r.bottom()));
    ui.painter().rect_stroke(cardr, 10, Stroke::new(1.0, CARD_BORDER), StrokeKind::Inside);
    let cy = top + 25.5;
    let t = text(ui, pos2(x + 24.0, cy), Align2::LEFT_CENTER, "Advanced Route Settings", bold(13.6), TEXT);
    let c = text(ui, pos2(t.right() + 13.0, cy + 0.5), Align2::CENTER_CENTER,
        &(if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT }).to_string(), lucide(13.0), MUTED);
    let resp = ui.interact(t.union(c).expand(3.0), id.with("fold"), Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { open = !open; ui.ctx().data_mut(|d| d.insert_temp(id, open)); }
    if !open { return; }
    let p = app.project.scope();
    // Two switches inside the card, 46 and 82 under its title.
    for (i, (key, name, t)) in [(setting::routing::SUBROUTES_ROOT, "Pages Are Subroutes of Root Page", TIP_SUBROUTES),
        (setting::routing::DISABLE_DEEPLINKING, "Disable Flutter's Built-In Deep Link Handling", TIP_DEEPLINK)].into_iter().enumerate() {
        let cy = top + 25.5 + 46.0 + 36.0 * i as f32;
        let track = Rect::from_min_size(pos2(x + 24.0, cy - 8.5), vec2(30.0, 17.0));
        let value = key.on(p);
        switch(ui, track, value);
        let l = text(ui, pos2(x + 62.0, cy), Align2::LEFT_CENTER, name, regular(BODY), MUTED);
        let resp = ui.interact(track.union(l).expand2(vec2(2.0, 4.0)), Id::new(key.name()), Sense::click());
        tip(ui, Id::new(key.name()), l, t);
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if resp.clicked() { key.set(p, !value); }
    }
}

fn display(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let p = app.project.scope();
    let r = row(ui, LABEL_ROW);
    label(ui, x, r.center().y, "Min Text Scaling Factor", false);
    label(ui, x + COLUMN + GAP, r.center().y, "Max Text Scaling Factor", false);
    space(ui, LABEL_GAP);
    let r = row(ui, FIELD);
    for (i, key) in [setting::display::MIN_TEXT_SCALE, setting::display::MAX_TEXT_SCALE_FACTOR].into_iter().enumerate() {
        let saved = key.get(p);
        let e = edit(ui, Rect::from_min_size(pos2(x + i as f32 * (COLUMN + GAP), r.top()), vec2(COLUMN, FIELD)), Id::new(key.name()), &saved, "", decimal, Border::Normal);
        if e.changed {
            if e.text.is_empty() { key.clear(p); } else if e.text.parse::<f64>().is_ok() { key.set(p, e.text.clone()); }
        }
        if e.left { let v = scale_text(key.str(p)); if v.is_empty() { key.clear(p); } else { key.set(p, v); } }
    }
    space(ui, 13.0);
    if let Some(v) = switch_row(ui, x, Id::new(setting::display::PERSIST_TEXT_SCALE.name()), "Persist Text Scaling Factor", setting::display::PERSIST_TEXT_SCALE.on(p), None) {
        setting::display::PERSIST_TEXT_SCALE.set(p, v);
    }
    space(ui, 6.0);
    if let Some(v) = switch_row(ui, x, Id::new(setting::app::TEXT_SELECTION.name()), "Enable Text Selection", setting::app::TEXT_SELECTION.on(p), Some(TIP_TEXT_SELECTION)) {
        setting::app::TEXT_SELECTION.set(p, v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_follow_the_project_name() {
        let mut p = crate::core::model::Project::blank("mytesta");
        assert_eq!((url_scheme(&p), url_host(&p)), ("mytesta".to_string(), "mytesta.com".to_string()));
        p.name = "My Shop 2".into();
        assert_eq!((url_scheme(&p), url_host(&p)), ("myshop2".to_string(), "myshop2.com".to_string()));
        setting::routing::SCHEME.set(&mut p, "shop");
        assert_eq!(url_scheme(&p), "shop");
    }

    #[test]
    fn validations() {
        for ok in ["mytesta", "my-app", "a+b.c"] { assert!(scheme_valid(ok), "{ok}"); }
        for bad in ["My Scheme!", "1abc", "", "a b"] { assert!(!scheme_valid(bad), "{bad}"); }
        for ok in ["mytesta.com", "a-b.example.org", "localhost"] { assert!(host_valid(ok), "{ok}"); }
        for bad in ["a b/c", "", "-a.com", "a..b"] { assert!(!host_valid(bad), "{bad}"); }
        for ok in ["com.mycompany.mytesta", "a.b", "com.my_company.app2"] { assert!(package_valid(ok), "{ok}"); }
        for bad in ["abc", "abcX.9", "", "com.", ".com", "1com.app"] { assert!(!package_valid(bad), "{bad}"); }
        assert_eq!(scale_text("5"), "5.0");
        assert_eq!(scale_text("0.5"), "0.5");
        assert_eq!(scale_text("x"), "");
    }

    #[test]
    fn older_transition_names_read_as_the_lists() {
        let mut p = crate::core::model::Project::blank("t");
        assert_eq!(transition(&p), "Default");
        for (old, new) in [("Right to Left", "Slide Left"), ("Bottom to Top", "Slide Up"), ("None", "Instant"), ("Scale", "Scale")] {
            setting::routing::TRANSITION.set(&mut p, old);
            assert_eq!(transition(&p), new);
        }
    }
}

#[cfg(test)]
mod export_tests {
    use crate::core::model::*;
    use crate::core::project_setting as setting;

    pub fn settings_sample() -> Vec<(setting::Key, &'static str)> {
        vec![(setting::app::DESCRIPTION, "A test app: \"quoted\""), (setting::app::DISPLAY_NAME, "My Testa"), (setting::app::PLATFORM_NAMES.key().clone(), "true"),
            (setting::app::ANDROID_PACKAGE, "com.mycompany.mytesta.android"), (setting::app::ANDROID_NAME, "Testa Droid"), (setting::app::IOS_BUNDLE, "com.mycompany.mytesta.ios"),
            (setting::app::IOS_NAME, "Testa iOS"), (setting::routing::OVERRIDE_TRANSITION.key().clone(), "true"), (setting::routing::TRANSITION, "Slide Left"), (setting::routing::TRANSITION_MS.key().clone(), "250"),
            (setting::routing::OBSERVERS.key().clone(), "true"), (setting::routing::SUBROUTES_ROOT.key().clone(), "true"), (setting::routing::DISABLE_DEEPLINKING.key().clone(), "true"), (setting::routing::SCHEME, "testa"),
            (setting::routing::HOST, "testa.example.com"), (setting::display::MIN_TEXT_SCALE, "0.8"), (setting::display::MAX_TEXT_SCALE_FACTOR, "1.5"), (setting::app::TEXT_SELECTION.key().clone(), "true")]
    }

    /// A blank « mytesta » with every App Details setting changed, as the parity states set them.
    pub fn sample() -> Project {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        let mut second = Page::new("DetailPage");
        second.root.children.push(Node::new(Kind::Text).with(|p| *p.text_mut() = "Detail".into()));
        p.pages.push(second);
        let mut observer = crate::editor::data::sources::SourceFile::default();
        observer.name = "myObserver".into();
        observer.category = "Actions".into();
        observer.source = "import 'package:flutter/material.dart';\n\nNavigatorObserver myObserver() => NavigatorObserver();\n\nFuture<dynamic> myObserverAction(BuildContext context) async {\n  return null;\n}\n".into();
        p.custom_code.push(observer);
        for (k, v) in settings_sample() {
            k.set(&mut p, v);
        }
        p
    }

    fn file<'a>(files: &'a [crate::export::codegen::CodeFile], path: &str) -> &'a str {
        files.iter().find(|f| f.path == path).map(|f| f.text.as_str()).unwrap_or_else(|| panic!("no {path}"))
    }

    #[test]
    fn app_details_settings_reach_the_exported_code() {
        let p = sample();
        let files = crate::export::codegen::all_files(&p);
        let main = file(&files, "lib/main.dart");
        assert!(main.contains("navigatorObservers: appNavigatorObservers,"), "{main}");
        assert!(main.contains("final List<NavigatorObserver> appNavigatorObservers = <NavigatorObserver>[\n  routeObserver,\n  myObserver(),\n];"), "{main}");
        assert!(main.contains("import 'custom_code/actions/my_observer.dart';"), "{main}");
        assert!(main.contains("onGenerateRoute: (settings) => pageRoute(settings, routes, const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.rightToLeft, duration: Duration(milliseconds: 250))),"), "{main}");
        assert!(main.contains("onGenerateInitialRoutes: (name) => initialRoutes(name, routes, root: HomePage.routeName, rootBehind: true"), "{main}");
        assert!(main.contains("textScaler: MediaQuery.of(context).textScaler.clamp(minScaleFactor: 0.8, maxScaleFactor: 1.5)"), "{main}");
        assert!(main.contains("SelectionArea(child: HomePage())"), "{main}");
        let sources = files.iter().find(|f| f.path.ends_with("variable_sources.dart")).expect("variable sources");
        assert!(sources.text.contains("extends RouteObserver<ModalRoute<dynamic>>"), "{}", sources.text);
        let pubspec = file(&files, "pubspec.yaml");
        assert!(pubspec.contains("description: \"A test app: \\\"quoted\\\"\""), "{pubspec}");
        let platform = crate::editor::code::file_editor::export_files(&p);
        let manifest = file(&platform, "android/app/src/main/AndroidManifest.xml");
        assert!(manifest.contains("<meta-data android:name=\"flutter_deeplinking_enabled\" android:value=\"false\" />"), "{manifest}");
        assert!(manifest.contains("<data android:scheme=\"testa\" android:host=\"testa.example.com\" />"), "{manifest}");
        assert!(file(&platform, "android/app/build.gradle").contains("applicationId 'com.mycompany.mytesta.android'"));
        assert!(file(&platform, crate::editor::code::file_editor::ANDROID_STRINGS).contains(">Testa Droid<"));
        let plist = file(&platform, "ios/Runner/Info.plist");
        assert!(plist.contains("<key>CFBundleDisplayName</key><string>Testa iOS</string>"), "{plist}");
        assert!(plist.contains("<key>FlutterDeepLinkingEnabled</key>\n    <false/>"), "{plist}");
        assert!(plist.contains("<string>testa</string>") && plist.contains("<string>testa.example.com</string>"), "{plist}");
        let scaffold = crate::export::platform_scaffold::files(&p);
        let pbx = scaffold.iter().find(|(path, _)| path == "ios/Runner.xcodeproj/project.pbxproj").map(|(_, b)| String::from_utf8_lossy(b).to_string()).unwrap();
        assert!(pbx.contains("PRODUCT_BUNDLE_IDENTIFIER = com.mycompany.mytesta.ios;"));
    }

    #[test]
    fn a_blank_project_exports_the_originals_defaults() {
        let p = crate::core::model::project_from_template("Blank", "mytesta");
        let files = crate::export::codegen::all_files(&p);
        let main = file(&files, "lib/main.dart");
        assert!(main.contains("navigatorObservers: [routeObserver],") && !main.contains("appNavigatorObservers"));
        assert!(main.contains("onGenerateRoute: (settings) => pageRoute(settings, routes),"), "{main}");
        assert!(main.contains("onGenerateInitialRoutes: (name) => initialRoutes(name, routes, root: HomePage.routeName),"), "{main}");
        assert!(!main.contains("clamp("));
        assert!(file(&files, "pubspec.yaml").contains("description: A new Flutter project.\n"));
        let platform = crate::editor::code::file_editor::export_files(&p);
        let manifest = file(&platform, "android/app/src/main/AndroidManifest.xml");
        assert!(manifest.contains("android:value=\"true\" />") && manifest.contains("<data android:scheme=\"mytesta\" android:host=\"mytesta.com\" />"), "{manifest}");
        assert!(file(&platform, "android/app/build.gradle").contains("applicationId 'com.mycompany.mytesta'"));
        assert!(file(&platform, "ios/Runner/Info.plist").contains("<key>FlutterDeepLinkingEnabled</key>\n    <true/>"));
        assert!(file(&platform, crate::editor::code::file_editor::ANDROID_STRINGS).contains(">mytesta<"));
    }

    #[test]
    fn persisted_text_scale_is_read_at_launch_and_saved() {
        let mut p = crate::core::model::project_from_template("Blank", "t");
        let call = ActionCall { kind: "update_text_scaling".into(), params: [("factor".to_string(), "1.2".to_string())].into_iter().collect(), ..Default::default() };
        p.pages[0].root.children.push(Node::new(Kind::Button).on_tap(Action::Do(call)));
        let main = |p: &Project| crate::export::codegen::all_files(p).into_iter().find(|f| f.path == "lib/main.dart").unwrap().text;
        let utils = |p: &Project| crate::export::codegen::all_files(p).into_iter().find(|f| f.path.ends_with("action_utils.dart")).unwrap().text;
        assert!(!main(&p).contains("initializeTextScaleFactor"));
        setting::display::PERSIST_TEXT_SCALE.set(&mut p, true);
        assert!(main(&p).contains("  await initializeTextScaleFactor();\n"), "{}", main(&p));
        let u = utils(&p);
        assert!(u.contains("prefs.getDouble(_textScaleFactorKey)") && u.contains("prefs.setDouble(_textScaleFactorKey, factor)"), "{u}");
        setting::display::MIN_TEXT_SCALE.set(&mut p, "0.8");
        assert!(main(&p).contains("TextScaler.linear(factor)).clamp(minScaleFactor: 0.8)"), "{}", main(&p));
    }

    #[test]
    fn instant_default_and_clamps() {
        let mut p = crate::core::model::project_from_template("Blank", "t");
        setting::routing::OVERRIDE_TRANSITION.set(&mut p, true);
        assert_eq!(super::default_transition_dart(&p), None, "Default keeps the platform's");
        setting::routing::TRANSITION.set(&mut p, "Instant");
        assert_eq!(super::default_transition_dart(&p).unwrap(), "const TransitionInfo(hasTransition: true, duration: Duration.zero)");
        setting::display::MIN_TEXT_SCALE.set(&mut p, "5.0");
        setting::display::MAX_TEXT_SCALE_FACTOR.set(&mut p, "0.5");
        assert_eq!(super::text_scale_clamp(&p).unwrap(), ".clamp(minScaleFactor: 5.0, maxScaleFactor: 5.0)");
        setting::display::MAX_TEXT_SCALE_FACTOR.clear(&mut p);
        assert_eq!(super::text_scale_clamp(&p).unwrap(), ".clamp(minScaleFactor: 5.0)");
    }

    #[test]
    fn unused_assets_follow_the_download_setting() {
        let mut p = crate::core::model::project_from_template("Blank", "t");
        p.assets = vec!["/tmp/used.png".into(), "/tmp/unused.png".into()];
        p.pages[0].root.children.push(Node::new(Kind::Image).with(|n| *n.image_path_mut() = "/tmp/used.png".into()));
        assert!(crate::render::media::export_sources(&p).contains("/tmp/used.png"));
        assert!(!crate::render::media::export_sources(&p).contains("/tmp/unused.png"));
        setting::download::UNUSED_ASSETS.set(&mut p, true);
        assert!(crate::render::media::export_sources(&p).contains("/tmp/unused.png"));
        assert_eq!(crate::render::media::sources(&p).len(), 2, "the pickers still list every asset");
    }
}

#[cfg(test)]
#[test]
#[ignore = "writes the sample project for the Flutter build check (FULLAPP_SAMPLE_OUT=<file.json>)"]
fn write_app_details_sample() {
    let out = std::env::var("FULLAPP_SAMPLE_OUT").expect("FULLAPP_SAMPLE_OUT");
    std::fs::write(out, crate::core::model::project_to_json(&export_tests::sample())).unwrap();
}

#[cfg(test)]
mod ui_tests {
    use crate::gate::settings_parity::{parse_state, render};

    fn texts(state: serde_json::Value) -> String {
        let dir = crate::repo::root().join("target/test-scratch/app-details");
        let state = parse_state(&state).unwrap();
        let file = render(&state, &dir).unwrap();
        std::fs::read_to_string(file.with_extension("txt")).unwrap()
    }

    #[test]
    fn every_app_details_setting_survives_saving() {
        let p = super::export_tests::sample();
        let back = crate::core::model::project_from_json(&crate::core::model::project_to_json(&p)).unwrap();
        for (k, _) in super::export_tests::settings_sample().into_iter().filter(|(k, _)| k.name() != crate::core::project_setting::app::DISPLAY_NAME.name()) {
            assert_eq!(k.raw(&back), k.raw(&p), "{}", k.name());
        }
    }

    #[test]
    fn an_invalid_package_name_is_dropped_when_left() {
        let typed = texts(serde_json::json!({"capture": "package-typed", "steps": [{"click": "y>280,y<320:com.mycompany.mytesta", "dx": 150}, {"key": "End"}, {"key": "Backspace", "times": 21}, {"type": "abc"}]}));
        assert!(typed.lines().any(|l| l.ends_with("\tabc")), "{typed}");
        let left = texts(serde_json::json!({"capture": "package-left", "steps": [{"click": "y>280,y<320:com.mycompany.mytesta", "dx": 150}, {"key": "End"}, {"key": "Backspace", "times": 21}, {"type": "abc"}, {"blur": true}]}));
        assert!(left.lines().any(|l| l.ends_with("\tcom.mycompany.mytesta")) && !left.lines().any(|l| l.ends_with("\tabc")), "{left}");
    }

    #[test]
    fn the_url_scheme_says_what_it_takes() {
        let t = texts(serde_json::json!({"capture": "scheme", "steps": [{"scroll": -2000}, {"click": "x<640,y>400:mytesta", "dx": 120}, {"key": "End"}, {"key": "Backspace", "times": 7}, {"type": "My Scheme!"}]}));
        assert!(t.contains(super::SCHEME_ERROR), "{t}");
        let t = texts(serde_json::json!({"capture": "observers", "settings": {(crate::core::project_setting::routing::OBSERVERS.name()): "true"}, "steps": [{"scroll": -400}]}));
        assert!(t.contains("\tCustom Navigator Observers") && t.contains("\tRescan"), "{t}");
    }
}
