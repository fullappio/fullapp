pub use fullapp_build_core::editor::test_pilot::*;
use crate::{editor::data::schema::{KeyValue, PilotTest, TestGroup}};
#[cfg(test)]
use crate::core::model::Project;
use egui::{RichText, Ui};
use crate::editor::Editor;
use crate::editor::data::schema::SchemaUi;
use crate::studio::LeftTab;
use fullapp_i18n::t;
use fullapp_theme::Role;

pub(crate) fn group_name_error(name: &str) -> Option<&'static str> {
    let name = name.trim();
    if name.is_empty() {
        Some("Test group name is required.")
    } else if !name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_')) {
        Some("Test group name can only contain letters, numbers, spaces, hyphens, and underscores.")
    } else {
        None
    }
}

fn error_text(error: &str) -> String {
    match error {
        "Test group name is required." => t!("build-editor-test-group-name-required"),
        "Test group name can only contain letters, numbers, spaces, hyphens, and underscores." => t!("build-editor-test-group-name-characters"),
        _ => error.to_string(),
    }
}

fn errors(params: &[KeyValue]) -> Vec<String> {
    let mut names = std::collections::HashSet::new();
    params.iter().filter_map(|p| {
        if p.key.is_empty() || !p.key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            Some(t!("build-editor-parameter-name-characters"))
        } else if !names.insert(p.key.as_str()) { Some(t!("build-editor-duplicate-parameter", name = p.key.clone())) }
        else { None }
    }).collect()
}

fn parameter_rows(ui: &mut Ui, params: &mut Vec<KeyValue>, id: &str) {
    let width = ((ui.available_width() - 48.0) / 2.0).max(80.0);
    let mut remove = None;
    ui.push_id(id, |ui| {
        ui.horizontal(|ui| {
            ui.add_sized([width, 24.0], egui::Label::new(RichText::new(t!("build-editor-name")).color(fullapp_theme::color(ui, Role::TextMuted))));
            ui.add_sized([width, 24.0], egui::Label::new(RichText::new(t!("build-editor-value")).color(fullapp_theme::color(ui, Role::TextMuted))));
        });
        for (i, p) in params.iter_mut().enumerate() {
            ui.push_id(i, |ui| ui.horizontal(|ui| {
                ui.add_sized([width, 26.0], egui::TextEdit::singleline(&mut p.key).hint_text(t!("build-editor-parameter-name-hint")));
                ui.add_sized([width, 26.0], egui::TextEdit::singleline(&mut p.value).hint_text(t!("build-editor-value-hint")));
                if ui.small_button("×").clicked() { remove = Some(i); }
            }));
        }
    });
    if let Some(i) = remove { params.remove(i); }
    if ui.button(t!("build-editor-add-parameter")).clicked() { params.push(KeyValue::default()); }
    for error in errors(params) { ui.label(RichText::new(error).color(fullapp_theme::color(ui, Role::BuildEditorYellow))); }
}

pub fn show(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui, detail: bool) {
    if !detail { navigation(schema, editor, ui); return; }
    match schema.pilot_page {
        1 => {
            ui.label(RichText::new(t!("build-editor-test-parameters")).size(15.0).strong());
            ui.label(RichText::new(t!("build-editor-test-parameters-help")).color(fullapp_theme::color(ui, Role::TextMuted)));
            ui.add_space(16.0);
            if editor.project.test_parameters.is_empty() {
                ui.add_space((ui.available_height() * 0.32).max(20.0));
                ui.vertical_centered(|ui| {
                    let glyph = "\u{f4aa}";
                    ui.label(RichText::new(glyph).family(egui::FontFamily::Name("material".into())).size(22.0).color(fullapp_theme::color(ui, Role::TextMuted)));
                    ui.add_space(8.0);
                    ui.label(RichText::new(t!("build-editor-no-test-parameters")).strong().size(12.5));
                    ui.label(RichText::new(t!("build-editor-add-parameter-help")).color(fullapp_theme::color(ui, Role::TextMuted)));
                    ui.add_space(8.0);
                    if ui.add(egui::Button::new(t!("build-editor-add-parameter")).fill(fullapp_theme::color(ui, Role::Accent))).clicked() { editor.project.scope().test_parameters.push(KeyValue::default()); }
                });
            } else {
                parameter_rows(ui, &mut *editor.project.part(|p| &mut p.test_parameters), "project_test_parameters");
            }
            ui.add_space(12.0);
            ui.label(RichText::new(t!("build-editor-parameter-usage")).size(12.0).color(fullapp_theme::color(ui, Role::TextMuted)));
        }
        2 => {
            ui.label(RichText::new(t!("build-editor-test-run-history")).size(15.0).strong());
            ui.label(RichText::new(t!("build-editor-test-run-history-help")).color(fullapp_theme::color(ui, Role::TextMuted)));
            ui.add_space(56.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(t!("build-editor-no-test-runs")).size(14.0).strong());
                ui.label(RichText::new(t!("build-editor-runner-not-connected")).color(fullapp_theme::color(ui, Role::TextMuted)));
                if ui.button(t!("build-editor-view-test-groups")).clicked() { schema.pilot_page = 0; }
            });
        }
        3 => {
            ui.label(RichText::new(t!("build-editor-automated-tests")).size(15.0).strong());
            ui.label(RichText::new(t!("build-editor-automated-tests-help")).color(fullapp_theme::color(ui, Role::TextMuted)));
            ui.add_space(20.0);
            if ui.button(t!("build-editor-open-test-groups")).clicked() { schema.pilot_page = 0; }
            ui.label(RichText::new(t!("build-editor-exported-templates-skipped")).color(fullapp_theme::color(ui, Role::TextMuted)));
        }
        _ => group_editor(schema, editor, ui),
    }
}

