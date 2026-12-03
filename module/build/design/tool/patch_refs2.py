#!/usr/bin/env python3
"""One-off edit (2026-11-19): the app plan carries the home page's reference pictures to every
page request, and the home page keeps the pictures attached with "+"."""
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


edit('src/app.rs', [
    ("    Plan { skeletons: Vec<u64>, first: Option<u64>, idea: String, desktop: bool },",
     "    Plan { skeletons: Vec<u64>, first: Option<u64>, idea: String, desktop: bool, refs: Vec<std::path::PathBuf> },"),
    ("    pub fn start_app_generation(&mut self, idea: &str, desktop: bool, style: Option<String>, first: Option<u64>) {",
     "    pub fn start_app_generation(&mut self, idea: &str, desktop: bool, style: Option<String>, first: Option<u64>, refs: Vec<std::path::PathBuf>) {"),
    ("            AiTarget::Plan { skeletons: ids, first, idea: idea.to_string(), desktop },",
     "            AiTarget::Plan { skeletons: ids, first, idea: idea.to_string(), desktop, refs },"),
    ("            (ai::Reply::Plan { name, style, nav, screens }, AiTarget::Plan { skeletons, first, idea, desktop }) => {",
     "            (ai::Reply::Plan { name, style, nav, screens }, AiTarget::Plan { skeletons, first, idea, desktop, refs }) => {"),
    ("            self.start_app_generation(&text, desktop, None, None);",
     "            let refs = std::mem::take(&mut self.home_attachments);\n            self.start_app_generation(&text, desktop, None, None, refs);"),
    ("    /// the home prompt's mode: 0 Explore Styles, 1 Instant Generation\n    pub home_mode: usize,",
     "    /// the home prompt's mode: 0 Explore Styles, 1 Instant Generation\n    pub home_mode: usize,\n    /// pictures attached to the home prompt with \"+\" (references for the AI)\n    pub home_attachments: Vec<std::path::PathBuf>,\n    /// the file chooser opened by \"Attach image\"\n    pub attach_rx: Option<std::sync::mpsc::Receiver<Vec<std::path::PathBuf>>>,\n    /// thumbnails of the attached pictures\n    pub thumbs: std::collections::HashMap<std::path::PathBuf, egui::TextureHandle>,"),
    ("            explorer: None,\n            home_mode: 0,",
     "            explorer: None,\n            home_mode: 0,\n            home_attachments: Vec::new(),\n            attach_rx: None,\n            thumbs: std::collections::HashMap::new(),"),
])
edit('src/ui_explorer.rs', [
    ("    pub change_text: String,\n}", "    pub change_text: String,\n    /// pictures attached on the home page, shown to the AI with every proposal\n    pub refs: Vec<std::path::PathBuf>,\n}"),
    (", change_for: None, change_text: String::new() };", ", change_for: None, change_text: String::new(), refs: std::mem::take(&mut self.home_attachments) };"),
    ("        let style = Some(v.preset.clone());\n        self.start_app_generation(&ex.idea, ex.desktop, style, Some(fid));",
     "        let style = Some(v.preset.clone());\n        self.start_app_generation(&ex.idea, ex.desktop, style, Some(fid), ex.refs.clone());"),
])
print('ok')
