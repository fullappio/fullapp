//! PROJECT SETUP › Platforms as FlutterFlow Studio 7.2.44 draws it, measured on its captures
//! (evidence/settings-parite-20261121/flutterflow/02-project-setup/04-platforms, 1600×1000): the four folding cards
//! (Target Platforms, Advanced Android / iOS / Web Settings), every row's place from its card's top, the locked
//! Android and iOS switches, the desktop platforms' alpha warnings, the fields' validation, the lists and the
//! tooltips as the original breaks their lines.
//!
//! The settings are the project's (`project.settings`, keys kept from the earlier page: `platform.*`, `android.*`,
//! `ios.*`, `web.*`); their effect on the exported app is in `platform_settings` (platform folders, Gradle, Podfile,
//! Xcode project, styles.xml, main.dart's URL strategy, web/flutter_bootstrap.js, the CORS proxy of network images).
//! Where the original keeps an invalid value without a word (a version that isn't one, a Compile SDK under the
//! Minimum SDK, a proxy URL that isn't a URL), FullApp says why under the field and doesn't keep it.
use crate::app::FlowApp;
use crate::setup_kit::flow::{
    self as kit, body, bold, lucide, semibold, space, text, Border, BODY, CARD_BORDER, ERROR, FIELD, FOCUS,
    MUTED, NOTE, ORANGE, PANEL, SWITCH_OFF, SWITCH_ON, TEXT, TIP, TIP_BORDER, WIDE,
};
use crate::platform_settings as ps;
use crate::project_setting as setting;
use egui::{pos2, vec2, Align2, Color32, Id, Key, Rect, Sense, Stroke, StrokeKind, Ui};

pub const DOCS: &str = "https://docs.flutterflow.io/settings-and-integrations/project-setup/platforms";

/// A field's hint in the Android and iOS cards (sampled #4F5254 on the captures), darker than a label.
const HINT: Color32 = Color32::from_rgb(0x50, 0x52, 0x55);
/// The « Not deployed » pill's red (its text and dot), and the warning of a value the export replaces.
const PILL_RED: Color32 = Color32::from_rgb(0xD6, 0x61, 0x53);
const WARNING: Color32 = Color32::from_rgb(crate::status_rules::WARNING_COLOR[0], crate::status_rules::WARNING_COLOR[1], crate::status_rules::WARNING_COLOR[2]);
const ERROR_NOTE: Color32 = crate::setup_kit::flow::ERROR_TEXT;

const LUCIDE_X: char = '\u{e1b2}';
const LUCIDE_TRIANGLE_ALERT: char = '\u{e193}';
const LUCIDE_ROCKET: char = '\u{e286}';

/// A card's title row: the bold title 24 inside the card, its centre 25.5 under the card's top; a folded card is 52
/// high; the cards are 16 apart.
const TITLE_CY: f32 = 27.0;
const FOLDED: f32 = 52.0;
const CARD_GAP: f32 = 16.0;
/// A column of the Target Platforms card (433, 769, 1105) and of the Android fields (236 wide, 16 apart).
const PLATFORM_COLUMN: f32 = 336.0;
const SDK_FIELD: f32 = 236.0;
const SDK_GAP: f32 = 16.0;
/// The Web card's drop-downs and fields.
const WEB_FIELD: f32 = 330.0;

pub const URL_STRATEGIES: &[&str] = &["Path (default)", "Hash", "Don't update URL"];
pub const CORS_PROXIES: &[&str] = &["None", "Deploy with Firebase", "Custom Proxy URL"];

// The tooltips, their lines as the original breaks them (its tooltip wraps at 279, the newer ones wider, and a URL
// never breaks where egui would).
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

// ------------------------------------------------------------------------------------------------ validation

/// Why a field's text can't be kept (shown red under it while it is typed; the field goes back to the saved value
/// when left), or None.
pub fn field_error(p: &crate::model::Project, key: &setting::Key, value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() { return None; }
    let name = key.name();
    let is_min = name == setting::android::MIN_SDK.name();
    let is_compile = name == setting::android::COMPILE_SDK.name();
    let is_target = name == setting::android::TARGET_SDK.name();
    if name == setting::android::KOTLIN.name() {
        (ps::version3(value).is_none()).then(|| "Use a version like 2.2.20.".to_string())
    } else if name == setting::ios::DEPLOYMENT_TARGET.name() {
        (ps::version3(value).is_none()).then(|| "Use a version like 15.0.0.".to_string())
    } else if is_min || is_compile || is_target {
        let Some(n) = ps::api_level(value) else { return Some("Enter an API level, like 24.".into()) };
        let min = if is_min { n.max(ps::ANDROID_MIN_SDK) } else { ps::minimum_android(p) };
        let compile = if is_compile { n } else { ps::compile_sdk(p) };
        let target = if is_target { n } else { ps::target_sdk(p) };
        if is_min && min > compile {
            Some(format!("At most the Compile SDK ({compile})."))
        } else if is_min && min > target {
            Some(format!("At most the Target SDK ({target})."))
        } else if is_compile && n < min {
            Some(format!("At least the Minimum SDK ({min})."))
        } else if is_compile && n < target {
            Some(format!("At least the Target SDK ({target})."))
        } else if is_target && n < min {
            Some(format!("At least the Minimum SDK ({min})."))
        } else if is_target && n > compile {
            Some(format!("At most the Compile SDK ({compile})."))
        } else {
            None
        }
    } else if name == setting::web::CORS_PROXY_URL.name() {
        (!ps::proxy_url_valid(value)).then(|| "Enter a URL starting with https://".to_string())
    } else if name == setting::web::CANVASKIT_BASE_URL.name() {
        (!ps::canvaskit_url_valid(value)).then(|| "Enter a URL or a path ending with /".to_string())
    } else {
        None
    }
}

