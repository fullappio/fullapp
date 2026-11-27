# module/build/src/render/rive/paint/layout.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use super::*;`

```text
Layout components as rive 0.13.20 places them (rive_core/layout_component.dart, the layout part of
`Artboard.advanceInternal`): each LayoutComponent (the artboard is one) a Yoga node whose style `_syncStyle` sets
from its LayoutComponentStyle, its LayoutComponent children its node's children, the artboard's node laid out in its
width and height (`calculateLayout`, left to right); then each layout's bounds (`updateLayoutBounds`), the size it
gives the texts, images and nested artboards inside it (`propagateSize` → `controlSize`), and its world transform
(its parent's × its position). Yoga is rive_common's own (third_party/rive_yoga, compiled by build.rs), called through
the bindings `layout_engine_ffi.dart` calls.

The layout of a frame runs before its controllers apply: it reads the values of the frame before (the file's at the
first frame). A layout that animates (`animationStyle` custom or inherited, an interpolation other than hold, a
time) moves from its bounds before towards the laid out ones over that time (`_applyInterpolation`), frame by frame
from its start at 0 × 0 in the corner.
```

## ligne 98 — `pub(super) fn place(scene: &Scene, nested_sizes: &HashMap<usize, (f64, f64)>, fonts_ready: bool) -> Placed {`

```text
The layout pass of an artboard's scene (its values those the layout reads), with its mounted nested artboards'
sizes (`originalArtboardWidth` / `Height`).
`fonts_ready` false: `Text._defaultFont` (static) isn't set yet — the first layout pass of an app, before any text
updated — and a text measures 0 × 0; the shaping that sets it marks the layout dirty again for the next frame.
```

## ligne 303 — `fn intrinsic_size(&self, c: usize, min: (f64, f64), max: (f64, f64), nested_sizes: &HashMap<usize, (f64, f64)>…`

```text
`computeIntrinsicSize` of a Sizable: a text measured (`_measure`), an image or nested artboard by its scale.
```
