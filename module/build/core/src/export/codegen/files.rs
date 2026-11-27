//! Every file of the exported project (`all_files`), and the files made of the project's settings: app events,
//! app constants, custom actions' index, action blocks.

use super::*;

/// Every file of the exported project, in the order the code viewer lists them.
/// lib/app_events/app_events.dart: one class per app event and the event service, with
/// the names the original generates (generateAppEventsTemplate 0xf9dfbc, _generateAppEventClass
/// 0xf9e1ec, generateAppEventsHandlerTemplate 0xf9d01c). The service itself is the rebuild's own
/// code: the original imports it from its ff_commons package.
pub(super) fn app_events_file(project: &Project) -> CodeFile {
    let names = &Names::STANDARD;
    let mut t = String::from("// ignore_for_file: constant_identifier_names\nimport 'dart:async';\nimport 'package:flutter/material.dart';\nimport '/actions/action_blocks.dart' as action_blocks;\n");
    // Struct types the events carry ("import '/backend/schema/structs/index.dart';" in the
    // original); also exported so pages that trigger the events can build their data.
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
        // _generateAppEventClass 0xf9e1ec: optional description, typed data field
        // (nullable "T?" or "required this.data"), then the fixed super parameters.
        if !event.description.is_empty() { t.push_str(&format!("\n/// {}", event.description.replace(['\n', '\r'], " "))); }
        let (field, param) = if event.data_type.is_empty() { (String::new(), String::new()) } else {
            let ty = format!("{}Struct", pascal(&event.data_type));
            if event.nullable { (format!("  /// Structured data associated with {class}\n  final {ty}? data;\n"), "this.data, ".to_string()) }
            else { (format!("  /// Structured data associated with {class}\n  final {ty} data;\n"), "required this.data, ".to_string()) }
        };
        t.push_str(&format!("\nclass {class} extends {event} {{\n{field}  const {class}({{{param}super.debugId, super.waitForCompletion = true, required super.timestamp}}) : super(scope: {event_scope}.{scope});\n}}\n", event = names.app_event, event_scope = names.app_event_scope));
        // _generateSingleEventHandler 0xf9d654: case, optional description comment, the
        // block call with `data: event.data` when the event has data, then return.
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

/// An action block's parameters as the named arguments of its function (`Type? name, `).
pub(super) fn block_params(block: &ActionBlock) -> String {
    block.params.iter().map(|v| {
        let ty = if v.is_list { format!("List<{}>", v.ty.dart()) } else { v.ty.dart().to_string() };
        format!("{ty}? {}, ", crate::action::ident(&v.name))
    }).collect()
}

pub fn all_files(project: &Project) -> Vec<CodeFile> {
    // The FullApp libraries it depends on (Project Dependencies): their pages, components, custom code, packages.
    let merged = crate::setting::project_setup::dependency::model::with_libraries(project);
    let project = &*merged;
    let mut v = unfinished_files(project);
    standard::finish(project, &mut v);
    v
}

/// Every file as the generator writes it, before the passes over the whole export (`standard::finish`).
pub(super) fn unfinished_files(project: &Project) -> Vec<CodeFile> {
    let names = &Names::STANDARD;
    let mut v = vec![main_file(project), app_state_file(project), theme_file(project), util_file(project), widgets_file(project)];
    // The files of lib/core/ the widgets need.
    v.extend(crate::widget::support::files(project));
    // page_file and component_file, reusing the files whose inputs didn't change (crate::export::gen_cache).
    let (pages, components) = crate::export::gen_cache::tree_files(project);
    v.extend(pages);
    v.extend(components);
    for d in &project.data_types {
        v.push(struct_file(names, d));
    }
    // FlutterFlow's app constants (FFAppConstants.<name>), read by the project's custom code.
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
    // A type two action files declare (Footique's CustomToast in two toasts) is hidden from both exports: exported
    // twice it was an `ambiguous_export` (each action still reads its own).
    static TYPE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"(?m)^(?:(?:abstract|final|base|sealed|interface)\s+)*(?:class|enum|mixin|typedef)\s+([A-Za-z_]\w*)").unwrap());
    let declared: Vec<std::collections::BTreeSet<String>> = action_files.iter().map(|f| TYPE.captures_iter(&f.source).map(|c| c[1].to_string()).collect()).collect();
    for (i, file) in action_files.iter().enumerate() {
        let twice: Vec<&String> = declared[i].iter().filter(|n| declared.iter().enumerate().any(|(j, d)| j != i && d.contains(*n))).collect();
        let hide = if twice.is_empty() { String::new() } else { format!(" hide {}", twice.iter().map(|n| n.as_str()).collect::<Vec<_>>().join(", ")) };
        a.push_str(&format!("export '{}.dart'{hide};\n", snake(&file.name)));
    }
    for n in &acts {
        if project.custom_code.iter().any(|f| f.category == "Actions" && camel(&f.name) == *n) { continue; }
        a.push_str(&format!("\nFuture<dynamic> {n}(BuildContext context) async {{\n  // TODO: write this custom action\n  return null;\n}}\n"));
    }
    v.push(CodeFile { path: "lib/custom_code/actions/index.dart".into(), text: a });
    let mut b = String::from("import 'package:flutter/material.dart';\n");
    // A defined block's actions are written as a page's: they use what pages import (and call other blocks).
    if project.action_blocks.iter().any(|b| !b.actions.is_empty()) {
        b.push_str(&names.support_imports());
        b.push_str("import '/app_state.dart';\nimport '/custom_code/actions/index.dart' as actions;\nimport '/custom_code/functions/index.dart' as functions;\nimport '/actions/action_blocks.dart' as action_blocks;\n");
        b.push_str(&crate::action::export::page_imports(project));
        // The pages they open and the components they show (a bottom sheet, a dialog): every one, the unused ones
        // left out with the other unused imports (`standard::prune_imports`).
        for c in &project.components { b.push_str(&crate::widget::component_ref::import(names, c)); }
        for page in &project.pages { b.push_str(&format!("import '/{}';\n", names.page_path(&page.name))); }
    }
    b.push_str("\n// Action blocks: reusable groups of actions.\n");
    // Defined blocks: their parameters as named arguments and their actions as the body. A page's or component's own
    // block is a method of its State (`page::block_methods`).
    for block in project.action_blocks.iter().filter(|b| b.page.is_none()) {
        let name = crate::action::ident(&block.name);
        let params = block_params(block);
        let mut g = Gen { in_action_block: true, ..Gen::new(project) };
        g.actions(1, &block.actions);
        // An app's block has no State to rebuild (the caller's is, after it): its `safeSetState` lines go.
        g.out = g.out.split_inclusive('\n').filter(|l| !matches!(l.trim(), "safeSetState(() {});" | "setState(() {});")).collect();
        if !block.description.trim().is_empty() { b.push_str(&format!("\n/// {}", block.description.trim().replace("\r\n", "\n").replace('\r', "\n").replace('\n', "\n/// "))); }
        // And the data an event or a stream passes (`data:`, read as `data` by its actions: online_actions' onChunk),
        // unless a parameter has that name; never `{}` alone (« Expected an identifier », StoryBot's and GemLuxe's).
        let data = if block.params.iter().any(|v| crate::action::ident(&v.name) == "data") { "" } else { "dynamic data" };
        let params = format!("{params}{data}");
        let params = params.trim_end().trim_end_matches(',');
        let params = if params.is_empty() { String::new() } else { format!(", {{{params}}}") };
        b.push_str(&format!("\nFuture {name}(BuildContext context{params}) async {{\n{}}}\n", g.out));
    }
    for n in blocks.iter().filter(|n| !project.action_blocks.iter().any(|b| crate::action::ident(&b.name) == **n)) {
        // Event handlers pass the event's data (addLocalAppEventHandlerCode 0x1134ec0,
        // _generateSingleEventHandler 0xf9d654: `data: event.data`).
        b.push_str(&format!("\nFuture {n}(BuildContext context, {{dynamic data}}) async {{\n  // TODO: the actions of this block\n}}\n"));
    }
    v.push(CodeFile { path: "lib/actions/action_blocks.dart".into(), text: b });
    v.push(app_events_file(project));
    v.push(crate::editor::data::variable_sources::export_file(project));
    v.extend(crate::editor::property::inspector_export::files(project));
    // INTEGRATIONS: SQLite's manager and queries, … (crate::setting::integration).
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
        // The engine's configuration (Import Emoji Library, Bundle CanvasKit), as FlutterFlow's web/flutter_bootstrap.js.
        v.push(CodeFile { path: crate::setting::platform_settings::WEB_BOOTSTRAP.into(), text: crate::setting::platform_settings::web_bootstrap(project) });
    }
    // The CORS proxy network images load through on the web (Platforms › Advanced Web Settings).
    let web_image_proxy = crate::setting::platform_settings::web_image_proxy_file(project);
    if let Some(text) = &web_image_proxy { v.push(CodeFile { path: format!("lib/{}", names.support("web_image_proxy.dart")), text: text.clone() }); }
    v.extend(crate::setting::app_setting::web_deployment::export_files(project));
    let util = format!("lib/{}", names.support(names.util_file));
    // Also what FlutterFlow's util file gives the custom code written against it (`Uint8List`, `jsonDecode`, `min`).
    for file in &mut v {if file.path == util {file.text.insert_str(0,"export '/app_events/app_events.dart';\nexport 'internationalization.dart';\nexport '/environment_values.dart';\nexport 'variable_sources.dart';\nexport 'inspector_runtime.dart';\nexport 'lat_lng.dart';\nexport 'dart:typed_data' show Uint8List;\nexport 'dart:convert' show jsonEncode, jsonDecode;\nexport 'dart:math' show min, max;\n");}}
    if web_image_proxy.is_some() { for file in &mut v { if file.path == util { file.text.insert_str(0, "export 'web_image_proxy.dart';\n"); } } }
    // The custom code's own files, imported where the generated code names their classes (crate::editor::data::sources).
    crate::editor::data::sources::import_code_files(project, &mut v);
    // The local backend's simulated services (purchases, notifications) for the pages' actions (crate::run::local_backend).
    if crate::run::local_backend::any(project) { for file in &mut v { if file.path == util { file.text.insert_str(0, "export '/backend/local_backend.dart' show LocalBackend;\n"); } } }
    // Settings › Google Analytics: logFirebaseEvent for the pages' and components' code.
    // Not when the actions' support library already exports it: a second export makes its imports unnecessary.
    const ANALYTICS_EXPORT: &str = "export '/backend/firebase_analytics/analytics.dart';";
    let analytics_exported = v.iter().any(|file| file.path != util && file.text.lines().any(|l| l.trim() == ANALYTICS_EXPORT));
    if crate::setting::integration::analytics::exported(project) && !analytics_exported { for file in &mut v { if file.path == util { file.text.insert_str(0, &format!("{ANALYTICS_EXPORT}\n")); } } }
    v.push(CodeFile { path: format!("lib/{}", names.support("lat_lng.dart")), text: names.apply(crate::widget::dart_helpers::LAT_LNG_FILE) });
    // The packages the image and icon code uses.
    v.iter_mut().for_each(crate::widget::support::package_imports);
    crate::setting::project_setup::firebase::export::finish(project, &mut v);
    v.push(pubspec(project));
    crate::setting::app_setting::library::export(project, &mut v);
    // The official rules, as `flutter create` writes them (PLAN_CODE_PROPRE.md, phase 1); flutter_lints is in the
    // dev_dependencies. The original wrote `unused_import: ignore` instead (0x3d57ce0): the unused imports are now
    // reported, the list of what phase 4 cleans.
    v.push(CodeFile { path: "analysis_options.yaml".into(), text: "include: package:flutter_lints/flutter.yaml\n".into() });
    v
}
