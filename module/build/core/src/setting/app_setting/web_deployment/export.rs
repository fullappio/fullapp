//! What Web Deployment's settings change in the exported app, as FlutterFlow writes it (its downloaded code: web/
//! index.html with the Open Graph tags, robots and the status bar colour; web/flutter_bootstrap.js with
//! `useColorEmoji`; `usePathUrlStrategy()` in main.dart):
//!
//! - web/index.html (`index_html`, after `platform_scaffold::web_index`): the site description's default, the
//!   manifest's link only with PWA on;
//! - web/manifest.json (`export_files`, PWA on): the app's name, description, colours, orientation and the launcher icon;
//! - each page (`page_title`, Individual Page Titles): the page in a `Title` the browser tab shows.
//!
//! The Build card's settings (Import Emoji Library, Bundle CanvasKit and its base URL, Use WASM, CORS Proxy for Images)
//! and URL Strategy are the ones of Platforms › Advanced Web Settings (the same keys): their export is
//! `platform_settings` (web/flutter_bootstrap.js, `usePathUrlStrategy()` and flutter_web_plugins, `webImageUrl`).
//!
//! Show Watermark and Allow Showcasing only concern the hosting (as in the original's downloaded code: nothing).
use super::{flag, get, orientation, status_bar_color, web_enabled};
use crate::export::codegen::CodeFile;
use crate::core::model::Project;
use crate::core::project_setting as setting;

/// The scaffold's files the export writes itself (`platform_scaffold::files` leaves them out).
pub const EXPORTED: &[&str] = &["web/manifest.json"];
pub const BOOTSTRAP: &str = crate::setting::platform_settings::WEB_BOOTSTRAP;
pub const MANIFEST: &str = "web/manifest.json";
/// The description when Site Description is empty (its tooltip: « Defaults to 'Built with FullApp' »).
pub const DEFAULT_DESCRIPTION: &str = "Built with FullApp.";

fn json(s: &str) -> String { serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into()) }

/// The web files the export writes for these settings (Web on in Platforms).
pub fn export_files(p: &Project) -> Vec<CodeFile> {
    if !crate::setting::platform_settings::enabled(p).contains(&"web") { return vec![]; }
    let mut v = vec![];
    if flag(p, &setting::web::PWA, false) { v.push(CodeFile { path: MANIFEST.into(), text: manifest(p) }); }
    v
}

/// The app's name the browser shows (App Details' Display Name, else the project's name).
fn app_name(p: &Project) -> String { crate::setting::general::app_details::display_name(p) }
fn description(p: &Project) -> String {
    let d = get(p, &setting::web::DESCRIPTION, "");
    if d.trim().is_empty() { DEFAULT_DESCRIPTION.into() } else { d.trim().to_string() }
}
/// The manifest's orientation (the Web App Manifest's words: « Portrait Primary » → portrait-primary).
pub fn manifest_orientation(p: &Project) -> String { orientation(p).to_lowercase().replace(' ', "-") }