/// What the export does instead of a saved value it can't use as is (said under the field, in the warning colour).
pub fn field_note(p: &crate::model::Project, key: &setting::Key) -> Option<String> {
    let saved = key.or(p, "");
    let saved = saved.trim();
    if saved.is_empty() || field_error(p, key, saved).is_some() { return None; }
    let name = key.name();
    if name == setting::android::KOTLIN.name() {
        (ps::kotlin(p) != saved).then(|| format!("Export uses {} (Flutter's minimum).", ps::kotlin(p)))
    } else if name == setting::android::MIN_SDK.name() {
        (ps::minimum_android(p).to_string() != saved).then(|| format!("Export uses {} (Flutter's minimum).", ps::minimum_android(p)))
    } else if name == setting::ios::DEPLOYMENT_TARGET.name() {
        ps::version3(saved).filter(|v| v[0] < ps::IOS_MIN_MAJOR).map(|_| format!("Export uses {} (lowest supported).", ps::minimum_ios(p)))
    } else {
        None
    }
}

/// The problems this page's settings give the project (FlowApp::project_issues): the CORS proxy chosen to be
/// deployed with Firebase, which FullApp doesn't deploy (the original's « CanvasKit CORS Proxy » error).
pub fn issues(p: &crate::model::Project) -> Vec<(u8, String)> {
    let mut v = vec![];
    if ps::enabled(p).contains(&"web") && setting::web::CORS_PROXY.str(p) == "Deploy with Firebase" {
        v.push((2, "CanvasKit CORS Proxy: Firebase functions not deployed for CORS proxy url.".to_string()));
    }
    v
}

// ------------------------------------------------------------------------------------------------ the pieces

/// Brings the cursor down to `y` (the page's rows are placed from their card's top).
fn goto(ui: &mut Ui, y: f32) {
    let c = ui.cursor().top();
    if y > c { ui.add_space(y - c); }
}

/// The original's tooltip (setup_kit::flow::tip) with its lines as given (no wrapping): above the target, centred on it,
/// or under it (`below`, a Flutter Tooltip's default: the desktop platforms' warnings).
fn tip(ui: &Ui, id: Id, target: Rect, tip_text: &str, below: bool) {
    let hovered = ui.rect_contains_pointer(target) && ui.ctx().dragged_id().is_none();
    let since_id = id.with("tip-since");
    let now = ui.input(|i| i.time);
    if !hovered { ui.ctx().data_mut(|d| d.remove::<f64>(since_id)); return; }
    let since = ui.ctx().data_mut(|d| *d.get_temp_mut_or_insert_with(since_id, || now));
    if now - since < 0.5 { ui.ctx().request_repaint(); return; }
    let mut job = egui::text::LayoutJob::simple(tip_text.to_string(), body(TIP), TEXT, f32::INFINITY);
    for s in &mut job.sections { s.format.line_height = Some(16.0); }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let size = vec2(galley.size().x + 14.0, galley.size().y + 10.0);
    let screen = ui.ctx().content_rect();
    let x = (target.center().x - size.x / 2.0).clamp(screen.left() + 4.0, screen.right() - size.x - 4.0);
    let mut y = if below { target.bottom() + 5.5 } else { target.top() - 7.0 - size.y };
    if !below && y < screen.top() + 4.0 { y = target.bottom() + 7.0; }
    let rect = Rect::from_min_size(pos2(x.round(), y.round()), size);
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, id.with("tip")));
    painter.add(egui::epaint::Shadow { offset: [0, 2], blur: 8, spread: 0, color: Color32::from_black_alpha(90) }.as_shape(rect, 4));
    painter.rect(rect, 4, PANEL, Stroke::new(1.0, TIP_BORDER), StrokeKind::Inside);
    painter.galley(rect.min + vec2(7.0, 5.0), galley, TEXT);
}

