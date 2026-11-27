//! PROJECT SETUP › Project Dependencies, what the page edits and what the export does with it
//! (evidence/settings-parite-20261121/flutterflow/02-project-setup/06-project-dependencies).
//!
//! - Custom pub dependencies (`deps.custom`, rows `[name, constraint]` or `[name, "", source]` for a git or local
//!   path source written as YAML): checked as the original checks them, written to pubspec.yaml (`^1.2.3`, `1.2.3`,
//!   a range, `any`, or the source's YAML block).
//! - Custom class sources (`deps.classes`, rows `[uri, uri]`): library URIs exported by the generated
//!   `custom_classes.dart`.
//! - FullApp libraries (`deps.libraries`, rows `[name, project id, version]`): another local FullApp project
//!   published as a library (`lib.project_id`, `lib.published`, a copy of its content per version in
//!   `lib.release.<version>`). The dependent project keeps a copy of the library's content at the version chosen
//!   (`deps.library.<id>`), its pages' paths and nav bar items (`deps.library_pages`); the export adds the library's
//!   pages, components, custom code, pub dependencies and configuration file snippets to the app (`with_libraries`).
//! - « Dependencies are up to date » compares what pubspec.yaml depends on with what was last resolved
//!   (`deps.resolved`, written by « Update Dependencies »).
//! - pub.dev: suggestions and versions from its public API (`curl`, no credentials), kept in a local cache; an index
//!   embedded in the binary (`dependencies_pub_index.json`, read from pub.dev and the pub cache on 21/11/2026) answers
//!   offline and whenever the settings states are rendered (`settings_parity::rendering`), so they stay the same.
pub use fullapp_build_core::setting::project_setup::dependency::model::*;
use crate::core::model::{Kind, Node, Project};
use crate::core::project_setting as setting;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};

/// The libraries the dependencies offer (the class source drop-down): `package:<name>/<file>.dart` for each package
/// pubspec.yaml depends on.
pub fn available_libraries(p: &Project) -> Vec<String> {
    let mut names: Vec<String> = used_packages(p).into_iter().map(|(n, _)| n).collect();
    names.extend(pub_deps(p).into_iter().map(|d| d.name));
    let mut out = vec![];
    for name in names {
        let files = libraries_of(&name);
        if files.is_empty() { out.push(format!("package:{name}/{name}.dart")); }
        for f in files { out.push(format!("package:{name}/{f}")); }
    }
    out.dedup();
    out
}

/// No network: in the tests and while the settings states are rendered (the embedded index answers).
pub fn offline() -> bool {
    cfg!(test) || crate::gate::settings_parity::rendering()
}

fn spawn(key: String, ctx: Option<egui::Context>, job: impl FnOnce() -> Option<(bool, String, Vec<String>)> + Send + 'static) {
    let new = with_cache(|c| !c.failed.contains(&key) && c.pending.insert(key.clone()));
    if !new { return; }
    std::thread::spawn(move || {
        let result = job();
        with_cache(|c| {
            c.pending.remove(&key);
            if let Some((search, name, list)) = result {
                if search { c.searches.insert(name, list); } else { c.packages.insert(name, list); }
                save_cache(c);
            } else {
                c.failed.insert(key);
            }
        });
        if let Some(ctx) = ctx { ctx.request_repaint(); }
    });
}

/// The pub.dev packages matching what was typed (six at most), as pub.dev's search ranks them.
pub fn search(ctx: Option<&egui::Context>, query: &str) -> Vec<String> {
    let q = query.trim().to_lowercase();
    if q.is_empty() { return vec![]; }
    if let Some(found) = index().searches.get(&q) { return found.clone(); }
    if offline() { return local_search(&q); }
    if let Some(found) = with_cache(|c| c.searches.get(&q).cloned()) { return found; }
    let url = format!("https://pub.dev/api/search?q={}", q.replace(|c: char| !c.is_ascii_alphanumeric() && c != '_', "+"));
    spawn(format!("search:{q}"), ctx.cloned(), move || {
        let v = fetch(&url).ok()??;
        let names: Vec<String> = v.get("packages")?.as_array()?.iter().filter_map(|p| p.get("package")?.as_str().map(String::from)).take(6).collect();
        Some((true, q, names))
    });
    local_search(&query.trim().to_lowercase())
}

