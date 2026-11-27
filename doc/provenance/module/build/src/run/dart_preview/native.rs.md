# module/build/src/run/dart_preview/native.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use objc2::{`

```text
Small main-thread WebKit host. Native settings follow the recovered
CustomWidgetWebView initializer (7.2.41: 0x10000a854); see MECHANICS.md.
```

## ligne 61 — `let host = NSView::initWithFrame(NSView::alloc(mtm), rect);`

```text
Original 0x10000aa44..0x10000ac50 backs both views with clear,
nonopaque layers, then sizes the web view to its host bounds.
```
