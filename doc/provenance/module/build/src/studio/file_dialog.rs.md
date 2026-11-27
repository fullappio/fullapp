# module/build/src/studio/file_dialog.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use std::path::PathBuf;`

```text
The app's file dialogs (open, open several, choose a folder, save as), over `rfd::FileDialog`.

Every dialog of the app goes through here so that a test never opens a native one: under `cargo test` nothing
is shown and the dialog answers what the test asked it to (`answer`), else nothing, as if cancelled. rfd's macOS
backend panics when a dialog is opened off the main thread ("You are running RFD in NonWindowed environment…"),
which a test's thread is: the left-tab monkey test failed there on Download screenshot.
```
