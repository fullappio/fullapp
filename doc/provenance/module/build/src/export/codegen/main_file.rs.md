# module/build/src/export/codegen/main_file.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 6 — `pub fn app_text_selection(project: &Project) -> bool {`

```text
App Details "Enable Text Selection" (projectHasAppWideTextSelection 0x41d0a4).
```

## ligne 62 — `let clamp = crate::setting::general::app_details::text_scale_clamp(project);`

```text
Update Text Scaling Factor: the factor the action set scales the app's text (crate::action::export), within App
Details' Min and Max Text Scaling Factor (the original's MediaQuery textScaler clamp, pp+0x1b960).
```

## ligne 110 — `t.push_str(&format!("        '/': (context) => SelectionArea(child: {initial}()),\n"));`

```text
_wrapPageInSelectionAreaCode (0xf81834).
```

## ligne 286 — `let margin_xy: Vec<f32> = setting::navbar::MARGIN.str(project).split(',').filter_map(|v| v.trim().parse().ok()…`

```text
The floating bar's margin (« navbar.margin », x,y, as the canvas draws it: settings_visual): it was 12 × 5 whatever
the setting, and VocoStar's bar across the width (0,0) left its pages 10 dp shorter in the app than on the canvas.
```
