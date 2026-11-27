//! APP SETTINGS › Web Deployment as FlutterFlow Studio 7.2.44 draws it, measured on its captures
//! (evidence/settings-parite-20261121/flutterflow/03-app-settings/05-web-deployment, 1600×1000): the banner when Web is
//! off in Platforms, then seven bordered cards that fold (Site, Branding, Options, Build, Custom Headers, Custom Domain,
//! Deployment History), every label's tooltip, the fields' validation and the parts they reveal.
//!
//! The settings are the project's (`project.settings`, per environment as every deployment setting:
//! `dev_environment::connection`); their effect on the exported code is in `web_deployment_export.rs`
//! (web/index.html, web/manifest.json, web/flutter_bootstrap.js, the URL strategy in main.dart, the pages' titles and
//! the images' CORS proxy). The colour picker and the asset list are in `web_deployment_picker.rs`.
use crate::app::FlowApp;
use crate::setup_kit::app::{self as kit, body, bold, icon, lucide, row, space, text, Border, Edit, ACCENT, BODY, ERROR_TEXT,
    FIELD_BORDER, MUTED, NOTE, PANEL, TEXT, TIP, TIP_BORDER, WIDE};
use crate::project_setting as setting;
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Key, Rect, Sense, Stroke, StrokeKind, Ui};

#[path = "web_deployment_export.rs"]
pub mod export;
#[path = "web_deployment_picker.rs"]
mod picker;

pub use export::{export_files, index_html, page_title, EXPORTED};

// ------------------------------------------------------------------------------------------------ the original's words

pub const DOCS: &str = "https://docs.flutterflow.io/deployment/web-publishing";
pub const TUTORIAL: &str = "https://docs.flutterflow.io/deployment/web-publishing#video-guide";
pub const DOMAIN_DOCS: &str = "https://docs.flutterflow.io/deployment/web-publishing#connect-a-custom-domain";
pub const ORIENTATION_DOCS: &str = "https://developer.mozilla.org/en-US/docs/Web/Manifest/orientation";
/// The hosting's address the A record points at, and its domains (the original's).
pub const DNS_IP: &str = "34.136.28.237";
pub const HOST_SUFFIX: &str = ".flutterflow.app";
pub const PROXY_SUFFIX: &str = ".custom-domain-proxy.flutterflow.app";

pub const ORIENTATIONS: &[&str] = &["Any", "Natural", "Portrait", "Portrait Primary", "Portrait Secondary", "Landscape", "Landscape Primary", "Landscape Secondary"];
pub const URL_STRATEGIES: &[&str] = &["Path (default)", "Hash", "Don't update URL"];
pub const CORS: &[&str] = &["None", "Deploy with Firebase", "Custom Proxy URL"];
pub const STATUS_BAR_DEFAULT: &str = "#f1f4f8";
pub const CANVASKIT_DEFAULT: &str = crate::platform_settings::CANVASKIT_BASE_URL;

pub const TIP_SITE_URL: &str = "The flutterflow.app subdomain you want to use for this project.";
pub const TIP_SEO_TITLE: &str = "The title that appears in social sharing previews and search results.\n\nDefaults to your project name if left unset.";
pub const TIP_PAGE_TITLE: &str = "The page title you would like displayed in browser tab headers.";
pub const TIP_DESCRIPTION: &str = "The description that appears in social sharing previews and search results.\n\nDefaults to 'Built with FullApp' if left unset.";
pub const TIP_FAVICON: &str = "Add a favicon for your website, which will appear next to the title of your web page.\n\nYour favicon should be 32px by 32px in .ico, .png, or .svg format.";
pub const TIP_STATUS_BAR: &str = "Color of the status bar on your web app.\n\nOnly visible in Safari browser (iOS), and when installed as a PWA on mobile devices.\n\nNote: If you have a meta tag named \"theme-color\" in your Custom Headers, this setting will be ignored.";
pub const TIP_SOCIAL_IMAGE: &str = "The OpenGraph and Twitter card image you would like to appear in social share links.\n\nSuggested image size is 1200(px)x630(px).";
pub const TIP_PAGE_TITLES: &str = "Have different titles displayed in browser tabs for all pages in your web app.\n\nSet these in the route settings of each page.";
pub const TIP_INDEXING: &str = "If unchecked, add \"noindex\" tag that prevents search engines from indexing your site.";
pub const TIP_WATERMARK: &str = "Show a \"Built in FullApp\" watermark in the bottom right corner of your website.";
pub const TIP_PWA: &str = "If checked, this website can be installed as a progressive web app. We will use your launcher icon in app assets settings.";
pub const TIP_SHOWCASING: &str = "If checked, FullApp may feature your project in its update emails, on its website, etc.";
/// « here » is the link (between ⟦ ⟧).
pub const TIP_ORIENTATION: &str = "Specify the default orientation of your web app.\n\nLearn more ⟦here⟧.";
pub const TIP_URL_STRATEGY: &str = "How your web app shows the current page in the browser address bar.\n\nPath (default): clean URLs like /profile. Links to a page and refreshing a page work, as long as your host serves index.html for every path.\n\nHash: URLs like /#/profile. Links and refresh work on any host. If you use Dynamic Links, end the Web app URL in their settings with /#/.\n\nDon't update URL: for apps embedded inside another website. Pages change inside the app, but the address bar and browser history are left alone. The app always opens on its initial page, links to a specific page and refresh on a page are not supported, and the browser back button leaves the app instead of going to the previous page.\n\nRun Mode always uses Hash URLs. This setting applies to the web app you publish or download.";
/// The URLs stand on their own lines, as the original lays them out.
pub const TIP_CORS: &str = "When using CanvasKit, some images can be blocked from loading if the server is not configured to allow loading them from other websites\n\nIf you are only loading images from your Firebase Storage, select \"None\" and follow the steps in our documentation here:\n\n\nhttps://docs.flutterflow.io/concepts/file-handling/upload-data#web-access-for-pdfs-and-other-files\nOtherwise, we need to use a CORS proxy, as described here:\n\n\nhttps://docs.flutter.dev/platform-integration/web/\nweb-images#lack-control-over-the-image-server-use-a-cors-proxy\n\nIn this case we have two options:\n\nDeploy with Firebase: If you are using Firebase, we can deploy a proxy for you with a simple click of a button below!\n\nCustom Proxy URL: Otherwise, you can specify your own custom proxy URL that will be used to load images.";
pub const TIP_EMOJI: &str = "Importing the Emoji library is necessary if your app may use emojis anywhere in any text widget. However, this will increase the size of your app on web.";
pub const TIP_CANVASKIT: &str = "When enabled, CanvasKit will be served from your own server instead of a CDN. Useful for apps that need to work offline or in restricted network environments.";
pub const TIP_WASM: &str = "(Advanced) If checked, your app will build using Flutter's WASM web renderer. This is currently in beta, so proceed with caution. For more info, visit: https://docs.flutter.dev/platform-integration/web/renderers\n\nNote: WASM is not supported in test mode.";

pub const INVALID_DOMAIN: &str = "Invalid domain name.";
pub const EMPTY_DOMAIN: &str = "Domain name cannot be empty.";

// Colours sampled on the captures (03-page-bas, 08-hover-learn-more, 09-hover-connect, 24-cors-deploy-firebase).
const INFO_FILL: Color32 = Color32::from_rgb(0x1C, 0x1E, 0x28);
const INFO_EDGE: Color32 = Color32::from_rgb(0x34, 0x33, 0x5B);
pub(crate) const LINK: Color32 = Color32::from_rgb(0x7F, 0x75, 0xF9);
const CONNECT_HOVER: Color32 = Color32::from_rgb(0x3B, 0x2C, 0xAA);
const PILL_FILL: Color32 = Color32::from_rgb(0x25, 0x1E, 0x20);
const PILL_EDGE: Color32 = Color32::from_rgb(0x53, 0x2F, 0x2E);
const PILL_TEXT: Color32 = Color32::from_rgb(0xD6, 0x61, 0x53);
const RULE: Color32 = Color32::from_rgb(0x23, 0x27, 0x2D);

