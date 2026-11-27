//! "Refactor Project" after "Create Commit" (Developer Menu): the original starts a refactor
//! session on the committed project ("Starting refactor session...") and opens its refactor view, an editor of the
//! project's YAML files with a search across files (Match Case, Match Whole Word, Use Regular Expression), a
//! replacement in every file ("Replace with...", "Replace All"), a commit of the changed files ("Create Commit (N)",
//! "No changes to commit.") and its cancelling ("Cancel the project refactor?", "All refactor progress will be lost.",
//! "Keep refactor", "Cancel refactor"). Labels are the original's (pool 0x150c30…0x150e80, 0xdd508…0xdd580,
//! 0x195d30…0x195d48); the layout of its page isn't captured and is this app's (MECHANICS.md). The session lock that
//! keeps other editors out (acquireRefactorLock, "… is refactoring this project") is FlutterFlow's servers' and has no
//! counterpart for a project edited on one computer (RESTE_A_FAIRE.md § 1, « Impossible hors ligne »).
//!
//! The changed files are kept as drafts until the commit, which applies them all to the project (or none, saying which
//! file can't be applied: crate::editor::data::yaml_edit::apply) and keeps a version with the commit message.

use crate::studio::*;
use crate::core::model::Project;
use egui::RichText;
use std::collections::BTreeMap;
use crate::editor::Editor;

/// The refactor view's state: the drafts of the changed files, the open file, the search and replace.
#[derive(Clone, Default)]
pub struct State {
    pub open: bool,
    pub drafts: BTreeMap<String, String>,
    pub path: Option<String>,
    pub query: String,
    pub case: bool,
    pub word: bool,
    pub regex: bool,
    pub replace_open: bool,
    pub replace: String,
    pub message: Option<(bool, String)>,
    pub confirm_cancel: bool,
    pub commit: Option<String>,
    /// "Find key references": searching a page's, component's or data type's key; replacing it by another's.
    pub keys: bool,
    pub same_type: bool,
}

fn state_id() -> egui::Id {
    egui::Id::new("refactor_project")
}

/// Opens the refactor view (after the commit that starts it).
pub fn open(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(state_id(), State { open: true, ..Default::default() }));
}

/// The search as a pattern: the text escaped unless it is a regular expression, word bounds for Match Whole Word,
/// case-insensitive unless Match Case. Err: the regular expression's error.
pub fn pattern(query: &str, case: bool, word: bool, regex: bool) -> Result<regex::Regex, String> {
    let body = if regex { query.to_string() } else { regex::escape(query) };
    let body = if word { format!(r"\b(?:{body})\b") } else { body };
    regex::RegexBuilder::new(&body).case_insensitive(!case).multi_line(true).build().map_err(|e| e.to_string())
}

/// The keys "Find key references" offers ("Pick a page, component, data type or enum to see every file that uses its
/// key."): (label, key, type). The YAML archive has no enum files, so enums have no key to find.
pub fn keys(project: &Project) -> Vec<(String, String, &'static str)> {
    let mut v = vec![];
    for p in &project.pages {
        v.push((format!("Page {}", p.name), format!("Scaffold_{}", crate::export::project_yaml::key(p.id)), "page"));
    }
    for c in &project.components {
        v.push((format!("Component {}", c.name), format!("Container_{}", crate::export::project_yaml::key(c.id)), "component"));
    }
    for d in &project.data_types {
        v.push((format!("Data Type {}", d.name), crate::export::project_yaml::name_key(&d.name), "data type"));
    }
    v
}

/// Every file's text with its draft (the files as the refactor has them).
pub fn current_files(project: &Project, drafts: &BTreeMap<String, String>) -> Vec<(String, String)> {
    crate::export::project_yaml::files(project).into_iter().map(|(p, t)| { let t = drafts.get(&p).cloned().unwrap_or(t); (p, t) }).collect()
}

