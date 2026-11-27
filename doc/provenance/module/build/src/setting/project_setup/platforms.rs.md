# module/build/src/setting/project_setup/platforms.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::FlowApp;`

```text
PROJECT SETUP › Platforms as FlutterFlow Studio 7.2.44 draws it, measured on its captures
(evidence/settings-parite-20261121/flutterflow/02-project-setup/04-platforms, 1600×1000): the four folding cards
(Target Platforms, Advanced Android / iOS / Web Settings), every row's place from its card's top, the locked
Android and iOS switches, the desktop platforms' alpha warnings, the fields' validation, the lists and the
tooltips as the original breaks their lines.

The settings are the project's (`project.settings`, keys kept from the earlier page: `platform.*`, `android.*`,
`ios.*`, `web.*`); their effect on the exported app is in `platform_settings` (platform folders, Gradle, Podfile,
Xcode project, styles.xml, main.dart's URL strategy, web/flutter_bootstrap.js, the CORS proxy of network images).
Where the original keeps an invalid value without a word (a version that isn't one, a Compile SDK under the
Minimum SDK, a proxy URL that isn't a URL), FullApp says why under the field and doesn't keep it.
```

## ligne 20 — `const HINT: Color32 = Color32::from_rgb(0x50, 0x52, 0x55);`

```text
A field's hint in the Android and iOS cards (sampled #4F5254 on the captures), darker than a label.
```

## ligne 255 — `kit::goto(ui, origin + 92.0);`

```text
The first card's top 92 under the page card's inside (140.5 on the captures).
```
