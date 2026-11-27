# module/build/src/import/flutterflow/data.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 225 — `pub fn folders(files: &BTreeMap<String, String>, project: &mut Project, page_ids: &HashMap<String, u64>, compo…`

```text
folders.yaml: the folders of the pages and components, inside one another as in the original (« pages › OnBoard,
main, Settings »), each page and component in its own. FlutterFlow's own custom code folder (`__ff_custom_code__`
and its Actions, Functions and Widgets) holds the project's custom code: FlutterFlow 7.2.44 lists it as
« CustomCode 44 » among the person's folders (VocoStar's 30 actions, 7 functions and 7 widgets).
```

## ligne 553 — `let label = match t.as_str() { "FADE" => "Fade", "RIGHT_TO_LEFT" => "Slide Left", "LEFT_TO_RIGHT" => "Slide Ri…`

```text
As App Details' Transition Type names them (7.2.44).
```

## ligne 883 — `pub fn code_export_media(archive: Option<&Path>, project_id: Option<&str>) -> Vec<PathBuf> {`

```text
The media of the project's code export beside the archive (FlutterFlow's « Download Code »: a folder named by the
project id, or holding a pubspec.yaml, with assets/images, videos, audios, jsons, pdfs, rive_animations): the
files the project uploaded, the ones no widget names too (VocoStar's 001-003.mp4, paywall.png). FlutterFlow's
placeholder favicon.png in each folder, the icons it makes from the app's settings and the fonts (declared apart)
aren't.
```

## ligne 912 — `pub fn own_media(project: &mut Project, dir: &Path, base: Option<&Path>) -> Result<usize, String> {`

```text
Every file the project names on this computer (its media, app assets, fonts, the images and animations of its
widgets): copied into `dir` as a media added by hand is (`media::import_file`), and named there, relative to
`base` when the folder is inside it (« vocostar.media/logo_<hash>.png », the same on every machine). Returns the
files copied.
```

## ligne 1062 — `assert_eq!(c.folder_tree().iter().map(|(i, d)| (c.folders[*i].name.as_str(), *d)).collect::<Vec<_>>(),`

```text
By name whatever the case, as FlutterFlow 7.2.44 lists them (evidence/vocostar-panels-20261120/flutterflow/01).
```