/// The card's inner columns: two of 480 (Site), three of 320 (Branding, Options), 16 apart.
const HALF: f32 = 480.0;
const THIRD: f32 = 320.0;
const STEP3: f32 = 336.0;
const LABEL_ROW: f32 = 16.0;
const LABEL_GAP: f32 = 5.5;
const FIELD: f32 = 32.0;
const LINE: f32 = 16.0;

// ------------------------------------------------------------------------------------------------ the settings

/// The settings Web Deployment shares with Platforms › Advanced Web Settings: one value for the project, whatever the
/// environment (crate::platform_settings reads them).
pub fn platform_shared(field: &setting::Key) -> bool {
    [setting::web::URL_STRATEGY.name(), setting::web::CORS_PROXY.name(), setting::web::CORS_PROXY_URL.name(), setting::web::EMOJI.name(),
        setting::web::BUNDLE_CANVASKIT.name(), setting::web::CANVASKIT_BASE_URL.name(), setting::web::WASM.name()].contains(&field.name())
}
/// A Web Deployment setting's key in the current environment (Production: the field itself); the ones shared with
/// Platforms are the project's.
pub fn key(p: &crate::model::Project, field: &setting::Key) -> setting::Key {
    if platform_shared(field) { field.clone() } else { crate::dev_environment::connection(p, field) }
}
pub fn get(p: &crate::model::Project, field: &setting::Key, default: &str) -> String { key(p, field).or(p, default) }
pub fn flag(p: &crate::model::Project, field: &setting::Key, default: bool) -> bool { get(p, field, if default { "true" } else { "false" }) == "true" }
pub(crate) fn put(p: &mut crate::model::Project, field: &setting::Key, value: impl Into<String>) { key(p, field).set(p, value); }

/// Web is on in Platforms (`platform.web`, on in a new project; the test project has it off, as mytesta).
pub fn web_enabled(p: &crate::model::Project) -> bool { setting::platform::WEB.on(p) }

/// The site's sub-domain: the one set, else the project's name in lower case with dashes (« My Shop » → my-shop).
pub fn subdomain(p: &crate::model::Project) -> String {
    let s = get(p, &setting::web::SUBDOMAIN, "");
    if s.trim().is_empty() { site_hint(&p.name) } else { s }
}
pub fn site_hint(name: &str) -> String {
    let mut out = String::new();
    for c in name.trim().chars() {
        if c.is_ascii_alphanumeric() { out.push(c.to_ascii_lowercase()); }
        else if !out.ends_with('-') && !out.is_empty() { out.push('-'); }
    }
    let out = out.trim_end_matches('-').to_string();
    if out.is_empty() { "app".into() } else { out }
}
/// What Site URL takes as it is typed (the original drops the rest: « A b! » → « A b »).
fn subdomain_char(c: char) -> bool { c.is_ascii_alphanumeric() || c == ' ' || c == '-' }
/// A sub-domain: lower-case letters, digits and dashes, 63 at most, no dash at either end.
pub fn subdomain_valid(s: &str) -> bool {
    !s.is_empty() && s.len() <= 63 && !s.starts_with('-') && !s.ends_with('-')
        && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}
/// A domain name: two labels at least, each 63 at most of letters, digits and dashes (not at its ends), the last
/// letters only (« test.example » yes, « abc » no).
pub fn domain_valid(s: &str) -> bool {
    let labels: Vec<&str> = s.split('.').collect();
    s.len() <= 253 && labels.len() >= 2
        && labels.iter().all(|l| !l.is_empty() && l.len() <= 63 && !l.starts_with('-') && !l.ends_with('-') && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
        && labels.last().is_some_and(|t| t.len() >= 2 && t.chars().all(|c| c.is_ascii_alphabetic()))
}
/// A colour as the Status Bar Color field keeps it: `#rgb`, `#rrggbb` or `#rrggbbaa`.
pub fn hex_valid(s: &str) -> bool {
    let h = s.strip_prefix('#').unwrap_or(s);
    matches!(h.len(), 3 | 6 | 8) && h.chars().all(|c| c.is_ascii_hexdigit())
}
pub(crate) fn hex_char(c: char) -> bool { c.is_ascii_hexdigit() || c == '#' }
/// The colour kept, as `#rrggbb` in lower case (« F1F4F8 » → « #f1f4f8 »).
pub fn normalize_hex(s: &str) -> String {
    let h = s.trim().trim_start_matches('#').to_ascii_lowercase();
    let h: String = if h.len() == 3 { h.chars().flat_map(|c| [c, c]).collect() } else { h };
    format!("#{h}")
}

pub fn status_bar_color(p: &crate::model::Project) -> String { get(p, &setting::web::STATUS_BAR_COLOR, STATUS_BAR_DEFAULT) }
pub fn orientation(p: &crate::model::Project) -> &'static str {
    let v = get(p, &setting::web::ORIENTATION, "Portrait Primary");
    ORIENTATIONS.iter().copied().find(|o| *o == v).unwrap_or("Portrait Primary")
}
/// URL Strategy as its list names it (`web.url_strategy` keeps Platforms' « path », « hash » or « none »).
pub fn url_strategy_choice(p: &crate::model::Project) -> &'static str { crate::platform_settings::url_strategy_label(p) }
/// The value `web.url_strategy` keeps for a choice of the list.
pub fn url_strategy_value(label: &str) -> &'static str { match label { "Hash" => "hash", "Don't update URL" => "none", _ => "path" } }
/// CORS Proxy for Images (an older project's « CanvasKit CORS Proxy » reads as None).
pub fn cors(p: &crate::model::Project) -> &'static str {
    let v = get(p, &setting::web::CORS_PROXY, "None");
    CORS.iter().copied().find(|o| *o == v).unwrap_or("None")
}
pub fn canvaskit_url(p: &crate::model::Project) -> String { get(p, &setting::web::CANVASKIT_BASE_URL, CANVASKIT_DEFAULT) }
/// The DNS records the registrar needs for `domain`: (name, its full name, type, value). « Also www » points
/// www at the hosting; else a TXT record proves the domain is the project's.
pub fn dns_records(p: &crate::model::Project, domain: &str) -> Vec<(String, String, &'static str, String)> {
    let sub = subdomain(p);
    let mut v = vec![(String::new(), domain.to_string(), "A", DNS_IP.to_string())];
    if flag(p, &setting::web::INCLUDE_WWW, true) {
        v.push(("www".into(), format!("www.{domain}"), "CNAME", format!("{sub}{PROXY_SUFFIX}")));
    } else {
        v.push(("_flutterflow".into(), format!("_flutterflow.{domain}"), "TXT", sub));
    }
    v
}

/// The problems the original's issues panel lists for this page: none, whatever the settings (72-panneau-problemes:
/// « No errors », Web off included).
pub fn issues(_p: &crate::model::Project) -> Vec<(u8, String)> { vec![] }

// ------------------------------------------------------------------------------------------------ tooltips

#[derive(Clone, Copy)]
pub(crate) enum Place { Above, /// Its top this far under the target's centre (the small tips of the icons).
    Below(f32) }

