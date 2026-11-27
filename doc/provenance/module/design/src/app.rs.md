# module/design/src/app.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 35 — `pub const FIT_CHROME_Y: f32 = 168.0;`

```text
Room the fit leaves for the floating chrome: the top bar (52 px) and the prompt box with
its margin (116 px). Measured: a 440×956 frame fits at 56 % in a 900 px high window and at
48 % in an 816 px one, a 440×1281 frame at 38 % in an 844 px one — all three give
(height − 168 − 2·96) / frame height. The frame is centred in the whole canvas.
```

## ligne 114 — `pub enum CanvasDrag {`

```text
What a press-and-drag on the canvas is doing (behaviour observed on the original,
shots/original/behaviour: empty canvas = selection rectangle, frame title = move the
frame, a handle of the selected frame = resize it, a layer inside a frame = move it).
```

## ligne 415 — `pub fn quick_engine(&self) -> Option<ai::Engine> {`

```text
The engine for quick work made side by side (style proposals, an app's plan and
pages). Measured on this computer for one proposal: Claude Code thinks before writing
(about 55 s, 14 000 thinking tokens even at low effort), Codex at low effort answers in
about 21 s, so Automatic prefers Codex here; a chosen agent is kept.
```

## ligne 740 — `pub fn glide_to(&mut self, zoom: f32, pan: Vec2) {`

```text
Glide the camera to a zoom and pan, keeping the current speed if it is already moving
(the original retargets its spring the same way). Screenshots jump straight there.
```
