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
fn module_file(src: &Path, path: &[&str]) -> Option<PathBuf> {
    (1..=path.len()).rev().find_map(|n| {
        let base = path[..n].iter().collect::<PathBuf>();
        [src.join(&base).with_extension("rs"), src.join(&base).join("mod.rs")].into_iter().find(|f| f.is_file())
    })
}

fn uses_egui(text: &str) -> bool {
    code(text).split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == "egui")
}

#[test]
fn the_model_names_no_module_that_draws() {
    let src = crate::repo::root().join("module/build/src");
    let mut problems = vec![];
    for file in model_files(&src) {
        let text = std::fs::read_to_string(&file).unwrap();
        if uses_egui(&text) { problems.push(format!("{} uses egui", file.display())); }
        let body = code(&text);
        let mut named: Vec<Vec<&str>> = vec![];
        for (i, _) in body.match_indices("crate::") {
            let path: Vec<&str> = body[i + 7..].split("::").map(|s| s.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap_or(""))
                .take_while(|s| s.chars().next().is_some_and(|c| c.is_ascii_lowercase())).collect();
            if !path.is_empty() && !path.starts_with(&["core", "model"]) && !named.contains(&path) { named.push(path); }
        }
        for path in named {
            match module_file(&src, &path) {
                Some(f) if uses_egui(&std::fs::read_to_string(&f).unwrap()) => {
                    problems.push(format!("{} names crate::{}, whose file {} uses egui", file.display(), path.join("::"), f.display()));
                }
                Some(_) => {}
                None => problems.push(format!("{} names crate::{}, not found", file.display(), path.join("::"))),
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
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
    let src = crate::repo::root().join("module/build/src");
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

const EXPORT_AND_DRAWING: &[&str] = &["action", "core::bindings", "editor::code::custom", "editor::property::form_validation", "editor::property::icon_picker", "editor::property::inspector", "run::local_backend", "render::media", "setting", "editor::data::variable_sources"];

fn declaration_files(src: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(src.join("widget")).unwrap().flatten().map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs") && !p.to_string_lossy().ends_with("_tests.rs")).collect();
    out.sort();
    out
}

#[test]
fn the_declarations_of_the_widgets_draw_nothing() {
    let src = crate::repo::root().join("module/build/src");
    let mut problems = vec![];
    for file in declaration_files(&src) {
        let text = std::fs::read_to_string(&file).unwrap();
        if uses_egui(&text) { problems.push(format!("{} uses egui", file.display())); }
        let body = code(&text);
        if body.contains("widget::ui::") || body.contains("super::ui::") { problems.push(format!("{} names the drawing of the widgets", file.display())); }
        let mut named: Vec<String> = vec![];
        for (i, _) in body.match_indices("crate::") {
            let path: Vec<&str> = body[i + 7..].split("::").map(|s| s.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap_or(""))
                .take_while(|s| s.chars().next().is_some_and(|c| c.is_ascii_lowercase())).collect();
            let module = path.join("::");
            let exempt = |m: &str| module == m || module.starts_with(&format!("{m}::"));
            if module.is_empty() || named.contains(&module) || exempt("core::model") || exempt("widget") || EXPORT_AND_DRAWING.iter().any(|m| exempt(m)) { continue; }
            named.push(module);
        }
        for module in named {
            match module_file(&src, &module.split("::").collect::<Vec<_>>()) {
                Some(f) if uses_egui(&std::fs::read_to_string(&f).unwrap()) => problems.push(format!("{} names crate::{module}, whose file {} draws", file.display(), f.display())),
                Some(_) => {}
                None => problems.push(format!("{} names crate::{module}, not found", file.display())),
            }
        }
    }
    let ui = src.join("widget").join("ui");
    for file in std::fs::read_dir(&ui).unwrap().flatten().map(|e| e.path()) {
        let name = file.file_name().unwrap().to_string_lossy().to_string();
        let declared = src.join("widget").join(&name);
        if name != "mod.rs" && declared.is_file() && !uses_egui(&std::fs::read_to_string(&file).unwrap()) && !std::fs::read_to_string(&file).unwrap().contains("WidgetUi") {
            problems.push(format!("{} draws nothing: its code belongs with {}", file.display(), declared.display()));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn every_module_named_as_both_export_and_drawing_still_draws() {
    let src = crate::repo::root().join("module/build/src");
    for module in EXPORT_AND_DRAWING {
        let f = module_file(&src, &module.split("::").collect::<Vec<_>>()).unwrap_or_else(|| panic!("crate::{module} not found"));
        assert!(uses_egui(&std::fs::read_to_string(&f).unwrap()), "crate::{module} no longer draws: take it out of EXPORT_AND_DRAWING");
    }
}
