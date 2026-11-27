//! The platform folders of an exported app (android/, ios/, web/, macos/, windows/, linux/) as `flutter create`
//! makes them, around the files the export writes itself (AndroidManifest.xml, build.gradle, Info.plist, Podfile…).
//!
//! « Download Code » wrote only those files: in an empty folder, android/ had no Gradle settings, wrapper nor
//! resources, ios/ no Xcode project, web/ no index.html, and the app didn't build for any of them (`flutter build apk`:
//! "Build failed due to use of deleted Android v1 embedding"). FlutterFlow's downloaded code holds the whole folders.
//! Only Local Run, which runs `flutter create` first, built. The export now writes, for each enabled platform
//! (`platform_settings::enabled`), the scaffold's files that the folder doesn't have yet: never one the person already
//! has, nor one the export writes itself.

use crate::core::project_setting as setting;

/// The scaffold's placeholders, as `flutter create` was run to make it.
const ORG: &str = "com.ffscaffoldorg";
const PACKAGE: &str = "ffscaffoldpkg";

/// The scaffold's files for `project`'s enabled platforms: path in the app's folder, then bytes with the project's
/// names in place of the placeholders.
pub fn files(project: &crate::core::model::Project) -> Vec<(String, Vec<u8>)> {
    let platforms = crate::setting::platform_settings::enabled(project);
    let bundle = crate::core::model::bundle_id(project);
    let org = bundle.rsplit_once('.').map(|(org, _)| org.to_string()).unwrap_or_else(|| ORG.to_string());
    crate::export::platform_scaffold_files::FILES.iter()
        .filter(|(path, _)| path.split('/').next().is_some_and(|p| platforms.contains(&p)) && *path != WEB_INDEX && !crate::setting::app_setting::web_deployment::EXPORTED.contains(path))
        .map(|(path, bytes)| {
            let path = path.replace("gitignore.template", ".gitignore");
            // iOS and macOS take iOS's own bundle id when App Details gives one.
            let bundle = if path.starts_with("ios/") { crate::setting::general::app_details::ios_bundle(project) } else { bundle.clone() };
            let bytes = match std::str::from_utf8(bytes) {
                Ok(text) => text.replace(&format!("{ORG}.{PACKAGE}"), &bundle).replace(ORG, &org).replace(PACKAGE, &project.package_name).into_bytes(),
                Err(_) => bytes.to_vec(),
            };
            (path, bytes)
        })
        .collect()
}

/// The web app's page, which the export writes itself (FlutterFlow's `/web/index.html`).
pub const WEB_INDEX: &str = "web/index.html";

fn html(text: &str) -> String { text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }

