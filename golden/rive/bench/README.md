# Rive against the Dart runtime

`run.sh <cases> <dir>` draws each case with the runtime the exported app uses (rive 0.13.20 in `flutter test`,
rive_common 0.4.15's native library built for its text and layout engines) and measures the canvas's port
(`src/rive_paint/`) against it: per case, the mean channel difference (/255) and the share of pixels off by more than
16. `ours/sbs_<name>.png` puts the reference, ours and their difference × 4 side by side.

- `ref_test.dart`: the Flutter test (a `RiveAnimation.direct` in a `RepaintBoundary`, `toImage` after the frames).
- `conv.py`: the frames to play for the measure (the first, then 16 ms ones; the last one shows the time before it).
- `rivgen.py`: writes .riv files for cases no example covers (meshes, distance constraints, layouts, text modifiers;
  `golden/rive/mesh.riv`, `layout.riv`, `text.riv` were made with it).

Bench artefacts to know: `Text._defaultFont` is static in the runtime, so a text whose style has no font takes the
font of a text an earlier case shaped (run such a file alone); an artboard without any animation makes
`RiveAnimation` throw (the canvas draws nothing, as the app): draw it with `!` (a `Rive` widget) to measure it.
