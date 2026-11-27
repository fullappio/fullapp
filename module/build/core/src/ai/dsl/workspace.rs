//! The agent's Dart files (PLAN_MIGRATION.md, phase 6, step 2): every page and component of the project written next
//! to project.json, `fullapp/dsl/pages/<name>.dart` and `fullapp/dsl/components/<name>.dart`, with
//! `fullapp/dsl/README.md` (`dsl::README`). They are written at the start of each turn, the same bytes for the same
//! project, and the files of pages that no longer exist are removed.

use super::{component_from_dart, component_to_dart, page_from_dart, page_to_dart, DslError};
use crate::core::commands::Command;
use crate::core::model::Project;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Where the Dart files are, from the folder the agent works in (next to `ai_builder::PROJECT_FILE`).
pub const DIR: &str = "fullapp/dsl";

/// A name as a file name: `HomePage` → `home_page`, `My page 2` → `my_page_2`. ASCII only (a file system may store
/// other letters in another normal form, and the file would no longer be recognised as ours).
pub fn snake(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if !c.is_ascii_alphanumeric() {
            if !out.is_empty() && !out.ends_with('_') {
                out.push('_');
            }
            continue;
        }
        if c.is_ascii_uppercase() && i > 0 {
            let prev = chars[i - 1];
            let next_lower = chars.get(i + 1).is_some_and(|n| n.is_ascii_lowercase());
            let word_start = prev.is_ascii_lowercase() || prev.is_ascii_digit() || (prev.is_ascii_uppercase() && next_lower);
            if word_start && !out.is_empty() && !out.ends_with('_') {
                out.push('_');
            }
        }
        out.push(c.to_ascii_lowercase());
    }
    out.trim_end_matches('_').to_string()
}

/// The file stems of items (`(id, name)`, in project order): their names in snake_case; a name two items share, or
/// one with no letter, gets the item's id after it (`home_page_12`).
pub fn stems(items: &[(u64, &str)], what: &str) -> Vec<String> {
    let base: Vec<String> = items.iter().map(|(_, n)| snake(n)).collect();
    items.iter().zip(&base).map(|((id, _), b)| {
        match (b.is_empty(), base.iter().filter(|x| *x == b).count() > 1) {
            (true, _) => format!("{what}_{id}"),
            (false, true) => format!("{b}_{id}"),
            (false, false) => b.clone(),
        }
    }).collect()
}

/// Every file of the Dart workspace for a project, by path from the agent's folder: the README and FORMATS.md, then
/// each page's and each component's file.
pub fn files(p: &Project) -> BTreeMap<PathBuf, String> {
    let mut out = BTreeMap::new();
    out.insert(Path::new(DIR).join("README.md"), super::README.to_string());
    // The formats of actions, bindings, generated children… (the MCP tool get_formats gives the same).
    out.insert(Path::new(DIR).join("FORMATS.md"), super::formats::all());
    let pages: Vec<(u64, &str)> = p.pages.iter().map(|pg| (pg.id, pg.name.as_str())).collect();
    for (pg, stem) in p.pages.iter().zip(stems(&pages, "page")) {
        out.insert(Path::new(DIR).join("pages").join(format!("{stem}.dart")), page_to_dart(p, pg));
    }
    let components: Vec<(u64, &str)> = p.components.iter().map(|c| (c.id, c.name.as_str())).collect();
    for (c, stem) in p.components.iter().zip(stems(&components, "component")) {
        out.insert(Path::new(DIR).join("components").join(format!("{stem}.dart")), component_to_dart(p, c));
    }
    out
}

/// The path of a page's or component's file (by its id), from the agent's folder.
pub fn file_of(p: &Project, id: u64) -> Option<PathBuf> {
    let pages: Vec<(u64, &str)> = p.pages.iter().map(|pg| (pg.id, pg.name.as_str())).collect();
    if let Some(i) = pages.iter().position(|(x, _)| *x == id) {
        return Some(Path::new(DIR).join("pages").join(format!("{}.dart", stems(&pages, "page")[i])));
    }
    let components: Vec<(u64, &str)> = p.components.iter().map(|c| (c.id, c.name.as_str())).collect();
    let i = components.iter().position(|(x, _)| *x == id)?;
    Some(Path::new(DIR).join("components").join(format!("{}.dart", stems(&components, "component")[i])))
}

pub fn write_if_changed(path: &Path, text: &str) -> std::io::Result<()> {
    if std::fs::read_to_string(path).is_ok_and(|old| old == text) {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, text)
}

