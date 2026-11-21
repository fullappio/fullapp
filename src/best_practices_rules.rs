//! The best practices of Settings › Best practices (crate::best_practices_page): how closely the agents follow each
//! one in a project, and what FullApp does about it.
//!
//! - Off: the agents aren't told about it.
//! - Guide: each message to the agent carries the practice and a reminder (`agent_context`, ai_builder::turn_prompt).
//! - Warn: also, the problems of new work are said after each edit of an agent: the reports of --check-project,
//!   --check-dart / --apply-dart, the MCP tools (ai_builder::check_problems: known-issues.txt holds those already
//!   there), and the agent panel when it takes the agent's project (`report_new`, ai_builder::apply_pending).
//! - Block: also, an edit with problems in new work is refused: those reports fail (--apply-dart and apply_page_dart
//!   apply nothing) and the agent panel keeps the person's project.
//!
//! The edits made by hand in the editor are never checked: the editor's Issues panel doesn't list these problems.
//! Levels are the project's (`practices.<id>` in its settings); « Just for me: Guide » is the person's own, kept with
//! their preferences (studio-preferences.json, « practices »), in every project. Practices written by an agent: the
//! project's in `practices.custom` (a JSON list of {name, description, level}), the person's in their preferences (an
//! agent writes one in `practices.personal_new`; the agent panel moves it there).
use crate::model::{Action, Project};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
pub enum Level { #[default] Off, Guide, Warn, Block }

impl Level {
    pub const ALL: [Level; 4] = [Level::Off, Level::Guide, Level::Warn, Level::Block];
    pub fn name(self) -> &'static str {
        match self { Level::Off => "Off", Level::Guide => "Guide", Level::Warn => "Warn", Level::Block => "Block" }
    }
    pub fn parse(s: &str) -> Level {
        Level::ALL.into_iter().find(|l| l.name().eq_ignore_ascii_case(s.trim())).unwrap_or(Level::Off)
    }
    /// The original's tooltip of each button.
    pub fn tooltip(self) -> &'static str {
        match self {
            Level::Off => "Agents are not told about this practice.",
            Level::Guide => "Agents get the practice and a reminder each session.",
            Level::Warn => "Guide, plus problems in new work are flagged after each edit. Pushes still go through.",
            Level::Block => "Warn, plus an edit or push with problems in new work is refused.",
        }
    }
}

/// One of FullApp's practices: its id (the settings key), name, description (the original's) and how an agent follows
/// it in FullApp.
pub struct Practice { pub id: &'static str, pub name: &'static str, pub description: &'static str, pub how: &'static str }

pub const PRACTICES: [Practice; 3] = [
    Practice {
        id: "typed_data",
        name: "Typed data",
        description: "Parse every API call's response into a Data Type (a struct) instead of reading raw JSON paths. Use when adding or changing an API call, reading fields from an API response, or binding API data to widgets, while the Typed data practice is on.",
        how: "create a Data Type whose fields match the response (create_data_type), set the API call's \"response_data_type\" to its name in fullapp/project.json, and read the response through <Name>Call.dataType(response) rather than its JSON paths.",
    },
    Practice {
        id: "error_states",
        name: "Error states",
        description: "Give every API call action a failure branch that tells the user what went wrong, instead of failing silently. Use when adding or changing an action that calls an API (on tap, on page load, in an action block), while the Error states practice is on.",
        how: "give every api_call action an output and follow it with a Conditional on <output>.succeeded whose Else (or a Try/Catch whose Catch) tells the user what went wrong: a SnackBar or an alert dialog.",
    },
    Practice {
        id: "environments",
        name: "Environments",
        description: "Take every API base URL from an environment value, so Dev, Staging and Prod builds hit their own servers. Use when adding an API group or call, changing an API base URL, or moving an app between environments, while the Environments practice is on.",
        how: "write an API group's base URL (or the URL of a call without a group) as an environment value, {{env.apiBaseUrl}}: add the value to env_values in fullapp/project.json with one value per environment (Settings › Dev Environments).",
    },
];

pub fn key(id: &str) -> String { format!("practices.{id}") }

