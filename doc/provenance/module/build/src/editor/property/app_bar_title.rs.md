# module/build/src/editor/property/app_bar_title.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::core::model::{AppBar, ColorRef, Kind, Node, Page, Project};`

```text
The AppBar's title as the widget it is in FlutterFlow 7.2.44: a Text, child of the AppBar (the Widget Tree's
« Text » row under « AppBar », its panel « Tт Text » with the ID `Text_…`), with every setting, action, animation
and documentation of a Text (evidence/parite/proprietes/flutterflow/05-text).

The bar keeps it in `AppBar::title_widget`. A bar saved before keeps its title as three fields (`title`,
`title_style`, `text_color`) and the App Bar settings' family and size: it gets its Text, made from them, the first
time the title is selected (`ensure`); until then every reader sees that same Text (`node`). Once the bar has its
Text, the three fields mirror it (`sync`) for what still reads them.
```