/// Greedy word wrap at `width` as the original's tooltips break lines; a word wider than the line stays whole on its
/// own line (the URLs).
fn wrap(ui: &Ui, s: &str, font: &FontId, width: f32) -> Vec<String> {
    let w = |t: &str| ui.painter().layout_no_wrap(t.replace(['⟦', '⟧'], ""), font.clone(), TEXT).size().x;
    let mut lines = vec![];
    for para in s.split('\n') {
        let mut line = String::new();
        for word in para.split(' ') {
            let candidate = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if line.is_empty() || w(&candidate) <= width { line = candidate; } else { lines.push(std::mem::take(&mut line)); line = word.to_string(); }
        }
        lines.push(line);
    }
    lines
}

/// The tooltip of a hovered label (or icon): the original's dark box, 12.2 text 16 between lines, 279 wide at most,
/// centred on the target, above it (or under it for the icons' short tips); « ⟦here⟧ » is a link.
pub(crate) fn tip(ui: &Ui, id: Id, target: Rect, tip_text: &str, place: Place) -> bool {
    let hovered = ui.rect_contains_pointer(target) && ui.ctx().dragged_id().is_none();
    let since_id = id.with("tip-since");
    let now = ui.input(|i| i.time);
    if !hovered { ui.ctx().data_mut(|d| d.remove::<f64>(since_id)); return false; }
    let since = ui.ctx().data_mut(|d| *d.get_temp_mut_or_insert_with(since_id, || now));
    if now - since < 0.5 { ui.ctx().request_repaint(); return false; }
    let font = body(TIP);
    let lines = wrap(ui, tip_text, &font, 283.0);
    let mut job = egui::text::LayoutJob::default();
    let format = |color: Color32| egui::TextFormat { font_id: font.clone(), color, line_height: Some(16.0), ..Default::default() };
    for (i, line) in lines.iter().enumerate() {
        if i > 0 { job.append("\n", 0.0, format(TEXT)); }
        let mut rest = line.as_str();
        while let Some(start) = rest.find('⟦') {
            job.append(&rest[..start], 0.0, format(TEXT));
            let after = &rest[start + '⟦'.len_utf8()..];
            let end = after.find('⟧').unwrap_or(after.len());
            job.append(&after[..end], 0.0, format(LINK));
            rest = after.get(end + '⟧'.len_utf8()..).unwrap_or("");
        }
        job.append(rest, 0.0, format(TEXT));
    }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let size = vec2(galley.size().x + 14.0, galley.size().y + 10.0);
    let screen = ui.ctx().content_rect();
    let x = (target.center().x - size.x / 2.0).clamp(screen.left() + 4.0, screen.right() - size.x - 4.0);
    let y = match place {
        Place::Above => { let y = target.top() - 7.0 - size.y; if y < screen.top() + 4.0 { target.bottom() + 8.0 } else { y } }
        Place::Below(dy) => target.center().y + dy,
    };
    let rect = Rect::from_min_size(pos2(x.round(), y.round()), size);
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, id.with("tip")));
    painter.add(egui::epaint::Shadow { offset: [0, 2], blur: 8, spread: 0, color: Color32::from_black_alpha(90) }.as_shape(rect, 4));
    painter.rect(rect, 4, PANEL, Stroke::new(1.0, TIP_BORDER), StrokeKind::Inside);
    painter.galley(rect.min + vec2(7.0, 5.0), galley, TEXT);
    true
}

/// A muted label with its tooltip; its rect.
fn label(ui: &Ui, x: f32, cy: f32, s: &str, tooltip: Option<&str>) -> Rect {
    let r = kit::label(ui, x, cy, s, false);
    if let Some(t) = tooltip { tip(ui, Id::new(("web-tip", s)), r, t, Place::Above); }
    r
}

// ------------------------------------------------------------------------------------------------ fields

#[derive(Clone, Copy)]
pub(crate) struct Look {
    border: Border,
    /// The accent ring while it has the focus (Site URL shows none while its value is invalid).
    ring: bool,
    /// The text cursor's colour (red while Site URL's value is invalid).
    cursor: Option<Color32>,
    right: f32,
    mono: bool,
    multiline: bool,
    /// The whole value selected when the field takes the focus (Status Bar Color).
    select_all: bool,
    /// The text's room on the left (33 after a swatch).
    left: f32,
    /// The frame drawn (none inside the picker's own box).
    frame: bool,
}
impl Default for Look {
    fn default() -> Self { Look { border: Border::Normal, ring: true, cursor: None, right: 10.0, mono: false, multiline: false, select_all: false, left: 10.0, frame: true } }
}
impl Look {
    pub(crate) fn with_left(self, left: f32) -> Self { Look { left, ..self } }
    pub(crate) fn frameless(self) -> Self { Look { frame: false, left: 8.0, ..self } }
}

fn font(mono: bool) -> FontId { if mono { FontId::monospace(BODY) } else { body(BODY) } }

/// The rows a multi-line field's text takes at `width` (one at least).
fn rows_of(ui: &Ui, s: &str, mono: bool, width: f32) -> usize {
    if s.is_empty() { return 1; }
    let mut job = egui::text::LayoutJob::simple(s.to_string(), font(mono), TEXT, width);
    for section in &mut job.sections { section.format.line_height = Some(LINE); }
    ui.fonts_mut(|f| f.layout_job(job)).rows.len().max(1)
}
/// A multi-line field's height: 32 for one row, else its rows 16 apart and 4 above and under them (65: three rows, 56).
fn multiline_height(rows: usize) -> f32 { (rows as f32 * LINE + 8.0).max(FIELD) }

/// A field in `rect` (kit::edit's draft and focus, with the original's variants: no ring, a red cursor, a suffix room,
/// monospace, several rows).
pub(crate) fn field(ui: &mut Ui, rect: Rect, id: Id, saved: &str, hint: &str, allow: fn(char) -> bool, look: Look) -> Edit {
    let draft_id = id.with("draft");
    let mut value = ui.ctx().data(|d| d.get_temp::<String>(draft_id)).unwrap_or_else(|| saved.to_string());
    let focused_before = ui.memory(|m| m.has_focus(id));
    if look.frame { kit::field_frame(ui, rect, focused_before && look.ring, look.border); }
    let rows = if look.multiline { rows_of(ui, &value, look.mono, rect.width() - 10.0 - look.right) } else { 1 };
    let top = if rows > 1 { 4 } else { ((FIELD - LINE) / 2.0) as i8 };
    let mono = look.mono;
    let mut layouter = move |ui: &Ui, buf: &dyn egui::TextBuffer, width: f32| {
        let mut job = egui::text::LayoutJob::simple(buf.as_str().to_string(), font(mono), TEXT, width);
        for section in &mut job.sections { section.format.line_height = Some(LINE); }
        ui.fonts_mut(|f| f.layout_job(job))
    };
    let hint = egui::RichText::new(hint).color(MUTED).font(body(BODY));
    let margin = egui::Margin { left: look.left as i8, right: look.right as i8, top: if look.multiline { top } else { 0 }, bottom: 0 };
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Min)));
    if let Some(c) = look.cursor { child.visuals_mut().text_cursor.stroke.color = c; }
    let resp = if look.multiline {
        let te = egui::TextEdit::multiline(&mut value).id(id).frame(false).margin(margin).font(font(mono)).text_color(TEXT)
            .hint_text(hint).desired_rows(1).desired_width(rect.width()).layouter(&mut layouter);
        child.add_sized(rect.size(), te)
    } else {
        let te = egui::TextEdit::singleline(&mut value).id(id).frame(false).margin(margin).vertical_align(egui::Align::Center)
            .font(font(mono)).text_color(TEXT).hint_text(hint).return_key(None);
        child.add_sized(rect.size(), te)
    };
    if look.select_all && resp.gained_focus() {
        if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), id) {
            let n = value.chars().count();
            state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(n))));
            state.store(ui.ctx(), id);
        }
    }
    let mut changed = false;
    if resp.changed() {
        value = value.chars().filter(|c| allow(*c)).collect();
        changed = true;
    }
    let focused = resp.has_focus();
    let enter = focused && ui.input(|i| i.key_pressed(Key::Enter));
    let had_draft = ui.ctx().data(|d| d.get_temp::<String>(draft_id).is_some());
    let left = resp.lost_focus() || (!focused && had_draft);
    if focused { ui.ctx().data_mut(|d| d.insert_temp(draft_id, value.clone())); } else { ui.ctx().data_mut(|d| d.remove::<String>(draft_id)); }
    Edit { text: value, changed, left, enter, focused }
}

