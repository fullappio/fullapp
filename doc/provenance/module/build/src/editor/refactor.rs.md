# module/build/src/editor/refactor.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::*;`

```text
"Refactor Project" after "Create Commit" (Developer Menu): the original starts a refactor
session on the committed project ("Starting refactor session...") and opens its refactor view, an editor of the
project's YAML files with a search across files (Match Case, Match Whole Word, Use Regular Expression), a
replacement in every file ("Replace with...", "Replace All"), a commit of the changed files ("Create Commit (N)",
"No changes to commit.") and its cancelling ("Cancel the project refactor?", "All refactor progress will be lost.",
"Keep refactor", "Cancel refactor"). Labels are the original's (pool 0x150c30…0x150e80, 0xdd508…0xdd580,
0x195d30…0x195d48); the layout of its page isn't captured and is this app's (MECHANICS.md). The session lock that
keeps other editors out (acquireRefactorLock, "… is refactoring this project") is FlutterFlow's servers' and has no
counterpart for a project edited on one computer (RESTE_A_FAIRE.md § 1, « Impossible hors ligne »).

The changed files are kept as drafts until the commit, which applies them all to the project (or none, saying which
file can't be applied: crate::editor::data::yaml_edit::apply) and keeps a version with the commit message.
```