/// web/manifest.json: the installed app's name, description, colours, orientation and icons (the launcher icon of App
/// Assets when there is one, at its own size; else Flutter's).
pub fn manifest(p: &Project) -> String {
    let name = app_name(p);
    let color = Some(status_bar_color(p)).filter(|c| super::hex_valid(c)).map(|c| super::normalize_hex(&c)).unwrap_or_else(|| "#ffffff".into());
    let launcher = setting::assets::LAUNCHER_ICON.get(p);
    let icons = if launcher.trim().is_empty() {
        "        {\n            \"src\": \"icons/Icon-192.png\",\n            \"sizes\": \"192x192\",\n            \"type\": \"image/png\"\n        },\n        {\n            \"src\": \"icons/Icon-512.png\",\n            \"sizes\": \"512x512\",\n            \"type\": \"image/png\"\n        },\n        {\n            \"src\": \"icons/Icon-maskable-192.png\",\n            \"sizes\": \"192x192\",\n            \"type\": \"image/png\",\n            \"purpose\": \"maskable\"\n        },\n        {\n            \"src\": \"icons/Icon-maskable-512.png\",\n            \"sizes\": \"512x512\",\n            \"type\": \"image/png\",\n            \"purpose\": \"maskable\"\n        }\n".to_string()
    } else {
        let src = if crate::render::media::is_remote(&launcher) { launcher.clone() } else { format!("assets/{}", crate::render::media::export_path(&launcher)) };
        let sizes = image::image_dimensions(crate::render::media::local_path(&launcher)).map(|(w, h)| format!("{w}x{h}")).unwrap_or_else(|_| "1024x1024".into());
        let kind = if src.to_lowercase().ends_with(".jpg") || src.to_lowercase().ends_with(".jpeg") { "image/jpeg" } else { "image/png" };
        format!("        {{\n            \"src\": {src},\n            \"sizes\": \"{sizes}\",\n            \"type\": \"{kind}\"\n        }},\n        {{\n            \"src\": {src},\n            \"sizes\": \"{sizes}\",\n            \"type\": \"{kind}\",\n            \"purpose\": \"maskable\"\n        }}\n", src = json(&src))
    };
    format!("{{\n    \"name\": {name},\n    \"short_name\": {name},\n    \"start_url\": \".\",\n    \"display\": \"standalone\",\n    \"background_color\": \"{color}\",\n    \"theme_color\": \"{color}\",\n    \"description\": {desc},\n    \"orientation\": \"{orientation}\",\n    \"prefer_related_applications\": false,\n    \"icons\": [\n{icons}    ]\n}}\n",
        name = json(&name), desc = json(&description(p)), orientation = manifest_orientation(p))
}

/// web/index.html once `platform_scaffold::web_index` wrote it: the original's default description, the manifest only
/// for a PWA (without it the browser offers no install).
pub fn index_html(p: &Project, page: String) -> String {
    let mut page = page;
    if get(p, &setting::web::DESCRIPTION, "").trim().is_empty() {
        page = page.replace("content=\"A new Flutter project.\"", &format!("content=\"{DEFAULT_DESCRIPTION}\""));
    }
    if !flag(p, &setting::web::PWA, false) {
        page = page.replace("  <link rel=\"manifest\" href=\"manifest.json\">\n", "");
    }
    page
}

