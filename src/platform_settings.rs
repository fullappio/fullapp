//! Platform export rules from FlutterFlow's Project Setup documentation and AOT strings.
use crate::{model::Project, settings::get};
use std::path::Path;

// Original App data 0x41859f0 gives both bounds explicitly. The Dart
// function entry remains unresolved. Shared by manifest and action export.
pub const ANDROID_LEGACY_PHOTO_MAX_API: u32 = 32;
pub const ANDROID_BROAD_PHOTO_MIN_API: u32 = 33;

pub fn enabled(p: &Project) -> Vec<&'static str> {
    ["android", "ios", "web", "macos", "windows", "linux"].into_iter()
        .filter(|name| get(p, &format!("platform.{name}"), if matches!(*name, "android" | "ios" | "web") { "true" } else { "false" }) == "true")
        .collect()
}

fn version(value: &str) -> Option<Vec<u32>> {
    value.trim().split('.').map(str::parse).collect::<Result<Vec<u32>, _>>().ok()
        .filter(|parts| !parts.is_empty() && parts.len() <= 3)
}

/// A version as Platforms asks for it: three numbers, « 2.2.20 », « 15.0.0 ».
pub fn version3(value: &str) -> Option<[u32; 3]> {
    let parts = version(value)?;
    (parts.len() == 3 && !value.trim().starts_with('.')).then(|| [parts[0], parts[1], parts[2]])
}

/// Kotlin's version when the field is empty (FlutterFlow's hint, `flutter create`'s settings.gradle.kts).
pub const KOTLIN_DEFAULT: &str = "2.2.20";
/// The lowest Kotlin Flutter 3.38 builds with without a warning (flutter_tools' DependencyVersionChecker
/// warnKGPVersion): FlutterFlow's « 2.1.0 » is used as typed, an older one gives the default.
pub const KOTLIN_MIN: [u32; 3] = [2, 1, 0];

pub fn kotlin(p: &Project) -> String {
    let value = get(p, "android.kotlin", "");
    match version(&value) {
        Some(mut parts) => {
            parts.resize(3, 0);
            if parts.as_slice() >= KOTLIN_MIN.as_slice() { value.trim().into() } else { KOTLIN_DEFAULT.into() }
        }
        None => KOTLIN_DEFAULT.into(),
    }
}

/// The iOS version an exported app supports at least (a lower one set is raised to it).
pub const IOS_MIN_MAJOR: u32 = 15;

/// The Minimum iOS Version as Xcode and CocoaPods write it: « 16.0.0 » → « 16.0 » (a patch kept when it isn't 0).
pub fn minimum_ios(p: &Project) -> String {
    let value = get(p, "ios.deployment_target", "15.0");
    match version(&value) {
        Some(parts) if parts[0] >= IOS_MIN_MAJOR => match parts.as_slice() {
            [major] => format!("{major}.0"),
            [major, minor] | [major, minor, 0] => format!("{major}.{minor}"),
            _ => value.trim().into(),
        },
        _ => "15.0".into(),
    }
}

/// Flutter 3.38's Android API levels (FlutterExtension.kt): the minimum it builds for, and its compile and target SDK.
pub const ANDROID_MIN_SDK: u32 = 24;
pub const ANDROID_COMPILE_SDK: u32 = 36;
pub const ANDROID_TARGET_SDK: u32 = 36;

/// An Android API level typed in a field (1 to 100), or None.
pub fn api_level(value: &str) -> Option<u32> {
    value.trim().parse::<u32>().ok().filter(|n| (1..=100).contains(n))
}
/// The level set under `key` when it is one, else None.
pub fn explicit_sdk(p: &Project, key: &str) -> Option<u32> { api_level(&get(p, key, "")) }

pub fn minimum_android(p: &Project) -> u32 {
    explicit_sdk(p, "android.min_sdk").unwrap_or(ANDROID_MIN_SDK).max(ANDROID_MIN_SDK)
}
/// The Compile SDK the export writes: the one set when it isn't under the minimum, else Flutter's.
pub fn compile_sdk(p: &Project) -> u32 {
    explicit_sdk(p, "android.compile_sdk").filter(|n| *n >= minimum_android(p)).unwrap_or(ANDROID_COMPILE_SDK.max(minimum_android(p)))
}
/// The Target SDK the export writes: the one set between the minimum and the Compile SDK, else Flutter's (the
/// Compile SDK when that one is lower).
pub fn target_sdk(p: &Project) -> u32 {
    let compile = compile_sdk(p);
    explicit_sdk(p, "android.target_sdk").filter(|n| *n >= minimum_android(p) && *n <= compile).unwrap_or(ANDROID_TARGET_SDK.min(compile))
}

