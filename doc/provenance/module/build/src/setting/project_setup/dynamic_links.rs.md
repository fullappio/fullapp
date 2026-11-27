# module/build/src/setting/project_setup/dynamic_links.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::core::model::Project;`

```text
DYNAMIC LINKS > Setup, Links and Analytics as FlutterFlow Studio 7.2.44 lays them out
(evidence/settings-parite-20261121/flutterflow/04-dynamic-links, 1600×1000).

In the original Dynamic Links is a paid add-on: its switch is greyed, the « Add-on » badge opens an offer, Links and
Analytics show an empty card until it is on. FullApp sells nothing: the same page, texts and empty cards while it
is off, but the switch works. On, Setup asks for what FullApp needs to make links that open the app (the domain
that hosts them, the Android certificate, the Apple team), Links lists and makes the project's links
(`https://<domain>/<page route>?<parameters>`), and the export gets them: Android App Links and iOS Universal Links
for the domain, and the two files the domain serves (`web/.well-known/assetlinks.json`,
`web/.well-known/apple-app-site-association`). Counting clicks needs the server that hosts the domain: Analytics
says so.
```

## ligne 155 — `pub fn open_dialog(ctx: &egui::Context) {`

```text
Opens « Create a link » (the audit's screenshot of it).
```
