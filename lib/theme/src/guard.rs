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
                    let code = text.split("#[cfg(test)]").next().unwrap_or_default().to_string();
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
