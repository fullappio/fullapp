//! APP SETTINGS › Web Deployment as FlutterFlow Studio 7.2.44 draws it, measured on its captures
//! (evidence/settings-parite-20261121/flutterflow/03-app-settings/05-web-deployment, 1600×1000): the banner when Web is
//! off in Platforms, then seven bordered cards that fold (Site, Branding, Options, Build, Custom Headers, Custom Domain,
//! Deployment History), every label's tooltip, the fields' validation and the parts they reveal.
//!
//! The settings are the project's (`project.settings`, per environment as every deployment setting:
//! `dev_environment::connection`); their effect on the exported code is in `web_deployment_export.rs`
//! (web/index.html, web/manifest.json, web/flutter_bootstrap.js, the URL strategy in main.dart, the pages' titles and
//! the images' CORS proxy). The colour picker and the asset list are in `web_deployment_picker.rs`.
use crate::core::project_setting as setting;
use ecolor::Color32;

pub mod export;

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
pub const CANVASKIT_DEFAULT: &str = crate::setting::platform_settings::CANVASKIT_BASE_URL;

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
pub const INFO_FILL: Color32 = Color32::from_rgb(0x1C, 0x1E, 0x28);
pub const INFO_EDGE: Color32 = Color32::from_rgb(0x34, 0x33, 0x5B);
pub const LINK: Color32 = Color32::from_rgb(0x7F, 0x75, 0xF9);
pub const PILL_FILL: Color32 = Color32::from_rgb(0x25, 0x1E, 0x20);
pub const PILL_EDGE: Color32 = Color32::from_rgb(0x53, 0x2F, 0x2E);
pub const PILL_TEXT: Color32 = Color32::from_rgb(0xD6, 0x61, 0x53);
pub const RULE: Color32 = Color32::from_rgb(0x23, 0x27, 0x2D);

/// The card's inner columns: two of 480 (Site), three of 320 (Branding, Options), 16 apart.
pub const HALF: f32 = 480.0;
pub const THIRD: f32 = 320.0;
pub const STEP3: f32 = 336.0;
pub const LABEL_ROW: f32 = 16.0;
pub const LABEL_GAP: f32 = 5.5;
pub const FIELD: f32 = 32.0;
pub const LINE: f32 = 16.0;

// ------------------------------------------------------------------------------------------------ the settings

/// The settings Web Deployment shares with Platforms › Advanced Web Settings: one value for the project, whatever the
/// environment (crate::setting::platform_settings reads them).
pub fn platform_shared(field: &setting::Key) -> bool {
    [setting::web::URL_STRATEGY.name(), setting::web::CORS_PROXY.name(), setting::web::CORS_PROXY_URL.name(), setting::web::EMOJI.name(),
        setting::web::BUNDLE_CANVASKIT.name(), setting::web::CANVASKIT_BASE_URL.name(), setting::web::WASM.name()].contains(&field.name())
}
/// A Web Deployment setting's key in the current environment (Production: the field itself); the ones shared with
/// Platforms are the project's.
pub fn key(p: &crate::core::model::Project, field: &setting::Key) -> setting::Key {
    if platform_shared(field) { field.clone() } else { crate::setting::project_setup::environment::model::connection(p, field) }
}
pub fn get(p: &crate::core::model::Project, field: &setting::Key, default: &str) -> String { key(p, field).or(p, default) }
pub fn flag(p: &crate::core::model::Project, field: &setting::Key, default: bool) -> bool { get(p, field, if default { "true" } else { "false" }) == "true" }
pub fn put(p: &mut crate::core::model::Project, field: &setting::Key, value: impl Into<String>) { key(p, field).set(p, value); }

/// Web is on in Platforms (`platform.web`, on in a new project; the test project has it off, as mytesta).
pub fn web_enabled(p: &crate::core::model::Project) -> bool { setting::platform::WEB.on(p) }

/// The site's sub-domain: the one set, else the project's name in lower case with dashes (« My Shop » → my-shop).
pub fn subdomain(p: &crate::core::model::Project) -> String {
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
pub fn subdomain_char(c: char) -> bool { c.is_ascii_alphanumeric() || c == ' ' || c == '-' }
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
pub fn hex_char(c: char) -> bool { c.is_ascii_hexdigit() || c == '#' }
/// The colour kept, as `#rrggbb` in lower case (« F1F4F8 » → « #f1f4f8 »).
pub fn normalize_hex(s: &str) -> String {
    let h = s.trim().trim_start_matches('#').to_ascii_lowercase();
    let h: String = if h.len() == 3 { h.chars().flat_map(|c| [c, c]).collect() } else { h };
    format!("#{h}")
}

pub fn status_bar_color(p: &crate::core::model::Project) -> String { get(p, &setting::web::STATUS_BAR_COLOR, STATUS_BAR_DEFAULT) }
pub fn orientation(p: &crate::core::model::Project) -> &'static str {
    let v = get(p, &setting::web::ORIENTATION, "Portrait Primary");
    ORIENTATIONS.iter().copied().find(|o| *o == v).unwrap_or("Portrait Primary")
}
/// URL Strategy as its list names it (`web.url_strategy` keeps Platforms' « path », « hash » or « none »).
pub fn url_strategy_choice(p: &crate::core::model::Project) -> &'static str { crate::setting::platform_settings::url_strategy_label(p) }
/// The value `web.url_strategy` keeps for a choice of the list.
pub fn url_strategy_value(label: &str) -> &'static str { match label { "Hash" => "hash", "Don't update URL" => "none", _ => "path" } }
/// CORS Proxy for Images (an older project's « CanvasKit CORS Proxy » reads as None).
pub fn cors(p: &crate::core::model::Project) -> &'static str {
    let v = get(p, &setting::web::CORS_PROXY, "None");
    CORS.iter().copied().find(|o| *o == v).unwrap_or("None")
}
pub fn canvaskit_url(p: &crate::core::model::Project) -> String { get(p, &setting::web::CANVASKIT_BASE_URL, CANVASKIT_DEFAULT) }

/// The problems the original's issues panel lists for this page: none, whatever the settings (72-panneau-problemes:
/// « No errors », Web off included).
pub fn issues(_p: &crate::core::model::Project) -> Vec<(u8, String)> { vec![] }

// ------------------------------------------------------------------------------------------------ tooltips

#[derive(Clone, Copy)]
pub enum Place { Above, /// Its top this far under the target's centre (the small tips of the icons).
    Below(f32) }
/// A multi-line field's height: 32 for one row, else its rows 16 apart and 4 above and under them (65: three rows, 56).
pub fn multiline_height(rows: usize) -> f32 { (rows as f32 * LINE + 8.0).max(FIELD) }
