//! The platform folders of an exported app (android/, ios/, web/, macos/, windows/, linux/) as `flutter create`
//! makes them, around the files the export writes itself (AndroidManifest.xml, build.gradle, Info.plist, Podfile…).
//!
//! « Download Code » wrote only those files: in an empty folder, android/ had no Gradle settings, wrapper nor
//! resources, ios/ no Xcode project, web/ no index.html, and the app didn't build for any of them (`flutter build apk`:
//! "Build failed due to use of deleted Android v1 embedding"). FlutterFlow's downloaded code holds the whole folders.
//! Only Local Run, which runs `flutter create` first, built. The export now writes, for each enabled platform
//! (`platform_settings::enabled`), the scaffold's files that the folder doesn't have yet: never one the person already
//! has, nor one the export writes itself.

/// The scaffold's placeholders, as `flutter create` was run to make it.
const ORG: &str = "com.ffscaffoldorg";
const PACKAGE: &str = "ffscaffoldpkg";

/// The scaffold's files for `project`'s enabled platforms: path in the app's folder, then bytes with the project's
/// names in place of the placeholders.
pub fn files(project: &crate::model::Project) -> Vec<(String, Vec<u8>)> {
    let platforms = crate::platform_settings::enabled(project);
    let bundle = crate::model::bundle_id(project);
    let org = bundle.rsplit_once('.').map(|(org, _)| org.to_string()).unwrap_or_else(|| ORG.to_string());
    crate::platform_scaffold_files::FILES.iter()
        .filter(|(path, _)| path.split('/').next().is_some_and(|p| platforms.contains(&p)))
        .map(|(path, bytes)| {
            let path = path.replace("gitignore.template", ".gitignore");
            let bytes = match std::str::from_utf8(bytes) {
                Ok(text) => text.replace(&format!("{ORG}.{PACKAGE}"), &bundle).replace(ORG, &org).replace(PACKAGE, &project.package_name).into_bytes(),
                Err(_) => bytes.to_vec(),
            };
            (path, bytes)
        })
        .collect()
}

/// Write into `dir` the scaffold's files it doesn't have (gradlew executable); the number written.
pub fn write_missing(project: &crate::model::Project, dir: &std::path::Path) -> std::io::Result<usize> {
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
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/platform_scaffold");
        fn walk(dir: &std::path::Path, root: &std::path::Path, out: &mut Vec<String>) {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                if e.path().is_dir() { walk(&e.path(), root, out) } else { out.push(e.path().strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/")) }
            }
        }
        let mut on_disk = vec![];
        walk(&root, &root, &mut on_disk);
        on_disk.sort();
        let listed: Vec<String> = crate::platform_scaffold_files::FILES.iter().map(|(p, _)| p.to_string()).collect();
        assert_eq!(on_disk, listed);
    }

    /// The scaffold never stands for a file the export writes itself, and carries the project's names.
    #[test]
    fn the_scaffold_leaves_the_exports_files_and_names_the_project() {
        let mut p = crate::model::Project::blank("Shop");
        p.package_name = "my_shop".into();
        for platform in ["macos", "windows", "linux"] { p.settings.insert(format!("platform.{platform}"), "true".into()); }
        let scaffold = files(&p);
        let generated: std::collections::HashSet<String> = crate::codegen::all_files(&p).into_iter().map(|f| f.path).collect();
        for (path, _) in &scaffold { assert!(!generated.contains(path), "{path} is written by the export"); }
        let text = |path: &str| String::from_utf8(scaffold.iter().find(|(p, _)| p == path).unwrap_or_else(|| panic!("{path}")).1.clone()).unwrap();
        assert!(text("ios/Runner.xcodeproj/project.pbxproj").contains(&format!("PRODUCT_BUNDLE_IDENTIFIER = {};", crate::model::bundle_id(&p))));
        assert!(text("web/index.html").contains("my_shop") && !text("web/index.html").contains(PACKAGE));
        assert!(text("linux/CMakeLists.txt").contains("set(BINARY_NAME \"my_shop\")"));
        assert!(scaffold.iter().any(|(p, _)| p == "android/.gitignore") && scaffold.iter().any(|(p, _)| p == "android/gradlew"));
        assert!(scaffold.iter().all(|(_, b)| !String::from_utf8_lossy(b).contains("ffscaffold")));
    }

    #[test]
    fn an_app_name_is_escaped_as_an_android_string() {
        assert_eq!(android_string("L'app \"été\" <b> & ${x} \\ $"), "L\\'app \\\"été\\\" &lt;b&gt; &amp; ${x} \\\\ $");
        assert_eq!(android_string("@string/x"), "\\@string/x");
        assert_eq!(android_string("?attr a?b"), "\\?attr a?b");
    }
}
