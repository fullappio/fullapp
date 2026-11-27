# module/build/src/render/rive/paint/mod.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 929 — `fill_opacity: Option<f64>,`

```text
The opacity of the artboard's own fills and strokes (`Artboard.update` sets it at the artboard's first update
only: a later change of its opacity, a nested artboard's render opacity, doesn't reach them; measured against
the Dart runtime).
```

## ligne 1830 — `pub fn frames(elapsed: Option<f64>) -> Vec<f64> {`

```text
The frames the app draws until `elapsed` seconds of play: the first advances by 0 (a nested state machine has only
left its entry state when it shows: measured against `flutter test`), then a frame each 1/60 s; the last one shows
the time `elapsed` (the controllers apply before they advance) and advances its nested artboards one frame
further.
```

## ligne 2246 — `let paints = scene.paints(2);`

```text
Id 2 (the file's third object: the backboard takes none) is a Shape whose Ellipse (233.58 wide) is stroked
47.13 thick in 0xffff1b70.
```

## ligne 2416 — `fn rive_measure_against_dart_references() {`

```text
Measures the gap with references drawn by the Dart runtime: `RIVE_DART_REFERENCES` is a directory with a
`cases.txt` (lines `file|artboard|animations or -|once or loop|autoplay|fit|width|height|name`, then optionally
`|seconds` played after the first frame) and the reference `<name>.png` of each; writes ours to
`<dir>/ours/<name>.png`.
```
