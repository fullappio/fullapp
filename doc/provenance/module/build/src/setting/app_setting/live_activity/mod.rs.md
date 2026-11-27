# module/build/src/setting/app_setting/live_activity/mod.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::FlowApp;`

```text
APP SETTINGS › Live Activities as FlutterFlow Studio 7.2.44 draws it
(evidence/settings-parite-20261121/flutterflow/03-app-settings/03-live-activities, 1600×1000): « Enable Live
Activities », the « What you need » banner, one folding card per activity (its template among four drawn
previews, Name, Android Channel Name, Description, Accent Color with its picker, Icon), the confirmation before a
delete, and the duplicate name warning (also an error of the issues panel, `issues`).

The activities are the project's (`project.settings`: « live_activities.enabled » and the list
« live_activities.list », JSON); turning the switch off puts the defaults back, as the original's « Live
Activity Settings: reset to default ». Their effect on the exported code is in `export` (live_activities_export.rs):
the Dart service that starts, updates and ends a card, the iOS widget extension (ActivityKit) and Android's
ongoing notification. The accent colour picker is in `picker` (live_activities_picker.rs).
```

## ligne 31 — `const BANNER_FILL: Color32 = Color32::from_rgb(0x1B, 0x1D, 0x27);`

```text
Colours sampled on the captures (04-add-live-activity-dialogue, 17-accent-ff0000-entree, 29-hover-corbeille).
```
