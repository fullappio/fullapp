#!/usr/bin/env python3
"""One-off edit (2026-11-19): quick AI tasks think less (effort low) and replies are compact."""
import os

APP = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')


def edit(rel, pairs):
    p = os.path.join(APP, rel)
    s = open(p).read()
    for old, new in pairs:
        if old not in s:
            raise SystemExit('not found in %s: %s' % (rel, old[:60]))
        s = s.replace(old, new, 1)
    open(p, 'w').write(s)


edit('src/agents.rs', [
    ("pub fn ask(provider: Provider, path: &Path, model: &str, system: &str, user: &str, slot: &Arc<Mutex<Option<Child>>>) -> Result<String, String> {",
     "/// `effort` lowers the model's thinking for quick tasks (proposals, plans, pages): Claude\n/// Code's --effort, Codex's model_reasoning_effort.\npub fn ask(provider: Provider, path: &Path, model: &str, effort: Option<&str>, system: &str, user: &str, slot: &Arc<Mutex<Option<Child>>>) -> Result<String, String> {"),
    ("""            if !model.is_empty() {
                c.args(["--model", model]);
            }
            let (ok, out, err) = run_limited(c, Some(user), limit, Some(slot))?;""",
     """            if !model.is_empty() {
                c.args(["--model", model]);
            }
            if let Some(e) = effort {
                c.args(["--effort", e]);
            }
            let (ok, out, err) = run_limited(c, Some(user), limit, Some(slot))?;"""),
    ("""            if !model.is_empty() {
                c.args(["-m", model]);
            }
            c.arg("-");""",
     """            if !model.is_empty() {
                c.args(["-m", model]);
            }
            if let Some(e) = effort {
                c.arg("-c").arg(format!("model_reasoning_effort={e}"));
            }
            c.arg("-");"""),
])
edit('src/ai.rs', [
    ("""    let system = system_for(req);
    match engine {
        Engine::Agent { provider, path, model } => agents::ask(*provider, path, model, &system, &user, slot),""",
     """    let system = system_for(req);
    // quick tasks think less: proposals, plans and the pages of a new app
    let effort = matches!(req, Request::Variant { .. } | Request::Plan { .. } | Request::Page { .. }).then_some("low");
    match engine {
        Engine::Agent { provider, path, model } => agents::ask(*provider, path, model, effort, &system, &user, slot),"""),
])
edit('src/prompts.rs', [
    ("- Keep a screen between 25 and 70 nodes.\"##;",
     "- Keep a screen between 25 and 60 nodes.\n- Write the JSON minified on one line (no indentation, no line breaks): a program reads it.\"##;"),
    ("the screen stays useful and realistic. Answer with JSON only",
     "the screen stays useful and realistic. Keep it to about 30 to 45 nodes: it is a proposal. Answer with JSON only"),
])
print('ok')
