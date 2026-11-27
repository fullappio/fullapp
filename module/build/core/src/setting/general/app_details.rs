//! GENERAL › App Details as FlutterFlow Studio 7.2.44 draws it, measured on its captures
//! (evidence/settings-parite-20261121/flutterflow/01-general/01-app-details, 1600×1000): every row's place, the
//! fields' validation while typing and on leaving, the lists, the folding sections and the label tooltips.
//! The settings are the project's (`project.settings`); their effect on the exported code is in codegen and
//! file_editor (routes, deep linking, transitions, text scaling, names per platform).
use crate::core::project_setting as setting;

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
pub fn per_platform(p: &crate::core::model::Project, key: &setting::Key) -> Option<String> {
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

pub fn xml(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }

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

pub fn package_char(c: char) -> bool { c.is_ascii_alphanumeric() || c == '.' || c == '_' }

/// A label row (16 high, its centre 8 down) then a 32-high field 5.5 under it, for one column of a row.
pub const LABEL_ROW: f32 = 16.0;
pub const LABEL_GAP: f32 = 5.5;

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

#[cfg(any(test, feature = "test-support"))]
pub mod export_tests {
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

#[cfg(any(test, feature = "test-support"))]
#[test]
#[ignore = "writes the sample project for the Flutter build check (FULLAPP_SAMPLE_OUT=<file.json>)"]
fn write_app_details_sample() {
    let out = std::env::var("FULLAPP_SAMPLE_OUT").expect("FULLAPP_SAMPLE_OUT");
    std::fs::write(out, crate::core::model::project_to_json(&export_tests::sample())).unwrap();
}
