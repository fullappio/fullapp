use crate::core::model::Project;
use egui::RichText;
use std::collections::BTreeMap;
use crate::editor::Editor;
use fullapp_i18n::t;
use fullapp_theme::Role;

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
    pub keys: bool,
    pub same_type: bool,
}

fn state_id() -> egui::Id {
    egui::Id::new("refactor_project")
}

pub fn open(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(state_id(), State { open: true, ..Default::default() }));
}

pub fn pattern(query: &str, case: bool, word: bool, regex: bool) -> Result<regex::Regex, String> {
    let body = if regex { query.to_string() } else { regex::escape(query) };
    let body = if word { format!(r"\b(?:{body})\b") } else { body };
    regex::RegexBuilder::new(&body).case_insensitive(!case).multi_line(true).build().map_err(|e| e.to_string())
}

pub fn keys(project: &Project) -> Vec<(String, String, &'static str)> {
    let mut v = vec![];
    for p in &project.pages {
        v.push((t!("build-editor-key-page", name = p.name.clone()), format!("Scaffold_{}", crate::export::project_yaml::key(p.id)), "page"));
    }
    for c in &project.components {
        v.push((t!("build-editor-key-component", name = c.name.clone()), format!("Container_{}", crate::export::project_yaml::key(c.id)), "component"));
    }
    for d in &project.data_types {
        v.push((t!("build-editor-key-data-type", name = d.name.clone()), crate::export::project_yaml::name_key(&d.name), "data type"));
    }
    v
}

pub fn current_files(project: &Project, drafts: &BTreeMap<String, String>) -> Vec<(String, String)> {
    crate::export::project_yaml::files(project).into_iter().map(|(p, t)| { let t = drafts.get(&p).cloned().unwrap_or(t); (p, t) }).collect()
}

pub fn search(files: &[(String, String)], re: &regex::Regex, query: &str) -> Vec<(String, usize)> {
    if query.chars().count() < 3 {
        return vec![];
    }
    files.iter().filter_map(|(p, t)| { let n = re.find_iter(t).count(); (n > 0).then(|| (p.clone(), n)) }).collect()
}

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

