# module/build/src/gate/marketplace_compile.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use std::collections::BTreeMap;`

```text
The marketplace compile check: every archive of the local marketplace imported as « Clone for Free » does, its
Flutter code exported as Test Live exports it (`codegen::export`), then its packages resolved from the pub cache
and the code analysed (`dart analyze`), several templates at a time; `--build-web` also compiles the web app of
some of them (`flutter build web`, as Test Live does). The templates are those of a marketplace folder (their
sources, `marketplace_bench::Source::all`), else the archives of a folder of zips. Each template's Flutter project is removed once measured
(the code of one that doesn't compile is kept, without its packages and build, to read its errors).

`fullapp --marketplace-compile <marketplace-local | folder of zips> [--only <id>,…] [--jobs <n>] [--build-web all|<every n>|<id>,…]
 [--work <folder>] [--json <report.json>] [--flutter-sdk <folder>] [--keep]`

It ends with a non-zero status when any template has a Dart error (or didn't import, export, resolve or build).
```