/// A field whose every keystroke is saved under the setting `field`.
fn text_setting(ui: &mut Ui, p: &mut crate::model::Project, rect: Rect, name: &setting::Key, hint: &str, look: Look) -> Edit {
    let saved = get(p, name, "");
    let e = field(ui, rect, Id::new(("web-field", name.name())), &saved, hint, kit::any, look);
    if e.changed { put(p, name, e.text.clone()); }
    e
}

/// A multi-line field the width of `x0…x1` in a row as tall as its text; the row's rect.
fn multiline_setting(ui: &mut Ui, p: &mut crate::model::Project, x0: f32, x1: f32, name: &setting::Key, hint: &str, mono: bool, limit: usize) {
    let id = Id::new(("web-field", name.name()));
    let saved = get(p, name, "");
    let shown = kit::draft(ui, id, &saved);
    let h = multiline_height(rows_of(ui, &shown, mono, x1 - x0 - 15.0));
    let r = row(ui, h);
    let rect = Rect::from_min_max(pos2(x0, r.top()), pos2(x1, r.bottom()));
    let e = field(ui, rect, id, &saved, hint, kit::any, Look { multiline: true, mono, right: 5.0, ..Look::default() });
    if e.changed { put(p, name, e.text.chars().take(limit).collect::<String>()); }
}

// ------------------------------------------------------------------------------------------------ small pieces

/// A switch left of its label (the tooltip on the label, no ⓘ), centred on `cy`; the new value when clicked.
fn switch_cell(ui: &mut Ui, x: f32, cy: f32, name: &str, label_text: &str, value: bool, tooltip: Option<&str>) -> Option<bool> {
    let id = Id::new(("web-switch", name));
    let track = Rect::from_min_size(pos2(x, cy - 8.5), vec2(30.0, 17.0));
    kit::switch(ui, track, value, true);
    let l = text(ui, pos2(x + 38.0, cy), Align2::LEFT_CENTER, label_text, body(BODY), MUTED);
    if let Some(t) = tooltip { tip(ui, id.with("tip"), l, t, Place::Above); }
    let resp = ui.interact(track.union(l).expand2(vec2(2.0, 4.0)), id, Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp.clicked().then_some(!value)
}
fn switch_setting(ui: &mut Ui, p: &mut crate::model::Project, x: f32, cy: f32, name: &setting::Key, label_text: &str, default: bool, tooltip: Option<&str>) {
    if let Some(v) = switch_cell(ui, x, cy, name.name(), label_text, flag(p, name, default), tooltip) { put(p, name, v.to_string()); }
}

/// A Lucide icon that acts as a button, its short tooltip under it; whether it was clicked.
fn icon_button(ui: &mut Ui, center: egui::Pos2, glyph: char, size: f32, id: Id, tooltip: &str, below: f32) -> bool {
    let rect = Rect::from_center_size(center, vec2(24.0, 24.0));
    let resp = ui.interact(rect, id, Sense::click());
    ui.painter().text(center, Align2::CENTER_CENTER, glyph.to_string(), lucide(size), if resp.hovered() { TEXT } else { MUTED });
    tip(ui, id.with("tip"), rect, tooltip, Place::Below(below));
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp.clicked()
}

/// A filled accent button (Connect, Deploy), darker under the pointer.
fn filled(ui: &mut Ui, rect: Rect, glyph: char, label_text: &str, id: Id) -> bool {
    let resp = ui.interact(rect, id, Sense::click());
    ui.painter().rect_filled(rect, 6, if resp.hovered() { CONNECT_HOVER } else { ACCENT });
    let galley = ui.painter().layout_no_wrap(label_text.to_string(), body(BODY), Color32::WHITE);
    let gw = if glyph == '\0' { 0.0 } else { 22.0 };
    let x0 = rect.center().x - (gw + galley.size().x) / 2.0;
    if glyph != '\0' { ui.painter().text(pos2(x0 + 7.0, rect.center().y), Align2::CENTER_CENTER, glyph.to_string(), lucide(13.0), Color32::WHITE); }
    ui.painter().galley(pos2(x0 + gw, rect.center().y - galley.size().y / 2.0), galley, Color32::WHITE);
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp.clicked()
}

/// A label row, then the field row under it (16, 5.5 apart, 32 high); the field row's rect.
fn labelled(ui: &mut Ui, labels: &[(f32, &str, Option<&str>)]) -> Rect {
    let r = row(ui, LABEL_ROW);
    for (x, s, t) in labels { label(ui, *x, r.center().y, s, *t); }
    space(ui, LABEL_GAP);
    row(ui, FIELD)
}

// ------------------------------------------------------------------------------------------------ the page

/// A bordered card that folds (kit::card's, as the original draws this page's): « Title ⌄ » 27.5 under its top, its
/// help under it only while open, `content` while open, `pad` under it (16 folded).
fn card(ui: &mut Ui, x: f32, id: Id, title: &str, help: &str, open_default: bool, pad: f32, content: impl FnOnce(&mut Ui, f32)) {
    let top = ui.cursor().top();
    let fold_id = id.with("open");
    let mut open = ui.ctx().data(|d| d.get_temp::<bool>(fold_id).unwrap_or(open_default));
    let edge = ui.painter().add(egui::Shape::Noop);
    space(ui, 16.5);
    let r = row(ui, 20.0);
    let ix = x + 24.0;
    let t = text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, title, bold(kit::SECTION), TEXT);
    let c = text(ui, pos2(t.right() + 13.0, r.center().y + 0.5), Align2::CENTER_CENTER,
        &(if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT }).to_string(), lucide(13.0), MUTED);
    let resp = ui.interact(t.union(c).expand(3.0), id.with("fold"), Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { open = !open; ui.ctx().data_mut(|d| d.insert_temp(fold_id, open)); }
    space(ui, -0.5);
    if open {
        if !help.is_empty() {
            space(ui, 5.0);
            let r = row(ui, 17.0);
            text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, help, body(BODY), MUTED);
        }
        content(ui, ix);
    }
    space(ui, if open { pad } else { 16.0 });
    let rect = Rect::from_min_max(pos2(x, top), pos2(x + WIDE, ui.cursor().top()));
    ui.painter().set(edge, egui::Shape::rect_stroke(rect, 10, Stroke::new(1.0, kit::CARD_EDGE), StrokeKind::Inside));
}

/// Draws the page.
pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    kit::page(ui, "web-deployment-scroll", |ui, _card, x| content(app, ui, x));
}

