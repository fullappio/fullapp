# module/build/src/render/layout/forms.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 224 — `pub fn switch_size(padded: bool) -> Size {`

```text
Switch (`switch.dart:587`, `_SwitchConfigM3`): 52 wide plus the theme's horizontal padding of 4 on each side,
48 high padded (`switchMinSize.height + 8`), 40 shrink-wrapped. The adaptive Switch of an iPhone is 60 × 48 as
well (`_SwitchConfigCupertino`, without padding).
```

## ligne 231 — `pub fn icon_button_size(cx: &BuildCx, icon: f64) -> Size {`

```text
`IconButton` (Material 3, `_IconButtonM3`): 40 × 40 at least plus the density, inside `_InputPadding(48)` when
padded. The icon (24) and its padding (8) fit in it.
```

## ligne 375 — `let floats = !f.is_empty || (f.label.is_some() && f.hint.is_some());`

```text
The label floats (scaled to 0.75, over the border's top for an outline, `_RenderDecoration.paint`) once the field
has text, and while it shows a hint too: FlutterFlow writes such a field with `FloatingLabelBehavior.always`
(crate::widget::text_field), its captures show the label above the hint (FinWallet's loginPage, Blurred Shapes
Login). Otherwise it is inline, in the input's place, and the hint hidden under it (`_hasInlineLabel`).
```

## ligne 717 — `fn suffix_glyph(cx: &mut BuildCx, code: &str, dense: bool) -> BoxId {`

```text
A suffix icon's glyph from its code (`Icon(Icons.clear, size: 20.0, color: …)`, the eye's ternary: hidden, so
its second icon), centred in its 40 × 40 box.
```

## ligne 743 — `pub const ON_SURFACE_VARIANT: u32 = 0xFF49_454F;`

```text
The color scheme's `onSurfaceVariant` of `ThemeData()` (Material 3's seed colour 0xFF6750A4): hints and inline
labels the style doesn't colour.
```
