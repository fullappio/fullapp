# lib/ui/src/backdrop.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use egui::{Color32, ColorImage, Context, Id, Rect, TextureHandle, TextureOptions, UserData};`

```text
The blurred window behind a modal, as FlutterFlow Studio draws it behind its Project Setup Wizard (a backdrop blur:
evidence/settings-parite-20261121/flutterflow/02-project-setup/02-firebase/32-assistant-ouvert.png).

egui draws shapes and has no filter over what is already painted, so the window is captured once
(`ViewportCommand::Screenshot`, a frame drawn without the modal), shrunk to half its size, blurred on the
CPU (three box passes, close to a Gaussian) and drawn under the modal as a texture, stretched back with linear
filtering. The page behind a modal doesn't change, so one capture serves until the modal closes or the window
changes size. While the capture is on its way (two frames) the modal isn't drawn; a backend that answers no
screenshot gets the veil the editor used before.
```

## ligne 13 — `const SIGMA: f32 = 5.0;`

```text
The original's blur, measured on its capture: the Gaussian of 5 points that, run over the page without the wizard
(01-page-haut), comes closest to the page behind it (32-assistant-ouvert: about 1 level of 255 apart on average).
```

## ligne 18 — `const PATIENCE: u32 = 3;`

```text
Frames to wait for the capture before falling back to the veil: the window gives it back two frames after it is
asked (eframe reads the next frame drawn and sends it with the input of the one after).
```

## ligne 22 — `pub struct Tag(pub Id);`

```text
What a screenshot asked by this module carries, to tell it from the editor's own (`--screenshot`).
```

## ligne 31 — `Veil,`

```text
No screenshot came back: the veil.
```

## ligne 35 — `pub fn show(ctx: &Context, id: Id) -> bool {`

```text
Draws the blurred window behind the modal `id` (call it on every frame the modal is open, before drawing the
modal, and `close` when it closes). False while the capture is on its way: the modal waits, not to be in it.
Clicks don't reach the page behind either way.
```

## ligne 45 — `let shot = ctx.input(|i| i.raw.events.iter().find_map(|e| match e {`

```text
The capture this module asked for.
```

## ligne 81 — `pub fn close(ctx: &Context, id: Id) {`

```text
Forgets the capture of the modal `id` (the next opening captures the window again).
```

## ligne 86 — `fn shrink(image: &ColorImage, ppp: f32) -> ColorImage {`

```text
The screenshot shrunk to half the window's points (each pixel the mean of the ones it covers).
```
