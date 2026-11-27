# module/build/src/setting/integration/sqlite.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::FlowApp;`

```text
INTEGRATIONS › SQLite as FlutterFlow Studio 7.2.44 draws it, measured on its captures
(evidence/settings-parite-20261121/flutterflow/06-integrations/02-sqlite, 1600×1000): « Enable SQLite », the three
tabs (Configuration, Read Queries, Update Queries), the folding « Database » card (Database Name, filtered as it is
typed; Database File (.db), an asset of the project, and Upload asset), the query lists and the « New SQLite
query » dialog (Query name, the SQL editor with its line numbers and keywords, Variables and Output columns: name,
one of the nine types, List, Nullable — List hides Nullable — the filter, the row that folds) and « Discard new
query? » when there is something to lose.

The settings are the project's: `sqlite.enabled`, `sqlite.name`, `sqlite.database` (the asset's source),
`sqlite.read_queries` and `sqlite.update_queries` (JSON, `SqlQuery`). Turning SQLite off keeps them, as the
original. The exported app opens the database from its asset under the name given, and has a function per query
(`export_files`: lib/backend/sqlite/, sqflite and path in pubspec.yaml, SQLiteManager.initialize() in main.dart).
```