/// A muted label centred on `cy`, with its tooltip; its rect.
fn label(ui: &Ui, x: f32, cy: f32, s: &str, tooltip: Option<&str>) -> Rect {
    let r = text(ui, pos2(x, cy), Align2::LEFT_CENTER, s, body(BODY), MUTED);
    if let Some(t) = tooltip { tip(ui, Id::new(("platforms-tip", s)), r, t, false); }
    r
}

/// The small capitals over a group of platforms (« MOBILE »): semibold 11, spaced, muted.
fn caps(ui: &Ui, x: f32, cy: f32, s: &str) {
    let mut job = egui::text::LayoutJob::default();
    job.append(s, 0.0, egui::TextFormat { font_id: semibold(11.5), color: MUTED, extra_letter_spacing: 0.85, ..Default::default() });
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    ui.painter().galley(pos2(x, cy + 0.75 - galley.size().y / 2.0), galley, MUTED);
}

/// A switch and its label (38 right of the switch's left edge), centred on `cy`; the new value when clicked
/// (`locked`: always on, a click changes nothing, as the original's Android and iOS). The label's rect.
fn switch(ui: &mut Ui, x: f32, cy: f32, key: &str, name: &str, value: bool, locked: bool, tooltip: Option<&str>) -> (Rect, Option<bool>) {
    let track = Rect::from_min_size(pos2(x, cy - 8.5), vec2(30.0, 17.0));
    let p = ui.painter();
    p.rect_filled(track, 8.5, if value { SWITCH_ON } else { SWITCH_OFF });
    p.circle_filled(pos2(if value { track.right() - 8.5 } else { track.left() + 8.5 }, cy), 7.0, Color32::WHITE);
    let l = text(ui, pos2(x + 38.0, cy), Align2::LEFT_CENTER, name, body(BODY), MUTED);
    let id = Id::new(("platforms-switch", key));
    let resp = ui.interact(track.union(l).expand2(vec2(2.0, 4.0)), id, if locked { Sense::hover() } else { Sense::click() });
    if let Some(t) = tooltip { tip(ui, id, l, t, false); }
    if locked { return (l, None); }
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    (l, resp.clicked().then_some(!value))
}

/// A switch saved under `key`, centred on `cy`.
fn setting_switch(p: &mut crate::model::Project, ui: &mut Ui, x: f32, cy: f32, key: &setting::Flag, name: &str, tooltip: Option<&str>) {
    let value = key.on(p);
    if let Some(v) = switch(ui, x, cy, key.name(), name, value, false, tooltip).1 { key.set(p, v); }
}

/// A card that folds: its frame, the bold title and its chevron (white while the title is hovered; a click folds
/// it), and, open, `content` (given the card's top) which leaves the cursor at the card's bottom.
fn card(ui: &mut Ui, x: f32, title: &str, open_default: bool, content: impl FnOnce(&mut Ui, f32)) {
    let id = Id::new(("platforms-card", title));
    let mut open = ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(open_default));
    let top = ui.cursor().top();
    let cy = top + TITLE_CY;
    let t = text(ui, pos2(x + 24.0, cy), Align2::LEFT_CENTER, title, bold(13.6), TEXT);
    let chevron_at = pos2(t.right() + 13.5, cy + 0.5);
    let hit = Rect::from_min_max(t.min, pos2(chevron_at.x + 7.0, t.max.y)).expand(3.0);
    let resp = ui.interact(hit, id.with("fold"), Sense::click());
    let glyph = if open { crate::app::LUCIDE_CHEVRON_DOWN } else { crate::app::LUCIDE_CHEVRON_RIGHT };
    text(ui, chevron_at, Align2::CENTER_CENTER, &glyph.to_string(), lucide(13.0), if resp.hovered() { TEXT } else { MUTED });
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { open = !open; ui.ctx().data_mut(|d| d.insert_temp(id, open)); }
    if open { content(ui, top); } else { goto(ui, top + FOLDED); }
    let bottom = ui.cursor().top();
    ui.painter().rect_stroke(Rect::from_min_max(pos2(x, top), pos2(x + WIDE, bottom)), 10, Stroke::new(1.0, CARD_BORDER), StrokeKind::Inside);
}

/// What a field did this frame.
struct Field { text: String, changed: bool, focused: bool }