/// The matches of the search in each file (path, number of matches), files without any left out. "Type at least 3
/// characters to search every file.": a shorter search finds nothing.
pub fn search(files: &[(String, String)], re: &regex::Regex, query: &str) -> Vec<(String, usize)> {
    if query.chars().count() < 3 {
        return vec![];
    }
    files.iter().filter_map(|(p, t)| { let n = re.find_iter(t).count(); (n > 0).then(|| (p.clone(), n)) }).collect()
}

/// Replace All: every match in every file, as drafts; returns how many were replaced. A file whose text ends up as it
/// was saved loses its draft.
pub fn replace_all(project: &Project, drafts: &mut BTreeMap<String, String>, re: &regex::Regex, with: &str, regex: bool) -> usize {
    let saved: BTreeMap<String, String> = crate::export::project_yaml::files(project).into_iter().collect();
    let mut count = 0;
    for (path, text) in current_files(project, drafts) {
        let n = re.find_iter(&text).count();
        if n == 0 {
            continue;
        }
        count += n;
        let new = if regex { re.replace_all(&text, with).into_owned() } else { re.replace_all(&text, regex::NoExpand(with)).into_owned() };
        if saved.get(&path) == Some(&new) { drafts.remove(&path); } else { drafts.insert(path, new); }
    }
    count
}

/// Applies every draft to a copy of the project: the changed project, or the files that can't be applied. A draft is
/// applied when the changed project writes that file exactly so: a file the project writes from another (a name used
/// in several files) is right once that other is applied; one whose change the project can't hold stops the commit.
pub fn apply_drafts(project: &Project, drafts: &BTreeMap<String, String>) -> Result<Project, Vec<String>> {
    let mut changed = project.clone();
    let mut errors = vec![];
    let mut reference = BTreeMap::new();
    for (path, text) in drafts {
        if let Err(e) = crate::editor::data::yaml_edit::apply(&mut changed, path, text) {
            if e.starts_with("Fix YAML errors first") { errors.push(format!("{path}: {e}")); } else { reference.insert(path.clone(), e); }
        }
    }
    if errors.is_empty() {
        let written: BTreeMap<String, String> = crate::export::project_yaml::files(&changed).into_iter().collect();
        for (path, text) in drafts {
            if written.get(path) != Some(text) {
                errors.push(format!("{path}: {}", reference.get(path).cloned().unwrap_or_else(|| "this change isn't one the project can hold (only the values the builder reads back are applied).".into())));
            }
        }
    }
    if errors.is_empty() { Ok(changed) } else { Err(errors) }
}

