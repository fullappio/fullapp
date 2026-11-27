# module/build/src/gate/panel_parity.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::{FlowApp, LeftTab};`

```text
Named states for the left/right panel parity pass (`--audit <dir> --panel-parity-only`): each
one sets the rebuild up and scripts real clicks, hovers and typing, so its screenshot shows the
same moment as the original's capture in evidence/original-screens20261114/panels/.
```

## ligne 74 — `for (name, _) in FILE_STATES { v.push((name, LeftTab::Pages)); }`

```text
Custom Code files (evidence/rubriques20261114/orig/03-custom-code) and the page's State
Management tab (orig/02-page-tabs).
```

## ligne 81 — `for name in ACTION_STATES.iter().map(|(n, _)| *n) { v.push((name, LeftTab::Pages)); }`

```text
The page's Actions tab (orig/04-actions): Action Blocks, + Add Action, each category open,
the trigger menu and Action 1's ⋮.
```

## ligne 84 — `for (name, _) in BACKEND_STATES { v.push((name, LeftTab::Pages)); }`

```text
The page's Backend Query window (orig/05-backend): its type menu, then each type.
```

## ligne 86 — `for name in ANIM_STATES { v.push((name, LeftTab::Pages)); }`

```text
A Container's Animations tab (orig/06-animations).
```

## ligne 88 — `for name in PROP_STATES { v.push((name, LeftTab::Pages)); }`

```text
A Container in a ListView, its properties scrolled page by page (orig/07-properties).
```

## ligne 98 — `pub const ANIM_STATES: &[&str] = &[`

```text
The Animations states, each matching one capture of the original (orig/06-animations).
```

## ligne 107 — `pub const PROP_STATES: &[&str] = &["R-prop-container-0", "R-prop-container-1", "R-prop-container-2", "R-prop-c…`

```text
The Container's properties, scrolled 880 pixels at a time like the original's captures.
```

## ligne 128 — `ctx.data_mut(|d| d.insert_temp(egui::Id::new("audit_right_scroll"), page * if name.contains("docs") { 800.0 } …`

```text
The original's captures scrolled 22 lines (880 px) for the properties, 20 (800 px) for the docs.
```

## ligne 164 — `"R-anim-add-existing" => {`

```text
A page-load Fade, then the 11 copied effects added folded after it (orig/11-add-existing/06).
```

## ligne 215 — `pub const CUSTOM_STATES: &[(&str, &str)] = &[`

```text
Opens the state's file in the Custom Code scope and, once the panel supports it, what the
original showed open on it (a chooser, an add dialog, a new variable, the discard prompt).
A new custom function, action or widget open in the code editor (orig/08-custom-items).
```

## ligne 245 — `pub const RIGHT_WIDGETS: &[(&str, &str)] = &[`

```text
Right-panel states: one widget of each kind captured in the original's test page
(evidence/original-screens20261114/right/), selected inside a Column with the Properties tab open.
```

## ligne 272 — `if RIGHT_WIDGETS.iter().any(|(n, _)| *n == name) && std::env::var("FULLAPP_PARITY_LIVE").is_ok() { app.right_p…`

```text
The original's widget captures (right/live/*-0.png, 1500x1346) had its right panel
starting at x 1188: 318 px with this panel's margins.
```

## ligne 293 — `if kind == Kind::RiveAnimation { crate::render::rive::file::load_now(&crate::editor::property::widget_specs::t…`

```text
The Rive panel lists what it reads in the file: read it before the screenshot.
```
