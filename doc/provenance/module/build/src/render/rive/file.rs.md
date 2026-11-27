# module/build/src/render/rive/file.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 247 — `if std::env::var_os("FULLAPP_SYNC_MEDIA").is_some() {`

```text
FULLAPP_SYNC_MEDIA: read before drawing, as a one-pass capture needs (crate::render::media::load).
```

## ligne 264 — `pub fn load_now(source: &str) {`

```text
Reads the file now (screenshots of the panel shouldn't catch it loading).
```
