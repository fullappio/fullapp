# module/build/src/setting/project_setup/environment/page.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::FlowApp;`

```text
PROJECT SETUP › Dev Environments as FlutterFlow Studio 7.2.44 draws it, measured on its captures
(evidence/settings-parite-20261121/flutterflow/02-project-setup/07-dev-environments, 1600×1000): the environments
(Production, then the ones added, each renamed or deleted from its card), the environment chosen being the
project's active one, and the environment values (a name and a type shared by every environment, a value per
environment, private or not), each edited in place.

The project keeps them where it always did: the environments after Production and Development in the rows of
`env.manage` (crate::setting::project_setup::environment::model::environments), the active one in `Project::current_env`, the values in
`Project::env_values` (one per environment, in that order). The export writes the active environment's public
values (crate::editor::data::schema::env_file, crate::editor::data::schema::env_asset); the Issues panel says a value left empty in an
environment (`missing_values`, FlowApp::project_issues).

Where the original falls short, FullApp does what it says: a value's trash deletes it, a name differing only by its
case is already used, a value's name has a limit, the reserved word message is whole. FullApp has no paid plan: no
limit on the number of environments, no « Upgrade ».
```

## ligne 48 — `const BADGE_FILL: Color32 = Color32::from_rgb(0x23, 0x27, 0x2D);`

```text
Colours sampled on the captures.
The environment's badge beside « Environment Values ».
```
