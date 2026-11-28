use crate::studio::FlowApp;
use fullapp_ui::control::{self as kit, regular, bold, lucide, space, text, Border, BODY, FIELD, NOTE, WIDE};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use crate::setting::platform_settings as ps;
use crate::core::project_setting as setting;
use egui::{pos2, vec2, Align2, Id, Key, Rect, Sense, Stroke, StrokeKind, Ui};

pub const DOCS: &str = "https://docs.flutterflow.io/settings-and-integrations/project-setup/platforms";

const HINT: Role = Role::BuildSettingPlatformsHint;
const PILL_RED: Role = Role::BuildSettingPlatformsPillRed;
const WARNING: Role = Role::BuildSettingPlatformsWarning;
const ERROR_NOTE: Role = Role::ErrorText;

const LUCIDE_X: char = '\u{e1b2}';
const LUCIDE_TRIANGLE_ALERT: char = '\u{e193}';
const LUCIDE_ROCKET: char = '\u{e286}';

const CARD_GAP: f32 = 16.0;
const PLATFORM_COLUMN: f32 = 336.0;
const SDK_FIELD: f32 = 236.0;
const SDK_GAP: f32 = 16.0;
const WEB_FIELD: f32 = 330.0;

pub const URL_STRATEGIES: &[&str] = &["Path (default)", "Hash", "Don't update URL"];
pub const CORS_PROXIES: &[&str] = &["None", "Deploy with Firebase", "Custom Proxy URL"];

pub const TIP_MACOS: &str = "macOS support is in alpha. Proceed with\ncaution.";
pub const TIP_WINDOWS: &str = "Windows support is in alpha. Proceed with\ncaution.\n\nFirebase is not supported on Windows.";
pub const TIP_LINUX: &str = "Proceed with caution.\n\nFirebase is not supported on Linux.";
pub const TIP_KOTLIN: &str = "Configure the Kotlin version for your Android\napp. Leave empty to use the current default\n(2.2.20).";
pub const TIP_MIN_SDK: &str = "Configure the minimum SDK version for your\nAndroid app. Leave empty to use the current\ndefault (24).";
pub const TIP_COMPILE_SDK: &str = "Configure the compile SDK version for your\nAndroid app. Leave empty to use the current\ndefault (36).";
pub const TIP_TARGET_SDK: &str = "Configure the target SDK version for your\nAndroid app. Leave empty to use the current\ndefault (36).";
pub const TIP_BROAD_MEDIA: &str = "If checked, your app will be able to request\nphoto library permission on Android. This\nrequires you to declare your app following\nGoogle Play's Photo and Video Permissions\npolicy (https://support.google.com/\ngoogleplay/android-developer/answer/14115180).";
pub const TIP_EDGE: &str = "If checked, your app draws behind the status and navigation bars on Android 10 and later. Wrap\ninteractive content in a SafeArea so it stays clear of the system bars.\n\nLearn more:\nhttps://docs.flutter.dev/release/breaking-changes/default-systemuimode-edge-to-edge#context";
pub const TIP_IOS_MIN: &str = "Configure the minimum iOS version for your app.\nLeave empty to use the current default (15.0.0).";
pub const TIP_IPAD: &str = "(Advanced) If checked, your app will no longer\nsupport iPad.\n\nWARNING: Disabling this setting after your app\nhas already been published in the App Store\nmay lead to any updates being rejected by\nApple, since it will be a breaking change for any\nexisting iPad users.";
pub const TIP_SPM: &str = "(Advanced) If checked, every iOS and macOS plugin is installed with CocoaPods.\n\nBy default Flutter resolves plugins that support Swift Package Manager through it and leaves the rest on\nCocoaPods. Turn this on if a plugin, a custom pod, or a Podfile hook in your project only works under\nCocoaPods.\n\nSome projects already build with CocoaPods only and are unaffected by this setting, including those\nusing Firebase Analytics, push notifications, or a custom Firebase Apple SDK version.";
pub const TIP_URL_STRATEGY: &str = "How your web app shows the current page in\nthe browser address bar.\n\nPath (default): clean URLs like /profile. Links to a\npage and refreshing a page work, as long as\nyour host serves index.html for every path.\n\nHash: URLs like /#/profile. Links and refresh\nwork on any host. If you use Dynamic Links, end\nthe Web app URL in their settings with /#/.\n\nDon't update URL: for apps embedded inside\nanother website. Pages change inside the app,\nbut the address bar and browser history are left\nalone. The app always opens on its initial page,\nlinks to a specific page and refresh on a page\nare not supported, and the browser back button\nleaves the app instead of going to the previous\npage.\n\nRun Mode always uses Hash URLs. This setting\napplies to the web app you publish or download.";
pub const TIP_CORS: &str = "When using CanvasKit, some images can be\nblocked from loading if the server is not\nconfigured to allow loading them from other\nwebsites\n\nIf you are only loading images from your\nFirebase Storage, select \"None\" and follow the\nsteps in our documentation here:\n\n\nhttps://docs.flutterflow.io/concepts/file-handling/upload-data#web-access-for-pdfs-and-other-files\nOtherwise, we need to use a CORS proxy, as\ndescribed here:\n\n\nhttps://docs.flutter.dev/platform-integration/web/\nweb-images#lack-control-over-the-image-server-use-a-cors-proxy\n\nIn this case we have two options:\n\nDeploy with Firebase: If you are using Firebase,\nwe can deploy a proxy for you with a simple\nclick of a button below!\n\nCustom Proxy URL: Otherwise, you can specify\nyour own custom proxy URL that will be used to\nload images.";
pub const TIP_EMOJI: &str = "Importing the Emoji library is necessary if your\napp may use emojis anywhere in any text\nwidget. However, this will increase the size of\nyour app on web.";
pub const TIP_CANVASKIT: &str = "When enabled, CanvasKit will be served from\nyour own server instead of a CDN. Useful for\napps that need to work offline or in restricted\nnetwork environments.";
pub const TIP_WASM: &str = "(Advanced) If checked, your app will build using\nFlutter's WASM web renderer. This is currently in\nbeta, so proceed with caution. For more info,\nvisit:\nhttps://docs.flutter.dev/platform-integration/web/renderers\n\nNote: WASM is not supported in test mode.";

fn lines(s: String) -> String {
    s.replace("\\n", "\n")
}

