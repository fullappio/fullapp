# module/design/src/ui_panels.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 106 — `if let Some(pid) = root.parent_of(node_id) {`

```text
a hugging parent freezes to its measured size first
```

## ligne 259 — `pub fn node_props_ui(&mut self, ui: &mut Ui, t: Target, node: Node, snap: &Design) {`

```text
Properties of a selected layer, laid out as the original's panel (captures
shots/original/panels/o_node_tdb*.png for a Text, o_row_*.png for a Row): Create
Component, Positioning, Content, Layout, Typography, Appearance, then the Fill, Border
and Shadow bands that open with their "+".
```

## ligne 611 — `pub fn frame_props_ui(&mut self, ui: &mut Ui, snap: &Design, fid: u64) {`

```text
Properties of a selected frame, laid out like the original's panel (capture
shots/original/views/reopened3.png): Frame Size, Fill (Type, Background) and Export.
```

## ligne 708 — `pub fn frames_multi_ui(&mut self, ui: &mut Ui, snap: &Design) {`

```text
Several frames selected (selection rectangle): Frame Size, Alignment, Distribution and
Export, as the original shows for "2 frames" (capture m_after).
```

## ligne 1392 — `fn ff_colors(ui: &Ui) -> (Color32, Color32, Color32) {`

```text
============================================================ the original's panel widgets
Sizes and colours measured on 1:1 captures of the original (shots/original/panels).
```

## ligne 1471 — `fn ff_dropdown(ui: &mut Ui, id: &str, text: &str, placeholder: bool, prefix: Option<&str>, grid: bool, w: f32)…`

```text
Build's dropdown, `w` wide: the text (muted while it is a placeholder), an optional muted
prefix ("W", "H") or a 3×3 dot grid before it, the chevron at the right.
```

## ligne 1711 — `fn align_box(ui: &mut Ui, n: &mut Node, w: f32) {`

```text
The original's alignment box (66 px): 3×3 cells, dots where nothing sits and indigo bars
for where the children go. Rows/columns set main/cross alignment; boxes set the child's.
```