/// A one-line field (setup_kit::flow::edit's, with its hint's own colour and the original's « × » that empties it while it
/// holds text): the draft typed while it has the focus, else `saved`; `allow` filters the characters typed.
fn field(ui: &mut Ui, rect: Rect, id: Id, saved: &str, hint: &str, hint_color: Color32, allow: fn(char) -> bool, border: Border) -> Field {
    let draft_id = id.with("draft");
    let mut value = ui.ctx().data(|d| d.get_temp::<String>(draft_id)).unwrap_or_else(|| saved.to_string());
    let focused_before = ui.memory(|m| m.has_focus(id));
    let p = ui.painter();
    p.rect_filled(rect, 6, PANEL);
    match (border, focused_before) {
        (Border::Error, _) => { p.rect_stroke(rect, 6, Stroke::new(1.0, ERROR), StrokeKind::Inside); }
        (_, true) => {
            p.rect_stroke(rect, 6, Stroke::new(1.0, FOCUS), StrokeKind::Inside);
            p.rect_stroke(rect.shrink(1.0), 5, Stroke::new(1.0, FOCUS.gamma_multiply(0.45)), StrokeKind::Inside);
        }
        _ => { p.rect_stroke(rect, 6, Stroke::new(1.0, crate::setup_kit::flow::FIELD_BORDER), StrokeKind::Inside); }
    }
    // The « × » first, so that its click isn't the text edit's.
    let mut cleared = false;
    if !value.is_empty() {
        let at = pos2(rect.right() - 18.5, rect.center().y);
        let resp = ui.interact(Rect::from_center_size(at, vec2(18.0, 18.0)), id.with("clear"), Sense::click());
        text(ui, at, Align2::CENTER_CENTER, &LUCIDE_X.to_string(), lucide(12.5), if resp.hovered() { TEXT } else { MUTED });
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if resp.clicked() { value.clear(); cleared = true; }
    }
    let edit_rect = if value.is_empty() { rect } else { Rect::from_min_max(rect.min, pos2(rect.right() - 28.0, rect.bottom())) };
    let te = egui::TextEdit::singleline(&mut value).id(id).frame(false)
        .margin(egui::Margin { left: 10, right: 0, top: 0, bottom: 3 })
        .vertical_align(egui::Align::Center).font(body(BODY)).text_color(TEXT)
        .hint_text(egui::RichText::new(hint).color(hint_color).font(body(BODY)))
        .return_key(None);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(edit_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let resp = child.add_sized(edit_rect.size(), te);
    let mut changed = cleared;
    if resp.changed() {
        value = value.chars().filter(|c| allow(*c)).collect();
        changed = true;
    }
    let focused = resp.has_focus();
    // Left (a click elsewhere, Enter, or the focus taken between two frames): the draft goes, the saved value shows.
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

fn any(_: char) -> bool { true }
fn digits(c: char) -> bool { c.is_ascii_digit() }

/// A setting's field: kept as typed while valid (empty: back to the default), red with the reason under it while
/// not, the saved value back when left; a value the export can't use as is said under it in the warning colour.
fn setting_field(p: &mut crate::model::Project, ui: &mut Ui, rect: Rect, key: &setting::Key, hint: &str, hint_color: Color32, allow: fn(char) -> bool) {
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
    let (message, color) = match error {
        Some(e) => (e, ERROR_NOTE),
        None => match field_note(p, key).filter(|_| !f.focused) { Some(n) => (n, WARNING), None => return },
    };
    // Under the field, in the gap before the next row; cut to the field's width.
    let galley = ui.painter().layout_job({
        let mut job = egui::text::LayoutJob::simple_singleline(message, body(NOTE), color);
        job.wrap = egui::text::TextWrapping { max_width: rect.width() - 4.0, max_rows: 1, break_anywhere: false, overflow_character: Some('…') };
        job
    });
    ui.painter().galley(pos2(rect.left() + 2.0, rect.bottom() + 14.5 - galley.size().y / 2.0), galley, color);
}

// ------------------------------------------------------------------------------------------------ the page

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    kit::page(ui, "platforms-scroll", |ui, card_rect, x| content(app, ui, card_rect, x));
    kit::draw_toast(ui.ctx());
}

fn content(app: &mut FlowApp, ui: &mut Ui, _card_rect: Rect, x: f32) {
    // The page's top as it scrolls.
    let origin = ui.cursor().top();
    // The header as App Details': the title and its Docs chip, the one-line subtitle centred in its row.
    space(ui, 28.5);
    let r = kit::row(ui, 25.0);
    let t = text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, "Platforms", bold(crate::setup_kit::flow::TITLE), TEXT);
    if kit::chip(ui, t.right() + 10.5, r.center().y, crate::setup_kit::flow::LUCIDE_BOOK_OPEN, "Docs", Id::new("platforms-docs")).1 {
        ui.ctx().open_url(egui::OpenUrl::new_tab(DOCS));
    }
    space(ui, 4.0);
    let r = kit::row(ui, 17.0);
    text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, "Select which platforms to include in your generated project.", body(crate::setup_kit::flow::SUBTITLE), MUTED);
    // The first card's top 92 under the page card's inside (140.5 on the captures).
    goto(ui, origin + 92.0);
    card(ui, x, "Target Platforms", true, |ui, top| target(app, ui, x, top));
    space(ui, CARD_GAP);
    card(ui, x, "Advanced Android Settings", false, |ui, top| android(app, ui, x, top));
    space(ui, CARD_GAP);
    card(ui, x, "Advanced iOS Settings", false, |ui, top| ios(app, ui, x, top));
    if ps::enabled(&app.project).contains(&"web") {
        space(ui, CARD_GAP);
        card(ui, x, "Advanced Web Settings", false, |ui, top| web(app, ui, x, top));
    }
    // FullApp's page card is 2 higher than the original's: the last card ends 30 above its bottom.
    space(ui, 30.0);
}

