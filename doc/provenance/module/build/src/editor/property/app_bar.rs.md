# module/build/src/editor/property/app_bar.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::core::bindings::BindingDart;`

```text
The page's AppBar as FlutterFlow 7.2.44 shows it once selected in the Widget Tree
(evidence/parite/proprietes/flutterflow/04-appbar): the panel of a widget (head « AppBar », its name, ◇ and the
layout button, the tabs Properties / Actions / Animations, the search), its settings (Visibility › Conditional,
Background Color, Elevation, Show Default Button, AppBar Behavior, Layout Properties, Title Properties, Background
Properties, Additional Flutter Properties), what they show on the canvas and the code they write.

The bar's look stays in `model::AppBar` (fill, elevation, back button, heights, centre title); what this panel adds
is kept in `AppBar::options` (`Options`), absent from a project saved before and from a bar left as it was made.
The title is the bar's Text (crate::editor::property::app_bar_title): it has its own panel.
```
