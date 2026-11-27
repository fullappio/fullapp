use super::*;
use std::path::PathBuf;

fn agent_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("fullapp-check-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn a_misspelt_prop_fails_the_check_and_names_the_right_one() {
    let dir = agent_dir("typo");
    let p = crate::core::model::Project::blank("Typo");
    write_project_file(&dir, &p).unwrap();
    let file = dir.join(PROJECT_FILE);
    let mut v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    v["pages"][0]["root"]["children"] = serde_json::json!([{ "kind": "Text", "props": { "text": "Hi", "fontsize": 28 } }]);
    std::fs::write(&file, v.to_string()).unwrap();
    let (ok, report) = check_report(&file);
    assert!(!ok, "{report}");
    assert!(report.contains("HomePage › Text #") && report.contains("\"fontsize\" doesn't exist and was ignored; did you mean \"font_size\"?"), "{report}");
}

/// The agent's fullapp/project.json is saved in format 2 (compact widgets) and loads back as the same project,
/// for every test project.
#[test]
fn the_agent_project_file_loads_back_the_same() {
    let dir = agent_dir("format2");
    let mut projects = vec![crate::export::codegen::kitchen_sink()];
    for name in ["tasks", "travel_app"] {
        projects.push(crate::core::model::project_from_json(&std::fs::read_to_string(crate::repo::root().join(format!("golden/project/{name}.json"))).unwrap()).unwrap());
    }
    for p in projects {
        // The project as format 5 keeps it: the kitchen sink is built in memory, with fields of other kinds.
        let p = crate::widget::own_only_project(&p);
        write_project_file(&dir, &p).unwrap();
        let text = std::fs::read_to_string(dir.join(PROJECT_FILE)).unwrap();
        assert!(text.contains(&format!("\"format_version\": {}", crate::core::model::PROJECT_FORMAT)) && text == crate::core::model::project_to_json(&p), "{}", p.name);
        assert!(load_agent_project(&text, &p).unwrap() == p, "{} changed", p.name);
        assert!(crate::core::model::project_from_json(&text).unwrap() == p, "{} changed", p.name);
        // The check reads it too: nothing new, no field dropped.
        let (ok, report) = check_report(&dir.join(PROJECT_FILE));
        assert!(ok && report.starts_with("OK:"), "{report}");
    }
}

/// A turn on a project that can't be exported (here: a data source that no longer exists, as in 5 of the 7
/// test projects) still prepares the agent's folder: before, the turn stopped at "Couldn't export", so the agent
/// could never be asked to fix those errors.
#[test]
fn a_project_that_cannot_be_exported_still_gets_its_turn() {
    let dir = agent_dir("no-export");
    let p = crate::core::model::project_from_json(&std::fs::read_to_string(crate::repo::root().join("golden/project/ai_small.json")).unwrap()).unwrap();
    let prepared = prepare_turn(&dir, &p, None).unwrap();
    // The turn's message says that lib/ is missing or stale, and why (T7 bench: the agent searched lib/).
    let note = export_note(&prepared.export).expect("a note");
    let prompt = turn_prompt(&p, "Fix the errors", "edit", Some(&note)).unwrap();
    assert!(note.starts_with("Note: FullApp couldn't export the code at the start of this turn (") && note.contains("lib/ and pubspec.yaml are missing or out of date"), "{note}");
    assert!(prompt.contains(&note) && prompt.ends_with("User request\n\nFix the errors"), "{prompt}");
    assert!(!turn_prompt(&p, "x", "edit", None).unwrap().contains("Note: FullApp"));
    let e = prepared.export.err().expect("ai_small doesn't export");
    assert!(e.contains("Collection not set in backend query for Column"), "{e}");
    let text = std::fs::read_to_string(dir.join(PROJECT_FILE)).unwrap();
    assert!(load_agent_project(&text, &p).unwrap() == p);
    let known = std::fs::read_to_string(dir.join(PROJECT_FILE).with_file_name(KNOWN_ISSUES_FILE)).unwrap();
    assert!(known.contains("Collection not set in backend query for Column"), "{known}");
    assert!(dir.join(crate::ai::dsl::workspace::DIR).join("pages").read_dir().unwrap().count() == p.pages.len());
    for f in ["AGENTS.md", "CLAUDE.md", ".claude/settings.json"] {
        assert!(prepared.written.iter().any(|w| w == f) && dir.join(f).exists(), "{f}");
    }
    // The errors are the person's: the check passes, listing them apart.
    let (ok, report) = check_report(&dir.join(PROJECT_FILE));
    assert!(ok && report.contains("Already there before this change"), "{report}");
    // A project that exports gets its code too.
    let dir = agent_dir("export");
    // (online_actions: tasks no longer exports, its customAction1 isn't Dart; nor tiny, whose Conditional has an
    // unset check and whose Navigate To goes nowhere, which FlutterFlow can't generate.)
    let mut tasks = crate::core::model::project_from_json(&std::fs::read_to_string(crate::repo::root().join("golden/project/online_actions.json")).unwrap()).unwrap();
    crate::core::project_setting::sqlite::DATABASE.set(&mut tasks, crate::repo::root().join("golden/sqlite/online_actions.db").display().to_string());
    let export = prepare_turn(&dir, &tasks, None).unwrap().export;
    assert!(export_note(&export).is_none());
    let export = export.unwrap();
    assert!(export.first && export.files > 0 && dir.join("pubspec.yaml").exists() && dir.join("lib/main.dart").exists());
    assert!(!prepare_turn(&dir, &tasks, None).unwrap().export.unwrap().first);
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(agent_dir("no-export"));
}

