# module/build/src/render/rive/paint/images.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 113 — `let image = SkImage::from_encoded(Data::new_copy(&bytes)).and_then(|i| i.make_raster_image(None, None));`

```text
Decoded with its colour profile (a Display P3 screenshot stays P3): the engine converts each sample into
the sRGB surface when it draws.
```
