# module/screen/src/app/theme.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 85 — `pub(crate) fn register_fonts(fonts: &mut egui::FontDefinitions) {`

```text
The studio's interface fonts are Build's (Inter, Lucide, Material); the fonts users pick for
their screenshots are rendered by [`crate::render::text`].
```

## ligne 373 — `pub(super) fn swatch(ui: &mut Ui, rect: Rect, value: &mut String) -> bool {`

```text
A colour swatch as Build draws it (15 × 15, rounded, outlined) that opens egui's colour picker.
```