/// Use Edge to Edge: the app draws behind Android's system bars (main.dart) rather than opting out of Android 15's
/// enforcement (styles.xml), as FlutterFlow's export does when it is off.
pub fn edge_to_edge(p: &Project) -> bool { get(p, "android.edge_to_edge", "false") == "true" }

/// URL Strategy, as its list names it: `web.url_strategy` is « path » (the default), « hash » or « none ».
pub fn url_strategy_label(p: &Project) -> &'static str {
    match get(p, "web.url_strategy", "path").as_str() { "hash" => "Hash", "none" => "Don't update URL", _ => "Path (default)" }
}

/// A CORS proxy's URL: http(s), a host, no spaces.
pub fn proxy_url_valid(value: &str) -> bool {
    let value = value.trim();
    let Some(rest) = value.strip_prefix("https://").or_else(|| value.strip_prefix("http://")) else { return false };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    !host.is_empty() && !value.chars().any(char::is_whitespace) && host.split(':').next().is_some_and(|h| h.split('.').all(|l| !l.is_empty()))
}
/// The proxy network images go through on the web: Custom Proxy URL when it is one (Deploy with Firebase isn't
/// deployed by FullApp).
pub fn cors_proxy_url(p: &Project) -> Option<String> {
    let url = get(p, "web.cors_proxy_url", "");
    (get(p, "web.cors_proxy", "None") == "Custom Proxy URL" && proxy_url_valid(&url)).then(|| url.trim().to_string())
}

/// CanvasKit's folder when Bundle CanvasKit for Offline Use is on and no base URL is set (FlutterFlow's hint).
pub const CANVASKIT_BASE_URL: &str = "/canvaskit/";
/// A CanvasKit base URL: an http(s) URL or a path, ending with « / », no spaces.
pub fn canvaskit_url_valid(value: &str) -> bool {
    let value = value.trim();
    if value.chars().any(char::is_whitespace) || !value.ends_with('/') { return false; }
    if value.starts_with("http://") || value.starts_with("https://") { return proxy_url_valid(value); }
    !value.contains("://") && value.chars().all(|c| c.is_ascii_alphanumeric() || "/-_.~%".contains(c))
}
/// Where the web app loads CanvasKit from: its own server when bundled (the base URL set, else /canvaskit/), else
/// Flutter's CDN (None).
pub fn canvaskit_base_url(p: &Project) -> Option<String> {
    if get(p, "web.bundle_canvaskit", "false") != "true" { return None; }
    let url = get(p, "web.canvaskit_base_url", "");
    Some(if canvaskit_url_valid(&url) { url.trim().to_string() } else { CANVASKIT_BASE_URL.to_string() })
}

/// `flutter build web` / `flutter run -d chrome`'s options the settings ask for: Use WASM (beta).
pub fn web_build_args(p: &Project) -> Vec<&'static str> {
    if get(p, "web.wasm", "false") == "true" { vec!["--wasm"] } else { vec![] }
}

/// web/flutter_bootstrap.js as FlutterFlow writes it (its export: the engine's configuration in the loader):
/// `useColorEmoji` with Import Emoji Library, `canvasKitBaseUrl` with Bundle CanvasKit for Offline Use.
pub fn web_bootstrap(p: &Project) -> String {
    let mut config = String::new();
    if get(p, "web.emoji", "true") == "true" { config.push_str("useColorEmoji: true,"); }
    if let Some(url) = canvaskit_base_url(p) { config.push_str(&format!("canvasKitBaseUrl: {},", serde_json::to_string(&url).unwrap_or_default())); }
    format!("{{{{flutter_js}}}}\n{{{{flutter_build_config}}}}\n\n_flutter.loader.load(\n    {{\n        onEntrypointLoaded: async function(engineInitializer) {{\n            // Initialize the Flutter engine\n            let appRunner = await engineInitializer.initializeEngine({{{config}}});\n            // Run the app\n            await appRunner.runApp();\n          }}\n    }}\n);\n")
}
pub const WEB_BOOTSTRAP: &str = "web/flutter_bootstrap.js";

/// main.dart's lines for the URL Strategy on the web: the import and the call after
/// `WidgetsFlutterBinding.ensureInitialized()` (Path: `usePathUrlStrategy()`, FlutterFlow's; Don't update URL:
/// `setUrlStrategy(null)`, the browser's address and history left alone; Hash: Flutter's default, nothing).
pub fn url_strategy_code(p: &Project) -> Option<(&'static str, &'static str)> {
    if !enabled(p).contains(&"web") { return None; }
    let import = "import 'package:flutter_web_plugins/url_strategy.dart';";
    match get(p, "web.url_strategy", "path").as_str() {
        "hash" => None,
        "none" => Some((import, "setUrlStrategy(null);")),
        _ => Some((import, "usePathUrlStrategy();")),
    }
}

