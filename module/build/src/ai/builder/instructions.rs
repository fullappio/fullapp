#![allow(unused_imports)]
use super::*;
use egui::{vec2, Color32, RichText, Stroke, Ui};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use crate::run::localrun::LocalRun;


/// Instructions for the agents, written next to the code once: AGENTS.md for every agent and, for Claude Code,
/// CLAUDE.md plus a check after each edit ("Made for Claude Code; other agents get the same files and AGENTS.md,
/// without the automatic check after each edit.", 0x3dd9650).
pub fn write_agent_files(dir: &Path, names: &crate::export::codegen::Names, project_name: &str) -> Vec<String> {
    write_agent_files_for(dir, names, project_name, None)
}

/// The lines around FullApp's part of AGENTS.md / CLAUDE.md / GEMINI.md.
pub(crate) const AGENTS_START: &str = "<!-- FullApp writes this part before each message; add your own notes after its end line -->";
pub(crate) const AGENTS_END: &str = "<!-- end of FullApp's part -->";

/// `old` with FullApp's part replaced by `block`, when it has one.
pub(crate) fn replace_block(old: &str, block: &str) -> Option<String> {
    let start = old.find(AGENTS_START)?;
    let end = old[start..].find(AGENTS_END)? + start + AGENTS_END.len();
    let end = if old[end..].starts_with('\n') { end + 1 } else { end };
    Some(format!("{}{block}{}", &old[..start], &old[end..]))
}