fn content(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    kit::header(ui, x, "Web Deployment", &[(icon::PLAY, "Tutorial", TUTORIAL), (icon::BOOK_OPEN, "Docs", DOCS)], "Deploy your app to the web.");
    if web_enabled(&app.project) {
        publish_card(app, ui, x);
        space(ui, 17.0);
    } else {
        space(ui, 17.5);
        kit::banner(ui, x, kit::Banner::Warning, "Enable web support before publishing.", "", Id::new("web-enable-banner"));
        space(ui, 13.0);
        let r = row(ui, FIELD);
        if kit::button(ui, Rect::from_min_size(pos2(x, r.top()), vec2(175.0, FIELD)), '\0', "Open platform settings", Id::new("web-open-platforms")).clicked() {
            kit::open_section(app, "Platforms");
        }
        space(ui, 24.5);
    }
    card(ui, x, Id::new("web-card-site"), "Site", "Host your web app with FullApp and test it easily.", true, 24.5, |ui, ix| site(app, ui, ix));
    space(ui, 15.5);
    card(ui, x, Id::new("web-card-branding"), "Branding", "How your site looks in browser tabs, on mobile devices, and in social share links.", true, 24.0, |ui, ix| branding(app, ui, ix));
    space(ui, 16.5);
    card(ui, x, Id::new("web-card-options"), "Options", "", true, 22.5, |ui, ix| options(app, ui, ix));
    space(ui, 16.5);
    card(ui, x, Id::new("web-card-build"), "Build", "", true, 24.0, |ui, ix| build(app, ui, ix));
    space(ui, 16.5);
    card(ui, x, Id::new("web-card-headers"), "Custom Headers", "Code that will appear inside the <head> tag of your published website.", false, 22.5, |ui, ix| headers(app, ui, ix));
    space(ui, 16.5);
    card(ui, x, Id::new("web-card-domain"), "Custom Domain", "Use your own domain for your web app to build your brand and create a seamless experience.", true, 25.0, |ui, ix| domain(app, ui, ix));
    space(ui, 16.5);
    card(ui, x, Id::new("web-card-history"), "Deployment History", "", false, 23.5, |ui, ix| {
        space(ui, 19.5);
        let r = row(ui, 17.0);
        text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, "No deployments yet.", body(BODY), MUTED);
    });
    // The original leaves room under the last card (its scroll stops 129 under it).
    space(ui, 129.5);
}

/// Web on in Platforms (82-web-on-page-haut): the « Publish » card, in place of the banner — what Publish does, the
/// state (« Not published yet. ») and Publish on the right (the hosting is an online service this build can't call:
/// Publish says so).
fn publish_card(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    space(ui, 17.5);
    let top = ui.cursor().top();
    space(ui, 18.0);
    let r = row(ui, 20.0);
    let ix = x + 24.0;
    text(ui, pos2(ix + 1.0, r.center().y), Align2::LEFT_CENTER, "Publish", kit::semibold(kit::SECTION), TEXT);
    let button = Rect::from_min_size(pos2(x + WIDE - 17.0 - 76.5, top + 22.0), vec2(76.5, FIELD));
    if filled(ui, button, '\0', "Publish", Id::new("web-publish")) {
        app.toast("Publishing to FullApp hosting needs a FullApp account: download the code (web/) and host it on your own server.".to_string());
    }
    space(ui, 4.0);
    let r = row(ui, 17.0);
    let sub = subdomain(&app.project);
    text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, &format!("Publish to make your web app live at {sub}{HOST_SUFFIX}."), body(BODY), MUTED);
    space(ui, 14.0);
    let r = row(ui, 17.0);
    text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, "Not published yet.", body(BODY), MUTED);
    space(ui, 17.5);
    let rect = Rect::from_min_max(pos2(x, top), pos2(x + WIDE, ui.cursor().top()));
    ui.painter().rect_stroke(rect, 10, Stroke::new(1.0, kit::CARD_EDGE), StrokeKind::Inside);
}

fn site(app: &mut FlowApp, ui: &mut Ui, ix: f32) {
    let p = app.project.scope();
    space(ui, 22.0);
    let r = labelled(ui, &[(ix, "Site URL", Some(TIP_SITE_URL)), (ix + HALF + 16.0, "SEO Title", Some(TIP_SEO_TITLE))]);
    // Site URL: checked as it is typed (the cursor turns red, no message), kept when left valid.
    let id = Id::new(setting::web::SUBDOMAIN.name());
    let saved = subdomain(p);
    let shown = kit::draft(ui, id, &saved);
    let valid = subdomain_valid(&shown);
    let rect = Rect::from_min_size(pos2(ix, r.top()), vec2(HALF, FIELD));
    let suffix = ui.painter().layout_no_wrap(HOST_SUFFIX.to_string(), body(BODY), TEXT);
    let look = Look { ring: valid, cursor: (!valid).then_some(ERROR_TEXT), right: 10.0 + 22.0 + suffix.size().x + 4.0, ..Look::default() };
    let e = field(ui, rect, id, &saved, "", subdomain_char, look);
    if (e.left || e.enter) && subdomain_valid(&e.text) && e.text != saved { put(p, &setting::web::SUBDOMAIN, e.text.clone()); }
    ui.painter().galley(pos2(rect.right() - 29.0 - suffix.size().x, rect.center().y - suffix.size().y / 2.0), suffix, TEXT);
    if icon_button(ui, pos2(rect.right() - 14.5, rect.center().y), icon::COPY, 14.0, Id::new("web-copy-url"), "Copy URL", 26.0) {
        ui.ctx().copy_text(format!("{}{HOST_SUFFIX}", subdomain(p)));
    }
    text_setting(ui, p, Rect::from_min_size(pos2(ix + HALF + 16.0, r.top()), vec2(HALF, FIELD)), &setting::web::SEO_TITLE, "", Look::default());
    space(ui, 17.5);
    let r = labelled(ui, &[(ix, "Page Title", Some(TIP_PAGE_TITLE))]);
    text_setting(ui, p, Rect::from_min_size(pos2(ix, r.top()), vec2(HALF, FIELD)), &setting::web::TITLE, "", Look::default());
    space(ui, 17.5);
    let r = row(ui, LABEL_ROW);
    label(ui, ix, r.center().y, "Site Description", Some(TIP_DESCRIPTION));
    space(ui, LABEL_GAP);
    multiline_setting(ui, p, ix, ix + 2.0 * HALF + 16.0, &setting::web::DESCRIPTION, "", false, 5000);
}

fn branding(app: &mut FlowApp, ui: &mut Ui, ix: f32) {
    space(ui, 23.0);
    let r = labelled(ui, &[(ix, "Favicon", Some(TIP_FAVICON)), (ix + STEP3, "Status Bar Color", Some(TIP_STATUS_BAR)), (ix + 2.0 * STEP3, "Social Share Image", Some(TIP_SOCIAL_IMAGE))]);
    picker::asset_field(app, ui, Rect::from_min_size(pos2(ix, r.top()), vec2(284.0, FIELD)), &setting::assets::FAVICON, false, &["png", "ico", "svg"]);
    picker::color_field(app, ui, Rect::from_min_size(pos2(ix + STEP3, r.top()), vec2(THIRD, FIELD)));
    picker::asset_field(app, ui, Rect::from_min_size(pos2(ix + 2.0 * STEP3, r.top()), vec2(284.0, FIELD)), &setting::web::SOCIAL_IMAGE, true, &["png", "jpg", "jpeg", "webp"]);
}

