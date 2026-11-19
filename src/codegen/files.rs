//! Every file of the exported project (`all_files`), and the files made of the project's settings: app events,
//! app constants, custom actions' index, action blocks.

use super::*;

/// Every file of the exported project, in the order the code viewer lists them.
/// lib/app_events/app_events.dart: one class per app event and the event service, with
/// the names the original generates (generateAppEventsTemplate 0xf9dfbc, _generateAppEventClass
/// 0xf9e1ec, generateAppEventsHandlerTemplate 0xf9d01c). The service itself is the rebuild's own
/// code: the original imports it from its ff_commons package.
pub(super) fn app_events_file(project: &Project) -> CodeFile {
    let mut t = String::from("// ignore_for_file: constant_identifier_names\nimport 'dart:async';\nimport 'package:flutter/material.dart';\nimport '/actions/action_blocks.dart' as action_blocks;\n");
    // Struct types the events carry ("import '/backend/schema/structs/index.dart';" in the
    // original); also exported so pages that trigger the events can build their data.
    for dt in project.data_types.iter().filter(|dt| project.app_events.iter().any(|e| e.data_type == dt.name)) {
        let path = format!("/backend/schema/structs/{}_struct.dart", snake(&dt.name));
        t.push_str(&format!("import '{path}';\nexport '{path}';\n"));
    }
    t.push('\n');
    t.push_str("/// Scope of where the event is being handled.\nenum FFAppEventScope { GLOBAL, LOCAL }\n\n");
    t.push_str("abstract class FFAppEvent {\n  const FFAppEvent({required this.scope, this.debugId, this.waitForCompletion = true, required this.timestamp});\n  final FFAppEventScope scope;\n  final String? debugId;\n  final bool waitForCompletion;\n  final DateTime timestamp;\n}\n\n");
    t.push_str("class FFAppEventService {\n  FFAppEventService._();\n  static final FFAppEventService instance = FFAppEventService._();\n  final StreamController<FFAppEvent> _localEvents = StreamController<FFAppEvent>.broadcast();\n  Stream<FFAppEvent> get localEventsStream => _localEvents.stream;\n\n  Future<void> triggerAppEvent(FFAppEvent event, {BuildContext? context}) async {\n    if (event.scope == FFAppEventScope.LOCAL) {\n      _localEvents.add(event);\n      return;\n    }\n    final handled = handleGlobalEvent(event, context);\n    if (event.waitForCompletion) {\n      await handled;\n    }\n  }\n}\n");
    let (_, blocks) = crate::actions::custom_code_names(project);
    let mut cases = String::new();
    for event in &project.app_events {
        let class = pascal(&event.name);
        let scope = if event.scope == "GLOBAL" { "GLOBAL" } else { "LOCAL" };
        // _generateAppEventClass 0xf9e1ec: optional description, typed data field
        // (nullable "T?" or "required this.data"), then the fixed super parameters.
        if !event.description.is_empty() { t.push_str(&format!("\n/// {}", event.description.replace('\n', " "))); }
        let (field, param) = if event.data_type.is_empty() { (String::new(), String::new()) } else {
            let ty = format!("{}Struct", pascal(&event.data_type));
            if event.nullable { (format!("  /// Structured data associated with {class}\n  final {ty}? data;\n"), "this.data, ".to_string()) }
            else { (format!("  /// Structured data associated with {class}\n  final {ty} data;\n"), "required this.data, ".to_string()) }
        };
        t.push_str(&format!("\nclass {class} extends FFAppEvent {{\n{field}  const {class}({{{param}super.debugId, super.waitForCompletion = true, required super.timestamp}}) : super(scope: FFAppEventScope.{scope});\n}}\n"));
        // _generateSingleEventHandler 0xf9d654: case, optional description comment, the
        // block call with `data: event.data` when the event has data, then return.
        if scope == "GLOBAL" {
            let handler = crate::actions::ident_public(&event.handler);
            let comment = if event.description.is_empty() { String::new() } else { format!("      // {}\n", event.description.replace('\n', " ")) };
            let call = if blocks.contains(&handler) && !event.handler.trim().is_empty() {
                let data = if event.data_type.is_empty() { "" } else { " data: event.data," };
                format!("      await action_blocks.{handler}(context,{data});\n")
            } else { String::new() };
            cases.push_str(&format!("    case {class}():\n{comment}{call}      return;\n"));
        }
    }
    t.push_str(&format!("\n/// Handles global events.\nFuture<void> handleGlobalEvent(FFAppEvent event, BuildContext? context) async {{\n  if (context == null) return;\n  switch (event) {{\n{cases}    default:\n      return;\n  }}\n}}\n"));
    CodeFile { path: "lib/app_events/app_events.dart".into(), text: t }
}

