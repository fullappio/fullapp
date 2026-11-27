# module/build/src/export/responsive.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::core::model::*;`

```text
Responsive export helper recovered from the original App's template at
0x3d498c0; the generator function itself is unresolved (see MECHANICS.md).
Default thresholds 600/900/1200 still come from official documentation.
```

## ligne 34 — `let (row, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), egui::Sense::hover());`

```text
"Responsive" on the left, four 32×32 device buttons 8 apart ending 5 before the content's edge; on: #23282E edged
#2A2E35, off: the bare grey glyph (03-column/01-panneau-haut, 70-responsive-1-off).
```
