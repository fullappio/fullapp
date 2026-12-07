use super::*;
use serde::{Deserialize, Serialize};
use std::cell::Cell;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VisualArea {
    Properties,
    Actions,
    BackendQuery,
    DynamicChildren,
    Animations,
    LocalState,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CodeOrigin {
    Widget { owner: u64, node: u64, area: VisualArea },
    AppState { name: Option<String> },
    ActionBlock { name: String },
    DataType { name: String },
    Theme,
    Languages,
    ApiCalls,
    Backend(String),
    Dependencies,
    CustomCode { name: String },
    GeneratedInternal,
}

thread_local! {
    static TRACKING: Cell<bool> = const { Cell::new(false) };
}

pub fn is_tracking() -> bool {
    TRACKING.with(|t| t.get())
}

pub fn with_tracking<R>(f: impl FnOnce() -> R) -> R {
    let prev = TRACKING.with(|t| t.replace(true));
    let out = f();
    TRACKING.with(|t| t.set(prev));
    out
}

pub fn open(kind: char, id: u64) -> String {
    if is_tracking() {
        format!("/*@sm+{kind}:{id}*/")
    } else {
        String::new()
    }
}

pub fn close(kind: char, id: u64) -> String {
    if is_tracking() {
        format!("/*@sm-{kind}:{id}*/")
    } else {
        String::new()
    }
}

/// Inserts `marker` right before a trailing `\n` (if any) so line numbers never shift.
pub fn push_before_eol(out: &mut String, marker: &str) {
    if marker.is_empty() {
        return;
    }
    if out.ends_with('\n') {
        let at = out.len() - 1;
        out.insert_str(at, marker);
    } else {
        out.push_str(marker);
    }
}

fn area_of(kind: char) -> VisualArea {
    match kind {
        'a' => VisualArea::Actions,
        'q' => VisualArea::BackendQuery,
        'd' => VisualArea::DynamicChildren,
        'm' => VisualArea::Animations,
        's' => VisualArea::LocalState,
        _ => VisualArea::Properties,
    }
}

/// Strips inline `/*@sm+k:id*/` and `/*@sm-k:id*/` source-map markers from `text`
/// and returns `(clean_text, line_origins)` where `line_origins[line - 1]` is the
/// innermost `(node_id, VisualArea)` covering that 1-based line.
pub fn strip_and_index(text: &str) -> (String, Vec<Option<(u64, VisualArea)>>) {
    if !text.contains("/*@sm") {
        let count = text.lines().count().max(1);
        return (text.to_string(), vec![None; count]);
    }
    let mut clean = String::with_capacity(text.len());
    let mut lines: Vec<Option<(u64, VisualArea)>> = Vec::new();
    let mut stack: Vec<(char, u64)> = Vec::new();
    let mut line_best: Option<(u64, VisualArea)> = None;
    let mut line_has_code = false;

    let current = |stack: &[(char, u64)]| -> Option<(u64, VisualArea)> {
        let (k, id) = *stack.last()?;
        let area = area_of(k);
        if id != 0 {
            return Some((id, area));
        }
        // If an area scope like action/state has id == 0, inherit enclosing node id if any.
        let node = stack.iter().rev().find(|(_, nid)| *nid != 0).map(|(_, nid)| *nid).unwrap_or(0);
        Some((node, area))
    };

    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'/' && text[i..].starts_with("/*@sm") {
            if let Some(end_rel) = text[i + 5..].find("*/") {
                let body = &text[i + 5..i + 5 + end_rel];
                let mut chars = body.chars();
                if let (Some(sign @ ('+' | '-')), Some(kind), Some(':')) = (chars.next(), chars.next(), chars.next()) {
                    if let Ok(id) = chars.as_str().parse::<u64>() {
                        if sign == '+' {
                            stack.push((kind, id));
                            if let Some(c) = current(&stack) {
                                // Prefer the most specific (innermost) node/area touched on this line.
                                line_best = Some(c);
                            }
                        } else if let Some(pos) = stack.iter().rposition(|&(k, nid)| k == kind && nid == id) {
                            if !line_has_code {
                                if let Some(c) = current(&stack) {
                                    line_best.get_or_insert(c);
                                }
                            }
                            stack.remove(pos);
                        }
                        i += 5 + end_rel + 2;
                        continue;
                    }
                }
            }
        }
        let ch = text[i..].chars().next().unwrap();
        if ch == '\n' {
            let chosen = line_best.or_else(|| current(&stack));
            lines.push(chosen);
            line_best = None;
            line_has_code = false;
            clean.push('\n');
        } else {
            if !ch.is_ascii_whitespace() {
                line_has_code = true;
                if line_best.is_none() {
                    line_best = current(&stack);
                }
            }
            clean.push(ch);
        }
        i += ch.len_utf8();
    }
    if !clean.ends_with('\n') || lines.is_empty() {
        lines.push(line_best.or_else(|| current(&stack)));
    }
    (clean, lines)
}

