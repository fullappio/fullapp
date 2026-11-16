//! The agent's Dart files (PLAN_MIGRATION.md, phase 6, step 2): every page and component of the project written next
//! to project.json, `flowcraft/dsl/pages/<name>.dart` and `flowcraft/dsl/components/<name>.dart`, with
//! `flowcraft/dsl/README.md` (`dsl::README`). They are written at the start of each turn, the same bytes for the same
//! project, and the files of pages that no longer exist are removed.

use super::{component_to_dart, page_to_dart};
use crate::model::Project;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Where the Dart files are, from the folder the agent works in (next to `ai_builder::PROJECT_FILE`).
pub const DIR: &str = "flowcraft/dsl";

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

/// Every file of the Dart workspace for a project, by path from the agent's folder: the README, then each page's and
/// each component's file.
pub fn files(p: &Project) -> BTreeMap<PathBuf, String> {
    let mut out = BTreeMap::new();
    out.insert(Path::new(DIR).join("README.md"), super::README.to_string());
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

fn write_if_changed(path: &Path, text: &str) -> std::io::Result<()> {
    if std::fs::read_to_string(path).is_ok_and(|old| old == text) {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, text)
}

/// The `.dart` files under `flowcraft/dsl/pages` and `flowcraft/dsl/components` of `dir`, by path from `dir`.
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
/// editing stays as it is. The files in `force` (the ones just applied) are rewritten as FlowCraft writes them, with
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Kind, Node, Page};

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("flowcraft-dsl-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    /// Every file under `dir/flowcraft/dsl`, with its bytes.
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

    /// The workspace of a test project: one file a page and a component, the README; the same bytes written twice;
    /// a deleted page's file removed.
    #[test]
    fn the_workspace_is_written_the_same_and_follows_deleted_pages() {
        let dir = scratch("workspace");
        let mut p = crate::model::project_from_json(&std::fs::read_to_string("golden/projects/tasks.json").unwrap()).unwrap();
        crate::ai_builder::write_project_file(&dir, &p).unwrap();
        let first = tree(&dir);
        let names: Vec<String> = first.keys().map(|k| k.display().to_string()).collect();
        assert_eq!(names, ["flowcraft/dsl/README.md", "flowcraft/dsl/components/component1.dart", "flowcraft/dsl/pages/page2.dart", "flowcraft/dsl/pages/tasks_page.dart"]);
        assert_eq!(first[Path::new("flowcraft/dsl/README.md")], crate::dsl::README.as_bytes());
        assert!(String::from_utf8_lossy(&first[Path::new("flowcraft/dsl/pages/tasks_page.dart")]).starts_with("// FlowCraft page \"TasksPage\""));
        crate::ai_builder::write_project_file(&dir, &p).unwrap();
        assert!(tree(&dir) == first, "written twice, other bytes");
        // A file left by a page that is gone (deleted in the builder, or a file the agent never applied) is removed;
        // other files of the folder are not ours to remove.
        std::fs::write(dir.join(DIR).join("pages/notes.txt"), "kept").unwrap();
        p.pages.retain(|pg| pg.name != "Page2");
        crate::ai_builder::write_project_file(&dir, &p).unwrap();
        let after = tree(&dir);
        assert!(!after.contains_key(Path::new("flowcraft/dsl/pages/page2.dart")) && after.contains_key(Path::new("flowcraft/dsl/pages/tasks_page.dart")));
        assert!(after.contains_key(Path::new("flowcraft/dsl/pages/notes.txt")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// After a change made with the MCP tools, the files the agent hasn't touched follow; the one it is editing stays.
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
        // Forced: the file just applied is written as FlowCraft writes it.
        refresh(&dir, &before, &after, &[file_of(&after, after.pages[1].id).unwrap()]).unwrap();
        assert_eq!(std::fs::read_to_string(&second).unwrap(), page_to_dart(&after, &after.pages[1]));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
