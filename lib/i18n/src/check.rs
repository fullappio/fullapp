use crate::{Catalog, Language, COMMON};
use fluent_bundle::FluentResource;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub fn messages(source: &str) -> BTreeMap<String, BTreeSet<String>> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in source.lines() {
        if line.trim_start().starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let starts_key = line.chars().next().is_some_and(|c| c.is_ascii_alphabetic());
        if starts_key {
            if let Some((key, _)) = line.split_once('=') {
                let key = key.trim().to_string();
                out.entry(key.clone()).or_default();
                current = Some(key);
            }
        } else if line.starts_with('-') {
            current = None;
        }
        let Some(key) = &current else { continue };
        let mut rest = line;
        while let Some(at) = rest.find('$') {
            let name: String = rest[at + 1..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect();
            if !name.is_empty() {
                out.get_mut(key).expect("current key").insert(name);
            }
            rest = &rest[at + 1..];
        }
    }
    out
}

pub fn problems(catalog: &Catalog) -> Vec<String> {
    let mut found = Vec::new();
    let sets: Vec<(Language, BTreeMap<String, BTreeSet<String>>)> = Language::ALL.iter().map(|language| (*language, messages(catalog.source(*language)))).collect();
    for (language, _) in &sets {
        if let Err((_, errors)) = FluentResource::try_new(catalog.source(*language).to_string()) {
            found.push(format!("{} ({}): {} syntax errors: {errors:?}", catalog.name, language.code(), errors.len()));
        }
    }
    let (reference_language, reference) = &sets[0];
    for (language, keys) in &sets[1..] {
        for (key, variables) in reference {
            match keys.get(key) {
                None => found.push(format!("{} ({}): missing {key}", catalog.name, language.code())),
                Some(other) if other != variables => {
                    found.push(format!("{} ({}): {key} takes {other:?}, {} takes {variables:?}", catalog.name, language.code(), reference_language.code()))
                }
                _ => {}
            }
        }
        for key in keys.keys().filter(|key| !reference.contains_key(*key)) {
            found.push(format!("{} ({}): {key} is not in {}", catalog.name, language.code(), reference_language.code()));
        }
    }
    for (language, keys) in &sets {
        for key in keys.keys() {
            if !catalog.has(*language, key) {
                found.push(format!("{} ({}): {key} has no value", catalog.name, language.code()));
            }
        }
    }
    found
}

fn sources(dir: &Path) -> Vec<(PathBuf, String)> {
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
                    out.push((path, without_tests(&text)));
                }
            }
        }
    }
    out
}

fn literal_at(code: &str, open: usize) -> Option<(String, usize)> {
    let bytes = code.as_bytes();
    if bytes.get(open) != Some(&b'"') {
        return None;
    }
    let mut out = String::new();
    let mut i = open + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => {
                i += 2;
            }
            b'"' => return Some((out, i + 1)),
            _ => {
                let c = code[i..].chars().next()?;
                out.push(c);
                i += c.len_utf8();
            }
        }
    }
    None
}

pub fn used_keys(dir: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (path, code) in sources(dir) {
        let mut from = 0;
        while let Some(at) = code[from..].find("t!(") {
            let start = from + at;
            let before = code[..start].chars().next_back();
            from = start + 3;
            if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
                continue;
            }
            let open = from + code[from..].len() - code[from..].trim_start().len();
            if let Some((key, _)) = literal_at(&code, open) {
                let line = code[..start].lines().count();
                out.push((format!("{}:{line}", path.display()), key));
            }
        }
    }
    out
}

pub fn unknown_keys(catalog: &Catalog, dir: &Path) -> Vec<String> {
    used_keys(dir)
        .into_iter()
        .filter(|(_, key)| !catalog.has(Language::English, key) && !COMMON.has(Language::English, key))
        .map(|(at, key)| format!("{at}: {key}"))
        .collect()
}

const LABEL_CALLS: [&str; 24] = [
    "label(", "button(", "text(", "text_at(", "heading(", "small_button(", "selectable_value(", "selectable_label(",
    "colored_label(", "on_hover_text(", "hint_text(", "RichText::new(", "show_toast(", "show_toast_kind(", "toast(",
    "tooltip_under(", "pointer_tip(", "tool_button(", "hover_tip(", "WidgetInfo::labeled(", "WidgetInfo::selected(",
    "switch_line(", "section(", "field_label(",
];

const TRANSPARENT: [&str; 6] = ["format!(", "unwrap_or(", "String::from(", "Some(", "concat!(", "into("];

fn wordy(text: &str) -> bool {
    if text.contains('_') && text.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.') {
        return false;
    }
    let chars: Vec<char> = text.chars().collect();
    chars.windows(2).any(|pair| pair[0].is_ascii_alphabetic() && pair[1].is_ascii_alphabetic() && (pair[0].is_ascii_lowercase() || pair[1].is_ascii_lowercase()))
}

fn arguments_end(code: &str, open: usize) -> usize {
    let bytes = code.as_bytes();
    let mut depth = 0usize;
    let mut i = open;
    while i < bytes.len() {
        match bytes[i] {
            b'(' => depth += 1,
            b')' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return i;
                }
            }
            b'"' => {
                if let Some((_, end)) = literal_at(code, i) {
                    i = end;
                    continue;
                }
            }
            _ => {}
        }
        i += 1;
    }
    bytes.len()
}

pub fn hardcoded_labels(dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for (path, code) in sources(dir) {
        for call in LABEL_CALLS {
            let mut from = 0;
            while let Some(at) = code[from..].find(call) {
                let start = from + at;
                from = start + call.len();
                let before = code[..start].chars().next_back();
                if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') || (!call.contains("::") && code[..start].ends_with("::")) {
                    continue;
                }
                let open = start + call.len() - 1;
                let end = arguments_end(&code, open);
                let mut i = open + 1;
                let mut calls: Vec<usize> = Vec::new();
                while i < end {
                    let byte = code.as_bytes()[i];
                    if byte == b'(' {
                        calls.push(i);
                    } else if byte == b')' {
                        calls.pop();
                    }
                    if byte == b'"' {
                        let Some((text, after)) = literal_at(&code, i) else { break };
                        let lead = code[..i].trim_end();
                        let keyed = ["t!(", "ff(", "Id::new(", "with(", "salt(", "id(", "push_id(", "Name("].iter().any(|k| lead.ends_with(k));
                        let direct = calls.last().is_none_or(|inner| TRANSPARENT.iter().any(|wrapper| code[..=*inner].ends_with(wrapper)));
                        if wordy(&text) && !keyed && direct {
                            let line = code[..start].lines().count();
                            found.push(format!("{}:{line}: {call}… \"{text}\"", path.display()));
                        }
                        i = after;
                    } else {
                        i += 1;
                    }
                }
            }
        }
    }
    found.sort();
    found.dedup();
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
