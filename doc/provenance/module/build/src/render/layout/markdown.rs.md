# module/build/src/render/layout/markdown.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 854 — `fn lays_out_like_flutter() {`

```text
The boxes of Flutter's render tree for the same `MarkdownBody` (Flutter 3.38.9, flutter_markdown 0.7.3+1,
`flutter test` in a 240 × 320 `Expanded`): the `RenderEditable`s of the default text, then of a list, a
quote, a code block and a rule.
```

## ligne 867 — `let code = 124.49994;`

```text
The code block: "code block", 10 glyphs of the test font (1 em each) at 14 × 0.85 = 11.9, letter spacing
0.25, the caret's 3. Flutter's own width depends on the system's scaler: FreeType (Linux) sets the size in
26.6 fixed point, 761/64 = 11.890625 a glyph (124.406), CoreText (macOS) keeps 11.9 (124.49994: Flutter
3.38.9's TextPainter on the Mac, 121.49994 without the caret). The canvas creates the font as Flutter does
(the platform's font manager), so it gives each system's Flutter value.
```
