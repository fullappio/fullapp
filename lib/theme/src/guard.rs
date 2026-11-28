use std::path::{Path, PathBuf};

const CONSTRUCTORS: [&str; 7] = [
    "Color32::from_rgb(",
    "Color32::from_rgba_unmultiplied(",
    "Color32::from_rgba_unmultiplied_const(",
    "Color32::from_rgba_premultiplied(",
    "Color32::from_gray(",
    "Color32::from_black_alpha(",
    "Color32::from_white_alpha(",
];

pub fn sources(dir: &Path) -> Vec<(PathBuf, String)> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        let mut entries: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rs") && path.file_name().is_some_and(|name| name != "tests.rs") {
                if let Ok(text) = std::fs::read_to_string(&path) {
                    let code = without_tests(&text);
                    out.push((path, code));
                }
            }
        }
    }
    out
}

pub fn literal_colours(dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for (path, code) in sources(dir) {
        for (number, line) in code.lines().enumerate() {
            for constructor in CONSTRUCTORS {
                let mut rest = line;
                while let Some(at) = rest.find(constructor) {
                    let after = rest[at + constructor.len()..].trim_start();
                    if after.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                        found.push(format!("{}:{}: {}", path.display(), number + 1, line.trim()));
                    }
                    rest = &rest[at + constructor.len()..];
                }
            }
        }
    }
    found
}

fn without_tests(text: &str) -> String {
    let mut code = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("#[cfg(test)]") {
        code.push_str(&rest[..at]);
        let after = rest[at + "#[cfg(test)]".len()..].trim_start();
        if after.starts_with("mod ") && after.find('{').is_some_and(|brace| after.find(';').is_none_or(|semi| brace < semi)) {
            let open = after.find('{').unwrap_or(0);
            let mut depth = 0usize;
            let mut end = after.len();
            for (i, c) in after.char_indices().skip_while(|(i, _)| *i < open) {
                match c {
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            end = i + 1;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            code.extend(after[..end].chars().filter(|c| *c == '\n'));
            rest = &after[end..];
            continue;
        }
        rest = &rest[at + "#[cfg(test)]".len()..];
    }
    code.push_str(rest);
    code
}
