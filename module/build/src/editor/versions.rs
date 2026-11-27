//! Local versions and automatic snapshots, corresponding to reference 364–365.
//! These are project backups; they do not impersonate remote Git commits.
use crate::{studio::*, core::model::*};
use egui::{RichText, Ui};
use serde::{Deserialize, Serialize};
use std::{io, path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};
use crate::studio::dialogs::Dialogs;
use crate::editor::Editor;
use crate::editor::preview::PreviewState;
use crate::editor::data::schema::SchemaUi;

const AUTO_INTERVAL_MS: u64 = 5 * 60 * 1000;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snapshot {
    pub created_ms: u64,
    pub label: String,
    pub automatic: bool,
    pub project: Project,
}

#[derive(Default)]
pub struct VersionsUi {
    pub open: bool,
    loaded: Option<PathBuf>,
    entries: Vec<Snapshot>,
    selected: usize,
    label: String,
    error: String,
    tab: usize,
}

fn directory(path: &Path) -> PathBuf { path.with_extension("history") }
fn millis() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64 }

pub fn list(path: &Path) -> io::Result<Vec<Snapshot>> {
    let dir = directory(path);
    if !dir.exists() { return Ok(vec![]); }
    let mut out = vec![];
    for entry in std::fs::read_dir(dir)? {
        let file = entry?.path();
        if file.extension().and_then(|s| s.to_str()) != Some("json") { continue; }
        // A malformed snapshot does not hide the remaining usable versions.
        if let Some(snapshot) = read_snapshot(&std::fs::read(file)?) { out.push(snapshot); }
    }
    out.sort_by_key(|s| std::cmp::Reverse(s.created_ms));
    Ok(out)
}

/// A saved snapshot, its project brought up to the current format like any project file (model::project_from_value).
fn read_snapshot(bytes: &[u8]) -> Option<Snapshot> {
    let mut v: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    let project = project_from_value(v.get_mut("project")?.take()).ok()?;
    Some(Snapshot { created_ms: v.get("created_ms")?.as_u64()?, label: v.get("label")?.as_str()?.into(), automatic: v.get("automatic")?.as_bool()?, project })
}

pub fn capture(path: &Path, project: &Project, label: &str, automatic: bool) -> io::Result<()> {
    let snapshot = Snapshot { created_ms: millis(), label: label.trim().into(), automatic, project: project.clone() };
    let dir = directory(path);
    std::fs::create_dir_all(&dir)?;
    let name = format!("{}-{}.json", snapshot.created_ms, new_id());
    let target = dir.join(name);
    // Its project as a project file saves it (compact widgets), read back by read_snapshot.
    let saved = serde_json::json!({ "created_ms": snapshot.created_ms, "label": snapshot.label, "automatic": snapshot.automatic, "project": project_to_value(&snapshot.project) });
    fullapp_store::atomic_write(&target, &serde_json::to_vec_pretty(&saved)?)
}

/// Keep the previous saved state before replacing it. Ignore the save timestamp
/// when detecting changes, and limit automatic snapshots to one per five minutes.
pub fn before_save(path: &Path, next: &Project) -> io::Result<()> {
    if !path.exists() { return Ok(()); }
    let Ok(previous) = crate::core::model::project_from_json(&String::from_utf8_lossy(&std::fs::read(path)?)) else { return Ok(()) };
    let mut comparable = previous.clone();
    comparable.updated = next.updated;
    if comparable == *next { return Ok(()); }
    let entries = list(path)?;
    let last = entries.iter().filter(|s| s.automatic).map(|s| s.created_ms).max();
    if last.is_none_or(|last| millis().saturating_sub(last) >= AUTO_INTERVAL_MS) {
        capture(path, &previous, "Automatic snapshot", true)?;
    }
    Ok(())
}

fn reload(state: &mut VersionsUi, path: &Path) {
    match list(path) {
        Ok(entries) => {
            state.entries = entries;
            state.selected = state.entries.iter().position(|s| s.automatic == (state.tab == 1)).unwrap_or(0);
            state.loaded = Some(path.to_owned()); state.error.clear();
        }
        Err(error) => state.error = error.to_string(),
    }
}