fn tip_text(s: &str) -> String {
    match s {
        TIP_MACOS => lines(t!("build-setting-platforms-tip-macos")),
        TIP_WINDOWS => lines(t!("build-setting-platforms-tip-windows")),
        TIP_LINUX => lines(t!("build-setting-platforms-tip-linux")),
        TIP_KOTLIN => lines(t!("build-setting-platforms-tip-kotlin")),
        TIP_MIN_SDK => lines(t!("build-setting-platforms-tip-min-sdk")),
        TIP_COMPILE_SDK => lines(t!("build-setting-platforms-tip-compile-sdk")),
        TIP_TARGET_SDK => lines(t!("build-setting-platforms-tip-target-sdk")),
        TIP_BROAD_MEDIA => lines(t!("build-setting-platforms-tip-broad-media")),
        TIP_EDGE => lines(t!("build-setting-platforms-tip-edge")),
        TIP_IOS_MIN => lines(t!("build-setting-platforms-tip-ios-min")),
        TIP_IPAD => lines(t!("build-setting-platforms-tip-ipad")),
        TIP_SPM => lines(t!("build-setting-platforms-tip-spm")),
        TIP_URL_STRATEGY => lines(t!("build-setting-platforms-tip-url-strategy")),
        TIP_CORS => lines(t!("build-setting-platforms-tip-cors")),
        TIP_EMOJI => lines(t!("build-setting-platforms-tip-emoji")),
        TIP_CANVASKIT => lines(t!("build-setting-platforms-tip-canvaskit")),
        TIP_WASM => lines(t!("build-setting-platforms-tip-wasm")),
        _ => s.to_string(),
    }
}

fn option_text(s: &str) -> String {
    match s {
        "Path (default)" => t!("build-setting-platforms-path-default"),
        "Hash" => t!("build-setting-platforms-hash"),
        "Don't update URL" => t!("build-setting-platforms-dont-update-url"),
        "None" => t!("build-setting-platforms-none"),
        "Deploy with Firebase" => t!("build-setting-platforms-deploy-with-firebase"),
        "Custom Proxy URL" => t!("build-setting-platforms-custom-proxy-url"),
        _ => s.to_string(),
    }
}

pub fn field_error(p: &crate::core::model::Project, key: &setting::Key, value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() { return None; }
    let name = key.name();
    let is_min = name == setting::android::MIN_SDK.name();
    let is_compile = name == setting::android::COMPILE_SDK.name();
    let is_target = name == setting::android::TARGET_SDK.name();
    if name == setting::android::KOTLIN.name() {
        (ps::version3(value).is_none()).then(|| t!("build-setting-platforms-use-a-version-like-2-2-20"))
    } else if name == setting::ios::DEPLOYMENT_TARGET.name() {
        (ps::version3(value).is_none()).then(|| t!("build-setting-platforms-use-a-version-like-15-0-0"))
    } else if is_min || is_compile || is_target {
        let Some(n) = ps::api_level(value) else { return Some(t!("build-setting-platforms-enter-an-api-level")) };
        let min = if is_min { n.max(ps::ANDROID_MIN_SDK) } else { ps::minimum_android(p) };
        let compile = if is_compile { n } else { ps::compile_sdk(p) };
        let target = if is_target { n } else { ps::target_sdk(p) };
        if is_min && min > compile {
            Some(t!("build-setting-platforms-at-most-the-compile-sdk", value = compile.to_string()))
        } else if is_min && min > target {
            Some(t!("build-setting-platforms-at-most-the-target-sdk", value = target.to_string()))
        } else if is_compile && n < min {
            Some(t!("build-setting-platforms-at-least-the-minimum-sdk", value = min.to_string()))
        } else if is_compile && n < target {
            Some(t!("build-setting-platforms-at-least-the-target-sdk", value = target.to_string()))
        } else if is_target && n < min {
            Some(t!("build-setting-platforms-at-least-the-minimum-sdk", value = min.to_string()))
        } else if is_target && n > compile {
            Some(t!("build-setting-platforms-at-most-the-compile-sdk", value = compile.to_string()))
        } else {
            None
        }
    } else if name == setting::web::CORS_PROXY_URL.name() {
        (!ps::proxy_url_valid(value)).then(|| t!("build-setting-platforms-enter-a-url-starting-with-https"))
    } else if name == setting::web::CANVASKIT_BASE_URL.name() {
        (!ps::canvaskit_url_valid(value)).then(|| t!("build-setting-platforms-enter-a-url-or-a-path-ending-with-slash"))
    } else {
        None
    }
}

pub fn field_note(p: &crate::core::model::Project, key: &setting::Key) -> Option<String> {
    let saved = key.or(p, "");
    let saved = saved.trim();
    if saved.is_empty() || field_error(p, key, saved).is_some() { return None; }
    let name = key.name();
    if name == setting::android::KOTLIN.name() {
        (ps::kotlin(p) != saved).then(|| t!("build-setting-platforms-export-uses-flutters-minimum", value = ps::kotlin(p).to_string()))
    } else if name == setting::android::MIN_SDK.name() {
        (ps::minimum_android(p).to_string() != saved).then(|| t!("build-setting-platforms-export-uses-flutters-minimum", value = ps::minimum_android(p).to_string()))
    } else if name == setting::ios::DEPLOYMENT_TARGET.name() {
        ps::version3(saved).filter(|v| v[0] < ps::IOS_MIN_MAJOR).map(|_| t!("build-setting-platforms-export-uses-lowest-supported", value = ps::minimum_ios(p).to_string()))
    } else {
        None
    }
}

pub fn issues(p: &crate::core::model::Project) -> Vec<(u8, String)> {
    let mut v = vec![];
    if ps::enabled(p).contains(&"web") && setting::web::CORS_PROXY.str(p) == "Deploy with Firebase" {
        v.push((2, "CanvasKit CORS Proxy: Firebase functions not deployed for CORS proxy url.".to_string()));
    }
    v
}

fn tip(ui: &Ui, id: Id, target: Rect, tip_text: &str, below: bool) {
    kit::tip_with(ui, id, target, tip_text, if below { kit::TipStyle::PLATFORMS_BELOW } else { kit::TipStyle::PLATFORMS_ABOVE });
}

