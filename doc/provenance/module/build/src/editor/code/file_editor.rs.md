# module/build/src/editor/code/file_editor.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::{studio::*, export::codegen::CodeFile, core::model::Project};`

```text
File Explorer's persistent file settings and the inline source workspace.
Original file-variable rules: 0x192fb00 -> 0x1644ec / 0xbb8cf0.
Placeholder recognition: 0x1931010. XML hook validation: 0x1930738.
Full-file structure checks remain local export safeguards; see MECHANICS.md.
```

## ligne 16 — `pub(crate) const FILE_SURFACE: egui::Color32 = egui::Color32::from_rgb(22, 24, 27);`

```text
Sampled from the supplied File Explorer capture (picture-4.png).
```

## ligne 59 — `pub fn folder_tree(&self) -> Vec<(usize, usize)> {`

```text
The folders in the explorer's order, each with its depth: a folder, then the folders inside it, by name whatever
the case as FlutterFlow 7.2.44 lists them (« components, CustomCode, pages », « main, OnBoard, Settings »). A
folder whose parent is gone sits at the root.
```

## ligne 124 — `pub unlocked: bool,`

```text
Original FFCustomFile Boolean field 3 (0x25b72d8).
```

## ligne 146 — `pub action_search: [String; 2],`

```text
Each original action chooser starts with an empty search (0x2340258).
```

## ligne 168 — `pub struct Section { pub kind: &'static str, pub title: &'static str, pub empty: &'static str, pub help: &'sta…`

```text
One section of a file's settings in the original (rubriques20261114/orig/03-custom-code):
kind stored on its entries, title, empty text, help, add dialog's title and its example.
```

## ligne 368 — `pub fn audit_state(app: &mut FlowApp, name: &str) {`

```text
Audit states (panel_parity::FILE_STATES): what the original's capture showed open.
```

## ligne 489 — `fn variable_camel_case(name: &str) -> String {`

```text
ReCase's original word splitting (0xecfb0) and camel joining (0x1645a4).
File names still pass the shared ASCII identifier validator afterwards.
```

## ligne 513 — `fn variable_name_error(name: &str) -> Option<&'static str> {`

```text
0x192fb00 checks equality to ReCase.camelCase before 0xbb8cf0.
```

## ligne 535 — `fn xml_body_error(body: &str) -> Option<String> {`

```text
0x1930738 parses a nonempty fragment inside <xml>...</xml>.
roxmltree requires the Android namespace to be bound in this wrapper.
```

## ligne 617 — `let custom = settings.source.as_deref().filter(|s| settings.unlocked && !s.trim().is_empty());`

```text
0x2d34d8..0x2d35a4: use the saved nonblank custom main section
only when unlocked. Imports and the generated app classes remain.
```

## ligne 652 — `fn toggle_lock(project: &Project, path: &str, settings: &mut FileSettings) {`

```text
0x25b8608 snapshots generated code on unlock; 0x25b7e40 clears it on lock.
```

## ligne 1003 — `fn reorder_action(names: &mut Vec<String>, old: usize, new: usize) {`

```text
Original 0x25de1b0 inserts before removing the old slot. `new` is a
pre-removal insertion boundary, including the boundary after the last item.
```

## ligne 1013 — `let add=heading(ui,title,"Add custom action");`

```text
orig/03-custom-code/05-initial-plus: the + reads "Add custom action".
```

## ligne 1018 — `egui::Popup::menu(&add).align(egui::RectAlign::LEFT_START).gap(12.0).close_behavior(egui::PopupCloseBehavior::…`

```text
To the left of its +, tall (orig/03-custom-code/05-initial-plus).
```

## ligne 1091 — `let description=match path.rsplit('/').next().unwrap_or(path) {`

```text
Recovered per-file explanations from 0x25d7184, PP+0x14aca8..0x14ad08.
```

## ligne 1104 — `for section in sections(path) {`

```text
Each section: its title with +, its entries (or the empty text) and its help
(orig/03-custom-code: Activity tags, Properties, Proguard rules, Dependencies...).
```

## ligne 1142 — `if heading(ui,"Variables","Add variable").clicked(){`

```text
Variables: "+" adds a "New variable" card (trash, fold) with Name and Value ⚙ ("Unset"),
the value from a Constant or an Environment Value (orig/03-custom-code/09, 10).
```

## ligne 1194 — `let popup_id = egui::Popup::default_response_id(&gear);`

```text
"Set Variable · Type: String" with its search and the sources (orig/03-custom-code/10).
```

## ligne 1197 — `egui::Popup::menu(&gear).align(egui::RectAlign::LEFT_START).gap(75.0).close_behavior(egui::PopupCloseBehavior:…`

```text
To the left of the panel, beside the ⚙ (orig/03-custom-code/10-value-gear).
```

## ligne 1280 — `let plain=crate::editor::data::sources::is_server(&editor.project.custom_code[index]) || editor.project.custom…`

```text
Cloud functions keep the source editor; functions, actions and widgets the original's
workspace (orig/08-custom-items).
A code file (classes, helpers) has no definition: the source editor.
```

## ligne 1307 — `let icon=|ui:&mut Ui,glyph:&str,on:bool,tip:&str|ui.add_sized([26.0,32.0],egui::Button::new(RichText::new(glyp…`

```text
orig/03-custom-code/13..15: references, Manage Project Dependencies, Open in VS Code.
```

## ligne 1311 — `let (rect,vs)=ui.allocate_exact_size(egui::vec2(26.0,32.0),egui::Sense::click());`

```text
The VS Code mark (not in Lucide), drawn as the capture shows it.
```

## ligne 1319 — `let enabled=saved!=draft.settings;`

```text
The supplied main.dart capture shows Save inactive for
an unchanged file. Keep it available after a failed write.
Active as soon as something changed (the original's capture); a Save with
problems lists them instead of saving.
```

## ligne 1328 — `if saved!=draft.settings && ui.add(egui::Button::new("Cancel").min_size(egui::vec2(62.0,32.0)).stroke(egui::St…`

```text
Cancel while there are changes: asks to discard them (orig/03-custom-code/28).
```

## ligne 1405 — `ui.add(egui::Label::new(if locking {`

```text
Original confirmation messages, 0x25b7ec4 / PP+0x179fb8..0x179ff8.
```

## ligne 1421 — `if let Some((dialog_path,kind,mut name,mut body))=editor.file_editor.dialog.clone().filter(|d|d.0==path) {`

```text
"Add activity tag" / "Add property"...: Property name, the snippet with its example, Cancel / Save
(orig/03-custom-code/21..50).
```

## ligne 1465 — `if editor.file_editor.discard_prompt {`

```text
"Discard current changes to custom code?" Cancel / Yes (orig/03-custom-code/19, 28).
```
