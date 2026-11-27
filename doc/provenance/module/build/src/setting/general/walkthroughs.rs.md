# module/build/src/setting/general/walkthroughs.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::{FlowApp, LeftTab};`

```text
GENERAL › Walkthroughs as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/
01-general/04-walkthroughs): the list (search, « Create New », the empty state or one row per walkthrough) and the
walkthrough editor inside the page's card: the breadcrumb, « Create walkthrough » with its issues badge and Start
preview, Name / Description / Page, the steps (name and description pop-up, Disabled, the target widget picked
in the preview, the content component, alignments, focus shape, overlay colour), and the Preview with its zoom,
device, rotation and dark-mode controls.

Walkthroughs are kept in `project.settings["walk.tours"]` (settings_visual::Tour); their exported code is
action_exports_files::walkthroughs_file (tutorial_coach_mark), started by the Start Walkthrough action.
```