/// `web/index.html` as FlutterFlow writes it: `flutter create`'s page with what the project needs in its head. A Google
/// Map loads the Maps JavaScript API with the web key (google_maps_flutter_web reads `google.maps` and stopped the app
/// with "Null check operator used on a null value" without it); a PDF Viewer loads pdf.js 4.6.82 (pdfx's web side);
/// Web Deployment's Page Title, SEO Title, Site Description, Social Share Image, Status Bar Color, Favicon, Allow Search
/// Engine Indexing (off: `noindex`) and Custom Headers. The strings are the original's (snapshot pool 0xb2298…0xb23a0).
pub fn web_index(project: &crate::core::model::Project) -> String {
    let template = crate::export::platform_scaffold_files::FILES.iter().find(|(p, _)| *p == WEB_INDEX).map(|(_, b)| String::from_utf8_lossy(b).into_owned()).unwrap_or_default();
    let value = |field: &setting::Key| crate::setting::project_setup::environment::model::connection_value(project, field).trim().to_string();
    let packages = crate::export::codegen::used_package_names(project);
    let display = setting::app::DISPLAY_NAME.or(project, &project.name);
    let title = Some(value(&setting::web::TITLE)).filter(|t| !t.is_empty()).unwrap_or(display);
    let seo_title = Some(value(&setting::web::SEO_TITLE)).filter(|t| !t.is_empty()).unwrap_or_else(|| title.clone());
    let description = Some(value(&setting::web::DESCRIPTION)).filter(|t| !t.is_empty()).unwrap_or_else(|| "A new Flutter project.".into());
    let asset = |source: String| if source.starts_with("http://") || source.starts_with("https://") { source } else { format!("assets/{}", crate::render::media::export_path(&source)) };
    let mut head = String::new();
    if packages.iter().any(|p| p == "google_maps_flutter") {
        head.push_str(&format!("  <script src=\"https://maps.googleapis.com/maps/api/js?key={}\"></script>\n", html(&setting::maps::WEB.str(project).trim().replace(' ', "%20"))));
    }
    // The local backend (crate::run::local_backend): the Auth emulator's banner would cover the app's bottom bar; FullApp's
    // window says the app runs on local services.
    if crate::run::local_backend::firebase(project) {
        head.push_str("  <style>.firebase-emulator-warning { display: none !important; }</style>\n");
    }
    if packages.iter().any(|p| p == "pdfx") {
        head.push_str("  <script src='https://cdn.jsdelivr.net/npm/pdfjs-dist@4.6.82/build/pdf.min.mjs' type='module'></script>\n  <script type='module'>\n  var { pdfjsLib } = globalThis;\n  pdfjsLib.GlobalWorkerOptions.workerSrc = 'https://cdn.jsdelivr.net/npm/pdfjs-dist@4.6.82/build/pdf.worker.mjs';\n\n  var pdfRenderOptions = {\n    cMapUrl: 'https://cdn.jsdelivr.net/npm/pdfjs-dist@4.6.82/cmaps/',\n    cMapPacked: true,\n  }\n  </script>\n");
    }
    let headers = crate::setting::project_setup::environment::model::connection_value(project, &setting::web::CUSTOM_HEADERS);
    if !headers.trim().is_empty() { head.push_str(&format!("  {}\n", headers.trim())); }
    if value(&setting::web::INDEXING) != "true" { head.push_str("  <meta name=\"robots\" content=\"noindex\" />\n"); }
    let color = value(&setting::web::STATUS_BAR_COLOR);
    if color.starts_with('#') {
        head.push_str(&format!("  <!-- Status Bar color in Safari browser (iOS) and PWA -->\n  <meta name=\"theme-color\" media=\"(prefers-color-scheme: light)\" content=\"{0}\">\n  <meta name=\"theme-color\" media=\"(prefers-color-scheme: dark)\"  content=\"{0}\">\n", html(&color)));
    }
    head.push_str(&format!("  <meta property=\"og:title\" content=\"{0}\" />\n  <meta property=\"og:description\" content=\"{1}\" />\n  <meta name=\"twitter:title\" content=\"{0}\" />\n  <meta name=\"twitter:description\" content=\"{1}\" />\n", html(&seo_title), html(&description)));
    let image = value(&setting::web::SOCIAL_IMAGE);
    if !image.is_empty() {
        head.push_str(&format!("  <meta property=\"og:image\" content=\"{0}\" />\n  <meta name=\"twitter:image\" content=\"{0}\" />\n  <meta name=\"twitter:card\" content=\"summary_large_image\" />\n", html(&asset(image))));
    }
    let mut page = template
        .replace("<meta name=\"description\" content=\"A new Flutter project.\">", &format!("<meta name=\"description\" content=\"{}\">", html(&description)))
        .replace(&format!("<title>{PACKAGE}</title>"), &format!("<title> {} </title>", html(&title)))
        .replace(PACKAGE, &html(&title));
    let favicon = setting::assets::FAVICON.get(project);
    if !favicon.trim().is_empty() {
        page = page.replace("<link rel=\"icon\" type=\"image/png\" href=\"favicon.png\"/>", &format!("<link rel=\"icon\" href=\"{}\" sizes=\"any\"/>", html(&asset(favicon))));
    }
    crate::setting::app_setting::web_deployment::index_html(project, page.replacen("</head>", &format!("{head}</head>"), 1))
}