fn options(app: &mut FlowApp, ui: &mut Ui, ix: f32) {
    let p = app.project.scope();
    space(ui, 21.0);
    let r = row(ui, 30.0);
    switch_setting(ui, p, ix, r.center().y, &setting::web::INDIVIDUAL_TITLES, "Individual Page Titles", false, Some(TIP_PAGE_TITLES));
    switch_setting(ui, p, ix + STEP3, r.center().y, &setting::web::WATERMARK, "Show Watermark", true, Some(TIP_WATERMARK));
    switch_setting(ui, p, ix + 2.0 * STEP3, r.center().y, &setting::web::SHOWCASING, "Allow Showcasing", false, Some(TIP_SHOWCASING));
    space(ui, 18.0);
    let r = row(ui, 30.0);
    switch_setting(ui, p, ix, r.center().y, &setting::web::INDEXING, "Allow Search Engine Indexing", false, Some(TIP_INDEXING));
    switch_setting(ui, p, ix + STEP3, r.center().y, &setting::web::PWA, "Enable PWA (progressive web app)", false, Some(TIP_PWA));
    space(ui, 26.0);
    if flag(p, &setting::web::PWA, false) {
        let r = row(ui, LABEL_ROW);
        label(ui, ix, r.center().y, "Web Orientation", Some(TIP_ORIENTATION));
        space(ui, LABEL_GAP);
        let r = row(ui, FIELD);
        let current = ORIENTATIONS.iter().position(|o| *o == orientation(p));
        if let Some(i) = kit::select(ui, Rect::from_min_size(pos2(ix, r.top()), vec2(240.0, FIELD)), Id::new(setting::web::ORIENTATION.name()), current, ORIENTATIONS, "") {
            put(p, &setting::web::ORIENTATION, ORIENTATIONS[i]);
        }
        space(ui, 26.0);
    }
    let r = labelled(ui, &[(ix, "URL Strategy", Some(TIP_URL_STRATEGY))]);
    let current = URL_STRATEGIES.iter().position(|o| *o == url_strategy_choice(p));
    if let Some(i) = kit::select(ui, Rect::from_min_size(pos2(ix, r.top()), vec2(240.0, FIELD)), Id::new(setting::web::URL_STRATEGY.name()), current, URL_STRATEGIES, "") {
        put(p, &setting::web::URL_STRATEGY, url_strategy_value(URL_STRATEGIES[i]));
    }
}

fn build(app: &mut FlowApp, ui: &mut Ui, ix: f32) {
    let p = app.project.scope();
    space(ui, 21.0);
    let r = labelled(ui, &[(ix, "CORS Proxy for Images (Optional)", Some(TIP_CORS))]);
    let current = CORS.iter().position(|o| *o == cors(p));
    if let Some(i) = kit::select(ui, Rect::from_min_size(pos2(ix, r.top()), vec2(330.0, FIELD)), Id::new(setting::web::CORS_PROXY.name()), current, CORS, "") {
        put(p, &setting::web::CORS_PROXY, CORS[i]);
    }
    match cors(p) {
        "Deploy with Firebase" => {
            space(ui, 12.5);
            let r = row(ui, FIELD);
            // « • Not deployed », then Deploy (the proxy's Cloud Function: FullApp can't deploy it without a Firebase
            // account, the button says why).
            let pill = Rect::from_min_size(pos2(ix, r.center().y - 9.5), vec2(107.0, 19.0));
            ui.painter().rect(pill, 9.5, PILL_FILL, Stroke::new(1.0, PILL_EDGE), StrokeKind::Inside);
            ui.painter().circle_filled(pos2(pill.left() + 11.5, pill.center().y), 2.5, PILL_TEXT);
            text(ui, pos2(pill.left() + 20.0, pill.center().y), Align2::LEFT_CENTER, "Not deployed", body(NOTE), PILL_TEXT);
            if filled(ui, Rect::from_min_size(pos2(ix + 118.5, r.top()), vec2(96.0, FIELD)), icon::ROCKET, "Deploy", Id::new("web-deploy-proxy")) {
                app.toast("Deploying the CORS proxy needs your Firebase project's credentials: choose Custom Proxy URL to use your own proxy.".to_string());
            }
            space(ui, 26.5);
        }
        "Custom Proxy URL" => {
            space(ui, 17.5);
            let r = labelled(ui, &[(ix, "Custom Proxy URL", None)]);
            text_setting(ui, p, Rect::from_min_size(pos2(ix, r.top()), vec2(330.0, FIELD)), &setting::web::CORS_PROXY_URL, "", Look::default());
            space(ui, 26.5);
        }
        _ => space(ui, 26.5),
    }
    let p = app.project.scope();
    let r = row(ui, 30.0);
    switch_setting(ui, p, ix, r.center().y, &setting::web::EMOJI, "Import Emoji Library", true, Some(TIP_EMOJI));
    space(ui, 10.0);
    let r = row(ui, 30.0);
    switch_setting(ui, p, ix, r.center().y, &setting::web::BUNDLE_CANVASKIT, "Bundle CanvasKit for Offline Use", false, Some(TIP_CANVASKIT));
    if flag(p, &setting::web::BUNDLE_CANVASKIT, false) {
        space(ui, 9.0);
        let r = labelled(ui, &[(ix, "CanvasKit Base URL", None)]);
        let saved = canvaskit_url(p);
        let e = field(ui, Rect::from_min_size(pos2(ix, r.top()), vec2(330.0, FIELD)), Id::new(setting::web::CANVASKIT_BASE_URL.name()), &saved, "", kit::any, Look::default());
        if e.changed { put(p, &setting::web::CANVASKIT_BASE_URL, e.text); }
        space(ui, 15.0);
    } else {
        space(ui, 10.0);
    }
    let r = row(ui, 30.0);
    switch_setting(ui, p, ix, r.center().y, &setting::web::WASM, "Use WASM (beta)", false, Some(TIP_WASM));
}

fn headers(app: &mut FlowApp, ui: &mut Ui, ix: f32) {
    space(ui, 21.0);
    kit::banner(ui, ix, kit::Banner::Warning, "Malformed header code may cause errors or break other headers when published.", "", Id::new("web-headers-banner"));
    space(ui, 14.0);
    multiline_setting(ui, app.project.scope(), ix, ix + WIDE - 48.0, &setting::web::CUSTOM_HEADERS, "e.g. <meta name=\"author\" content=\"...\">...", true, 100_000);
}

/// The domain field's state this session: edited, and emptied (« Domain name cannot be empty. » stays then).
fn domain_touched(ui: &Ui) -> bool { ui.ctx().data(|d| d.get_temp::<bool>(Id::new("web-domain-touched")).unwrap_or(false)) }