/// The CORS proxy's Dart: `webImageUrl(url)` gives the URL network images load on the web through the Custom Proxy
/// URL (Flutter's « use a CORS proxy », the URL appended to the proxy's), the URL itself elsewhere.
pub fn web_image_proxy_file(p: &Project) -> Option<String> {
    let proxy = cors_proxy_url(p).filter(|_| enabled(p).contains(&"web"))?;
    Some(format!("import 'package:flutter/foundation.dart';\n\n/// The CORS proxy of Platforms › Advanced Web Settings.\nconst String corsProxyUrl = {};\n\n/// `url` through the CORS proxy on the web, as it is elsewhere.\nString webImageUrl(String url) => kIsWeb && url.startsWith('http') && !url.startsWith(corsProxyUrl) ? '$corsProxyUrl${{Uri.encodeComponent(url)}}' : url;\n",
        crate::codegen::dart_str(&proxy)))
}
/// A network image's URL expression in the exported Dart: through `webImageUrl` when a CORS proxy is set.
pub fn web_image_url(p: &Project, expr: &str) -> String {
    if web_image_proxy_file(p).is_some() { format!("webImageUrl({expr})") } else { expr.to_string() }
}

/// The values the export replaces (below what Flutter 3.38 builds, or not a version), each in a sentence; the
/// Platforms page says them under their field (`platforms_page::field_note`).
pub fn warnings(p: &Project) -> Vec<String> {
    let mut warnings = vec![];
    for (key, effective) in [
        ("android.kotlin", kotlin(p)), ("android.min_sdk", minimum_android(p).to_string()),
        ("ios.deployment_target", minimum_ios(p)),
    ] {
        let value = get(p, key, "");
        let same = match key { "ios.deployment_target" => version(&value).is_some_and(|v| v[0] >= IOS_MIN_MAJOR), _ => value.trim() == effective };
        if !value.trim().is_empty() && !same {
            warnings.push(format!("{value} is below the supported minimum or invalid. Export uses {effective}."));
        }
    }
    if enabled(p).is_empty() { warnings.push("Enable at least one platform before running the app.".into()); }
    warnings
}

/// Replace a complete setting value on its line, preserving indentation and trailing syntax.
fn assignment(source: &str, names: &[&str], value: &str) -> String {
    source.split_inclusive('\n').map(|line| {
        let trimmed = line.trim_start();
        for name in names {
            if let Some(rest) = trimmed.strip_prefix(name) {
                if !(rest.starts_with(' ') || rest.starts_with('=') || rest.starts_with('\t')) { continue; }
                let prefix = &line[..line.len() - trimmed.len()];
                let delimiter = if rest.trim_start().starts_with('=') { " = " } else { " " };
                let ending = if line.trim_end().ends_with(';') { ";" } else { "" };
                return format!("{prefix}{name}{delimiter}{value}{ending}{}", if line.ends_with('\n') { "\n" } else { "" });
            }
        }
        line.to_string()
    }).collect()
}

/// Set a Boolean entitlement to true in a property list: its value is replaced when the key is there, otherwise the
/// key is added at the end of the top-level dictionary.
fn entitlement_on(source: &str, key: &str) -> String {
    let tag = format!("<key>{key}</key>");
    if let Some(at) = source.find(&tag).map(|i| i + tag.len()) {
        let rest = &source[at..];
        let value = rest.len() - rest.trim_start().len();
        if rest[value..].starts_with("<false/>") {
            return format!("{}<true/>{}", &source[..at + value], &rest[value + "<false/>".len()..]);
        }
        return source.into();
    }
    match source.rfind("</dict>") {
        Some(end) => format!("{}\t{tag}\n\t<true/>\n{}", &source[..end], &source[end..]),
        None => source.into(),
    }
}

const OPT_OUT_EDGE_TO_EDGE: &str = "<item name=\"android:windowOptOutEdgeToEdgeEnforcement\">true</item>";

/// styles.xml with (`opt_out`) or without the opt-out of edge-to-edge in each `<style>`, once.
pub fn edge_to_edge_styles(source: &str, opt_out: bool) -> String {
    let mut out = String::new();
    for line in source.split_inclusive('\n') {
        if line.contains(OPT_OUT_EDGE_TO_EDGE) { continue; }
        if opt_out && line.trim_start().starts_with("</style>") {
            let indent = &line[..line.len() - line.trim_start().len()];
            out.push_str(&format!("{indent}    {OPT_OUT_EDGE_TO_EDGE}\n"));
        }
        out.push_str(line);
    }
    out
}

