# module/build/src/widget/stored_tests.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 174 — `fn module_reads() {`

```text
Prints, for each widget module, the stored fields its code reads (`p.<field>`, `props.<field>`) that aren't the own
fields of every kind the module describes: to read by hand (a read under a condition on another field escapes
`a_kind_reads_only_its_own_fields`; a module's helper may serve another kind). `cargo test module_reads -- --ignored --nocapture`
```