fn label(ui: &Ui, x: f32, cy: f32, s: &str, tooltip: Option<&str>) -> Rect {
    let r = kit::label(ui, x, cy, s, false);
    if let Some(tooltip) = tooltip { tip(ui, Id::new(("platforms-tip", s)), r, &tip_text(tooltip), false); }
    r
}

#[allow(clippy::too_many_arguments)]
fn switch(ui: &mut Ui, x: f32, cy: f32, key: &str, name: &str, value: bool, locked: bool, tooltip: Option<&str>) -> (Rect, Option<bool>) {
    let id = Id::new(("platforms-switch", key));
    let state = if locked { kit::SwitchState::Locked } else { kit::SwitchState::Enabled };
    let (l, clicked) = kit::switch_label_with(ui, x, cy, id, name, value, 38.0, state);
    if let Some(tooltip) = tooltip { tip(ui, id, l, &tip_text(tooltip), false); }
    (l, clicked)
}

fn setting_switch(p: &mut crate::core::model::Project, ui: &mut Ui, x: f32, cy: f32, key: &setting::Flag, name: &str, tooltip: Option<&str>) {
    let value = key.on(p);
    if let Some(v) = switch(ui, x, cy, key.name(), name, value, false, tooltip).1 { key.set(p, v); }
}

fn card(ui: &mut Ui, x: f32, key: &str, title: &str, open_default: bool, content: impl FnOnce(&mut Ui, f32)) {
    kit::fold_card_with(ui, Id::new(("platforms-card", key)), x, x + WIDE, title, None, open_default, kit::FoldCardStyle::PLATFORMS, content);
}

struct Field { text: String, changed: bool, focused: bool }

fn field(ui: &mut Ui, rect: Rect, id: Id, saved: &str, hint: &str, hint_color: Role, allow: fn(char) -> bool, border: Border) -> Field {
    let draft_id = id.with("draft");
    let mut value = ui.ctx().data(|d| d.get_temp::<String>(draft_id)).unwrap_or_else(|| saved.to_string());
    let focused_before = ui.memory(|m| m.has_focus(id));
    kit::field_frame(ui, rect, focused_before, border);
    let mut cleared = false;
    if !value.is_empty() {
        let at = pos2(rect.right() - 18.5, rect.center().y);
        let resp = ui.interact(Rect::from_center_size(at, vec2(18.0, 18.0)), id.with("clear"), Sense::click());
        text(ui, at, Align2::CENTER_CENTER, &LUCIDE_X.to_string(), lucide(12.5), color(ui, if resp.hovered() { Role::FormText } else { Role::FormTextMuted }));
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if resp.clicked() { value.clear(); cleared = true; }
    }
    let edit_rect = if value.is_empty() { rect } else { Rect::from_min_max(rect.min, pos2(rect.right() - 28.0, rect.bottom())) };
    let te = egui::TextEdit::singleline(&mut value).id(id).frame(false)
        .margin(egui::Margin { left: 10, right: 0, top: 0, bottom: 3 })
        .vertical_align(egui::Align::Center).font(regular(BODY)).text_color(color(ui, Role::FormText))
        .hint_text(egui::RichText::new(hint).color(color(ui, hint_color)).font(regular(BODY)))
        .return_key(None);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(edit_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let resp = child.add_sized(edit_rect.size(), te);
    let mut changed = cleared;
    if resp.changed() {
        value = value.chars().filter(|c| allow(*c)).collect();
        changed = true;
    }
    let focused = resp.has_focus();
    let was_id = id.with("was-focused");
    let was = ui.ctx().data(|d| d.get_temp::<bool>(was_id).unwrap_or(false));
    let enter = focused && ui.input(|i| i.key_pressed(Key::Enter));
    if resp.lost_focus() || (was && !focused) || enter {
        ui.ctx().data_mut(|d| d.remove::<String>(draft_id));
        if enter { ui.memory_mut(|m| m.surrender_focus(id)); }
    } else if focused {
        ui.ctx().data_mut(|d| d.insert_temp(draft_id, value.clone()));
    }
    ui.ctx().data_mut(|d| d.insert_temp(was_id, focused && !enter));
    Field { text: value, changed, focused }
}

fn setting_field(p: &mut crate::core::model::Project, ui: &mut Ui, rect: Rect, key: &setting::Key, hint: &str, hint_color: Role, allow: fn(char) -> bool) {
    let id = Id::new(("platforms-field", key.name()));
    let saved = key.or(p, "");
    let shown = ui.ctx().data(|d| d.get_temp::<String>(id.with("draft"))).unwrap_or_else(|| saved.clone());
    let error = field_error(p, key, &shown);
    let f = field(ui, rect, id, &saved, hint, hint_color, allow, if error.is_some() { Border::Error } else { Border::Normal });
    if f.changed {
        let value = f.text.trim().to_string();
        if value.is_empty() { key.clear(p); } else if field_error(p, key, &value).is_none() { key.set(p, value); }
    }
    let error = field_error(p, key, &f.text).filter(|_| f.focused || f.text != key.or(p, ""));
    let (message, tone) = match error {
        Some(e) => (e, ERROR_NOTE),
        None => match field_note(p, key).filter(|_| !f.focused) { Some(n) => (n, WARNING), None => return },
    };
    let tone = color(ui, tone);
    let galley = ui.painter().layout_job({
        let mut job = egui::text::LayoutJob::simple_singleline(message, regular(NOTE), tone);
        job.wrap = egui::text::TextWrapping { max_width: rect.width() - 4.0, max_rows: 1, break_anywhere: false, overflow_character: Some('…') };
        job
    });
    ui.painter().galley(pos2(rect.left() + 2.0, rect.bottom() + 14.5 - galley.size().y / 2.0), galley, tone);
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    kit::page(ui, "platforms-scroll", |ui, card_rect, x| content(app, ui, card_rect, x));
    kit::draw_page_toast(ui.ctx());
}

fn content(app: &mut FlowApp, ui: &mut Ui, _card_rect: Rect, x: f32) {
    let origin = ui.cursor().top();
    space(ui, 28.5);
    let r = kit::row(ui, 25.0);
    let t = text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, &t!("build-setting-platforms-platforms"), bold(fullapp_ui::control::TITLE), color(ui, Role::FormText));
    if kit::chip(ui, t.right() + 10.5, r.center().y, fullapp_ui::control::icon::BOOK_OPEN, &t!("build-setting-platforms-docs"), Id::new("platforms-docs")).1 {
        ui.ctx().open_url(egui::OpenUrl::new_tab(DOCS));
    }
    space(ui, 4.0);
    let r = kit::row(ui, 17.0);
    text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, &t!("build-setting-platforms-select-which-platforms-to-include"), regular(fullapp_ui::control::SUBTITLE), color(ui, Role::FormTextMuted));
    kit::goto(ui, origin + 92.0);
    card(ui, x, "Target Platforms", &t!("build-setting-platforms-target-platforms"), true, |ui, top| target(app, ui, x, top));
    space(ui, CARD_GAP);
    card(ui, x, "Advanced Android Settings", &t!("build-setting-platforms-advanced-android-settings"), false, |ui, top| android(app, ui, x, top));
    space(ui, CARD_GAP);
    card(ui, x, "Advanced iOS Settings", &t!("build-setting-platforms-advanced-ios-settings"), false, |ui, top| ios(app, ui, x, top));
    if ps::enabled(&app.project).contains(&"web") {
        space(ui, CARD_GAP);
        card(ui, x, "Advanced Web Settings", &t!("build-setting-platforms-advanced-web-settings"), false, |ui, top| web(app, ui, x, top));
    }
    space(ui, 30.0);
}

