//! A small fuzz of project files (robustness): the test projects of golden/projects/ and the built-in ones, mutated at
//! random with a fixed seed (numbers made extreme, strings odd, fields removed, set to null or to another type, lists
//! cut or repeated), go through what the editor and the agent do with a project outside the canvas: reading it,
//! the diagnostics, the generated code, saving it, the agent's Dart pages read back. A damaged file may be refused
//! with a message; nothing may panic.
//!
//! `FULLAPP_FUZZ_ROUNDS=<n>` runs more mutants per project (10 by default, a short run: 150 was run once without a
//! panic, ~25 min).

use crate::core::model::Project;
use serde_json::Value;
use std::panic::{catch_unwind, AssertUnwindSafe};

thread_local! {
    static QUIET: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The panics this test provokes on purpose are caught and counted, not printed; only on its own thread: replacing
/// the process's panic hook silenced the panics of every other test running meanwhile.
pub(crate) struct QuietPanics;

impl QuietPanics {
    pub(crate) fn here() -> Self {
        static INSTALL: std::sync::Once = std::sync::Once::new();
        INSTALL.call_once(|| {
            let default = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |info| if !QUIET.with(|q| q.get()) { default(info) }));
        });
        QUIET.with(|q| q.set(true));
        QuietPanics
    }
}

impl Drop for QuietPanics {
    fn drop(&mut self) {
        QUIET.with(|q| q.set(false));
    }
}

/// xorshift64*: the same mutants on every run.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

const STRINGS: &[&str] = &["", " ", "é", "{{", "}}", "{{x}}", "'", "\"", "\\", "0", "-1", "99999999999999999999", "1e400", "NaN",
    "a b", "class", "#", "#zzzzzz", "#ff", "\n", "日本語", "😀", "../..", "null", "true", "[", "{", "$", "${x}", "List<", "Fill", "Infinity"];

fn numbers(r: &mut Rng) -> Value {
    match r.below(10) {
        0 => Value::from(-1),
        1 => Value::from(0),
        2 => Value::from(u64::MAX),
        3 => Value::from(i64::MIN),
        4 => Value::from(1e38),
        5 => Value::from(-1e38),
        6 => Value::from(0.5),
        7 => Value::from(4_294_967_296u64),
        8 => Value::from(65536),
        _ => Value::from(1e300),
    }
}

/// Every path in `v` (object keys and list indexes) where a value is.
fn paths(v: &Value, at: &mut Vec<String>, out: &mut Vec<Vec<String>>) {
    out.push(at.clone());
    match v {
        Value::Object(o) => for (k, x) in o {
            at.push(k.clone());
            paths(x, at, out);
            at.pop();
        },
        Value::Array(a) => for (i, x) in a.iter().enumerate() {
            at.push(i.to_string());
            paths(x, at, out);
            at.pop();
        },
        _ => {}
    }
}

fn get_mut<'a>(v: &'a mut Value, path: &[String]) -> Option<&'a mut Value> {
    path.iter().try_fold(v, |v, k| match v {
        Value::Object(o) => o.get_mut(k),
        Value::Array(a) => k.parse::<usize>().ok().and_then(|i| a.get_mut(i)),
        _ => None,
    })
}

