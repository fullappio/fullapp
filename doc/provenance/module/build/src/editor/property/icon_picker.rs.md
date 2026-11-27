# module/build/src/editor/property/icon_picker.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::{ACCENT, MUTED, PANEL2, TEXT};`

```text
The icon picker of Icon, Button, IconButton and Toggle Icon (live captures, 13 November 2026:
evidence/original-screens20261113/right/icon/i-picker*.png). The "Icon" property is an outlined
button with the glyph and its name; it opens a 400 × 440 pop-up to its left: "Search icons",
the Material / Font Awesome / Custom tabs and an 8-column grid of 40-point cells.

Material lists 100 common icons first (read glyph by glyph off the capture), then every icon in
the order of their Material names ("10k", "10mp", "11mp", "123"...), each as filled, sharp,
rounded and outlined. Font Awesome lists the Solid and Regular icons of font_awesome_flutter
10.7.0 (the export depends on 11.0.0, the original's version, which has the same names but vectorSquare); its Brands style (company logos) is left out.
Custom lists the theme's custom icons. Values: a Material name, `fa:<Dart name>`, or
`custom:<family>:<code point>:<name>`.
```

## ligne 18 — `pub const POPULAR: [&str; 100] = [`

```text
The first 100 cells of the Material tab, row by row (i-picker.png and its scrolled frames).
Names that draw the same glyph (chevron_left / navigate_before, keyboard_arrow_down /
expand_more) can't be told apart on the capture.
```

## ligne 532 — `let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());`

```text
Lucide "shapes" (e4b3), as the capture.
```
