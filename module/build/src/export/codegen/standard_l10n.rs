//! The translations of the person's custom code (lot 4d, PLAN_CODE_PROPRE.md phases 4 and 6c).
//!
//! The texts are Flutter's localizations: `flutter gen-l10n` makes `AppLocalizations` from the .arb files
//! (crate::localization::standard_files). The generator says each text by its name
//! (crate::localization::expression): `AppLocalizations.of(context)!.selectLocation`, a text with variables a call,
//! `AppLocalizations.of(context)!.hello(userName)`; the language chosen while the app runs is `AppLanguage`
//! (lib/core/internationalization.dart). The custom code written with FlutterFlow's localizations
//! (`FFLocalizations.of(context).getText('txt_…', …)`, `AppLocalizations.of(context).getText(…)` once
//! `standard::custom_code` renamed it) is said the same way by this step of `standard::finish`, over the person's code
//! only; and every file that reads the texts imports what gen-l10n makes.

use super::standard::{parts, Part};
use super::*;
use std::collections::BTreeMap;

fn ident_char(c: u8) -> bool { c.is_ascii_alphanumeric() || c == b'_' || c == b'$' }

/// The members of FlutterFlow's localizations class that are `AppLanguage`'s in the standard style.
const LANGUAGE_MEMBERS: &[&str] = &["initialize", "localeNotifier", "supportedLocales", "parseLocale", "resolveCode", "storeLocale", "getStoredLocale", "defaultCode"];

/// Where each code character of `src` is (not in a string's text or a comment).
fn code_mask(src: &str) -> Vec<bool> {
    let mut mask = vec![false; src.len()];
    for (range, part) in parts(src) {
        if part == Part::Code { mask[range].iter_mut().for_each(|m| *m = true); }
    }
    mask
}

/// The `)` that closes the `(` at `open`, in code.
fn closing(src: &str, mask: &[bool], open: usize) -> Option<usize> {
    let b = src.as_bytes();
    let mut depth = 0i32;
    for i in open..src.len() {
        if !mask[i] { continue; }
        match b[i] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 { return Some(i); }
            }
            _ => {}
        }
    }
    None
}

/// `src[range]` split at its top-level commas (in code), each part trimmed.
fn split_top(src: &str, mask: &[bool], range: std::ops::Range<usize>, separator: u8) -> Vec<std::ops::Range<usize>> {
    let b = src.as_bytes();
    let mut out = vec![];
    let (mut depth, mut start) = (0i32, range.start);
    for i in range.clone() {
        if !mask[i] { continue; }
        match b[i] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            c if c == separator && depth == 0 => {
                out.push(start..i);
                start = i + 1;
                if separator == b':' { out.push(start..range.end); return trimmed(src, out); }
            }
            _ => {}
        }
    }
    out.push(start..range.end);
    trimmed(src, out)
}

fn trimmed(src: &str, ranges: Vec<std::ops::Range<usize>>) -> Vec<std::ops::Range<usize>> {
    ranges.into_iter().map(|r| {
        let text = &src[r.clone()];
        let start = r.start + (text.len() - text.trim_start().len());
        start..(r.end - (text.len() - text.trim_end().len())).max(start)
    }).filter(|r| !r.is_empty()).collect()
}

/// A simple string literal's text (`'txt_1'`), None for anything else.
fn literal(text: &str) -> Option<String> {
    let inner = text.strip_prefix('\'')?.strip_suffix('\'')?;
    (!inner.contains(['\\', '$', '\''])).then(|| inner.to_string())
}

/// What a text's translation says in the standard style: `AppLocalizations.of(context)!.name`, a call with its
/// variables' values (in its placeholders' order), else (a text the project doesn't have) its fallback.
fn text_call(src: &str, mask: &[bool], context: &str, args: std::ops::Range<usize>, names: &BTreeMap<String, String>, texts: &BTreeMap<String, String>, class: &str) -> Option<String> {
    let parts = split_top(src, mask, args, b',');
    let key = literal(&src[parts.first()?.clone()])?;
    let named = |name: &str| parts.iter().skip(1).find_map(|r| src[r.clone()].strip_prefix(name).and_then(|rest| rest.trim_start().strip_prefix(':')).map(|v| (r.end - v.trim_start().len())..r.end));
    let (Some(name), Some(text)) = (names.get(&key), texts.get(&key)) else {
        return named("fallback").map(|r| src[r].to_string());
    };
    let placeholders = crate::localization::standard_placeholders(text);
    if placeholders.is_empty() { return Some(format!("{class}.of({context})!.{name}")); }
    let map = named("variables")?;
    let map_inner = (map.start + 1)..(map.end - 1);
    let mut values = BTreeMap::new();
    for entry in split_top(src, mask, map_inner, b',') {
        let kv = split_top(src, mask, entry, b':');
        if kv.len() != 2 { continue; }
        let Some(variable) = literal(&src[kv[0].clone()]).or_else(|| crate::localization::variables(&format!("{{{{{}}}}}", src[kv[0].clone()].trim_matches('\''))).into_iter().next()) else { continue };
        values.insert(variable, src[kv[1].clone()].to_string());
    }
    let args: Option<Vec<String>> = placeholders.iter().map(|(variable, _)| values.get(variable).map(|v| simpler_to_string(v))).collect();
    Some(format!("{class}.of({context})!.{name}({})", args?.join(", ")))
}

