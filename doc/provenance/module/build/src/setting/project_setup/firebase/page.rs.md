# module/build/src/setting/project_setup/firebase/page.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::setting::project_setup::firebase::export as fx;`

```text
PROJECT SETUP > Firebase as FlutterFlow Studio 7.2.44 lays it out
(evidence/settings-parite-20261121/flutterflow/02-project-setup/02-firebase, 1600×1000): "Create a new project or
connect an existing one" (Sign in with Google, the setup wizard), then the folding sections Advanced Settings
(Cloud Functions region, Firestore Database ID), Remote Config (its parameters' table and the Add Parameter
dialog), Crashlytics, App Check (reCAPTCHA keys, debug token, Android and iOS providers) and Performance
Monitoring.

Signing in with a Google account is FlutterFlow's service: FullApp connects a Firebase project from its own
configuration files (the wizard's second step, which "Sign in with Google" opens), and everything else is local:
the settings are the project's, and `firebase_export` turns them into the exported app's code.
```

## ligne 47 — `pub fn firestore_collection_issues(p: &Project) -> Vec<(u8, String)> {`

```text
The original's Firestore errors before the settings pages' (FlutterFlow 7.2.44, captures
06-integrations/04-algolia/09, 16, 18, 28): a collection without fields, its name with a capital as the panel shows it.
```

## ligne 57 — `pub fn firestore_project_issues(p: &Project) -> Vec<(u8, String)> {`

```text
After the settings pages': a project with Firestore collections needs Firebase's configuration files (error), and
its Firestore rules, which FullApp never deploys (it has no Firebase account: the warning stays, as the
original's until a deployment; capture 06-integrations/04-algolia/10).
```

## ligne 567 — `if !fullapp_ui::backdrop::show(ctx, Id::new("firebase-wizard")) {`

```text
The original blurs the window behind (fullapp_ui::backdrop); the wizard waits for the capture of the window without it.
```
