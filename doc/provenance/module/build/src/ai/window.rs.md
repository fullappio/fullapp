# module/build/src/ai/window.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `const FRAME_KEY: &str = "flutter.ff_agent_window_frame";`

```text
Detached-agent frame rules from original functions 0x100008b3c/0x100009960.
Coordinates use eframe's top-left origin; see MECHANICS.md for the adapter.
```

## ligne 4 — `const FRAME_KEY: &str = "flutter.ff_agent_window_frame";`

```text
String 0x1009991f0 -> setup 0x100008b3c -> save callback 0x100009960.
```

## ligne 8 — `pub const HEADER_HEIGHT: f64 = fullapp_platform::native_window::DEFAULT_HEADER_HEIGHT;`

```text
Original 0x100008b3c at 0x100008c68: Double bit pattern 0x4048000000000000.
```

## ligne 38 — `fn parse_frame(text: &str) -> Option<[f64; 4]> {`

```text
The Swift code splits on commas, omits empty fields, compactMaps Double,
then requires exactly four numbers (0x100008d30..0x100008e60).
```

## ligne 99 — `let builder = builder.with_title_shown(false).with_titlebar_shown(false)`

```text
Original 0x100008c7c/88/9c: hidden title, transparent title bar,
FullSizeContentView bit 0x8000; system buttons remain available.
```

## ligne 108 — `if let Some(frame) = self`

```text
0x100008ed8..0x100008f7c restores only on intersection with a visible
screen. A partly visible frame is kept as-is; there is no clamping.
```

## ligne 130 — `if info.fullscreen == Some(true) || info.minimized == Some(true) {`

```text
Original save callback checks FullScreen style-mask bit 0x4000.
Minimized/unknown rectangles are additionally skipped by this adapter.
```