fn new_group(schema: &mut SchemaUi, editor: &mut Editor) {
    let name = (1..).map(|n| format!("Test Group {n}")).find(|name| !editor.project.test_groups.iter().any(|g| &g.name == name)).unwrap();
    editor.project.scope().test_groups.push(TestGroup { name, ..Default::default() });
    schema.pilot_group = editor.project.test_groups.len() - 1;
    schema.test_sel = None;
    schema.pilot_page = 0;
}

fn navigation(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    if crate::editor::canvas::workspace::nav_header(ui, &t!("build-editor-test-pilot")).on_hover_text(t!("build-editor-new-test-group")).clicked() { new_group(schema, editor); }
    ui.add_space(18.0);
    ui.label(RichText::new(t!("build-editor-groups-heading")).size(11.0).color(fullapp_theme::color(ui, Role::TextMuted)));
    for (g, group) in editor.project.test_groups.iter().enumerate() {
        let selected = schema.pilot_page == 0 && schema.pilot_group == g;
        if ui.selectable_label(selected, format!("▸  {}    {}", group.name, group.tests.len())).clicked() {
            schema.pilot_group = g;
            schema.pilot_page = 0;
            schema.test_sel = None;
        }
    }
    if editor.project.test_groups.is_empty() { ui.label(RichText::new(t!("build-editor-no-groups")).color(fullapp_theme::color(ui, Role::TextMuted))); }
    ui.add_space(24.0);
    ui.label(RichText::new(t!("build-editor-project-heading")).size(11.0).color(fullapp_theme::color(ui, Role::TextMuted)));
    for (page, label) in [(1, t!("build-editor-test-parameters")), (2, t!("build-editor-all-test-runs"))] {
        if ui.selectable_label(schema.pilot_page == page, label).clicked() { schema.pilot_page = page; }
    }
    ui.add_space(24.0);
    ui.label(RichText::new(t!("build-editor-run-heading")).size(11.0).color(fullapp_theme::color(ui, Role::TextMuted)));
    if ui.selectable_label(false, t!("build-studio-tab-test-mode-tab")).clicked() { editor.left = LeftTab::TestMode; }
    ui.add_space(24.0);
    ui.label(RichText::new(t!("build-editor-legacy-heading")).size(11.0).color(fullapp_theme::color(ui, Role::TextMuted)));
    if ui.selectable_label(schema.pilot_page == 3, t!("build-editor-automated-tests")).clicked() { schema.pilot_page = 3; }
}

