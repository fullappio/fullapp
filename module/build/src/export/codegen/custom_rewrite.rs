//! The custom code in the standard names (PLAN_CODE_PROPRE.md phase 5).
//!
//! A project's custom code (actions, functions, widgets) says the names and shapes of the standard style, as the export
//! writes them: `AppState.instance`, `context.appColors.primary`, `context.appTextStyles.bodyMedium`,
//! `AppLocalizations.of(context)!.name`, `ElevatedButton`, `latLngOf`, `import '/core/util.dart'`. The code written
//! with FlutterFlow's names (every project made before, a project imported from FlutterFlow) is rewritten once, when
//! the project is opened (the format step 5 → 6, `model::project_from_value`) or imported (crate::import::flutterflow):
//! `to_standard`, `upgrade_project`. What it changed is kept in the project (`Project::code_rewrites`, with the code as
//! it was) until the editor has shown it once and offered Undo.
//!
//! - It reads the Dart word by word (`standard::parts`): a string's text and a comment never change.
//! - A call it can't say with certainty (a theme member that isn't a colour or a style, a text the project doesn't
//!   have, an `FFButtonWidget` whose spinner can show…) is left as it is: `leftovers` names it, with its line and
//!   what to write instead, in the diagnostics (the editor, get_diagnostics).
//! - A name the project's custom code declares itself (a custom function named `formatDate`) is never renamed.
//!
//! The export runs `standard::custom_code` over it, which leaves the standard names as they are and says the rest (the
//! import comment, a name left over).

pub use fullapp_build_core::export::codegen::custom_rewrite::*;
pub use fullapp_build_core::export::codegen::custom_rewrite::{button, literal};
use super::standard::{parts, Part};
use super::*;
use serde::{Deserialize, Serialize};

