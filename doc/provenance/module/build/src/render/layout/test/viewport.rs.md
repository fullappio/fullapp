# module/build/src/render/layout/test/viewport.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 21 — `assert_eq!(t.size(list), Size::new(240.0, 160.0));`

```text
Cross axis: the constraints' maximum; main axis: 10 + 4 × 50 + 5 = 215, at most 160.
```

## ligne 65 — `assert_eq!(t.size(items[0]), Size::new(115.0, 57.5));`

```text
(240 − 10) / 2 = 115 across, 115 / 2 = 57.5 down; three rows: 3 × 61.5 − 4 + 6.
```
