use super::*;

pub fn app_events_file(project: &Project) -> CodeFile {
    let names = &Names::STANDARD;
    let mut t = String::from("// ignore_for_file: constant_identifier_names\nimport 'dart:async';\nimport 'package:flutter/material.dart';\nimport '/actions/action_blocks.dart' as action_blocks;\n");
    for dt in project.data_types.iter().filter(|dt| project.app_events.iter().any(|e| e.data_type == dt.name)) {
        let path = format!("/backend/schema/structs/{}_struct.dart", snake(&dt.name));
        t.push_str(&format!("import '{path}';\nexport '{path}';\n"));
    }
    t.push('\n');
    t.push_str(&names.apply("/// Scope of where the event is being handled.\nenum «app_event_scope» { GLOBAL, LOCAL }\n\n"));
    t.push_str(&names.apply("abstract class «app_event» {\n  const «app_event»({required this.scope, this.debugId, this.waitForCompletion = true, required this.timestamp});\n  final «app_event_scope» scope;\n  final String? debugId;\n  final bool waitForCompletion;\n  final DateTime timestamp;\n}\n\n"));
    t.push_str(&names.apply("class «app_event_service» {\n  «app_event_service»._();\n  static final «app_event_service» instance = «app_event_service»._();\n  final StreamController<«app_event»> _localEvents = StreamController<«app_event»>.broadcast();\n  Stream<«app_event»> get localEventsStream => _localEvents.stream;\n\n  Future<void> triggerAppEvent(«app_event» event, {BuildContext? context}) async {\n    if (event.scope == «app_event_scope».LOCAL) {\n      _localEvents.add(event);\n      return;\n    }\n    final handled = handleGlobalEvent(event, context);\n    if (event.waitForCompletion) {\n      await handled;\n    }\n  }\n}\n"));
    let (_, blocks) = crate::action::custom_code_names(project);
    let mut cases = String::new();
    for event in &project.app_events {
        let class = pascal(&event.name);
        let scope = if event.scope == "GLOBAL" { "GLOBAL" } else { "LOCAL" };
        if !event.description.is_empty() { t.push_str(&format!("\n/// {}", event.description.replace(['\n', '\r'], " "))); }
        let (field, param) = if event.data_type.is_empty() { (String::new(), String::new()) } else {
            let ty = format!("{}Struct", pascal(&event.data_type));
            if event.nullable { (format!("  /// Structured data associated with {class}\n  final {ty}? data;\n"), "this.data, ".to_string()) }
            else { (format!("  /// Structured data associated with {class}\n  final {ty} data;\n"), "required this.data, ".to_string()) }
        };
        t.push_str(&format!("\nclass {class} extends {event} {{\n{field}  const {class}({{{param}super.debugId, super.waitForCompletion = true, required super.timestamp}}) : super(scope: {event_scope}.{scope});\n}}\n", event = names.app_event, event_scope = names.app_event_scope));
        if scope == "GLOBAL" {
            let handler = crate::action::ident_public(&event.handler);
            let comment = if event.description.is_empty() { String::new() } else { format!("      // {}\n", event.description.replace(['\n', '\r'], " ")) };
            let call = if blocks.contains(&handler) && !event.handler.trim().is_empty() {
                let data = if event.data_type.is_empty() { "" } else { " data: event.data," };
                format!("      await action_blocks.{handler}(context,{data});\n")
            } else { String::new() };
            cases.push_str(&format!("    case {class}():\n{comment}{call}      return;\n"));
        }
    }
    t.push_str(&format!("\n/// Handles global events.\nFuture<void> handleGlobalEvent({} event, BuildContext? context) async {{\n  if (context == null) return;\n  switch (event) {{\n{cases}    default:\n      return;\n  }}\n}}\n", names.app_event));
    CodeFile { path: "lib/app_events/app_events.dart".into(), text: t }
}

pub fn block_params(block: &ActionBlock) -> String {
    block.params.iter().map(|v| {
        let ty = if v.is_list { format!("List<{}>", v.ty.dart()) } else { v.ty.dart().to_string() };
        let nullable = if ty.starts_with("dynamic") { "" } else { "?" };
        format!("{ty}{nullable} {}, ", crate::action::ident(&v.name))
    }).collect()
}

