#![allow(unused_imports)]
use super::*;
use egui::{vec2, Color32, RichText, Stroke, Ui};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use crate::ai::builder::AiBuilder;
use crate::editor::code::check::Checker;
use crate::editor::Editor;
use crate::run::localrun::LocalRun;

/// The AI Agent panel, docked beside the editor (right by default) or in its own window. Opened from the top bar.
/// Load what the agent did to the project into the builder (undo brings the previous version back).
/// The agent's project combined with the person's: when the person changed nothing since `base`, the agent's
/// project as is; otherwise a three-way merge, so both keep their changes. A value both changed differently is a
/// conflict (its place is returned). The bool says whether a merge was needed.
pub fn merge_agent(base: Option<&crate::core::model::Project>, current: &crate::core::model::Project, incoming: &crate::core::model::Project) -> Result<(crate::core::model::Project, bool), String> {
    let Some(base) = base.filter(|base| *base != current) else { return Ok((incoming.clone(), false)) };
    let value = |p: &crate::core::model::Project| serde_json::to_value(p).map_err(|e| e.to_string());
    let merged = crate::setting::project_setup::collab::branch::merge_json(&value(base)?, &value(current)?, &value(incoming)?, "")
        .map_err(|path| path.replace('"', ""))?;
    crate::core::model::project_from_full_value(merged).map(|p| (p, true))
}

pub fn apply_pending(local: &mut LocalRun, ai: &mut AiBuilder, code_check: &mut Checker, editor: &mut Editor) -> bool {
    let pending = ai.pending_project.lock().unwrap().take();
    let Some(text) = pending else { return false };
    let dir = project_dir(local, editor);
    let mut changed = false;
    let msg = match load_agent_project(&text, &editor.project) {
        Ok(p) if p == editor.project => { ai.agent_base = Some(p); None }
        Ok(incoming) => match merge_agent(ai.agent_base.as_ref(), &editor.project, &incoming) {
            Ok((mut p, merged)) => 'take: {
                // The best practices: the person's levels stay; at Block, new work with problems isn't taken; at Warn,
                // its problems are said (crate::setting::project_setup::best_practice::rules).
                crate::setting::project_setup::best_practice::rules::take_agent_settings(&editor.project, &mut p);
                let (blocked, warned) = crate::setting::project_setup::best_practice::rules::report_new(&editor.project, &p);
                if !blocked.is_empty() {
                    ai.agent_base = Some(incoming);
                    break 'take Some(line(Role::Error, format!("The agent's changes weren't applied: they break best practices set to Block (Settings › Best practices):\n{}", blocked.iter().map(|b| format!("- {b}")).collect::<Vec<_>>().join("\n"))));
                }
                if !warned.is_empty() {
                    ai.chat.lock().unwrap().push(line(Role::Info, format!("Best practices set to Warn found problems in this change:\n{}", warned.iter().map(|w| format!("- {w}")).collect::<Vec<_>>().join("\n"))));
                }
                changed = true;
                let what = project_diff(&editor.project, &p);
                ai.agent_base = Some(incoming);
                // Ids the agent's run gave new widgets are taken: the builder's next ones go above them.
                crate::core::model::bump_ids(&p);
                let code_changed = editor.project.custom_code != p.custom_code;
                editor.project.replace(p);
                editor.fix_editing();
                let _ = crate::export::codegen::export_report(&editor.project, &dir);
                // Custom code the agent wrote is checked as if the person saved it (crate::editor::code::check).
                if code_changed {
                    crate::editor::code::check::request_for_app(local, code_check, editor, false, None);
                }
                let kept = if merged { " Your own changes made meanwhile are kept." } else { "" };
                Some(line(Role::Info, format!("✦ Applied to the builder: {what}.{kept} Undo (⌘Z) brings the previous version back.")))
            }
            Err(at) => {
                // Keep the person's version; the agent's is saved, and its later changes merge on top of it.
                let saved = editor.path.as_ref().map(|path| crate::editor::versions::capture(path, &incoming, "AI version (not applied: conflict)", false).is_ok()).unwrap_or(false);
                ai.agent_base = Some(incoming);
                Some(line(Role::Error, format!("You and the agent changed the same thing ({at}) while it worked: your version is kept{}.", if saved { "; the agent's is in Versions" } else { "" })))
            }
        },
        Err(e) => Some(line(Role::Error, format!("The agent's changes to the project couldn't be loaded, nothing was changed: {e}"))),
    };
    if let Some(m) = msg {
        ai.chat.lock().unwrap().push(m);
    }
    changed
}