fn domain(app: &mut FlowApp, ui: &mut Ui, ix: f32) {
    space(ui, 20.5);
    // « 🎁 Your plan comes with one free custom domain. Connect yours below.  Learn more »
    let r = row(ui, 40.0);
    let msg = ui.painter().layout_no_wrap("Your plan comes with one free custom domain. Connect yours below.".into(), body(BODY), TEXT);
    let more = ui.painter().layout_no_wrap("Learn more".into(), body(BODY), LINK);
    let w = 39.0 + msg.size().x + 9.0 + more.size().x + 11.0;
    let banner = Rect::from_min_size(pos2(ix, r.top()), vec2(w, 40.0));
    ui.painter().rect(banner, 6, INFO_FILL, Stroke::new(1.0, INFO_EDGE), StrokeKind::Inside);
    ui.painter().text(pos2(ix + 20.5, banner.center().y), Align2::CENTER_CENTER, '\u{e0e1}'.to_string(), lucide(14.0), LINK);
    let mx = ix + 39.0;
    ui.painter().galley(pos2(mx, banner.center().y - msg.size().y / 2.0), msg.clone(), TEXT);
    let lr = Rect::from_min_size(pos2(mx + msg.size().x + 9.0, banner.center().y - more.size().y / 2.0), more.size());
    let resp = ui.interact(lr.expand(2.0), Id::new("web-domain-learn-more"), Sense::click());
    ui.painter().galley(lr.min, more, LINK);
    if resp.hovered() {
        ui.painter().hline(lr.x_range(), lr.bottom() - 1.5, Stroke::new(1.0, LINK));
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.clicked() { ui.ctx().open_url(egui::OpenUrl::new_tab(DOMAIN_DOCS)); }
    space(ui, 18.5);
    let p = app.project.scope();
    let r = labelled(ui, &[(ix, "Custom Domain URL", None)]);
    let id = Id::new(setting::web::DOMAIN.name());
    let saved = get(p, &setting::web::DOMAIN, "");
    let rect = Rect::from_min_size(pos2(ix, r.top()), vec2(467.0, FIELD));
    let e = field(ui, rect, id, &saved, "example.com", kit::any, Look::default());
    if e.changed {
        let v = e.text.trim().to_string();
        if v.is_empty() { ui.ctx().data_mut(|d| d.insert_temp(Id::new("web-domain-touched"), true)); }
        put(p, &setting::web::DOMAIN, v);
    }
    let connect = filled(ui, Rect::from_min_size(pos2(ix + 476.0, r.top()), vec2(84.0, FIELD)), '\0', "Connect", Id::new("web-domain-connect"));
    let domain = get(p, &setting::web::DOMAIN, "");
    if connect {
        if domain.is_empty() { ui.ctx().data_mut(|d| d.insert_temp(Id::new("web-domain-touched"), true)); }
        else if domain_valid(&domain) {
            app.toast(format!("Connecting {domain} to FullApp hosting needs a FullApp account: point its DNS records at your own host."));
        }
    }
    let p = app.project.scope();
    let message = if domain.is_empty() { domain_touched(ui).then_some(EMPTY_DOMAIN) } else if !domain_valid(&domain) { Some(INVALID_DOMAIN) } else { None };
    if let Some(m) = message {
        let r = row(ui, 21.5);
        text(ui, pos2(ix, r.top() + 13.5), Align2::LEFT_CENTER, m, body(NOTE), ERROR_TEXT);
    }
    if !domain.is_empty() {
        space(ui, if message.is_some() { 13.5 } else { 14.5 });
        let r = row(ui, 30.0);
        let www = flag(p, &setting::web::INCLUDE_WWW, true);
        if let Some(v) = switch_cell(ui, ix, r.center().y, setting::web::INCLUDE_WWW.name(), &format!("Also www.{domain}"), www, None) { put(p, &setting::web::INCLUDE_WWW, v.to_string()); }
        dns(ui, p, ix, &domain);
        space(ui, 25.0);
    } else {
        space(ui, 23.5);
    }
    let r = row(ui, 1.0);
    ui.painter().hline(ix..=ix + WIDE - 48.0, r.center().y, Stroke::new(1.0, RULE));
    space(ui, 16.5);
    let r = row(ui, FIELD);
    let a = text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, "0/1", bold(BODY), TEXT);
    let b = text(ui, pos2(a.right() + 4.0, r.center().y), Align2::LEFT_CENTER, "Team domains used", body(BODY), MUTED);
    // Buying a domain for the team is FullApp's account service (not in this build): the button does nothing more.
    kit::button(ui, Rect::from_min_size(pos2(b.right() + 11.0, r.top()), vec2(152.0, FIELD)), '\0', "Add Team Domains", Id::new("web-team-domains"));
    space(ui, 9.0);
    let r = row(ui, 17.0);
    text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, "Add custom domains to your plan to connect them.", body(BODY), MUTED);
}

/// « Set up DNS »: what to do, then the records in a table (Name, Type, Value and a copy button per row).
fn dns(ui: &mut Ui, p: &crate::model::Project, ix: f32, domain: &str) {
    space(ui, 25.0);
    let r = row(ui, 18.0);
    text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, "Set up DNS", bold(BODY), TEXT);
    space(ui, 4.0);
    let para = "In the admin console of your domain registrar (where you bought your domain), create the records below. Make sure there are no other A or AAAA records for these names.";
    let lines = wrap(ui, para, &body(BODY), WIDE - 48.0);
    let r = row(ui, lines.len() as f32 * 19.0);
    for (i, l) in lines.iter().enumerate() {
        text(ui, pos2(ix, r.top() + 9.5 + i as f32 * 19.0), Align2::LEFT_CENTER, l, body(BODY), MUTED);
    }
    space(ui, 13.0);
    let records = dns_records(p, domain);
    let (cname, ctype, cvalue, ccopy) = (ix + 12.0, ix + 239.0, ix + 359.0, ix + 616.5);
    let value_width = ccopy - 16.0 - cvalue;
    let laid: Vec<Vec<String>> = records.iter().map(|(_, _, _, v)| wrap_at(ui, v, value_width)).collect();
    let heights: Vec<f32> = records.iter().zip(&laid).map(|((n, _, _, _), v)| if !n.is_empty() || v.len() > 1 { 53.0 } else { 40.0 }).collect();
    let total = 33.0 + heights.iter().sum::<f32>();
    let r = row(ui, total);
    let table = Rect::from_min_size(pos2(ix, r.top()), vec2(640.0, total));
    let painter = ui.painter().clone();
    painter.rect_stroke(table, 6, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
    let hy = table.top() + 16.5;
    for (x, h) in [(cname, "Name"), (ctype, "Type"), (cvalue, "Value")] {
        painter.text(pos2(x, hy), Align2::LEFT_CENTER, h, kit::semibold(NOTE), MUTED);
    }
    let mut y = table.top() + 33.0;
    for (i, ((name, full, kind, value), lines)) in records.iter().zip(&laid).enumerate() {
        painter.hline(table.left() + 1.0..=table.right() - 1.0, y, Stroke::new(1.0, FIELD_BORDER));
        let h = heights[i];
        let cy = y + h / 2.0;
        if name.is_empty() {
            painter.text(pos2(cname, cy), Align2::LEFT_CENTER, full, body(NOTE), MUTED);
        } else {
            painter.text(pos2(cname, cy - 9.0), Align2::LEFT_CENTER, name, body(BODY), TEXT);
            painter.text(pos2(cname, cy + 9.5), Align2::LEFT_CENTER, full, body(NOTE), MUTED);
        }
        painter.text(pos2(ctype, cy), Align2::LEFT_CENTER, *kind, body(BODY), TEXT);
        let top = cy - (lines.len() as f32 - 1.0) * 9.5;
        for (k, l) in lines.iter().enumerate() {
            painter.text(pos2(cvalue, top + k as f32 * 19.0), Align2::LEFT_CENTER, l, body(BODY), TEXT);
        }
        if icon_button(ui, pos2(ccopy, cy), icon::COPY, 14.0, Id::new(("web-dns-copy", i)), "Copy value", 29.0) {
            ui.ctx().copy_text(value.clone());
        }
        y += h;
    }
}

