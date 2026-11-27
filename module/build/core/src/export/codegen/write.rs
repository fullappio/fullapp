//! Writing the export to disk, keeping the files changed by hand.

use super::*;

/// Write generated files, but keep any file changed since FullApp last wrote it (by the person or a coding agent):
/// what FullApp wrote is remembered in `.fullapp/generated.json` (path → hash). Returns how many files were
/// written and which were kept.
pub fn write_generated(dir: &std::path::Path, files: &[CodeFile]) -> std::io::Result<(usize, Vec<String>)> {
    let bytes: Vec<_> = files.iter().map(|f| (f.path.as_str(),f.text.as_bytes())).collect();
    write_generated_bytes(dir,&bytes)
}

/// What `dart format` made of the files FullApp wrote (`.fullapp/formatted.json`, path → [hash of the generated
/// text, hash once formatted]): a file still holding the formatted version of the same generated text is the
/// builder's, unchanged.
type Formatted = std::collections::BTreeMap<String, (String, String)>;

fn read_json<T: serde::de::DeserializeOwned + Default>(path: &std::path::Path) -> T {
    std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn write_json(path: &std::path::Path, value: &impl serde::Serialize) -> std::io::Result<()> {
    if let Some(parent) = path.parent() { std::fs::create_dir_all(parent)?; }
    std::fs::write(path, serde_json::to_string_pretty(value).unwrap_or_default())
}

/// Image assets use the same edit protection as source files. A file that already holds what would be written (or
/// its formatted version, after Local Run's `dart format`) isn't written again: its date stays, so Flutter doesn't
/// compile it again (a Run rewrote all of them, and `dart format` then rewrote them a second time).
pub fn write_generated_bytes(dir: &std::path::Path, files: &[(&str,&[u8])]) -> std::io::Result<(usize, Vec<String>)> {
    let rec_path = dir.join(".fullapp/generated.json");
    let formatted_path = dir.join(".fullapp/formatted.json");
    let mut rec: std::collections::BTreeMap<String, String> = read_json(&rec_path);
    let mut formatted: Formatted = read_json(&formatted_path);
    let mut kept = vec![];
    let mut written = 0;
    for (relative,bytes) in files {
        let path = dir.join(relative);
        let generated = crate::run::localrun::podfile_hash(bytes);
        if let Ok(cur) = std::fs::read(&path) {
            let current = crate::run::localrun::podfile_hash(&cur);
            let last = rec.get(*relative);
            if cur == *bytes {
                rec.insert(relative.to_string(), current);
                formatted.remove(*relative);
                continue;
            }
            if last == Some(&current) && formatted.get(*relative) == Some(&(generated.clone(), current.clone())) { continue; }
            if last.is_some_and(|last| *last != current) {
                kept.push(relative.to_string());
                continue;
            }
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, bytes)?;
        rec.insert(relative.to_string(), generated);
        formatted.remove(*relative);
        written += 1;
    }
    write_json(&rec_path, &rec)?;
    write_json(&formatted_path, &formatted)?;
    Ok((written, kept))
}

/// The generated code FullApp wrote in `dir` and nobody changed since (path, hash of what it wrote), before
/// `dart format` runs on it (`record_formatted`).
pub fn unchanged_since_written(dir: &std::path::Path) -> Vec<(String, String)> {
    let rec: std::collections::BTreeMap<String, String> = read_json(&dir.join(".fullapp/generated.json"));
    rec.into_iter().filter(|(path, hash)| is_generated_code(path)
        && std::fs::read(dir.join(path)).is_ok_and(|cur| crate::run::localrun::podfile_hash(&cur) == *hash)).collect()
}

/// After `dart format` changed the files `before` held as FullApp wrote them: their formatted version is the
/// builder's too, so the next export neither takes them for hand edits (it kept them all, 108 errors on VocoStar, and
/// the app no longer followed the builder) nor writes them again when their generated text didn't change.
pub fn record_formatted(dir: &std::path::Path, before: &[(String, String)]) -> std::io::Result<()> {
    let rec_path = dir.join(".fullapp/generated.json");
    let formatted_path = dir.join(".fullapp/formatted.json");
    let mut rec: std::collections::BTreeMap<String, String> = read_json(&rec_path);
    let mut formatted: Formatted = read_json(&formatted_path);
    for (path, written) in before {
        let Ok(cur) = std::fs::read(dir.join(path)) else { continue };
        let now = crate::run::localrun::podfile_hash(&cur);
        // Changed by someone else since `before`: still theirs.
        if rec.get(path) != Some(written) || now == *written { continue; }
        let generated = formatted.get(path).map(|(generated, _)| generated.clone()).unwrap_or_else(|| written.clone());
        rec.insert(path.clone(), now.clone());
        formatted.insert(path.clone(), (generated, now));
    }
    write_json(&rec_path, &rec)?;
    write_json(&formatted_path, &formatted)
}

/// "Lock" one file someone changed: "Locking will overwrite the file with the version generated by FlutterFlow
/// Studio." (0x42850f0). It follows the builder again from then on.
pub fn lock_file(project: &Project, dir: &std::path::Path, path: &str) -> std::io::Result<()> {
    let files = all_files(project);
    let f = files.iter().find(|f| f.path == path).ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, format!("{path} isn't generated by the builder")))?;
    let rec_path = dir.join(".fullapp/generated.json");
    let mut rec: std::collections::BTreeMap<String, String> = std::fs::read_to_string(&rec_path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    std::fs::write(dir.join(&f.path), &f.text)?;
    rec.insert(f.path.clone(), crate::run::localrun::podfile_hash(f.text.as_bytes()));
    std::fs::write(&rec_path, serde_json::to_string_pretty(&rec).unwrap_or_default())
}