/// The first and last lines of the block `with_plugin_fixes` adds, by which it finds it already there (and replaces it
/// when this version writes it otherwise).
const PLUGIN_FIXES_MARK: &str = "// FullApp: plugins made for an older Android Gradle Plugin";
const PLUGIN_FIXES_END: &str = "// FullApp: end of the plugin fixes\n";

/// That block in a Kotlin build file (android/build.gradle.kts, the one `flutter create` writes).
const PLUGIN_FIXES_KTS: &str = r#"// FullApp: plugins made for an older Android Gradle Plugin, as FlutterFlow's android/build.gradle handles them:
// a namespace when theirs has none (record 4.4.4: "Namespace not specified"), compileSdk 36, and Kotlin's JVM target
// matched to their Java one.
subprojects {
    afterEvaluate {
        val android = extensions.findByName("android") as? com.android.build.gradle.BaseExtension ?: return@afterEvaluate
        if (android.namespace == null) android.namespace = group.toString()
        if (!plugins.hasPlugin("com.android.library")) return@afterEvaluate
        android.compileSdkVersion(36)
        // Java's target is final only once the tasks are configured.
        tasks.withType(org.jetbrains.kotlin.gradle.tasks.KotlinJvmCompile::class.java).configureEach {
            val java = android.compileOptions.targetCompatibility
            val target = if (java.isCompatibleWith(JavaVersion.VERSION_1_8)) java.toString() else "1.8"
            compilerOptions.jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.fromTarget(target))
        }
    }
}
// FullApp: end of the plugin fixes
"#;

/// That block in a Groovy build file (android/build.gradle), as FlutterFlow writes it.
const PLUGIN_FIXES_GROOVY: &str = r#"// FullApp: plugins made for an older Android Gradle Plugin, as FlutterFlow's android/build.gradle handles them:
// a namespace when theirs has none (record 4.4.4: "Namespace not specified"), compileSdk 36, and Kotlin's JVM target
// matched to their Java one.
subprojects {
    afterEvaluate { project ->
        if (project.hasProperty('android')) {
            project.android {
                if (namespace == null) {
                    namespace project.group
                }
            }
            if (project.plugins.hasPlugin('com.android.library')) {
                project.android {
                    compileSdkVersion 36
                }
            }
            if (project.hasProperty('kotlin') && project.plugins.hasPlugin('com.android.library')) {
                project.tasks.withType(org.jetbrains.kotlin.gradle.tasks.KotlinCompile).all {
                    kotlinOptions {
                        jvmTarget = project.android.compileOptions.targetCompatibility.isCompatibleWith(JavaVersion.VERSION_1_8) ? project.android.compileOptions.targetCompatibility.toString() : "1.8"
                    }
                }
            }
        }
    }
}
// FullApp: end of the plugin fixes
"#;

/// The root Android build file `source` with the block above (once), before `subprojects { project.evaluationDependsOn(":app") }`:
/// once that line has evaluated :app, Gradle refuses an afterEvaluate on it.
pub fn with_plugin_fixes(source: &str, kotlin_dsl: bool) -> String {
    let block = if kotlin_dsl { PLUGIN_FIXES_KTS } else { PLUGIN_FIXES_GROOVY };
    if let Some(start) = source.find(PLUGIN_FIXES_MARK) {
        return match source[start..].find(PLUGIN_FIXES_END) {
            Some(end) => format!("{}{block}{}", &source[..start], &source[start + end + PLUGIN_FIXES_END.len()..]),
            None => source.into(),
        };
    }
    let at = source.find("evaluationDependsOn").and_then(|i| source[..i].rfind("subprojects"))
        .map(|i| source[..i].rfind('\n').map_or(0, |n| n + 1));
    match at {
        Some(at) => format!("{}{block}{}", &source[..at], &source[at..]),
        None => format!("{}{}{block}", source, if source.ends_with('\n') || source.is_empty() { "" } else { "\n" }),
    }
}

/// Gradle's memory as `flutter create` writes it (assets/platform_scaffold/android/gradle.properties): up to 8 GB,
/// and the Kotlin daemon, a second JVM, takes the same by default.
const FLUTTER_CREATE_JVMARGS: &str = "-Xmx8G -XX:MaxMetaspaceSize=4G -XX:ReservedCodeCacheSize=512m -XX:+HeapDumpOnOutOfMemoryError";

