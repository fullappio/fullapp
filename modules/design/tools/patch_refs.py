#!/usr/bin/env python3
"""One-off edit (2026-11-19): reference pictures attached on the home page travel with the
plan, page and style-proposal requests."""
import os

APP = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')


def edit(rel, pairs):
    p = os.path.join(APP, rel)
    s = open(p).read()
    for old, new in pairs:
        if old not in s:
            raise SystemExit('not found in %s: %s' % (rel, old[:70]))
        s = s.replace(old, new, 1)
    open(p, 'w').write(s)


edit('src/ai.rs', [
    ("    Plan { prompt: String, desktop: bool, style: Option<String>, first: Option<String> },",
     "    Plan { prompt: String, desktop: bool, style: Option<String>, first: Option<String>, refs: Vec<std::path::PathBuf> },"),
    ("    Page { idea: String, desktop: bool, app: String, name: String, brief: String, nav: Vec<(String, String)> },",
     "    Page { idea: String, desktop: bool, app: String, name: String, brief: String, nav: Vec<(String, String)>, refs: Vec<std::path::PathBuf> },"),
    ("    Variant { idea: String, desktop: bool, direction: String, theme: crate::theme::Theme, base: Option<Node>, change: Option<String> },",
     "    Variant { idea: String, desktop: bool, direction: String, theme: crate::theme::Theme, base: Option<Node>, change: Option<String>, refs: Vec<std::path::PathBuf> },"),
    ("        Request::Plan { prompt, desktop, style, first } => {", "        Request::Plan { prompt, desktop, style, first, .. } => {"),
    ("        Request::Page { idea, desktop, app, name, brief, nav } => {", "        Request::Page { idea, desktop, app, name, brief, nav, .. } => {"),
    ("        Request::Variant { idea, desktop, direction, theme, base, change } => {", "        Request::Variant { idea, desktop, direction, theme, base, change, .. } => {"),
])
edit('src/ui_explorer.rs', [
    ("theme: v.theme.clone(), base, change };", "theme: v.theme.clone(), base, change, refs: ex.refs.clone() };"),
])
edit('src/tests.rs', [
    ("theme: theme::default_theme(), base: None, change: None };", "theme: theme::default_theme(), base: None, change: None, refs: vec![] };"),
    ("crate::ai::Request::Plan { prompt: \"yoga\".into(), desktop: false, style: None, first: None };",
     "crate::ai::Request::Plan { prompt: \"yoga\".into(), desktop: false, style: None, first: None, refs: vec![] };"),
])
edit('src/app.rs', [
    ("            ai::Request::Plan { prompt: idea.to_string(), desktop, style, first: first_name },",
     "            ai::Request::Plan { prompt: idea.to_string(), desktop, style, first: first_name, refs: refs.clone() },"),
    ("                        ai::Request::Page { idea: idea.clone(), desktop, app: name.clone(), name: sname.clone(), brief, nav: nav.clone() },",
     "                        ai::Request::Page { idea: idea.clone(), desktop, app: name.clone(), name: sname.clone(), brief, nav: nav.clone(), refs: refs.clone() },"),
])
print('ok')
