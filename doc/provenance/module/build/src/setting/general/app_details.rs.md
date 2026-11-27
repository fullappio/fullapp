# module/build/src/setting/general/app_details.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::FlowApp;`

```text
GENERAL › App Details as FlutterFlow Studio 7.2.44 draws it, measured on its captures
(evidence/settings-parite-20261121/flutterflow/01-general/01-app-details, 1600×1000): every row's place, the
fields' validation while typing and on leaving, the lists, the folding sections and the label tooltips.
The settings are the project's (`project.settings`); their effect on the exported code is in codegen and
file_editor (routes, deep linking, transitions, text scaling, names per platform).
```

## ligne 18 — `pub const ROUTING_TUTORIAL: &str = "https://www.youtube.com/watch?v=WHSe-fzhREI";`

```text
The original's TutorialLinkWidget beside « Routing & Deep Linking » (pp+0x12e8e8).
```

## ligne 38 — `pub const SCHEME_ERROR: &str = "Can only contain letters, numbers, +, ., or -";`

```text
The original's messages (pp+0x14d028, pp+0x14d048).
```

## ligne 163 — `pub fn android_deep_link(p: &crate::core::model::Project) -> String {`

```text
The deep linking part of the main activity in AndroidManifest.xml, as the original writes it
(pp+0xb238…0xb230): Flutter's handling flag and the `<scheme>://<host>` intent filter.
```

## ligne 170 — `pub fn ios_deep_link(p: &crate::core::model::Project) -> String {`

```text
The deep linking keys of Info.plist (pp+0x7718…0x7740): the URL type of `<scheme>://<host>` and Flutter's flag.
```
