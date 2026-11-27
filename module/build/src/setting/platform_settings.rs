use crate::core::model::Project;
use crate::core::project_setting as setting;
use std::path::Path;

pub const ANDROID_LEGACY_PHOTO_MAX_API: u32 = 32;

pub fn enabled(p: &Project) -> Vec<&'static str> {
    [("android", setting::platform::ANDROID, true), ("ios", setting::platform::IOS, true), ("web", setting::platform::WEB, true),
        ("macos", setting::platform::MACOS, false), ("windows", setting::platform::WINDOWS, false), ("linux", setting::platform::LINUX, false)].into_iter()
        .filter(|(_, key, default)| key.on_or(p, *default))
        .map(|(name, _, _)| name)
        .collect()
}

fn version(value: &str) -> Option<Vec<u32>> {
    value.trim().split('.').map(str::parse).collect::<Result<Vec<u32>, _>>().ok()
        .filter(|parts| !parts.is_empty() && parts.len() <= 3)
}

pub fn version3(value: &str) -> Option<[u32; 3]> {
    let parts = version(value)?;
    (parts.len() == 3 && !value.trim().starts_with('.')).then(|| [parts[0], parts[1], parts[2]])
}

pub const KOTLIN_DEFAULT: &str = "2.2.20";
pub const KOTLIN_MIN: [u32; 3] = [2, 1, 0];

pub fn kotlin(p: &Project) -> String {
    let value = setting::android::KOTLIN.get(p);
    match version(&value) {
        Some(mut parts) => {
            parts.resize(3, 0);
            if parts.as_slice() >= KOTLIN_MIN.as_slice() { value.trim().into() } else { KOTLIN_DEFAULT.into() }
        }
        None => KOTLIN_DEFAULT.into(),
    }
}

pub const IOS_MIN_MAJOR: u32 = 15;

pub fn minimum_ios(p: &Project) -> String {
    let value = setting::ios::DEPLOYMENT_TARGET.get(p);
    match version(&value) {
        Some(parts) if parts[0] >= IOS_MIN_MAJOR => match parts.as_slice() {
            [major] => format!("{major}.0"),
            [major, minor] | [major, minor, 0] => format!("{major}.{minor}"),
            _ => value.trim().into(),
        },
        _ => "15.0".into(),
    }
}

pub const ANDROID_MIN_SDK: u32 = 24;
pub const ANDROID_COMPILE_SDK: u32 = 36;
pub const ANDROID_TARGET_SDK: u32 = 36;

pub fn api_level(value: &str) -> Option<u32> {
    value.trim().parse::<u32>().ok().filter(|n| (1..=100).contains(n))
}
pub fn explicit_sdk(p: &Project, key: &setting::Key) -> Option<u32> { api_level(&key.or(p, "")) }

pub fn minimum_android(p: &Project) -> u32 {
    explicit_sdk(p, &setting::android::MIN_SDK).unwrap_or(ANDROID_MIN_SDK).max(ANDROID_MIN_SDK)
}
pub fn compile_sdk(p: &Project) -> u32 {
    explicit_sdk(p, &setting::android::COMPILE_SDK).filter(|n| *n >= minimum_android(p)).unwrap_or(ANDROID_COMPILE_SDK.max(minimum_android(p)))
}
pub fn target_sdk(p: &Project) -> u32 {
    let compile = compile_sdk(p);
    explicit_sdk(p, &setting::android::TARGET_SDK).filter(|n| *n >= minimum_android(p) && *n <= compile).unwrap_or(ANDROID_TARGET_SDK.min(compile))
}

pub fn edge_to_edge(p: &Project) -> bool { setting::android::EDGE_TO_EDGE.on(p) }

pub fn url_strategy_label(p: &Project) -> &'static str {
    match setting::web::URL_STRATEGY.str(p) { "hash" => "Hash", "none" => "Don't update URL", _ => "Path (default)" }
}

pub fn proxy_url_valid(value: &str) -> bool {
    let value = value.trim();
    let Some(rest) = value.strip_prefix("https://").or_else(|| value.strip_prefix("http://")) else { return false };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    !host.is_empty() && !value.chars().any(char::is_whitespace) && host.split(':').next().is_some_and(|h| h.split('.').all(|l| !l.is_empty()))
}
pub fn cors_proxy_url(p: &Project) -> Option<String> {
    let url = setting::web::CORS_PROXY_URL.get(p);
    (setting::web::CORS_PROXY.str(p) == "Custom Proxy URL" && proxy_url_valid(&url)).then(|| url.trim().to_string())
}