/// The refactor view, over the editor.
pub fn window(editor: &mut Editor, ctx: &egui::Context) {
    let mut st: State = ctx.data(|d| d.get_temp(state_id())).unwrap_or_default();
    if !st.open {
        return;
    }
    let files = current_files(&editor.project, &st.drafts);
    let saved: BTreeMap<String, String> = crate::export::project_yaml::files(&editor.project).into_iter().collect();
    // A draft back to the saved text isn't a change.
    st.drafts.retain(|p, t| saved.get(p) != Some(t));
    let re = pattern(&st.query, st.case, st.word, st.regex);
    let results = re.as_ref().map(|re| search(&files, re, &st.query)).unwrap_or_default();
    let size = ctx.content_rect().size() * egui::vec2(0.9, 0.88);
    let frame = egui::Frame::new().fill(PANEL).stroke(egui::Stroke::new(1.0, BORDER)).corner_radius(12).inner_margin(egui::Margin::same(16));
    egui::Modal::new(egui::Id::new("refactor_project_modal")).frame(frame).show(ctx, |ui| {
        ui.set_width(size.x);
        ui.set_height(size.y);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new("Refactor Project").font(egui::FontId::new(17.0, crate::render::bold_family())).color(TEXT));
                ui.label(RichText::new("Edit your project YAMLs directly.").size(12.5).color(MUTED));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let n = st.drafts.len();
                let commit = ui.add_enabled(n > 0, egui::Button::new(RichText::new(format!("Create Commit ({n})")).color(egui::Color32::WHITE)).fill(ACCENT)).on_disabled_hover_text("No changes to commit.");
                if commit.clicked() {
                    st.commit = Some(String::new());
                }
                if ui.button("Cancel refactor").clicked() {
                    st.confirm_cancel = true;
                }
            });
        });
        if let Some((ok, message)) = &st.message {
            ui.colored_label(if *ok { egui::Color32::from_rgb(0x39, 0xD2, 0xC0) } else { RED }, message);
        }
        ui.add_space(8.0);
        let body = ui.available_rect_before_wrap();
        let side = egui::Rect::from_min_size(body.min, egui::vec2(320.0_f32.min(body.width() * 0.34), body.height()));
        let editor_rect = egui::Rect::from_min_max(egui::pos2(side.right() + 12.0, body.top()), body.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(side), |ui| {
            ui.horizontal(|ui| {
                ui.toggle_value(&mut st.keys, "Find key references").on_hover_text("Pick a page, component, data type or enum to see every file that uses its key.");
            });
            let all_keys = keys(&editor.project);
            if st.keys {
                let shown = all_keys.iter().find(|k| k.1 == st.query).map(|k| k.0.clone()).unwrap_or_else(|| "Search for key across files...".into());
                egui::ComboBox::from_id_salt("refactor_key").selected_text(shown).width(ui.available_width() - 8.0).show_ui(ui, |ui| {
                    for (label, key, _) in &all_keys {
                        if ui.selectable_label(st.query == *key, label).clicked() {
                            st.query = key.clone();
                            st.case = true;
                            st.word = false;
                            st.regex = false;
                        }
                    }
                });
            }
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(if st.replace_open { "⌄" } else { "›" }).frame(false)).on_hover_text("Toggle replace").clicked() {
                    st.replace_open = !st.replace_open;
                }
                ui.add(egui::TextEdit::singleline(&mut st.query).hint_text("Search across files...").desired_width(ui.available_width() - 96.0));
                ui.toggle_value(&mut st.case, "Aa").on_hover_text("Match Case");
                ui.toggle_value(&mut st.word, "ab").on_hover_text("Match Whole Word");
                ui.toggle_value(&mut st.regex, ".*").on_hover_text("Use Regular Expression");
            });
            if st.replace_open && st.keys {
                let ty = all_keys.iter().find(|k| k.1 == st.query).map(|k| k.2);
                ui.checkbox(&mut st.same_type, "Only show keys of the same type").on_hover_text("Only show items having same type as search key");
                let shown = all_keys.iter().find(|k| k.1 == st.replace).map(|k| k.0.clone()).unwrap_or_else(|| "Replace with key...".into());
                egui::ComboBox::from_id_salt("refactor_replace_key").selected_text(shown).width(ui.available_width() - 8.0).show_ui(ui, |ui| {
                    for (label, key, kind) in all_keys.iter().filter(|k| !st.same_type || Some(k.2) == ty) {
                        let _ = kind;
                        if ui.selectable_label(st.replace == *key, label).clicked() { st.replace = key.clone(); }
                    }
                });
            }
            if st.replace_open {
                ui.horizontal(|ui| {
                    ui.add_space(20.0);
                    ui.add(egui::TextEdit::singleline(&mut st.replace).hint_text("Replace with...").desired_width(ui.available_width() - 96.0));
                    let ready = re.is_ok() && st.query.chars().count() >= 3;
                    let button = ui.add_enabled(ready && !results.is_empty(), egui::Button::new("Replace All"));
                    let button = if ready { button } else { button.on_disabled_hover_text("Replace all (Search something to enable)") };
                    if button.clicked() {
                        if let Ok(re) = &re {
                            let n = replace_all(&editor.project, &mut st.drafts, re, &st.replace, st.regex);
                            st.message = Some((true, format!("Replaced {n} match{}.", if n == 1 { "" } else { "es" })));
                        }
                    }
                });
            }
            if let Err(e) = &re {
                if !st.query.is_empty() {
                    ui.colored_label(RED, e);
                }
            }
            ui.add_space(6.0);
            egui::ScrollArea::vertical().id_salt("refactor_files").auto_shrink([false, false]).show(ui, |ui| {
                if st.query.is_empty() {
                    for (path, _) in &files {
                        let changed = st.drafts.contains_key(path);
                        let label = RichText::new(format!("{}{path}", if changed { "● " } else { "" })).size(12.5);
                        if ui.selectable_label(st.path.as_deref() == Some(path.as_str()), label).clicked() {
                            st.path = Some(path.clone());
                        }
                    }
                } else if st.query.chars().count() < 3 {
                    ui.label(RichText::new("Type at least 3 characters to search every file.").color(MUTED).size(12.0));
                } else if results.is_empty() {
                    ui.label(RichText::new("No results").color(TEXT));
                    ui.label(RichText::new(format!("Nothing matches \"{}\"", st.query)).color(MUTED).size(12.0));
                } else {
                    ui.label(RichText::new(format!("{} file{}", results.len(), if results.len() == 1 { "" } else { "s" })).color(MUTED).size(12.0));
                    for (path, n) in &results {
                        if ui.selectable_label(st.path.as_deref() == Some(path.as_str()), RichText::new(format!("{path}  ({n})")).size(12.5)).clicked() {
                            st.path = Some(path.clone());
                        }
                    }
                }
            });
        });
        ui.scope_builder(egui::UiBuilder::new().max_rect(editor_rect), |ui| {
            let Some(path) = st.path.clone() else {
                ui.centered_and_justified(|ui| ui.label(RichText::new("Pick a file to edit it, or search across files.").color(MUTED)));
                return;
            };
            let Some(mut text) = files.iter().find(|(p, _)| *p == path).map(|(_, t)| t.clone()) else { return };
            ui.horizontal(|ui| {
                ui.label(RichText::new(&path).monospace().size(12.0).color(TEXT));
                if st.drafts.contains_key(&path) && ui.button("Discard changes").clicked() {
                    st.drafts.remove(&path);
                }
            });
            for e in crate::editor::data::yaml_edit::validate(&path, &text) {
                ui.label(RichText::new(e).size(12.0).color(RED));
            }
            egui::ScrollArea::both().id_salt(("refactor_editor", &path)).auto_shrink([false, false]).show(ui, |ui| {
                if ui.add(egui::TextEdit::multiline(&mut text).code_editor().font(egui::FontId::monospace(13.0)).desired_width(f32::INFINITY).desired_rows(30)).changed() {
                    if saved.get(&path) == Some(&text) { st.drafts.remove(&path); } else { st.drafts.insert(path.clone(), text); }
                    st.message = None;
                }
            });
        });
    });
    // "Cancel the project refactor?"
    if st.confirm_cancel {
        egui::Modal::new(egui::Id::new("refactor_cancel")).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.label(RichText::new("Cancel the project refactor?").strong().size(15.0));
            ui.label(RichText::new("Are you sure you want to cancel the project refactor?").color(TEXT));
            ui.label(RichText::new("All refactor progress will be lost.").color(MUTED));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Keep refactor").clicked() {
                    st.confirm_cancel = false;
                }
                if ui.add(egui::Button::new(RichText::new("Cancel refactor").color(egui::Color32::WHITE)).fill(RED)).clicked() {
                    st = State::default();
                }
            });
        });
    }
    // "Create Commit": the message, then the drafts applied and a version kept.
    if let Some(mut message) = st.commit.clone() {
        let mut close = false;
        let mut commit = false;
        egui::Modal::new(egui::Id::new("refactor_commit")).show(ctx, |ui| {
            ui.set_width(420.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Create Commit").strong().size(16.0).color(TEXT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| if ui.add(egui::Button::new("×").frame(false)).clicked() { close = true; });
            });
            ui.add(egui::TextEdit::singleline(&mut message).hint_text("Commit message here...").desired_width(f32::INFINITY));
            if message.trim().is_empty() {
                ui.label(RichText::new("Commit message cannot be empty").color(MUTED).size(11.5));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                commit = ui.add_enabled(!message.trim().is_empty(), egui::Button::new(RichText::new("Commit").color(egui::Color32::WHITE)).fill(ACCENT)).clicked();
            });
        });
        st.commit = if close { None } else { Some(message.clone()) };
        if commit {
            match apply_drafts(&editor.project, &st.drafts) {
                Ok(changed) => {
                    editor.project.replace(changed);
                    if editor.path.is_none() {
                        editor.save();
                    }
                    match editor.path.clone().map(|path| crate::editor::versions::capture(&path, &editor.project, message.trim(), false)) {
                        Some(Ok(())) => editor.toast(format!("Committed: {}", message.trim())),
                        Some(Err(e)) => editor.toast(format!("Couldn't commit: {e}")),
                        None => editor.toast("Save the project first"),
                    }
                    st = State::default();
                }
                Err(errors) => {
                    st.commit = None;
                    st.message = Some((false, errors.join("\n")));
                }
            }
        }
    }
    ctx.data_mut(|d| d.insert_temp(state_id(), st));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_matches_case_words_and_regular_expressions() {
        let files = vec![("a.yaml".to_string(), "name: HomePage\ntitle: homepage\n".to_string()), ("b.yaml".to_string(), "name: HomePageDetail\n".to_string())];
        let search_with = |q: &str, case: bool, word: bool, regex: bool| search(&files, &pattern(q, case, word, regex).unwrap(), q);
        assert_eq!(search_with("HomePage", false, false, false), vec![("a.yaml".to_string(), 2), ("b.yaml".to_string(), 1)]);
        assert_eq!(search_with("HomePage", true, false, false), vec![("a.yaml".to_string(), 1), ("b.yaml".to_string(), 1)]);
        assert_eq!(search_with("HomePage", true, true, false), vec![("a.yaml".to_string(), 1)]);
        assert_eq!(search_with("Home\\w+", true, false, true), vec![("a.yaml".to_string(), 1), ("b.yaml".to_string(), 1)]);
        // A short search finds nothing; a broken expression says why.
        assert!(search_with("Ho", false, false, false).is_empty());
        assert!(pattern("(", false, false, true).is_err());
    }

    #[test]
    fn replace_all_makes_drafts_and_the_commit_applies_them_or_none() {
        let project = crate::core::model::project_from_template("Travel App", "Refactor");
        let mut drafts = BTreeMap::new();
        let page = project.pages[0].name.clone();
        let re = pattern(&format!("name: {page}"), true, false, false).unwrap();
        let n = replace_all(&project, &mut drafts, &re, "name: RenamedPage", false);
        assert!(n >= 1 && !drafts.is_empty());
        let changed = apply_drafts(&project, &drafts).unwrap();
        assert_eq!(changed.pages[0].name, "RenamedPage");
        // Replacing back leaves no draft.
        let back = pattern("name: RenamedPage", true, false, false).unwrap();
        replace_all(&project, &mut drafts, &back, &format!("name: {page}"), false);
        assert!(drafts.is_empty(), "{:?}", drafts.keys().collect::<Vec<_>>());
        // A file that can't be applied stops the whole commit (every file of the archive applies since 18/11: a
        // widget's file whose type isn't its key's can't).
        let node = crate::export::project_yaml::files(&project).into_iter().map(|(p, _)| p).find(|p| p.contains("/node/id-Text_")).unwrap();
        drafts.insert(node.clone(), "key: x\ntype: Spaceship\n".into());
        assert!(apply_drafts(&project, &drafts).unwrap_err()[0].starts_with(&format!("{node}: ")));
    }
}
