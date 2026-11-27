# module/build/src/editor/canvas/screen.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 24 — `pub const DEVICES: &[Device] = &[`

```text
Device names as the original's device menu lists them (theme/20-devices.png and
theme/devices/d-*.png). The first nine keep their places so saved selections stay put.
Logical sizes as the original shows them in "Custom size (px)" once the device is picked
(round14/device_logical_sizes.json, 14/11/2026), read for all 60; Macbook Pro 16" (2019) and
iMac 27" are half their menu pixels like the other Macs (the reading was unclear).
```

## ligne 128 — `pub fn safe_insets(d: &Device) -> Option<(f32, f32)> {`

```text
Portrait safe-area insets (top, bottom) of the original's device presets (DevicePreset,
package:device_preview/presets.dart, object pool around pp+0x23ef8 in
evidence/scaffold-deep/snapshot/text/pp.txt). The canvas applies them while its safe area
is on, with or without the device frame.
```

## ligne 242 — `pub fn draw_slot(cx: &SlotCx, node: &Node, constraints: crate::render::layout::Constraints, origin: egui::Pos2…`

```text
A widget of one of the page's slots (`Page::slots`) laid out by the exact engine in `constraints` (dp) with its top
left at `origin`, painted or only measured: its size (dp) and its boxes.
```

## ligne 275 — `pub safe_area: bool,`

```text
PreviewQuickToggles "safe_area" (0x2808cc0): off draws the page without its safe area.
```

## ligne 308 — `let rad = if framed { screen_radius(a.device, s) } else if a.device.kind == DeviceKind::Phone { 8.0 * s } else…`

```text
Without the frame the original's canvas still rounds the screen: about 8 dp measured on
its Pixel 9 captures (rubriques20261114/orig/09-finish/19-open-homepage-b-after.png,
original-screens20261113/right/calendar/calendar-0.png).
```

## ligne 325 — `let show_status = a.chrome.map(|chrome| chrome.status_bar && chrome.frame)`

```text
PreviewQuickToggles.build (0x28090cc) only offers "system UI" while the device frame is on,
and the original's frameless captures show no status bar (its inset follows the safe area).
```

## ligne 329 — `let portrait = a.viewport.y >= a.viewport.x;`

```text
The top system region: the preset's safe area in portrait (safe_insets), else the older
estimates. Its safe-area toggle keeps it without the frame: rubriques capture
calendar-0.png (frame off, safe area on) shows a 110 dp app bar = 54 + 56.
```

## ligne 410 — `if back_style == "Chevron" {`

```text
The default back button as the original's builder draws it on this Mac: the
24 dp "arrow_back_ios_new" chevron, centred 28 dp in (AppointmentDetailPage and
BookingPage captures, 2026-11-15).
```

## ligne 419 — `x += 56.0 * s;`

```text
Flutter's toolbar: a 56 dp leading slot, then 16 dp before the title — the
original's title starts 72 dp in (AppointmentDetailPage capture, 2026-11-15).
```

## ligne 459 — `clip.text(pos2(screen.left() + 34.0 * s, sy), Align2::LEFT_CENTER, "5:13", sf, sc);`

```text
The original's mock status bar always reads 5:13 with a 76 % battery
(builder tour videos and capture 250, two different projects).
```

## ligne 531 — `let inset = if !safe_edges.bottom { 0.0 } else if phone { system_bottom } else { 4.0 };`

```text
The bottom inset only with the safe area (the original's canvas with it off, VocoStar
UserVocals capture: the bar reaches the bottom edge).
```

## ligne 546 — `bottom -= system_bottom * s;`

```text
The preset's bottom inset: 24 dp on the Pixel 9, where calendar-0.png (safe area on)
stops the page 24 dp above the bottom edge.
```
