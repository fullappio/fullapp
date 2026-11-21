//! What Web Deployment's settings change in the exported app, as FlutterFlow writes it (its downloaded code: web/
//! index.html with the Open Graph tags, robots and the status bar colour; web/flutter_bootstrap.js with
//! `useColorEmoji`; `usePathUrlStrategy()` in main.dart):
//!
//! - web/index.html (`index_html`, after `platform_scaffold::web_index`): the site description's default, the
//!   manifest's link only with PWA on;
//! - web/manifest.json (`export_files`, PWA on): the app's name, description, colours, orientation and the launcher icon;
//! - web/flutter_bootstrap.js (`export_files`): the colour emoji font (Import Emoji Library), CanvasKit from the app's
//!   own server (Bundle CanvasKit for Offline Use and its base URL), the WASM build's note;
//! - lib/main.dart (`url_strategy`): Path (`usePathUrlStrategy()`), Hash (Flutter's own) or Don't update URL
//!   (`setUrlStrategy(null)`), with flutter_web_plugins in pubspec.yaml (`pubspec_dependencies`);
//! - each page (`page_title`, Individual Page Titles): the page in a `Title` the browser tab shows;
//! - the network images (`proxied_image`, CORS Proxy for Images › Custom Proxy URL): loaded through the proxy on the web.
//!
//! Show Watermark and Allow Showcasing only concern the hosting (as in the original's downloaded code: nothing).
use super::{canvaskit_url, cors, flag, get, orientation, status_bar_color, url_strategy_choice, web_enabled};
use crate::codegen::CodeFile;
use crate::model::Project;

/// The scaffold's files the export writes itself (`platform_scaffold::files` leaves them out).
pub const EXPORTED: &[&str] = &["web/manifest.json"];
pub const BOOTSTRAP: &str = "web/flutter_bootstrap.js";
pub const MANIFEST: &str = "web/manifest.json";
/// The description when Site Description is empty (its tooltip: « Defaults to 'Built with FullApp' »).
pub const DEFAULT_DESCRIPTION: &str = "Built with FullApp.";

fn json(s: &str) -> String { serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into()) }

/// The web files the export writes for these settings (Web on in Platforms).
pub fn export_files(p: &Project) -> Vec<CodeFile> {
    if !crate::platform_settings::enabled(p).contains(&"web") { return vec![]; }
    let mut v = vec![CodeFile { path: BOOTSTRAP.into(), text: bootstrap(p) }];
    if flag(p, "web.pwa", false) { v.push(CodeFile { path: MANIFEST.into(), text: manifest(p) }); }
    v
}

/// web/flutter_bootstrap.js: Flutter's loader with the engine's options.
pub fn bootstrap(p: &Project) -> String {
    let mut t = String::from("{{flutter_js}}\n{{flutter_build_config}}\n\n");
    if flag(p, "web.wasm", false) {
        t.push_str("// Use WASM (beta): build with `flutter build web --wasm`; the loader then runs the WebAssembly build where the\n// browser supports it (Flutter's skwasm renderer), else the JavaScript one.\n");
    }
    t.push_str("_flutter.loader.load(\n    {\n");
    if flag(p, "web.bundle_canvaskit", false) {
        let base = canvaskit_url(p);
        let base = if base.trim().is_empty() { super::CANVASKIT_DEFAULT.to_string() } else { base.trim().to_string() };
        t.push_str(&format!("        // CanvasKit served from this app's server instead of a CDN (Bundle CanvasKit for Offline Use).\n        config: {{\n            canvasKitBaseUrl: {},\n        }},\n", json(&base)));
    }
    let options = if flag(p, "web.emoji", true) { "{useColorEmoji: true,}" } else { "{}" };
    t.push_str(&format!("        onEntrypointLoaded: async function(engineInitializer) {{\n            // Initialize the Flutter engine\n            let appRunner = await engineInitializer.initializeEngine({options});\n            // Run the app\n            await appRunner.runApp();\n          }}\n    }}\n);\n"));
    t
}

/// The app's name the browser shows (App Details' Display Name, else the project's name).
fn app_name(p: &Project) -> String { crate::app_details::display_name(p) }
fn description(p: &Project) -> String {
    let d = get(p, "web.description", "");
    if d.trim().is_empty() { DEFAULT_DESCRIPTION.into() } else { d.trim().to_string() }
}
/// The manifest's orientation (the Web App Manifest's words: « Portrait Primary » → portrait-primary).
pub fn manifest_orientation(p: &Project) -> String { orientation(p).to_lowercase().replace(' ', "-") }

