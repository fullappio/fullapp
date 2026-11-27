# module/build/src/editor/property/column_tabs.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::core::bindings::{Binding, Choice, Source};`

```text
The tabs of a widget's panel as FlutterFlow Studio 7.2.44 draws them for a Column (captures 03-column, 89 to 98):
Generate Dynamic Children's form (« Generating Children from Variable »: Variable Name, Max Items, Value, then
Remove | Cancel | Save). The form edits a draft of the generator, written into the widget by Save only.
```

## ligne 65 — `draft.variable.retain(|c| c.is_ascii_alphanumeric() || c == '_');`

```text
Original generator build 0x1f93640: allow [a-zA-Z0-9_].
```
