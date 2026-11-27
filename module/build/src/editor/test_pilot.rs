//! Test Pilot project navigation and reusable instruction parameters.
use crate::{studio::*, core::model::Project, editor::data::schema::{KeyValue, PilotTest, TestGroup}};
use egui::{RichText, Ui};
use std::collections::BTreeMap;
use crate::editor::Editor;
use crate::editor::data::schema::SchemaUi;

/// Original 0x1e7d174 trims before testing the pattern from 0x1e760ec.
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

/// Test-local values override project parameters. Expand only the original
/// instruction, so a value containing {{another}} is not expanded recursively.
pub fn instructions(project: &Project, test: &PilotTest) -> String {
    let values: BTreeMap<_, _> = project.test_parameters.iter().chain(&test.params)
        .map(|p| (p.key.as_str(), p.value.as_str())).collect();
    let mut rest = test.description.as_str();
    let mut out = String::new();
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let token = &rest[start + 2..];
        let Some(end) = token.find("}}") else { out.push_str(&rest[start..]); return out };
        let name = &token[..end];
        if let Some(value) = values.get(name) { out.push_str(value); }
        else { out.push_str(&rest[start..start + end + 4]); }
        rest = &token[end + 2..];
    }
    out.push_str(rest);
    out
}

fn errors(params: &[KeyValue]) -> Vec<String> {
    let mut names = std::collections::HashSet::new();
    params.iter().filter_map(|p| {
        if p.key.is_empty() || !p.key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            Some("Parameter names use letters, numbers and underscores.".into())
        } else if !names.insert(p.key.as_str()) { Some(format!("Duplicate parameter: {}", p.key)) }
        else { None }
    }).collect()
}

fn parameter_rows(ui: &mut Ui, params: &mut Vec<KeyValue>, id: &str) {
    let width = ((ui.available_width() - 48.0) / 2.0).max(80.0);
    let mut remove = None;
    ui.push_id(id, |ui| {
        ui.horizontal(|ui| {
            ui.add_sized([width, 24.0], egui::Label::new(RichText::new("Name").color(MUTED)));
            ui.add_sized([width, 24.0], egui::Label::new(RichText::new("Value").color(MUTED)));
        });
        for (i, p) in params.iter_mut().enumerate() {
            ui.push_id(i, |ui| ui.horizontal(|ui| {
                ui.add_sized([width, 26.0], egui::TextEdit::singleline(&mut p.key).hint_text("parameter_name"));
                ui.add_sized([width, 26.0], egui::TextEdit::singleline(&mut p.value).hint_text("value"));
                if ui.small_button("×").clicked() { remove = Some(i); }
            }));
        }
    });
    if let Some(i) = remove { params.remove(i); }
    if ui.button("+ Add parameter").clicked() { params.push(KeyValue::default()); }
    for error in errors(params) { ui.label(RichText::new(error).color(YELLOW)); }
}

