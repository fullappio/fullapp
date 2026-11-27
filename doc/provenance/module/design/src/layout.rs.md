# module/design/src/layout.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 122 — `let mut widths: Vec<Option<f32>> = kids`

```text
widths as the row will lay them out: fixed and hugging children first, then
the Fill children share what is left (so a grid beside an avatar is measured
at its real width, not the whole row's)
```

## ligne 141 — `let cw = if inner_max.is_finite() { each } else { natural };`

```text
when measured for a hugging parent, a Fill child counts at its natural width
```
