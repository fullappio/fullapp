# module/build/src/editor/theme/widgets.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::{studio::*, core::model::*};`

```text
Named widget themes and the visual style editor, following captures 355–356.
```

## ligne 8 — `const KINDS: [Kind; 35] = [Kind::Divider, Kind::VerticalDivider, Kind::Button, Kind::Text, Kind::TextField, Ki…`

```text
The widgets whose name row carries "Save As Theme Widget" on the live captures
(evidence/original-screens20261113/right/head_buttons.json and the panels).
```

## ligne 128 — `if !supports(node.kind) && !matches!(node.kind, Kind::ComponentRef | Kind::CustomWidget) { return; }`

```text
A component's or a custom widget's instance shows it too, unset (04-, 05-…-rightpanel.png), without the head's
Save As Theme Widget.
```

## ligne 133 — `ui.add_space(12.0);`

```text
"Widget Styling" over a full-width outlined button (live captures; 05-text/01: its ink 17 under the search box,
the button 38 under it).
widgets/flutterflow/23-text/01-ajout: the title's ink 25 under the search box, semibold; the button's edge #21252A,
the rule 11 under it.
```