/// Mobile (Android and iOS, always on), Web, then the desktop platforms with their alpha warning.
fn target(app: &mut FlowApp, ui: &mut Ui, x: f32, top: f32) {
    let x = x + 24.0;
    text(ui, pos2(x, top + 49.5), Align2::LEFT_CENTER, "Android and iOS are always included.", body(BODY), MUTED);
    caps(ui, x, top + 87.5, "MOBILE");
    for (i, (key, name)) in [("android", "Android"), ("ios", "iOS")].into_iter().enumerate() {
        switch(ui, x + i as f32 * PLATFORM_COLUMN, top + 124.0, key, name, true, true, None);
    }
    caps(ui, x, top + 180.5, "WEB");
    let p = app.project.scope();
    let web = ps::enabled(p).contains(&"web");
    if let Some(v) = switch(ui, x, top + 217.0, "web", "Web (enables deep linking)", web, false, None).1 { setting::platform::WEB.set(p, v); }
    caps(ui, x, top + 273.5, "DESKTOP");
    for (i, (flag, key, name, warning)) in [(setting::platform::MACOS, "macos", "macOS (alpha)", TIP_MACOS), (setting::platform::WINDOWS, "windows", "Windows (alpha)", TIP_WINDOWS), (setting::platform::LINUX, "linux", "Linux", TIP_LINUX)].into_iter().enumerate() {
        let value = flag.on(p);
        let (l, clicked) = switch(ui, x + i as f32 * PLATFORM_COLUMN, top + 310.0, key, name, value, false, None);
        if let Some(v) = clicked { flag.set(p, v); }
        // The warning dims while its tooltip shows.
        let at = pos2(l.right() + 11.5, top + 310.5);
        let hovered = ui.rect_contains_pointer(Rect::from_center_size(at, vec2(13.0, 12.0)));
        let t = text(ui, at, Align2::CENTER_CENTER, &LUCIDE_TRIANGLE_ALERT.to_string(), lucide(13.0), if hovered { ORANGE.gamma_multiply(0.5) } else { ORANGE });
        tip(ui, Id::new(("platforms-warning", key)), t, warning, true);
    }
    goto(ui, top + 350.0);
}

/// Kotlin Version, Minimum / Compile / Target SDK Version, then the two switches.
fn android(app: &mut FlowApp, ui: &mut Ui, x: f32, top: f32) {
    let x = x + 24.0;
    let p = app.project.scope();
    for (i, (key, name, hint, tooltip, allow)) in [
        (setting::android::KOTLIN, "Kotlin Version", ps::KOTLIN_DEFAULT, TIP_KOTLIN, any as fn(char) -> bool),
        (setting::android::MIN_SDK.key().clone(), "Minimum SDK Version", "24", TIP_MIN_SDK, digits),
        (setting::android::COMPILE_SDK.key().clone(), "Compile SDK Version", "36", TIP_COMPILE_SDK, digits),
        (setting::android::TARGET_SDK.key().clone(), "Target SDK Version", "36", TIP_TARGET_SDK, digits),
    ].into_iter().enumerate() {
        let left = x + i as f32 * (SDK_FIELD + SDK_GAP);
        label(ui, left, top + 65.0, name, Some(tooltip));
        setting_field(p, ui, Rect::from_min_size(pos2(left, top + 79.0), vec2(SDK_FIELD, FIELD)), &key, hint, HINT, allow);
    }
    setting_switch(p, ui, x, top + 151.5, &setting::android::BROAD_MEDIA, "Request Broad Access to Media", Some(TIP_BROAD_MEDIA));
    setting_switch(p, ui, x, top + 191.5, &setting::android::EDGE_TO_EDGE, "Use Edge to Edge", Some(TIP_EDGE));
    goto(ui, top + 231.0);
}

