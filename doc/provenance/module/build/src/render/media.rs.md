# module/build/src/render/media.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 109 — `pub fn local_path(source: &str) -> PathBuf {`

```text
The file of a project's own media `source` on this computer. A project's media live with it: an imported file is
copied into `<project>.media/` beside the project file ([`storage_dir`], [`import_file`]), and a path is read

1. an absolute path as it is, when that file exists;
2. a relative path from the project file's folder (`medica.media/doctor_lea_….jpg`: the test projects of
   golden/project/, a project moved with its `.media` folder), else from the working folder (as before);
3. by its file name in the project's `.media` folder (an absolute path written on another computer, or into the
   `.media` folder of the project's old name: `/Users/…/my_ai_app-…-5.media/x.png`).

Nothing else: not an old export folder (`~/FullApp Projects/<package>/assets/images/`, which the code generator
rewrites), nor a search of the disk. Not found: the path as it is (the caller reports it missing).
```

## ligne 347 — `if ext == "frag" {`

```text
ShaderWrapperCodeGen._generateCustomCode (0x473f74): assetPath("shaders", …).
```

## ligne 717 — `let sync = std::env::var_os("FULLAPP_SYNC_MEDIA").is_some()`

```text
FULLAPP_SYNC_MEDIA: download before drawing, so a one-pass capture (the audit's) shows
the picture as a live editor does a moment later.
```

## ligne 789 — `pub fn paint_on_canvas(painter: &Painter, source: &str, rect: Rect, fit: ImageFit, radius: f32) -> ImageState …`

```text
A picture on the page canvas: while it loads or when it can't be read, nothing, as the
original's builder shows it (WidgetsTest captures) rather than a box of our own.
```

## ligne 1128 — `let title = if *bulk { format!("Delete {} assets?", sources.len()) } else { "Delete asset?".into() };`

```text
Original confirmDeleteMediaAssetV2 0x19bad54 and
_confirmBulkDeleteV2 0x19bdcb8 both await confirmation.
The separate typed DELETE ALL dialog does not belong to this path.
```