/// A value broken after a dash (or anywhere) to fit `width`, as the DNS table's Value column shows it.
fn wrap_at(ui: &Ui, s: &str, width: f32) -> Vec<String> {
    let w = |t: &str| ui.painter().layout_no_wrap(t.to_string(), body(BODY), TEXT).size().x;
    let mut out = vec![];
    let mut rest = s.to_string();
    while w(&rest) > width {
        let cut = rest.char_indices().filter(|(i, c)| *c == '-' && w(&rest[..i + 1]) <= width).map(|(i, _)| i + 1).last()
            .or_else(|| rest.char_indices().map(|(i, _)| i).filter(|i| *i > 0 && w(&rest[..*i]) <= width).last());
        let Some(cut) = cut else { break };
        out.push(rest[..cut].to_string());
        rest = rest[cut..].to_string();
    }
    out.push(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_is_off_by_default() {
        let p = crate::model::Project::blank("Blank");
        assert!(!web_enabled(&p));
        assert_eq!(setting::platform::WEB.get(&p), "false");
    }

    #[test]
    fn validations() {
        for ok in ["mytesta-nucgzd", "abc", "a1-b2"] { assert!(subdomain_valid(ok), "{ok}"); }
        for bad in ["", "A b", "-abc", "abc-", "a_b", "Mytesta"] { assert!(!subdomain_valid(bad), "{bad}"); }
        for ok in ["test.example", "www.my-site.com", "a.b.co"] { assert!(domain_valid(ok), "{ok}"); }
        for bad in ["abc", "", "a..com", "-a.com", "a.c", "a.123", "a b.com"] { assert!(!domain_valid(bad), "{bad}"); }
        for ok in ["#f1f4f8", "F1F4F8", "#abc", "#11223344"] { assert!(hex_valid(ok), "{ok}"); }
        for bad in ["", "#", "zzz", "#12345", "#f1f4fg"] { assert!(!hex_valid(bad), "{bad}"); }
        assert_eq!(normalize_hex("F1F4F8"), "#f1f4f8");
        assert_eq!(normalize_hex("#AbC"), "#aabbcc");
        assert_eq!(site_hint("My Shop 2!"), "my-shop-2");
        assert!("A b!".chars().filter(|c| subdomain_char(*c)).eq("A b".chars()));
    }

    #[test]
    fn defaults_are_the_originals() {
        let p = crate::model::project_from_template("Blank", "mytesta");
        assert_eq!(subdomain(&p), "mytesta");
        assert_eq!((status_bar_color(&p).as_str(), orientation(&p), url_strategy_choice(&p), cors(&p)), (STATUS_BAR_DEFAULT, "Portrait Primary", "Path (default)", "None"));
        assert!(flag(&p, &setting::web::WATERMARK, true) && flag(&p, &setting::web::EMOJI, true) && flag(&p, &setting::web::INCLUDE_WWW, true));
        assert!(!flag(&p, &setting::web::PWA, false) && !flag(&p, &setting::web::INDEXING, false) && !flag(&p, &setting::web::WASM, false));
        assert_eq!(canvaskit_url(&p), "/canvaskit/");
        assert!(issues(&p).is_empty());
    }

    #[test]
    fn dns_records_follow_also_www() {
        let mut p = crate::model::project_from_template("Blank", "mytesta");
        setting::web::SUBDOMAIN.set(&mut p, "mytesta-nucgzd");
        let r = dns_records(&p, "abc");
        assert_eq!(r[0], (String::new(), "abc".to_string(), "A", DNS_IP.to_string()));
        assert_eq!(r[1], ("www".to_string(), "www.abc".to_string(), "CNAME", "mytesta-nucgzd.custom-domain-proxy.flutterflow.app".to_string()));
        setting::web::INCLUDE_WWW.set(&mut p, false);
        assert_eq!(dns_records(&p, "abc")[1], ("_flutterflow".to_string(), "_flutterflow.abc".to_string(), "TXT", "mytesta-nucgzd".to_string()));
    }

    #[test]
    fn settings_are_kept_per_environment() {
        let mut p = crate::model::project_from_template("Blank", "mytesta");
        put(&mut p, &setting::web::DOMAIN, "prod.example.com");
        crate::dev_environment::add_environment(&mut p, "Staging");
        p.current_env = "Staging".into();
        assert_eq!(get(&p, &setting::web::DOMAIN, ""), "");
        put(&mut p, &setting::web::DOMAIN, "staging.example.com");
        p.current_env = "Production".into();
        assert_eq!(get(&p, &setting::web::DOMAIN, ""), "prod.example.com");
    }
}

#[cfg(test)]
mod ui_tests {
    use crate::settings_parity::{parse_state, render};

    fn texts(state: serde_json::Value) -> String {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/web-deployment");
        let state = parse_state(&state).unwrap();
        let file = render(&state, &dir).unwrap();
        std::fs::read_to_string(file.with_extension("txt")).unwrap()
    }
    fn state(capture: &str, settings: serde_json::Value, steps: serde_json::Value) -> serde_json::Value {
        let mut s = serde_json::json!({"platform.web": "false", "web.subdomain": "mytesta-nucgzd"});
        for (k, v) in settings.as_object().unwrap() { s[k] = v.clone(); }
        serde_json::json!({"capture": capture, "section": "Web Deployment", "settings": s, "steps": steps})
    }

    #[test]
    fn web_off_shows_the_banner_and_every_card() {
        let t = texts(state("top", serde_json::json!({}), serde_json::json!([])));
        for s in ["\tEnable web support before publishing.", "\tOpen platform settings", "\tSite", "\tmytesta-nucgzd", "\t.flutterflow.app", "\tBranding", "\t#f1f4f8", "\tOptions", "\tURL Strategy", "\tPath (default)"] {
            assert!(t.contains(s), "{s}\n{t}");
        }
        let t = texts(state("on", serde_json::json!({"platform.web": "true"}), serde_json::json!([])));
        assert!(!t.contains("Enable web support") && t.contains("\tNot published yet.") && t.contains("\tPublish to make your web app live at mytesta-nucgzd.flutterflow.app."), "{t}");
    }

    #[test]
    fn the_domain_says_what_is_wrong_and_shows_its_records() {
        let t = texts(state("abc", serde_json::json!({}), serde_json::json!([{"scroll": -2000}, {"click": "example.com"}, {"type": "abc"}, {"scroll": -2000}])));
        assert!(t.contains(super::INVALID_DOMAIN) && t.contains("\tAlso www.abc") && t.contains("\tCNAME") && t.contains("\t34.136.28.237"), "{t}");
        let t = texts(state("empty", serde_json::json!({}), serde_json::json!([{"scroll": -2000}, {"click": "example.com"}, {"type": "a"}, {"key": "Backspace"}, {"blur": true}])));
        assert!(t.contains(super::EMPTY_DOMAIN) && !t.contains("Set up DNS"), "{t}");
        let t = texts(state("txt", serde_json::json!({"web.domain": "test.example", "web.include_www": "false"}), serde_json::json!([{"scroll": -2000}])));
        assert!(t.contains("\tTXT") && t.contains("\t_flutterflow.test.example") && !t.contains(super::INVALID_DOMAIN), "{t}");
    }

    #[test]
    fn revealed_fields_follow_their_switches() {
        let t = texts(state("pwa", serde_json::json!({"web.pwa": "true"}), serde_json::json!([{"scroll": -400}])));
        assert!(t.contains("\tWeb Orientation") && t.contains("\tPortrait Primary"), "{t}");
        let t = texts(state("ck", serde_json::json!({"web.bundle_canvaskit": "true", "web.cors_proxy": "Custom Proxy URL"}), serde_json::json!([{"scroll": -900}])));
        assert!(t.contains("\tCanvasKit Base URL") && t.contains("\t/canvaskit/") && t.contains("\tCustom Proxy URL"), "{t}");
        let t = texts(state("fb", serde_json::json!({"web.cors_proxy": "Deploy with Firebase"}), serde_json::json!([{"scroll": -900}])));
        assert!(t.contains("\tNot deployed") && t.contains("\tDeploy"), "{t}");
    }

    #[test]
    fn an_invalid_site_url_is_dropped_when_left() {
        let t = texts(state("site", serde_json::json!({}), serde_json::json!([{"click": "mytesta-nucgzd", "dx": 120}, {"key": "End"}, {"key": "Backspace", "times": 14}, {"type": "A b!"}, {"blur": true}])));
        assert!(t.contains("\tmytesta-nucgzd") && !t.contains("\tA b"), "{t}");
        let t = texts(state("site2", serde_json::json!({}), serde_json::json!([{"click": "mytesta-nucgzd", "dx": 120}, {"key": "End"}, {"key": "Backspace", "times": 14}, {"type": "shop-2"}, {"blur": true}])));
        assert!(t.contains("\tshop-2"), "{t}");
    }
}
