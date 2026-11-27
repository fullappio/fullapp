# module/build/src/editor/property/column_props.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::core::bindings::{Bindings, Choice};`

```text
Column Properties as FlutterFlow Studio 7.2.44 draws them (evidence/parite/proprietes, captures 03-column): Main
Axis Size, Main Axis Alignment and Cross Axis Alignment ⚙ as bars of icons, Scrollable (Primary and Scroll Physics
while on), Items Spacing ⚙, Apply to Start & End, Start | End Spacing ⚙ while it is off, Use Intrinsic Width; the
tooltips of the bars under them and those of the labels above them. Measured at the pixel on the captures; each
row places its label's ink at the original's height (`INK`).

The searchable list of Scroll Physics (`search_dropdown`) is the one Documentation & Accessibility's Role opens.
```

## ligne 19 — `const TIP_EDGE: Color32 = Color32::from_rgb(0x2E, 0x33, 0x3A);`

```text
The tooltips' edge (#2E333A on the captures).
```

## ligne 156 — `pub fn switch(ui: &mut Ui, id: Id, right: f32, cy: f32, on: &mut bool) -> egui::Response {`

```text
The original's switch: a 30 × 18 track, 9 round, a white knob of 7; its centre-right at (`right`, `cy`).
```
