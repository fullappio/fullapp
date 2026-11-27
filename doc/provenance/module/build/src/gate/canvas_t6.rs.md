# module/build/src/gate/canvas_t6.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `pub(crate) mod tests {`

```text
Gate T6 (PLAN_MIGRATION.md, phase 5): the canvas against Flutter, image by image.

The cases ([`cases`]) are pages of one project. `cargo test canvas_t6_export -- --ignored` writes that project's
generated code into golden/canvas/ (lib/, pubspec.yaml, the list lib/t6_cases.dart); `flutter test
--update-goldens` there renders each page with Flutter into golden/canvas/ref/<widget>/<case>.png, and each
node's box into ref/<widget>/<case>.boxes.json; `cargo test canvas_t6 -- --ignored --nocapture` draws the same
pages with the canvas (no frame, no status bar, no safe area: only the page) at the same logical size and pixel
ratio, and scores each pair: the images, and the canvas's boxes against Flutter's (conception § 3.10, the dump
format `[{ id, kind, role, rect }]` in dp, from the exact engine's dump). golden/canvas/run.sh does the three;
golden/canvas/README.md has the baseline and how to read the scores.
```

## ligne 463 — `c("button", "default", s, top(vec![button(&|_| {})])),`

```text
Button (FullButton → ElevatedButton): SizedBox › InputPadding(48) › ConstrainedBox(min 64 × 40) ›
Material › Padding › Align(1, 1) › label.
```

## ligne 496 — `c("image", "fixed", s, top(vec![image(WIDE, &|p| { p.width = 120.0; p.height = 80.0; })])),`

```text
Image (Image.asset): RenderImage._sizeForConstraints with the picture's own size (120 × 80, 60 × 90).
```
