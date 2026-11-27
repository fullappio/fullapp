# module/build/src/render/layout/tree.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 240 — `pub fn effective_projective(&self, at: Offset, size: super::geom::Size) -> [f64; 9] {`

```text
The whole transform (perspective included) in the coordinates of the box's parent, the box being at `at` with
`size`: the row-major 3 × 3 matrix `T(pivot) · [a c e; b d f; g h 1] · T(−pivot)`.
```

## ligne 295 — `pub fn concat3(m1: [f64; 9], m2: [f64; 9]) -> [f64; 9] {`

```text
`m1 · m2` of row-major 3 × 3 matrices (m2 applied first).
```

## ligne 306 — `pub fn to3(m: [f64; 6]) -> [f64; 9] {`

```text
An affine `[a, b, c, d, e, f]` as a row-major 3 × 3 matrix.
```

## ligne 312 — `pub fn apply3(m: [f64; 9], p: Offset) -> Offset {`

```text
A point moved by a row-major 3 × 3 matrix (divided by its `w`, kept above 0: a point behind the eye lands far).
```

## ligne 396 — `ColorMatrix([f64; 20]),`

```text
`ColorFiltered(colorFilter: ColorFilter.matrix(…))`: the 4 × 5 row-major matrix, the offsets in 0…255 as
Flutter takes them, applied to the subtree's unpremultiplied colours.
```
