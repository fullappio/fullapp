# module/build/src/editor/property/page_panel.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::{Editing, FlowApp};`

```text
The properties panel of a page (its Scaffold selected in the Widget Tree), as FlutterFlow Studio 7.2.44 draws it
(evidence/parite/proprietes/flutterflow/01-page): the Page Parameters / Route Settings / Page Imports cards above
the panel, each unfolding in place; the head (« Scaffold » and its ID, the page's name with its checks, Duplicate,
Delete and its dialog, the description); and the properties: Visibility (Opacity), Page (Scaffold) Properties,
Nav Bar Item Properties and Additional Flutter Properties, with the search that keeps the rows it finds.
```

## ligne 114 — `fn switch(ui: &mut Ui, right: f32, cy: f32, on: bool, id: Id) -> Response {`

```text
The 30 × 18 switch at the right of a row.
```

## ligne 174 — `fn checkbox(ui: &mut Ui, left: f32, cy: f32, on: bool, label: &str, id: Id) -> (bool, f32) {`

```text
A 16 × 16 checkbox and its label; whether it was clicked.
```

## ligne 710 — `let size = vec2(400.0, 120.0);`

```text
400 × 120 in the window's middle, the title 23 in and 35 down, No and Yes 65 down at its right.
```

## ligne 951 — `let group = Rect::from_min_size(pos2(row.right() - 102.0, row.center().y - 16.0), vec2(64.0, 32.0));`

```text
[independent | uniform], 64 × 32, 8 left of the switch.
```
