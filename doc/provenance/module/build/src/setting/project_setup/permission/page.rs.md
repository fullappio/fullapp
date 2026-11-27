# module/build/src/setting/project_setup/permission/page.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::FlowApp;`

```text
PROJECT SETUP › Permissions as FlutterFlow Studio 7.2.44 draws it, measured on its captures
(evidence/settings-parite-20261121/flutterflow/02-project-setup/05-permissions, 1600×1000): the two guideline
links, the table of the nine permissions (a switch, the name bold when on, a message field that grows with its
text), the inline « Custom » form of « + Add Permission » and the custom permissions under the table.

The settings are the project's, under the keys the earlier pages and the FlutterFlow import already use:
`perm.<Name>` ("true"/"false"), `perm.<Name>.message`, and `perm.custom` (rows `[name, iOS key, Android name,
message, max SDK]`). Their effect on the export is `crate::setting::project_setup::permission::model::permissions` (AndroidManifest.xml,
Info.plist, the Podfile's permission_handler macros, InfoPlist.strings); the missing messages are listed in the
Issues panel by `issues` (crate::core::diagnostics).

Where FullApp does better than the original (same look): Add refuses a custom permission without a name or a
message, a message can be emptied (the field stays red with its warning, Issues lists the permission), a custom
permission opens in the same form when clicked, and the bin's deletion is undone by Undo like any change.
```

## ligne 49 — `const MESSAGE_W: f32 = 650.0;`

```text
Geometry measured on the captures (from the content's left edge x = 409 and the table card's edges).
the permission's name (467)
the switch (425)
the message column (692)
```

## ligne 228 — `let lines = lines_height(ui, &text, rect.width());`

```text
A single line centred (8 above it), several 6 under the top (the original's glyphs, measured).
```
