# module/build/src/editor/property/form_kit.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::core::bindings::{Bindings, Choice};`

```text
The rows of the form widgets' panels as FlutterFlow Studio 7.2.44 draws them (evidence/parite/widgets, captures
69-textfield and the form widgets after it): each row is placed by the ink top of its label (`ink`, the top of
the capitals), measured at the pixel on the captures, in a 1600-wide window (content from x = 1301 to 1577).

- a label at `ink`, its ⚙ « Set from Variable » just after it (`gear`);
- its field 19 under the label's ink, 32 high (`FIELD`); two halves of 132, 12 apart (`HALF`, `RIGHT`);
- a switch row: the label at `ink`, the 30 × 18 switch at the content's end, centred 5 under the ink;
- the text style group of a text (Theme Text Style … Text Overflow Replacement) over any props (`style_group`):
  the widget's own, or a copy made from a custom style kept in the spec (`spec_style`, `store_spec_style`);
- a dropdown with its list (`select`), a colour chip (`color`), a number or text field, a sub-section head.

Section bodies drawn with this kit set the item spacing to 0 and allocate their whole height (`body`), the rule
9 under their last field (crate::editor::property::section then puts the next title 22 under the rule).
```

## ligne 203 — `let track = Rect::from_min_size(pos2(l.right() + 21.0, ink - 6.0), vec2(48.0, 22.0));`

```text
PX | % on a 48 × 22 track 8 after the ⚙.
```

## ligne 238 — `let track = Rect::from_min_size(pos2(x + w - 167.0, cy - 12.0), vec2(80.0, 24.0));`

```text
The locks on a 80 × 24 track (all corners locked: the second lit).
```

## ligne 267 — `pub fn radius_unset(ui: &mut Ui, x: f32, w: f32, ink: f32, id: u64, bindings: &mut Bindings, choices: &[Choice…`

```text
Border Radius never set (74-switchlisttile/03): « Each corner » lit on the 80 × 24 track, token and reset (no
Copy), the four corners' fields (105 wide, 23 and 63 under the label's ink, each with its ⚙) around the corners'
mark (50 square, 113 in). The value to set: every corner (the lock clicked) or the corner typed.
```