/// One mutation at a random place; what was done, for the report.
fn mutate(v: &mut Value, r: &mut Rng) -> String {
    let mut all = vec![];
    paths(v, &mut vec![], &mut all);
    let path = all[r.below(all.len())].clone();
    let at = path.join("/");
    let Some(x) = get_mut(v, &path) else { return String::new() };
    let what = r.below(10);
    match (what, &mut *x) {
        (0 | 1, Value::Number(_)) => { *x = numbers(r); format!("{at} = {x}") }
        (0 | 1, Value::String(_)) => { *x = Value::from(STRINGS[r.below(STRINGS.len())]); format!("{at} = {x}") }
        (2, Value::Object(o)) if !o.is_empty() => {
            let k = o.keys().nth(r.below(o.len())).cloned().unwrap_or_default();
            o.remove(&k);
            format!("{at}/{k} removed")
        }
        (3, Value::Array(a)) if !a.is_empty() => { let n = r.below(a.len()); a.truncate(n); format!("{at} cut to {n}") }
        (4, Value::Array(a)) if !a.is_empty() => { let c = a[r.below(a.len())].clone(); a.push(c); format!("{at} item repeated") }
        (5, _) => { *x = Value::Null; format!("{at} = null") }
        (6, Value::String(_)) => { *x = numbers(r); format!("{at} = {x} (string to number)") }
        (6, Value::Number(_)) => { *x = Value::from(STRINGS[r.below(STRINGS.len())]); format!("{at} = {x} (number to string)") }
        (7, Value::Bool(b)) => { *b = !*b; format!("{at} flipped") }
        (7, Value::Array(a)) if a.len() > 1 => { a.reverse(); format!("{at} reversed") }
        (8, Value::Number(_)) => { *x = numbers(r); format!("{at} = {x}") }
        (8, Value::String(s)) => { s.push_str(STRINGS[r.below(STRINGS.len())]); format!("{at} = {x} (appended)") }
        (9, Value::Object(_) | Value::Array(_)) => { *x = Value::from(STRINGS[r.below(STRINGS.len())]); format!("{at} = {x} (container to string)") }
        _ => { *x = numbers(r); format!("{at} = {x}") }
    }
}

/// What the editor and the agent do with a project outside the canvas.
fn exercise(p: &Project) {
    let _ = crate::core::diagnostics::of_project(p);
    let _ = crate::core::diagnostics::export_groups(p);
    let files = crate::export::codegen::all_files(p);
    assert!(!files.is_empty());
    let saved = crate::core::model::project_to_json(p);
    let again = crate::core::model::project_from_json(&saved).expect("a project the builder saved reads back");
    let _ = crate::export::codegen::all_files(&again);
    for page in &p.pages {
        let text = crate::ai::dsl::page_to_dart(p, page);
        let _ = crate::ai::dsl::page_from_dart(&text, p, Some(page.id));
        let _ = crate::ai::dsl::workspace::outline_of(p, &page.name);
    }
    for c in &p.components {
        let text = crate::ai::dsl::component_to_dart(p, c);
        let _ = crate::ai::dsl::component_from_dart(&text, p, Some(c.id));
    }
}

fn seeds() -> Vec<(String, Value)> {
    let mut out = vec![];
    let dir = crate::repo::root().join("golden/projects");
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
    files.sort();
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        out.push((f.file_name().unwrap().to_string_lossy().into_owned(), serde_json::from_str(&text).unwrap()));
    }
    for (name, p) in [("kitchen_sink", crate::export::codegen::kitchen_sink()), ("custom_sample", crate::editor::code::custom::sample_project()), ("My App", crate::core::model::project_from_template("Travel App", "My App"))] {
        out.push((name.into(), crate::core::model::project_to_value(&p)));
    }
    out
}

/// Runs `rounds` mutants of each seed; the panics, with their seed, mutations and message.
fn fuzz(rounds: usize) -> Vec<String> {
    let mut failures = vec![];
    let _quiet = crate::gate::fuzz_tests::QuietPanics::here();
    for (name, seed) in seeds() {
        let mut r = Rng(0x9E37_79B9_7F4A_7C15 ^ name.len() as u64);
        for round in 0..rounds {
            let mut v = seed.clone();
            let steps: Vec<String> = (0..1 + r.below(3)).map(|_| mutate(&mut v, &mut r)).collect();
            let text = v.to_string();
            let result = catch_unwind(AssertUnwindSafe(|| {
                if let Ok(p) = crate::core::model::project_from_json(&text) {
                    exercise(&p);
                }
            }));
            if let Err(e) = result {
                let msg = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                failures.push(format!("{name} #{round} [{}]: {msg}", steps.join("; ")));
            }
        }
    }
    failures
}

#[test]
fn damaged_project_files_never_panic() {
    let rounds = std::env::var("FULLAPP_FUZZ_ROUNDS").ok().and_then(|n| n.parse().ok()).unwrap_or(10);
    let failures = fuzz(rounds);
    assert!(failures.is_empty(), "{} panics:\n{}", failures.len(), failures.join("\n"));
}