pub fn window(editor: &mut Editor, ctx: &egui::Context) {
    let mut st: State = ctx.data(|d| d.get_temp(state_id())).unwrap_or_default();
    if !st.open {
        return;
    }
    let files = current_files(&editor.project, &st.drafts);
    let saved: BTreeMap<String, String> = crate::export::project_yaml::files(&editor.project).into_iter().collect();
    st.drafts.retain(|p, t| saved.get(p) != Some(t));
    let re = pattern(&st.query, st.case, st.word, st.regex);
    let results = re.as_ref().map(|re| search(&files, re, &st.query)).unwrap_or_default();
    let size = ctx.content_rect().size() * egui::vec2(0.9, 0.88);
    let frame = egui::Frame::new().fill(fullapp_theme::color(ctx, Role::SurfacePanel)).stroke(egui::Stroke::new(1.0, fullapp_theme::color(ctx, Role::Line))).corner_radius(12).inner_margin(egui::Margin::same(16));
    egui::Modal::new(egui::Id::new("refactor_project_modal")).frame(frame).show(ctx, |ui| {
        ui.set_width(size.x);
        ui.set_height(size.y);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(t!("build-editor-refactor-project")).font(egui::FontId::new(17.0, crate::render::bold_family())).color(fullapp_theme::color(ui, Role::Text)));
                ui.label(RichText::new(t!("build-editor-refactor-help")).size(12.5).color(fullapp_theme::color(ui, Role::TextMuted)));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let n = st.drafts.len();
                let commit = ui.add_enabled(n > 0, egui::Button::new(RichText::new(t!("build-editor-create-commit-count", count = n.to_string())).color(fullapp_theme::color(ui, Role::AccentText))).fill(fullapp_theme::color(ui, Role::Accent))).on_disabled_hover_text(t!("build-editor-no-changes"));
                if commit.clicked() {
                    st.commit = Some(String::new());
                }
                if ui.button(t!("build-editor-cancel-refactor")).clicked() {
                    st.confirm_cancel = true;
                }
            });
        });
        if let Some((ok, message)) = &st.message {
            ui.colored_label(if *ok { fullapp_theme::color(ui, Role::ToastCheck) } else { fullapp_theme::color(ui, Role::BuildEditorRed) }, message);
        }
        ui.add_space(8.0);
        let body = ui.available_rect_before_wrap();
        let side = egui::Rect::from_min_size(body.min, egui::vec2(320.0_f32.min(body.width() * 0.34), body.height()));
        let editor_rect = egui::Rect::from_min_max(egui::pos2(side.right() + 12.0, body.top()), body.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(side), |ui| {
            ui.horizontal(|ui| {
                ui.toggle_value(&mut st.keys, t!("build-editor-find-key-references")).on_hover_text(t!("build-editor-find-key-references-tip"));
            });
            let all_keys = keys(&editor.project);
            if st.keys {
                let shown = all_keys.iter().find(|k| k.1 == st.query).map(|k| k.0.clone()).unwrap_or_else(|| t!("build-editor-search-key"));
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
                if ui.add(egui::Button::new(if st.replace_open { "⌄" } else { "›" }).frame(false)).on_hover_text(t!("build-editor-toggle-replace")).clicked() {
                    st.replace_open = !st.replace_open;
                }
                ui.add(egui::TextEdit::singleline(&mut st.query).hint_text(t!("build-editor-search-files")).desired_width(ui.available_width() - 96.0));
                ui.toggle_value(&mut st.case, "Aa").on_hover_text(t!("build-editor-match-case"));
                ui.toggle_value(&mut st.word, "ab").on_hover_text(t!("build-editor-match-whole-word"));
                ui.toggle_value(&mut st.regex, ".*").on_hover_text(t!("build-editor-use-regex"));
            });
            if st.replace_open && st.keys {
                let ty = all_keys.iter().find(|k| k.1 == st.query).map(|k| k.2);
                ui.checkbox(&mut st.same_type, t!("build-editor-same-type-keys")).on_hover_text(t!("build-editor-same-type-keys-tip"));
                let shown = all_keys.iter().find(|k| k.1 == st.replace).map(|k| k.0.clone()).unwrap_or_else(|| t!("build-editor-replace-with-key"));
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
                    ui.add(egui::TextEdit::singleline(&mut st.replace).hint_text(t!("build-editor-replace-with")).desired_width(ui.available_width() - 96.0));
                    let ready = re.is_ok() && st.query.chars().count() >= 3;
                    let button = ui.add_enabled(ready && !results.is_empty(), egui::Button::new(t!("build-editor-replace-all")));
                    let button = if ready { button } else { button.on_disabled_hover_text(t!("build-editor-replace-all-disabled")) };
                    if button.clicked() {
                        if let Ok(re) = &re {
                            let n = replace_all(&editor.project, &mut st.drafts, re, &st.replace, st.regex);
                            st.message = Some((true, t!("build-editor-replaced-matches", count = n)));
                        }
                    }
                });
            }
            if let Err(e) = &re {
                if !st.query.is_empty() {
                    ui.colored_label(fullapp_theme::color(ui, Role::BuildEditorRed), e);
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
                    ui.label(RichText::new(t!("build-editor-type-three-characters")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.0));
                } else if results.is_empty() {
                    ui.label(RichText::new(t!("build-editor-no-results")).color(fullapp_theme::color(ui, Role::Text)));
                    ui.label(RichText::new(t!("build-editor-nothing-matches", query = st.query.clone())).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.0));
                } else {
                    ui.label(RichText::new(t!("build-editor-file-count", count = results.len())).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.0));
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
                ui.centered_and_justified(|ui| ui.label(RichText::new(t!("build-editor-pick-file")).color(fullapp_theme::color(ui, Role::TextMuted))));
                return;
            };
            let Some(mut text) = files.iter().find(|(p, _)| *p == path).map(|(_, t)| t.clone()) else { return };
            ui.horizontal(|ui| {
                ui.label(RichText::new(&path).monospace().size(12.0).color(fullapp_theme::color(ui, Role::Text)));
                if st.drafts.contains_key(&path) && ui.button(t!("build-editor-discard-changes")).clicked() {
                    st.drafts.remove(&path);
                }
            });
            for e in crate::editor::data::yaml_edit::validate(&path, &text) {
                ui.label(RichText::new(e).size(12.0).color(fullapp_theme::color(ui, Role::BuildEditorRed)));
            }
            egui::ScrollArea::both().id_salt(("refactor_editor", &path)).auto_shrink([false, false]).show(ui, |ui| {
                if ui.add(egui::TextEdit::multiline(&mut text).code_editor().font(egui::FontId::monospace(13.0)).desired_width(f32::INFINITY).desired_rows(30)).changed() {
                    if saved.get(&path) == Some(&text) { st.drafts.remove(&path); } else { st.drafts.insert(path.clone(), text); }
                    st.message = None;
                }
            });
        });
    });
    if st.confirm_cancel {
        egui::Modal::new(egui::Id::new("refactor_cancel")).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.label(RichText::new(t!("build-editor-cancel-refactor-title")).strong().size(15.0));
            ui.label(RichText::new(t!("build-editor-cancel-refactor-question")).color(fullapp_theme::color(ui, Role::Text)));
            ui.label(RichText::new(t!("build-editor-refactor-lost")).color(fullapp_theme::color(ui, Role::TextMuted)));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button(t!("build-editor-keep-refactor")).clicked() {
                    st.confirm_cancel = false;
                }
                if ui.add(egui::Button::new(RichText::new(t!("build-editor-cancel-refactor")).color(fullapp_theme::color(ui, Role::AccentText))).fill(fullapp_theme::color(ui, Role::BuildEditorRed))).clicked() {
                    st = State::default();
                }
            });
        });
    }
    if let Some(mut message) = st.commit.clone() {
        let mut close = false;
        let mut commit = false;
        egui::Modal::new(egui::Id::new("refactor_commit")).show(ctx, |ui| {
            ui.set_width(420.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(t!("build-editor-create-commit")).strong().size(16.0).color(fullapp_theme::color(ui, Role::Text)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| if ui.add(egui::Button::new("×").frame(false)).clicked() { close = true; });
            });
            ui.add(egui::TextEdit::singleline(&mut message).hint_text(t!("build-editor-commit-message")).desired_width(f32::INFINITY));
            if message.trim().is_empty() {
                ui.label(RichText::new(t!("build-editor-commit-message-empty")).color(fullapp_theme::color(ui, Role::TextMuted)).size(11.5));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                commit = ui.add_enabled(!message.trim().is_empty(), egui::Button::new(RichText::new(t!("build-editor-commit")).color(fullapp_theme::color(ui, Role::AccentText))).fill(fullapp_theme::color(ui, Role::Accent))).clicked();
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
                        Some(Ok(())) => editor.toast(t!("build-editor-committed", message = message.trim().to_string())),
                        Some(Err(e)) => editor.toast(t!("build-editor-commit-failed", error = e.to_string())),
                        None => editor.toast(t!("build-editor-save-project-first")),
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
        let back = pattern("name: RenamedPage", true, false, false).unwrap();
        replace_all(&project, &mut drafts, &back, &format!("name: {page}"), false);
        assert!(drafts.is_empty(), "{:?}", drafts.keys().collect::<Vec<_>>());
        let node = crate::export::project_yaml::files(&project).into_iter().map(|(p, _)| p).find(|p| p.contains("/node/id-Text_")).unwrap();
        drafts.insert(node.clone(), "key: x\ntype: Spaceship\n".into());
        assert!(apply_drafts(&project, &drafts).unwrap_err()[0].starts_with(&format!("{node}: ")));
    }
}