/// The project's level for a practice.
pub fn level(p: &Project, id: &str) -> Level { Level::parse(&crate::settings::get(p, &key(id), "Off")) }
pub fn set_level(p: &mut Project, id: &str, level: Level) {
    if level == Level::Off { p.settings.remove(&key(id)); } else { p.settings.insert(key(id), level.name().into()); }
}

/// A practice an agent wrote, for the project (`practices.custom`) or for the person (their preferences).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Custom { pub name: String, pub description: String, pub level: Level }

pub fn project_custom(p: &Project) -> Vec<Custom> {
    p.settings.get("practices.custom").and_then(|s| serde_json::from_str(s).ok()).unwrap_or_default()
}
pub fn set_project_custom(p: &mut Project, list: &[Custom]) {
    if list.is_empty() { p.settings.remove("practices.custom"); } else { p.settings.insert("practices.custom".into(), serde_json::to_string(list).unwrap_or_default()); }
}

/// The person's own: « Just for me: Guide » per practice, and the practices written just for them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Personal { pub guide: Vec<String>, pub custom: Vec<Custom> }

impl Personal {
    pub fn guides(&self, id: &str) -> bool { self.guide.iter().any(|g| g == id) }
    pub fn set_guide(&mut self, id: &str, on: bool) {
        self.guide.retain(|g| g != id);
        if on { self.guide.push(id.to_string()); }
    }
}

/// The person's practices, from their preferences (none when FullApp keeps no preferences: tests, audits).
pub fn personal() -> Personal {
    fullapp_kit::storage::read_preferences::<Personal>("practices").ok().flatten().unwrap_or_default()
}
pub fn save_personal(personal: &Personal) {
    let _ = fullapp_kit::storage::write_preferences("practices", personal);
}

/// The level that applies to this person: the project's, or Guide when it is Off and they chose « Just for me ».
pub fn effective(p: &Project, personal: &Personal, id: &str) -> Level {
    let l = level(p, id);
    if l == Level::Off && personal.guides(id) { Level::Guide } else { l }
}

// ------------------------------------------------------------------------------------------------ the checks

/// A practice's problem in a project: the practice and what is wrong, said with where it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Problem { pub practice: &'static str, pub message: String }

/// Every problem the three practices find in `p`, whatever their level.
pub fn problems(p: &Project) -> Vec<Problem> {
    let mut out = vec![];
    // Typed data: an API call whose response isn't parsed into a Data Type.
    for c in &p.api_calls {
        let typed = !c.response_data_type.is_empty() && p.data_types.iter().any(|d| d.name == c.response_data_type);
        if !typed {
            let message = if c.response_data_type.is_empty() {
                format!("API call « {} » reads its response as raw JSON: parse it into a Data Type (set its response_data_type).", c.name)
            } else {
                format!("API call « {} » is parsed into the Data Type « {} », which doesn't exist.", c.name, c.response_data_type)
            };
            out.push(Problem { practice: "typed_data", message });
        }
    }
    // Error states: an API call action without a failure branch.
    let mut check = |actions: &[Action], place: String| {
        let mut found = vec![];
        failure_branches(actions, false, &mut found);
        for call in found {
            out.push(Problem { practice: "error_states", message: format!("{place}: the API call action « {call} » has no failure branch telling the user what went wrong.") });
        }
    };
    for pg in &p.pages {
        check(&pg.on_load, format!("Page {} › On Page Load", pg.name));
        pg.root.walk(&mut |n| for f in &n.flows { check(&f.actions, format!("Page {} › {}", pg.name, n.display_name())) });
    }
    for c in &p.components {
        c.root.walk(&mut |n| for f in &n.flows { check(&f.actions, format!("Component {} › {}", c.name, n.display_name())) });
    }
    for b in &p.action_blocks { check(&b.actions, format!("Action block {}", b.name)); }
    // Environments: a base URL written in instead of an environment value.
    for g in &p.api_groups {
        if hard_coded(&g.base_url) {
            out.push(Problem { practice: "environments", message: format!("API group « {} » has its base URL « {} » written in: take it from an environment value ({{{{env.<name>}}}}).", g.name, g.base_url) });
        }
    }
    for c in p.api_calls.iter().filter(|c| !p.api_groups.iter().any(|g| g.name == c.group)) {
        if hard_coded(&c.url) {
            out.push(Problem { practice: "environments", message: format!("API call « {} » has its base URL written in « {} »: take it from an environment value ({{{{env.<name>}}}}).", c.name, c.url) });
        }
    }
    out
}

