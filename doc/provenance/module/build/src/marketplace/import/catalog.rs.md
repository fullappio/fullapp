# module/build/src/marketplace/import/catalog.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 9 — `const FEATURED: &[&str] = &["1Eeqnrfmq7mxFo2Y9B1Z", "ITGGXshlBT1ydLn42xDJ", "WfNCaCxXYzYt1jEofZmL", "ZVBmWMGpX…`

```text
Published cards in the marketplace's Featured collections at capture time.
```

## ligne 159 — `pub fn thumbnail(id: &str, cover: &Path) -> Option<PathBuf> {`

```text
The cover thumbnail of a listing (360 × 230 at most, JPEG), made from `cover` (a file of the marketplace's media)
when it is missing or older than the cover; None when the picture can't be read. It is named by the cover too
(`<id>-<start of the cover's name>.jpg`): a new cover (« Update marketplace ») gets its own.
```
