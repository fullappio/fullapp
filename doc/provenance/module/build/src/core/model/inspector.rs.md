# module/build/src/core/model/inspector.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 47 — `pub fn styled(self) -> bool { matches!(self, Self::Dotted | Self::Dashed | Self::DashDotted) }`

```text
isStyledBorderStyle (0x1fc764): dotted, dashed and dash-dotted.
```

## ligne 77 — `pub const FOCUS_DASH_LENGTH: f32 = 4.0;`

```text
Dash length and gap the style switch writes (0x2783118: boxed pool doubles, estimated).
```

## ligne 129 — `pub fn effective_page_size(&self) -> u32 { if self.page_size == 0 { 25 } else { self.page_size } }`

```text
Original paginationPropertiesWidget, 0x1f73e84: non-positive sizes use 25.
```

## ligne 176 — `fn default() -> Self { Self { variable: String::new(), value: None, max_items: 0 } }`

```text
Original reset state 0x1f946c0 creates an empty identifier, not "item".
```

## ligne 180 — `pub fn max_items_text(&self) -> String {`

```text
Original build 0x1f93738: zero is displayed as an empty input.
```

## ligne 184 — `pub fn set_max_items_text(&mut self, text: &str) {`

```text
0x1f94c2c: int.tryParse(text) ?? 0. This input accepts signed decimal
i64 values; positive-only limiting is recovered at 0x1e0438.
```

## ligne 194 — `pub apply_initial: bool }`

```text
On Action Trigger only: show the effects' initial state until triggered (on by default,
orig/06-animations/12).
```
