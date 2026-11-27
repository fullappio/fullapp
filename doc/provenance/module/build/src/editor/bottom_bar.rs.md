# module/build/src/editor/bottom_bar.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::{Editing, LeftTab};`

```text
The bottom bar's environment menu and its Issues and Suggestions panels, as FlutterFlow Studio 7.2.44 draws them
(evidence/settings-parite-20261121/flutterflow/07-barre-du-bas/01-barre).

- The environment button opens « ENVIRONMENT »: the environments of Settings › Dev Environments
  (crate::setting::project_setup::environment::page::environments), the active one checked, then « Manage environments », which opens that
  page. Choosing one makes it the project's active environment (`Project::current_env`), the one the page shows and
  the export writes in lib/environment_values.dart.
- The issues indicator: « No issues » with a green check, else the warnings and the errors with their counts (the
  original shows « Warnings » without its count at zero: FullApp says « 0 Warnings »). A click opens « Issues N »:
  tabs Warnings / Errors, each problem its source in bold and its message (crate::core::diagnostics::entry), the empty
  states of each tab. A click on a problem opens its place (the settings page of a settings problem, the widget,
  the custom code's line) and closes the panel.
```

## ligne 159 — `if let Some(level) = ctx.data(|d| d.get_temp::<u8>(Id::new("review_issues_open"))) {`

```text
Review aid (`--issues-open errors|warnings`): the list shown open in a screenshot.
```
