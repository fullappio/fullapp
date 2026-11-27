# module/build/src/editor/property/layout_props.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::core::bindings::{Bindings, Choice};`

```text
The panels of the layout widgets as FlutterFlow Studio 7.2.44 draws them (evidence/parite/widgets, captures
02-container … 12-tabbar): Container (Container Properties, then its own sections Box Shadow, Gradient,
Background Image, Child, Implicit Animated and Safe Area), Stack, Card, ListView, GridView, Spacer, Divider and
VerticalDivider, TabBar. The Row's and the Column's are crate::editor::property::column_props.

Measured on the captures (window 1600 × 1000, content from x = 1301 to 1577): every row places its label's
capitals at the original's height from the top of the section's body (`top`, 24 under the title's capitals);
fields 32 high, two columns of 132 twelve apart; the sections after the widget's own open with a rule across the
card, their title's capitals 21 under it, 53 between two rules for a head alone.
```

## ligne 132 — `pub fn units(ui: &mut Ui, id: Id, right: f32, top: f32, percent: &mut bool) -> bool {`

```text
PX | % on a label's line, ending at `right` (02-container/03: a #23272E well 50 × 20, the chosen one dark).
```

## ligne 161 — `pub fn switch_at(ui: &mut Ui, id: Id, right: f32, cy: f32, on: &mut bool) -> bool {`

```text
A 30 × 18 switch whose centre-right is (`right`, `cy`); true when it was clicked.
```

## ligne 178 — `pub fn icon_button(ui: &mut Ui, id: Id, c: egui::Pos2, glyph: char, tip_text: &str) -> egui::Response {`

```text
A small icon button (22 × 22) centred at `c`; its tooltip under it.
```

## ligne 222 — `pub fn alignment(ui: &mut Ui, at: At, salt: &str, top: f32, value: &mut Option<(f32, f32)>) {`

```text
The X / Y fields and the 3 × 3 grid of an alignment, from `top` (X's line 13 under it, the fields and the grid 27
under it): crate::editor::property::common_props::alignment_area.
```

## ligne 363 — `let sides = Rect::from_min_max(pos2(at.right() - 137.0, top + 403.0), pos2(at.right() - 1.0, top + 435.0));`

```text
A #1B1E22 well 136 × 32, its cells 30 wide, 4 apart (02-container/03-panneau-defile).
```

## ligne 431 — `let well = Rect::from_min_size(pos2(x + if locked && !container { 110.0 } else { 132.0 }, ink - 6.0), vec2(80.…`

```text
Before Copy Style (the Card's, one radius) or the token (06-card/03, 07; 02-container/03).
A #1B1E22 well 80 × 24, its cells 36 × 20 (06-card/03: 1411–1490 × 552–575; 02-container/03: from 1433).
```

## ligne 496 — `let b = Rect::from_center_size(pos2(x + at.w / 2.0, fields + 1.0 + 36.0), vec2(48.0, 48.0));`

```text
The corners' frame: 50 × 50 in the middle.
```