#[test]
fn problems_from_before_the_agent_do_not_fail_the_check() {
    let dir = agent_dir("known");
    let mut p = crate::core::model::Project::blank("Known");
    // An error the person already had: Navigate To without a page.
    p.pages[0].on_load = vec![crate::core::model::Action::NavigateTo { page: 999 }];
    write_project_file(&dir, &p).unwrap();
    let file = dir.join(PROJECT_FILE);
    let (ok, report) = check_report(&file);
    assert!(ok, "{report}");
    assert!(report.starts_with("OK:") && report.contains("Already there before this change") && report.contains("Navigate action for HomePage set to page that doesn't exist."), "{report}");
    // The same error made by the agent on another page is new: it fails.
    p.pages.push(crate::core::model::Page::new("Second"));
    p.pages[1].on_load = vec![crate::core::model::Action::NavigateTo { page: 999 }];
    std::fs::write(&file, crate::core::model::project_to_json(&p)).unwrap();
    let (ok, report) = check_report(&file);
    assert!(!ok, "{report}");
    assert!(report.contains("- Second: Navigate action for Second set to page that doesn't exist."), "{report}");
}

/// The agent's project.json: an old binding under a key its widget doesn't have is a warning from before (the
/// check passes); one the agent adds is an error of the check.
#[test]
fn a_binding_the_widget_lacks_fails_the_check_only_when_added() {
    use crate::core::bindings::{Binding, Source};
    let dir = agent_dir("binding-keys");
    let mut p = crate::core::model::Project::blank("Keys");
    p.app_state.push(crate::core::model::Variable::new("userName", crate::core::model::VarType::String, "Ann"));
    let mut tile = crate::core::model::Node::new(crate::core::model::Kind::ListTile);
    tile.props.bindings.insert("title".into(), Binding::new(Source::AppState, "userName"));
    p.pages[0].root.children.push(tile);
    write_project_file(&dir, &p).unwrap();
    let file = dir.join(PROJECT_FILE);
    let (ok, report) = check_report(&file);
    assert!(ok && report.contains("1 warning already there before this change"), "{report}");
    let mut text = crate::core::model::Node::new(crate::core::model::Kind::Text);
    text.props.bindings.insert("title".into(), Binding::new(Source::AppState, "userName"));
    let id = text.id;
    p.pages[0].root.children.push(text);
    std::fs::write(&file, crate::core::model::project_to_json(&p)).unwrap();
    let (ok, report) = check_report(&file);
    assert!(!ok && report.contains(&format!("- HomePage › Text #{id}: bindings: a Text has no binding 'title', it would do nothing;")), "{report}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A project file that isn't there was said "project.json isn't valid JSON".
#[test]
fn a_missing_project_file_is_said_missing() {
    let file = std::env::temp_dir().join(format!("fullapp-missing-{}/nope.json", std::process::id()));
    let (ok, report) = check_report(&file);
    assert!(!ok && report.starts_with("ERROR: can't read ") && report.contains("nope.json"), "{report}");
}
