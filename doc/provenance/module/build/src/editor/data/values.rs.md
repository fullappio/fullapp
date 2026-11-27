# module/build/src/editor/data/values.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::*;`

```text
App State and schema field tables aligned with captures 202–206.
```

## ligne 146 — `fn default_cell(ui: &mut Ui, value: &mut Variable, width: f32) {`

```text
An app value's default as the original's App State shows it (the user's VocoStar, FlutterFlow 7.2.44:
evidence/vocostar-panels-20261120/flutterflow/09): a field with its type's icon (# for a number, T for a text, a
calendar for a date) and the type in grey until a value is typed; a list « ≡ List < String > › » and a struct
« + Tap to Edit Fields », opening their value (JSON) in place when clicked.
```

## ligne 275 — `ui.add_sized([default_width - 32.0, 32.0], egui::TextEdit::singleline(&mut value.default));`

```text
The original's data type field stops 38 short of Actions (capture 00-page).
```

## ligne 380 — `let others: Vec<&str> = other_names.iter().map(String::as_str)`

```text
FlutterFlow's check and messages (variableNameValidator, 7.2.41: shots/chasse-bugs/ff/C8): « class »
was taken here ("Enter a valid field name" for less), and its export didn't compile.
```
