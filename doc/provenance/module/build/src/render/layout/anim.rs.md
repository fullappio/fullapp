# module/build/src/render/layout/anim.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 218 — `fn at_rest(effect: Effect, original_units: bool, values: &[(&str, &str)]) -> (Paint, Size, Size) {`

```text
The page-load animation of `effect` (its fields set) on a 100 × 50 Container: the paint and size of the top box
of its effects, and the size of the box `getRect` measures (the `KeyedSubtree` under them).
```

## ligne 250 — `fn blur_at_rest() {`

```text
BlurEffect at its end (the panel's 4 × 4): an `ImageFiltered` blur; back at 0 it is disabled.
```

## ligne 263 — `let Paint::ColorMatrix(m) = at_rest(Effect::Tint, true, &[("end", "50"), ("color", "#80FF0000")]).0 else { pan…`

```text
Half strength of 50 %-opaque red, in the original's percent: v = 1 − 0.5 × 128 / 255.
```
