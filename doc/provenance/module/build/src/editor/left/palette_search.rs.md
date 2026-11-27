# module/build/src/editor/left/palette_search.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `pub const MATCH_THRESHOLD: f64 = 2.0; // Boxed Double at PP+0x23bb0.`

```text
Installed 7.2.41 named-item search: 0x1f58ab4 / 0x1f58c7c.
Scorer 0x1497740, Jaro-Winkler 0x1497d1c, strict filter 0x14ab8d8.
See MECHANICS.md and evidence/deep-function-pass20261111 for original bytes.
```

## ligne 5 — `pub const MATCH_THRESHOLD: f64 = 2.0;`

```text
Boxed Double at PP+0x23bb0.
```

## ligne 7 — `fn sentence_case(name: &str) -> String {`

```text
ReCase 0xecfb0 and 0x15b6404. Its uppercase boundary is ASCII [A-Z].
```

## ligne 102 — `pub fn action_items<'a, T>(items: impl Iterator<Item=&'a T>, name: impl Fn(&T) -> &str, query: &str) -> Vec<&'…`

```text
main.dart's action chooser (0x2340a58 / 0x1939838) indexes one raw
action name, with no prefix override, and calls fastSearch at PP+0x23bb0.
Empty input retains source order; stable score ties are a local choice.
```

## ligne 115 — `pub const VARIABLE_MATCH_THRESHOLD: f64 = 1.0;`

```text
Variable hierarchy: 0x16125dc calls fastSearch with PP+0x1d808 = 1.0.
Unlike named items, fromTerms (0x230d9a0 / 0x1498680) uses each display
name/alias as-is and term-score-map 0x14976ac passes alwaysMatchPrefix=false.
```

## ligne 121 — `query.is_empty() || name.to_lowercase().contains(&query.to_lowercase())`

```text
_filterHierarchy 0x161279c retains literal name/alias matches as well
as fuzzy hits, and keeps their descendants in hierarchy order.
```