fn group_editor(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    let pages: Vec<_> = editor.project.pages.iter().map(|page| (page.id, page.name.clone())).collect();
    let group_index = schema.pilot_group;
    if editor.project.test_groups.get(group_index).is_none() {
        let mut create = false;
        ui.add_space((ui.available_height() / 2.0 - 220.0).max(20.0));
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(t!("build-editor-no-test-groups")).strong().size(12.5));
            ui.label(RichText::new(t!("build-editor-create-group-help")).color(fullapp_theme::color(ui, Role::TextMuted)));
            ui.add_space(8.0);
            create = ui.add(egui::Button::new(RichText::new(t!("build-editor-new-test-group-button")).color(fullapp_theme::color(ui, Role::AccentText))).fill(fullapp_theme::color(ui, Role::Accent))).clicked();
        });
        if create { new_group(schema, editor); }
        return;
    }
    let Some(group) = editor.project.scope().test_groups.get_mut(group_index) else { return };
    let mut delete_group = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("▱   {}", group.name)).family(egui::FontFamily::Name("storyboard-bold".into())).size(15.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let menu = ui.button(RichText::new(fullapp_ui::control::icon::ELLIPSIS_VERTICAL.to_string()).font(fullapp_ui::control::lucide_light(14.0)));
            egui::Popup::menu(&menu).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                ui.label(t!("build-editor-group-name"));
                ui.text_edit_singleline(&mut group.name);
                if let Some(error) = group_name_error(&group.name) { ui.colored_label(fullapp_theme::color(ui, Role::BuildEditorRed), error_text(error)); }
                ui.label(t!("build-editor-description"));
                ui.text_edit_singleline(&mut group.description);
                if ui.button(t!("build-editor-delete-group")).clicked() { delete_group = true; ui.close(); }
            });
            ui.add_enabled(false, egui::Button::new(t!("build-editor-run-test-group")).fill(fullapp_theme::color(ui, Role::Accent))).on_disabled_hover_text(t!("build-editor-runner-not-connected"));
        });
    });
    if let Some(error) = group_name_error(&group.name) { ui.colored_label(fullapp_theme::color(ui, Role::BuildEditorRed), error_text(error)); }
    ui.label(RichText::new(t!("build-editor-write-tests-help")).color(fullapp_theme::color(ui, Role::TextMuted)));
    ui.add_space(24.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(t!("build-editor-tests-count", count = group.tests.len().to_string())).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(t!("build-editor-add-test")).clicked() {
                group.tests.push(PilotTest { name: t!("build-editor-untitled-test"), ..Default::default() });
                schema.test_sel = Some((group_index, group.tests.len() - 1));
            }
        });
    });
    let mut delete_test = None;
    for (t, test) in group.tests.iter_mut().enumerate() {
        ui.push_id((group_index, t), |ui| {
            egui::Frame::new().stroke(egui::Stroke::new(1.0, fullapp_theme::color(ui, Role::Line))).corner_radius(10).inner_margin(12).show(ui, |ui| {
                ui.set_width(ui.available_width());
                let expanded = schema.test_sel == Some((group_index, t));
                ui.horizontal(|ui| {
                    let glyph = "\u{eff6}";
                    ui.label(RichText::new(glyph).family(egui::FontFamily::Name("material".into())).size(14.0).color(fullapp_theme::color(ui, Role::TextMuted)));
                    if ui.add(egui::Button::new(RichText::new(&test.name).strong()).frame(false)).clicked() { schema.test_sel = if expanded { None } else { Some((group_index, t)) }; }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.menu_button(RichText::new(fullapp_ui::control::icon::ELLIPSIS_VERTICAL.to_string()).font(fullapp_ui::control::lucide_light(14.0)), |ui| { if ui.button(t!("build-editor-delete-test")).clicked() { delete_test = Some(t); ui.close(); } });
                        if ui.small_button(if expanded { "⌃" } else { "✎" }).clicked() { schema.test_sel = if expanded { None } else { Some((group_index, t)) }; }
                        let mut enabled = !test.disabled;
                        if crate::editor::property::toggle(ui, &mut enabled).on_hover_text(t!("build-editor-include-test")).changed() { test.disabled = !enabled; }
                    });
                });
                if !expanded {
                    let summary = if test.description.is_empty() { t!("build-editor-no-instructions") } else { test.description.clone() };
                    ui.label(RichText::new(summary).italics().color(fullapp_theme::color(ui, Role::TextMuted)));
                    return;
                }
                ui.add_space(8.0);
                let muted = fullapp_theme::color(ui, Role::TextMuted);
                ui.columns(2, |cols| {
                    cols[0].label(RichText::new(t!("build-editor-name")).color(muted));
                    cols[0].add(egui::TextEdit::singleline(&mut test.name).desired_width(f32::INFINITY));
                    cols[1].label(RichText::new(t!("build-editor-entry-page")).color(muted));
                    let app_default = t!("build-editor-app-default");
                    egui::ComboBox::from_id_salt(("test_entry_page", group_index, t)).width(cols[1].available_width() - 12.0)
                        .selected_text(test.entry_page.and_then(|id| pages.iter().find(|page| page.0 == id).map(|page| page.1.as_str())).unwrap_or(&app_default))
                        .show_ui(&mut cols[1], |ui| {
                            ui.selectable_value(&mut test.entry_page, None, &app_default);
                            for (id, name) in &pages { ui.selectable_value(&mut test.entry_page, Some(*id), name); }
                        });
                });
                if test.entry_page.is_some_and(|id| !pages.iter().any(|page| page.0 == id)) { ui.colored_label(fullapp_theme::color(ui, Role::BuildEditorYellow), t!("build-editor-entry-page-removed")); }
                ui.label(RichText::new(t!("build-editor-instructions")).color(fullapp_theme::color(ui, Role::TextMuted)));
                ui.add(egui::TextEdit::multiline(&mut test.description).desired_rows(4).desired_width(f32::INFINITY));
                ui.label(RichText::new(t!("build-editor-expected-outcome")).color(fullapp_theme::color(ui, Role::TextMuted)));
                ui.add(egui::TextEdit::multiline(&mut test.expected_outcome).desired_rows(2).desired_width(f32::INFINITY));
                egui::CollapsingHeader::new(t!("build-editor-advanced-settings")).show(ui, |ui| {
                    ui.checkbox(&mut test.restart_before_test, t!("build-editor-restart-before-test"));
                    parameter_rows(ui, &mut test.params, "test_parameter_overrides");
                });
            });
            ui.add_space(8.0);
        });
    }
    if let Some(t) = delete_test { group.tests.remove(t); schema.test_sel = None; }
    if delete_group {
        editor.project.scope().test_groups.remove(group_index);
        schema.pilot_group = 0;
        schema.test_sel = None;
        return;
    }
    if let Some((g, t)) = schema.test_sel {
        if let Some(test) = editor.project.test_groups.get(g).and_then(|g| g.tests.get(t)) {
            let resolved = instructions(&editor.project, test);
            egui::CollapsingHeader::new(t!("build-editor-resolved-instructions")).show(ui, |ui| {
                if resolved.contains("{{") { ui.colored_label(fullapp_theme::color(ui, Role::BuildEditorYellow), t!("build-editor-missing-parameter-values")); }
                ui.label(resolved);
            });
        }
    }
    ui.add_space(24.0);
    ui.label(RichText::new(t!("build-editor-run-history")).strong());
    ui.add_space(8.0);
    egui::Frame::new().stroke(egui::Stroke::new(1.0, fullapp_theme::color(ui, Role::Line))).corner_radius(10).inner_margin(24).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("\u{f102}").family(egui::FontFamily::Name("material".into())).size(26.0).color(fullapp_theme::color(ui, Role::TextMuted)));
            ui.label(RichText::new(t!("build-editor-no-runs")).strong());
            ui.label(RichText::new(t!("build-editor-run-group-help")).color(fullapp_theme::color(ui, Role::TextMuted)));
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::studio::*;
    #[test]
    fn project_parameters_have_local_overrides_and_expand_once() {
        let mut p = Project::blank("Tests");
        p.test_parameters = vec![KeyValue { key: "email".into(), value: "shared@example.com".into() }, KeyValue { key: "target".into(), value: "Home".into() }];
        let test = PilotTest { description: "Type {{email}}, open {{target}}, keep {{missing}}".into(), params: vec![KeyValue { key: "email".into(), value: "{{target}}@example.com".into() }], ..Default::default() };
        assert_eq!(instructions(&p, &test), "Type {{target}}@example.com, open Home, keep {{missing}}");
        assert_eq!(instructions(&p, &PilotTest { description: "Open {{target".into(), ..Default::default() }), "Open {{target");
        assert!(!errors(&[KeyValue::default()]).is_empty());
    }
    #[test]
    fn unfinished_exported_tests_are_skipped_instead_of_reporting_success() {
        let mut p = Project::blank("Tests");
        p.test_parameters.push(KeyValue { key: "target".into(), value: "Profile".into() });
        p.test_groups.push(TestGroup { name: "Navigation".into(), tests: vec![PilotTest { name: "Open profile".into(), description: "Open {{target}}".into(), ..Default::default() }], ..Default::default() });
        let file = crate::editor::data::schema::tests_file(&p).unwrap();
        assert!(file.text.contains("// Open Profile"));
        assert!(file.text.contains("skip: true"));
        let restored: Project = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(restored.test_parameters, p.test_parameters);
    }

    #[test]
    fn complete_widget_fixture_has_defined_custom_code_and_skipped_test_templates() {
        let project = crate::export::codegen::kitchen_sink();
        assert!(crate::editor::code::custom::project_errors(&project).is_empty(), "{:?}", crate::editor::code::custom::project_errors(&project));
        assert!(crate::editor::data::schema::tests_file(&project).unwrap().text.contains("skip: true"));
    }

    #[test]
    fn parameter_and_history_navigation_and_parameter_creation_work() {
        for size in [[1100.0, 700.0], [1600.0, 1000.0]] {
            let ctx = egui::Context::default();
            let mut app = FlowApp::for_test_sample(&ctx);
            app.left = LeftTab::TestPilot;
            crate::gate::audit::ui_test::click(&ctx, &mut app, size, "Test parameters");
            assert_eq!(app.schema.pilot_page, 1);
            crate::gate::audit::ui_test::click(&ctx, &mut app, size, "+ Add parameter");
            assert_eq!(app.project.test_parameters.len(), 1);
            crate::gate::audit::ui_test::click(&ctx, &mut app, size, "All test runs");
            assert_eq!(app.schema.pilot_page, 2);
            crate::gate::audit::ui_test::click(&ctx, &mut app, size, "View test groups");
            assert_eq!(app.schema.pilot_page, 0);
        }
    }
}
