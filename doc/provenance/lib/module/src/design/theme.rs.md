# lib/module/src/design/theme.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 75 — `pub const RADII: &[(&str, f32)] = &[`

```text
The corner scale at the Corner Radius slider's base position (0.25, "Subtle"); the slider
multiplies it by 4 × its value (measured: 0.125 → 0, 1, 2, 4, 6, 8, 12; 0.5 → 0, 4, 8, 16,
24, 32, 48; "full" stays 9999).
```

## ligne 191 — `pub const SPACING_BASE: &[(&str, f32)] = SPACING;`

```text
The base scales the theme sliders multiply (measured on the original, MECHANICS.md §17).
```

## ligne 194 — `pub fn step_label(v: f32, radius: bool) -> &'static str {`

```text
The word the original shows above the Spacing / Corner Radius slider for a value 0..1
(fifths: measured at 0, 0.125 ... 1 on both sliders).
```