/// Individual Page Titles: the page's build returns its widget in a `Title` (the browser tab shows the page's name).
pub fn page_title(p: &Project, page: &crate::core::model::Page, text: String) -> String {
    if !web_enabled(p) || !flag(p, &setting::web::INDIVIDUAL_TITLES, false) { return text; }
    let open = "  Widget build(BuildContext context) {\n    return ";
    let Some(start) = text.find(open).map(|i| i + open.len()) else { return text };
    let Some(end) = text[start..].find(";\n  }\n").map(|i| start + i) else { return text };
    let mut t = text;
    t.insert(end, ')');
    t.insert_str(start, &format!("Title(\n      title: {},\n      color: Theme.of(context).colorScheme.primary.withAlpha(0xFF),\n      child: ", crate::localization::dart_string(&page.name)));
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(p: &Project, path: &str) -> String {
        crate::export::codegen::all_files(p).into_iter().find(|f| f.path == path).map(|f| f.text).unwrap_or_else(|| panic!("no {path}"))
    }

    #[test]
    fn a_blank_web_app_exports_the_originals_defaults() {
        let p = crate::core::model::project_from_template("Blank", "mytesta");
        let index = file(&p, crate::export::platform_scaffold::WEB_INDEX);
        assert!(index.contains("<meta name=\"description\" content=\"Built with FullApp.\">") && index.contains("content=\"noindex\""), "{index}");
        assert!(index.contains("content=\"#f1f4f8\"") || !index.contains("theme-color"), "{index}");
        assert!(!index.contains("rel=\"manifest\""), "no PWA, no manifest: {index}");
        assert!(!crate::export::codegen::all_files(&p).iter().any(|f| f.path == MANIFEST));
        let boot = file(&p, BOOTSTRAP);
        assert!(boot.contains("initializeEngine({useColorEmoji: true,})") && !boot.contains("canvasKitBaseUrl"), "{boot}");
        assert_eq!(crate::export::codegen::all_files(&p).iter().filter(|f| f.path == BOOTSTRAP).count(), 1, "one loader, Platforms' and Web Deployment's");
        let main = file(&p, "lib/main.dart");
        let (strategy, run) = (main.find("  usePathUrlStrategy();\n"), main.find("\n  runApp("));
        assert!(main.contains("import 'package:flutter_web_plugins/url_strategy.dart';\n") && strategy.is_some() && strategy < run, "{main}");
        assert!(file(&p, "pubspec.yaml").contains("  flutter_web_plugins:\n    sdk: flutter\n"));
        assert!(!file(&p, "lib/pages/home_page/home_page.dart").contains("Title("));
    }

    #[test]
    fn web_settings_reach_the_exported_code() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        for (k, v) in [(setting::platform::WEB, true), (setting::web::PWA, true), (setting::web::EMOJI, false), (setting::web::BUNDLE_CANVASKIT, true),
            (setting::web::WASM, true), (setting::web::INDIVIDUAL_TITLES, true)] { k.set(&mut p, v); }
        for (k, v) in [(setting::web::ORIENTATION, "Landscape Secondary"), (setting::web::STATUS_BAR_COLOR, "#123456"), (setting::web::DESCRIPTION, "Fresh \"food\""),
            (setting::web::CANVASKIT_BASE_URL, "/ck/"), (setting::web::URL_STRATEGY, "none")] { k.set(&mut p, v); }
        let manifest = file(&p, MANIFEST);
        let m: serde_json::Value = serde_json::from_str(&manifest).expect("valid JSON");
        assert_eq!((m["name"].as_str(), m["orientation"].as_str(), m["theme_color"].as_str(), m["description"].as_str()),
            (Some("mytesta"), Some("landscape-secondary"), Some("#123456"), Some("Fresh \"food\"")), "{manifest}");
        assert!(file(&p, crate::export::platform_scaffold::WEB_INDEX).contains("<link rel=\"manifest\" href=\"manifest.json\">"));
        let boot = file(&p, BOOTSTRAP);
        assert!(boot.contains("canvasKitBaseUrl: \"/ck/\"") && !boot.contains("useColorEmoji"), "{boot}");
        assert_eq!(crate::setting::platform_settings::web_build_args(&p), ["--wasm"]);
        let main = file(&p, "lib/main.dart");
        assert!(main.contains("setUrlStrategy(null);") && !main.contains("usePathUrlStrategy"), "{main}");
        let page = file(&p, "lib/pages/home_page/home_page.dart");
        assert!(page.contains("return Title(\n      title: 'HomePage',\n      color: Theme.of(context).colorScheme.primary.withAlpha(0xFF),\n      child: "), "{page}");
        setting::web::URL_STRATEGY.set(&mut p, "hash");
        let main = file(&p, "lib/main.dart");
        assert!(!main.contains("url_strategy.dart") && !file(&p, "pubspec.yaml").contains("flutter_web_plugins"), "{main}");
        // Web off in Platforms: none of it.
        setting::platform::WEB.set(&mut p, false);
        assert!(!crate::export::codegen::all_files(&p).iter().any(|f| f.path.starts_with("web/")));
        assert!(!file(&p, "lib/pages/home_page/home_page.dart").contains("Title("));
    }

    #[test]
    fn the_custom_proxy_wraps_network_images_on_the_web() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        p.pages[0].root.children.push(crate::core::model::Node::new(crate::core::model::Kind::Image).with(|n| *n.image_path_mut() = "https://a.b/c.png".into()));
        assert!(!file(&p, "lib/pages/home_page/home_page.dart").contains("webImageUrl("));
        setting::web::CORS_PROXY.set(&mut p, "Custom Proxy URL");
        setting::web::CORS_PROXY_URL.set(&mut p, "https://cors.example/?url=");
        let page = file(&p, "lib/pages/home_page/home_page.dart");
        assert!(page.contains("Image.network(webImageUrl('https://a.b/c.png')"), "{page}");
        // Deploy with Firebase stays direct until its proxy is deployed (« Not deployed »).
        setting::web::CORS_PROXY.set(&mut p, "Deploy with Firebase");
        assert!(!file(&p, "lib/pages/home_page/home_page.dart").contains("webImageUrl("));
    }

    #[test]
    fn every_web_setting_survives_saving() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        let keys: [&setting::Key; 24] = [&setting::web::SUBDOMAIN, &setting::web::SEO_TITLE, &setting::web::TITLE, &setting::web::DESCRIPTION, &setting::assets::FAVICON,
            &setting::web::STATUS_BAR_COLOR, &setting::web::SOCIAL_IMAGE, &setting::web::INDIVIDUAL_TITLES, &setting::web::INDEXING, &setting::web::WATERMARK,
            &setting::web::PWA, &setting::web::ORIENTATION, &setting::web::SHOWCASING, &setting::web::URL_STRATEGY, &setting::web::CORS_PROXY,
            &setting::web::CORS_PROXY_URL, &setting::web::EMOJI, &setting::web::BUNDLE_CANVASKIT, &setting::web::CANVASKIT_BASE_URL, &setting::web::WASM,
            &setting::web::CUSTOM_HEADERS, &setting::web::DOMAIN, &setting::web::INCLUDE_WWW, &setting::editor::RECENT_COLORS];
        for (i, k) in keys.iter().enumerate() { k.set(&mut p, format!("v{i}")); }
        let back = crate::core::model::project_from_json(&crate::core::model::project_to_json(&p)).unwrap();
        for k in keys { assert_eq!(k.raw(&back), k.raw(&p), "{}", k.name()); }
    }
}

