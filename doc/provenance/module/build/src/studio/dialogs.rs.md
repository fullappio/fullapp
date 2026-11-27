# module/build/src/studio/dialogs.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 271 — `let frame = egui::Frame::new().fill(PANEL).stroke(egui::Stroke::new(1.0, BORDER)).corner_radius(12).inner_marg…`

```text
"New Page" / "New Component" (dialogs/new-page-dialog-crop.png): name, description, Cancel,
Create Page / Create Component.
```

## ligne 591 — `let mut items: Vec<(String, Cmd)> = vec![`

```text
FlutterFlow's command palette, in its order (captures 01-palette/40-search-command, 22/11): the settings,
theme and Add commands first, the page and widget commands below them.
```

## ligne 649 — `items.push(("View All Pages".into(), Cmd::ViewAllPages));`

```text
viewAllPages (0x13e7204) opens the page browser; App string 0x3f10170.
```

## ligne 654 — `items.push((if app.dashboard.light { "☾  Dark Mode".into() } else { "☀  Light Mode".into() }, Cmd::BuilderThem…`

```text
The builder's own look (round13/cmd-dark.png): "Light Mode" while dark, "Dark Mode" while light.
```

## ligne 737 — `pub fn download_warning(app: &mut FlowApp, ctx: &egui::Context) {`

```text
"Download code?" before downloading a project with errors (round18/download-code.png).
```