/// What the export gives Gradle instead (Android's "Optimize your build speed", Gradle's performance guide, Kotlin's
/// daemon page): 4 GB with the parallel collector for Gradle and 2 GB for the Kotlin daemon, so that both fit beside
/// FullApp on a 16 GB Mac; modules built in parallel, and Gradle's build cache.
const GRADLE_SETTINGS: [(&str, &str); 4] = [
    ("org.gradle.jvmargs", "-Xmx4G -XX:MaxMetaspaceSize=2G -XX:ReservedCodeCacheSize=512m -XX:+UseParallelGC -XX:+HeapDumpOnOutOfMemoryError"),
    ("kotlin.daemon.jvmargs", "-Xmx2G"),
    ("org.gradle.parallel", "true"),
    ("org.gradle.caching", "true"),
];

/// android/gradle.properties with `GRADLE_SETTINGS`: a setting missing is added; Gradle's memory replaced only while
/// it is `flutter create`'s (a value someone chose stays).
pub fn gradle_properties(source: &str) -> String {
    let value = |key: &str| source.lines().find_map(|l| l.split_once('=').filter(|(k, _)| k.trim() == key).map(|(_, v)| v.trim().to_string()));
    let mut out: String = source.lines().map(|line| match line.split_once('=') {
        Some((k, v)) if k.trim() == "org.gradle.jvmargs" && v.trim() == FLUTTER_CREATE_JVMARGS => format!("org.gradle.jvmargs={}\n", GRADLE_SETTINGS[0].1),
        _ => format!("{line}\n"),
    }).collect();
    for (key, setting) in GRADLE_SETTINGS {
        if value(key).is_none() { out.push_str(&format!("{key}={setting}\n")); }
    }
    out
}

