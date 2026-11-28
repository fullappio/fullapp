use std::path::{Path, PathBuf};

fn code(text: &str) -> String {
    let mut out = String::new();
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        let trimmed = line.trim_start();
        if trimmed == "#[cfg(test)]" && lines.peek().is_some_and(|l| l.trim_start().starts_with("mod ") && l.trim_end().ends_with('{')) {
            let mut depth = 0i32;
            for l in lines.by_ref() {
                depth += l.matches('{').count() as i32 - l.matches('}').count() as i32;
                if depth <= 0 { break; }
            }
            continue;
        }
        if trimmed.starts_with("//") { continue; }
        out.push_str(line.split(" // ").next().unwrap_or(line));
        out.push('\n');
    }
    out
}

fn model_files(src: &Path) -> Vec<PathBuf> {
    let mut out = vec![];
    let mut dirs = vec![src.join("core/model")];
    while let Some(dir) = dirs.pop() {
        for e in std::fs::read_dir(&dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() { dirs.push(p) } else if p.extension().is_some_and(|x| x == "rs") && !p.ends_with("layering_tests.rs") { out.push(p) }
        }
    }
    out.sort();
    out
}
fn model_types(src: &Path) -> Vec<String> {
    let mut out = vec![];
    for file in model_files(src) {
        for line in code(&std::fs::read_to_string(&file).unwrap()).lines() {
            let line = line.trim_start();
            for start in ["pub struct ", "pub enum "] {
                if let Some(rest) = line.strip_prefix(start) {
                    let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                    if !name.is_empty() && !out.contains(&name) { out.push(name); }
                }
            }
        }
    }
    out
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() { rust_files(&p, out) } else if p.extension().is_some_and(|x| x == "rs") { out.push(p) }
    }
}

#[test]
fn only_the_model_and_the_registry_give_model_types_methods() {
    let src = crate::repo::root().join("module/build/core/src");
    let types = model_types(&src);
    let registry = src.join("widget").join("mod.rs");
    let mut files = vec![];
    rust_files(&src, &mut files);
    let mut problems = vec![];
    for file in files.iter().filter(|f| !f.starts_with(src.join("core/model")) && **f != registry) {
        let text = code(&std::fs::read_to_string(file).unwrap());
        let local: Vec<String> = text.lines().filter_map(|l| {
            let l = l.trim_start();
            ["pub struct ", "pub enum ", "struct ", "enum ", "pub(crate) struct ", "pub(crate) enum ", "pub(super) struct ", "pub(super) enum "].iter()
                .find_map(|s| l.strip_prefix(s)).map(|r| r.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect())
        }).collect();
        for line in text.lines() {
            let Some(rest) = line.trim_start().strip_prefix("impl ") else { continue };
            if rest.contains(" for ") { continue }
            let name: String = rest.trim_start_matches("crate::core::model::").chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            if types.contains(&name) && !local.contains(&name) {
                problems.push(format!("{} adds methods to the model's {name}: a trait or the model", file.display()));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
