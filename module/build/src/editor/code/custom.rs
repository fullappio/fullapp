//! Custom-code definitions, typed calls and links back to their action flows.
pub use fullapp_build_core::editor::code::custom::*;
use crate::{studio::*, core::model::*, editor::data::sources::SourceFile};
use egui::{RichText, Ui};
use std::collections::BTreeMap;
use crate::editor::Editor;
use crate::editor::data::schema::SchemaUi;

pub use crate::core::model::sources::Parameter;

pub fn arguments_ui(
    ui: &mut Ui,
    file: &SourceFile,
    args: &mut BTreeMap<String, String>,
    prefix: &str,
    vars: &[String],
) {
    for p in &file.parameters {
        ui.push_id(&p.name, |ui| {
            ui.label(
                RichText::new(format!("{} · {}", p.name, ty(&p.ty, p.is_list, p.nullable)))
                    .color(MUTED)
                    .size(12.0),
            );
            // Drawing changes nothing: a value is stored once edited (an empty one as before).
            let key = format!("{prefix}{}", p.name);
            let stored = args.get(&key).cloned();
            let mut owned = stored.clone().unwrap_or_default();
            let value = &mut owned;
            if p.ty == "Action" {
                egui::ComboBox::from_id_salt("callback_trigger")
                    .selected_text(if value.is_empty() {
                        "Not connected"
                    } else {
                        value.as_str()
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(value, String::new(), "Not connected");
                        // On Accept is a DragTarget's own (a drop), not a custom widget's callback.
                        // The callback triggers (« Callback 1 »…) only once an import connected one: the menu is the original's.
                        let imported = args.values().any(|v| matches!(Trigger::from_label(v), Some(Trigger::Callback(_))));
                        let callbacks = if imported { file.parameters.iter().filter(|p| p.ty == "Action").count() } else { 0 };
                        for trigger in Trigger::ALL.into_iter().filter(|t| *t != Trigger::OnAccept).chain(Trigger::callbacks(callbacks)) {
                            ui.selectable_value(value, trigger.label().into(), trigger.label());
                        }
                    });
            } else if prefix == "arg:" && p.ty == "bool" && !p.is_list && !value.starts_with("{{") {
                // A custom action's Boolean argument: True / False (never the text « true »).
                ui.horizontal(|ui| {
                    let mut on = value.trim() == "true";
                    if crate::editor::property::toggle(ui, &mut on).changed() { *value = on.to_string(); }
                    ui.label(RichText::new(if on { "True" } else { "False" }).color(TEXT).size(12.5));
                });
            } else if crate::core::bindings::bound(value).is_some() || value.starts_with("{{block:") {
                // Set from a variable (an import's value), or an action block given as a callback: what it is, and ×.
                ui.horizontal(|ui| {
                    let shown = match value.strip_prefix("{{block:").and_then(|b| b.strip_suffix("}}")) { Some(block) => format!("Action block {block}"), None => crate::core::bindings::shown_value(value) };
                    ui.label(RichText::new(shown).color(ACCENT).size(12.5).monospace());
                    if ui.small_button("×").on_hover_text("Clear and type a value").clicked() { value.clear(); }
                });
            } else {
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(value)
                            .desired_width((ui.available_width() - 48.0).max(80.0))
                            .hint_text(if p.nullable { "Optional" } else { "Value" }),
                    );
                    ui.menu_button("{x}", |ui| {
                        for var in vars {
                            if ui.button(var).clicked() {
                                *value = format!("{{{{{var}}}}}");
                                ui.close();
                            }
                        }
                    });
                });
            }
            if stored.as_ref() != Some(&owned) && !(stored.is_none() && owned.is_empty()) {
                args.insert(key, owned);
            }
        });
    }
}

