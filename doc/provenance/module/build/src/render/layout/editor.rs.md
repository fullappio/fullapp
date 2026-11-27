# module/build/src/render/layout/editor.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use super::build::{BuildCx, Mode, Special};`

```text
The editor's substitutions (conception § 3.8, decision 1 of 17/11): what the builder shows and the running app
doesn't — the hint in an empty widget, the blank 100 × 100 of an empty Wrap, the copies of a generated list.
`Mode::Builder` only; `Mode::Exact` (preview, T6, the layout dump) ignores them all.
```

## ligne 74 — `return Some(super::wrap::hint_leaf(cx, n, Some(Size::new(100.0, 100.0))));`

```text
An empty Wrap is a blank 100 × 100 on the original's canvas (WidgetsTest capture).
```

## ligne 78 — `return Some(super::wrap::hint_leaf(cx, n, Some(Size::new(200.0, 200.0))));`

```text
An empty Form a blank 200 × 200 (widgets/flutterflow/17-form-validation/01-ajout).
```
