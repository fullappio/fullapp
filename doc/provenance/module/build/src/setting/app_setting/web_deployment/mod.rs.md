# module/build/src/setting/app_setting/web_deployment/mod.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::FlowApp;`

```text
APP SETTINGS › Web Deployment as FlutterFlow Studio 7.2.44 draws it, measured on its captures
(evidence/settings-parite-20261121/flutterflow/03-app-settings/05-web-deployment, 1600×1000): the banner when Web is
off in Platforms, then seven bordered cards that fold (Site, Branding, Options, Build, Custom Headers, Custom Domain,
Deployment History), every label's tooltip, the fields' validation and the parts they reveal.

The settings are the project's (`project.settings`, per environment as every deployment setting:
`dev_environment::connection`); their effect on the exported code is in `web_deployment_export.rs`
(web/index.html, web/manifest.json, web/flutter_bootstrap.js, the URL strategy in main.dart, the pages' titles and
the images' CORS proxy). The colour picker and the asset list are in `web_deployment_picker.rs`.
```

## ligne 61 — `const INFO_FILL: Color32 = Color32::from_rgb(0x1C, 0x1E, 0x28);`

```text
Colours sampled on the captures (03-page-bas, 08-hover-learn-more, 09-hover-connect, 24-cors-deploy-firebase).
```
