# module/build/src/setting/app_setting/mobile_deployment.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::FlowApp;`

```text
APP SETTINGS › Mobile Deployment as FlutterFlow Studio 7.2.44 draws it, measured on its captures
(evidence/settings-parite-20261121/flutterflow/03-app-settings/04-mobile-deployment, 1600×1000): Deployment
Source, Version, the App Store (App Store Connect, Privacy Manifest, Deployment History) and the Google Play Store
(Google Play Console, Advanced Settings, Deployment History), with the original's validations and tooltips.

The settings are the project's (`project.settings`; the deployment's own per environment, as
`dev_environment::connection` scopes them). Their effect on the exported code is here too: the pubspec's
`version: x.y.z+n` (Android's versionName/versionCode and iOS's build name/number follow it), the release signing
with the upload keystore (`android/key.properties`, `signingConfigs.release`) and iOS's privacy manifest
(`ios/Runner/PrivacyInfo.xcprivacy`, in the Runner target's resources). Uploads to the stores are FlutterFlow's
build servers': Deploy says how to build and upload locally instead.
```

## ligne 67 — `const LINK: Color32 = Color32::from_rgb(0x7F, 0x74, 0xF9);`

```text
Colours sampled on the captures.
```