/// A URL whose server is written in it (http://…, https://…) rather than taken from an environment value.
fn hard_coded(url: &str) -> bool {
    let u = url.trim().to_ascii_lowercase();
    (u.starts_with("http://") || u.starts_with("https://")) && !url.contains("{{env.")
}

/// The API calls of `list` (and of the lists in it) with no failure branch: no Conditional on their output's
/// `succeeded` after them whose failing side does something, outside a Try/Catch whose Catch does something.
fn failure_branches(list: &[Action], caught: bool, out: &mut Vec<String>) {
    for (i, a) in list.iter().enumerate() {
        match a {
            Action::Do(c) if c.kind == "api_call" && !c.disabled => {
                let handled = caught || (!c.output.is_empty() && list[i + 1..].iter().any(|later| fails_into(later, &c.output)));
                if !handled { out.push(if c.get("call").is_empty() { "API Call".to_string() } else { c.get("call").to_string() }); }
            }
            Action::TryCatch { body, catch } => {
                failure_branches(body, caught || !catch.is_empty(), out);
                failure_branches(catch, caught, out);
            }
            _ => for b in a.branches() { failure_branches(b, caught, out) },
        }
    }
}

/// `a` is a Conditional on `<output>.succeeded` whose failing side has actions.
fn fails_into(a: &Action, output: &str) -> bool {
    let Action::Conditional { condition, then, otherwise, .. } = a else { return false };
    let on = condition.left.trim().trim_start_matches("{{").trim_end_matches("}}") == format!("{output}.succeeded");
    on && match condition.op {
        crate::model::CondOp::IsFalse => !then.is_empty(),
        _ => !otherwise.is_empty(),
    }
}

/// The problems a report says for the project's levels: (errors, warnings), each « Best practice « Name » (Level): … ».
/// Guide and Off say nothing.
pub fn report(p: &Project) -> (Vec<String>, Vec<String>) {
    let (mut errors, mut warnings) = (vec![], vec![]);
    for problem in problems(p) {
        let Some(practice) = PRACTICES.iter().find(|x| x.id == problem.practice) else { continue };
        let l = level(p, practice.id);
        let line = format!("Best practice « {} » ({}): {}", practice.name, l.name(), problem.message);
        match l {
            Level::Block => errors.push(line),
            Level::Warn => warnings.push(line),
            _ => {}
        }
    }
    (errors, warnings)
}

/// What an agent's project brings that `before` didn't have, at the levels of `before` (the person's): (blocked,
/// warned).
pub fn report_new(before: &Project, after: &Project) -> (Vec<String>, Vec<String>) {
    let mut judged = after.clone();
    for practice in &PRACTICES { set_level(&mut judged, practice.id, level(before, practice.id)); }
    let (old_e, old_w) = report(before);
    let (e, w) = report(&judged);
    (e.into_iter().filter(|x| !old_e.contains(x)).collect(), w.into_iter().filter(|x| !old_w.contains(x)).collect())
}

/// The agent's project as the panel takes it: the person's levels kept (an agent doesn't change them), a practice
/// written for the person (`practices.personal_new`) moved to their preferences.
pub fn take_agent_settings(before: &Project, incoming: &mut Project) {
    for practice in &PRACTICES {
        let k = key(practice.id);
        match before.settings.get(&k) { Some(v) => { incoming.settings.insert(k, v.clone()); } None => { incoming.settings.remove(&k); } }
    }
    if let Some(text) = incoming.settings.remove("practices.personal_new") {
        let new: Vec<Custom> = serde_json::from_str(&text).or_else(|_| serde_json::from_str::<Custom>(&text).map(|c| vec![c])).unwrap_or_default();
        if !new.is_empty() {
            let mut mine = personal();
            for c in new.into_iter().filter(|c| !c.name.trim().is_empty()) {
                mine.custom.retain(|x| x.name != c.name);
                mine.custom.push(c);
            }
            save_personal(&mine);
        }
    }
}

