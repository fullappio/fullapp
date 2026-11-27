# module/build/src/setting/integration/maps.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::FlowApp;`

```text
INTEGRATIONS › Google Maps as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/
06-integrations/06-google-maps): no switch, the folding « API Keys » card and its three keys (Android, iOS, Web),
shown in clear, each with its « × »; a long key wraps and its field grows.

The keys are `maps.android`, `maps.ios` and `maps.web`; a project with a Google Map gives them to the SDK
(AndroidManifest.xml's com.google.android.geo.API_KEY, the AppDelegate's GMSServices.provideAPIKey,
file_editor::with_google_maps; web/index.html's Maps script, platform_scaffold).
```

## ligne 55 — `fn a_long_key_wraps_at_flutters_line_breaks() {`

```text
A long key wraps as Flutter wraps it (capture 06-integrations/06-google-maps/10-cle-longue): after the dashes,
but never between « - » and a digit, the text and its characters unchanged.
```
