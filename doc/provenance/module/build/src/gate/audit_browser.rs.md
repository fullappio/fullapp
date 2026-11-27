# module/build/src/gate/audit_browser.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 916 — `self.app.canvas.capture = Some((dir.join("downloaded-canvas.png"), rect, 1.0));`

```text
The validation adapter supplies its actual framebuffer in
place of the OS screenshot event. The production handler
performs the crop/save; the OS file picker is not exercised.
```

## ligne 1267 — `step(&mut session,&dir,json!({"kind":"source_name_input","value":"renamedStartup"}));`

```text
The original renames on Save (orig/08-custom-items): type the name, then Save.
```

## ligne 1306 — `step(&mut session,&dir,json!({"kind":"click","label":"\u{e18e}"}));`

```text
The trash beside the name asks first (orig/08-custom-items/23); a used action can't go.
```
