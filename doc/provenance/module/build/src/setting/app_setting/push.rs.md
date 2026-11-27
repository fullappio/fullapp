# module/build/src/setting/app_setting/push.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::FlowApp;`

```text
APP SETTINGS › Push Notifications as FlutterFlow Studio 7.2.44 draws it, measured on its captures
(evidence/settings-parite-20261121/flutterflow/03-app-settings/02-push-notifications, 1600×1000): Enable Push
Notifications, Allow Scheduling and its Scheduler Granularity, Automatically Prompt Users for Permission and, off,
the banner that opens the Permissions page, the folding Deployment Status; the problems the original lists; their
effect on the exported code (the permission asked or not when the user signs in, the scheduled sending in the
Cloud Functions).

The settings (`project.settings`): `push.enabled`, `push.scheduling`, `push.granularity` (« 1 minute »,
« 5 minutes », « 15 minutes », « 1 Hour »), `push.permission_on_launch`.

The original turns the Notifications permission on without a message when Automatically Prompt is turned off
(and leaves it on: an error stays after Push is turned off). FullApp leaves the Permissions page alone: the banner
says what to do and opens it.
```

## ligne 29 — `pub const ERROR_CONFIG: &str = "Push Notifications Config — In order to use push notifications, the project mu…`

```text
The original's issues panel (capture 08).
```
