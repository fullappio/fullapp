# module/build/src/setting/app_setting/auth.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::FlowApp;`

```text
APP SETTINGS › Authentication as FlutterFlow Studio 7.2.44 draws it, measured on its captures
(evidence/settings-parite-20261121/flutterflow/03-app-settings/01-authentication, 1600×1000): Enable
Authentication, the type (Unset, Firebase, Supabase, Custom) and its banner, the Initial Page card, the Sign In
Providers guides with Facebook's fields, the Custom Authentication Settings and the label tooltips; the problems
the original lists for them; their effect on the exported code (the opening page, Custom authentication's
session kept on the device, Facebook's keys in AndroidManifest.xml, strings.xml and Info.plist).

The settings (`project.settings`): `auth.enabled`; `auth.type` (« Unset », « Firebase Auth », « Supabase »,
« Custom »; a project without the key is an older one, read as Firebase Auth as everywhere else); `auth.entry_page`
(« » while no page is chosen here, else the page's id, which also becomes `project.initial_page`; a project without
the key is an older one whose entry page is `project.initial_page`); `app.logged_in_page`;
`auth.facebook_app_name`, `auth.facebook_app_id`, `auth.facebook_client_token`; `auth.persist`,
`auth.secure_storage`, `auth.associate_data`, `auth.user_data_type`.
```

## ligne 37 — `pub const CHOOSE_TYPE: &str = "Choose an authentication type to set up sign in.";`

```text
The original's messages (banners and issues panel, captures 03, 05, 08, 24, 25, 36).
```
