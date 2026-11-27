# module/design/src/render.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 820 — `let (area, range) = if labels.is_empty() {`

```text
a chart with axis labels (the original's line_chart) starts its y axis at 0 and leaves
a quarter of headroom above the highest value, points 12 px in from each side
(measured on the original's capture of "Dossier Patient")
```
