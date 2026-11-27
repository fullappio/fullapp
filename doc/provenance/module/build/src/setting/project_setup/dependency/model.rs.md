# module/build/src/setting/project_setup/dependency/model.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::core::model::{Kind, Node, Project};`

```text
PROJECT SETUP › Project Dependencies, what the page edits and what the export does with it
(evidence/settings-parite-20261121/flutterflow/02-project-setup/06-project-dependencies).

- Custom pub dependencies (`deps.custom`, rows `[name, constraint]` or `[name, "", source]` for a git or local
  path source written as YAML): checked as the original checks them, written to pubspec.yaml (`^1.2.3`, `1.2.3`,
  a range, `any`, or the source's YAML block).
- Custom class sources (`deps.classes`, rows `[uri, uri]`): library URIs exported by the generated
  `custom_classes.dart`.
- FullApp libraries (`deps.libraries`, rows `[name, project id, version]`): another local FullApp project
  published as a library (`lib.project_id`, `lib.published`, a copy of its content per version in
  `lib.release.<version>`). The dependent project keeps a copy of the library's content at the version chosen
  (`deps.library.<id>`), its pages' paths and nav bar items (`deps.library_pages`); the export adds the library's
  pages, components, custom code, pub dependencies and configuration file snippets to the app (`with_libraries`).
- « Dependencies are up to date » compares what pubspec.yaml depends on with what was last resolved
  (`deps.resolved`, written by « Update Dependencies »).
- pub.dev: suggestions and versions from its public API (`curl`, no credentials), kept in a local cache; an index
  embedded in the binary (`dependencies_pub_index.json`, read from pub.dev and the pub cache on 21/11/2026) answers
  offline and whenever the settings states are rendered (`settings_parity::rendering`), so they stay the same.
```
