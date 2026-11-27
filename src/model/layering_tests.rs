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
    let mut out = vec![src.join("model.rs")];
    let mut dirs = vec![src.join("model")];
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
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut problems = vec![];
    for file in model_files(&src) {
        let text = std::fs::read_to_string(&file).unwrap();
        if uses_egui(&text) { problems.push(format!("{} uses egui", file.display())); }
        let body = code(&text);
        let mut named: Vec<Vec<&str>> = vec![];
        for (i, _) in body.match_indices("crate::") {
            let path: Vec<&str> = body[i + 7..].split("::").map(|s| s.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap_or(""))
                .take_while(|s| s.chars().next().is_some_and(|c| c.is_ascii_lowercase())).collect();
            if !path.is_empty() && path[0] != "model" && !named.contains(&path) { named.push(path); }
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
