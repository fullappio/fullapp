# module/build/src/render/mod.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 12 — `pub use crate::editor::canvas::{OVERFLOW_BAND_SHARE, OVERFLOW_LABEL_SIZE, OVERFLOW_STRIPE_END};`

```text
DebugOverflowIndicatorMixin as compiled in the App: the marker is the last tenth of the box
(_calculateOverflowRegions 0xfeacc0, PP+0x4978), its label sits 8.5 from the edge (PP+0x1b2a58),
the stripes repeat every Offset(10, 10) (_indicatorPaint 0xfeb4ec, PP+0x1b2a78); the label's
size is a boxed double in the App (7.5 estimated).
```

## ligne 18 — `pub fn overflow_pixels(value: f32) -> String {`

```text
_formatPixels (0xfe9bf0): above 10 no decimals, above 1 one decimal, else three significant
digits (toStringAsPrecision(3)).
```

## ligne 217 — `pub const BUILDER_COPIES: usize = 4;`

```text
FlutterFlow's builder shows a generated vertical list that has no data as its template this
many times, the copies faded to this opacity (measured on two captures of the original's
HomePage: rubriques20261114/orig/09-finish/19-open-homepage, original-screens20261113/right/listview/lv-0).
```

## ligne 224 — `const HINT_GREY: Color32 = Color32::from_rgb(0x9E, 0x9E, 0x9E);`

```text
Flutter's Colors.grey (#9E9E9E): the builder's hint text (raw #939393 in the captures).
```

## ligne 284 — `pub fn inter_tight_family() -> FontFamily {`

```text
Inter Tight, the theme's default heading font: the font picker draws a family's name in that family
(the Theme panel's "Inter Tight" is narrower than Inter, capture 15-theme/00-page).
```

## ligne 405 — `let r = Rect::from_center_size(c, Vec2::splat(18.0 * s));`

```text
18 dp square, as in the original's builder (calendar-0.png).
```

## ligne 463 — `let label_offset = std::hint::black_box(crate::editor::canvas::OVERFLOW_LABEL_OFFSET) as f32 * s;`

```text
paintOverflowIndicator: the label over a white box, centred on the marker, 8.5 from the
edge (Offset PP+0x1b2a58 / PP+0x1b2a20).
```

## ligne 502 — `pub fn draw_hint(&self, n: &Node, r: Rect) -> bool {`

```text
Paint an empty widget's hint as the original's builder does (WidgetsTest captures:
"Example ↓ Column", "Top Start … Bottom End", "Add child here to make it draggable"…, grey
#9E9E9E, orange #EF8B5F where it's the wrapper's own colour).
```
