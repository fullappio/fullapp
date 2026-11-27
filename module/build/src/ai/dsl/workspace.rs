use super::{component_from_dart, component_to_dart, page_from_dart, page_to_dart, DslError};
use crate::core::commands::Command;
use crate::core::model::Project;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const DIR: &str = "fullapp/dsl";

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

fn stems(items: &[(u64, &str)], what: &str) -> Vec<String> {
    let base: Vec<String> = items.iter().map(|(_, n)| snake(n)).collect();
    items.iter().zip(&base).map(|((id, _), b)| {
        match (b.is_empty(), base.iter().filter(|x| *x == b).count() > 1) {
            (true, _) => format!("{what}_{id}"),
            (false, true) => format!("{b}_{id}"),
            (false, false) => b.clone(),
        }
    }).collect()
}

pub fn files(p: &Project) -> BTreeMap<PathBuf, String> {
    let mut out = BTreeMap::new();
    out.insert(Path::new(DIR).join("README.md"), super::README.to_string());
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

pub fn file_of(p: &Project, id: u64) -> Option<PathBuf> {
    let pages: Vec<(u64, &str)> = p.pages.iter().map(|pg| (pg.id, pg.name.as_str())).collect();
    if let Some(i) = pages.iter().position(|(x, _)| *x == id) {
        return Some(Path::new(DIR).join("pages").join(format!("{}.dart", stems(&pages, "page")[i])));
    }
    let components: Vec<(u64, &str)> = p.components.iter().map(|c| (c.id, c.name.as_str())).collect();
    let i = components.iter().position(|(x, _)| *x == id)?;
    Some(Path::new(DIR).join("components").join(format!("{}.dart", stems(&components, "component")[i])))
}

fn write_if_changed(path: &Path, text: &str) -> std::io::Result<()> {
    if std::fs::read_to_string(path).is_ok_and(|old| old == text) {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, text)
}

fn dart_files_on_disk(dir: &Path) -> Vec<PathBuf> {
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

pub struct Read {
    pub command: Command,
    pub what: String,
    pub id: u64,
    pub warnings: Vec<String>,
    pub changed: bool,
}

pub fn find(p: &Project, key: &str) -> Option<(bool, u64)> {
    let id: Option<u64> = key.trim().parse().ok();
    let key = key.trim();
    p.pages.iter().find(|x| x.name.eq_ignore_ascii_case(key) || Some(x.id) == id).map(|x| (true, x.id))
        .or_else(|| p.components.iter().find(|x| x.name.eq_ignore_ascii_case(key) || Some(x.id) == id).map(|x| (false, x.id)))
}

pub fn text_of(p: &Project, key: &str) -> Option<String> {
    match find(p, key)? {
        (true, id) => p.pages.iter().find(|x| x.id == id).map(|pg| page_to_dart(p, pg)),
        (false, id) => p.components.iter().find(|x| x.id == id).map(|c| component_to_dart(p, c)),
    }
}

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

pub fn widget_text_of(p: &Project, key: &str, widget: &str) -> Result<String, String> {
    let (is_page, owner, id) = find_widget(p, key, widget)?;
    let (what, root) = match is_page {
        true => p.pages.iter().find(|x| x.id == owner).map(|x| (format!("page \"{}\"", x.name), &x.root)),
        false => p.components.iter().find(|x| x.id == owner).map(|x| (format!("component \"{}\"", x.name), &x.root)),
    }.ok_or("gone")?;
    let node = root.find(id).ok_or("gone")?;
    Ok(super::widget_to_dart(p, &what, node, is_page && id == root.id))
}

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

fn read_widget(p: &Project, text: &str, target: &str, widget: &str) -> Result<Read, Vec<DslError>> {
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

pub fn read(p: &Project, text: &str, target: Option<&str>) -> Result<Read, Vec<DslError>> {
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

fn project_folder(target: &Path, cwd: &Path) -> Option<PathBuf> {
    let start = if target.is_dir() { target.to_path_buf() } else { target.parent().map(Path::to_path_buf).unwrap_or_default() };
    let start = if start.as_os_str().is_empty() { cwd.to_path_buf() } else if start.is_absolute() { start } else { cwd.join(start) };
    let here = |a: &Path| [a.to_path_buf(), a.join(crate::brand::AGENT_DIR)].into_iter().find(|f| f.join("project.json").is_file());
    start.ancestors().find_map(here).or_else(|| cwd.ancestors().find_map(here))
}

fn dart_files(target: &Path) -> Vec<PathBuf> {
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

fn at(file: &str, message: &str) -> String {
    match (file.is_empty(), message.starts_with(|c: char| c.is_ascii_digit())) {
        (true, _) => message.to_string(),
        (false, true) => format!("{file}:{message}"),
        (false, false) => format!("{file}: {message}"),
    }
}

pub struct Source {
    pub shown: String,
    pub text: Result<String, String>,
    pub target: Option<String>,
    pub widget: Option<String>,
}

pub struct PutItem {
    pub source: usize,
    pub what: String,
    pub id: u64,
    pub changed: bool,
    pub message: String,
}

pub struct Put {
    pub start: Project,
    pub project: Project,
    pub dart_errors: Vec<String>,
    pub warnings: Vec<String>,
    pub items: Vec<PutItem>,
    pub ok: bool,
    pub report: String,
}

pub fn put(folder: &Path, sources: &[Source]) -> Result<Put, String> {
    let project_file = folder.join("project.json");
    let text = std::fs::read_to_string(&project_file).unwrap_or_default();
    let base = crate::core::model::project_from_json(&text).map_err(|e| format!("{} can't be read: {e}", project_file.display()))?;
    crate::core::model::bump_ids(&base);
    let (start, unknown) = crate::ai::builder::load_agent_project_checked(&text, &base)?;
    let mut p = start.clone();
    let (mut dart_errors, mut warnings, mut items) = (vec![], vec![], Vec::<PutItem>::new());
    for (i, src) in sources.iter().enumerate() {
        let shown = src.shown.as_str();
        let dart = match &src.text {
            Ok(t) => t,
            Err(e) => {
                dart_errors.push(at(shown, &format!("can't be read: {e}")));
                continue;
            }
        };
        let read = match (&src.widget, &src.target) {
            (Some(w), Some(t)) => read_widget(&p, dart, t, w),
            (Some(_), None) => Err(vec![DslError { line: 1, column: 1, widget: None, message: "a widget's Dart needs its page (page: its name or id)".into() }]),
            (None, _) => read(&p, dart, src.target.as_deref()),
        };
        match read {
            Err(es) => dart_errors.extend(es.iter().map(|e| at(shown, &e.to_string()))),
            Ok(r) => {
                if let Some(other) = items.iter().find(|it| it.id == r.id) {
                    dart_errors.push(at(shown, &format!("{} is also in {}: keep one file for it", r.what, sources[other.source].shown)));
                    continue;
                }
                warnings.extend(r.warnings.iter().map(|w| at(shown, w)));
                let mut message = String::new();
                if r.changed {
                    match crate::core::commands::apply(&mut p, r.command) {
                        Ok(m) => message = m,
                        Err(e) => dart_errors.push(at(shown, &e)),
                    }
                }
                items.push(PutItem { source: i, what: r.what, id: r.id, changed: r.changed, message });
            }
        }
    }
    let (ok, report) = match dart_errors.is_empty() {
        true => crate::ai::builder::project_report(&p, unknown, &folder.join(crate::ai::builder::KNOWN_ISSUES_FILE)),
        false => (false, String::new()),
    };
    Ok(Put { start, project: p, dart_errors, warnings, items, ok, report })
}

pub fn check(target: &Path, apply: bool) -> (bool, String) {
    check_in(target, apply, &std::env::current_dir().unwrap_or_default())
}

pub fn check_in(target: &Path, apply: bool, cwd: &Path) -> (bool, String) {
    let Some(folder) = project_folder(target, cwd) else {
        return (false, format!("ERROR: no project.json found next to {} or in the folder the command runs in (the Dart files are in fullapp/dsl/, next to fullapp/project.json)", target.display()));
    };
    let project_file = folder.join("project.json");
    let files = dart_files(target);
    if files.is_empty() {
        return (false, format!("ERROR: no .dart file in {}", target.display()));
    }
    let sources: Vec<Source> = files.iter().map(|f| Source { shown: f.display().to_string(), text: std::fs::read_to_string(f).map_err(|e| e.to_string()), target: None, widget: None }).collect();
    let Put { start, project: p, dart_errors: errors, warnings, items, ok, report } = match put(&folder, &sources) {
        Ok(put) => put,
        Err(e) => return (false, format!("ERROR: {e}")),
    };
    if !errors.is_empty() {
        let n = errors.len();
        return (false, format!("ERROR: {n} problem{} in the Dart file{}, nothing was {}:\n{}", if n == 1 { "" } else { "s" }, if files.len() == 1 { "" } else { "s" }, if apply { "applied" } else { "checked further" }, errors.join("\n")));
    }
    let mut lines: Vec<String> = items.iter().filter(|it| it.changed).map(|it| format!("{}: {}, changed", sources[it.source].shown, it.what)).collect();
    let unchanged = items.iter().filter(|it| !it.changed).count();
    let changed: Vec<(u64, &PathBuf)> = items.iter().filter(|it| it.changed).map(|it| (it.id, &files[it.source])).collect();
    if unchanged > 0 {
        lines.push(format!("{unchanged} file{} unchanged", if unchanged == 1 { "" } else { "s" }));
    }
    let mut out = lines.join("\n");
    if !warnings.is_empty() {
        out.push_str(&format!("\nWarnings (Dart, not blocking):\n{}", warnings.iter().map(|w| format!("- {w}")).collect::<Vec<_>>().join("\n")));
    }
    out.push('\n');
    out.push_str(&report);
    match (ok, apply) {
        (false, true) => out.push_str("\nNothing was written: fix the errors above, then apply again."),
        (false, false) => {}
        (true, false) => out.push_str(&format!("\nChecked only, nothing was written. Apply it with --apply-dart {}", target.display())),
        (true, true) if changed.is_empty() => out.push_str("\nNothing to apply: the files are the project as it is."),
        (true, true) => {
            if let Err(e) = std::fs::write(&project_file, crate::core::model::project_to_json(&p)) {
                return (false, format!("{out}\nERROR: {} can't be written: {e}", project_file.display()));
            }
            out.push_str(&format!("\nApplied to {}: FullApp brings it into the builder (merged with the person's changes).", project_file.display()));
            let agent_dir = folder.parent().unwrap_or(Path::new("."));
            if agent_dir.join(DIR).is_dir() {
                let dsl = std::fs::canonicalize(agent_dir.join(DIR)).ok();
                let mut force = vec![];
                for (id, f) in &changed {
                    let Some(rel) = file_of(&p, *id) else { continue };
                    let (here, there) = (std::fs::canonicalize(f).ok(), std::fs::canonicalize(agent_dir.join(&rel)).ok());
                    if here != there && here.as_ref().zip(dsl.as_ref()).is_some_and(|(h, d)| h.starts_with(d)) {
                        let _ = std::fs::remove_file(f);
                        out.push_str(&format!("\n{} is now {}", f.display(), agent_dir.join(&rel).display()));
                    }
                    force.push(rel);
                }
                let _ = refresh(agent_dir, &start, &p, &force);
                out.push_str("\nThe files applied are rewritten as FullApp reads them: new widgets have their ids.");
            }
        }
    }
    (ok, out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::{Kind, Node, Page};

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("fullapp-dsl-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn tree(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
        fn walk(base: &Path, d: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
            for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(base, &p, out);
                } else {
                    out.insert(p.strip_prefix(base).unwrap().to_path_buf(), std::fs::read(&p).unwrap());
                }
            }
        }
        let mut out = BTreeMap::new();
        walk(dir, &dir.join(DIR), &mut out);
        out
    }

    #[test]
    fn names_become_file_names() {
        assert_eq!(snake("HomePage"), "home_page");
        assert_eq!(snake("My page 2"), "my_page_2");
        assert_eq!(snake("HTMLParser"), "html_parser");
        assert_eq!(snake("Page2"), "page2");
        assert_eq!(snake("  Réglages! "), "r_glages");
        assert_eq!(stems(&[(1, "Home Page"), (2, "HomePage"), (3, "Other"), (4, "???")], "page"), ["home_page_1", "home_page_2", "other", "page_4"]);
    }

    #[test]
    fn the_workspace_is_written_the_same_and_follows_deleted_pages() {
        let dir = scratch("workspace");
        let mut p = crate::core::model::project_from_json(&std::fs::read_to_string(crate::repo::root().join("golden/project/tasks.json")).unwrap()).unwrap();
        crate::ai::builder::write_project_file(&dir, &p).unwrap();
        let first = tree(&dir);
        let names: Vec<String> = first.keys().map(|k| k.display().to_string()).collect();
        assert_eq!(names, ["fullapp/dsl/FORMATS.md", "fullapp/dsl/README.md", "fullapp/dsl/components/component1.dart", "fullapp/dsl/pages/page2.dart", "fullapp/dsl/pages/tasks_page.dart"]);
        assert_eq!(first[Path::new("fullapp/dsl/README.md")], crate::ai::dsl::README.as_bytes());
        assert_eq!(first[Path::new("fullapp/dsl/FORMATS.md")], crate::ai::dsl::formats::all().as_bytes());
        assert!(String::from_utf8_lossy(&first[Path::new("fullapp/dsl/pages/tasks_page.dart")]).starts_with("// FullApp page \"TasksPage\""));
        crate::ai::builder::write_project_file(&dir, &p).unwrap();
        assert!(tree(&dir) == first, "written twice, other bytes");
        std::fs::write(dir.join(DIR).join("pages/notes.txt"), "kept").unwrap();
        p.pages.retain(|pg| pg.name != "Page2");
        crate::ai::builder::write_project_file(&dir, &p).unwrap();
        let after = tree(&dir);
        assert!(!after.contains_key(Path::new("fullapp/dsl/pages/page2.dart")) && after.contains_key(Path::new("fullapp/dsl/pages/tasks_page.dart")));
        assert!(after.contains_key(Path::new("fullapp/dsl/pages/notes.txt")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_refresh_keeps_the_file_being_edited() {
        let dir = scratch("refresh");
        let mut before = Project::blank("Refresh");
        before.pages.push(Page::new("Second"));
        write_files(&dir, &before).unwrap();
        let home = dir.join(file_of(&before, before.pages[0].id).unwrap());
        let second = dir.join(file_of(&before, before.pages[1].id).unwrap());
        std::fs::write(&second, "// being edited").unwrap();
        let mut after = before.clone();
        for pg in &mut after.pages {
            pg.root.children.push(Node::new(Kind::Text));
        }
        after.pages.push(Page::new("Third"));
        refresh(&dir, &before, &after, &[]).unwrap();
        assert_eq!(std::fs::read_to_string(&home).unwrap(), page_to_dart(&after, &after.pages[0]));
        assert_eq!(std::fs::read_to_string(&second).unwrap(), "// being edited");
        assert!(dir.join(file_of(&after, after.pages[2].id).unwrap()).exists());
        refresh(&dir, &before, &after, &[file_of(&after, after.pages[1].id).unwrap()]).unwrap();
        assert_eq!(std::fs::read_to_string(&second).unwrap(), page_to_dart(&after, &after.pages[1]));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn first_text(n: &Node) -> Option<&Node> {
        if n.kind == Kind::Text && !n.props.text().is_empty() {
            return Some(n);
        }
        n.children.iter().find_map(first_text)
    }

    #[test]
    fn an_edited_dart_page_is_checked_applied_and_merged() {
        let dir = scratch("e2e");
        let p = crate::core::model::project_from_json(&std::fs::read_to_string(crate::repo::root().join("golden/project/tasks.json")).unwrap()).unwrap();
        crate::ai::builder::write_project_file(&dir, &p).unwrap();
        let project_file = dir.join(crate::ai::builder::PROJECT_FILE);
        let saved = std::fs::read(&project_file).unwrap();
        let file = dir.join(DIR).join("pages/tasks_page.dart");
        let shown = file.display().to_string();
        let original = std::fs::read_to_string(&file).unwrap();
        let page = p.pages.iter().find(|pg| pg.name == "TasksPage").unwrap();
        let old = first_text(&page.root).expect("a Text on TasksPage");
        let old_arg = format!("Text({}", super::super::string(old.props.text()));
        assert_eq!(original.matches(&old_arg).count(), 1, "{old_arg}");
        let changed = original.replacen(&old_arg, "Text('Changed by the agent'", 1);
        let open = changed.find("    children: [\n").unwrap() + "    children: [\n".len();
        let line = changed[..open].lines().count() + 1;
        let typo = format!("{}      Txt(text: 'Added by the agent'),\n{}", &changed[..open], &changed[open..]);
        std::fs::write(&file, &typo).unwrap();
        for apply in [false, true] {
            let (ok, report) = check(&file, apply);
            assert!(!ok, "{report}");
            assert_eq!(report, format!("ERROR: 1 problem in the Dart file, nothing was {}:\n{shown}:{line}:7: unknown widget Txt; did you mean Text?", if apply { "applied" } else { "checked further" }));
            assert!(std::fs::read(&project_file).unwrap() == saved && std::fs::read_to_string(&file).unwrap() == typo, "something was written");
        }
        let fixed = typo.replace("Txt(", "Text(");
        std::fs::write(&file, &fixed).unwrap();
        let (ok, report) = check(&file, false);
        assert!(ok && report.starts_with(&format!("{shown}: page TasksPage (id {}), changed\nOK: 2 pages,", page.id)) && report.ends_with(&format!("Checked only, nothing was written. Apply it with --apply-dart {shown}")), "{report}");
        assert!(std::fs::read(&project_file).unwrap() == saved, "the check wrote project.json");
        let (ok, report) = check(&file, true);
        assert!(ok && report.contains("Applied to "), "{report}");
        let text = std::fs::read_to_string(&project_file).unwrap();
        assert!(text.contains(&format!("\"format_version\": {}", crate::core::model::PROJECT_FORMAT)) && text.as_bytes() != saved.as_slice());
        let incoming = crate::ai::builder::load_agent_project(&text, &p).unwrap();
        let tasks = incoming.pages.iter().find(|pg| pg.id == page.id).unwrap();
        assert_eq!(tasks.root.find(old.id).unwrap().props.text(), "Changed by the agent");
        let added = &tasks.root.children[0];
        assert!(added.kind == Kind::Text && added.props.text() == "Added by the agent" && added.id != 0);
        assert!(incoming.pages.iter().filter(|pg| pg.id != page.id).eq(p.pages.iter().filter(|pg| pg.id != page.id)), "another page changed");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), page_to_dart(&incoming, tasks));
        assert!(std::fs::read_to_string(&file).unwrap().contains(&format!("Text('Added by the agent', id: {})", added.id)));
        let mut person = p.clone();
        person.pages.iter_mut().find(|pg| pg.name == "Page2").unwrap().name = "Renamed by the person".into();
        let (merged, was_merged) = crate::ai::builder::merge_agent(Some(&p), &person, &incoming).unwrap();
        assert!(was_merged);
        assert!(merged.pages.iter().any(|pg| pg.name == "Renamed by the person"));
        assert_eq!(merged.pages.iter().find(|pg| pg.id == page.id).unwrap(), tasks);
        let (ok, report) = check(&file, true);
        assert!(ok && report.ends_with("Nothing to apply: the files are the project as it is."), "{report}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_new_page_file_is_added_with_the_folder() {
        let dir = scratch("new-page");
        let p = Project::blank("New page");
        crate::ai::builder::write_project_file(&dir, &p).unwrap();
        let dsl = dir.join(DIR);
        std::fs::write(dsl.join("pages/login.dart"), "final loginPage = Page(name: 'LoginPage', root: Column(children: [Text(text: 'Sign in')]));\n").unwrap();
        let (ok, report) = check(&dsl, true);
        assert!(ok, "{report}");
        let q = crate::ai::builder::load_agent_project(&std::fs::read_to_string(dir.join(crate::ai::builder::PROJECT_FILE)).unwrap(), &p).unwrap();
        let login = q.pages.iter().find(|pg| pg.name == "LoginPage").expect("the page is added");
        assert_eq!(login.root.children[0].props.text(), "Sign in");
        assert!(!dsl.join("pages/login.dart").exists() && dsl.join("pages/login_page.dart").exists(), "{report}");
        assert!(report.contains("login.dart is now ") && report.contains("login_page.dart"), "{report}");
        std::fs::copy(dsl.join("pages/login_page.dart"), dsl.join("pages/copy.dart")).unwrap();
        let (ok, report) = check(&dsl, false);
        assert!(!ok && report.contains("login_page.dart: page LoginPage (id ") && report.ends_with("copy.dart: keep one file for it"), "{report}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_scratch_file_is_checked_against_the_agent_s_project() {
        let dir = scratch("scratch-file");
        crate::ai::builder::write_project_file(&dir, &Project::blank("Scratch")).unwrap();
        let saved = std::fs::read(dir.join(crate::ai::builder::PROJECT_FILE)).unwrap();
        let page = "Page(name: 'Try', root: Column(children: [Text(text: 'x')]))";
        std::fs::create_dir_all(dir.join("scratch")).unwrap();
        std::fs::write(dir.join("scratch/try.dart"), page).unwrap();
        let (ok, report) = check_in(&dir.join("scratch/try.dart"), false, Path::new("/"));
        assert!(ok && report.contains(": page Try (id ") && report.contains("Checked only, nothing was written"), "{report}");
        let elsewhere = scratch("scratch-elsewhere");
        std::fs::create_dir_all(&elsewhere).unwrap();
        std::fs::write(elsewhere.join("try.dart"), page.replace("'x'", "x")).unwrap();
        let (ok, report) = check_in(&elsewhere.join("try.dart"), false, &dir);
        assert!(!ok && report.contains("try.dart:1:54: Text (new): x is a Dart variable"), "{report}");
        let (ok, report) = check_in(&elsewhere.join("try.dart"), false, &elsewhere);
        assert!(!ok && report.starts_with("ERROR: no project.json found"), "{report}");
        assert!(std::fs::read(dir.join(crate::ai::builder::PROJECT_FILE)).unwrap() == saved, "a check wrote the project");
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&elsewhere);
    }

    #[test]
    fn new_widgets_never_take_an_id_of_the_project() {
        let mut p = Project::blank("Ids");
        p.pages[0].root.children = (0..5000).map(|_| Node::new(Kind::Text)).collect();
        let first = crate::core::model::new_id() + 1;
        let mut ids = std::collections::HashSet::new();
        for (i, n) in p.pages[0].root.children.iter_mut().enumerate() {
            n.id = first + i as u64;
            ids.insert(n.id);
        }
        let r = read(&p, "Page(name: 'Other', root: Column(children: [Text(text: 'New')]))", None).unwrap();
        let Command::PutPage { page, .. } = r.command else { panic!("a page") };
        assert!(!ids.contains(&page.root.id) && !ids.contains(&page.root.children[0].id) && !ids.contains(&page.id));
    }
}