/// web/manifest.json: the installed app's name, description, colours, orientation and icons (the launcher icon of App
/// Assets when there is one, at its own size; else Flutter's).
pub fn manifest(p: &Project) -> String {
    let name = app_name(p);
    let color = Some(status_bar_color(p)).filter(|c| super::hex_valid(c)).map(|c| super::normalize_hex(&c)).unwrap_or_else(|| "#ffffff".into());
    let launcher = crate::settings::get(p, "assets.launcher_icon", "");
    let icons = if launcher.trim().is_empty() {
        "        {\n            \"src\": \"icons/Icon-192.png\",\n            \"sizes\": \"192x192\",\n            \"type\": \"image/png\"\n        },\n        {\n            \"src\": \"icons/Icon-512.png\",\n            \"sizes\": \"512x512\",\n            \"type\": \"image/png\"\n        },\n        {\n            \"src\": \"icons/Icon-maskable-192.png\",\n            \"sizes\": \"192x192\",\n            \"type\": \"image/png\",\n            \"purpose\": \"maskable\"\n        },\n        {\n            \"src\": \"icons/Icon-maskable-512.png\",\n            \"sizes\": \"512x512\",\n            \"type\": \"image/png\",\n            \"purpose\": \"maskable\"\n        }\n".to_string()
    } else {
        let src = if crate::media::is_remote(&launcher) { launcher.clone() } else { format!("assets/{}", crate::media::export_path(&launcher)) };
        let sizes = image::image_dimensions(crate::media::local_path(&launcher)).map(|(w, h)| format!("{w}x{h}")).unwrap_or_else(|_| "1024x1024".into());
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
    if get(p, "web.description", "").trim().is_empty() {
        page = page.replace("content=\"A new Flutter project.\"", &format!("content=\"{DEFAULT_DESCRIPTION}\""));
    }
    if !flag(p, "web.pwa", false) {
        page = page.replace("  <link rel=\"manifest\" href=\"manifest.json\">\n", "");
    }
    page
}

/// The URL strategy in lib/main.dart (Web on): called before `runApp`, from flutter_web_plugins.
pub fn url_strategy(p: &Project, main: String) -> String {
    if !web_enabled(p) { return main; }
    let call = match url_strategy_choice(p) {
        "Hash" => return main,
        "Don't update URL" => "  // Don't update URL: the address bar and the browser's history are left to the page that embeds the app.\n  setUrlStrategy(null);\n",
        _ => "  usePathUrlStrategy();\n",
    };
    let Some(at) = main.find("\n  runApp(") else { return main };
    let mut t = main;
    t.insert_str(at + 1, call);
    t.replacen("import 'package:flutter/material.dart';\n", "import 'package:flutter/material.dart';\nimport 'package:flutter_web_plugins/url_strategy.dart';\n", 1)
}
/// pubspec.yaml's dependencies the URL strategy needs.
pub fn pubspec_dependencies(p: &Project) -> String {
    if web_enabled(p) && url_strategy_choice(p) != "Hash" { "  flutter_web_plugins:\n    sdk: flutter\n".into() } else { String::new() }
}

/// Individual Page Titles: the page's build returns its widget in a `Title` (the browser tab shows the page's name).
pub fn page_title(p: &Project, page: &crate::model::Page, text: String) -> String {
    if !web_enabled(p) || !flag(p, "web.individual_titles", false) { return text; }
    let open = "  Widget build(BuildContext context) {\n    return ";
    let Some(start) = text.find(open).map(|i| i + open.len()) else { return text };
    let Some(end) = text[start..].find(";\n  }\n").map(|i| start + i) else { return text };
    let mut t = text;
    t.insert(end, ')');
    t.insert_str(start, &format!("Title(\n      title: {},\n      color: Theme.of(context).colorScheme.primary.withAlpha(0xFF),\n      child: ", crate::localization::dart_string(&page.name)));
    t
}

/// Percent-encoding as Dart's `Uri.encodeComponent` (unreserved characters kept).
fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// A network image's URL in the exported code (`url` the Dart expression of its address): through the custom CORS proxy
/// on the web (CORS Proxy for Images › Custom Proxy URL), else itself. « Deploy with Firebase » stays direct until its
/// proxy is deployed (« Not deployed »).
pub fn proxied_image(p: &Project, url: String) -> String {
    let proxy = get(p, "web.cors_proxy_url", "");
    if !web_enabled(p) || cors(p) != "Custom Proxy URL" || proxy.trim().is_empty() { return url; }
    let proxy = crate::localization::dart_string(proxy.trim());
    // A proxy taking the address as a query value (« …?url= ») gets it encoded; one taking it as a path, as it is.
    let inner = &proxy[..proxy.len() - 1];
    let literal = url.len() >= 2 && url.starts_with('\'') && url.ends_with('\'') && !url[1..url.len() - 1].contains(['\'', '\\']);
    let query = proxy.ends_with("=\'") || proxy.ends_with("?\'");
    let through = match (query, literal) {
        // The address known now: encoded here (Uri.encodeComponent's characters).
        (true, true) => format!("{inner}{}'", encode(&url[1..url.len() - 1])),
        (true, false) => format!("{inner}${{Uri.encodeComponent({url})}}'"),
        (false, true) => format!("{inner}{}", &url[1..]),
        (false, false) => format!("{inner}${{{url}}}'"),
    };
    format!("(kIsWeb ? {through} : {url})")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(p: &Project, path: &str) -> String {
        crate::codegen::all_files(p).into_iter().find(|f| f.path == path).map(|f| f.text).unwrap_or_else(|| panic!("no {path}"))
    }
    fn set(p: &mut Project, k: &str, v: &str) { p.settings.insert(k.into(), v.into()); }

    #[test]
    fn a_blank_web_app_exports_the_originals_defaults() {
        let p = crate::model::project_from_template("Blank", "mytesta");
        let index = file(&p, crate::platform_scaffold::WEB_INDEX);
        assert!(index.contains("<meta name=\"description\" content=\"Built with FullApp.\">") && index.contains("content=\"noindex\""), "{index}");
        assert!(index.contains("content=\"#f1f4f8\"") || !index.contains("theme-color"), "{index}");
        assert!(!index.contains("rel=\"manifest\""), "no PWA, no manifest: {index}");
        assert!(!crate::codegen::all_files(&p).iter().any(|f| f.path == MANIFEST));
        let boot = file(&p, BOOTSTRAP);
        assert!(boot.contains("initializeEngine({useColorEmoji: true,})") && !boot.contains("canvasKitBaseUrl"), "{boot}");
        let main = file(&p, "lib/main.dart");
        assert!(main.contains("import 'package:flutter_web_plugins/url_strategy.dart';\n") && main.contains("  usePathUrlStrategy();\n  runApp("), "{main}");
        assert!(file(&p, "pubspec.yaml").contains("  flutter_web_plugins:\n    sdk: flutter\n"));
        assert!(!file(&p, "lib/pages/home_page/home_page.dart").contains("Title("));
    }

    #[test]
    fn web_settings_reach_the_exported_code() {
        let mut p = crate::model::project_from_template("Blank", "mytesta");
        for (k, v) in [("web.pwa", "true"), ("web.orientation", "Landscape Secondary"), ("web.status_bar_color", "#123456"), ("web.description", "Fresh \"food\""),
            ("web.emoji", "false"), ("web.bundle_canvaskit", "true"), ("web.canvaskit_url", "/ck/"), ("web.wasm", "true"), ("web.url_strategy", "Don't update URL"),
            ("web.individual_titles", "true")] { set(&mut p, k, v); }
        let manifest = file(&p, MANIFEST);
        let m: serde_json::Value = serde_json::from_str(&manifest).expect("valid JSON");
        assert_eq!((m["name"].as_str(), m["orientation"].as_str(), m["theme_color"].as_str(), m["description"].as_str()),
            (Some("mytesta"), Some("landscape-secondary"), Some("#123456"), Some("Fresh \"food\"")), "{manifest}");
        assert!(file(&p, crate::platform_scaffold::WEB_INDEX).contains("<link rel=\"manifest\" href=\"manifest.json\">"));
        let boot = file(&p, BOOTSTRAP);
        assert!(boot.contains("canvasKitBaseUrl: \"/ck/\"") && boot.contains("initializeEngine({})") && boot.contains("--wasm"), "{boot}");
        let main = file(&p, "lib/main.dart");
        assert!(main.contains("  setUrlStrategy(null);\n") && !main.contains("usePathUrlStrategy"), "{main}");
        let page = file(&p, "lib/pages/home_page/home_page.dart");
        assert!(page.contains("return Title(\n      title: 'HomePage',\n      color: Theme.of(context).colorScheme.primary.withAlpha(0xFF),\n      child: "), "{page}");
        set(&mut p, "web.url_strategy", "Hash");
        let main = file(&p, "lib/main.dart");
        assert!(!main.contains("url_strategy.dart") && !file(&p, "pubspec.yaml").contains("flutter_web_plugins"), "{main}");
        // Web off in Platforms: none of it.
        set(&mut p, "platform.web", "false");
        assert!(!crate::codegen::all_files(&p).iter().any(|f| f.path.starts_with("web/")));
        assert!(!file(&p, "lib/pages/home_page/home_page.dart").contains("Title("));
    }

    #[test]
    fn the_custom_proxy_wraps_network_images_on_the_web() {
        let mut p = crate::model::project_from_template("Blank", "mytesta");
        assert_eq!(proxied_image(&p, "'https://a.b/c.png'".into()), "'https://a.b/c.png'");
        set(&mut p, "web.cors_proxy", "Custom Proxy URL");
        set(&mut p, "web.cors_proxy_url", "https://proxy.example/?url=");
        assert_eq!(proxied_image(&p, "'https://a.b/c.png'".into()), "(kIsWeb ? 'https://proxy.example/?url=https%3A%2F%2Fa.b%2Fc.png' : 'https://a.b/c.png')");
        set(&mut p, "web.cors_proxy_url", "https://cors.example/");
        assert_eq!(proxied_image(&p, "'u'".into()), "(kIsWeb ? 'https://cors.example/u' : 'u')");
        set(&mut p, "web.cors_proxy", "Deploy with Firebase");
        assert_eq!(proxied_image(&p, "'u'".into()), "'u'");
        p.pages[0].root.children.push(crate::model::Node::new(crate::model::Kind::Image).with(|n| *n.image_path_mut() = "https://a.b/c.png".into()));
        set(&mut p, "web.cors_proxy", "Custom Proxy URL");
        let page = file(&p, "lib/pages/home_page/home_page.dart");
        assert!(page.contains("Image.network((kIsWeb ? 'https://cors.example/https://a.b/c.png' : 'https://a.b/c.png')"), "{page}");
    }

    #[test]
    fn every_web_setting_survives_saving() {
        let mut p = crate::model::project_from_template("Blank", "mytesta");
        let keys = ["web.subdomain", "web.seo_title", "web.title", "web.description", "assets.favicon", "web.status_bar_color", "web.social_image",
            "web.individual_titles", "web.indexing", "web.watermark", "web.pwa", "web.orientation", "web.showcasing", "web.url_strategy", "web.cors_proxy",
            "web.cors_proxy_url", "web.emoji", "web.bundle_canvaskit", "web.canvaskit_url", "web.wasm", "web.custom_headers", "web.domain", "web.include_www",
            super::super::picker::RECENT];
        for (i, k) in keys.iter().enumerate() { set(&mut p, k, &format!("v{i}")); }
        let back = crate::model::project_from_json(&crate::model::project_to_json(&p)).unwrap();
        for k in keys { assert_eq!(back.settings.get(k), p.settings.get(k), "{k}"); }
    }
}

/// The sample project of the Flutter check (`cargo test write_web_deployment_sample -- --ignored`): every setting that
/// changes the code, a network image through the proxy, two pages with their titles.
#[cfg(test)]
pub fn sample() -> Project {
    use crate::model::*;
    let mut p = crate::model::project_from_template("Blank", "mytesta");
    let mut second = Page::new("SecondPage");
    second.root.children.push(Node::new(Kind::Image).with(|n| *n.image_path_mut() = "https://picsum.photos/seed/web/600".into()));
    p.pages.push(second);
    for (k, v) in [("web.subdomain", "mytesta-nucgzd"), ("web.seo_title", "Testa"), ("web.title", "Testa <web>"), ("web.description", "A \"test\" app"),
        ("web.status_bar_color", "#123456"), ("web.individual_titles", "true"), ("web.indexing", "true"), ("web.pwa", "true"), ("web.orientation", "Landscape"),
        ("web.url_strategy", "Path (default)"), ("web.cors_proxy", "Custom Proxy URL"), ("web.cors_proxy_url", "https://corsproxy.io/?url="),
        ("web.emoji", "true"), ("web.bundle_canvaskit", "true"), ("web.canvaskit_url", "/canvaskit/"), ("web.wasm", "true"),
        ("web.custom_headers", "<meta name=\"author\" content=\"FullApp\">"), ("web.domain", "test.example")] {
        p.settings.insert(k.into(), v.into());
    }
    p
}

#[cfg(test)]
#[test]
#[ignore = "writes the sample project for the Flutter build check (FULLAPP_SAMPLE_OUT=<file.json>)"]
fn write_web_deployment_sample() {
    let out = std::env::var("FULLAPP_SAMPLE_OUT").expect("FULLAPP_SAMPLE_OUT");
    std::fs::write(out, crate::model::project_to_json(&sample())).unwrap();
}