/// Write into `dir` the scaffold's files it doesn't have (gradlew executable); the number written.
pub fn write_missing(project: &crate::core::model::Project, dir: &std::path::Path) -> std::io::Result<usize> {
    let mut written = 0;
    for (path, bytes) in files(project) {
        let target = dir.join(&path);
        if target.exists() {
            continue;
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&target, bytes)?;
        #[cfg(unix)]
        if path.ends_with("gradlew") {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o755))?;
        }
        written += 1;
    }
    Ok(written)
}

/// An app's name as an Android string resource (`res/values/strings.xml`, which the manifest's label names): XML
/// escaped, then the resource's own escapes (`\'`, `\"`, `\\`, a leading `@` or `?`, new lines). Written in the
/// manifest's attribute it broke the build: the manifest merger reads `${…}` as a placeholder to fill.
pub fn android_string(text: &str) -> String {
    let mut out = String::new();
    for (i, c) in text.chars().enumerate() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '@' | '?' if i == 0 => { out.push('\\'); out.push(c); }
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The scaffold list is the folder (nothing added there without its line in platform_scaffold_files.rs).
    #[test]
    fn the_scaffold_list_is_the_assets_folder() {
        let root = crate::repo::root().join("asset/platform_scaffold");
        fn walk(dir: &std::path::Path, root: &std::path::Path, out: &mut Vec<String>) {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                if e.path().is_dir() { walk(&e.path(), root, out) } else { out.push(e.path().strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/")) }
            }
        }
        let mut on_disk = vec![];
        walk(&root, &root, &mut on_disk);
        on_disk.sort();
        let listed: Vec<String> = crate::export::platform_scaffold_files::FILES.iter().map(|(p, _)| p.to_string()).collect();
        assert_eq!(on_disk, listed);
    }

    /// The scaffold never stands for a file the export writes itself, and carries the project's names.
    #[test]
    fn the_scaffold_leaves_the_exports_files_and_names_the_project() {
        let mut p = crate::core::model::Project::blank("Shop");
        p.package_name = "my_shop".into();
        for platform in [setting::platform::MACOS, setting::platform::WINDOWS, setting::platform::LINUX] { platform.set(&mut p, true); }
        let scaffold = files(&p);
        let generated: std::collections::HashSet<String> = crate::export::codegen::all_files(&p).into_iter().map(|f| f.path).collect();
        for (path, _) in &scaffold { assert!(!generated.contains(path), "{path} is written by the export"); }
        let text = |path: &str| String::from_utf8(scaffold.iter().find(|(p, _)| p == path).unwrap_or_else(|| panic!("{path}")).1.clone()).unwrap();
        assert!(text("ios/Runner.xcodeproj/project.pbxproj").contains(&format!("PRODUCT_BUNDLE_IDENTIFIER = {};", crate::core::model::bundle_id(&p))));
        assert!(!scaffold.iter().any(|(p, _)| p == WEB_INDEX) && generated.contains(WEB_INDEX), "the export writes web/index.html itself");
        assert!(text("linux/CMakeLists.txt").contains("set(BINARY_NAME \"my_shop\")"));
        assert!(scaffold.iter().any(|(p, _)| p == "android/.gitignore") && scaffold.iter().any(|(p, _)| p == "android/gradlew"));
        assert!(scaffold.iter().all(|(_, b)| !String::from_utf8_lossy(b).contains("ffscaffold")));
    }

    /// A Google Map gets its keys where each platform's SDK reads them, a PDF Viewer pdf.js on the web, and the web page
    /// carries Web Deployment's settings (as FlutterFlow's web/index.html, manifest and AppDelegate).
    #[test]
    fn the_platform_files_carry_what_the_maps_the_pdf_viewer_and_the_web_settings_need() {
        use crate::core::model::{Kind, Node};
        let mut p = crate::core::model::Project::blank("Shop");
        let file = |p: &crate::core::model::Project, path: &str| crate::export::codegen::all_files(p).into_iter().find(|f| f.path == path).unwrap_or_else(|| panic!("{path}")).text;
        let index = file(&p, WEB_INDEX);
        assert!(!index.contains("maps.googleapis.com") && !index.contains("pdfjs") && index.contains("<title> Shop </title>") && index.contains("content=\"noindex\""), "{index}");
        assert!(!file(&p, "android/app/src/main/AndroidManifest.xml").contains("geo.API_KEY") && !file(&p, "ios/Runner/AppDelegate.swift").contains("GoogleMaps"));
        assert!(!files(&p).iter().any(|(path, _)| path == WEB_INDEX), "the export writes the page itself");
        p.pages[0].root.children = vec![Node::new(Kind::GoogleMap), Node::new(Kind::PdfViewer)];
        for (key, value) in [(setting::maps::ANDROID, "and-key"), (setting::maps::IOS, "ios\"key"), (setting::maps::WEB, "web-key"), (setting::web::TITLE, "Shop <1>"), (setting::web::DESCRIPTION, "Fresh \"food\""),
            (setting::web::CUSTOM_HEADERS, "<meta name=\"x\" content=\"y\">"), (setting::assets::FAVICON, "/tmp/My Icon.png"), (setting::web::STATUS_BAR_COLOR, "#123456")] {
            key.set(&mut p, value);
        }
        setting::web::INDEXING.set(&mut p, true);
        let index = file(&p, WEB_INDEX);
        for part in ["<script src=\"https://maps.googleapis.com/maps/api/js?key=web-key\"></script>", "pdfjs-dist@4.6.82/build/pdf.min.mjs", "<title> Shop &lt;1&gt; </title>",
            "<meta name=\"description\" content=\"Fresh &quot;food&quot;\">", "<meta name=\"x\" content=\"y\">", &*format!("<link rel=\"icon\" href=\"assets/{}\" sizes=\"any\"/>", crate::render::media::export_path("/tmp/My Icon.png")),
            "content=\"#123456\"", "<meta property=\"og:title\" content=\"Shop &lt;1&gt;\" />"] {
            assert!(index.contains(part), "{part}\n{index}");
        }
        assert!(!index.contains("noindex") && !index.contains(PACKAGE) && index.find("maps.googleapis").unwrap() < index.find("</head>").unwrap());
        let manifest = file(&p, "android/app/src/main/AndroidManifest.xml");
        assert!(manifest.contains("<meta-data android:name=\"com.google.android.geo.API_KEY\" android:value=\"and-key\" />"), "{manifest}");
        let delegate = file(&p, "ios/Runner/AppDelegate.swift");
        assert!(delegate.contains("import GoogleMaps\n") && delegate.contains("GMSServices.provideAPIKey(\"ios\\\"key\")"), "{delegate}");
        // Exported again over an app folder that already has them: the key once, not twice.
        setting::assets::FAVICON.clear(&mut p);
        let dir = std::env::temp_dir().join(format!("fullapp-maps-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for _ in 0..2 { crate::export::codegen::export_report(&p, &dir).unwrap(); }
        let written = |path: &str| std::fs::read_to_string(dir.join(path)).unwrap();
        assert_eq!(written("android/app/src/main/AndroidManifest.xml").matches("geo.API_KEY").count(), 1);
        assert_eq!(written("ios/Runner/AppDelegate.swift").matches("provideAPIKey").count(), 1);
        assert_eq!(written(WEB_INDEX).matches("maps.googleapis").count(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_app_name_is_escaped_as_an_android_string() {
        assert_eq!(android_string("L'app \"été\" <b> & ${x} \\ $"), "L\\'app \\\"été\\\" &lt;b&gt; &amp; ${x} \\\\ $");
        assert_eq!(android_string("@string/x"), "\\@string/x");
        assert_eq!(android_string("?attr a?b"), "\\?attr a?b");
    }
}