pub const CANVASKIT_BASE_URL: &str = "/canvaskit/";
pub fn canvaskit_url_valid(value: &str) -> bool {
    let value = value.trim();
    if value.chars().any(char::is_whitespace) || !value.ends_with('/') { return false; }
    if value.starts_with("http://") || value.starts_with("https://") { return proxy_url_valid(value); }
    !value.contains("://") && value.chars().all(|c| c.is_ascii_alphanumeric() || "/-_.~%".contains(c))
}
pub fn canvaskit_base_url(p: &Project) -> Option<String> {
    if !setting::web::BUNDLE_CANVASKIT.on(p) { return None; }
    let url = setting::web::CANVASKIT_BASE_URL.get(p);
    Some(if canvaskit_url_valid(&url) { url.trim().to_string() } else { CANVASKIT_BASE_URL.to_string() })
}

pub fn web_build_args(p: &Project) -> Vec<&'static str> {
    if setting::web::WASM.on(p) { vec!["--wasm"] } else { vec![] }
}

pub fn web_bootstrap(p: &Project) -> String {
    let mut config = String::new();
    if setting::web::EMOJI.on(p) { config.push_str("useColorEmoji: true,"); }
    if let Some(url) = canvaskit_base_url(p) { config.push_str(&format!("canvasKitBaseUrl: {},", serde_json::to_string(&url).unwrap_or_default())); }
    format!("{{{{flutter_js}}}}\n{{{{flutter_build_config}}}}\n\n_flutter.loader.load(\n    {{\n        onEntrypointLoaded: async function(engineInitializer) {{\n            // Initialize the Flutter engine\n            let appRunner = await engineInitializer.initializeEngine({{{config}}});\n            // Run the app\n            await appRunner.runApp();\n          }}\n    }}\n);\n")
}
pub const WEB_BOOTSTRAP: &str = "web/flutter_bootstrap.js";

pub fn url_strategy_code(p: &Project) -> Option<(&'static str, &'static str)> {
    if !enabled(p).contains(&"web") { return None; }
    let import = "import 'package:flutter_web_plugins/url_strategy.dart';";
    match setting::web::URL_STRATEGY.str(p) {
        "hash" => None,
        "none" => Some((import, "setUrlStrategy(null);")),
        _ => Some((import, "usePathUrlStrategy();")),
    }
}

pub fn web_image_proxy_file(p: &Project) -> Option<String> {
    let proxy = cors_proxy_url(p).filter(|_| enabled(p).contains(&"web"))?;
    Some(format!("import 'package:flutter/foundation.dart';\n\n/// The CORS proxy of Platforms › Advanced Web Settings.\nconst String corsProxyUrl = {};\n\n/// `url` through the CORS proxy on the web, as it is elsewhere.\nString webImageUrl(String url) => kIsWeb && url.startsWith('http') && !url.startsWith(corsProxyUrl) ? '$corsProxyUrl${{Uri.encodeComponent(url)}}' : url;\n",
        crate::export::codegen::dart_str(&proxy)))
}
pub fn web_image_url(p: &Project, expr: &str) -> String {
    if web_image_proxy_file(p).is_some() { format!("webImageUrl({expr})") } else { expr.to_string() }
}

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

const PLUGIN_FIXES_MARK: &str = "// FullApp: plugins made for an older Android Gradle Plugin";
const PLUGIN_FIXES_END: &str = "// FullApp: end of the plugin fixes\n";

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

const FLUTTER_CREATE_JVMARGS: &str = "-Xmx8G -XX:MaxMetaspaceSize=4G -XX:ReservedCodeCacheSize=512m -XX:+HeapDumpOnOutOfMemoryError";