/// What each message to the agent says of the practices (ai_builder::turn_prompt): those at Guide or more for this
/// person, how to follow them in FullApp and what their level does, then a reminder; and how to write a practice
/// when the person asks for one.
pub fn agent_context(p: &Project, personal: &Personal) -> String {
    let mut lines = vec![];
    for practice in &PRACTICES {
        let l = effective(p, personal, practice.id);
        if l == Level::Off { continue; }
        lines.push(format!("- {} ({}): {} In FullApp: {} {}", practice.name, l.name(), practice.description, practice.how, consequence(l)));
    }
    for c in project_custom(p).iter().filter(|c| c.level > Level::Off) {
        lines.push(format!("- {} ({}, this project's): {} Check your work against it yourself.", c.name, c.level.name(), c.description));
    }
    for c in personal.custom.iter().filter(|c| c.level > Level::Off) {
        lines.push(format!("- {} ({}, the person's own): {} Check your work against it yourself.", c.name, c.level.name(), c.description));
    }
    let mut out = String::new();
    if !lines.is_empty() {
        out.push_str("\nBest practices (Settings › Best practices)\n");
        out.push_str(&lines.join("\n"));
        out.push_str("\nReminder: follow these practices in every change of this session; edits the person makes by hand aren't checked.\n");
    }
    out.push_str("\nWhen the person asks you to write a practice: for this project, add {\"name\", \"description\", \"level\": \"Guide\"} to the JSON list in the setting \"practices.custom\" of fullapp/project.json; just for them, put it in the setting \"practices.personal_new\" (FullApp moves it to their preferences).\n");
    out
}