const TOKENS: &[&str] = &["(", ")", "[", "]", "{", "}", "'", "\"", ",", ":", ";", "0x", "0xZZ", "1e999", "-", "--1", "\\", "\\u{", "é", "$", "${", "//", "/*",
    "null", "true", "Text(", "Page(", "id: ", "id: -1", "id: 0", "children: [", "root: ", "18446744073709551616", ".5", "5.", "1.2.3", "'''", "r'", "\n", "\t", "😀", "#", "@", "=>", "?.", "!"];

/// The agent's Dart pages, damaged at random (tokens inserted, characters cut): read back, each is a page or an
/// error with its place, never a panic.
#[test]
fn damaged_dart_pages_never_panic() {
    let rounds = std::env::var("FULLAPP_FUZZ_ROUNDS").ok().and_then(|n| n.parse::<usize>().ok()).unwrap_or(10) * 10;
    let mut failures = vec![];
    let _quiet = crate::gate::fuzz_tests::QuietPanics::here();
    for (name, seed) in seeds() {
        let Ok(p) = crate::core::model::project_from_value(seed) else { continue };
        let texts: Vec<(u64, String)> = p.pages.iter().map(|pg| (pg.id, crate::ai::dsl::page_to_dart(&p, pg)))
            .chain(p.components.iter().map(|c| (c.id, crate::ai::dsl::component_to_dart(&p, c)))).collect();
        let mut r = Rng(0x2545_F491_4F6C_DD1D ^ name.len() as u64);
        for round in 0..rounds {
            let (id, text) = &texts[r.below(texts.len())];
            let mut chars: Vec<char> = text.chars().collect();
            let mut steps = vec![];
            for _ in 0..1 + r.below(3) {
                let at = r.below(chars.len() + 1);
                if r.below(2) == 0 {
                    let t = TOKENS[r.below(TOKENS.len())];
                    chars.splice(at..at, t.chars());
                    steps.push(format!("insert {t:?} at {at}"));
                } else {
                    let end = (at + 1 + r.below(12)).min(chars.len());
                    chars.drain(at.min(end)..end);
                    steps.push(format!("cut {at}..{end}"));
                }
            }
            let damaged: String = chars.into_iter().collect();
            let result = catch_unwind(AssertUnwindSafe(|| {
                let _ = crate::ai::dsl::page_from_dart(&damaged, &p, Some(*id));
                let _ = crate::ai::dsl::component_from_dart(&damaged, &p, Some(*id));
                let _ = crate::ai::dsl::peek(&damaged);
            }));
            if let Err(e) = result {
                let msg = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                failures.push(format!("{name} #{round} [{}]: {msg}", steps.join("; ")));
            }
        }
    }
    assert!(failures.is_empty(), "{} panics:\n{}", failures.len(), failures.join("\n"));
}

const YAML_TOKENS: &[&str] = &[": ", "- ", "\n  ", "\n", "key: ", "inputValue: ", "-1", "1e400", "99999999999999999999", "null", "~", "[]", "{}", "[", "{", "\"",
    "'", "é", "😀", "#", "&a", "*a", "!!int", "type: Column", "type: Unknown", "Scaffold_", "0x", "true", "\t", "---", "|", ">"];

