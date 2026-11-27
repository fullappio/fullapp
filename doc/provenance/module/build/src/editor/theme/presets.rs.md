# module/build/src/editor/theme/presets.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::*;`

```text
"Start from..." in the Theme panel (string 0x4296da0): "Explore theme presets" (0x3e81b10)
opens "Preview Theme Colors" with Edit and Explore tabs, "Import from Coolors" (0x41b95a0)
and "Extract from image". The presets, their fonts and colours were read from captures of the
original's Explore list (evidence/original-screens20261113/theme, capture-tools/presets_vote.py,
converted to sRGB; within ±2 of the app's values); their dark colours from the same list in dark
mode (round14). Accents follow the brand colours, translucent as the default theme's.
```

## ligne 19 — `pub dark: [u32; 8],`

```text
The same in dark mode (round14/preset_dark_colors.json: the Explore list in dark mode,
sRGB from the capture's display profile, within ±2).
```
