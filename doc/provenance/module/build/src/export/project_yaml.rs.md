# module/build/src/export/project_yaml.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::core::model::{Component, Node, Project, VarType, Variable};`

```text
Developer Menu › "Download Project YAMLs" (round14/download-yamls.png: the original saves
`<project id>_yamls.zip` in Downloads and says "YAMLs downloaded!"). The archive follows the
original's layout (its 458 files for "My App"): folders.yaml, app-details.yaml, app-state.yaml,
app-constants.yaml, data-structs/id-<key>.yaml, the theme and settings files, custom code
(custom-actions/id-<key>.yaml with action-code.dart…), page/id-Scaffold_<key>.yaml with page/id-Scaffold_<key>/
page-widget-tree-outline.yaml and one node/id-<Type>_<key>.yaml per widget with its trigger_actions, the same for
components (whose tree is component-widget-tree-outline.yaml).

Since 18/11 it holds the whole project (it held names, keys, the tree, data types, a few props of eight widget
types and a few settings): every setting of every widget, page and component, every action, the theme, state,
constants, data, enums, custom code, API calls, settings… in the original's shapes where they are known (the fields
`ff_import` reads, checked on a real archive) and its conventions elsewhere (see « the complete archive » below).
`project_yaml_read` reads it back to the same project; "Project YAMLs" (crate::editor::data::yaml_edit) applies any edited file.
```