pub fn function_value_ui(
    ui: &mut Ui,
    value: &mut String,
    sources: &[SourceFile],
    vars: &[String],
) -> Option<usize> {
    let funcs: Vec<_> = sources
        .iter()
        .filter(|f| f.category == "Functions" && f.return_type != "void")
        .collect();
    if funcs.is_empty() {
        return None;
    }
    let mut open = None;
    let mut binding = decode(value);
    ui.menu_button("ƒ Custom Function", |ui| {
        for file in &funcs {
            if ui.button(&file.name).clicked() {
                binding = Some(FunctionValue {
                    name: file.name.clone(),
                    args: BTreeMap::new(),
                });
                ui.close();
            }
        }
    });
    if let Some(mut b) = binding {
        let mut clear = false;
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("ƒ {}", b.name)).strong());
                clear = ui.small_button("Remove function").clicked();
            });
            if let Some(file) = funcs.iter().find(|f| f.name == b.name) {
                if ui.small_button("</> Open function code").clicked() {
                    open = sources
                        .iter()
                        .position(|f| f.category == "Functions" && f.name == b.name);
                }
                arguments_ui(ui, file, &mut b.args, "", vars);
            } else {
                ui.colored_label(RED, "This function no longer exists.");
            }
        });
        *value = if clear { String::new() } else { encode(&b) };
    }
    open
}

pub fn insert_widget(schema: &mut SchemaUi, editor: &mut Editor, file: &SourceFile) {
    insert_widget_at(schema, editor, file, None);
}

pub fn insert_named_widget(schema: &mut SchemaUi, editor: &mut Editor, name: &str, target: Option<(u64, usize)>) {
    if let Some(file) = find(&editor.project, "Widgets", name).cloned() {
        insert_widget_at(schema, editor, &file, target);
    } else {
        editor.toast("This custom widget is no longer in the project");
    }
}

fn insert_widget_at(schema: &mut SchemaUi, editor: &mut Editor, file: &SourceFile, target: Option<(u64, usize)>) {
    schema.code_return = None;
    let mut node = Node::new(Kind::CustomWidget);
    node.name = file.name.clone();
    *node.props.custom_name_mut() = file.name.clone();
    node.props.width_mode = SizeMode::Fixed;
    node.props.height_mode = SizeMode::Fixed;
    node.props.width = 220.0;
    node.props.height = 100.0;
    editor.insert_node(node, target);
    editor.left = LeftTab::Pages;
    editor.right = RightTab::Properties;
}

pub fn edit_widget(schema: &mut SchemaUi, editor: &mut Editor, name: &str) {
    if let Some(index) = editor.project.custom_code.iter()
        .position(|file| file.category == "Widgets" && file.name == name) {
        schema.code_sel = index;
        schema.code_tab = 0;
        schema.code_search.clear();
        schema.code_return = None;
        editor.left = LeftTab::CustomCode;
    }
}