pub use crate::core::model::sources::Rewritten;
use std::collections::{BTreeMap, HashMap, HashSet};

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> Project {
        let mut p = Project::blank("Rewrite");
        p.pages[0].name = "HomePage".into();
        p
    }

    #[test]
    fn the_state_the_theme_and_the_imports_say_the_standard_names() {
        let p = project();
        let src = "// Automatic FlutterFlow imports\nimport '/flutter_flow/flutter_flow_theme.dart';\nimport '/flutter_flow/flutter_flow_util.dart';\nimport '/flutter_flow/ff_builtin_enums.dart';\nimport '/pages/home_page/home_page_widget.dart';\nimport 'package:flutter/material.dart';\n\n// FFAppState() keeps the count\nFuture f(BuildContext context) async {\n  FFAppState().count = FFAppState().count + 1;\n  print('FFAppState() ${FFAppState().count}');\n  context.watch<FFAppState>();\n  final c = FlutterFlowTheme.of(context).primary;\n  final s = FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText);\n  final theme = FlutterFlowTheme.of(context);\n  final f = FlutterFlowTheme.of(context).bodyMediumFamily;\n  final x = FlutterFlowTheme.of(context).primaryFont;\n  final l = FFLocalizations.of(context).languageCode;\n  final p = ffLatLngOf(null);\n  final page = HomePageWidget();\n  final k = FFAppConstants.apiUrl;\n}\n";
        let (out, changes) = to_standard(&p, src);
        assert_eq!(out, "// Automatic FullApp imports\nimport '/core/app_theme.dart';\nimport '/core/util.dart';\nimport '/core/list_scroll_direction.dart';\nimport '/pages/home_page/home_page.dart';\nimport 'package:flutter/material.dart';\n\n// FFAppState() keeps the count\nFuture f(BuildContext context) async {\n  AppState.instance.count = AppState.instance.count + 1;\n  print('FFAppState() ${AppState.instance.count}');\n  context.watch<AppState>();\n  final c = context.appColors.primary;\n  final s = context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText);\n  final theme = AppThemeNames.of(context);\n  final f = AppThemeNames.of(context).bodyMediumFamily;\n  final x = FlutterFlowTheme.of(context).primaryFont;\n  final l = AppLocalizations.of(context)!.localeName;\n  final p = latLngOf(null);\n  final page = HomePage();\n  final k = AppConstants.apiUrl;\n}\n");
        assert!(changes.contains(&"`FFAppState()` → `AppState.instance` (3)".to_string()), "{changes:?}");
        assert!(changes.contains(&"`'/flutter_flow/flutter_flow_util.dart'` → `'/core/util.dart'`".to_string()), "{changes:?}");
        // What was left is said, with its line.
        let left = leftovers(&p, &out);
        assert_eq!(left.len(), 1, "{left:?}");
        assert_eq!(left[0].0, 17);
        assert!(left[0].1.starts_with("`FlutterFlowTheme` is FlutterFlow's name: write `context.appColors.<colour>`"), "{left:?}");
        assert!(leftovers(&p, src).len() > 5);
    }

    #[test]
    fn a_name_the_custom_code_declares_is_kept() {
        let mut p = project();
        p.custom_code.push(crate::editor::data::sources::SourceFile { name: "formatDate".into(), category: "Functions".into(), source: "String formatDate(DateTime d) {\n  return '';\n}\n".into(), ..Default::default() });
        let src = "final a = formatDate(DateTime.now());\nfinal b = ffFormatDate(DateTime.now(), 'yMd');\n";
        let (out, _) = to_standard(&p, src);
        assert_eq!(out, "final a = formatDate(DateTime.now());\nfinal b = ffFormatDate(DateTime.now(), 'yMd');\n");
    }

    #[test]
    fn a_text_is_said_by_its_name() {
        let mut p = project();
        let text = Node::new(Kind::Text).with(|p| *p.text_mut() = "Select Location".into());
        p.pages[0].root = Node::new(Kind::Column).kids(vec![text]);
        let key = crate::localization::sources(&p).into_iter().find(|s| s.text == "Select Location").unwrap().key;
        let src = format!("final t = FFLocalizations.of(context).getText(\n  '{key}' /* Select Location */,\n);\nfinal u = FFLocalizations.of(context).getText('missing');\nFFLocalizations.localeNotifier.value = null;\n");
        let (out, _) = to_standard(&p, &src);
        assert_eq!(out, "final t = AppLocalizations.of(context)!.selectLocation;\nfinal u = FFLocalizations.of(context).getText('missing');\nAppLanguage.localeNotifier.value = null;\n");
        assert_eq!(leftovers(&p, &out).iter().map(|(l, _)| *l).collect::<Vec<_>>(), vec![2]);
    }

    #[test]
    fn a_button_is_flutters_elevated_button() {
        let p = project();
        let src = "Widget b(BuildContext context) {\n  return FFButtonWidget(\n    onPressed: () {\n      print('FFButtonWidget');\n    },\n    text: 'Send',\n    icon: Icon(Icons.send, size: 15.0),\n    options: FFButtonOptions(\n      width: 120.0,\n      height: 40.0,\n      padding: EdgeInsets.all(8.0),\n      iconColor: Colors.white,\n      color: FlutterFlowTheme.of(context).primary,\n      textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Colors.white, fontSize: 14.0),\n      elevation: 3.0,\n      borderRadius: BorderRadius.circular(8.0),\n      hoverColor: Colors.red,\n    ),\n  );\n}\n";
        let (out, changes) = to_standard(&p, src);
        assert_eq!(out, "Widget b(BuildContext context) {\n  return SizedBox(\n    width: 120.0,\n    height: 40.0,\n    child: ElevatedButton.icon(\n      onPressed: () {\n      print('FFButtonWidget');\n    },\n      style: ElevatedButton.styleFrom(backgroundColor: context.appColors.primary, foregroundColor: Colors.white, elevation: 3.0, padding: EdgeInsets.all(8.0), shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0))).copyWith(overlayColor: WidgetStatePropertyAll(Colors.red)),\n      icon: Icon(Icons.send, size: 15.0, color: Colors.white),\n      label: Text('Send', style: context.appTextStyles.titleSmall.override(color: Colors.white, fontSize: 14.0)),\n    ),\n  );\n}\n");
        assert!(changes.contains(&"`FFButtonWidget(…)` → `ElevatedButton.icon(…)`".to_string()), "{changes:?}");
        assert!(leftovers(&p, &out).is_empty());
        // A button whose spinner can show stays, and is said.
        let waits = "final b = FFButtonWidget(onPressed: () async { await save(); }, text: 'Save', options: FFButtonOptions(height: 40.0));\n";
        let (out, _) = to_standard(&p, waits);
        assert_eq!(out, waits);
        let left = leftovers(&p, &out);
        assert_eq!(left.len(), 2, "{left:?}");
        assert!(left[0].1.starts_with("`FFButtonWidget` is FlutterFlow's name: write `ElevatedButton("), "{left:?}");
        // Without its spinner, it is.
        let off = "final b = FFButtonWidget(onPressed: () async { await save(); }, text: 'Save', showLoadingIndicator: false, options: FFButtonOptions(textStyle: style));\n";
        assert_eq!(to_standard(&p, off).0, "final b = ElevatedButton(\n  onPressed: () async { await save(); },\n  style: ElevatedButton.styleFrom(foregroundColor: style.color, shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0))),\n  child: Text('Save', style: style),\n);\n");
    }

    /// The test projects' custom code (VocoStar's 34 files, medica's DemoField…), as an older project file is opened:
    /// said with the standard names, nothing left over.
    #[test]
    fn the_test_projects_say_the_standard_names() {
        let mut checked = 0;
        for f in std::fs::read_dir(crate::repo::root().join("golden/project")).unwrap() {
            let path = f.unwrap().path();
            if path.extension().is_none_or(|e| e != "json") { continue; }
            let text = std::fs::read_to_string(&path).unwrap();
            let project = crate::core::model::project_from_json(&text).unwrap();
            checked += project.custom_code.iter().filter(|f| is_dart(f)).count();
            assert_eq!(project_leftovers(&project), vec![], "{}", path.display());
        }
        assert!(checked > 40, "{checked}");
    }

    /// VocoStar, saved in format 5: opened, its custom code says the standard names; what changed stays in the file until
    /// the editor has shown it, which then saves it without; read again, nothing changes.
    #[test]
    fn an_older_project_opens_with_the_standard_names_once() {
        let text = std::fs::read_to_string(crate::repo::root().join("golden/project/vocostar.json")).unwrap();
        let mut opened = crate::core::model::project_from_json(&text).unwrap();
        assert!(opened.code_rewrites.len() >= 30, "{}", opened.code_rewrites.len());
        // The measure of PLAN_CODE_PROPRE.md (`cargo test an_older_project_opens -- --nocapture`).
        let count = |c: &String| c.rsplit_once(" (").and_then(|(_, n)| n.trim_end_matches(')').parse::<usize>().ok()).unwrap_or(1);
        let mut by_kind: BTreeMap<String, usize> = BTreeMap::new();
        for c in opened.code_rewrites.iter().flat_map(|r| &r.changes) {
            let from = c.split(" → ").next().unwrap_or("").trim_matches('`');
            let kind = if from.starts_with('\'') { "imports".to_string() } else if from.starts_with("FlutterFlowTheme") { "FlutterFlowTheme.of(…)".into() } else { from.to_string() };
            *by_kind.entry(kind).or_default() += count(c);
        }
        eprintln!("VocoStar: {} of {} custom code files rewritten, {} changes: {by_kind:?}", opened.code_rewrites.len(), opened.custom_code.len(), by_kind.values().sum::<usize>());
        let get_me = opened.custom_code.iter().find(|f| f.name == "userGetMe").unwrap();
        assert!(get_me.source.contains("AppState.instance") && get_me.source.contains("AppConstants.") && !get_me.source.contains("FFAppState") && !get_me.source.contains("FFAppConstants"));
        assert!(get_me.source.contains("import '/core/util.dart';") && !get_me.source.contains("/flutter_flow/"));
        let chat = opened.custom_code.iter().find(|f| f.name == "SupportChatWidget").unwrap();
        assert!(chat.source.contains("final theme = AppThemeNames.of(context);"));
        let rewrite = opened.code_rewrites.iter().find(|r| r.name == "userGetMe").unwrap();
        assert!(rewrite.before.contains("FFAppState()") && rewrite.changes.iter().any(|c| c.starts_with("`FFAppState()` → `AppState.instance`")), "{:?}", rewrite.changes);
        let again = crate::core::model::project_from_json(&crate::core::model::project_to_json(&opened)).unwrap();
        assert_eq!(again, opened);
        opened.code_rewrites.clear();
        let reread = crate::core::model::project_from_json(&crate::core::model::project_to_json(&opened)).unwrap();
        assert!(reread.code_rewrites.is_empty());
        assert_eq!(reread, opened);
    }

    /// Opening it in the editor says so once, and Undo puts the old code back (whose names the diagnostics then list).
    #[test]
    fn the_editor_says_it_once_and_undo_puts_the_old_code_back() {
        let project = crate::core::model::project_from_json(&std::fs::read_to_string(crate::repo::root().join("golden/project/medica.json")).unwrap()).unwrap();
        assert_eq!(project.code_rewrites.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), vec!["DemoField"]);
        let ctx = egui::Context::default();
        let mut app = crate::studio::FlowApp::for_test(&ctx, project);
        app.no_save = true;
        assert!(app.project.code_rewrites.is_empty());
        assert_eq!(app.dialogs.code_rewrites.len(), 1);
        assert!(app.project.custom_code.iter().find(|f| f.name == "DemoField").unwrap().source.contains("AppState.instance"));
        // A window is laid out in its first frame and drawn from the second.
        let _ = ctx.run(egui::RawInput::default(), |ctx| crate::studio::dialogs::code_rewrites(&mut app, ctx));
        let shown = ctx.run(egui::RawInput::default(), |ctx| crate::studio::dialogs::code_rewrites(&mut app, ctx));
        let mut texts = vec![];
        fn walk(s: &egui::Shape, out: &mut Vec<String>) {
            match s { egui::Shape::Text(t) => out.push(t.galley.text().to_string()), egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)), _ => {} }
        }
        shown.shapes.iter().for_each(|s| walk(&s.shape, &mut texts));
        assert!(texts.iter().any(|t| t == "Custom code updated to the standard names"), "{texts:?}");
        assert!(texts.iter().any(|t| t.contains("`FFAppState()` → `AppState.instance`")), "{texts:?}");
        app.do_undo();
        app.dialogs.code_rewrites.clear();
        let demo = app.project.custom_code.iter().find(|f| f.name == "DemoField").unwrap();
        assert!(demo.source.contains("FFAppState()"));
        let d = crate::core::diagnostics::of_project(&app.project);
        assert!(d.iter().any(|d| d.severity == crate::core::diagnostics::Severity::Warning && d.file.as_ref().is_some_and(|(p, _)| p == "lib/custom_code/widgets/demo_field.dart") && d.message.contains("`FFAppState` is FlutterFlow's name: write `AppState.instance`")), "{d:?}");
    }

    /// A project saved in the current format that still holds FlutterFlow's names (written by an older build, pasted)
    /// is rewritten when opened too, its automatic imports' comment included; a new action's template says FullApp.
    #[test]
    fn a_project_in_the_current_format_is_rewritten_when_opened() {
        let mut p = project();
        p.custom_code.push(crate::editor::data::sources::SourceFile { name: "bump".into(), category: "Actions".into(), source: "// Automatic FlutterFlow imports\nimport '/flutter_flow/flutter_flow_util.dart';\nimport '/flutter_flow/custom_functions.dart';\n\nFuture bump() async {\n  FFAppState().count = 1;\n}\n".into(), ..Default::default() });
        let text = crate::core::model::project_to_json(&p);
        assert!(text.contains(&format!("\"format_version\": {}", crate::core::model::PROJECT_FORMAT)));
        let opened = crate::core::model::project_from_json(&text).unwrap();
        let bump = opened.custom_code.iter().find(|f| f.name == "bump").unwrap();
        assert_eq!(bump.source, "// Automatic FullApp imports\nimport '/core/util.dart';\nimport '/core/custom_functions.dart';\n\nFuture bump() async {\n  AppState.instance.count = 1;\n}\n");
        assert_eq!(opened.code_rewrites.len(), 1);
        assert!(project_leftovers(&opened).is_empty(), "{:?}", project_leftovers(&opened));
        // The agent's custom code too.
        let agent = crate::ai::builder::load_agent_project(&text, &p).unwrap();
        assert_eq!(agent.custom_code.iter().find(|f| f.name == "bump").unwrap().source, bump.source);
        for category in ["Actions", "Widgets"] {
            let new = crate::editor::code::custom::new_original(&opened, category).source;
            assert!(new.starts_with("// Automatic FullApp imports\n") && !new.contains("flutter_flow") && !new.contains("FlutterFlow"), "{new}");
            assert!(to_standard(&opened, &new).1.is_empty(), "{new}");
        }
    }

    /// lib/main.dart's `main()` unlocked in the File Explorer is the person's Dart too.
    #[test]
    fn the_unlocked_main_says_the_standard_names_too() {
        let mut p = project();
        let main = "void main() async {\n  WidgetsFlutterBinding.ensureInitialized();\n  await FFLocalizations.initialize();\n  await ffVariableServices.initialize();\n  final appState = FFAppState();\n  await appState.initializePersistedState();\n  runApp(ChangeNotifierProvider(create: (context) => appState, child: MyApp()));\n}\n";
        let mut config = crate::editor::code::file_editor::configuration(&p);
        config.files.insert(crate::editor::code::file_editor::MAIN.into(), crate::editor::code::file_editor::FileSettings { unlocked: true, source: Some(main.into()), ..Default::default() });
        crate::editor::code::file_editor::store(&mut p, &config);
        let rewritten = upgrade_project(&mut p);
        assert_eq!(rewritten.iter().map(|r| r.category.as_str()).collect::<Vec<_>>(), vec![MAIN_FILE]);
        let now = main_source(&p).unwrap();
        assert!(now.contains("  await AppLanguage.initialize();\n  await variableServices.initialize();\n  final appState = AppState.instance;\n"), "{now}");
        assert!(project_leftovers(&p).is_empty());
        // The export says the standard names.
        let exported = crate::export::codegen::main_file(&p).text;
        assert!(exported.contains("final appState = AppState.instance;") && !exported.contains("FFAppState"), "{exported}");
        let mut back = p.clone();
        put_back(&mut back, &rewritten[0]);
        assert_eq!(main_source(&back).as_deref(), Some(main));
        assert!(project_leftovers(&back).iter().any(|(_, path, _, m)| path == "lib/main.dart" && m.starts_with("main(), its line 5: `FFAppState`")), "{:?}", project_leftovers(&back));
    }

    #[test]
    fn top_level_names_are_found() {
        let src = "import 'a.dart';\n\nclass Foo extends Bar {\n  final int x = 1;\n}\n\nFuture<String> doIt(int a) async {\n  return '';\n}\nfinal counter = 0;\nenum Mode { a, b }\n// final notMe = 1;\n";
        assert_eq!(top_level_names(src), vec!["Foo", "doIt", "counter", "Mode"]);
    }
}
