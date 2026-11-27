# module/build/src/render/layout/hint.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use super::geom::{Constraints, Size};`

```text
The builder's hint in an empty widget ("Example ↓ Column", "Top Start … Bottom End"…: the editor's own aid,
conception § 3.19), a leaf whose size is the renderer's (`Renderer::hint_size`, the text of the hint measured with
the painter's fonts at the canvas's zoom). The measurer is the renderer of the frame being drawn, lent for the
duration of a layout (`with_measurer`); without one (diagnostics, tests) a hint is empty.
```
