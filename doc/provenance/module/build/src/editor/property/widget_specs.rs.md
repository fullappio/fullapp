# module/build/src/editor/property/widget_specs.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::core::model::{ColorRef, Kind, WidgetProps};`

```text
Settings of the specialised widgets, as the live captures of the test page "My App ›
ModulesTest" show them (evidence/original-screens20261113/right/<widget>/, read with
page-view-deep20261113/ocr_sections.py: labels in order, the values shown by default, switch
states). Each row is drawn by right.rs (`spec_ui`) and its value kept in `WidgetProps::spec` as text;
the export reads the values back with the accessors below. Defaults are the captures' unless a
row says it is estimated.
```

## ligne 99 — `pub fn title(kind: Kind) -> Option<&'static str> {`

```text
The section title of a spec-drawn widget (captures), when it differs from "<Kind> Properties" (`WidgetSpec::title`).
```