#[derive(Default)]
pub struct ProjectMap {
    /// For each generated page/component path (e.g. `lib/pages/...`), maps 1-based line -> `(owner_id, node_id, area)`.
    files: HashMap<String, (u64, Vec<Option<(u64, VisualArea)>>)>,
    /// Cleaned file contents for non-page files (e.g. `lib/app_state.dart`, `lib/actions/action_blocks.dart`).
    texts: HashMap<String, String>,
}

impl ProjectMap {
    pub fn build(project: &Project) -> Self {
        let merged = crate::setting::project_setup::dependency::model::with_libraries(project);
        let project = &*merged;
        let names = &Names::STANDARD;
        let raw_files = crate::export::gen_cache::without_cache(|| with_tracking(|| all_files(project)));
        let mut page_owners: HashMap<String, u64> = HashMap::new();
        for pg in &project.pages {
            page_owners.insert(format!("lib/{}", names.page_path(&pg.name)), pg.id);
        }
        for c in &project.components {
            page_owners.insert(format!("lib/{}", names.component_path(&c.name)), c.id);
        }

        let mut map = ProjectMap::default();
        for f in raw_files {
            if let Some(&owner) = page_owners.get(&f.path) {
                let (clean, lines) = strip_and_index(&f.text);
                map.files.insert(f.path.clone(), (owner, lines));
                map.texts.insert(f.path, clean);
            } else {
                let (clean, _) = strip_and_index(&f.text);
                map.texts.insert(f.path, clean);
            }
        }
        map
    }

    pub fn locate(&self, project: &Project, path: &str, line: usize) -> CodeOrigin {
        if path == "pubspec.yaml" {
            return CodeOrigin::Dependencies;
        }
        if path.starts_with("lib/custom_code/") {
            let name = project
                .custom_code
                .iter()
                .find(|f| crate::editor::data::sources::source_path(f) == path)
                .map(|f| f.name.clone())
                .unwrap_or_else(|| path.strip_prefix("lib/custom_code/").unwrap_or(path).to_string());
            return CodeOrigin::CustomCode { name };
        }
        if let Some((owner, lines)) = self.files.get(path) {
            if line > 0 {
                if let Some(Some((node, area))) = lines.get(line - 1) {
                    return CodeOrigin::Widget { owner: *owner, node: *node, area: *area };
                }
                // Check immediate neighbors (+/- 2 lines) for lines shifted by const/mounted rewrites.
                for delta in [1isize, -1, 2, -2] {
                    let idx = line as isize - 1 + delta;
                    if idx >= 0 {
                        if let Some(Some((node, area))) = lines.get(idx as usize) {
                            return CodeOrigin::Widget { owner: *owner, node: *node, area: *area };
                        }
                    }
                }
            }
            return CodeOrigin::Widget { owner: *owner, node: 0, area: VisualArea::Properties };
        }
        if path == "lib/app_state.dart" {
            let name = self.find_app_state_field(project, line);
            return CodeOrigin::AppState { name };
        }
        if path == "lib/actions/action_blocks.dart" {
            if let Some(name) = self.find_action_block(project, line) {
                return CodeOrigin::ActionBlock { name };
            }
        }
        if let Some(rest) = path.strip_prefix("lib/backend/schema/structs/") {
            if let Some(stem) = rest.strip_suffix("_struct.dart") {
                if let Some(dt) = project.data_types.iter().find(|d| snake(&d.name) == stem) {
                    return CodeOrigin::DataType { name: dt.name.clone() };
                }
            }
            return CodeOrigin::DataType { name: rest.to_string() };
        }
        let n = &Names::STANDARD;
        if path == format!("lib/{}", n.support(n.theme_file)) {
            return CodeOrigin::Theme;
        }
        if path.starts_with("lib/l10n/") || path == format!("lib/{}", n.support("internationalization.dart")) {
            return CodeOrigin::Languages;
        }
        if path.starts_with("lib/backend/api_requests/") {
            return CodeOrigin::ApiCalls;
        }
        if path == "lib/firebase_options.dart" || path.starts_with("lib/backend/firebase") || path.starts_with("lib/auth/firebase_auth/") || path.starts_with("lib/backend/push_notifications/") {
            return CodeOrigin::Backend("Firebase".into());
        }
        if path.starts_with("lib/backend/supabase/") || path.starts_with("lib/auth/supabase_auth/") {
            return CodeOrigin::Backend("Supabase".into());
        }
        if path.starts_with("lib/backend/appwrite/") || path.starts_with("lib/auth/appwrite_auth/") {
            return CodeOrigin::Backend("Appwrite".into());
        }
        if path.starts_with("lib/backend/sqlite/") {
            return CodeOrigin::Backend("SQLite".into());
        }
        CodeOrigin::GeneratedInternal
    }

