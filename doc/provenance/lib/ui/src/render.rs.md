# lib/ui/src/render.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 57 — `let q = p + egui::vec2(1.0e-3, 1.7e-3);`

```text
A pixel centre on an edge two triangles share must be drawn once, as a GPU's
fill rule does; nudging the sample off the edge picks exactly one of them
(otherwise translucent rounded fills got a dark doubled rim in captures).
```
