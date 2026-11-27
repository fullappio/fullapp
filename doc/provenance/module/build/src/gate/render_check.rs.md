# module/build/src/gate/render_check.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `mod tests {`

```text
Diagnostic: which property edits change what the canvas draws. For every widget with a property
sheet, each sheet row and the common style fields are changed one at a time and the drawn shapes
compared. `cargo test --release render_check -- --nocapture` prints the edits the canvas ignores.
```