const GRADLE_SETTINGS: [(&str, &str); 4] = [
    ("org.gradle.jvmargs", "-Xmx4G -XX:MaxMetaspaceSize=2G -XX:ReservedCodeCacheSize=512m -XX:+UseParallelGC -XX:+HeapDumpOnOutOfMemoryError"),
    ("kotlin.daemon.jvmargs", "-Xmx2G"),
    ("org.gradle.parallel", "true"),
    ("org.gradle.caching", "true"),
];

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
            let compile = explicit_sdk(p, &setting::android::COMPILE_SDK).filter(|n| *n >= minimum_android(p));
            let target = explicit_sdk(p, &setting::android::TARGET_SDK).filter(|n| *n >= minimum_android(p) && *n <= compile_sdk(p))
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
        if updated != source { std::fs::write(dir.join("ios/Podfile"), updated)?; }
    }
    if let Ok(source) = std::fs::read_to_string(dir.join("ios/Runner.xcodeproj/project.pbxproj")) {
        let updated = assignment(&source, &["IPHONEOS_DEPLOYMENT_TARGET"], &ios);
        let devices = if setting::ios::IPAD.on(p) { "\"1,2\"" } else { "1" };
        let updated = assignment(&updated, &["TARGETED_DEVICE_FAMILY"], devices);
        let updated = crate::setting::project_setup::dynamic_links::xcode_entitlements(p, &updated);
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
    for relative in ["android/app/src/main/res/values/styles.xml", "android/app/src/main/res/values-night/styles.xml"] {
        if let Ok(source) = std::fs::read_to_string(dir.join(relative)) {
            files.push((relative.into(), edge_to_edge_styles(&source, !edge_to_edge(p) && compile_sdk(p) >= 35).into_bytes()));
        }
    }
    for relative in ["macos/Runner/DebugProfile.entitlements", "macos/Runner/Release.entitlements"] {
        if let Ok(source) = std::fs::read_to_string(dir.join(relative)) {
            let updated = ["com.apple.security.network.client", "com.apple.security.network.server"].iter()
                .fold(source, |text, key| entitlement_on(&text, key));
            files.push((relative.into(), updated.into_bytes()));
        }
    }
    let refs = files.iter().map(|(path, bytes)| (path.as_str(), bytes.as_slice())).collect::<Vec<_>>();
    let (_, kept) = crate::export::codegen::write_generated_bytes(dir, &refs)?;
    Ok(kept)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_uses_selected_platforms_minimums_and_keeps_user_edits() {
        let mut project = Project::blank("Platforms");
        assert_eq!(enabled(&project), vec!["android", "ios", "web"]);
        setting::platform::WINDOWS.set(&mut project, true);
        setting::platform::WEB.set(&mut project, false);
        setting::android::MIN_SDK.set(&mut project, "21");
        setting::android::KOTLIN.set(&mut project, "1.9.0");
        setting::android::TARGET_SDK.set(&mut project, "36");
        setting::android::COMPILE_SDK.set(&mut project, "36");
        setting::ios::DEPLOYMENT_TARGET.set(&mut project, "12.0");
        setting::ios::IPAD.set(&mut project, false);
        setting::ios::DISABLE_SPM.set(&mut project, true);
        assert_eq!(minimum_android(&project), 24);
        assert_eq!(kotlin(&project), "2.2.20");
        assert_eq!(minimum_ios(&project), "15.0");
        let said = [&setting::android::KOTLIN, setting::android::MIN_SDK.key(), &setting::ios::DEPLOYMENT_TARGET].iter()
            .filter(|k| crate::setting::project_setup::platforms::field_note(&project, k).is_some() || crate::setting::project_setup::platforms::field_error(&project, k, &k.or(&project, "")).is_some()).count();
        assert_eq!(said, 3);
        assert!(enabled(&project).contains(&"windows"));
        assert!(!enabled(&project).contains(&"web"));
        let dir = crate::repo::root().join("target/test-scratch/platform-rules");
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
        assert!(crate::export::codegen::pubspec(&project).text.contains("enable-swift-package-manager: false"));
        assert!(patch(&project, &dir).unwrap().is_empty());
        std::fs::write(dir.join("android/app/build.gradle.kts"), format!("{android}// User edit\n")).unwrap();
        setting::android::MIN_SDK.set(&mut project, "26");
        assert_eq!(patch(&project, &dir).unwrap(), vec!["android/app/build.gradle.kts"]);
        assert!(std::fs::read_to_string(dir.join("android/app/build.gradle.kts")).unwrap().ends_with("// User edit\n"));
        setting::android::KOTLIN.set(&mut project, "2.3.0");
        assert_eq!(kotlin(&project), "2.3.0");
    }

    #[test]
    fn the_root_android_build_file_handles_plugins_without_a_namespace_like_flutterflow() {
        let scaffold = |path: &str| String::from_utf8(crate::export::platform_scaffold_files::FILES.iter().find(|(p, _)| *p == path).unwrap().1.to_vec()).unwrap();
        let kts = with_plugin_fixes(&scaffold("android/build.gradle.kts"), true);
        let (fixes, app) = (kts.find("if (android.namespace == null) android.namespace = group.toString()").unwrap(), kts.find("project.evaluationDependsOn(\":app\")").unwrap());
        assert!(fixes < app && kts[fixes..app].ends_with("}\n}\n// FullApp: end of the plugin fixes\nsubprojects {\n    "), "{kts}");
        assert_eq!(with_plugin_fixes(&kts, true), kts);
        let older = kts.replace("android.compileSdkVersion(36)", "android.compileSdkVersion(34)");
        assert_eq!(with_plugin_fixes(&older, true), kts);
        let groovy = with_plugin_fixes("allprojects {\n}\nsubprojects {\n    project.evaluationDependsOn(':app')\n}\n", false);
        assert!(groovy.starts_with("allprojects {\n}\n// FullApp: plugins") && groovy.contains("namespace project.group") && groovy.ends_with("subprojects {\n    project.evaluationDependsOn(':app')\n}\n"), "{groovy}");
        let project = Project::blank("Plugins");
        let dir = crate::repo::root().join("target/test-scratch/android-plugin-fixes");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("android")).unwrap();
        std::fs::write(dir.join("android/build.gradle.kts"), scaffold("android/build.gradle.kts")).unwrap();
        assert!(patch(&project, &dir).unwrap().is_empty());
        assert_eq!(std::fs::read_to_string(dir.join("android/build.gradle.kts")).unwrap(), kts);
        assert!(patch(&project, &dir).unwrap().is_empty());
        assert_eq!(std::fs::read_to_string(dir.join("android/build.gradle.kts")).unwrap(), kts);
    }

    #[test]
    fn the_export_tunes_gradle_and_keeps_chosen_values() {
        let scaffold = String::from_utf8(crate::export::platform_scaffold_files::FILES.iter().find(|(p, _)| *p == "android/gradle.properties").unwrap().1.to_vec()).unwrap();
        assert!(scaffold.contains(&format!("org.gradle.jvmargs={FLUTTER_CREATE_JVMARGS}")), "{scaffold}");
        let tuned = gradle_properties(&scaffold);
        assert_eq!(tuned, "org.gradle.jvmargs=-Xmx4G -XX:MaxMetaspaceSize=2G -XX:ReservedCodeCacheSize=512m -XX:+UseParallelGC -XX:+HeapDumpOnOutOfMemoryError\nandroid.useAndroidX=true\nkotlin.daemon.jvmargs=-Xmx2G\norg.gradle.parallel=true\norg.gradle.caching=true\n");
        assert_eq!(gradle_properties(&tuned), tuned);
        let chosen = "org.gradle.jvmargs=-Xmx6144m\norg.gradle.caching=false\n";
        assert_eq!(gradle_properties(chosen), "org.gradle.jvmargs=-Xmx6144m\norg.gradle.caching=false\nkotlin.daemon.jvmargs=-Xmx2G\norg.gradle.parallel=true\n");
    }

    #[test]
    fn macos_entitlements_allow_network_connections_like_the_original_template() {
        let project = Project::blank("Mac");
        let dir = crate::repo::root().join("target/test-scratch/macos-entitlements");
        let _ = std::fs::remove_dir_all(&dir);
        let head = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n";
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
            assert!(text.contains("<key>com.apple.security.app-sandbox</key>\n\t<true/>"), "{text}");
            assert!(text.ends_with("</dict>\n</plist>\n"), "{text}");
        }
        assert!(std::fs::read_to_string(dir.join("macos/Runner/DebugProfile.entitlements")).unwrap().contains("<key>com.apple.security.cs.allow-jit</key>"));
        let before = std::fs::read_to_string(dir.join("macos/Runner/Release.entitlements")).unwrap();
        assert!(patch(&project, &dir).unwrap().is_empty());
        assert_eq!(std::fs::read_to_string(dir.join("macos/Runner/Release.entitlements")).unwrap(), before);
        std::fs::write(dir.join("macos/Runner/Release.entitlements"), format!("{head}\t<key>com.apple.security.network.client</key>\n\t<false/>\n</dict>\n</plist>\n")).unwrap();
        let _ = std::fs::remove_file(dir.join(".fullapp/generated.json"));
        assert!(patch(&project, &dir).unwrap().is_empty());
        let text = std::fs::read_to_string(dir.join("macos/Runner/Release.entitlements")).unwrap();
        assert!(text.contains("<key>com.apple.security.network.client</key>\n\t<true/>") && !text.contains("<false/>"), "{text}");
        let none = dir.join("no-macos");
        std::fs::create_dir_all(&none).unwrap();
        assert!(patch(&project, &none).unwrap().is_empty());
        assert!(!none.join("macos").exists());
    }
}