fn contents(ui: &mut Ui, state: &mut VersionsUi, width: f32, height: f32) -> Option<Snapshot> {
    let before = state.tab;
    crate::editor::data::schema::tabs(ui, &mut state.tab, &["Saved versions", "Automatic snapshots"]);
    if before != state.tab { state.selected = state.entries.iter().position(|s| s.automatic == (state.tab == 1)).unwrap_or(0); }
    let mut restore = None;
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(egui::vec2(width * 0.48, height), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.set_width(width * 0.48);
            egui::ScrollArea::vertical().id_salt("version_list").max_height(height).show(ui, |ui| {
                let mut any = false;
                for (i, snapshot) in state.entries.iter().enumerate().filter(|(_, s)| s.automatic == (state.tab == 1)) {
                    any = true;
                    if ui.add_sized([ui.available_width(), 46.0], egui::Button::new(format!("{}\n{}", snapshot.label, crate::studio::ago(snapshot.created_ms / 1000))).selected(state.selected == i)).clicked() { state.selected = i; }
                }
                if !any { ui.label(RichText::new("No saved versions yet.").color(MUTED)); }
            });
        });
        ui.separator();
        ui.allocate_ui_with_layout(egui::vec2(width * 0.46, height), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.set_width(width * 0.46);
            if let Some(snapshot) = state.entries.get(state.selected).filter(|s| s.automatic == (state.tab == 1)) {
                ui.label(RichText::new(&snapshot.label).strong().size(17.0));
                ui.label(RichText::new(crate::studio::ago(snapshot.created_ms / 1000)).color(MUTED));
                ui.add_space(12.0);
                ui.label(format!("Project: {}", snapshot.project.name));
                ui.label(format!("{} pages · {} components", snapshot.project.pages.len(), snapshot.project.components.len()));
                ui.label(format!("{} widget themes", snapshot.project.theme.widgets.len()));
                ui.add_space(16.0);
                if ui.button("Restore version").clicked() { restore = Some(snapshot.clone()); }
                ui.label(RichText::new("Your current project is backed up before restoring. You can also undo the restore.").size(12.0).color(MUTED));
            }
        });
    });
    restore
}