/// The `.dart` files under `fullapp/dsl/pages` and `fullapp/dsl/components` of `dir`, by path from `dir`.
pub fn dart_files_on_disk(dir: &Path) -> Vec<PathBuf> {
    let mut out = vec![];
    for sub in ["pages", "components"] {
        let rel = Path::new(DIR).join(sub);
        for e in std::fs::read_dir(dir.join(&rel)).into_iter().flatten().flatten() {
            let name = e.file_name();
            if Path::new(&name).extension().is_some_and(|x| x == "dart") && e.path().is_file() {
                out.push(rel.join(name));
            }
        }
    }
    out.sort();
    out
}

/// Write the Dart workspace of `p` in `dir` (the agent's folder): every file as `files` says (a file already right is
/// left alone), and the `.dart` files of pages and components that are no longer in the project removed.
pub fn write_files(dir: &Path, p: &Project) -> std::io::Result<()> {
    let wanted = files(p);
    for (rel, text) in &wanted {
        write_if_changed(&dir.join(rel), text)?;
    }
    for rel in dart_files_on_disk(dir) {
        if !wanted.contains_key(&rel) {
            std::fs::remove_file(dir.join(rel))?;
        }
    }
    Ok(())
}

/// Bring the Dart files up to date after the project went from `before` to `after` during a turn (an MCP tool, an
/// applied Dart file): a file the agent hasn't touched (it is still `before`'s text) follows the project, one it is
/// editing stays as it is. The files in `force` (the ones just applied) are rewritten as FullApp writes them, with
/// the ids new widgets were given.
pub fn refresh(dir: &Path, before: &Project, after: &Project, force: &[PathBuf]) -> std::io::Result<()> {
    let (old, new) = (files(before), files(after));
    let untouched = |rel: &Path| {
        let disk = std::fs::read_to_string(dir.join(rel)).ok();
        disk.is_none() || disk.as_deref() == old.get(rel).map(String::as_str) || force.iter().any(|f| f == rel)
    };
    for rel in old.keys() {
        if !new.contains_key(rel) && untouched(rel) && dir.join(rel).exists() {
            std::fs::remove_file(dir.join(rel))?;
        }
    }
    for (rel, text) in &new {
        if old.get(rel) != Some(text) || force.iter().any(|f| f == rel) {
            if untouched(rel) {
                write_if_changed(&dir.join(rel), text)?;
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- reading the files back

/// A Dart text read against a project: the command that puts it in.
pub struct Read {
    pub command: Command,
    /// `page HomePage (id 12)`.
    pub what: String,
    /// The id of the page or component it puts in.
    pub id: u64,
    pub warnings: Vec<String>,
    /// Whether it changes the project: a file as FullApp wrote it reads back as the page it was written from.
    pub changed: bool,
}

/// A page or component of the project by name (any case) or id: whether it is a page, and its id.
pub fn find(p: &Project, key: &str) -> Option<(bool, u64)> {
    let id: Option<u64> = key.trim().parse().ok();
    let key = key.trim();
    p.pages.iter().find(|x| x.name.eq_ignore_ascii_case(key) || Some(x.id) == id).map(|x| (true, x.id))
        .or_else(|| p.components.iter().find(|x| x.name.eq_ignore_ascii_case(key) || Some(x.id) == id).map(|x| (false, x.id)))
}

/// The Dart text of a page or component (by name or id).
pub fn text_of(p: &Project, key: &str) -> Option<String> {
    match find(p, key)? {
        (true, id) => p.pages.iter().find(|x| x.id == id).map(|pg| page_to_dart(p, pg)),
        (false, id) => p.components.iter().find(|x| x.id == id).map(|c| component_to_dart(p, c)),
    }
}

/// A widget of a page or component (`key`: its name or id) by id, or by its name: the owner (whether a page, its
/// id) and the widget's id.
pub fn find_widget(p: &Project, key: &str, widget: &str) -> Result<(bool, u64, u64), String> {
    let (is_page, owner) = find(p, key).ok_or_else(|| format!("no page or component named {key}"))?;
    let root = match is_page {
        true => p.pages.iter().find(|x| x.id == owner).map(|x| &x.root),
        false => p.components.iter().find(|x| x.id == owner).map(|x| &x.root),
    }.ok_or_else(|| format!("no page or component named {key}"))?;
    let widget = widget.trim();
    let mut found = None;
    root.walk(&mut |n| if found.is_none() && (widget.parse() == Ok(n.id) || (!n.name.is_empty() && n.name == widget)) { found = Some(n.id) });
    found.map(|id| (is_page, owner, id)).ok_or_else(|| format!("no widget {widget} in {key} (its widgets and their ids: get_page_dart with outline: true)"))
}

/// One widget of a page or component as Dart (`get_page_dart(page, widget)`).
pub fn widget_text_of(p: &Project, key: &str, widget: &str) -> Result<String, String> {
    let (is_page, owner, id) = find_widget(p, key, widget)?;
    let (what, root) = match is_page {
        true => p.pages.iter().find(|x| x.id == owner).map(|x| (format!("page \"{}\"", x.name), &x.root)),
        false => p.components.iter().find(|x| x.id == owner).map(|x| (format!("component \"{}\"", x.name), &x.root)),
    }.ok_or("gone")?;
    let node = root.find(id).ok_or("gone")?;
    Ok(super::widget_to_dart(p, &what, node, is_page && id == root.id))
}

/// The widget tree of a page or component, one line per widget (kind, id, name, text): where to find the widget to
/// read with `get_page_dart(page, widget)`.
pub fn outline_of(p: &Project, key: &str) -> Option<String> {
    let (is_page, owner) = find(p, key)?;
    let (what, root) = match is_page {
        true => p.pages.iter().find(|x| x.id == owner).map(|x| (format!("Page {} (id {})", x.name, x.id), &x.root))?,
        false => p.components.iter().find(|x| x.id == owner).map(|x| (format!("Component {} (id {})", x.name, x.id), &x.root))?,
    };
    let mut out = format!("{what}: its widgets (kind #id (name) \"text\"); get_page_dart with widget: <id> gives one as Dart.\n");
    crate::ai::mcp_tools::outline(root, 0, &mut out);
    Some(out)
}

/// `read` for one widget's Dart (`widget_to_dart`, edited): the page or component `target` with that widget replaced.
pub fn read_widget(p: &Project, text: &str, target: &str, widget: &str) -> Result<Read, Vec<DslError>> {
    crate::core::model::bump_ids(p);
    let at = |e: String| vec![DslError { line: 1, column: 1, widget: None, message: e }];
    let (is_page, owner, id) = find_widget(p, target, widget).map_err(at)?;
    if is_page {
        let mut page = p.pages.iter().find(|x| x.id == owner).cloned().ok_or_else(|| at("gone".into()))?;
        let (root, warnings) = super::widget_from_dart(text, p, owner, &page.root, id, true)?;
        let changed = root != page.root;
        page.root = root;
        Ok(Read { what: format!("page {} (id {})", page.name, page.id), id: page.id, command: Command::PutPage { replaces: Some(owner), page }, warnings, changed })
    } else {
        let mut component = p.components.iter().find(|x| x.id == owner).cloned().ok_or_else(|| at("gone".into()))?;
        let (root, warnings) = super::widget_from_dart(text, p, owner, &component.root, id, false)?;
        let changed = root != component.root;
        component.root = root;
        Ok(Read { what: format!("component {} (id {})", component.name, component.id), id: component.id, command: Command::PutComponent { replaces: Some(owner), component }, warnings, changed })
    }
}

/// Read a Dart text against `p`. What it replaces: `target` (a page or component by name or id, as the MCP tool is
/// told) when given; else the page (or component, for `Component(…)`) with the id it declares, else the one with its
/// name; else it is new. The page replaced keeps its id.
pub fn read(p: &Project, text: &str, target: Option<&str>) -> Result<Read, Vec<DslError>> {
    // New widgets get ids above every id of the project (a command-line run or the MCP server starts counting at 1).
    crate::core::model::bump_ids(p);
    let (constructor, id, name) = super::peek(text).unwrap_or_default();
    let (is_page, current) = match target.and_then(|t| find(p, t)) {
        Some((is_page, id)) => (is_page, Some(id)),
        None => {
            let is_page = constructor != "Component";
            let items: Vec<(u64, &str)> = match is_page {
                true => p.pages.iter().map(|x| (x.id, x.name.as_str())).collect(),
                false => p.components.iter().map(|x| (x.id, x.name.as_str())).collect(),
            };
            let by_id = id.filter(|id| *id != 0 && items.iter().any(|(x, _)| x == id));
            let by_name = || name.as_deref().and_then(|n| items.iter().find(|(_, x)| x.eq_ignore_ascii_case(n.trim())).map(|(x, _)| *x));
            (is_page, by_id.or_else(by_name))
        }
    };
    if is_page {
        let (mut page, mut warnings) = page_from_dart(text, p, current)?;
        if let Some(cur) = current.filter(|cur| *cur != page.id) {
            warnings.push(format!("Page: it replaces the page with id {cur} and keeps that id (the file says {})", page.id));
            page.id = cur;
        }
        let changed = p.pages.iter().find(|x| Some(x.id) == current).is_none_or(|x| *x != page);
        Ok(Read { what: format!("page {} (id {})", page.name, page.id), id: page.id, command: Command::PutPage { replaces: current, page }, warnings, changed })
    } else {
        let (mut component, mut warnings) = component_from_dart(text, p, current)?;
        if let Some(cur) = current.filter(|cur| *cur != component.id) {
            warnings.push(format!("Component: it replaces the component with id {cur} and keeps that id (the file says {})", component.id));
            component.id = cur;
        }
        let changed = p.components.iter().find(|x| Some(x.id) == current).is_none_or(|x| *x != component);
        Ok(Read { what: format!("component {} (id {})", component.name, component.id), id: component.id, command: Command::PutComponent { replaces: current, component }, warnings, changed })
    }
}

/// The folder holding the project.json the Dart files of `target` belong to: the nearest one up from it (a
/// `project.json`, or the agent's folder's `fullapp/project.json`), else the one of the folder the command runs in
/// (`cwd`): a scratch file anywhere is checked against the agent's project.
pub fn project_folder(target: &Path, cwd: &Path) -> Option<PathBuf> {
    let start = if target.is_dir() { target.to_path_buf() } else { target.parent().map(Path::to_path_buf).unwrap_or_default() };
    let start = if start.as_os_str().is_empty() { cwd.to_path_buf() } else if start.is_absolute() { start } else { cwd.join(start) };
    let here = |a: &Path| [a.to_path_buf(), a.join(crate::brand::AGENT_DIR)].into_iter().find(|f| f.join("project.json").is_file());
    start.ancestors().find_map(here).or_else(|| cwd.ancestors().find_map(here))
}

/// The `.dart` files of `target`: itself, or those in the folder and below it, in order.
pub fn dart_files(target: &Path) -> Vec<PathBuf> {
    fn walk(d: &Path, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "dart") {
                out.push(p);
            }
        }
    }
    let mut out = vec![];
    match target.is_dir() {
        true => walk(target, &mut out),
        false => out.push(target.to_path_buf()),
    }
    out.sort();
    out
}

/// A line of a message about `file`: `file:8:7: …` for a place in it, else `file: …`; the message alone without a file
/// (the MCP tool's text).
pub fn at(file: &str, message: &str) -> String {
    match (file.is_empty(), message.starts_with(|c: char| c.is_ascii_digit())) {
        (true, _) => message.to_string(),
        (false, true) => format!("{file}:{message}"),
        (false, false) => format!("{file}: {message}"),
    }
}

/// A Dart text to put into the project (`put`).
pub struct Source {
    /// Where it comes from, said before each message about it (a file); empty for the MCP tool's text.
    pub shown: String,
    /// The text, or why it can't be read.
    pub text: Result<String, String>,
    /// What it replaces (`read`'s target); None: the page or component it declares.
    pub target: Option<String>,
    /// The text is only this widget of `target` (its id or name), with its children (`read_widget`).
    pub widget: Option<String>,
}

/// One text put in (`put`).
pub struct PutItem {
    /// Its index in the sources.
    pub source: usize,
    /// `page HomePage (id 12)`.
    pub what: String,
    pub id: u64,
    pub changed: bool,
    /// What the command said (`Replaced page HomePage (id 12)`); empty when unchanged.
    pub message: String,
}

/// What putting Dart texts into a project gives: the project before and after, and whether it may be written.
pub struct Put {
    pub start: Project,
    pub project: Project,
    /// The problems in the Dart, each said where it is: while there is one, nothing is checked further.
    pub dart_errors: Vec<String>,
    pub warnings: Vec<String>,
    pub items: Vec<PutItem>,
    /// Whether the project made may be written: no problem in the Dart and no error of the project that isn't in
    /// known-issues.txt (`ai_builder::project_report`).
    pub ok: bool,
    /// The project's report (`project_report`: OK or each new error with its page and widget, warnings, known
    /// issues apart); empty when the Dart has problems.
    pub report: String,
}