fn consequence(l: Level) -> &'static str {
    match l {
        Level::Warn => "Problems in your new work are reported as warnings by --check-project, --apply-dart and the MCP tools.",
        Level::Block => "Problems in your new work are errors: --apply-dart and apply_page_dart refuse the change and FullApp doesn't take a project that has them.",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ActionCall, CondOp, Condition};

    fn api_project() -> Project {
        let mut p = Project::blank("p");
        p.api_groups.push(crate::schema::ApiGroup { name: "Main".into(), base_url: "https://api.example.com".into(), headers: vec![] });
        p.api_calls.push(crate::schema::ApiCall { name: "GetUser".into(), group: "Main".into(), url: "/user".into(), ..Default::default() });
        p
    }
    fn call(output: &str) -> Action {
        let mut params = std::collections::BTreeMap::new();
        params.insert("call".to_string(), "GetUser".to_string());
        Action::Do(ActionCall { kind: "api_call".into(), params, disabled: false, output: output.into() })
    }

    #[test]
    fn levels_are_saved_with_the_project_and_read_back() {
        let mut p = Project::blank("p");
        assert_eq!(level(&p, "typed_data"), Level::Off);
        set_level(&mut p, "typed_data", Level::Block);
        set_level(&mut p, "environments", Level::Warn);
        let back = crate::model::project_from_json(&crate::model::project_to_json(&p)).unwrap();
        assert_eq!((level(&back, "typed_data"), level(&back, "environments"), level(&back, "error_states")), (Level::Block, Level::Warn, Level::Off));
        set_level(&mut p, "typed_data", Level::Off);
        assert!(!p.settings.contains_key("practices.typed_data"));
        // « Just for me: Guide » is the person's: Guide while the project says Off.
        let mut me = Personal::default();
        me.set_guide("error_states", true);
        let me: Personal = serde_json::from_str(&serde_json::to_string(&me).unwrap()).unwrap();
        assert_eq!(effective(&p, &me, "error_states"), Level::Guide);
        assert_eq!(effective(&p, &me, "environments"), Level::Warn);
        assert_eq!(effective(&p, &Personal::default(), "error_states"), Level::Off);
    }

    #[test]
    fn the_three_rules_find_what_they_say() {
        let mut p = api_project();
        let found = |p: &Project, id: &str| problems(p).into_iter().filter(|x| x.practice == id).count();
        assert_eq!(found(&p, "typed_data"), 1);
        assert_eq!(found(&p, "environments"), 1);
        // Typed: a Data Type that exists.
        p.api_calls[0].response_data_type = "User".into();
        assert_eq!(found(&p, "typed_data"), 1);
        p.data_types.push(crate::model::DataType { name: "User".into(), fields: vec![crate::model::Variable::new("name", crate::model::VarType::String, "")], folder: String::new() });
        assert_eq!(found(&p, "typed_data"), 0);
        // Environments: the base URL from an environment value.
        p.api_groups[0].base_url = "{{env.apiBaseUrl}}".into();
        assert_eq!(found(&p, "environments"), 0);
        // Error states: a call alone, then followed by a Conditional whose Else says something.
        p.pages[0].on_load = vec![call("userResult")];
        assert_eq!(found(&p, "error_states"), 1);
        let condition = Condition { left: "userResult.succeeded".into(), op: CondOp::IsTrue, ..Default::default() };
        p.pages[0].on_load.push(Action::Conditional { condition: condition.clone(), then: vec![], else_ifs: vec![], otherwise: vec![] });
        assert_eq!(found(&p, "error_states"), 1, "an empty Else tells nothing");
        p.pages[0].on_load[1] = Action::Conditional { condition, then: vec![], else_ifs: vec![], otherwise: vec![Action::ShowSnackBar { message: "Couldn't load".into(), millis: 3000 }] };
        assert_eq!(found(&p, "error_states"), 0);
        // In a Try/Catch whose Catch does something.
        p.pages[0].on_load = vec![Action::TryCatch { body: vec![call("r")], catch: vec![Action::ShowSnackBar { message: "x".into(), millis: 1 }] }];
        assert_eq!(found(&p, "error_states"), 0);
    }

    #[test]
    fn levels_decide_what_reports_and_agents_get() {
        let mut p = api_project();
        assert_eq!(report(&p), (vec![], vec![]));
        assert!(!agent_context(&p, &Personal::default()).contains("Typed data"));
        set_level(&mut p, "typed_data", Level::Guide);
        assert_eq!(report(&p), (vec![], vec![]), "Guide checks nothing");
        let context = agent_context(&p, &Personal::default());
        assert!(context.contains("Typed data (Guide)") && context.contains("response_data_type") && context.contains("Reminder"), "{context}");
        set_level(&mut p, "typed_data", Level::Warn);
        let (e, w) = report(&p);
        assert!(e.is_empty() && w.len() == 1 && w[0].starts_with("Best practice « Typed data » (Warn)"), "{w:?}");
        set_level(&mut p, "environments", Level::Block);
        let (e, _) = report(&p);
        assert!(e.len() == 1 && e[0].contains("« Main »"), "{e:?}");
        // Only new work counts, at the person's levels: the agent can't lower them.
        let before = p.clone();
        let mut after = p.clone();
        after.api_groups.push(crate::schema::ApiGroup { name: "Other".into(), base_url: "http://other.example.com".into(), headers: vec![] });
        set_level(&mut after, "environments", Level::Off);
        let (blocked, _) = report_new(&before, &after);
        assert_eq!(blocked.len(), 1);
        assert!(blocked[0].contains("« Other »"));
        take_agent_settings(&before, &mut after);
        assert_eq!(level(&after, "environments"), Level::Block);
    }

    #[test]
    fn agent_check_reports_follow_the_levels() {
        // --check-project's report: Warn is a warning, Block fails it; problems already there (known-issues.txt)
        // don't count.
        let dir = std::env::temp_dir().join(format!("fullapp-practices-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut p = api_project();
        set_level(&mut p, "environments", Level::Block);
        let known = dir.join("known-issues.txt");
        std::fs::write(&known, "").unwrap();
        let (ok, report) = crate::ai_builder::project_report(&p, vec![], &known);
        assert!(!ok && report.contains("Best practice « Environments » (Block)"), "{report}");
        set_level(&mut p, "environments", Level::Warn);
        let (ok, report) = crate::ai_builder::project_report(&p, vec![], &known);
        assert!(ok && report.contains("Warnings (not blocking)") && report.contains("(Warn)"), "{report}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