pub fn window(schema: &mut SchemaUi, preview: &mut PreviewState, dialogs: &mut Dialogs, versions: &mut VersionsUi, editor: &mut Editor, ctx: &egui::Context) {
    if !versions.open { return; }
    let Some(path) = editor.path.clone() else {
        versions.open = false;
        editor.toast("Save this project before opening its version history.");
        return;
    };
    if versions.loaded.as_ref() != Some(&path) { reload(versions, &path); }
    let mut close = false;
    let mut save = false;
    let mut restore = None;
    let w = (ctx.content_rect().width() - 120.0).clamp(600.0, 900.0);
    let h = (ctx.content_rect().height() - 290.0).clamp(190.0, 490.0);
    egui::Modal::new(egui::Id::new("version_history")).show(ctx, |ui| {
        ui.set_width(w);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Version history").size(22.0).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| if ui.button("Close").clicked() { close = true; });
        });
        ui.label(RichText::new("Local versions are stored with this project. Automatic snapshots keep the previous saved state, at most once every five minutes.").size(12.0).color(MUTED));
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut versions.label).hint_text("Version description").desired_width(w - 160.0));
            if ui.add_enabled(!versions.label.trim().is_empty(), egui::Button::new("Save version").fill(ACCENT)).clicked() { save = true; }
        });
        ui.add_space(12.0);
        restore = contents(ui, versions, w, h);
        if !versions.error.is_empty() { ui.label(RichText::new(&versions.error).color(RED)); }
    });
    if save {
        match capture(&path, &editor.project, &versions.label, false) {
            Ok(()) => { versions.label.clear(); versions.tab = 0; reload(versions, &path); }
            Err(error) => versions.error = error.to_string(),
        }
    }
    if let Some(snapshot) = restore {
        match capture(&path, &editor.project, "Before restore", false) {
            Ok(()) => {
                // A version saved before the custom code said the standard names was rewritten when read: said once
                // (Edit › Undo undoes the restore).
                let mut restored = snapshot.project;
                dialogs.code_rewrites = std::mem::take(&mut restored.code_rewrites);
                editor.project.replace(restored);
                dialogs.code_rewrite_undo = false;
                bump_ids(&editor.project);
                editor.fix_editing();
                preview.running = None;
                editor.flow_editor = None;
                schema.theme_editor = None;
                editor.dirty_at = Some(editor.time);
                reload(versions, &path);
                editor.toast("Version restored. Your previous project is saved in history.");
            }
            Err(error) => versions.error = error.to_string(),
        }
    }
    if close || ctx.input(|i| i.key_pressed(egui::Key::Escape)) { versions.open = false; versions.loaded = None; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snapshots_preserve_previous_data_and_can_restore_after_reopening() {
        let dir = std::env::temp_dir().join(format!("fullapp-history-{}-{}", std::process::id(), new_id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("project.json");
        let original = Project::blank("Before");
        crate::studio::save_project(&path, &original).unwrap();
        let mut changed = original.clone(); changed.name = "After".into();
        crate::studio::save_project(&path, &changed).unwrap();
        let versions = list(&path).unwrap();
        assert_eq!(versions.len(), 1);
        assert_eq!(versions[0].project.name, "Before");
        crate::studio::save_project(&path, &changed).unwrap();
        assert_eq!(list(&path).unwrap().len(), 1);
        capture(&path, &changed, "Manual", false).unwrap();
        assert_eq!(list(&path).unwrap().len(), 2);
        crate::studio::save_project(&path, &versions[0].project).unwrap();
        let reopened = project_from_json(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(reopened, original);
        std::fs::write(directory(&path).join("bad.json"), "broken").unwrap();
        assert_eq!(list(&path).unwrap().len(), 2);
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// A snapshot keeps its project as a project file does (format 2, compact widgets) and reads back the same; one
    /// saved by an earlier build (format 1, whole widgets) still reads.
    #[test]
    fn snapshots_are_saved_compact_and_older_ones_still_read() {
        let dir = std::env::temp_dir().join(format!("fullapp-history-format-{}-{}", std::process::id(), new_id()));
        let path = dir.join("project.json");
        let mut p = crate::export::codegen::kitchen_sink();
        // A Barcode of an older file without a value of its own keeps the older default (format 7): each has its own here.
        // Likewise each row a format-8 file leaves at its default (format 8 changed some): each has its own value here.
        for page in &mut p.pages {
            page.root.walk_mut(&mut |n| {
                if n.kind == crate::core::model::Kind::Barcode { n.props.spec.entry("value".into()).or_insert_with(|| "https://fullapp.dev".into()); }
                // A TextField of an older file without a focus colour gets Primary (format 8 made it transparent).
                if n.kind == crate::core::model::Kind::TextField { n.props.text_field_mut().focus_border_color = crate::core::model::ColorRef::theme("Primary"); }
                for row in crate::editor::property::widget_specs::rows(n.kind).iter().filter(|r| !r.key.is_empty() && !matches!(r.f, crate::editor::property::widget_specs::F::Head)) {
                    let value = crate::editor::property::widget_specs::raw(&n.props, n.kind, row.key);
                    n.props.spec.entry(row.key.into()).or_insert(value);
                }
            });
        }
        capture(&path, &p, "Compact", false).unwrap();
        let file = std::fs::read_dir(directory(&path)).unwrap().flatten().next().unwrap().path();
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains(&format!("\"format_version\": {}", crate::core::model::PROJECT_FORMAT)) && text.len() * 5 < serde_json::to_string_pretty(&p).unwrap().len());
        let versions = list(&path).unwrap();
        assert!(versions.len() == 1 && versions[0].label == "Compact" && versions[0].project == p);
        // As an earlier build wrote it.
        let mut whole = serde_json::to_value(&p).unwrap();
        whole["format_version"] = 1.into();
        std::fs::write(directory(&path).join("1-older.json"), serde_json::json!({ "created_ms": 1, "label": "Older", "automatic": true, "project": whole }).to_string()).unwrap();
        let versions = list(&path).unwrap();
        let mut why = String::new();
        if versions.len() == 2 {
            for (a, b) in versions[1].project.pages.iter().zip(&p.pages) { why += &crate::widget::node_diff(&a.root, &b.root); }
            if why.is_empty() && versions[1].project.settings != p.settings {
                why = format!("settings differ: {:?} vs {:?}", versions[1].project.settings, p.settings);
            }
        }
        assert!(versions.len() == 2 && versions[1].label == "Older" && versions[1].project == p, "older project differs: {why}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn restore_button_backs_up_the_current_project_and_can_be_undone() {
        let dir = std::env::temp_dir().join(format!("fullapp-history-ui-{}-{}", std::process::id(), new_id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("project.json");
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        app.project.setup().name = "Current project".into();
        let mut older = app.project.clone(); older.name = "Previous project".into();
        capture(&path, &older, "Before editing", false).unwrap();
        app.path = Some(path.clone()); app.versions.open = true;
        crate::gate::audit::ui_test::click(&ctx, &mut app, [1100.0, 700.0], "Restore version");
        assert_eq!(app.project.name, "Previous project");
        assert!(list(&path).unwrap().iter().any(|s| s.label == "Before restore" && s.project.name == "Current project"));
        crate::gate::audit::ui_test::frame(&ctx, &mut app, [1100.0, 700.0], vec![]);
        app.do_undo();
        assert_eq!(app.project.name, "Current project");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn failed_save_is_reported_and_keeps_the_original_file() {
        let dir = std::env::temp_dir().join(format!("fullapp-save-error-{}-{}", std::process::id(), new_id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("project.json");
        let p = Project::blank("Keep this");
        crate::studio::save_project(&path, &p).unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).unwrap();
        let mut changed = p.clone(); changed.name = "New".into();
        let saved = crate::studio::save_project(&path, &changed);
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(saved.is_err());
        let original = project_from_json(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(original, p);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
