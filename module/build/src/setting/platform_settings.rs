//! Platform export rules from FlutterFlow's Project Setup documentation and AOT strings.
pub use fullapp_build_core::setting::platform_settings::*;
use crate::core::model::Project;
use crate::core::project_setting as setting;
use std::path::Path;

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
        // Each of the three is said under its field on the Platforms page: what the export uses instead, or why it's refused.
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

    /// A plugin made for an older Android Gradle Plugin (VocoStar's `record: ^4.4.4`) has no namespace: the build stopped
    /// at "Namespace not specified". The root build file gets FlutterFlow's fallback once, before the line that
    /// evaluates :app (an afterEvaluate after it is refused), in Kotlin and in Groovy.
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
        // Written by the export, kept once there.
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

    /// Gradle's settings of an export: `flutter create`'s 8 GB lowered (the Kotlin daemon took as much beside it on a
    /// 16 GB Mac), parallel modules and the build cache added; a value someone chose is kept, and nothing is added twice.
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

    /// A macOS app runs in the App Sandbox: without `network.client`, google_fonts, http calls, network images,
    /// Supabase and Firebase can't connect and the app falls back to the system font.
    #[test]
    fn macos_entitlements_allow_network_connections_like_the_original_template() {
        let project = Project::blank("Mac");
        let dir = crate::repo::root().join("target/test-scratch/macos-entitlements");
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
