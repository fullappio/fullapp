# module/build/src/editor/data/schema.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 18 — `pub fn event_name_error(name: &str, others: &[String]) -> Option<String> {`

```text
Original appEventNameValidator 0x1791c74 and validAppEventCharacters 0x1791e50.
```

## ligne 46 — `const RESERVED: &[&str] = &[`

```text
Names an enum can't take: Dart's built-in types and keywords (the original refuses some with
"Enum cannot be named \"…\"", 0x3f974e0; this list is estimated).
```

## ligne 318 — `pub fn data_schema(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {`

```text
"Data Schema" (0x3ec49b0): Data Types and Enums.
```

## ligne 435 — `pub fn app_values(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {`

```text
App State and Environment Values ("Environment Values", 0x4238540).
```

## ligne 595 — `pub fn api_calls(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {`

```text
"API Calls" (0x3e2aef0): calls and API groups.
```

## ligne 1162 — `pub(crate) fn agent_name_error(name: &str) -> Option<&'static str> {`

```text
Original agent validator closure 0x1790e68 supplies maxCharacters=60;
0x179243c supplies [a-zA-Z ]. Shared validator 0x3d058c checks length first.
The original snapshot's complete reserved-word table remains unresolved.
```

## ligne 1346 — `pub fn test_pilot(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui, detail: bool) {`

```text
Resource navigation and editor for Test Pilot (reference captures 212–216).
```
