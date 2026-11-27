# module/build/src/editor/property/common_props.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::{ACCENT, MUTED, TEXT};`

```text
The sections every widget's panel shares, drawn as FlutterFlow 7.2.44 draws them (evidence/parite/proprietes,
03-column): Padding (Independent / Uniform, spacing token, reset, the T / L / R / B frame or the uniform slider) and
Alignment (X, Y, reset, the 3 × 3 grid). Measures in a 1600-wide window, the content from 1301 to 1577.
```

## ligne 20 — `pub(crate) fn icon_button(ui: &mut Ui, center: egui::Pos2, glyph: char, font: FontId, id: egui::Id, tip: &str)…`

```text
A 30 × 30 icon button centred at `center`, its hover behind it, its tooltip under it.
```

## ligne 51 — `pub fn padding(ui: &mut Ui, salt: impl std::hash::Hash, p: &mut [f32; 4], tokens: &[(String, f32)]) {`

```text
The Padding section's body (03-column/01-panneau-haut, 74…78): Independent / Uniform on a 80 × 24 track 9 under
the head, the copy button (once a side is set), the spacing token and the reset on the right; then the 130-high
frame with T / L / R / B and their handles, or the uniform slider and its field; « + Add Animated Padding » 8 under.
```

## ligne 171 — `pub fn alignment(ui: &mut Ui, salt: impl std::hash::Hash, value: &mut Option<(f32, f32)>) {`

```text
The Alignment section's body (03-column/01-panneau-haut, 79…81): « X ⚙ » 13 under the head, its field 169 × 32,
« Y ⚙ » and its field; the reset on the X row's right; the 95 × 95 grid of 9 points beside the fields; « + Add
Animated Alignment » 8 under. Unset, the fields are empty; a point sets both (top left: -1.0, -1.0).
```

## ligne 224 — `if on {`

```text
The chosen point: an accent bar 12 × 4 (79-alignement-haut-gauche); hovered: a dark square and a white
point (64-hover-alignment-grille).
```
