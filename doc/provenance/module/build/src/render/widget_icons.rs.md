# module/build/src/render/widget_icons.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::core::model::Kind;`

```text
Widget icons read from FlutterFlow Studio 7.2.41, with explicit font families.
The byte-matched getters, constant objects and font hashes are retained in
evidence/widget-icons20261111/reference.json. Private-use code points overlap
across fonts, so a glyph's numeric range must never choose its font.
```

## ligne 67 — `if name == "ListTile" { continue; }`

```text
ListTile's getter is the base class's (Icons.add, "inherited_default"); the live
original draws ▤ in its tree and panel head (right/00-explorer.png).
```