/// Minimum iOS Version, Disable iPad Support (saved as the earlier « Support iPad », `ios.ipad`), Disable Swift
/// Package Manager.
fn ios(app: &mut FlowApp, ui: &mut Ui, x: f32, top: f32) {
    let x = x + 24.0;
    let p = app.project.scope();
    label(ui, x, top + 65.0, "Minimum iOS Version", Some(TIP_IOS_MIN));
    setting_field(p, ui, Rect::from_min_size(pos2(x, top + 79.0), vec2(SDK_FIELD, FIELD)), &setting::ios::DEPLOYMENT_TARGET, "15.0.0", HINT, any);
    let disabled = !setting::ios::IPAD.on(p);
    if let Some(v) = switch(ui, x, top + 151.5, setting::ios::IPAD.name(), "Disable iPad Support", disabled, false, Some(TIP_IPAD)).1 {
        setting::ios::IPAD.set(p, !v);
    }
    setting_switch(p, ui, x, top + 191.5, &setting::ios::DISABLE_SPM, "Disable Swift Package Manager", Some(TIP_SPM));
    goto(ui, top + 231.0);
}

/// URL Strategy, CORS Proxy for Images (its URL, or Firebase's deployment), then the switches (CanvasKit's base URL
/// under its own).
fn web(app: &mut FlowApp, ui: &mut Ui, x: f32, top: f32) {
    let x = x + 24.0;
    let p = app.project.scope();
    label(ui, x, top + 65.0, "URL Strategy", Some(TIP_URL_STRATEGY));
    label(ui, x, top + 135.5, "CORS Proxy for Images (Optional)", Some(TIP_CORS));
    // The drop-downs last, so that an open list's clicks aren't the rows' under it.
    let mut y = top + 182.0;
    let proxy = setting::web::CORS_PROXY.get(p);
    match proxy.as_str() {
        "Custom Proxy URL" => {
            label(ui, x, y + 24.5, "Custom Proxy URL", None);
            setting_field(p, ui, Rect::from_min_size(pos2(x, y + 39.0), vec2(WEB_FIELD, FIELD)), &setting::web::CORS_PROXY_URL, "", MUTED, any);
            y += 71.0;
        }
        "Deploy with Firebase" => {
            let cy = y + 28.0;
            let galley = ui.painter().layout_no_wrap("Not deployed".into(), body(NOTE), PILL_RED);
            let pill = Rect::from_min_size(pos2(x, cy - 9.0), vec2(21.0 + galley.size().x + 10.5, 18.0));
            let painter = ui.painter();
            painter.rect(pill, 9, PILL_RED.gamma_multiply(0.08), Stroke::new(1.0, PILL_RED.gamma_multiply(0.32)), StrokeKind::Inside);
            painter.circle_filled(pos2(pill.left() + 11.5, cy), 2.5, PILL_RED);
            painter.galley(pos2(pill.left() + 21.0, cy - galley.size().y / 2.0), galley, PILL_RED);
            let deploy = Rect::from_min_size(pos2(pill.right() + 12.0, cy - 16.0), vec2(96.0, 32.0));
            if kit::button_styled(ui, deploy, LUCIDE_ROCKET, "Deploy", Id::new("platforms-deploy-cors-proxy"), true, true) {
                // Deploying FlutterFlow's proxy function needs its Firebase account: out of FullApp's reach.
                kit::show_toast(ui.ctx(), "Deploy the CORS proxy from your Firebase project, or use a Custom Proxy URL.");
            }
            y += 44.0;
        }
        _ => {}
    }
    let mut cy = y + 40.5;
    setting_switch(p, ui, x, cy, &setting::web::EMOJI, "Import Emoji Library", Some(TIP_EMOJI));
    cy += 40.0;
    setting_switch(p, ui, x, cy, &setting::web::BUNDLE_CANVASKIT, "Bundle CanvasKit for Offline Use", Some(TIP_CANVASKIT));
    if setting::web::BUNDLE_CANVASKIT.on(p) {
        label(ui, x, cy + 33.0, "CanvasKit Base URL", None);
        setting_field(p, ui, Rect::from_min_size(pos2(x, cy + 47.0), vec2(WEB_FIELD, FIELD)), &setting::web::CANVASKIT_BASE_URL, ps::CANVASKIT_BASE_URL, MUTED, any);
        cy += 107.0;
    } else {
        cy += 40.0;
    }
    setting_switch(p, ui, x, cy, &setting::web::WASM, "Use WASM (beta)", Some(TIP_WASM));
    goto(ui, cy + 39.5);
    // The two drop-downs over the rest.
    let strategy = URL_STRATEGIES.iter().position(|s| ps::url_strategy_label(p) == *s).unwrap_or(0);
    if let Some(i) = kit::select(ui, Rect::from_min_size(pos2(x, top + 79.0), vec2(WEB_FIELD, FIELD)), Id::new(setting::web::URL_STRATEGY.name()), strategy, URL_STRATEGIES) {
        setting::web::URL_STRATEGY.set(p, ["path", "hash", "none"][i]);
    }
    let current = CORS_PROXIES.iter().position(|s| *s == proxy).unwrap_or(0);
    if let Some(i) = kit::select(ui, Rect::from_min_size(pos2(x, top + 150.0), vec2(WEB_FIELD, FIELD)), Id::new(setting::web::CORS_PROXY.name()), current, CORS_PROXIES) {
        setting::web::CORS_PROXY.set(p, CORS_PROXIES[i]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Project;

    fn reread(p: &Project) -> Project { crate::model::project_from_json(&serde_json::to_string(p).unwrap()).unwrap() }

    /// Every setting of the page is the project's: saved, then read back from the project's file.
    #[test]
    fn platforms_settings_survive_the_project_file() {
        let mut p = crate::model::project_from_template("Blank", "mytesta");
        // FullApp's blank project keeps Web on (the original's mytesta had it off: the parity states set it).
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

    /// The original keeps « abc » as a Kotlin version, a Compile SDK under the Minimum SDK and « pas une url » as a
    /// proxy without a word; FullApp says why and doesn't keep them.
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

    /// A value the export replaces (below what Flutter 3.38 builds) is said under its field.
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

    /// Deploy with Firebase isn't deployed by FullApp: the project says so, as the original's Issues panel.
    #[test]
    fn an_undeployed_firebase_proxy_is_an_issue() {
        let mut p = Project::blank("t");
        setting::web::CORS_PROXY.set(&mut p, "Deploy with Firebase");
        assert_eq!(issues(&p).len(), 1);
        assert!(crate::app::FlowApp::project_issues(&p).iter().any(|(s, m, _)| *s == 2 && m.starts_with("CanvasKit CORS Proxy")));
        setting::platform::WEB.set(&mut p, false);
        assert!(issues(&p).is_empty());
    }

    fn file(p: &Project, path: &str) -> Option<String> {
        crate::codegen::all_files(p).into_iter().find(|f| f.path == path).map(|f| f.text)
    }

    /// Target Platforms gives the exported folders: web/ (index.html, flutter_bootstrap.js) only with Web on, the
    /// desktop folders only with theirs.
    #[test]
    fn target_platforms_choose_the_exported_folders() {
        let mut p = crate::model::project_from_template("Blank", "Shop");
        setting::platform::WEB.set(&mut p, false);
        let folders = |p: &Project| { let mut f: Vec<String> = crate::platform_scaffold::files(p).into_iter().map(|(path, _)| path.split('/').next().unwrap().to_string()).collect(); f.sort(); f.dedup(); f };
        assert_eq!(folders(&p), vec!["android", "ios"]);
        assert!(file(&p, "web/index.html").is_none() && file(&p, "web/flutter_bootstrap.js").is_none());
        for key in [setting::platform::WEB, setting::platform::MACOS, setting::platform::WINDOWS, setting::platform::LINUX] { key.set(&mut p, true); }
        assert_eq!(folders(&p), vec!["android", "ios", "linux", "macos", "web", "windows"]);
        assert!(file(&p, "web/index.html").is_some() && file(&p, "web/flutter_bootstrap.js").is_some());
    }

    /// URL Strategy in main.dart (and flutter_web_plugins in pubspec.yaml): Path is FlutterFlow's usePathUrlStrategy(),
    /// Hash is Flutter's default, Don't update URL leaves the address bar alone; nothing without the web.
    #[test]
    fn url_strategy_is_written_in_main_dart() {
        let mut p = crate::model::project_from_template("Blank", "Shop");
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

    /// Use Edge to Edge on: main.dart draws behind the system bars; off: styles.xml opts out of Android 15's
    /// enforcement (not under a Compile SDK below 35, which doesn't know the attribute).
    #[test]
    fn edge_to_edge_is_main_dart_or_the_styles_opt_out() {
        let mut p = crate::model::project_from_template("Blank", "Shop");
        assert!(!file(&p, "lib/main.dart").unwrap().contains("SystemChrome"));
        let styles = "<resources>\n    <style name=\"LaunchTheme\" parent=\"@android:style/Theme.Light.NoTitleBar\">\n        <item name=\"android:windowBackground\">@drawable/launch_background</item>\n    </style>\n    <style name=\"NormalTheme\" parent=\"@android:style/Theme.Light.NoTitleBar\">\n    </style>\n</resources>\n";
        let out = ps::edge_to_edge_styles(styles, true);
        assert_eq!(out.matches("<item name=\"android:windowOptOutEdgeToEdgeEnforcement\">true</item>\n    </style>").count(), 2, "{out}");
        assert_eq!(ps::edge_to_edge_styles(&out, true), out);
        assert_eq!(ps::edge_to_edge_styles(&out, false), styles);
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/platforms-edge");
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

    /// The SDK levels in build.gradle(.kts): the ones set, Flutter's otherwise; an incoherent one saved by an older
    /// version (compile under the minimum) is not written. Kotlin 2.1.0 is written as typed (FlutterFlow's).
    #[test]
    fn android_levels_and_kotlin_reach_gradle() {
        let mut p = crate::model::project_from_template("Blank", "Shop");
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/platforms-gradle");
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
        // The target follows a lower compile SDK.
        assert!(g.contains("compileSdk = 35") && g.contains("minSdk = 26") && g.contains("targetSdk = 35"), "{g}");
        assert!(k.contains("version \"2.1.0\""), "{k}");
        setting::android::COMPILE_SDK.set(&mut p, "20");
        setting::android::TARGET_SDK.set(&mut p, "20");
        write(&dir);
        ps::patch(&p, &dir).unwrap();
        let (g, _) = read(&dir);
        assert!(g.contains("compileSdk = flutter.compileSdkVersion") && g.contains("targetSdk = flutter.targetSdkVersion"), "{g}");
    }

    /// iOS: the minimum in the Podfile and the Xcode project (« 16.0.0 » as « 16.0 »), iPhone only with Disable iPad
    /// Support (TARGETED_DEVICE_FAMILY), Swift Package Manager off in pubspec.yaml.
    #[test]
    fn ios_settings_reach_the_xcode_project_and_pubspec() {
        let mut p = crate::model::project_from_template("Blank", "Shop");
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/platforms-ios");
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

    /// The web engine's configuration (flutter_bootstrap.js): color emoji with Import Emoji Library, CanvasKit from the
    /// app's own server with Bundle CanvasKit; WASM in the web runs' options.
    #[test]
    fn web_switches_reach_flutter_bootstrap_and_the_build() {
        let mut p = crate::model::project_from_template("Blank", "Shop");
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
        // The template's index.html loads it.
        assert!(file(&p, "web/index.html").unwrap().contains("flutter_bootstrap.js"));
    }

    /// Custom Proxy URL: network images load through it on the web (webImageUrl, exported from the util file);
    /// None, Deploy with Firebase (not deployed) or an invalid URL leave the code as it was.
    #[test]
    fn the_cors_proxy_wraps_network_images() {
        let mut p = crate::model::project_from_template("Blank", "Shop");
        setting::platform::WEB.set(&mut p, true);
        p.pages[0].root.children.push(crate::model::Node::new(crate::model::Kind::Image).with(|w| *w.image_path_mut() = "https://example.com/a.png".into()));
        let page_file = |p: &Project| crate::codegen::all_files(p).into_iter().find(|f| f.path.ends_with("home_page.dart")).map(|f| f.text).unwrap();
        assert!(page_file(&p).contains("Image.network('https://example.com/a.png'"));
        setting::web::CORS_PROXY.set(&mut p, "Custom Proxy URL");
        setting::web::CORS_PROXY_URL.set(&mut p, "pas une url");
        assert!(ps::web_image_proxy_file(&p).is_none() && page_file(&p).contains("Image.network('https://example.com/a.png'"));
        setting::web::CORS_PROXY_URL.set(&mut p, "https://proxy.example.com/?url=");
        assert!(page_file(&p).contains("Image.network(webImageUrl('https://example.com/a.png')"), "{}", page_file(&p));
        let names = crate::codegen::Names::STANDARD;
        let proxy = file(&p, &format!("lib/{}", names.support("web_image_proxy.dart"))).unwrap();
        assert!(proxy.contains("const String corsProxyUrl = 'https://proxy.example.com/?url=';") && proxy.contains("kIsWeb"), "{proxy}");
        assert!(file(&p, &format!("lib/{}", names.support(names.util_file))).unwrap().starts_with("export 'web_image_proxy.dart';\n"));
        setting::web::CORS_PROXY.set(&mut p, "Deploy with Firebase");
        assert!(page_file(&p).contains("Image.network('https://example.com/a.png'"));
    }

    /// Request Broad Access to Media: the photo library's READ_MEDIA_IMAGES in AndroidManifest.xml (the legacy
    /// storage permission only without it).
    #[test]
    fn broad_media_access_declares_the_media_permission() {
        let mut p = crate::model::project_from_template("Blank", "Shop");
        setting::perm::on("Photo Library").set(&mut p, true);
        let android = |p: &Project| crate::permission::permissions(p).into_iter().filter_map(|x| x.android).collect::<Vec<_>>();
        assert!(!android(&p).iter().any(|a| a.contains("READ_MEDIA_IMAGES")));
        setting::android::BROAD_MEDIA.set(&mut p, true);
        assert!(android(&p).iter().any(|a| a == "android.permission.READ_MEDIA_IMAGES"), "{:?}", android(&p));
    }
}
