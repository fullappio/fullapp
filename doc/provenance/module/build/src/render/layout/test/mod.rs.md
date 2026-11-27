# module/build/src/render/layout/test/mod.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 21 — `pub(super) fn view() -> Constraints {`

```text
The test view of `TestRenderingFlutterBinding`: 800×600 logical pixels, tight.
```

## ligne 26 — `pub(super) fn layout_with(t: &mut BoxTree, b: BoxId, constraints: Option<Constraints>, alignment: Alignment) -…`

```text
rendering_tester.dart `layout(box, constraints:, alignment:)`: with constraints, the box is put in
`RenderPositionedBox(alignment, RenderConstrainedBox(constraints, box))`; the root fills the 800×600 view.
Returns the root, to lay out again with `pump`.
```

## ligne 134 — `pub(super) struct FlowBaselineTestBox {`

```text
rendering/flex_test.dart `RenderFlowBaselineTestBox`: 10×10 grid cells flowing in lines.
```