pub fn patch(p: &Project, dir: &Path) -> std::io::Result<Vec<String>> {
    let mut files = Vec::<(String, Vec<u8>)>::new();
    for relative in ["android/app/build.gradle", "android/app/build.gradle.kts"] {
        if let Ok(source) = std::fs::read_to_string(dir.join(relative)) {
            let mut updated = assignment(&source, &["minSdkVersion", "minSdk"], &minimum_android(p).to_string());
            // A level set (and coherent: compile ≥ target ≥ minimum), else Flutter's own value.
            let compile = explicit_sdk(p, "android.compile_sdk").filter(|n| *n >= minimum_android(p));
            let target = explicit_sdk(p, "android.target_sdk").filter(|n| *n >= minimum_android(p) && *n <= compile_sdk(p))
                .or_else(|| compile.filter(|c| *c < ANDROID_TARGET_SDK));
            for (value, names, default) in [
                (compile, vec!["compileSdkVersion", "compileSdk"], "flutter.compileSdkVersion"),
                (target, vec!["targetSdkVersion", "targetSdk"], "flutter.targetSdkVersion"),
            ] {
                updated = assignment(&updated, &names, &value.map(|n| n.to_string()).unwrap_or_else(|| default.into()));
            }
            files.push((relative.into(), updated.into_bytes()));
        }
    }
    for relative in ["android/settings.gradle", "android/settings.gradle.kts", "android/build.gradle"] {
        if let Ok(source) = std::fs::read_to_string(dir.join(relative)) {
            let mut updated = String::new();
            for line in source.split_inclusive('\n') {
                if (line.contains("org.jetbrains.kotlin.android") || line.contains("kotlin-android")) && line.contains("version") {
                    let start = line.find("version").unwrap() + "version".len();
                    let rest = &line[start..];
                    if let Some(quote) = rest.find(['\'', '"']) {
                        let delimiter = rest.as_bytes()[quote] as char;
                        if let Some(end) = rest[quote + 1..].find(delimiter) {
                            updated.push_str(&line[..start + quote + 1]);
                            updated.push_str(&kotlin(p));
                            updated.push_str(&rest[quote + 1 + end..]);
                            continue;
                        }
                    }
                }
                updated.push_str(&assignment(line, &["ext.kotlin_version"], &format!("'{}'", kotlin(p))));
            }
            if relative == "android/build.gradle" { updated = with_plugin_fixes(&updated, false); }
            files.push((relative.into(), updated.into_bytes()));
        }
    }
    if let Ok(source) = std::fs::read_to_string(dir.join("android/build.gradle.kts")) {
        files.push(("android/build.gradle.kts".into(), with_plugin_fixes(&source, true).into_bytes()));
    }
    if let Ok(source) = std::fs::read_to_string(dir.join("android/gradle.properties")) {
        files.push(("android/gradle.properties".into(), gradle_properties(&source).into_bytes()));
    }
    let ios = minimum_ios(p);
    if let Ok(source) = std::fs::read_to_string(dir.join("ios/Podfile")) {
        let mut found = false;
        let mut updated = source.split_inclusive('\n').map(|line| {
            if line.trim_start().trim_start_matches('#').trim_start().starts_with("platform :ios,") {
                found = true;
                format!("platform :ios, '{ios}'\n")
            } else { line.to_string() }
        }).collect::<String>();
        if !found { updated.insert_str(0, &format!("platform :ios, '{ios}'\n")); }
        // Permission macros in this file are reconciled separately on every export.
        // Change only this declaration so unrelated hooks retain their contents.
        if updated != source { std::fs::write(dir.join("ios/Podfile"), updated)?; }
    }
    if let Ok(source) = std::fs::read_to_string(dir.join("ios/Runner.xcodeproj/project.pbxproj")) {
        let updated = assignment(&source, &["IPHONEOS_DEPLOYMENT_TARGET"], &ios);
        let devices = if get(p, "ios.ipad", "true") == "true" { "\"1,2\"" } else { "1" };
        let updated = assignment(&updated, &["TARGETED_DEVICE_FAMILY"], devices);
        files.push(("ios/Runner.xcodeproj/project.pbxproj".into(), updated.into_bytes()));
    }
    if let Ok(source) = std::fs::read_to_string(dir.join("ios/Flutter/AppFrameworkInfo.plist")) {
        let marker = "<key>MinimumOSVersion</key>";
        let mut updated = source.clone();
        if let Some(pos) = source.find(marker).and_then(|pos| source[pos + marker.len()..].find("<string>").map(|i| pos + marker.len() + i + 8)) {
            if let Some(end) = source[pos..].find("</string>") { updated.replace_range(pos..pos + end, &ios); }
        }
        files.push(("ios/Flutter/AppFrameworkInfo.plist".into(), updated.into_bytes()));
    }
    // Use Edge to Edge off: the app opts out of Android 15's edge-to-edge enforcement in both themes, as FlutterFlow's
    // styles.xml (the attribute exists from API 35: not written under a lower Compile SDK); on: main.dart's
    // SystemChrome call (codegen::main_file).
    for relative in ["android/app/src/main/res/values/styles.xml", "android/app/src/main/res/values-night/styles.xml"] {
        if let Ok(source) = std::fs::read_to_string(dir.join(relative)) {
            files.push((relative.into(), edge_to_edge_styles(&source, !edge_to_edge(p) && compile_sdk(p) >= 35).into_bytes()));
        }
    }
    // The original's project template (assets/codegen/project_template.zip, flutterflow_template/macos/Runner/)
    // grants both DebugProfile and Release `network.client` and `network.server`: without `network.client` the
    // sandboxed app can't reach Google Fonts, APIs, network images, Supabase or Firebase. `flutter create` writes
    // neither key in Release and only `network.server` in DebugProfile.
    for relative in ["macos/Runner/DebugProfile.entitlements", "macos/Runner/Release.entitlements"] {
        if let Ok(source) = std::fs::read_to_string(dir.join(relative)) {
            let updated = ["com.apple.security.network.client", "com.apple.security.network.server"].iter()
                .fold(source, |text, key| entitlement_on(&text, key));
            files.push((relative.into(), updated.into_bytes()));
        }
    }
    let refs = files.iter().map(|(path, bytes)| (path.as_str(), bytes.as_slice())).collect::<Vec<_>>();
    let (_, kept) = crate::codegen::write_generated_bytes(dir, &refs)?;
    Ok(kept)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_uses_selected_platforms_minimums_and_keeps_user_edits() {
        let mut project = Project::blank("Platforms");
        assert_eq!(enabled(&project), vec!["android", "ios", "web"]);
        for (key, value) in [("platform.windows", "true"), ("platform.web", "false"),
            ("android.min_sdk", "21"), ("android.kotlin", "1.9.0"),
            ("android.target_sdk", "36"), ("android.compile_sdk", "36"),
            ("ios.deployment_target", "12.0"), ("ios.ipad", "false"), ("ios.disable_spm", "true")] {
            project.settings.insert(key.into(), value.into());
        }
        assert_eq!(minimum_android(&project), 24);
        assert_eq!(kotlin(&project), "2.2.20");
        assert_eq!(minimum_ios(&project), "15.0");
        assert_eq!(warnings(&project).len(), 3);
        assert!(enabled(&project).contains(&"windows"));
        assert!(!enabled(&project).contains(&"web"));
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/platform-rules");
        let _ = std::fs::remove_dir_all(&dir);
        for (path, contents) in [
            ("android/app/build.gradle.kts", "android {\n    compileSdk = flutter.compileSdkVersion\n    defaultConfig {\n        minSdk = flutter.minSdkVersion\n        targetSdk = flutter.targetSdkVersion\n    }\n}\n"),
            ("android/settings.gradle.kts", "plugins {\n    id(\"org.jetbrains.kotlin.android\") version \"1.9.0\" apply false\n}\n"),
            ("ios/Podfile", "# platform :ios, '13.0'\npost_install do |installer|\n  puts 'Custom hook'\nend\n"),
            ("ios/Runner.xcodeproj/project.pbxproj", "\tIPHONEOS_DEPLOYMENT_TARGET = 13.0;\n\tTARGETED_DEVICE_FAMILY = \"1,2\";\n"),
        ] {
            let file = dir.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, contents).unwrap();
        }
        assert!(patch(&project, &dir).unwrap().is_empty());
        let android = std::fs::read_to_string(dir.join("android/app/build.gradle.kts")).unwrap();
        assert!(android.contains("minSdk = 24"));
        assert!(android.contains("targetSdk = 36"));
        assert!(std::fs::read_to_string(dir.join("android/settings.gradle.kts")).unwrap().contains("version \"2.2.20\" apply false"));
        let podfile = std::fs::read_to_string(dir.join("ios/Podfile")).unwrap();
        assert!(podfile.contains("platform :ios, '15.0'"));
        assert!(podfile.contains("Custom hook"));
        assert!(std::fs::read_to_string(dir.join("ios/Runner.xcodeproj/project.pbxproj")).unwrap().contains("TARGETED_DEVICE_FAMILY = 1;"));
        assert!(crate::codegen::pubspec(&project).text.contains("enable-swift-package-manager: false"));
        assert!(patch(&project, &dir).unwrap().is_empty());
        std::fs::write(dir.join("android/app/build.gradle.kts"), format!("{android}// User edit\n")).unwrap();
        project.settings.insert("android.min_sdk".into(), "26".into());
        assert_eq!(patch(&project, &dir).unwrap(), vec!["android/app/build.gradle.kts"]);
        assert!(std::fs::read_to_string(dir.join("android/app/build.gradle.kts")).unwrap().ends_with("// User edit\n"));
        project.settings.insert("android.kotlin".into(), "2.3.0".into());
        assert_eq!(kotlin(&project), "2.3.0");
    }

    /// A plugin made for an older Android Gradle Plugin (VocoStar's `record: ^4.4.4`) has no namespace: the build stopped
    /// at "Namespace not specified". The root build file gets FlutterFlow's fallback once, before the line that
    /// evaluates :app (an afterEvaluate after it is refused), in Kotlin and in Groovy.
    #[test]
    fn the_root_android_build_file_handles_plugins_without_a_namespace_like_flutterflow() {
        let scaffold = |path: &str| String::from_utf8(crate::platform_scaffold_files::FILES.iter().find(|(p, _)| *p == path).unwrap().1.to_vec()).unwrap();
        let kts = with_plugin_fixes(&scaffold("android/build.gradle.kts"), true);
        let (fixes, app) = (kts.find("if (android.namespace == null) android.namespace = group.toString()").unwrap(), kts.find("project.evaluationDependsOn(\":app\")").unwrap());
        assert!(fixes < app && kts[fixes..app].ends_with("}\n}\n// FullApp: end of the plugin fixes\nsubprojects {\n    "), "{kts}");
        assert_eq!(with_plugin_fixes(&kts, true), kts);
        let older = kts.replace("android.compileSdkVersion(36)", "android.compileSdkVersion(34)");
        assert_eq!(with_plugin_fixes(&older, true), kts);
        let groovy = with_plugin_fixes("allprojects {\n}\nsubprojects {\n    project.evaluationDependsOn(':app')\n}\n", false);
        assert!(groovy.starts_with("allprojects {\n}\n// FullApp: plugins") && groovy.contains("namespace project.group") && groovy.ends_with("subprojects {\n    project.evaluationDependsOn(':app')\n}\n"), "{groovy}");
        // Written by the export, kept once there.
        let project = Project::blank("Plugins");
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/android-plugin-fixes");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("android")).unwrap();
        std::fs::write(dir.join("android/build.gradle.kts"), scaffold("android/build.gradle.kts")).unwrap();
        assert!(patch(&project, &dir).unwrap().is_empty());
        assert_eq!(std::fs::read_to_string(dir.join("android/build.gradle.kts")).unwrap(), kts);
        assert!(patch(&project, &dir).unwrap().is_empty());
        assert_eq!(std::fs::read_to_string(dir.join("android/build.gradle.kts")).unwrap(), kts);
    }

    /// Gradle's settings of an export: `flutter create`'s 8 GB lowered (the Kotlin daemon took as much beside it on a
    /// 16 GB Mac), parallel modules and the build cache added; a value someone chose is kept, and nothing is added twice.
    #[test]
    fn the_export_tunes_gradle_and_keeps_chosen_values() {
        let scaffold = String::from_utf8(crate::platform_scaffold_files::FILES.iter().find(|(p, _)| *p == "android/gradle.properties").unwrap().1.to_vec()).unwrap();
        assert!(scaffold.contains(&format!("org.gradle.jvmargs={FLUTTER_CREATE_JVMARGS}")), "{scaffold}");
        let tuned = gradle_properties(&scaffold);
        assert_eq!(tuned, "org.gradle.jvmargs=-Xmx4G -XX:MaxMetaspaceSize=2G -XX:ReservedCodeCacheSize=512m -XX:+UseParallelGC -XX:+HeapDumpOnOutOfMemoryError\nandroid.useAndroidX=true\nkotlin.daemon.jvmargs=-Xmx2G\norg.gradle.parallel=true\norg.gradle.caching=true\n");
        assert_eq!(gradle_properties(&tuned), tuned);
        let chosen = "org.gradle.jvmargs=-Xmx6144m\norg.gradle.caching=false\n";
        assert_eq!(gradle_properties(chosen), "org.gradle.jvmargs=-Xmx6144m\norg.gradle.caching=false\nkotlin.daemon.jvmargs=-Xmx2G\norg.gradle.parallel=true\n");
    }

    /// A macOS app runs in the App Sandbox: without `network.client`, google_fonts, http calls, network images,
    /// Supabase and Firebase can't connect and the app falls back to the system font.
    #[test]
    fn macos_entitlements_allow_network_connections_like_the_original_template() {
        let project = Project::blank("Mac");
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/macos-entitlements");
        let _ = std::fs::remove_dir_all(&dir);
        let head = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n";
        // what `flutter create` writes
        let debug = format!("{head}\t<key>com.apple.security.app-sandbox</key>\n\t<true/>\n\t<key>com.apple.security.cs.allow-jit</key>\n\t<true/>\n\t<key>com.apple.security.network.server</key>\n\t<true/>\n</dict>\n</plist>\n");
        let release = format!("{head}\t<key>com.apple.security.app-sandbox</key>\n\t<true/>\n</dict>\n</plist>\n");
        std::fs::create_dir_all(dir.join("macos/Runner")).unwrap();
        std::fs::write(dir.join("macos/Runner/DebugProfile.entitlements"), &debug).unwrap();
        std::fs::write(dir.join("macos/Runner/Release.entitlements"), &release).unwrap();
        assert!(patch(&project, &dir).unwrap().is_empty());
        for name in ["DebugProfile", "Release"] {
            let text = std::fs::read_to_string(dir.join(format!("macos/Runner/{name}.entitlements"))).unwrap();
            for key in ["com.apple.security.network.client", "com.apple.security.network.server"] {
                assert_eq!(text.matches(&format!("<key>{key}</key>\n\t<true/>")).count(), 1, "{name}: {key}\n{text}");
            }
            // the sandbox stays on, the rest of the file is kept
            assert!(text.contains("<key>com.apple.security.app-sandbox</key>\n\t<true/>"), "{text}");
            assert!(text.ends_with("</dict>\n</plist>\n"), "{text}");
        }
        assert!(std::fs::read_to_string(dir.join("macos/Runner/DebugProfile.entitlements")).unwrap().contains("<key>com.apple.security.cs.allow-jit</key>"));
        // a second export changes nothing
        let before = std::fs::read_to_string(dir.join("macos/Runner/Release.entitlements")).unwrap();
        assert!(patch(&project, &dir).unwrap().is_empty());
        assert_eq!(std::fs::read_to_string(dir.join("macos/Runner/Release.entitlements")).unwrap(), before);
        // a key someone turned off is turned back on
        std::fs::write(dir.join("macos/Runner/Release.entitlements"), format!("{head}\t<key>com.apple.security.network.client</key>\n\t<false/>\n</dict>\n</plist>\n")).unwrap();
        let _ = std::fs::remove_file(dir.join(".fullapp/generated.json"));
        assert!(patch(&project, &dir).unwrap().is_empty());
        let text = std::fs::read_to_string(dir.join("macos/Runner/Release.entitlements")).unwrap();
        assert!(text.contains("<key>com.apple.security.network.client</key>\n\t<true/>") && !text.contains("<false/>"), "{text}");
        // no macOS target: nothing is created
        let none = dir.join("no-macos");
        std::fs::create_dir_all(&none).unwrap();
        assert!(patch(&project, &none).unwrap().is_empty());
        assert!(!none.join("macos").exists());
    }
}