pub fn show(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui, detail: bool) {
    if !detail { navigation(schema, editor, ui); return; }
    match schema.pilot_page {
        1 => {
            ui.label(RichText::new("Test parameters").size(22.0).strong());
            ui.label(RichText::new("Store values Test Pilot can substitute into test instructions. Use dedicated test credentials for login flows.").color(MUTED));
            ui.add_space(20.0);
            if editor.project.test_parameters.is_empty() {
                ui.add_space((ui.available_height() * 0.32).max(20.0));
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("\u{f4aa}").family(egui::FontFamily::Name("material".into())).size(32.0).color(MUTED));
                    ui.add_space(8.0);
                    ui.label(RichText::new("No test parameters yet").strong().size(15.0));
                    ui.label(RichText::new("Add a parameter to reuse its value in test instructions.").color(MUTED));
                    ui.add_space(8.0);
                    if ui.add(egui::Button::new("+ Add parameter").fill(ACCENT)).clicked() { editor.project.scope().test_parameters.push(KeyValue::default()); }
                });
            } else {
                parameter_rows(ui, &mut *editor.project.part(|p| &mut p.test_parameters), "project_test_parameters");
            }
            ui.add_space(12.0);
            ui.label(RichText::new("Use {{parameter_name}} in an instruction. Values set on a test take precedence.").size(12.0).color(MUTED));
        }
        2 => {
            ui.label(RichText::new("Test run history").size(22.0).strong());
            ui.label(RichText::new("Review results of completed test runs.").color(MUTED));
            ui.add_space(70.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("No test runs yet").size(18.0).strong());
                ui.label(RichText::new("The remote Test Pilot runner is not connected in this local build.").color(MUTED));
                if ui.button("View test groups").clicked() { schema.pilot_page = 0; }
            });
        }
        3 => {
            ui.label(RichText::new("Automated tests").size(22.0).strong());
            ui.label(RichText::new("Manage tests in Test Pilot and export their Flutter integration test templates.").color(MUTED));
            ui.add_space(20.0);
            if ui.button("Open Test Pilot groups").clicked() { schema.pilot_page = 0; }
            ui.label(RichText::new("Exported templates are skipped until their test steps are implemented.").color(MUTED));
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
    if crate::editor::canvas::workspace::nav_header(ui, "Test Pilot").on_hover_text("New test group").clicked() { new_group(schema, editor); }
    ui.add_space(18.0);
    ui.label(RichText::new("GROUPS").size(11.0).color(MUTED));
    for (g, group) in editor.project.test_groups.iter().enumerate() {
        let selected = schema.pilot_page == 0 && schema.pilot_group == g;
        if ui.selectable_label(selected, format!("▸  {}    {}", group.name, group.tests.len())).clicked() {
            schema.pilot_group = g;
            schema.pilot_page = 0;
            schema.test_sel = None;
        }
    }
    if editor.project.test_groups.is_empty() { ui.label(RichText::new("No groups yet. Use + to create one.").color(MUTED)); }
    ui.add_space(24.0);
    ui.label(RichText::new("PROJECT").size(11.0).color(MUTED));
    for (page, label) in [(1, "Test parameters"), (2, "All test runs")] {
        if ui.selectable_label(schema.pilot_page == page, label).clicked() { schema.pilot_page = page; }
    }
    ui.add_space(24.0);
    ui.label(RichText::new("LEGACY").size(11.0).color(MUTED));
    if ui.selectable_label(schema.pilot_page == 3, "Automated tests").clicked() { schema.pilot_page = 3; }
}

