# module/build/src/editor/property/animation.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::{ACCENT, MUTED, TEXT};`

```text
The widget's Animations tab, as the original draws it (evidence/rubriques20261114/orig/06-animations):
the trigger switch, Preview / Preview All, the trigger's options with their tooltips, one card per
effect (curve, duration, delay and the effect's values, each a slider with a number box and a
"Set from variable" button, folding to a summary), the card's ⋮ menu (copy, copy all, delete,
delete all), Paste Animation / Paste All Animations, and "+ Add Animation" with its effect menu.
```

## ligne 20 — `pub const EFFECT_MENU: [Effect; 11] = [Effect::Fade, Effect::Slide, Effect::Scale, Effect::Rotate, Effect::Sha…`

```text
The effect menu's order (orig/06-animations/06).
```

## ligne 27 — `pub fn effect_icon(effect: Effect) -> char {`

```text
Each effect's Lucide icon, matched on the original's menu (orig/06-animations/06): blend,
move-right, scaling, rotate-cw, vibrate, droplets, contrast, rotate-3d, flip-horizontal-2,
sparkles, paint-bucket.
```

## ligne 38 — `pub fn effect_info(effect: Effect) -> &'static str {`

```text
The ⓘ beside each effect's name (hovered on the original, orig/06-animations/tip-*).
```

## ligne 63 — `fn lines(effect: Effect) -> Vec<Line> {`

```text
The lines of each effect's card, in the original's order with its labels, tooltips and slider
ranges (measured from the knobs' positions on orig/06-animations/90-97).
```

## ligne 124 — `pub fn added(effect: Effect, trigger: AnimTrigger, earlier: &[&Animation], staggered: bool) -> Animation {`

```text
A new effect, staggered after the others when "Apply same duration & delay" is off: its delay is
the sum of every earlier animation's delay and duration (orig/06-animations: 0, 600, 2200, 5000…).
```

## ligne 135 — `fn summary(a: &Animation) -> [(&'static str, String); 2] {`

```text
The right-hand summary of a folded card (orig/06-animations/326-328).
```

## ligne 194 — `fn slider(ui: &mut Ui, rect: Rect, value: &mut f64, min: f64, max: f64, id: impl std::hash::Hash) -> bool {`

```text
The capture's slider over `min..=max`: a 4-high rail, accent up to the value, a white knob.
```

## ligne 269 — `fn effect_menu(ui: &mut Ui, id: egui::Id) -> Option<Effect> {`

```text
The effect menu under "+ Add Animation": a search field and the effects, each with a square that
plays the effect while its row is hovered (orig/06-animations/06-10, 26).
```

## ligne 389 — `paste_buttons(ui, &clipboard, false, &mut request, node_id);`

```text
The empty trigger: the paste buttons after a copy, "+ Add Animation", then the effect menu
or the empty card (orig/06-animations/03, 278, 298).
```

## ligne 400 — `let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());`

```text
Preview and Preview All side by side (orig/06-animations/12).
```

## ligne 419 — `if apply_same {`

```text
With the same duration and delay, both sit above the cards and the cards lose theirs
(orig/06-animations/259).
```

## ligne 476 — `let start = node.animations.iter().filter(|a| a.trigger == trigger).count();`

```text
Pasted all at once, the cards arrive folded (orig/06-animations/314, orig/11-add-existing/06).
```

## ligne 497 — `fn paste_buttons(ui: &mut Ui, clipboard: &Clipboard, existing: bool, request: &mut Option<Request>, node_id: u…`

```text
"Paste Animation" and "Paste All Animations" (a fold with Add to Existing | Replace All once the
trigger has animations), shown only after a copy (orig/06-animations/278, 298, 311-312).
```

## ligne 535 — `fn card(ui: &mut Ui, a: &mut Animation, folded: &mut bool, apply_same: bool, several: bool, index: usize, owne…`

```text
One effect's card: its header (icon, name, ⓘ, ⋮, fold chevron), then its values or, folded, the
summary (orig/06-animations/12, 13, 21, 326-328).
```

## ligne 648 — `fn color_chip(ui: &mut Ui, hex: &mut String, owner: u64) {`

```text
The colour of Tint and Shimmer: a 148-wide box with its swatch and name ("Black", "#80ffffff");
clicked, a colour picker (orig/06-animations/93, 96).
```

## ligne 673 — `fn curve_field(ui: &mut Ui, curve: &mut String) {`

```text
The curve field: the curve and a chevron; open, a search field with × over the seven curves, the
chosen one ticked (orig/06-animations/16).
```