fn target(app: &mut FlowApp, ui: &mut Ui, x: f32, top: f32) {
    let x = x + 24.0;
    text(ui, pos2(x, top + 49.5), Align2::LEFT_CENTER, &t!("build-setting-platforms-android-and-ios-are-always-included"), regular(BODY), color(ui, Role::FormTextMuted));
    kit::caps(ui, x, top + 87.5, &t!("build-setting-platforms-mobile"), kit::CapsStyle::PLATFORMS);
    for (i, (key, name)) in [("android", "Android"), ("ios", "iOS")].into_iter().enumerate() {
        switch(ui, x + i as f32 * PLATFORM_COLUMN, top + 124.0, key, name, true, true, None);
    }
    kit::caps(ui, x, top + 180.5, &t!("build-setting-platforms-web-caps"), kit::CapsStyle::PLATFORMS);
    let p = app.project.scope();
    let web = ps::enabled(p).contains(&"web");
    if let Some(v) = switch(ui, x, top + 217.0, "web", &t!("build-setting-platforms-web-enables-deep-linking"), web, false, None).1 { setting::platform::WEB.set(p, v); }
    kit::caps(ui, x, top + 273.5, &t!("build-setting-platforms-desktop"), kit::CapsStyle::PLATFORMS);
    for (i, (flag, key, name, warning)) in [(setting::platform::MACOS, "macos", t!("build-setting-platforms-macos-alpha"), TIP_MACOS), (setting::platform::WINDOWS, "windows", t!("build-setting-platforms-windows-alpha"), TIP_WINDOWS), (setting::platform::LINUX, "linux", t!("build-setting-platforms-linux"), TIP_LINUX)].into_iter().enumerate() {
        let value = flag.on(p);
        let (l, clicked) = switch(ui, x + i as f32 * PLATFORM_COLUMN, top + 310.0, key, &name, value, false, None);
        if let Some(v) = clicked { flag.set(p, v); }
        let at = pos2(l.right() + 11.5, top + 310.5);
        let hovered = ui.rect_contains_pointer(Rect::from_center_size(at, vec2(13.0, 12.0)));
        let t = text(ui, at, Align2::CENTER_CENTER, &LUCIDE_TRIANGLE_ALERT.to_string(), lucide(13.0), if hovered { color(ui, Role::Attention).gamma_multiply(0.5) } else { color(ui, Role::Attention) });
        tip(ui, Id::new(("platforms-warning", key)), t, &tip_text(warning), true);
    }
    kit::goto(ui, top + 350.0);
}

fn android(app: &mut FlowApp, ui: &mut Ui, x: f32, top: f32) {
    let x = x + 24.0;
    let p = app.project.scope();
    for (i, (key, name, hint, tooltip, allow)) in [
        (setting::android::KOTLIN, t!("build-setting-platforms-kotlin-version"), ps::KOTLIN_DEFAULT, TIP_KOTLIN, kit::any as fn(char) -> bool),
        (setting::android::MIN_SDK.key().clone(), t!("build-setting-platforms-minimum-sdk-version"), "24", TIP_MIN_SDK, kit::digits),
        (setting::android::COMPILE_SDK.key().clone(), t!("build-setting-platforms-compile-sdk-version"), "36", TIP_COMPILE_SDK, kit::digits),
        (setting::android::TARGET_SDK.key().clone(), t!("build-setting-platforms-target-sdk-version"), "36", TIP_TARGET_SDK, kit::digits),
    ].into_iter().enumerate() {
        let left = x + i as f32 * (SDK_FIELD + SDK_GAP);
        label(ui, left, top + 65.0, &name, Some(tooltip));
        setting_field(p, ui, Rect::from_min_size(pos2(left, top + 79.0), vec2(SDK_FIELD, FIELD)), &key, hint, HINT, allow);
    }
    setting_switch(p, ui, x, top + 151.5, &setting::android::BROAD_MEDIA, &t!("build-setting-platforms-request-broad-access-to-media"), Some(TIP_BROAD_MEDIA));
    setting_switch(p, ui, x, top + 191.5, &setting::android::EDGE_TO_EDGE, &t!("build-setting-platforms-use-edge-to-edge"), Some(TIP_EDGE));
    kit::goto(ui, top + 231.0);
}

fn ios(app: &mut FlowApp, ui: &mut Ui, x: f32, top: f32) {
    let x = x + 24.0;
    let p = app.project.scope();
    label(ui, x, top + 65.0, &t!("build-setting-platforms-minimum-ios-version"), Some(TIP_IOS_MIN));
    setting_field(p, ui, Rect::from_min_size(pos2(x, top + 79.0), vec2(SDK_FIELD, FIELD)), &setting::ios::DEPLOYMENT_TARGET, "15.0.0", HINT, kit::any);
    let disabled = !setting::ios::IPAD.on(p);
    if let Some(v) = switch(ui, x, top + 151.5, setting::ios::IPAD.name(), &t!("build-setting-platforms-disable-ipad-support"), disabled, false, Some(TIP_IPAD)).1 {
        setting::ios::IPAD.set(p, !v);
    }
    setting_switch(p, ui, x, top + 191.5, &setting::ios::DISABLE_SPM, &t!("build-setting-platforms-disable-swift-package-manager"), Some(TIP_SPM));
    kit::goto(ui, top + 231.0);
}

