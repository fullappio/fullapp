# module/build/src/gate/baseline.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::core::model::{Node, Project};`

```text
Starting measurements of PLAN_MIGRATION.md (phase 0): how long the generator takes and how much an agent has to
read, on the test projects of golden/project and the kitchen sink.

    cargo test --release baseline -- --ignored --nocapture
```

## ligne 100 — `fn widget_weight() {`

```text
What one widget weighs in memory (its `Node`, its props and everything they hold) and in the saved file (its part of
the compact widget trees), on average per test project: PLAN_MIGRATION.md, phase 4 (props by kind).

    cargo test widget_weight -- --ignored --nocapture
```

## ligne 130 — `fn props_inventory() {`

```text
The stored fields of `WidgetProps` by widget kind, for the props by kind (PLAN_MIGRATION.md, phase 4): the fields its
registry props are stored in (`PropSpec::fields`), its spec rows (`WidgetSpec::rows`), and the fields the test
projects and a new widget of the kind set (different from `WidgetProps::default`) that no registry prop covers.

    cargo test props_inventory -- --ignored --nocapture
```
