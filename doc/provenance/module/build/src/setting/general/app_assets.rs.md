# module/build/src/setting/general/app_assets.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::FlowApp;`

```text
GENERAL › App Assets as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/
01-general/02-app-assets): four folding cards, Splash, Launcher Icon, Android Adaptive Icon and Error Image, each
with its « Select asset » picker; the splash's image reveals its fit, size, minimum duration, colours and a phone
preview; the adaptive icon's foreground reveals the warning, its background type and preview.

The settings (`project.settings`): assets.splash_image, assets.splash_fit (Cover), assets.splash_width /
assets.splash_height (a number, « inf », or empty) with assets.splash_width_unit / …_height_unit (PX or %),
assets.splash_duration (ms, empty = 1000), assets.splash_color (Transparent), assets.preloading_color (Unset),
assets.launcher_icon, assets.adaptive_icon, assets.adaptive_background_type (Unset, Color, Image),
assets.adaptive_background, assets.adaptive_background_image, assets.error_image. Their effect on the exported
code is in codegen::app_assets (launcher icons, splash, error image).
```

## ligne 37 — `pub const PHONE: egui::Vec2 = egui::Vec2::new(375.0, 812.0);`

```text
The phone the preview stands for: 375 × 812 points.
```

## ligne 181 — `pub fn preview(ui: &Ui, p: &crate::core::model::Project, phone: Rect) {`

```text
The splash as the generated app lays it out on a 375 × 812 phone, scaled into `phone`.
```

## ligne 396 — `let name = path.rsplit('/').next().unwrap_or("").trim_start_matches("Icon-App-").trim_end_matches(".png");`

```text
« Icon-App-83.5x83.5@2x.png » → 167.
```
