# module/build/src/editor/property/text_panel.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::core::bindings::{Bindings, Choice};`

```text
The Text widget's panel as FlutterFlow 7.2.44 draws it (evidence/parite/proprietes/flutterflow/05-text): the Text
field above Visibility, then Text Properties (Theme Text Style, Font Family, Font Weight | Styling, Font Size |
Text Color, Line Height | Letter Spacing, Text Align | Max Lines, Shadows, Auto Size, Text Overflow Replacement,
Selectable), Gradient and Animate Changes, with their lists. Measured on the captures (1600 × 1000): content
from x = 1301 to 1577, two columns of 132 twelve apart, fields 32 high.
```

## ligne 313 — `pub(crate) fn switch(ui: &mut Ui, r: Rect, salt: (u64, &str), name: &str, on: &mut bool, enabled: bool) -> boo…`

```text
A switch row: its label at `x`, the 30 × 18 switch at the column's end; greyed and inert when `enabled` is false
(Animate Changes under a gradient or Auto Size, 32 and 36).
```

## ligne 345 — `let start = ui.cursor().top();`

```text
From the first field's top: rows 63 or 64 apart (the captures' own rounding), the align row at 321, Shadows'
title at 371, its cards (191 each, 10 between) then Add Shadow, Auto Size 47 under the button.
```

## ligne 446 — `let n = b.text_shadows.len();`

```text
FlutterFlow's new shadow: Secondary Text, blur 2, offset 2 × 2.
```