/// `flutter`: the SDK Local Run uses (root, version), named in the instructions so the agent never looks for another.
pub fn write_agent_files_for(dir: &Path, names: &crate::export::codegen::Names, project_name: &str, flutter: Option<(&Path, &str)>) -> Vec<String> {
    let mut written = vec![];
    let sdk = match flutter {
        Some((root, v)) => format!("- Use Flutter {v}, the SDK FullApp's Local Run uses: {}/bin/flutter. It is first on PATH here, so plain\n  `flutter` and `dart` are that one. Don't look for or use another Flutter.\n", root.display()),
        None => String::new(),
    };
    let exe = std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_else(|_| "fullapp".into());
    let described = crate::widget::described_kinds();
    let deprecated = crate::ai::mcp_tools::DEPRECATED.join(", ");
    let agents = format!(
        "# {project_name}\n\nThis Flutter app is built in FullApp, a visual builder like FlutterFlow. The person works on it in\n\
the builder, so build what they ask *in the builder's project*:\n\n\
- **Pages and components are Dart files** in `fullapp/dsl/`: `pages/<page>.dart` and `components/<component>.dart`.\n\
  Write them as ordinary Flutter: `final loginPage = Page(name: 'LoginPage', route: '/login', root: Scaffold(appBar:\n\
  AppBar(title: Text('Log in')), body: Column(children: [TextField(…), FilledButton(onPressed: () =>\n\
  context.pushNamed('HomePage'), child: Text('Go'))])));`. FullApp reads the tree back into the builder;\n\
  fullapp/dsl/README.md says the few differences from Flutter (read it once). The builder's widgets also have\n\
  props of their own: get_schema <Kind> lists them for {described}.\n\
  Keep the `id` of every widget you keep; a new widget has none. A new page is a new file in pages/.\n\
- **Check, then apply** what you edited: `\"{exe}\" --check-dart fullapp/dsl` reads every file and prints each\n\
  problem with its file:line:column, widget and fix, then the project's diagnostics; it writes nothing.\n\
  `\"{exe}\" --apply-dart fullapp/dsl` does the same checks and, when nothing is wrong, puts the pages into the\n\
  builder (one file works too). Nothing is applied while a problem remains: a mistake in a file, or an error the\n\
  change leaves in the project (those listed as already there don't count). The files applied are rewritten with\n\
  the ids FullApp gave new widgets.\n\
- With the `fullapp` MCP tools it is the same: get_page_dart gives a page or component as Dart,\n\
  apply_page_dart replaces it with your edited text in one step, after the same checks as --apply-dart (or refuses\n\
  it and changes nothing, saying every problem); check_page_dart checks a text the same way and writes nothing.\n\
  On a big page, read and send only what you change: get_page_dart with outline: true lists the widgets and their\n\
  ids, with widget: <id> it gives that widget and its children, and apply_page_dart with the same widget puts it back.\n\
- **Test before you apply, never in the project**: to try a form you aren't sure of, check a scratch file\n\
  (`\"{exe}\" --check-dart scratch/try.dart` takes a file anywhere, checked against this project) or use\n\
  check_page_dart. Never add test or probe pages to the person's project.\n\
- **Actions** are callbacks of ordinary calls (`onPressed: () => context.pushNamed('Details')`, a SnackBar,\n\
  `context.read<AppState>().count++`, `http.get(…)`, `actions.myAction()`…: the list is in dsl/README.md). Only the\n\
  builder's other actions, conditions, lists built from data, animations, page params/state and component\n\
  parameters need fullapp/dsl/FORMATS.md; read just the part you need (MCP: get_formats with its topic). An\n\
  action reads a widget's value (a TextField's text, a Switch's state…) as `{{{{widget:<its name>}}}}`.\n\
- App state, data types, the theme and the settings are not Dart: use the MCP tools (get_project, update_app_state,\n\
  create_data_type) or edit `{PROJECT_FILE}` (see fullapp/README.md). The JSON tools for pages ({deprecated})\n\
  are deprecated: use the Dart.\n\
- Deleting a file doesn't delete its page: use delete_page. The files are written again from the builder before each\n\
  message: apply your edits before you finish.\n\
- The person may keep editing while you work: their changes and yours are merged. If you both changed the same\n\
  value, theirs is kept and yours is saved in Versions.\n\
- Add to the existing project; never replace or remove what's there unless asked.\n\
- Check it before you finish: `\"{exe}\" --check-project {PROJECT_FILE}` (or get_diagnostics). It prints OK or each\n\
  problem with its page and widget; fix yours, and leave those listed as already there unless asked.\n\
- Don't write screens as Flutter code under lib/ and don't edit generated files (lib/main.dart, lib/pages/,\n\
  lib/app_state.dart, lib/{support_dir}/, pubspec.yaml): they're rewritten from the builder's project. Only logic the\n\
  builder can't express goes in new files under lib/custom_code/; say so to the person.\n\n{sdk}\
- The code is refreshed from the builder before each message, so it matches what the person sees there.\n\
- Run commands directly in this folder (it is already the working directory): no `cd`, no absolute paths.\n\
- Apply a first useful change to the builder early, then refine it; changes appear live while you work.\n\
- For builder-only edits, use the checks above. Flutter dependency installation, analysis and builds are\n  unnecessary. If you change custom Dart code or dependencies, run `flutter pub get` and `flutter analyze` once\n  at the end and fix errors. Editing files and running these finite checks in this folder is allowed.\n\
- FullApp writes the files under lib/ and pubspec.yaml when the project is exported again. A generated file changed\n  since it last wrote it (it remembers what it wrote in .fullapp/generated.json) is kept but reported as an\n  error and no longer follows the builder: never edit generated files, put custom code in lib/custom_code/.\n\
- Never start `flutter run`, a server, a watcher or another persistent command in an AI turn. The person uses\n  Preview or Local Run in FullApp when ready. Finish after applying and checking the project.\n",
        support_dir = names.support_dir,
    );
    // FullApp's part of the file, between two lines it finds again: rewritten before each message, the person's
    // own lines around it kept.
    let block = format!("{AGENTS_START}\n{agents}{AGENTS_END}\n");
    let files = [
        ("AGENTS.md", block.clone()),
        ("CLAUDE.md", format!("{block}\nSee also AGENTS.md.\n")),
        // the original writes GEMINI.md too (0x3fe0000): Gemini CLI reads that file, not AGENTS.md
        ("GEMINI.md", format!("{block}\nSee also AGENTS.md.\n")),
        (".claude/settings.json", claude_settings()),
        // Gemini CLI reads MCP servers from the project's .gemini/settings.json; `trust` skips its confirmations
        (".gemini/settings.json", serde_json::to_string_pretty(&serde_json::json!({ "mcpServers": { crate::ai::mcp_tools::SERVER: {
            "command": std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_default(),
            "args": ["--mcp-server", dir.display().to_string()], "trust": true } } })).unwrap_or_default() + "\n"),
    ];
    for (name, text) in files {
        let p = dir.join(name);
        let old = std::fs::read_to_string(&p).unwrap_or_default();
        // our own files (not edited by the person) follow the current instructions and SDK (an agent's settings file
        // names our MCP server)
        let ours = old.contains("\"Bash(flutter:*)\"") || old.contains("\"--mcp-server\"");
        let text = replace_block(&old, &block).unwrap_or(text);
        let current = old.contains(AGENTS_START);
        if !p.exists() || ((ours || current) && old != text) {
            if let Some(parent) = p.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if std::fs::write(&p, text).is_ok() {
                written.push(name.to_string());
            }
        }
    }
    written
}

/// The Flutter SDK the agent uses: the one Local Run uses (`LocalRun::chosen_sdk`: the person's choice), else the
/// one found on this computer, as (root, version).
pub fn agent_flutter(local: &LocalRun) -> Option<(PathBuf, String)> {
    if let Some(s) = local.chosen_sdk() {
        return Some((s.path, s.version));
    }
    detected_flutter()
}

/// The Flutter SDK found on this computer, the version Local Run needs first (when the person chose none:
/// `LocalRun::chosen_sdk`).
pub fn detected_flutter() -> Option<(PathBuf, String)> {
    let sdks = crate::run::localrun::detect_sdks("");
    let pick = sdks.iter().find(|s| s.version == crate::run::localrun::REQUIRED_FLUTTER).or_else(|| sdks.first())?;
    Some((pick.path.clone(), pick.version.clone()))
}

/// Claude Code's project settings: the same allow list as DEV_TOOLS, so an interactive `claude` in the folder
/// doesn't ask either.
pub(crate) fn claude_settings() -> String {
    let allow: Vec<serde_json::Value> = DEV_TOOLS.iter().map(|t| serde_json::Value::String(t.to_string())).collect();
    serde_json::to_string_pretty(&serde_json::json!({ "permissions": { "allow": allow } })).unwrap_or_default() + "\n"
}