/// Export, saying which files were kept because someone changed them.
pub fn export_report(project: &Project, dir: &std::path::Path) -> std::io::Result<(usize, Vec<String>)> {
    // The first group of problems that blocks the export (crate::core::diagnostics::export_groups).
    if let Some(group) = crate::core::diagnostics::export_groups(project).into_iter().find(|group| !group.is_empty()) {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, group.join("\n")));
    }
    // With the FullApp libraries it depends on (their configuration file snippets go to the platform files too).
    let merged = crate::setting::project_setup::dependency::model::with_libraries(project);
    let project = &*merged;
    let files = all_files(project);
    let mut images = crate::render::media::export_files(project)?;
    // App Assets' launcher icons and launch screen colour, over the platform folders' defaults.
    images.extend(crate::setting::general::app_assets::icon_files(project));
    images.extend(crate::setting::app_setting::live_activity::export::binary_files(project));
    if crate::editor::property::inspector_export::uses_sqlite(project) || crate::setting::integration::sqlite::exported(project) {
        images.push(("assets/database.db".into(),std::fs::read(crate::render::media::local_path(&crate::core::project_setting::sqlite::DATABASE.str(project)))?));
    }
    let export_files = crate::editor::code::file_editor::for_export(project, dir, &files);
    crate::editor::code::file_editor::validate_export(&export_files)?;
    let (_, mut kept) = write_generated(dir, &export_files)?;
    let image_bytes: Vec<_> = images.iter().map(|(p,b)| (p.as_str(),b.as_slice())).collect();
    let (_, image_kept) = write_generated_bytes(dir,&image_bytes)?;
    kept.extend(image_kept);
    let preserved = crate::editor::code::file_editor::preserve_kept(dir, &kept);
    // The rest of each platform's folder, as `flutter create` writes it, where the folder doesn't have it yet.
    let scaffold = crate::export::platform_scaffold::write_missing(project, dir)?;
    crate::setting::app_setting::mobile_deployment::patch_xcode(project, dir)?;
    crate::setting::app_setting::live_activity::export::patch_xcode(project, dir)?;
    crate::setting::project_setup::permission::model::patch_permissions(dir, &crate::setting::project_setup::permission::model::permissions(project));
    crate::setting::integration::admob::patch_admob(project, dir);
    kept.extend(crate::setting::platform_settings::patch(project, dir)?);
    crate::editor::code::file_editor::restore_kept(preserved)?;
    crate::editor::code::file_editor::finish_export(project, dir, &kept)?;
    crate::setting::app_setting::live_activity::export::patch_native(project, dir)?;
    let skills = crate::ai::skills::sync_workspace(project, dir)?;
    Ok((files.len()+images.len()+skills+scaffold, kept))
}

/// Generated code is not edited by hand (PLAN_MIGRATION.md phase 7): of the files an export kept because someone
/// changed them, the generated Dart and pubspec.yaml are each reported as an error, which says where custom code goes.
/// The changed file itself is never overwritten nor deleted (Lock gives the generated version back). Platform files and
/// images keep the plain notice: native edits have their own editor (crate::editor::code::file_editor), as in FlutterFlow.
pub fn hand_edit_errors(kept: &[String]) -> Vec<String> {
    kept.iter().filter(|path| is_generated_code(path)).map(|path| format!(
        "{path} was changed outside FullApp since it was generated: generated files aren't edited by hand. Put custom \
         code in lib/custom_code/ (Custom Code), then Lock {path} to get the generated version back. Your version is kept \
         until then, and no longer follows the builder."
    )).collect()
}

/// Generated code: the Dart under lib/ and pubspec.yaml (not the platform files nor the images).
pub fn is_generated_code(path: &str) -> bool {
    path.starts_with("lib/") || path == "pubspec.yaml"
}

pub fn export(project: &Project, dir: &std::path::Path) -> std::io::Result<usize> {
    export_report(project, dir).map(|(count, _)| count)
}