/// A package's published versions, newest first (pub.dev's, the index's offline).
pub fn versions(ctx: Option<&egui::Context>, name: &str) -> Versions {
    if let Some(v) = index().packages.get(name) { return Versions::Known(v.clone()); }
    if offline() || name_error(name).is_some() { return Versions::NotFound; }
    if let Some(v) = with_cache(|c| c.packages.get(name).cloned()) { return if v.is_empty() { Versions::NotFound } else { Versions::Known(v) }; }
    let url = format!("https://pub.dev/api/packages/{name}");
    let owned = name.to_string();
    spawn(format!("package:{name}"), ctx.cloned(), move || match fetch(&url) {
        Ok(Some(v)) => {
            let list: Vec<String> = v.get("versions")?.as_array()?.iter().filter(|v| v.get("retracted").and_then(|r| r.as_bool()) != Some(true))
                .filter_map(|v| v.get("version")?.as_str().map(String::from)).rev().collect();
            Some((false, owned, list))
        }
        Ok(None) => Some((false, owned, vec![])),
        Err(_) => None,
    });
    let key = format!("package:{name}");
    with_cache(|c| if c.failed.contains(&key) { Versions::Known(vec![]) }
        else if let Some(v) = c.packages.get(name) { if v.is_empty() { Versions::NotFound } else { Versions::Known(v.clone()) } }
        else { Versions::Loading })
}

/// The top-level libraries of a package (`lib/*.dart`): the index's, else the local pub cache's.
fn libraries_of(name: &str) -> Vec<String> {
    if let Some(l) = index().libraries.get(name) { return l.clone(); }
    if offline() { return vec![]; }
    let home = std::env::var("PUB_CACHE").map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".pub-cache"));
    let dir = home.join("hosted/pub.dev");
    let Ok(entries) = std::fs::read_dir(&dir) else { return vec![] };
    let mut best: Option<(Vec<u64>, std::path::PathBuf)> = None;
    for e in entries.flatten() {
        let file = e.file_name().to_string_lossy().to_string();
        let Some(v) = file.strip_prefix(&format!("{name}-")).filter(|v| v.starts_with(|c: char| c.is_ascii_digit())) else { continue };
        let key = version_key(v).0;
        if best.as_ref().is_none_or(|(k, _)| key > *k) { best = Some((key, e.path())); }
    }
    let Some((_, path)) = best else { return vec![] };
    let mut files: Vec<String> = std::fs::read_dir(path.join("lib")).into_iter().flatten().flatten()
        .map(|e| e.file_name().to_string_lossy().to_string()).filter(|f| f.ends_with(".dart")).collect();
    files.sort();
    files
}

