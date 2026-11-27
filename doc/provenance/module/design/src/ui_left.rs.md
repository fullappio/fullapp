# module/design/src/ui_left.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use egui::{pos2, vec2, Align2, Color32, CornerRadius, Rect, RichText, Sense, Stroke, Ui};`

```text
Left panel (window buttons, project, Frames / Components / Theme tabs, frames and layers)
and the right panel header, laid out after a capture of the original
(app/shots/original/start.png).
```

## ligne 334 — `fn layer_drop(&mut self, ui: &mut Ui, root: &Node) {`

```text
While a layer is dragged in the list: where it would land (between rows = a line at
that depth, on the middle of a box's row = inside it), a ghost label under the pointer,
and the move itself when the button is released (captures e_mid2 / e_mid3).
```

## ligne 494 — `fn components_tab(&mut self, ui: &mut Ui, snap: &Design) {`

```text
Components list as in the original (capture o_comps): "Components (n)", then "Project"
and "Standard" groups (26 px subheads, Geist 10.5 #8E8E93), each sorted by name with
repeated names numbered "(1)", "(2)"; 30 px rows, Lucide component icon, name at x 35.
```

## ligne 635 — `fn instance_props_ui(&mut self, ui: &mut Ui, t: Target, node: Node, snap: &Design) {`

```text
Properties of a component instance, as in the capture: Edit / Detach, Layout
(Dimensions W / H), Appearance (Visible, Opacity), Style Dimensions (variant axes) and
Parameters.
```
