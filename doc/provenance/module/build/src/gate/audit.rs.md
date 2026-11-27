# module/build/src/gate/audit.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1008 — `if let Some(i) = std::env::var("FULLAPP_FF_DEVICE").ok().and_then(|d| crate::editor::canvas::screen::DEVICES.i…`

```text
FULLAPP_FF_DEVICE picks the device the original's capture used (e.g. Pixel 9).
```

## ligne 1010 — `if std::env::var("FULLAPP_FF_FRAME").is_ok_and(|v| v == "off") { app.canvas.frame = false; }`

```text
FULLAPP_FF_FRAME=off matches captures taken with the device frame hidden.
```

## ligne 1012 — `if std::env::var("FULLAPP_FF_SAFE").is_ok_and(|v| v == "off") { app.canvas.safe_area = false; }`

```text
FULLAPP_FF_SAFE=off matches captures taken with the canvas safe area off.
```

## ligne 1031 — `if let Ok(names) = std::env::var("FULLAPP_FF_FOLDED") {`

```text
FULLAPP_FF_FOLDED=components,CustomCode: those explorer folders folded, as in the capture.
```

## ligne 1039 — `if std::env::var("FULLAPP_FF_REWRITES").is_err() { app.dialogs.code_rewrites.clear(); }`

```text
The rewrite dialog of the custom code covers the canvas: not in these captures.
```

## ligne 1041 — `if let Ok(want) = std::env::var("FULLAPP_FF_SELECT") {`

```text
FULLAPP_FF_SELECT=<widget name, else kind, then #n>: that widget selected (the n-th of that
name, from 0), and FULLAPP_FF_RIGHT=<Properties|Actions|DynamicChildren|BackendQuery> the right
panel's tab, to capture the panels as the original's (rubriques captures).
```

## ligne 1067 — `if let Ok(label) = std::env::var("FULLAPP_WIDGET_TEST") {`

```text
FULLAPP_WIDGET_TEST=<palette label>: that widget as the palette adds it, alone
in a new blank page (app bar, Column), nothing selected, as the original's
WidgetsTest page shows one dropped widget (rebuild-after/22-widget-captures).
```

## ligne 1278 — `if let Some(r) = ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new("canvas_capture_rect"))) {`

```text
Where the device screen sits, to crop it beside the original's capture.
```
