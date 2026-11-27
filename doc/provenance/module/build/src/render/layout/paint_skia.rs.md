# module/build/src/render/layout/paint_skia.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 68 — `fn moved(m: [f64; 9], r: Rect) -> Rect {`

```text
The bounding box of `r` moved by `m` (row-major 3 × 3).
```

## ligne 310 — `fn sk_matrix(m: [f64; 9]) -> Matrix {`

```text
A row-major 3 × 3 matrix as Skia's.
```

## ligne 783 — `pub fn layer(ops: &[Op], before: &[Op], painter: &egui::Painter, origin: egui::Pos2, s: f32) -> bool {`

```text
Draws a layer (`ops` from its push to its pop) with Skia into a texture, laid on the screen's pixels; false when
Skia can't draw one of its ops (the egui backend then captures it).
```
