# lib/platform/src/native_window.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `pub const DEFAULT_INTERFACE_SCALE: f64 = f64::from_bits(0x3ff0000000000000);`

```text
Native-window rules from main executable 0x100009f10 and 0x100006f64.
The optional unified title bar adapts these rules to eframe (see MECHANICS.md).
```

## ligne 4 — `pub const DEFAULT_INTERFACE_SCALE: f64 = f64::from_bits(0x3ff0000000000000);`

```text
Original main handler 0x100005c78, missing/failed Double cast at
0x100006590; the scale closure at 0x100007194 ignores non-positive values.
```

## ligne 8 — `pub fn interface_scale_update(current: f64, requested: f64) -> Option<f64> {`

```text
Original scale application closure 0x100007194. A rejected request leaves
the previous native scale intact; only the method handler's failed Double
cast supplies the 1.0 default. Renderer-specific finite checks live in main.
```

## ligne 14 — `pub const DEFAULT_HEADER_HEIGHT: f64 = f64::from_bits(0x4048000000000000);`

```text
Original detached-window setup 0x100008b3c, fallback at 0x100008c68.
Share this recovered value with both native header adapters.
```

## ligne 19 — `pub const DEFAULT_WINDOW_SIZE: [f32; 2] = [`

```text
Main startup 0x1000047e8, setFrame:display: at 0x100004928.
Width/height Double bits are 0x4096800000000000 / 0x408c200000000000.
```

## ligne 26 — `pub const MIN_WINDOW_SIZE: [f64; 2] = [`

```text
Installed App 0x2d87f2c loads Size at PP+0x34d10, then sends
setWindowMinimumSize via flutter/windowsize. Native plugin 0x1758
calls NSWindow.setMinSize: at 0x1b38: these are frame points, unscaled.
```

## ligne 49 — `let viewport = viewport.with_title_shown(false)`

```text
Startup 0x100005568..0x1000055b4 enables unified chrome outside
the auth pages. This reconstruction starts directly in the workspace.
```

## ligne 85 — `enum DoubleClickAction { Minimize, None, Zoom }`

```text
Original main executable 0x100006f64; exact, case-sensitive preferences.
```

## ligne 99 — `fn accepts_double_click(y: Option<f64>, content_height: f64, layout_height: f64) -> bool {`

```text
Original 0x100006f64, 0x100006f8c..0x10000701c: a supplied top-origin
content-view y must reach the native content/layout height difference.
A missing y bypasses the hit test; equality is accepted.
```

## ligne 113 — `fn header_button_origin(first_x: f64, first_height: f64, x: f64, height: f64,`

```text
Original detached-window helper 0x100009ae8 takes a header height directly;
unlike the main-window helper it does not cap or scale that height.
```

## ligne 178 — `pub fn title_double_click(ctx: &egui::Context) {`

```text
A double click on the integrated title bar, as AppleActionOnDoubleClick asks (0x100006f64).
```

## ligne 212 — `if applied != Some(unified) && (unified || applied == Some(true)) {`

```text
Ghidra 0x100006e38 changes appearance only on a preference transition.
Disabling clears only FullSizeContentView (0x8000), preserving other flags.
```

## ligne 242 — `ctx.data_mut(|data| data.insert_temp(egui::Id::new("title_bar_inset"), 0.0f32));`

```text
0x100007194 retains an accepted scale in every window state. Only
positioning (0x100009f10) is gated by unified/fullscreen state.
```
