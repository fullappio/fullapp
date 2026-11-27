# module/design/src/ui_theme.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use egui::{pos2, vec2, Align2, Color32, CornerRadius, Id, Rect, Sense, Stroke, StrokeKind, Ui};`

```text
The Theme tab of the left panel, laid out as the original's (captures in
shots/original/theme, MECHANICS.md §17): Preset Themes (a list of the 15 presets with their
two colour dots, "Generated Theme" first, "Custom" once edited), Assets, Fonts (primary,
secondary, mono, each with a searchable font list), Colors (Light / Dark) in four groups
(Brand 12, Surfaces & Content 12, Status 8, Utility 2) with a colour picker, the Spacing /
Corner Radius / Text Size sliders with their word ("Tight", "Subtle", "1.0x"), then the
Spacing, Radii, Typography and Shadows constants.
```
