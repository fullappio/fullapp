# module/build/src/setting/app_setting/library/mod.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::FlowApp;`

```text
APP SETTINGS › Publish as Library as FlutterFlow Studio 7.2.44 draws it, measured on its captures
(evidence/settings-parite-20261121/flutterflow/03-app-settings/06-publish-as-library, 1600×1000): the New Version
card (Version x.y.z, its proposal and Refresh, Description, Commit Changes and Publish), the Library Values card
(the values each project using the library sets: name, type, default value, nullable) and its « Add Library Value »
dialog (src/library_page_dialog.rs).

The settings are the project's (`project.settings`): `lib.version`, `lib.description`, `lib.values` (rows: name,
type, default, nullable, data type or enum, the Action's parameters as JSON). The versions published are
crate::setting::project_setup::dependency::model's (`lib.published` and each version's content), which the projects depending on the
library read (Project Dependencies). In the exported code the values are the class `LibraryValues`
(lib/library_values.dart) and the version is the pubspec's.
```

## ligne 34 — `const ACCENT_PRESSED: Color32 = Color32::from_rgb(0x3B, 0x2C, 0xA9);`

```text
Colours sampled on the captures.
```

## ligne 146 — `pub fn name_error(name: &str, others: &[&str]) -> Option<String> {`

```text
The name check of the « Add Library Value » dialog (its messages, captures 19 and 28), then FullApp's own rules of a
Dart name (a reserved word, a name another value has).
```

## ligne 420 — `struct Columns { name: f32, ty: f32, default: f32, default_end: f32, nullable: f32, actions_end: f32 }`

```text
The table's columns from the card's inside edge: Name, Data Type, Default Value, Nullable, Actions (captures 29-36).
```