pub fn all_files(project: &Project) -> Vec<CodeFile> {
    let mut v = vec![main_file(project), app_state_file(project), theme_file(project), util_file(project), widgets_file(project)];
    // The files of lib/flutter_flow/ the widgets need.
    v.extend(crate::widgets::support::files(project));
    // page_file and component_file, reusing the files whose inputs didn't change (crate::gen_cache).
    let (pages, components) = crate::gen_cache::tree_files(project);
    v.extend(pages);
    v.extend(components);
    for d in &project.data_types {
        v.push(struct_file(d));
    }
    // FlutterFlow's app constants (FFAppConstants.<name>), read by the project's custom code.
    if !project.constants.is_empty() {
        let mut c = String::from("import 'package:flutter/material.dart';\n\nabstract class FFAppConstants {\n");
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
    let (acts, blocks) = crate::actions::custom_code_names(project);
    let mut a = String::from("import 'package:flutter/material.dart';\n\n// Custom actions called from the action flows. Write their code here.\n");
    for file in project.custom_code.iter().filter(|f| f.category == "Actions" && crate::sources::source_error(f, &project.custom_code).is_none() && !f.exclude) {
        a.push_str(&format!("export '{}.dart';\n", snake(&file.name)));
    }
    for n in &acts {
        if project.custom_code.iter().any(|f| f.category == "Actions" && camel(&f.name) == *n) { continue; }
        a.push_str(&format!("\nFuture<dynamic> {n}(BuildContext context) async {{\n  // TODO: write this custom action\n  return null;\n}}\n"));
    }
    v.push(CodeFile { path: "lib/custom_code/actions/index.dart".into(), text: a });
    let mut b = String::from("import 'package:flutter/material.dart';\n");
    // A defined block's actions are written as a page's: they use what pages import (and call other blocks).
    if project.action_blocks.iter().any(|b| !b.actions.is_empty()) {
        b.push_str("import '/flutter_flow/flutter_flow_theme.dart';\nimport '/flutter_flow/flutter_flow_util.dart';\nimport '/flutter_flow/flutter_flow_widgets.dart';\nimport '/app_state.dart';\nimport '/custom_code/actions/index.dart' as actions;\nimport '/custom_code/functions/index.dart' as functions;\nimport '/actions/action_blocks.dart' as action_blocks;\n");
        b.push_str(&crate::action_exports::page_imports(project));
    }
    b.push_str("\n// Action blocks: reusable groups of actions.\n");
    // Defined blocks: their parameters as named arguments and their actions as the body.
    for block in &project.action_blocks {
        let name = crate::actions::ident(&block.name);
        let params: String = block.params.iter().map(|v| {
            let ty = if v.is_list { format!("List<{}>", v.ty.dart()) } else { v.ty.dart().to_string() };
            format!("{ty}? {}, ", crate::actions::ident(&v.name))
        }).collect();
        let mut g = Gen::new(project);
        crate::actions::IN_ACTION_BLOCK.with(|b| b.set(true));
        g.actions(1, &block.actions);
        crate::actions::IN_ACTION_BLOCK.with(|b| b.set(false));
        if !block.description.trim().is_empty() { b.push_str(&format!("\n/// {}", block.description.trim().replace('\n', "\n/// "))); }
        b.push_str(&format!("\nFuture {name}(BuildContext context, {{{params}dynamic data}}) async {{\n{}}}\n", g.out));
    }
    for n in blocks.iter().filter(|n| !project.action_blocks.iter().any(|b| crate::actions::ident(&b.name) == **n)) {
        // Event handlers pass the event's data (addLocalAppEventHandlerCode 0x1134ec0,
        // _generateSingleEventHandler 0xf9d654: `data: event.data`).
        b.push_str(&format!("\nFuture {n}(BuildContext context, {{dynamic data}}) async {{\n  // TODO: the actions of this block\n}}\n"));
    }
    v.push(CodeFile { path: "lib/actions/action_blocks.dart".into(), text: b });
    v.push(app_events_file(project));
    v.push(crate::variable_sources::export_file(project));
    v.extend(crate::inspector_export::files(project));
    v.extend(crate::sources::export_files(project));
    v.extend(crate::online_actions::export_files(project));
    v.extend(crate::action_exports::export_files(project));
    v.extend(crate::online_actions::edge_files(project));
    v.extend(crate::schema::extra_files(project));
    v.extend(crate::localization::export_files(project));
    v.extend(crate::project_settings::extra_export_files(project));
    v.extend(crate::file_editor::export_files(project));
    if crate::platform_settings::enabled(project).contains(&"web") { v.push(CodeFile { path: crate::platform_scaffold::WEB_INDEX.into(), text: crate::platform_scaffold::web_index(project) }); }
    for file in &mut v {if file.path == "lib/flutter_flow/flutter_flow_util.dart" {file.text.insert_str(0,"export '/app_events/app_events.dart';\nexport 'internationalization.dart';\nexport '/environment_values.dart';\nexport 'variable_sources.dart';\nexport 'inspector_runtime.dart';\nexport 'lat_lng.dart';\n");}}
    v.push(CodeFile { path: "lib/flutter_flow/lat_lng.dart".into(), text: crate::widgets::dart_helpers::LAT_LNG_FILE.into() });
    // The packages the image and icon code uses.
    v.iter_mut().for_each(crate::widgets::support::package_imports);
    v.push(pubspec(project));
    // The official rules, as `flutter create` writes them (PLAN_CODE_PROPRE.md, phase 1); flutter_lints is in the
    // dev_dependencies. The original wrote `unused_import: ignore` instead (0x3d57ce0): the unused imports are now
    // reported, the list of what phase 4 cleans.
    v.push(CodeFile { path: "analysis_options.yaml".into(), text: "include: package:flutter_lints/flutter.yaml\n".into() });
    v
}