/// A FlutterFlow "Download Project YAMLs" archive damaged at random (the rebuild's own YAML of the test projects, a
/// file cut, tokens inserted, a line dropped): imported, it is a project or an error, never a panic, and the project
/// it gives goes through the rest like any other.
#[test]
fn damaged_flutterflow_archives_never_panic() {
    let rounds = std::env::var("FULLAPP_FUZZ_ROUNDS").ok().and_then(|n| n.parse::<usize>().ok()).unwrap_or(10) * 2;
    let mut failures = vec![];
    let _quiet = crate::gate::fuzz_tests::QuietPanics::here();
    let sources = [crate::export::codegen::kitchen_sink(), crate::core::model::project_from_template("Travel App", "My App"), crate::action::online::sample_project()];
    for (s, source) in sources.iter().enumerate() {
        let files: std::collections::BTreeMap<String, String> = crate::export::project_yaml::files(source).into_iter().collect();
        let names: Vec<String> = files.keys().cloned().collect();
        let mut r = Rng(0xD1B5_4A32_D192_ED03 ^ (s as u64 + 1));
        for round in 0..rounds {
            let mut damaged = files.clone();
            let mut steps = vec![];
            for _ in 0..1 + r.below(4) {
                let name = &names[r.below(names.len())];
                let Some(text) = damaged.get_mut(name) else { continue };
                let mut chars: Vec<char> = text.chars().collect();
                match r.below(4) {
                    0 => {
                        let at = r.below(chars.len() + 1);
                        let t = YAML_TOKENS[r.below(YAML_TOKENS.len())];
                        chars.splice(at..at, t.chars());
                        steps.push(format!("{name}: insert {t:?} at {at}"));
                    }
                    1 => {
                        let at = r.below(chars.len() + 1);
                        chars.truncate(at);
                        steps.push(format!("{name}: cut at {at}"));
                    }
                    2 => {
                        let lines: Vec<&str> = text.lines().collect();
                        let drop = r.below(lines.len().max(1));
                        chars = lines.iter().enumerate().filter(|(i, _)| *i != drop).map(|(_, l)| *l).collect::<Vec<_>>().join("\n").chars().collect();
                        steps.push(format!("{name}: line {drop} dropped"));
                    }
                    _ => {
                        damaged.remove(name);
                        steps.push(format!("{name} removed"));
                        continue;
                    }
                }
                *damaged.get_mut(name).unwrap() = chars.into_iter().collect();
            }
            let result = catch_unwind(AssertUnwindSafe(|| {
                if let Ok((p, _)) = crate::import::flutterflow::project_from_at(&damaged, None) {
                    exercise(&p);
                }
            }));
            if let Err(e) = result {
                let msg = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                failures.push(format!("source {s} #{round} [{}]: {msg}", steps.join("; ")));
            }
        }
    }
    assert!(failures.is_empty(), "{} panics:\n{}", failures.len(), failures.join("\n"));
}

/// The ZIP reader of the FlutterFlow import (its own: offsets read from the file) on archives damaged at random
/// (bytes changed, the file cut): the files it holds, or "This file isn't a ZIP archive.", never a panic.
#[test]
fn damaged_zip_archives_never_panic() {
    let files = crate::export::project_yaml::files(&crate::core::model::project_from_template("Travel App", "Zip"));
    let zip = crate::export::project_yaml::zip(&files);
    assert!(crate::import::flutterflow::unzip(&zip).is_ok());
    let mut r = Rng(0x94D0_49BB_1331_11EB);
    let mut failures = vec![];
    let _quiet = crate::gate::fuzz_tests::QuietPanics::here();
    for round in 0..2000 {
        let mut b = zip.clone();
        let mut steps = vec![];
        for _ in 0..1 + r.below(6) {
            if r.below(8) == 0 {
                let at = r.below(b.len() + 1);
                b.truncate(at);
                steps.push(format!("cut at {at}"));
            } else if !b.is_empty() {
                // Near the end (the directory) as often as anywhere.
                let at = if r.below(2) == 0 { b.len() - 1 - r.below(b.len().min(200)) } else { r.below(b.len()) };
                let v = [0x00, 0xff, 0x7f, 0x80, 0x50, 0x4b, 0x01, 0x02, 0x05, 0x06, 0x08][r.below(11)];
                b[at] = v;
                steps.push(format!("byte {at} = {v:#x}"));
            }
        }
        if let Err(e) = catch_unwind(AssertUnwindSafe(|| { let _ = crate::import::flutterflow::unzip(&b); })) {
            let msg = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
            failures.push(format!("#{round} [{}]: {msg}", steps.join("; ")));
        }
    }
    assert!(failures.is_empty(), "{} panics:\n{}", failures.len(), failures.join("\n"));
}