/// `(user.name).toString()` → `user.name.toString()`: the parentheses only around a name.
fn simpler_to_string(value: &str) -> String {
    if let Some(inner) = value.strip_prefix('(').and_then(|v| v.strip_suffix(").toString()")) {
        if !inner.is_empty() && inner.split('.').all(|w| !w.is_empty() && w.bytes().all(ident_char) && !w.starts_with(|c: char| c.is_ascii_digit())) {
            return format!("{inner}.toString()");
        }
    }
    value.to_string()
}

/// `src` with FlutterFlow's localizations said in the standard style (see the top of this file).
fn rewrite(src: &str, class: &str, names: &BTreeMap<String, String>, texts: &BTreeMap<String, String>) -> String {
    if !src.contains(class) { return src.to_string(); }
    let mask = code_mask(src);
    let b = src.as_bytes();
    let mut out = String::with_capacity(src.len());
    let mut at = 0;
    let mut search = 0;
    while let Some(found) = src[search..].find(class) {
        let i = search + found;
        search = i + class.len();
        if !mask[i] || (i > 0 && (ident_char(b[i - 1]) || b[i - 1] == b'.')) || src[search..].bytes().next().is_some_and(ident_char) { continue; }
        let rest = &src[search..];
        // `AppLocalizations.of(context).getText(…)`, `.languageCode`.
        if let Some(after) = rest.strip_prefix(".of(") {
            let context_len = after.bytes().take_while(|&c| ident_char(c)).count();
            if context_len == 0 || !after[context_len..].starts_with(')') { continue; }
            let context = &after[..context_len];
            let member_at = search + ".of(".len() + context_len + 1;
            if let Some(call) = src[member_at..].strip_prefix(".getText(") {
                let open = member_at + ".getText".len();
                let _ = call;
                let Some(close) = closing(src, &mask, open) else { continue };
                if let Some(text) = text_call(src, &mask, context, open + 1..close, names, texts, class) {
                    out.push_str(&src[at..i]);
                    out.push_str(&text);
                    at = close + 1;
                    search = at;
                }
            } else if src[member_at..].starts_with(".languageCode") && !src[member_at + ".languageCode".len()..].bytes().next().is_some_and(ident_char) {
                out.push_str(&src[at..i]);
                out.push_str(&format!("{class}.of({context})!.localeName"));
                at = member_at + ".languageCode".len();
                search = at;
            }
            continue;
        }
        // The language's own members: `AppLanguage`.
        if let Some(member) = rest.strip_prefix('.') {
            let len = member.bytes().take_while(|&c| ident_char(c)).count();
            if LANGUAGE_MEMBERS.contains(&&member[..len]) {
                out.push_str(&src[at..i]);
                out.push_str("AppLanguage");
                at = search;
            }
        }
    }
    out.push_str(&src[at..]);
    out
}

/// The translations of the custom code, each text by its name and the language's members `AppLanguage`'s; a file that
/// reads the texts imports what gen-l10n makes (a step of `standard::finish`).
pub(crate) fn finish(project: &Project, files: &mut [CodeFile]) {
    let class = Names::STANDARD.localizations;
    let names = crate::localization::standard_names(project);
    let texts: BTreeMap<String, String> = crate::localization::sources(project).into_iter().map(|s| (s.key, s.text)).collect();
    let import = "import '/l10n/app_localizations.dart';\n";
    for file in files.iter_mut().filter(|f| f.path.ends_with(".dart") && f.path.starts_with("lib/")) {
        if file.path.starts_with("lib/custom_code/") { file.text = rewrite(&file.text, class, &names, &texts); }
        let uses = parts(&file.text).into_iter().any(|(r, p)| matches!(p, Part::Code | Part::Interpolation) && file.text[r].contains(&format!("{class}.")));
        if uses && !file.text.contains(import) {
            file.text = match file.text.find("import 'package:flutter/material.dart';\n") {
                Some(i) => format!("{}{import}{}", &file.text[..i], &file.text[i..]),
                None => format!("{import}{}", file.text),
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_said_by_its_name() {
        let names: BTreeMap<String, String> = [("txt_1".into(), "selectLocation".into()), ("txt_2".into(), "helloUser".into())].into();
        let texts: BTreeMap<String, String> = [("txt_1".into(), "Select Location".into()), ("txt_2".into(), "Hello {{user.name}}, {{count}}".into())].into();
        let class = "AppLocalizations";
        let src = "Text(AppLocalizations.of(context).getText('txt_1', fallback: 'Select, Location', variables: {}));\nText(AppLocalizations.of(context).getText('txt_2', fallback: 'Hello ${user.name}', variables: {'count': (n + 1).toString(), 'user.name': (user.name).toString()}));\nText(AppLocalizations.of(context).getText('txt_9', fallback: 'Gone', variables: {}));\nfinal l = AppLocalizations.of(context).languageCode;\nAppLocalizations.localeNotifier.value = AppLocalizations.parseLocale('fr');\n// AppLocalizations.of(context).getText('txt_1')\n";
        assert_eq!(rewrite(src, class, &names, &texts), "Text(AppLocalizations.of(context)!.selectLocation);\nText(AppLocalizations.of(context)!.helloUser((n + 1).toString(), user.name.toString()));\nText('Gone');\nfinal l = AppLocalizations.of(context)!.localeName;\nAppLanguage.localeNotifier.value = AppLanguage.parseLocale('fr');\n// AppLocalizations.of(context).getText('txt_1')\n");
    }
}