fn group_editor(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    let pages: Vec<_> = editor.project.pages.iter().map(|page| (page.id, page.name.clone())).collect();
    let group_index = schema.pilot_group;
    if editor.project.test_groups.get(group_index).is_none() {
        // panels/12-tests/00-page.
        let mut create = false;
        ui.add_space((ui.available_height() / 2.0 - 220.0).max(20.0));
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("No test groups yet").strong().size(15.0));
            ui.label(RichText::new("Create a group, then describe each test in plain language.").color(MUTED));
            ui.add_space(8.0);
            create = ui.add(egui::Button::new(RichText::new("+ New test group").color(egui::Color32::WHITE)).fill(ACCENT)).clicked();
        });
        if create { new_group(schema, editor); }
        return;
    }
    let Some(group) = editor.project.scope().test_groups.get_mut(group_index) else { return };
    let mut delete_group = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("▱   {}", group.name)).family(egui::FontFamily::Name("storyboard-bold".into())).size(20.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let menu = ui.button("⋮");
            egui::Popup::menu(&menu).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                ui.label("Group Name");
                ui.text_edit_singleline(&mut group.name);
                if let Some(error) = group_name_error(&group.name) { ui.colored_label(RED, error); }
                ui.label("Description");
                ui.text_edit_singleline(&mut group.description);
                if ui.button("Delete group").clicked() { delete_group = true; ui.close(); }
            });
            ui.add_enabled(false, egui::Button::new("▷ Run test group").fill(ACCENT)).on_disabled_hover_text("The remote Test Pilot runner is not connected in this local build.");
        });
    });
    if let Some(error) = group_name_error(&group.name) { ui.colored_label(RED, error); }
    ui.label(RichText::new("Write tests in plain language, run them on a fresh build of your app, and review every run.").color(MUTED));
    ui.add_space(24.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("Tests  ⌄  {}", group.tests.len())).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("+ Add test").clicked() {
                group.tests.push(PilotTest { name: "Untitled test".into(), ..Default::default() });
                schema.test_sel = Some((group_index, group.tests.len() - 1));
            }
        });
    });
    let mut delete_test = None;
    for (t, test) in group.tests.iter_mut().enumerate() {
        ui.push_id((group_index, t), |ui| {
            egui::Frame::new().stroke(egui::Stroke::new(1.0, BORDER)).corner_radius(10).inner_margin(12).show(ui, |ui| {
                ui.set_width(ui.available_width());
                let expanded = schema.test_sel == Some((group_index, t));
                ui.horizontal(|ui| {
                    ui.label(RichText::new("\u{eff6}").family(egui::FontFamily::Name("material".into())).size(14.0).color(MUTED));
                    if ui.add(egui::Button::new(RichText::new(&test.name).strong()).frame(false)).clicked() { schema.test_sel = if expanded { None } else { Some((group_index, t)) }; }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.menu_button("⋮", |ui| { if ui.button("Delete test").clicked() { delete_test = Some(t); ui.close(); } });
                        if ui.small_button(if expanded { "⌃" } else { "✎" }).clicked() { schema.test_sel = if expanded { None } else { Some((group_index, t)) }; }
                        let mut enabled = !test.disabled;
                        if crate::editor::property::toggle(ui, &mut enabled).on_hover_text("Include this test").changed() { test.disabled = !enabled; }
                    });
                });
                if !expanded {
                    ui.label(RichText::new(if test.description.is_empty() { "No instructions yet" } else { &test.description }).italics().color(MUTED));
                    return;
                }
                ui.add_space(8.0);
                ui.columns(2, |cols| {
                    cols[0].label(RichText::new("Name").color(MUTED));
                    cols[0].add(egui::TextEdit::singleline(&mut test.name).desired_width(f32::INFINITY));
                    cols[1].label(RichText::new("Entry page").color(MUTED));
                    egui::ComboBox::from_id_salt(("test_entry_page", group_index, t)).width(cols[1].available_width() - 12.0)
                        .selected_text(test.entry_page.and_then(|id| pages.iter().find(|page| page.0 == id).map(|page| page.1.as_str())).unwrap_or("App default"))
                        .show_ui(&mut cols[1], |ui| {
                            ui.selectable_value(&mut test.entry_page, None, "App default");
                            for (id, name) in &pages { ui.selectable_value(&mut test.entry_page, Some(*id), name); }
                        });
                });
                if test.entry_page.is_some_and(|id| !pages.iter().any(|page| page.0 == id)) { ui.colored_label(YELLOW, "The selected entry page has been removed. Select another page or App default."); }
                ui.label(RichText::new("Instructions").color(MUTED));
                ui.add(egui::TextEdit::multiline(&mut test.description).desired_rows(4).desired_width(f32::INFINITY));
                ui.label(RichText::new("Expected outcome").color(MUTED));
                ui.add(egui::TextEdit::multiline(&mut test.expected_outcome).desired_rows(2).desired_width(f32::INFINITY));
                egui::CollapsingHeader::new("Advanced Settings").show(ui, |ui| {
                    ui.checkbox(&mut test.restart_before_test, "Restart before test");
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
            egui::CollapsingHeader::new("Resolved instructions").show(ui, |ui| {
                if resolved.contains("{{") { ui.colored_label(YELLOW, "Some instruction parameters have no value yet."); }
                ui.label(resolved);
            });
        }
    }
    ui.add_space(24.0);
    ui.label(RichText::new("Run history  ⌄").strong());
    ui.add_space(8.0);
    egui::Frame::new().stroke(egui::Stroke::new(1.0, BORDER)).corner_radius(10).inner_margin(24).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("\u{f102}").family(egui::FontFamily::Name("material".into())).size(26.0).color(MUTED));
            ui.label(RichText::new("No runs yet").strong());
            ui.label(RichText::new("Run this group to see its results here.").color(MUTED));
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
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