/// The library projects of this computer: the projects published as a library (Publish as Library), but this one.
pub fn catalog<'a>(entries: &'a [crate::studio::ProjectEntry], current: &Project) -> Vec<&'a crate::studio::ProjectEntry> {
    let own = project_id(current);
    entries.iter().filter(|e| project_id(&e.project).is_some_and(|id| Some(&id) != own.as_ref())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blank() -> Project { crate::core::model::project_from_template("Blank", "mytesta") }

    #[test]
    fn hosted_dependencies_are_checked_as_the_original_checks_them() {
        assert_eq!(parse_hosted(""), Err(NAME_EMPTY.into()));
        assert_eq!(parse_hosted("prov"), Err(VERSION_EMPTY.into()));
        assert_eq!(parse_hosted("prov:  "), Err(VERSION_EMPTY.into()));
        assert_eq!(parse_hosted("Mon Paquet: abc"), Err(NAME_CHARS.into()));
        assert_eq!(parse_hosted("1abc: any"), Err(NAME_CHARS.into()));
        assert_eq!(parse_hosted("Provider: any"), Err(NAME_LOWER.into()));
        assert_eq!(parse_hosted("mon_paquet: abc"), Err("Invalid version constraint: abc".into()));
        assert_eq!(parse_hosted("provider: ^6.1.5+1"), Ok(("provider".into(), "^6.1.5+1".into())));
        assert_eq!(parse_hosted("provider: 6.1.5+1"), Ok(("provider".into(), "6.1.5+1".into())));
        assert_eq!(parse_hosted("http: >=1.2.3 <2.0.0"), Ok(("http".into(), ">=1.2.3 <2.0.0".into())));
        assert_eq!(parse_hosted("http:any"), Ok(("http".into(), "any".into())));
        for bad in ["^", "1.2", "^1.2.3 <2.0.0", ">=1.2.3 <2.0.0 <3.0.0", "1.2.3.4", "v1.2.3"] { assert!(!constraint_valid(bad), "{bad}"); }
        for ok in ["6.1.0-dev.1", "^0.0.1", "<2.0.0", ">1.0.0 <=2.0.0"] { assert!(constraint_valid(ok), "{ok}"); }
        // The whole message, where the original cut it at « and can... ».
        assert!(NAME_CHARS.ends_with("cannot start with a number."));
    }

    #[test]
    fn custom_sources_need_a_valid_git_url_or_path() {
        assert_eq!(parse_custom(""), Err(NAME_EMPTY.into()));
        assert_eq!(parse_custom("paquet_inexistant_zz:"), Err(VERSION_EMPTY.into()));
        // The original accepted it (defaut-original): FullApp refuses an address git can't clone.
        assert_eq!(parse_custom("mon_paquet:\n  git:\n    url: pas-une-url"), Err(invalid_git("pas-une-url")));
        assert_eq!(parse_custom("mon_paquet:\n  git:\n    url: https://github.com/me/mon_paquet.git\n    ref: main"),
            Ok(("mon_paquet".into(), "git:\n  url: https://github.com/me/mon_paquet.git\n  ref: main".into())));
        assert_eq!(parse_custom("mon_paquet:\n  git: git@github.com:me/mon_paquet.git").map(|r| r.1), Ok("git: git@github.com:me/mon_paquet.git".into()));
        assert_eq!(parse_custom("local:\n  path: ../local"), Ok(("local".into(), "path: ../local".into())));
        assert_eq!(parse_custom("x:\n  other: 1"), Err(SOURCE_KIND.into()));
        assert_eq!(parse_custom("Bad Name:\n  path: a"), Err(NAME_CHARS.into()));
        assert_eq!(source_kind("git:\n  url: x"), Some("Git"));
        assert_eq!(source_kind("path: ../x"), Some("Path"));
        for ok in ["https://github.com/a/b.git", "ssh://git@host/x", "git@github.com:a/b.git", "file:///tmp/repo"] { assert!(git_url_valid(ok), "{ok}"); }
        for bad in ["pas-une-url", "https://", "github.com/a/b", "a b"] { assert!(!git_url_valid(bad), "{bad}"); }
    }

    #[test]
    fn pub_dependencies_are_saved_read_back_and_written_to_pubspec() {
        let mut p = blank();
        set_pub_deps(&mut p, &[
            PubDep { name: "provider".into(), constraint: "^6.1.5+1".into(), source: String::new() },
            PubDep { name: "dotted_border".into(), constraint: "2.1.0".into(), source: String::new() },
            PubDep { name: "http".into(), constraint: ">=1.2.3 <2.0.0".into(), source: String::new() },
            PubDep { name: "mon_paquet".into(), constraint: String::new(), source: "git:\n  url: https://github.com/me/mon_paquet.git\n  ref: main".into() },
        ]);
        let restored: Project = crate::core::model::project_from_json(&crate::core::model::project_to_json(&p)).unwrap();
        let deps = pub_deps(&restored);
        assert_eq!(deps.len(), 4);
        assert_eq!(deps[3].version_label(), "Git");
        assert_eq!(deps[0].version_label(), "^6.1.5+1");
        assert_eq!(deps[3].text(), "mon_paquet:\n  git:\n    url: https://github.com/me/mon_paquet.git\n    ref: main");
        let pubspec = crate::export::codegen::pubspec(&restored).text;
        assert!(pubspec.contains("\n  provider: ^6.1.5+1\n"), "{pubspec}");
        assert!(pubspec.contains("\n  dotted_border: 2.1.0\n"), "{pubspec}");
        assert!(pubspec.contains("\n  http: '>=1.2.3 <2.0.0'\n"), "{pubspec}");
        assert!(pubspec.contains("\n  mon_paquet:\n    git:\n      url: https://github.com/me/mon_paquet.git\n      ref: main\n"), "{pubspec}");
        assert!(!pubspec.contains("mon_paquet: any"), "{pubspec}");
        // Older rows (`[name, version]`) read as before.
        setting::deps::CUSTOM.set_rows(&mut p, &[vec!["intl".into(), "^0.19.0".into()]]);
        assert_eq!(pub_deps(&p), vec![PubDep { name: "intl".into(), constraint: "^0.19.0".into(), source: String::new() }]);
    }

    #[test]
    fn class_sources_are_checked_saved_and_exported() {
        let mut p = blank();
        assert_eq!(class_source_error(&p, "", None), Some(CLASS_EMPTY.into()));
        assert_eq!(class_source_error(&p, "pas une uri", None), Some(CLASS_SCHEME.into()));
        assert_eq!(class_source_error(&p, "package:", None), Some(CLASS_PATH.into()));
        assert_eq!(class_source_error(&p, "package:intl", None), Some(CLASS_PATH.into()));
        assert_eq!(class_source_error(&p, "package:intl/locale", None), Some(CLASS_DART.into()));
        assert_eq!(class_source_error(&p, "package:nope/nope.dart", None), Some(class_not_dependency("nope")));
        assert_eq!(class_source_error(&p, "package:intl/locale.dart", None), None);
        assert_eq!(class_source_error(&p, "dart:math", None), None);
        assert!(available_libraries(&p).iter().any(|l| l == "package:intl/locale.dart"));
        set_class_sources(&mut p, &["package:intl/locale.dart".into()]);
        assert_eq!(class_source_error(&p, "package:intl/locale.dart", None), Some(CLASS_DUPLICATE.into()));
        assert_eq!(class_source_error(&p, "package:intl/locale.dart", Some(0)), None);
        let restored: Project = crate::core::model::project_from_json(&crate::core::model::project_to_json(&p)).unwrap();
        assert_eq!(class_sources(&restored), vec!["package:intl/locale.dart".to_string()]);
        let file = custom_class_exports(&restored).unwrap();
        assert!(file.path.ends_with("custom_classes.dart") && file.text.contains("export 'package:intl/locale.dart';"));
        set_class_sources(&mut p, &[]);
        assert!(class_sources(&p).is_empty());
    }

    use tests_support::library;

    #[test]
    fn libraries_publish_add_change_version_remove_and_export() {
        let mut lib = library();
        assert_eq!(display_name("waveform-display-qz4b4f"), "Waveform Display");
        assert_eq!(display_name("open-grow-private-4m5us1"), "Open Grow Private");
        assert!(publish(&mut lib, "0.0.1", "first").is_ok());
        assert!(publish(&mut lib, "0.0.1", "again").is_err());
        assert!(publish(&mut lib, "1.0", "").is_err());
        lib.custom_code.retain(|f| f.name != "startAudio");
        assert!(publish(&mut lib, "0.1.0", "").is_ok());
        assert_eq!(published_versions(&lib), vec!["0.1.0".to_string(), "0.0.1".to_string()]);
        let id = new_project_id("My Lib!");
        assert!(id.starts_with("my-lib-") && id.len() == "my-lib-".len() + 6, "{id}");

        let mut p = blank();
        assert!(up_to_date(&p));
        assert_eq!(add_library(&mut p, &lib), Ok(0));
        assert_eq!(add_library(&mut p, &lib), Err(LIBRARY_DUPLICATE.into()));
        assert!(!up_to_date(&p));
        let restored: Project = crate::core::model::project_from_json(&crate::core::model::project_to_json(&p)).unwrap();
        let deps = library_deps(&restored);
        assert_eq!(deps, vec![LibraryDep { name: "Waveform Display".into(), id: "waveform-display-qz4b4f".into(), version: "0.1.0".into() }]);
        let content = vendored(&restored, "waveform-display-qz4b4f").unwrap();
        assert_eq!(content.widgets(), vec!["WaveformDisplay"]);
        assert!(content.actions().is_empty(), "0.1.0 was published without startAudio");
        assert_eq!(content.snippets[0].file(), "Runner.entitlements");
        assert_eq!(content.snippets[0].kind_label(), "Entitlement");
        // Another version: its content.
        set_library_version(&mut p, 0, &lib, "0.0.1").unwrap();
        assert_eq!(vendored(&p, "waveform-display-qz4b4f").unwrap().actions(), vec!["startAudio"]);
        assert!(set_library_version(&mut p, 0, &lib, "9.9.9").is_err());
        // The page's path and nav bar item, saved and read back, then in the export.
        assert_eq!(page_settings(&p, "waveform-display-qz4b4f", "WaveformDemo").path, "waveformDemo");
        assert_eq!(path_error(&p, "waveform-display-qz4b4f", "WaveformDemo", ""), Some(PATH_EMPTY));
        assert_eq!(path_error(&p, "waveform-display-qz4b4f", "WaveformDemo", "a b/c?"), Some(PATH_CHARS));
        assert_eq!(path_error(&p, "waveform-display-qz4b4f", "WaveformDemo", "homePage"), Some(PATH_TAKEN));
        assert_eq!(path_error(&p, "waveform-display-qz4b4f", "WaveformDemo", "audio/demo"), None);
        set_page_settings(&mut p, "waveform-display-qz4b4f", "WaveformDemo", &PageSettings { path: "audio/demo".into(), show: true, label: "Audio".into(),
            icon: "graphic_eq".into(), different: true, active_icon: "music_note".into() });
        let restored: Project = crate::core::model::project_from_json(&crate::core::model::project_to_json(&p)).unwrap();
        let s = page_settings(&restored, "waveform-display-qz4b4f", "WaveformDemo");
        assert_eq!((s.path.as_str(), s.show, s.label.as_str(), s.different), ("audio/demo", true, "Audio", true));
        let merged = with_libraries(&restored);
        let page = merged.pages.iter().find(|pg| pg.name == "WaveformDemo").unwrap();
        assert_eq!(page.route, "/audio/demo");
        assert_eq!(page.nav_item.as_ref().map(|n| n.label.as_str()), Some("Audio"));
        assert_ne!(page.id, merged.pages[0].id);
        assert!(merged.custom_code.iter().any(|f| f.name == "startAudio"));
        let files = crate::export::codegen::all_files(&restored);
        assert!(files.iter().any(|f| f.path == "lib/custom_code/widgets/waveform_display.dart"), "the library's widget is exported");
        assert!(files.iter().any(|f| f.path == "lib/custom_code/actions/start_audio.dart"), "the library's action is exported");
        let pubspec = files.iter().find(|f| f.path == "pubspec.yaml").unwrap();
        assert!(pubspec.text.contains("\n  just_audio: ^0.10.4\n"), "{}", pubspec.text);
        assert!(used_packages(&restored).iter().any(|(n, _)| n == "just_audio"));
        let entitlements = crate::editor::code::file_editor::configuration(&merged);
        assert!(entitlements.files["ios/Runner/Runner.entitlements"].entries.iter().any(|e| e.name == "audioInput"));
        // Removed: nothing of it is left, not even its package (the original kept waveform_display_qz4b4f listed).
        remove_library(&mut p, 0);
        assert!(library_deps(&p).is_empty() && vendored(&p, "waveform-display-qz4b4f").is_none() && !setting::deps::LIBRARY_PAGES.is_set(&p));
        assert!(!used_packages(&p).iter().any(|(n, _)| n == "just_audio"));
        assert!(matches!(with_libraries(&p), Cow::Borrowed(_)));
        assert!(up_to_date(&p));
        add_library(&mut p, &lib).unwrap();
        mark_resolved(&mut p);
        assert!(up_to_date(&p));
    }

    /// The library projects the settings states list (golden/settings_parity/project): the original's three, the
    /// Audio Waveform Display one with its versions. `cargo test write_parity_projects -- --ignored` writes them again.
    fn parity_projects() -> Vec<(&'static str, Project)> {
        let mut waveform = library();
        let mut examples = crate::editor::code::custom::new_file(&waveform, "Widgets");
        examples.name = "WaveformDisplayExamples".into();
        crate::editor::code::custom::update_signature(&mut examples);
        waveform.custom_code.insert(0, examples);
        for v in ["0.0.1", "0.0.2", "0.0.3", "0.0.4", "0.1.0"] { publish(&mut waveform, v, "").unwrap(); }
        let mut superboard = crate::core::model::project_from_template("Blank", "SuperBoard");
        setting::lib::PROJECT_ID.set(&mut superboard, "open-grow-private-4m5us1");
        publish(&mut superboard, "1.0.0", "").unwrap();
        let mut music = crate::core::model::project_from_template("Blank", "Custom Music Player Widget With Advanced Features");
        setting::lib::PROJECT_ID.set(&mut music, "music-player-library-jwsrtr");
        publish(&mut music, "0.0.1", "").unwrap();
        for p in [&mut waveform, &mut superboard, &mut music] {
            let mut rows_p = setting::lib::PUBLISHED.rows(p);
            for r in &mut rows_p { if r.len() > 1 { r[1] = "1763700000".into(); } }
            setting::lib::PUBLISHED.set_rows(p, &rows_p);
            p.updated = 1763700000;
        }
        vec![("superboard.json", superboard), ("music_player.json", music), ("audio_waveform_display.json", waveform)]
    }

    #[test]
    #[ignore]
    fn write_parity_projects() {
        let dir = crate::gate::settings_parity::states_folder().join("project");
        std::fs::create_dir_all(&dir).unwrap();
        for (file, p) in parity_projects() { std::fs::write(dir.join(file), crate::core::model::project_to_json(&p)).unwrap(); }
    }

    #[test]
    fn the_parity_projects_are_local_library_projects() {
        let dir = crate::gate::settings_parity::states_folder().join("project");
        for (file, id, versions) in [("superboard.json", "open-grow-private-4m5us1", 1), ("music_player.json", "music-player-library-jwsrtr", 1),
            ("audio_waveform_display.json", "waveform-display-qz4b4f", 5)] {
            let p = crate::core::model::project_from_json(&std::fs::read_to_string(dir.join(file)).unwrap()).unwrap();
            assert_eq!(project_id(&p).as_deref(), Some(id));
            assert_eq!(published_versions(&p).len(), versions);
        }
        let p = crate::core::model::project_from_json(&std::fs::read_to_string(dir.join("audio_waveform_display.json")).unwrap()).unwrap();
        let c = release(&p, "0.1.0").unwrap();
        assert_eq!((c.pages.len(), c.widgets().len(), c.actions().len(), c.snippets.len()), (1, 2, 1, 1));
    }

    #[test]
    fn the_embedded_index_answers_offline() {
        assert_eq!(search(None, "prov"), ["path_provider", "provider", "path_provider_windows", "flutter_svg_provider", "path_provider_android", "android_path_provider"]);
        assert!(search(None, "paquet_inexistant_zz").is_empty());
        let Versions::Known(v) = versions(None, "provider") else { panic!() };
        assert_eq!(&v[..3], ["6.1.5+1", "6.1.5", "6.1.4"]);
        assert_eq!(latest(&v), Some("6.1.5+1".into()));
        assert_eq!(versions(None, "paquet_inexistant_zz"), Versions::NotFound);
        assert_eq!(latest(&["2.0.0-dev".into(), "1.0.0".into()]), Some("1.0.0".into()));
    }

    #[test]
    fn the_fullapp_pub_dependencies_are_the_exported_ones() {
        let mut p = blank();
        let used = used_packages(&p);
        for name in ["google_fonts", "intl", "provider", "shared_preferences", "url_launcher"] { assert!(used.iter().any(|(n, _)| n == name), "{name}: {used:?}"); }
        assert!(!used.iter().any(|(n, _)| n == "flutter" || n == "flutter_localizations"));
        set_pub_deps(&mut p, &[PubDep { name: "dio".into(), constraint: "^5.0.0".into(), source: String::new() }]);
        assert!(!used_packages(&p).iter().any(|(n, _)| n == "dio"), "a custom dependency has its own tab");
    }
}
