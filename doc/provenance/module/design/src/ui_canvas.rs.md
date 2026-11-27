# module/design/src/ui_canvas.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 34 — `if resp.hovered() || resp.contains_pointer() {`

```text
plain background (#F4F4F4 in the capture of the original, no grid)
```

## ligne 81 — `let space = ui.input(|i| i.key_down(Key::Space));`

```text
---------------------------------------------------------- dragging
as observed on the original (shots/original/behaviour): from empty canvas a
selection rectangle; from a frame title the frame moves; from a handle of the
selected frame it resizes; from a layer inside a frame the layer moves, with the
target box tinted and a blue line where it will land. Space or the middle button pans.
```

## ligne 314 — `if self.studio.is_none() {`

```text
the selected frame keeps its blue outline (capture: 2 px #2B6DF9)
```

## ligne 331 — `let r = h.frame_rect.expand(1.0);`

```text
resize handles at the corners and side middles: 7 px white squares with a
blue ring (capture shots/original/views/reopened3.png)
```

## ligne 462 — `let title_font = kit::body(kit::BODY_SIZE);`

```text
frame title: 13 px above the frame, blue when selected, with the export and
regenerate icons at the right of the selected frame (capture of the original)
```

## ligne 478 — `let lr = Rect::from_min_size(title_rect.min - vec2(4.0, 2.0), vec2(fr.width().min(tg.size().x + 120.0).max(tg.…`

```text
while a frame is dragged its title sits on a light lilac label (capture b_mid2)
```

## ligne 736 — `pub fn prompt_bar(&mut self, ctx: &Context, snap: &Design) {`

```text
Prompt box as captured from the original: 578 × 92 px, centred 24 px above the bottom,
"+" button, phone / desktop toggle, context chips, microphone and send button.
```

## ligne 844 — `chip(ui, Ic::Phone, f);`

```text
several frames selected: no chip (original, capture m_after)
```

## ligne 1069 — `pub fn skeleton_blocks(w: f32, h: f32) -> Vec<Rect> {`

```text
Blocks of the original's frame skeleton, in frame units (measured on a 440 × 956 frame
at 73 %): a header bar, a large picture block, two text lines (the second half as
long), two buttons side by side and a bar at the bottom.
```