pub fn all_files(project: &Project) -> Vec<CodeFile> {
    let merged = crate::setting::project_setup::dependency::model::with_libraries(project);
    let project = &*merged;
    let mut v = unfinished_files(project);
    standard::finish(project, &mut v);
    v
}

pub fn unfinished_files(project: &Project) -> Vec<CodeFile> {
    let names = &Names::STANDARD;
    let mut v = vec![main_file(project), app_state_file(project), theme_file(project), util_file(project), widgets_file(project)];
    let icon_rows = crate::core::project_setting::theme::ICONS.rows(project);
    if !icon_rows.is_empty() {
        let mut t = format!("import 'package:flutter/widgets.dart';\n\nclass {} {{\n  {}._();\n\n", names.custom_icons, names.custom_icons);
        let mut seen = std::collections::BTreeSet::new();
        for row in &icon_rows {
            if row.len() < 3 { continue; }
            let raw_name = row[0].trim();
            let family = row[1].trim();
            let code = row[2].trim().trim_start_matches("0x").trim_start_matches("0X");
            if raw_name.is_empty() || family.is_empty() || u32::from_str_radix(code, 16).is_err() { continue; }
            let clean: String = raw_name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
            if clean.is_empty() { continue; }
            let field = format!("k{clean}");
            if seen.insert(field.clone()) {
                t.push_str(&format!("  static const IconData {field} = IconData(0x{code}, fontFamily: {});\n", crate::localization::dart_string(family)));
            }
        }
        t.push_str("}\n");
        v.push(CodeFile { path: format!("lib/{}", names.support("custom_icons.dart")), text: t });
    }
    v.extend(crate::widget::support::files(project));
    let (pages, components) = crate::export::gen_cache::tree_files(project);
    v.extend(pages);
    v.extend(components);
    for d in &project.data_types {
        v.push(struct_file(names, d));
    }
    if !project.constants.is_empty() {
        let mut c = format!("import 'package:flutter/material.dart';\n\nabstract class {} {{\n", names.app_constants);
        for k in &project.constants {
            let ty = if k.is_list { format!("List<{}>", k.ty.dart()) } else { k.ty.dart().to_string() };
            let value = if k.is_list {
                let items: Vec<String> = serde_json::from_str::<Vec<String>>(&k.default).unwrap_or_default().iter().map(|i| state_literal(k.ty, i)).collect();
                format!("[{}]", items.join(", "))
            } else { state_literal(k.ty, &k.default) };
            c.push_str(&format!("  static const {ty} {} = {value};\n", camel(&k.name)));
        }
        c.push_str("}\n");
        v.push(CodeFile { path: "lib/app_constants.dart".into(), text: c });
    }
    let (acts, blocks) = crate::action::custom_code_names(project);
    let mut a = String::from("import 'package:flutter/material.dart';\n\n// Custom actions called from the action flows. Write their code here.\n");
    let action_files: Vec<_> = project.custom_code.iter().filter(|f| f.category == "Actions" && crate::editor::data::sources::source_error(f, &project.custom_code).is_none() && !f.exclude).collect();
    let declared: Vec<std::collections::BTreeSet<String>> = action_files
        .iter()
        .map(|f| {
            crate::export::codegen::custom_rewrite::top_level_names(&f.source)
                .into_iter()
                .filter(|n| !n.starts_with('_'))
                .collect()
        })
        .collect();
    for (i, file) in action_files.iter().enumerate() {
        let primary = camel(&file.name);
        let twice: Vec<&String> = declared[i]
            .iter()
            .filter(|n| **n != primary && declared.iter().enumerate().any(|(j, d)| j != i && d.contains(*n)))
            .collect();
        let hide = if twice.is_empty() { String::new() } else { format!(" hide {}", twice.iter().map(|n| n.as_str()).collect::<Vec<_>>().join(", ")) };
        a.push_str(&format!("export '{}.dart'{hide};\n", snake(&file.name)));
    }
    for n in &acts {
        if project.custom_code.iter().any(|f| f.category == "Actions" && camel(&f.name) == *n) { continue; }
        a.push_str(&format!("\nFuture<dynamic> {n}(BuildContext context) async {{\n  // TODO: write this custom action\n  return null;\n}}\n"));
    }
    v.push(CodeFile { path: "lib/custom_code/actions/index.dart".into(), text: a });
    let mut b = String::from("import 'package:flutter/material.dart';\n");
    if project.action_blocks.iter().any(|b| !b.actions.is_empty()) {
        b.push_str(&names.support_imports());
        b.push_str("import '/app_state.dart';\nimport '/custom_code/actions/index.dart' as actions;\nimport '/custom_code/functions/index.dart' as functions;\nimport '/actions/action_blocks.dart' as action_blocks;\n");
        b.push_str(&crate::action::export::page_imports(project));
        for c in &project.components { b.push_str(&crate::widget::component_ref::import(names, c)); }
        for page in &project.pages { b.push_str(&format!("import '/{}';\n", names.page_path(&page.name))); }
    }
    b.push_str("\n// Action blocks: reusable groups of actions.\n");
    for block in project.action_blocks.iter().filter(|b| b.page.is_none()) {
        let name = crate::action::ident(&block.name);
        let params = block_params(block);
        let mut g = Gen { in_action_block: true, ..Gen::new(project) };
        g.actions(1, &block.actions);
        g.out = g.out.split_inclusive('\n').filter(|l| !matches!(l.trim(), "safeSetState(() {});" | "setState(() {});")).collect();
        if !block.description.trim().is_empty() { b.push_str(&format!("\n/// {}", block.description.trim().replace("\r\n", "\n").replace('\r', "\n").replace('\n', "\n/// "))); }
        let data = if block.params.iter().any(|v| crate::action::ident(&v.name) == "data") { "" } else { "dynamic data" };
        let params = format!("{params}{data}");
        let params = params.trim_end().trim_end_matches(',');
        let params = if params.is_empty() { String::new() } else { format!(", {{{params}}}") };
        b.push_str(&format!("\nFuture {name}(BuildContext context{params}) async {{\n{}}}\n", g.out));
    }
    for n in blocks.iter().filter(|n| !project.action_blocks.iter().any(|b| crate::action::ident(&b.name) == **n)) {
        b.push_str(&format!("\nFuture {n}(BuildContext context, {{dynamic data}}) async {{\n  // TODO: the actions of this block\n}}\n"));
    }
    let b = struct_imports(project, b);
    v.push(CodeFile { path: "lib/actions/action_blocks.dart".into(), text: b });
    v.push(app_events_file(project));
    v.push(crate::editor::data::variable_sources::export_file(project));
    v.extend(crate::editor::property::inspector_export::files(project));
    v.extend(crate::setting::integration::export_files(project));
    v.extend(crate::editor::data::sources::export_files(project));
    v.extend(crate::action::online::export_files(project));
    v.extend(crate::action::export::export_files(project));
    v.extend(crate::action::online::edge_files(project));
    v.extend(crate::editor::data::schema::extra_files(project));
    v.extend(crate::localization::export_files(project));
    v.extend(crate::setting::project_setup::dependency::model::custom_class_exports(project));
    v.extend(crate::setting::integration::supabase::backend::export_file(project));
    v.extend(crate::setting::project_setup::firebase::export::files(project));
    v.extend(crate::run::local_backend::dart_file(project));
    v.extend(crate::setting::project_setup::dynamic_links::files(project));
    v.extend(crate::editor::code::file_editor::export_files(project));
    crate::setting::app_setting::live_activity::export::patch(project, &mut v);
    if crate::setting::platform_settings::enabled(project).contains(&"web") {
        v.push(CodeFile { path: crate::export::platform_scaffold::WEB_INDEX.into(), text: crate::export::platform_scaffold::web_index(project) });
        v.push(CodeFile { path: crate::setting::platform_settings::WEB_BOOTSTRAP.into(), text: crate::setting::platform_settings::web_bootstrap(project) });
    }
    let web_image_proxy = crate::setting::platform_settings::web_image_proxy_file(project);
    if let Some(text) = &web_image_proxy { v.push(CodeFile { path: format!("lib/{}", names.support("web_image_proxy.dart")), text: text.clone() }); }
    let util = format!("lib/{}", names.support(names.util_file));
    for file in &mut v {if file.path == util {file.text.insert_str(0,"export '/app_events/app_events.dart';\nexport 'internationalization.dart';\nexport '/environment_values.dart';\nexport 'variable_sources.dart';\nexport 'inspector_runtime.dart';\nexport 'lat_lng.dart';\nexport 'dart:typed_data' show Uint8List;\nexport 'dart:convert' show jsonEncode, jsonDecode;\nexport 'dart:math' show min, max;\n");}}
    if web_image_proxy.is_some() { for file in &mut v { if file.path == util { file.text.insert_str(0, "export 'web_image_proxy.dart';\n"); } } }
    crate::editor::data::sources::import_code_files(project, &mut v);
    if crate::run::local_backend::any(project) { for file in &mut v { if file.path == util { file.text.insert_str(0, "export '/backend/local_backend.dart' show LocalBackend;\n"); } } }
    const ANALYTICS_EXPORT: &str = "export '/backend/firebase_analytics/analytics.dart';";
    let analytics_exported = v.iter().any(|file| file.path != util && file.text.lines().any(|l| l.trim() == ANALYTICS_EXPORT));
    if crate::setting::integration::analytics::exported(project) && !analytics_exported { for file in &mut v { if file.path == util { file.text.insert_str(0, &format!("{ANALYTICS_EXPORT}\n")); } } }
    v.push(CodeFile { path: format!("lib/{}", names.support("lat_lng.dart")), text: names.apply(crate::widget::dart_helpers::LAT_LNG_FILE) });
    v.iter_mut().for_each(crate::widget::support::package_imports);
    crate::setting::project_setup::firebase::export::finish(project, &mut v);
    v.push(pubspec(project));
    crate::setting::app_setting::library::export(project, &mut v);
    v.push(CodeFile { path: "analysis_options.yaml".into(), text: "include: package:flutter_lints/flutter.yaml\n".into() });
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn action_blocks_import_referenced_structs_and_enums() {
        use crate::core::bindings::{Binding, Source, bound_value};
        use crate::editor::code::custom::Parameter;
        use crate::editor::data::sources::SourceFile;

        let mut p = Project::blank("Blocks");
        p.data_types.push(DataType {
            name: "appVocals".into(),
            fields: vec![Variable::new("id", VarType::String, "")],
            folder: String::new(),
        });
        p.enums.push(crate::editor::data::schema::EnumDef {
            name: "vocalMode".into(),
            values: vec!["fast".into(), "pro".into()],
            folder: String::new(),
        });
        p.app_state.push(Variable::new("rawList", VarType::Json, "[]"));
        p.custom_code.push(SourceFile {
            name: "sortVocals".into(),
            category: "Functions".into(),
            parameters: vec![Parameter {
                name: "items".into(),
                ty: "AppVocalsStruct".into(),
                is_list: true,
                nullable: false,
            }],
            return_type: "List<AppVocalsStruct>".into(),
            source: "List<AppVocalsStruct> sortVocals(List<AppVocalsStruct> items) => items;".into(),
            ..Default::default()
        });
        let mut expr_binding = Binding::new(Source::CustomExpression, "__dart");
        expr_binding.args.insert(
            "expression".into(),
            crate::core::bindings::Input::literal(
                VarType::String,
                "functions.sortVocals(((appState.rawList as List?) ?? const []).map((e) => (e is AppVocalsStruct ? e : AppVocalsStruct.fromMap(Map<String, dynamic>.from(e as Map)))).toList(), deserializeEnum<VocalMode>('fast'))",
            ),
        );
        let mut call = crate::action::new_call(crate::action::def("update_app_state").unwrap());
        call.params.insert("variable".into(), "rawList".into());
        call.params.insert("value".into(), bound_value(&expr_binding));
        p.action_blocks.push(ActionBlock {
            id: 1,
            name: "refreshVocals".into(),
            description: String::new(),
            params: vec![],
            actions: vec![Action::Do(call)],
            page: None,
            callback: false,
        });
        let files = all_files(&p);
        let blocks = files.iter().find(|f| f.path == "lib/actions/action_blocks.dart").unwrap();
        assert!(
            blocks.text.contains("import '/backend/schema/structs/app_vocals_struct.dart';"),
            "action_blocks.dart doit importer AppVocalsStruct:\n{}",
            blocks.text
        );
        assert!(
            blocks.text.contains("import '/backend/schema/enums/enums.dart';"),
            "action_blocks.dart doit importer enums.dart pour deserializeEnum<VocalMode>:\n{}",
            blocks.text
        );
    }
}