pub struct Usage {
    pub label: String,
    pub editing: Editing,
    pub node: Option<u64>,
    pub flow: Option<crate::action::FlowEditor>,
}
pub fn usages(project: &Project, file: &SourceFile) -> Vec<Usage> {
    use crate::action::{FlowEditor, FlowTarget, Sel};
    fn visit(
        list: &[Action],
        path: &[(usize, usize)],
        file: &SourceFile,
        target: FlowTarget,
        trigger: Trigger,
        editing: Editing,
        name: &str,
        out: &mut Vec<Usage>,
    ) {
        for (idx, action) in list.iter().enumerate() {
            if let Action::Do(c) = action {
                let category = if c.kind == "custom_action" {
                    "Actions"
                } else if c.kind == "custom_function" {
                    "Functions"
                } else {
                    ""
                };
                if (category == file.category && c.get("name") == file.name)
                    || c.params.values().any(|v| value_uses(v, file))
                {
                    let mut flow = FlowEditor::new(target, trigger);
                    flow.sel = Some(Sel {
                        path: path.to_vec(),
                        idx,
                    });
                    out.push(Usage {
                        label: format!("{name} · {} · Action {}", trigger.label(), idx + 1),
                        editing,
                        node: match target {
                            FlowTarget::Widget(id) => Some(id),
                            _ => None,
                        },
                        flow: Some(flow),
                    });
                }
            }
            for (branch, actions) in action.branches().iter().enumerate() {
                let mut p = path.to_vec();
                p.push((idx, branch));
                visit(actions, &p, file, target, trigger, editing, name, out);
            }
        }
    }
    let mut out = vec![];
    for (editing, name, root, load) in project
        .pages
        .iter()
        .map(|p| {
            (
                Editing::Page(p.id),
                p.name.as_str(),
                &p.root,
                Some((p.id, &p.on_load)),
            )
        })
        .chain(
            project
                .components
                .iter()
                .map(|c| (Editing::Component(c.id), c.name.as_str(), &c.root, None)),
        )
    {
        if let Some((id, load)) = load {
            visit(
                load,
                &[],
                file,
                FlowTarget::PageLoad(id),
                Trigger::OnTap,
                editing,
                name,
                &mut out,
            );
        }
        root.walk(&mut |n| {
            if (file.category == "Widgets" && *n.props.custom_name() == file.name)
                || value_uses(n.props.text(), file)
                || n.props.custom_args().values().any(|v| value_uses(v, file))
            {
                out.push(Usage {
                    label: format!("{name} · {}", n.display_name()),
                    editing,
                    node: Some(n.id),
                    flow: None,
                });
            }
            for flow in &n.flows {
                visit(
                    &flow.actions,
                    &[],
                    file,
                    FlowTarget::Widget(n.id),
                    flow.trigger,
                    editing,
                    &format!("{name} / {}", n.display_name()),
                    &mut out,
                );
            }
        });
    }
    if file.category=="Actions" && crate::editor::code::file_editor::uses_action(project,&file.name) {
        out.push(Usage{label:"main.dart · Startup actions".into(),editing:Editing::Page(project.initial_page),node:None,flow:None});
    }
    out
}
/// Include named references that are still waiting in the File settings draft.
/// The project-only query above remains suitable for exports and persisted data.
pub fn editor_usages(editor: &Editor, file: &SourceFile) -> Vec<Usage> {
    let mut uses = usages(&editor.project, file);
    if file.category == "Actions" && crate::editor::code::file_editor::uses_action_in_editor(editor, &file.name)
        && !uses.iter().any(|usage| usage.label == "main.dart · Startup actions")
    {
        uses.push(Usage { label: "main.dart · Startup actions".into(),
            editing: Editing::Page(editor.project.initial_page), node: None, flow: None });
    }
    uses
}

pub fn open_usage(schema: &mut SchemaUi, editor: &mut Editor, usage: Usage) {
    crate::editor::code::file_editor::close(editor);
    if usage.label=="main.dart · Startup actions" {
        crate::editor::code::file_editor::open(schema, editor,crate::editor::code::file_editor::MAIN);
        return;
    }
    schema.code_return = None;
    editor.editing = usage.editing;
    editor.selected = usage.node;
    editor.left = LeftTab::Pages;
    editor.right = if usage.flow.is_some() {
        RightTab::Actions
    } else {
        RightTab::Properties
    };
    editor.flow_editor = usage.flow;
}