    fn find_app_state_field(&self, project: &Project, line: usize) -> Option<String> {
        let text = self.texts.get("lib/app_state.dart")?;
        let lines: Vec<&str> = text.lines().collect();
        if line == 0 || line > lines.len() {
            return None;
        }
        for i in (0..line).rev() {
            let l = lines[i].trim();
            for var in &project.app_state {
                let c = camel(&var.name);
                if l.contains(&format!("get {c} =>")) || l.contains(&format!("set {c}(")) || l.contains(&format!("_{c} =")) || l.contains(&format!("_{c};")) {
                    return Some(var.name.clone());
                }
            }
        }
        None
    }

    fn find_action_block(&self, project: &Project, line: usize) -> Option<String> {
        let text = self.texts.get("lib/actions/action_blocks.dart")?;
        let lines: Vec<&str> = text.lines().collect();
        if line == 0 || line > lines.len() {
            return None;
        }
        for i in (0..line).rev() {
            let l = lines[i].trim();
            if let Some(rest) = l.strip_prefix("Future ") {
                if let Some((ident, _)) = rest.split_once('(') {
                    if let Some(b) = project.action_blocks.iter().find(|b| crate::action::ident(&b.name) == ident) {
                        return Some(b.name.clone());
                    }
                    return Some(ident.to_string());
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_and_index_recovers_exact_nested_node_and_area() {
        let raw = "class HomePage {\n  Widget build() {\n    /*@sm+n:10*/Column(\n      children: [\n        /*@sm+n:20*/ElevatedButton(\n          onPressed: () async {\n            /*@sm+a:20*/context.pushNamed('Other');/*@sm-a:20*/\n          },\n          child: /*@sm+n:21*/Text('Hi')/*@sm-n:21*/,\n        )/*@sm-n:20*/,\n      ],\n    )/*@sm-n:10*/;\n  }\n}\n";
        let (clean, lines) = strip_and_index(raw);
        assert!(!clean.contains("/*@sm"));
        assert_eq!(lines[0], None);
        assert_eq!(lines[2], Some((10, VisualArea::Properties)));
        assert_eq!(lines[4], Some((20, VisualArea::Properties)));
        assert_eq!(lines[6], Some((20, VisualArea::Actions)));
        assert_eq!(lines[8], Some((21, VisualArea::Properties)));
    }

    #[test]
    fn project_map_locates_widgets_and_actions_in_generated_page() {
        let mut p = Project::blank("MapTest");
        let mut btn = Node::new(Kind::Button);
        *btn.props.text_mut() = "UniqueButtonLabel".into();
        btn.flows.push(ActionFlow {
            trigger: Trigger::OnTap,
            actions: vec![Action::ShowSnackBar { message: "UniqueSnackMsg".into(), millis: 2000 }],
        });
        let btn_id = btn.id;
        p.pages[0].root.children.push(btn);

        let files = all_files(&p);
        let page_path = format!("lib/{}", Names::STANDARD.page_path(&p.pages[0].name));
        let page_text = &files.iter().find(|f| f.path == page_path).unwrap().text;
        let btn_line = page_text.lines().position(|l| l.contains("UniqueButtonLabel")).unwrap() + 1;
        let snack_line = page_text.lines().position(|l| l.contains("UniqueSnackMsg")).unwrap() + 1;

        let map = ProjectMap::build(&p);
        assert_eq!(
            map.locate(&p, &page_path, btn_line),
            CodeOrigin::Widget { owner: p.pages[0].id, node: btn_id, area: VisualArea::Properties }
        );
        assert_eq!(
            map.locate(&p, &page_path, snack_line),
            CodeOrigin::Widget { owner: p.pages[0].id, node: btn_id, area: VisualArea::Actions }
        );
        // Normal output must never contain any source map marker
        assert!(!page_text.contains("/*@sm"));
    }
}
