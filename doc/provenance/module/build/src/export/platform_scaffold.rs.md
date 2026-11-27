# module/build/src/export/platform_scaffold.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 43 — `pub fn web_index(project: &crate::core::model::Project) -> String {`

```text
`web/index.html` as FlutterFlow writes it: `flutter create`'s page with what the project needs in its head. A Google
Map loads the Maps JavaScript API with the web key (google_maps_flutter_web reads `google.maps` and stopped the app
with "Null check operator used on a null value" without it); a PDF Viewer loads pdf.js 4.6.82 (pdfx's web side);
Web Deployment's Page Title, SEO Title, Site Description, Social Share Image, Status Bar Color, Favicon, Allow Search
Engine Indexing (off: `noindex`) and Custom Headers. The strings are the original's (snapshot pool 0xb2298…0xb23a0).
```
