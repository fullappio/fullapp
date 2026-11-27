use std::path::Path;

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

fn uses_egui(text: &str) -> bool {
    code(text).split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == "egui")
}

#[test]
fn every_drawing_of_a_widget_draws() {
    let root = crate::repo::root();
    let ui = root.join("module/build/src/widget/ui");
    let declarations = root.join("module/build/core/src/widget");
    let mut problems = vec![];
    for file in std::fs::read_dir(&ui).unwrap().flatten().map(|e| e.path()) {
        let name = file.file_name().unwrap().to_string_lossy().to_string();
        if name == "mod.rs" || name.ends_with("_tests.rs") || !Path::new(&declarations.join(&name)).is_file() { continue; }
        let text = std::fs::read_to_string(&file).unwrap();
        if !uses_egui(&text) && !text.contains("WidgetUi") {
            problems.push(format!("{} draws nothing: its code belongs with {}", file.display(), declarations.join(&name).display()));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
