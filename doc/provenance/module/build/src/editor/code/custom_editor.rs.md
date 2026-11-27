# module/build/src/editor/code/custom_editor.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::{ACCENT, MUTED, RED};`

```text
A custom function, action or widget open in the code editor, as the original shows it
(evidence/rubriques20261114/orig/08-custom-items): the code tabs (code, Code Copilot or Preview
widget) with the analyzer, restart and format buttons, the line-numbered editor, and on the right
the settings: header icons and Save/Cancel, the name with Duplicate/Delete, the description, the
return value, the options of actions and widgets, and the argument (parameter) cards.
```

## ligne 21 — `pub const FUNCTION_TYPES: &[&str] = &["Integer", "Double", "Boolean", "String", "ImagePath", "VideoPath", "Aud…`

```text
The types a function's return value and arguments offer (orig/08-custom-items/10-12).
```

## ligne 24 — `pub const ACTION_TYPES: &[&str] = &["Integer", "Double", "Boolean", "String", "ImagePath", "VideoPath", "Audio…`

```text
An action's argument types: the function's and Action (orig/08-custom-items/36-38).
```

## ligne 27 — `pub const WIDGET_TYPES: &[&str] = &["Icon", "Integer", "Double", "String", "ImagePath", "VideoPath", "AudioPat…`

```text
A widget's parameter types (orig/08-custom-items/52-54).
```

## ligne 42 — `match label {`

```text
Matched on the original's menus (orig/08-custom-items/10-12, 52-54).
```

## ligne 212 — `let right = Rect::from_min_max(egui::pos2(bounds.right() - 338.0, bounds.top()), bounds.max);`

```text
orig/08-custom-items/03: the settings card 338 wide at the right, the code card 6 apart.
```

## ligne 304 — `let iy = bar.center().y;`

```text
The analyzer's state, restart and format (orig/08-custom-items/15-17); the preview's recompile.
```

## ligne 376 — `let mut close = false;`

```text
orig/09-finish/14: "Duplicate the widget NewCustomWidget?" Cancel | Yes.
```

## ligne 391 — `let shown = if widget { let mut c = saved.name.chars(); c.next().map(|f| f.to_lowercase().collect::<String>() …`

```text
The original names the widget with a lower-case first letter here (orig/08-custom-items/58).
```

## ligne 434 — `egui::ScrollArea::vertical().id_salt("ce-boilerplate-scroll").max_height(450.0).auto_shrink([false, true]).sho…`

```text
A fixed-height box that scrolls (orig/09-finish/10-11).
```

## ligne 473 — `editor.project.scope().custom_code.push(copy);`

```text
The copy joins the list; the editor stays on the original (orig/09-finish/15).
```

## ligne 522 — `fn settings(ui: &mut Ui, draft: &mut Draft, noun: &str, _duplicate: &mut bool) {`

```text
Title, name, description, return value, options and arguments (orig/08-custom-items/03, 27, 46).
```

## ligne 544 — `ui.add_space(if file.category == "Functions" { 14.0 } else { 9.0 });`

```text
Measured on orig/08-custom-items/03, 27, 46: the next row's middle 29 below the box.
```

## ligne 647 — `fn preview_settings(ui: &mut Ui, draft: &mut Draft) {`

```text
The widget preview's values (orig/08-custom-items/48).
```

## ligne 667 — `fn code(ui: &mut Ui, source: &mut String, path: &str, marks: &std::collections::BTreeMap<usize, Vec<String>>, …`

```text
The line-numbered editor, 18 pixels a line (orig/08-custom-items/03). `marks`: the errors by line (1-based), whose
numbers are red and whose code is underlined, listed above the code; `note`: why the check is only partial.
`goto`: the line (from 1) to put the cursor on and scroll to, this frame.
```

## ligne 747 — `fn copilot(ui: &mut Ui, prompt: &mut String, lower: &str, toast: &mut Option<String>) {`

```text
Code Copilot (orig/08-custom-items/19): the assistant, a description to generate from, examples.
```

## ligne 781 — `fn preview(ui: &mut Ui, toast: &mut Option<String>) {`

```text
Preview widget (orig/08-custom-items/48): not compiled yet, a Compile button.
```