fn web(app: &mut FlowApp, ui: &mut Ui, x: f32, top: f32) {
    let x = x + 24.0;
    let p = app.project.scope();
    label(ui, x, top + 65.0, &t!("build-setting-platforms-url-strategy"), Some(TIP_URL_STRATEGY));
    label(ui, x, top + 135.5, &t!("build-setting-platforms-cors-proxy-for-images"), Some(TIP_CORS));
    let mut y = top + 182.0;
    let proxy = setting::web::CORS_PROXY.get(p);
    match proxy.as_str() {
        "Custom Proxy URL" => {
            label(ui, x, y + 24.5, &t!("build-setting-platforms-custom-proxy-url"), None);
            setting_field(p, ui, Rect::from_min_size(pos2(x, y + 39.0), vec2(WEB_FIELD, FIELD)), &setting::web::CORS_PROXY_URL, "", Role::FormTextMuted, kit::any);
            y += 71.0;
        }
        "Deploy with Firebase" => {
            let cy = y + 28.0;
            let red = color(ui, PILL_RED);
            let galley = ui.painter().layout_no_wrap(t!("build-setting-platforms-not-deployed"), regular(NOTE), red);
            let pill = Rect::from_min_size(pos2(x, cy - 9.0), vec2(21.0 + galley.size().x + 10.5, 18.0));
            let painter = ui.painter();
            painter.rect(pill, 9, red.gamma_multiply(0.08), Stroke::new(1.0, red.gamma_multiply(0.32)), StrokeKind::Inside);
            painter.circle_filled(pos2(pill.left() + 11.5, cy), 2.5, red);
            painter.galley(pos2(pill.left() + 21.0, cy - galley.size().y / 2.0), galley, red);
            let deploy = Rect::from_min_size(pos2(pill.right() + 12.0, cy - 16.0), vec2(96.0, 32.0));
            if kit::button_styled(ui, deploy, LUCIDE_ROCKET, &t!("build-setting-platforms-deploy"), Id::new("platforms-deploy-cors-proxy"), true, true) {
                kit::show_page_toast(ui.ctx(), &t!("build-setting-platforms-deploy-the-cors-proxy-toast"));
            }
            y += 44.0;
        }
        _ => {}
    }
    let mut cy = y + 40.5;
    setting_switch(p, ui, x, cy, &setting::web::EMOJI, &t!("build-setting-platforms-import-emoji-library"), Some(TIP_EMOJI));
    cy += 40.0;
    setting_switch(p, ui, x, cy, &setting::web::BUNDLE_CANVASKIT, &t!("build-setting-platforms-bundle-canvaskit-for-offline-use"), Some(TIP_CANVASKIT));
    if setting::web::BUNDLE_CANVASKIT.on(p) {
        label(ui, x, cy + 33.0, &t!("build-setting-platforms-canvaskit-base-url"), None);
        setting_field(p, ui, Rect::from_min_size(pos2(x, cy + 47.0), vec2(WEB_FIELD, FIELD)), &setting::web::CANVASKIT_BASE_URL, ps::CANVASKIT_BASE_URL, Role::FormTextMuted, kit::any);
        cy += 107.0;
    } else {
        cy += 40.0;
    }
    setting_switch(p, ui, x, cy, &setting::web::WASM, &t!("build-setting-platforms-use-wasm-beta"), Some(TIP_WASM));
    kit::goto(ui, cy + 39.5);
    let strategy = URL_STRATEGIES.iter().position(|s| ps::url_strategy_label(p) == *s).unwrap_or(0);
    let strategies: Vec<String> = URL_STRATEGIES.iter().map(|s| option_text(s)).collect();
    let strategies: Vec<&str> = strategies.iter().map(String::as_str).collect();
    if let Some(i) = kit::select(ui, Rect::from_min_size(pos2(x, top + 79.0), vec2(WEB_FIELD, FIELD)), Id::new(setting::web::URL_STRATEGY.name()), strategy, &strategies) {
        setting::web::URL_STRATEGY.set(p, ["path", "hash", "none"][i]);
    }
    let current = CORS_PROXIES.iter().position(|s| *s == proxy).unwrap_or(0);
    let proxies: Vec<String> = CORS_PROXIES.iter().map(|s| option_text(s)).collect();
    let proxies: Vec<&str> = proxies.iter().map(String::as_str).collect();
    if let Some(i) = kit::select(ui, Rect::from_min_size(pos2(x, top + 150.0), vec2(WEB_FIELD, FIELD)), Id::new(setting::web::CORS_PROXY.name()), current, &proxies) {
        setting::web::CORS_PROXY.set(p, CORS_PROXIES[i]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::Project;

    fn reread(p: &Project) -> Project { crate::core::model::project_from_json(&serde_json::to_string(p).unwrap()).unwrap() }

    #[test]
    fn platforms_settings_survive_the_project_file() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        assert_eq!(ps::enabled(&p), vec!["android", "ios", "web"]);
        setting::platform::WEB.set(&mut p, true);
        setting::platform::MACOS.set(&mut p, true);
        setting::platform::WINDOWS.set(&mut p, true);
        setting::platform::LINUX.set(&mut p, true);
        setting::android::KOTLIN.set(&mut p, "2.1.0");
        setting::android::MIN_SDK.set(&mut p, "26");
        setting::android::COMPILE_SDK.set(&mut p, "35");
        setting::android::TARGET_SDK.set(&mut p, "35");
        setting::android::BROAD_MEDIA.set(&mut p, true);
        setting::android::EDGE_TO_EDGE.set(&mut p, true);
        setting::ios::DEPLOYMENT_TARGET.set(&mut p, "16.0.0");
        setting::ios::IPAD.set(&mut p, false);
        setting::ios::DISABLE_SPM.set(&mut p, true);
        setting::web::URL_STRATEGY.set(&mut p, "none");
        setting::web::CORS_PROXY.set(&mut p, "Custom Proxy URL");
        setting::web::CORS_PROXY_URL.set(&mut p, "https://proxy.example.com/?url=");
        setting::web::EMOJI.set(&mut p, false);
        setting::web::BUNDLE_CANVASKIT.set(&mut p, true);
        setting::web::CANVASKIT_BASE_URL.set(&mut p, "/static/canvaskit/");
        setting::web::WASM.set(&mut p, true);
        let back = reread(&p);
        assert_eq!(back.settings, p.settings);
        assert_eq!(ps::enabled(&back), vec!["android", "ios", "web", "macos", "windows", "linux"]);
        assert_eq!(ps::kotlin(&back), "2.1.0");
        assert_eq!((ps::minimum_android(&back), ps::compile_sdk(&back), ps::target_sdk(&back)), (26, 35, 35));
        assert_eq!(ps::minimum_ios(&back), "16.0");
        assert!(ps::edge_to_edge(&back));
        assert_eq!(ps::url_strategy_label(&back), "Don't update URL");
        assert_eq!(ps::cors_proxy_url(&back).as_deref(), Some("https://proxy.example.com/?url="));
        assert_eq!(ps::canvaskit_base_url(&back).as_deref(), Some("/static/canvaskit/"));
        assert_eq!(ps::web_build_args(&back), vec!["--wasm"]);
    }

    #[test]
    fn invalid_values_are_explained_and_not_kept() {
        let mut p = Project::blank("t");
        assert_eq!(field_error(&p, &setting::android::KOTLIN, "abc").as_deref(), Some("Use a version like 2.2.20."));
        assert_eq!(field_error(&p, &setting::android::KOTLIN, "2.1"), field_error(&p, &setting::android::KOTLIN, "abc"));
        assert_eq!(field_error(&p, &setting::android::KOTLIN, "2.1.0"), None);
        assert_eq!(field_error(&p, &setting::android::KOTLIN, ""), None);
        for bad in ["abc", "-1", "16", "16.0"] { assert_eq!(field_error(&p, &setting::ios::DEPLOYMENT_TARGET, bad).as_deref(), Some("Use a version like 15.0.0."), "{bad}"); }
        assert_eq!(field_error(&p, &setting::ios::DEPLOYMENT_TARGET, "16.0.0"), None);
        assert_eq!(field_error(&p, setting::android::COMPILE_SDK.key(), "20").as_deref(), Some("At least the Minimum SDK (24)."));
        assert_eq!(field_error(&p, setting::android::TARGET_SDK.key(), "20").as_deref(), Some("At least the Minimum SDK (24)."));
        assert_eq!(field_error(&p, setting::android::TARGET_SDK.key(), "37").as_deref(), Some("At most the Compile SDK (36)."));
        assert_eq!(field_error(&p, setting::android::MIN_SDK.key(), "40").as_deref(), Some("At most the Compile SDK (36)."));
        assert_eq!(field_error(&p, setting::android::MIN_SDK.key(), "99999999999999999999").as_deref(), Some("Enter an API level, like 24."));
        assert_eq!(field_error(&p, setting::android::MIN_SDK.key(), "21"), None);
        setting::android::MIN_SDK.set(&mut p, "30");
        assert_eq!(field_error(&p, setting::android::COMPILE_SDK.key(), "29").as_deref(), Some("At least the Minimum SDK (30)."));
        setting::android::COMPILE_SDK.set(&mut p, "34");
        assert_eq!(field_error(&p, setting::android::TARGET_SDK.key(), "35").as_deref(), Some("At most the Compile SDK (34)."));
        assert_eq!(field_error(&p, &setting::web::CORS_PROXY_URL, "pas une url").as_deref(), Some("Enter a URL starting with https://"));
        assert_eq!(field_error(&p, &setting::web::CORS_PROXY_URL, "https://corsproxy.io/?url="), None);
        assert_eq!(field_error(&p, &setting::web::CANVASKIT_BASE_URL, "pas une url").as_deref(), Some("Enter a URL or a path ending with /"));
        for ok in ["/canvaskit/", "canvaskit/", "https://cdn.example.com/canvaskit/"] { assert_eq!(field_error(&p, &setting::web::CANVASKIT_BASE_URL, ok), None, "{ok}"); }
    }

    #[test]
    fn values_the_export_replaces_are_said() {
        let mut p = Project::blank("t");
        setting::android::MIN_SDK.set(&mut p, "21");
        assert_eq!(field_note(&p, setting::android::MIN_SDK.key()).as_deref(), Some("Export uses 24 (Flutter's minimum)."));
        setting::android::KOTLIN.set(&mut p, "1.9.0");
        assert_eq!(field_note(&p, &setting::android::KOTLIN).as_deref(), Some("Export uses 2.2.20 (Flutter's minimum)."));
        setting::android::KOTLIN.set(&mut p, "2.1.0");
        assert_eq!(field_note(&p, &setting::android::KOTLIN), None);
        setting::ios::DEPLOYMENT_TARGET.set(&mut p, "12.0.0");
        assert_eq!(field_note(&p, &setting::ios::DEPLOYMENT_TARGET).as_deref(), Some("Export uses 15.0 (lowest supported)."));
        setting::ios::DEPLOYMENT_TARGET.set(&mut p, "16.0.0");
        assert_eq!(field_note(&p, &setting::ios::DEPLOYMENT_TARGET), None);
    }

    #[test]
    fn an_undeployed_firebase_proxy_is_an_issue() {
        let mut p = Project::blank("t");
        setting::web::CORS_PROXY.set(&mut p, "Deploy with Firebase");
        assert_eq!(issues(&p).len(), 1);
        assert!(crate::studio::FlowApp::project_issues(&p).iter().any(|(s, m, _)| *s == 2 && m.starts_with("CanvasKit CORS Proxy")));
        setting::platform::WEB.set(&mut p, false);
        assert!(issues(&p).is_empty());
    }

    fn file(p: &Project, path: &str) -> Option<String> {
        crate::export::codegen::all_files(p).into_iter().find(|f| f.path == path).map(|f| f.text)
    }

    #[test]
    fn target_platforms_choose_the_exported_folders() {
        let mut p = crate::core::model::project_from_template("Blank", "Shop");
        setting::platform::WEB.set(&mut p, false);
        let folders = |p: &Project| { let mut f: Vec<String> = crate::export::platform_scaffold::files(p).into_iter().map(|(path, _)| path.split('/').next().unwrap().to_string()).collect(); f.sort(); f.dedup(); f };
        assert_eq!(folders(&p), vec!["android", "ios"]);
        assert!(file(&p, "web/index.html").is_none() && file(&p, "web/flutter_bootstrap.js").is_none());
        for key in [setting::platform::WEB, setting::platform::MACOS, setting::platform::WINDOWS, setting::platform::LINUX] { key.set(&mut p, true); }
        assert_eq!(folders(&p), vec!["android", "ios", "linux", "macos", "web", "windows"]);
        assert!(file(&p, "web/index.html").is_some() && file(&p, "web/flutter_bootstrap.js").is_some());
    }

    #[test]
    fn url_strategy_is_written_in_main_dart() {
        let mut p = crate::core::model::project_from_template("Blank", "Shop");
        setting::platform::WEB.set(&mut p, false);
        let main = |p: &Project| file(p, "lib/main.dart").unwrap();
        assert!(!main(&p).contains("UrlStrategy") && !file(&p, "pubspec.yaml").unwrap().contains("flutter_web_plugins"));
        setting::platform::WEB.set(&mut p, true);
        let m = main(&p);
        assert!(m.contains("import 'package:flutter_web_plugins/url_strategy.dart';"), "{m}");
        assert!(m.contains("  WidgetsFlutterBinding.ensureInitialized();\n  usePathUrlStrategy();\n"), "{m}");
        assert!(file(&p, "pubspec.yaml").unwrap().contains("  flutter_web_plugins:\n    sdk: flutter\n"));
        setting::web::URL_STRATEGY.set(&mut p, "hash");
        assert!(!main(&p).contains("UrlStrategy") && !file(&p, "pubspec.yaml").unwrap().contains("flutter_web_plugins"));
        setting::web::URL_STRATEGY.set(&mut p, "none");
        assert!(main(&p).contains("  WidgetsFlutterBinding.ensureInitialized();\n  setUrlStrategy(null);\n"));
    }

    #[test]
    fn edge_to_edge_is_main_dart_or_the_styles_opt_out() {
        let mut p = crate::core::model::project_from_template("Blank", "Shop");
        assert!(!file(&p, "lib/main.dart").unwrap().contains("SystemChrome"));
        let styles = "<resources>\n    <style name=\"LaunchTheme\" parent=\"@android:style/Theme.Light.NoTitleBar\">\n        <item name=\"android:windowBackground\">@drawable/launch_background</item>\n    </style>\n    <style name=\"NormalTheme\" parent=\"@android:style/Theme.Light.NoTitleBar\">\n    </style>\n</resources>\n";
        let out = ps::edge_to_edge_styles(styles, true);
        assert_eq!(out.matches("<item name=\"android:windowOptOutEdgeToEdgeEnforcement\">true</item>\n    </style>").count(), 2, "{out}");
        assert_eq!(ps::edge_to_edge_styles(&out, true), out);
        assert_eq!(ps::edge_to_edge_styles(&out, false), styles);
        let dir = crate::repo::root().join("target/test-scratch/platforms-edge");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("android/app/src/main/res/values")).unwrap();
        std::fs::write(dir.join("android/app/src/main/res/values/styles.xml"), styles).unwrap();
        ps::patch(&p, &dir).unwrap();
        assert!(std::fs::read_to_string(dir.join("android/app/src/main/res/values/styles.xml")).unwrap().contains("windowOptOutEdgeToEdgeEnforcement"));
        setting::android::EDGE_TO_EDGE.set(&mut p, true);
        ps::patch(&p, &dir).unwrap();
        assert!(!std::fs::read_to_string(dir.join("android/app/src/main/res/values/styles.xml")).unwrap().contains("windowOptOutEdgeToEdgeEnforcement"));
        let m = file(&p, "lib/main.dart").unwrap();
        assert!(m.contains("import 'package:flutter/services.dart';") && m.contains("  SystemChrome.setEnabledSystemUIMode(SystemUiMode.edgeToEdge);\n"), "{m}");
        setting::android::EDGE_TO_EDGE.set(&mut p, false);
        setting::android::COMPILE_SDK.set(&mut p, "34");
        setting::android::TARGET_SDK.set(&mut p, "34");
        ps::patch(&p, &dir).unwrap();
        assert!(!std::fs::read_to_string(dir.join("android/app/src/main/res/values/styles.xml")).unwrap().contains("windowOptOutEdgeToEdgeEnforcement"));
    }

    #[test]
    fn android_levels_and_kotlin_reach_gradle() {
        let mut p = crate::core::model::project_from_template("Blank", "Shop");
        let dir = crate::repo::root().join("target/test-scratch/platforms-gradle");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("android/app")).unwrap();
        let gradle = "android {\n    compileSdk = flutter.compileSdkVersion\n    defaultConfig {\n        minSdk = flutter.minSdkVersion\n        targetSdk = flutter.targetSdkVersion\n    }\n}\n";
        let settings = "plugins {\n    id(\"org.jetbrains.kotlin.android\") version \"2.2.20\" apply false\n}\n";
        let write = |dir: &std::path::Path| {
            std::fs::write(dir.join("android/app/build.gradle.kts"), gradle).unwrap();
            std::fs::write(dir.join("android/settings.gradle.kts"), settings).unwrap();
            let _ = std::fs::remove_file(dir.join(".fullapp/generated.json"));
        };
        let read = |dir: &std::path::Path| (std::fs::read_to_string(dir.join("android/app/build.gradle.kts")).unwrap(), std::fs::read_to_string(dir.join("android/settings.gradle.kts")).unwrap());
        write(&dir);
        ps::patch(&p, &dir).unwrap();
        let (g, k) = read(&dir);
        assert!(g.contains("compileSdk = flutter.compileSdkVersion") && g.contains("minSdk = 24") && g.contains("targetSdk = flutter.targetSdkVersion"), "{g}");
        assert!(k.contains("version \"2.2.20\""));
        setting::android::MIN_SDK.set(&mut p, "26");
        setting::android::COMPILE_SDK.set(&mut p, "35");
        setting::android::KOTLIN.set(&mut p, "2.1.0");
        write(&dir);
        ps::patch(&p, &dir).unwrap();
        let (g, k) = read(&dir);
        assert!(g.contains("compileSdk = 35") && g.contains("minSdk = 26") && g.contains("targetSdk = 35"), "{g}");
        assert!(k.contains("version \"2.1.0\""), "{k}");
        setting::android::COMPILE_SDK.set(&mut p, "20");
        setting::android::TARGET_SDK.set(&mut p, "20");
        write(&dir);
        ps::patch(&p, &dir).unwrap();
        let (g, _) = read(&dir);
        assert!(g.contains("compileSdk = flutter.compileSdkVersion") && g.contains("targetSdk = flutter.targetSdkVersion"), "{g}");
    }

    #[test]
    fn ios_settings_reach_the_xcode_project_and_pubspec() {
        let mut p = crate::core::model::project_from_template("Blank", "Shop");
        let dir = crate::repo::root().join("target/test-scratch/platforms-ios");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("ios/Runner.xcodeproj")).unwrap();
        let write = |dir: &std::path::Path| {
            std::fs::write(dir.join("ios/Podfile"), "# platform :ios, '13.0'\n").unwrap();
            std::fs::write(dir.join("ios/Runner.xcodeproj/project.pbxproj"), "\tIPHONEOS_DEPLOYMENT_TARGET = 13.0;\n\tTARGETED_DEVICE_FAMILY = \"1,2\";\n").unwrap();
            let _ = std::fs::remove_file(dir.join(".fullapp/generated.json"));
        };
        write(&dir);
        ps::patch(&p, &dir).unwrap();
        assert!(std::fs::read_to_string(dir.join("ios/Podfile")).unwrap().contains("platform :ios, '15.0'"));
        assert!(std::fs::read_to_string(dir.join("ios/Runner.xcodeproj/project.pbxproj")).unwrap().contains("TARGETED_DEVICE_FAMILY = \"1,2\";"));
        assert!(file(&p, "pubspec.yaml").unwrap().contains("enable-swift-package-manager: true"));
        setting::ios::DEPLOYMENT_TARGET.set(&mut p, "16.0.0");
        setting::ios::IPAD.set(&mut p, false);
        setting::ios::DISABLE_SPM.set(&mut p, true);
        write(&dir);
        ps::patch(&p, &dir).unwrap();
        assert!(std::fs::read_to_string(dir.join("ios/Podfile")).unwrap().contains("platform :ios, '16.0'"));
        let pbx = std::fs::read_to_string(dir.join("ios/Runner.xcodeproj/project.pbxproj")).unwrap();
        assert!(pbx.contains("IPHONEOS_DEPLOYMENT_TARGET = 16.0;") && pbx.contains("TARGETED_DEVICE_FAMILY = 1;"), "{pbx}");
        assert!(file(&p, "pubspec.yaml").unwrap().contains("enable-swift-package-manager: false"));
    }

    #[test]
    fn web_switches_reach_flutter_bootstrap_and_the_build() {
        let mut p = crate::core::model::project_from_template("Blank", "Shop");
        setting::platform::WEB.set(&mut p, true);
        let boot = |p: &Project| file(p, "web/flutter_bootstrap.js").unwrap();
        let b = boot(&p);
        assert!(b.starts_with("{{flutter_js}}\n{{flutter_build_config}}\n") && b.contains("initializeEngine({useColorEmoji: true,})"), "{b}");
        setting::web::EMOJI.set(&mut p, false);
        assert!(boot(&p).contains("initializeEngine({})"));
        setting::web::BUNDLE_CANVASKIT.set(&mut p, true);
        assert!(boot(&p).contains("initializeEngine({canvasKitBaseUrl: \"/canvaskit/\",})"));
        setting::web::CANVASKIT_BASE_URL.set(&mut p, "https://cdn.example.com/ck/");
        assert!(boot(&p).contains("canvasKitBaseUrl: \"https://cdn.example.com/ck/\""));
        assert!(ps::web_build_args(&p).is_empty());
        setting::web::WASM.set(&mut p, true);
        assert_eq!(ps::web_build_args(&p), vec!["--wasm"]);
        assert!(file(&p, "web/index.html").unwrap().contains("flutter_bootstrap.js"));
    }

    #[test]
    fn the_cors_proxy_wraps_network_images() {
        let mut p = crate::core::model::project_from_template("Blank", "Shop");
        setting::platform::WEB.set(&mut p, true);
        p.pages[0].root.children.push(crate::core::model::Node::new(crate::core::model::Kind::Image).with(|w| *w.image_path_mut() = "https://example.com/a.png".into()));
        let page_file = |p: &Project| crate::export::codegen::all_files(p).into_iter().find(|f| f.path.ends_with("home_page.dart")).map(|f| f.text).unwrap();
        assert!(page_file(&p).contains("Image.network('https://example.com/a.png'"));
        setting::web::CORS_PROXY.set(&mut p, "Custom Proxy URL");
        setting::web::CORS_PROXY_URL.set(&mut p, "pas une url");
        assert!(ps::web_image_proxy_file(&p).is_none() && page_file(&p).contains("Image.network('https://example.com/a.png'"));
        setting::web::CORS_PROXY_URL.set(&mut p, "https://proxy.example.com/?url=");
        assert!(page_file(&p).contains("Image.network(webImageUrl('https://example.com/a.png')"), "{}", page_file(&p));
        let names = crate::export::codegen::Names::STANDARD;
        let proxy = file(&p, &format!("lib/{}", names.support("web_image_proxy.dart"))).unwrap();
        assert!(proxy.contains("const String corsProxyUrl = 'https://proxy.example.com/?url=';") && proxy.contains("kIsWeb"), "{proxy}");
        assert!(file(&p, &format!("lib/{}", names.support(names.util_file))).unwrap().starts_with("export 'web_image_proxy.dart';\n"));
        setting::web::CORS_PROXY.set(&mut p, "Deploy with Firebase");
        assert!(page_file(&p).contains("Image.network('https://example.com/a.png'"));
    }

    #[test]
    fn broad_media_access_declares_the_media_permission() {
        let mut p = crate::core::model::project_from_template("Blank", "Shop");
        setting::perm::on("Photo Library").set(&mut p, true);
        let android = |p: &Project| crate::setting::project_setup::permission::model::permissions(p).into_iter().filter_map(|x| x.android).collect::<Vec<_>>();
        assert!(!android(&p).iter().any(|a| a.contains("READ_MEDIA_IMAGES")));
        setting::android::BROAD_MEDIA.set(&mut p, true);
        assert!(android(&p).iter().any(|a| a == "android.permission.READ_MEDIA_IMAGES"), "{:?}", android(&p));
    }
}
