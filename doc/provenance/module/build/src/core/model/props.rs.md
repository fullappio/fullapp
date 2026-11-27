# module/build/src/core/model/props.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 283 — `copy flex_horizontal flex_horizontal_mut: bool = false, opt;`

```text
Flex "Is Horizontal"; the default proto (FFFlex(), 0xee5540) is vertical.
```

## ligne 285 — `copy pen_stroke_width pen_stroke_width_mut: f32 = 0.0, opt;`

```text
Signature "Pen Stroke Width"; zero or less draws at 2.0 (FFSignatureClass 0xb8ca74).
```

## ligne 287 — `inline export_background export_background_mut: ColorRef = super::white_color(), opt;`

```text
Signature "Export Background Color"; the default proto uses white (0xeead3c).
```

## ligne 289 — `copy italic italic_mut: bool = false, opt;`

```text
Text style "italic" / "underline" (_createFFText 0xeea46c sets them on the RichText span).
```

## ligne 294 — `copy icon_inline icon_inline_mut: bool = false, opt;`

```text
Tab "Align Horizontally": the icon sits left of the label instead of above it (0xe23714).
```

## ligne 300 — `copy sortable sortable_mut: bool = false, opt;`

```text
DataTableHeader "Sortable" (FFDataTableHeaderClass 0xd07194).
```

## ligne 302 — `copy selectable selectable_mut: bool = false, opt;`

```text
Text "Selectable" (FFTextClass.internalPropertyEditors 0xe28730).
```

## ligne 304 — `boxed text_animation text_animation_mut: Option<TextAnimation> = None, opt;`

```text
Text "Animate Changes" (FFTextStyleAnimation): duration in ms (600 when switched on, 0xe29fb8) and the curve.
```

## ligne 306 — `boxed text_gradient text_gradient_mut: Option<TextGradient> = None, opt;`

```text
Text "Gradient" (FFTextGradient) and "Auto Size" with "Min Font Size" (TextProperties 0x24bb58c).
```

## ligne 314 — `copy password_icon_traversal password_icon_traversal_mut: bool = true, opt;`

```text
Its "Allow Keyboard Traversal" (FFTextField.passwordIconAllowKeyboardTraversal 0x480dfc); unset counts as on.
```

## ligne 316 — `inline subtitle_style subtitle_style_mut: String = super::label_medium(), opt;`

```text
Slidable List Tile subtitle text style (LABEL_MEDIUM in its default proto 0xee7280).
```
