# module/build/src/localization/page.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::localization::{self as l10n, SourceText};`

```text
PROJECT SETUP > Languages as FlutterFlow Studio 7.2.44 lays it out
(evidence/settings-parite-20261121/flutterflow/02-project-setup/03-languages, 1600×1000): "App languages" (the
languages' chips with their padlock and ×, "Add a language", Primary and Display Language), then, once a primary
language is chosen, "Translations": Translate All and Persist Selection (two languages or more), the iOS Permissions
Messages and Preset In-App Messages cards, and one card per page and component whose table has a padlock per text
(its row) and per language (its column, for that section only).

The project keeps it all: `lang.list` (code, name), `lang.default` (primary), `lang.preview` (display),
`lang.persist`, `lang.translations`, `lang.locked` (a language's padlock), `lang.fixed` (a text's padlock, for
each target language) and `lang.section_locked` (scope, language). Translating calls what FullApp already has
(`translation_editor::translate_dialog`), leaving out what is locked; `localization::export_files` writes the .arb
files and the language code of the exported app.
```
