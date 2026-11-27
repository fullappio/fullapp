# module/build/src/render/layout/paint.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use super::build::{BuildCx, Special};`

```text
The paint step (conception § 3.7): the laid-out tree becomes a display list in dp (`display_list`), which a
backend draws; the egui backend (`paint_egui`) scales it by the zoom around the screen origin, a part a widget
draws itself (`Op::Widget`) by the widget. The `Placed` of each node (selection, drop, handles, scroll) come from
the boxes, never from a measure made again at paint.

What egui can't draw — a transform, a rounded or oval clip, an opacity layer, a shader mask — is a *layer*: the
ops from its push to its pop are rasterized together by Skia (`paint_skia`, Flutter's own painter: the same
anti-aliased clips, `saveLayer` opacity, blurred shadows) into a texture drawn by egui. An op inside a layer that
only egui draws (a widget's own painting, a hint, a glyph without its font) is first painted by egui and its
shapes tessellated into an `Op::Meshes` (`substitute`), which Skia draws as vertices with egui's font atlas and
textures: the layer's blur, mask or opacity then applies to it exactly. A `BackdropFilter` (`Op::BackdropPush`)
is drawn the same way, over the ops painted before it. Only a layer Skia can't draw at all (a texture Skia
doesn't know) falls back to egui: its shapes clipped and transformed vertex by vertex (`capture`).
```

## ligne 46 — `PerspectivePush([f64; 9]),`

```text
A `TransformLayer` with depth (a flip, a tilt): the row-major 3 × 3 matrix in the root's dp, around its pivot
([`Transform::effective_projective`]); popped by `TransformPop`.
```

## ligne 81 — `pub struct Meshes {`

```text
egui's triangles for an op (`capture_op`): positions in the root's dp, premultiplied colours, each mesh's texture
(egui's font atlas, a picture's); `hash` fingerprints them.
```

## ligne 394 — `Capture { start: usize, saved: egui::Rect, clip: Option<Vec<egui::Pos2>>, transform: Option<[f32; 9]>, effect:…`

```text
Shapes from `start` (in the painter's layer) to the pop, cut to `clip` (a convex polygon on the screen) and/or
moved by `transform` (a row-major 3 × 3 matrix on the screen, perspective included) once tessellated, changed
by `effect`, then drawn within `saved`.
```

## ligne 401 — `enum Shading {`

```text
What a captured layer does to its tessellated shapes, when Skia can't draw the layer (it holds a widget's own
painting, a picture not decoded yet, a `custom:` icon without its font or a hint): the egui backend's stand-ins
for the layers Skia draws exactly.
```

## ligne 439 — `fn substitute(ops: &[Op], r: &mut Renderer, origin: egui::Pos2) -> Vec<Op> {`

```text
The ops with each one egui draws replaced by what egui draws for it, tessellated (`capture_op`).
```

## ligne 570 — `let saved = r.painter.clip_rect();`

```text
Captured: the shapes inside are cut to the shape once tessellated.
```

## ligne 578 — `let saved = r.painter.clip_rect();`

```text
Captured: the shapes inside are moved once tessellated, and the outside's clip applies after.
```

## ligne 690 — `Op::OverflowBand { rect, axis, amount } if r.preview || r.rt.show_overflows => r.overflow_band(to_screen(*rect…`

```text
The app (the preview, T6) shows Flutter's band in debug; the editor only with Canvas Settings › Show
Overflows (0x1e710e0: « as they will appear in Test Mode »).
```

## ligne 720 — `fn screen_matrix(m: [f64; 9], origin: egui::Pos2, s: f32) -> [f32; 9] {`

```text
A row-major 3 × 3 matrix of the root's dp as one of screen points (`origin + s × p`).
```

## ligne 801 — `let n = 4;`

```text
4 × 4 copies over the box filter of the Gaussian's variance (half-width √3 σ), each with the opacity
that makes 16 of them over each other opaque at 98 %.
```