/// The sample project of the Flutter check (`cargo test write_web_deployment_sample -- --ignored`): every setting that
/// changes the code, a network image through the proxy, two pages with their titles.
#[cfg(any(test, feature = "test-support"))]
pub fn sample() -> Project {
    use crate::core::model::*;
    let mut p = crate::core::model::project_from_template("Blank", "mytesta");
    let mut second = Page::new("SecondPage");
    second.root.children.push(Node::new(Kind::Image).with(|n| *n.image_path_mut() = "https://picsum.photos/seed/web/600".into()));
    p.pages.push(second);
    for (k, v) in [(setting::web::SUBDOMAIN, "mytesta-nucgzd"), (setting::web::SEO_TITLE, "Testa"), (setting::web::TITLE, "Testa <web>"), (setting::web::DESCRIPTION, "A \"test\" app"),
        (setting::web::STATUS_BAR_COLOR, "#123456"), (setting::web::ORIENTATION, "Landscape"), (setting::web::URL_STRATEGY, "path"), (setting::web::CORS_PROXY, "Custom Proxy URL"),
        (setting::web::CORS_PROXY_URL, "https://corsproxy.io/?url="), (setting::web::CANVASKIT_BASE_URL, "/canvaskit/"),
        (setting::web::CUSTOM_HEADERS, "<meta name=\"author\" content=\"FullApp\">"), (setting::web::DOMAIN, "test.example")] {
        k.set(&mut p, v);
    }
    for k in [setting::web::INDIVIDUAL_TITLES, setting::web::INDEXING, setting::web::PWA, setting::web::EMOJI, setting::web::BUNDLE_CANVASKIT, setting::web::WASM] {
        k.set(&mut p, true);
    }
    p
}

#[cfg(any(test, feature = "test-support"))]
#[test]
#[ignore = "writes the sample project for the Flutter build check (FULLAPP_SAMPLE_OUT=<file.json>)"]
fn write_web_deployment_sample() {
    let out = std::env::var("FULLAPP_SAMPLE_OUT").expect("FULLAPP_SAMPLE_OUT");
    std::fs::write(out, crate::core::model::project_to_json(&sample())).unwrap();
}