pub fn definition_ui(ui: &mut Ui, file: &mut SourceFile) {
    egui::CollapsingHeader::new("Arguments & return value").default_open(true).show(ui, |ui| {
        if file.category != "Widgets" {
            ui.horizontal_wrapped(|ui| {
                ui.label("Return type");
                egui::ComboBox::from_id_salt("ret").selected_text(&file.return_type).show_ui(ui, |ui| { for t in TYPES.iter().copied().chain(crate::editor::data::sources::is_server(file).then_some("JSON")).chain(std::iter::once("void")) { ui.selectable_value(&mut file.return_type, t.into(), t); } });
                ui.checkbox(&mut file.return_list, "Is List"); ui.checkbox(&mut file.return_nullable, "Nullable");
            });
        }
        if file.category == "Actions" { ui.checkbox(&mut file.include_context, "Include BuildContext"); }
        let mut remove = None;
        for (i, p) in file.parameters.iter_mut().enumerate() {
            ui.push_id(i, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut p.name).desired_width(130.0));
                    egui::ComboBox::from_id_salt("arg_type").selected_text(&p.ty).width(90.0).show_ui(ui, |ui| { for t in TYPES.iter().copied().chain((file.category == "Widgets").then_some("Action")) { ui.selectable_value(&mut p.ty, t.to_string(), t); } });
                    ui.checkbox(&mut p.is_list, "List"); ui.checkbox(&mut p.nullable, "Nullable");
                    if ui.small_button("×").clicked() { remove = Some(i); }
                });
            });
        }
        if let Some(i) = remove { file.parameters.remove(i); }
        if ui.small_button("+ Add Argument").clicked() { let name = (1..).map(|i| format!("argument{i}")).find(|n| !file.parameters.iter().any(|p| p.name == *n)).unwrap(); file.parameters.push(Parameter { name, ..Default::default() }); }
        if let Some(error) = definition_error(file) { ui.colored_label(RED, error); }
        let managed = file.source.contains(BEGIN) && file.source.contains(END);
        if ui.add_enabled(managed && definition_error(file).is_none(), egui::Button::new("Apply definition to code")).clicked() { update_signature(file); }
        ui.label(RichText::new(if managed { "Apply updates the signature and keeps the code between the CUSTOM CODE markers." } else { "For existing source, keep its signature in sync manually. Your source is preserved." }).color(MUTED).size(11.5));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Custom code that isn't Dart is an error of the project that blocks the export, said with its line (the
    /// synthetic sources below); every custom file of the test projects reads well (strings, raw strings,
    /// interpolations, nested comments).
    #[test]
    fn custom_code_that_isnt_dart_is_said() {
        assert_eq!(syntax_error("void f() {\n  return;\n\nè¨olpèok\n}\n").as_deref(), Some("line 4: « è » isn't Dart outside a string or a comment"));
        assert_eq!(syntax_error("void f() {\n  g(1];\n}").as_deref(), Some("line 2: ] closes the ( of line 2"));
        assert_eq!(syntax_error("void f() {\n").as_deref(), Some("line 1: this { is never closed"));
        assert_eq!(syntax_error("var s = 'été';").as_deref(), None);
        assert_eq!(syntax_error("var s = 'a ${b.map((x) { return '${x}}'; })} c'; /* /* été */ */ // é\nvar r = r'\\d{'; var t = '''\n{ é\n''';").as_deref(), None);
        assert_eq!(syntax_error("var s = 'open;\n").as_deref(), Some("line 1: a string isn't closed on its line"));
        let mut found = vec![];
        let mut projects = vec![crate::export::codegen::kitchen_sink()];
        for f in std::fs::read_dir(crate::repo::root().join("golden/project")).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")) {
            projects.push(crate::core::model::project_from_json(&std::fs::read_to_string(f.path()).unwrap()).unwrap());
        }
        for p in &projects {
            for file in p.custom_code.iter().filter(|f| f.category != "Cloud Functions") {
                if let Some(e) = syntax_error(&file.source) { found.push(format!("{} › {}: {e}", p.name, file.name)); }
            }
        }
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn definitions_preserve_bodies_and_old_projects_load() {
        let mut file = new_file(&Project::blank("Test"), "Actions");
        file.source = file.source.replace("return null;", "return 42;");
        file.parameters.push(Parameter {
            name: "count".into(),
            ty: "int".into(),
            ..Default::default()
        });
        update_signature(&mut file);
        assert!(file.source.contains("BuildContext context, int count"));
        assert!(file.source.contains("return 42;"));
        let old: SourceFile = serde_json::from_str(
            r#"{"name":"legacy","category":"Actions","source":"Future legacy(context) async {}"}"#,
        )
        .unwrap();
        assert!(old.parameters.is_empty());
        assert!(old.include_context);
        assert_eq!(old.source, "Future legacy(context) async {}");
    }

    #[test]
    fn nested_flow_links_and_renames_survive_roundtrip() {
        let mut p = sample_project();
        let action = p.custom_code[1].clone();
        let call = p.pages[0].root.children[2].flows[0].actions.remove(0);
        p.pages[0].root.children[2].flows[0].actions.insert(
            0,
            Action::Conditional {
                condition: Condition::default(),
                then: vec![call],
                else_ifs: vec![],
                otherwise: vec![],
            },
        );
        let uses = usages(&p, &action);
        assert_eq!(uses.len(), 1);
        assert_eq!(
            uses[0].flow.as_ref().unwrap().sel.as_ref().unwrap().path,
            vec![(0, 0)]
        );
        rename_references(&mut p, "Actions", "uppercaseMessage", "formatMessage");
        p.custom_code[1].name = "formatMessage".into();
        rename_references(&mut p, "Functions", "greeting", "welcome");
        p.custom_code[0].name = "welcome".into();
        rename_references(&mut p, "Widgets", "WelcomeCard", "GreetingCard");
        p.custom_code[2].name = "GreetingCard".into();
        let p: Project = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(usages(&p, &p.custom_code[0]).len(), 1);
        assert_eq!(usages(&p, &p.custom_code[1]).len(), 1);
        assert_eq!(usages(&p, &p.custom_code[2]).len(), 1);
    }

    #[test]
    fn exported_custom_project_calls_real_definitions_and_values() {
        let p = sample_project();
        let files = crate::export::codegen::all_files(&p);
        let page = &files
            .iter()
            .find(|f| f.path.contains("home_page.dart"))
            .unwrap()
            .text;
        assert!(page.contains("functions.greeting('Ada')"));
        assert!(page.contains("custom_widgets.WelcomeCard(width: 280.0, height: 90.0, caption: 'Widget personnalisé')"));
        assert!(page.contains(
            "final actionResult = await actions.uppercaseMessage(context, 'Test réussi');"
        ));
        assert!(page.contains("Text(actionResult.toString())"), "{page}");
        assert!(!page.contains("(s) => s.actionResult)"));
        let index = &files
            .iter()
            .find(|f| f.path == "lib/custom_code/actions/index.dart")
            .unwrap()
            .text;
        assert!(!index.contains("TODO"));
        assert!(index.contains("export 'uppercase_message.dart'"));
        let dir = crate::repo::root().join("target/custom-code-check");
        crate::export::codegen::export(&p, &dir).unwrap();
        std::fs::write(
            dir.join("project.json"),
            serde_json::to_string_pretty(&p).unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn original_custom_widget_dimensions_are_enforced_and_can_be_disabled() {
        let mut project = sample_project();
        let node = &mut project.pages[0].root.children[1];
        let mut legacy = serde_json::to_value(&node.props).unwrap();
        legacy.as_object_mut().unwrap().remove("enforce_custom_widget_dimensions");
        let props: WidgetProps = serde_json::from_value(legacy).unwrap();
        assert!(props.enforce_custom_widget_dimensions());
        assert_eq!(crate::widget::custom_widget::dimension_error(node), None);
        node.props.width_mode = SizeMode::Auto;
        assert!(crate::widget::custom_widget::dimension_error(node).unwrap().starts_with("Width not specified"));
        node.props.height_mode = SizeMode::Auto;
        assert!(crate::widget::custom_widget::dimension_error(node).unwrap().starts_with("Dimensions not specified"));
        node.props.width_mode = SizeMode::Fixed;
        assert!(crate::widget::custom_widget::dimension_error(node).unwrap().starts_with("Height not specified"));
        assert!(!project_errors(&project).is_empty());
        assert!(crate::export::codegen::export(
            &project,
            &std::env::temp_dir().join("fullapp-missing-widget-dimensions")
        ).is_err());
        *project.pages[0].root.children[1].props.enforce_custom_widget_dimensions_mut() = false;
        assert!(project_errors(&project).is_empty());
        let page = crate::export::codegen::page_file(&project, &project.pages[0]);
        assert!(!page.text.contains("Container(width: 280.0, height: null, child:"));
        let node = &mut project.pages[0].root.children[1];
        node.props.height_mode = SizeMode::Fixed;
        *node.props.enforce_custom_widget_dimensions_mut() = true;
        let page = crate::export::codegen::page_file(&project, &project.pages[0]);
        assert!(page.text.contains("Container(width: 280.0, height: 90.0, child:"));
        assert!(page.text.contains("custom_widgets.WelcomeCard(width: 280.0, height: 90.0"));

        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        app.project.open(project);
        app.editing = Editing::Page(app.project.pages[0].id);
        app.selected = Some(app.project.pages[0].root.children[1].id);
        app.left = LeftTab::Pages;
        app.right = RightTab::Properties;
        // Padding, Alignment and Value Key come first now (live captures): search the section.
        app.prop_query = "width".into();
        for _ in 0..3 { frame(&ctx, &mut app, vec![]); }
        click_label(&ctx, &mut app, "Enforce Width and Height");
        assert!(!app.project.pages[0].root.children[1].props.enforce_custom_widget_dimensions());
        click_label(&ctx, &mut app, "Enforce Width and Height");
        assert!(app.project.pages[0].root.children[1].props.enforce_custom_widget_dimensions());
    }

    #[test]
    fn typed_arguments_and_function_outputs_are_generated() {
        let mut p = sample_project();
        let mut call = crate::action::new_call(crate::action::def("custom_function").unwrap());
        call.params.insert("name".into(), "greeting".into());
        call.params.insert("arg:name".into(), "Grace".into());
        call.output = "greetResult".into();
        assert_eq!(
            crate::action::dart_lines(&call, &crate::export::codegen::Gen::new(&p)),
            vec!["final greetResult = functions.greeting('Grace');"]
        );
        p.app_state
            .push(Variable::new("username", VarType::String, "Ada"));
        assert_eq!(
            value_dart("{{username}}", &Parameter::default(), &p),
            "AppState.instance.username"
        );
        assert_eq!(
            value_dart("{{greetResult}}", &Parameter::default(), &p),
            "greetResult"
        );
        assert_eq!(
            value_dart(
                "7",
                &Parameter {
                    ty: "int".into(),
                    ..Default::default()
                },
                &p
            ),
            "7"
        );
        assert_eq!(
            value_dart(
                "0.125",
                &Parameter {
                    ty: "double".into(),
                    ..Default::default()
                },
                &p
            ),
            "0.125"
        );
        assert_eq!(
            value_dart("Hello {{username}}", &Parameter::default(), &p),
            "'Hello ${AppState.instance.username}'"
        );
        assert_eq!(
            value_dart(
                "",
                &Parameter {
                    nullable: true,
                    ..Default::default()
                },
                &p
            ),
            "null"
        );
    }

    #[test]
    fn widget_callback_exports_its_flow_and_missing_sources_block_export() {
        let mut p = sample_project();
        p.custom_code[2].parameters.push(Parameter {
            name: "onSubmit".into(),
            ty: "Action".into(),
            ..Default::default()
        });
        update_signature(&mut p.custom_code[2]);
        assert!(p.custom_code[2]
            .source
            .contains("final Future<void> Function()? onSubmit;"));
        let node = &mut p.pages[0].root.children[1];
        node.props
            .custom_args_mut()
            .insert("onSubmit".into(), Trigger::OnTap.label().into());
        node.flows.push(ActionFlow {
            trigger: Trigger::OnTap,
            actions: vec![Action::ShowSnackBar {
                message: "Callback ran".into(),
                millis: 4000,
            }],
        });
        let page = crate::export::codegen::page_file(&p, &p.pages[0]);
        assert!(page.text.contains("onSubmit: () async {"));
        assert!(page.text.contains("Text('Callback ran')"));
        assert!(!page.text.contains("InkWell("));
        assert!(project_errors(&p).is_empty());
        let dir = crate::repo::root()
            .join("target/custom-code-callback-check");
        crate::export::codegen::export(&p, &dir).unwrap();
        p.custom_code.remove(1);
        assert!(project_errors(&p)
            .iter()
            .any(|s| s.contains("uppercaseMessage")));
        assert!(crate::export::codegen::export(
            &p,
            &std::env::temp_dir().join("fullapp-missing-custom-code")
        )
        .is_err());
    }

    fn frame(ctx: &egui::Context, app: &mut FlowApp, events: Vec<egui::Event>) -> egui::FullOutput {
        ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1600.0, 1000.0),
                )),
                events,
                ..Default::default()
            },
            |ctx| app.draw_ui(ctx),
        )
    }
    fn click_label(ctx: &egui::Context, app: &mut FlowApp, text: &str) {
        let out = frame(ctx, app, vec![]);
        fn locate(shape: &egui::Shape, text: &str) -> Option<egui::Pos2> {
            match shape {
                egui::Shape::Text(t) if t.galley.job.text == text => {
                    Some(t.pos + t.galley.size() / 2.0)
                }
                egui::Shape::Vec(shapes) => shapes.iter().find_map(|s| locate(s, text)),
                _ => None,
            }
        }
        let pos = out
            .shapes
            .iter()
            .find_map(|s| locate(&s.shape, text))
            .unwrap_or_else(|| panic!("Missing button: {text}"));
        frame(
            ctx,
            app,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        frame(
            ctx,
            app,
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
    }

    #[test]
    fn flow_code_usage_and_widget_links_are_clickable() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        app.project.open(sample_project());
        app.editing = Editing::Page(app.project.pages[0].id);
        let id = app.project.pages[0].root.children[2].id;
        app.selected = Some(id);
        let mut editor =
            crate::action::FlowEditor::new(crate::action::FlowTarget::Widget(id), Trigger::OnTap);
        editor.sel = Some(crate::action::Sel {
            path: vec![],
            idx: 0,
        });
        app.flow_editor = Some(editor);
        for _ in 0..3 {
            frame(&ctx, &mut app, vec![]);
        }
        click_label(&ctx, &mut app, "</> Open code");
        assert_eq!(app.left, LeftTab::CustomCode);
        assert_eq!(app.schema.code_sel, 1);
        assert!(app.schema.code_return.is_some());
        click_label(&ctx, &mut app, "← Back to Action Flow Editor");
        assert!(app.flow_editor.is_some());
        assert_eq!(app.left, LeftTab::Pages);
        assert!(app.schema.code_return.is_none());
        app.flow_editor = None;
        app.left = LeftTab::CustomCode;
        app.schema.code_sel = 1;
        app.schema.code_tab = 2;
        let label = usages(&app.project, &app.project.custom_code[1])[0]
            .label
            .clone();
        click_label(&ctx, &mut app, &label);
        assert!(app.flow_editor.is_some());
        app.flow_editor = None;
        app.left = LeftTab::CustomCode;
        app.schema.code_sel = 2;
        app.schema.code_tab = 0;
        let count = app.project.pages[0].root.children.len();
        click_label(&ctx, &mut app, "+ Add to current page");
        assert_eq!(app.project.pages[0].root.children.len(), count + 1);
        assert!(project_errors(&app.project).is_empty());
        assert!(app.issues().iter().all(|(severity, _, _)| *severity != 2));
    }
}
