# module/build/src/setting/integration/onesignal.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::FlowApp;`

```text
INTEGRATIONS › OneSignal as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/
06-integrations/09-onesignal): « Enable OneSignal », the banner « OneSignal needs Firebase Authentication. » and
Open Authentication while the project doesn't sign in with Firebase, the folding « OneSignal Credentials » card
(App ID; API Key and Organization API Key with their eye) and « Deployment Status ».

The settings are `onesignal.enabled`, `onesignal.app_id`, `onesignal.api_key` and `onesignal.organization_key`;
turning OneSignal off resets them (« One Signal Settings: reset to default »). The original's error names the
Organization API Key « User Key »: FullApp names it as the field does. The exported Cloud Functions read them
(functions/onesignal.js, action_exports_files).
```
