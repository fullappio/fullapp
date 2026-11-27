# module/build/src/gate/settings_parity.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::{FlowApp, LeftTab, View};`

```text
`fullapp --audit <dir> --settings-parity [--only <motif>]`: the Settings & Integrations states of
`golden/settings_parity/*.json` replayed without a window and drawn with the audit's CPU rasterizer, one
`<dir>/<capture>.png` (and the texts drawn, `<capture>.txt`) per state, to lay over the original's capture of the
same name (evidence/settings-parite-20261121/flutterflow/<capture>.png).

A state: `{"capture": "01-general/01-app-details/04-override-transition-on", "section": "App Details",
"settings": {"routing.override_transition": "true"}, "project": {"name": "mytesta"}, "steps": [...],
"size": [1600, 1000]}`. The project is a new blank one named « mytesta » (what the original's captures show).
Steps, played in order on the frames drawn (each reads the previous frame's texts):
`{"scroll": -400}` (right panel; negative = down), `{"scroll_left": -300}` (the settings column),
`{"click": "text", "dx": 0, "dy": 0, "nth": 0}`, `{"double_click": "text"}`, `{"right_click": "text"}`,
`{"click_at": [x, y]}`, `{"hover": "text", "dx": 0, "dy": 0}`, `{"hover_at": [x, y]}`, `{"type": "abc"}`,
`{"key": "Escape" | "Enter" | "Backspace" | "Tab" | "Cmd+A" | "End" …, "times": 1}`, `{"wait": 10}` (frames),
`{"blur": true}` (the focused field loses the focus, as a click in an empty area), `{"wheel": -120, "at": [x, y]}`
(= `{"scroll": -120, "at": [x, y]}`, the wheel over a point). The keys' modifiers are held in the input's state
while the key is pressed, so `{"key": "Cmd+Z"}` reaches the app's shortcuts. A screenshot the app asks for
(fullapp_ui::backdrop) is drawn and given back on the next frame, as the window does.
`"project"` may also add pages (`"pages": ["SecondPage"]`), their nav bar items (`"nav_items": true`) and test
images (`"assets": ["test-asset.png"]`, cited by a setting as `"@asset:test-asset.png"`); `"projects"` lists other
local projects (files under the states folder).
A text may be bounded like panel_parity's: `"x>380,y<500:Docs"` (the first match whose centre fits).

`"panel": "explorer"` opens the editor on a page with the File Explorer & Widget Tree panel instead of a settings
page. The project is then prepared as the original's: `"project": {"pages": ["SecondPage"], "page_title":
"Page Title", "folders": [{"name": "pages", "pages": ["HomePage"], "open": false}], "open": "SecondPage",
"children": {"Column": ["Text"]}}` (see OUTIL-EXPLORER.md next to the section's evidence).
With it, `"select"` picks what the panel on the right shows, as a click on its Widget Tree row does: `"page"` (the
open page, its Scaffold) or a row's label (`"Column"`, `"AppBar"`, `"Text"`; `"Text#1"` for the second row of that
label); `"tab"` opens a tab of that panel by its tooltip (`"Actions"`, `"Backend Query"`, `"Generate Dynamic
Children"`, `"Animations"`, `"State Management"`, `"Documentation & Accessibility"`).
`"project": {"add": "Container"}` adds a widget to the open page's Column and selects it (see `add_widgets`).
`"panel": "datatypes" | "appvalues" | "api"` opens the left rail's Data Types, App Values or API Calls section on
the original test project: `Appointment` and `Todo` data types, the persisted `appointments` list, no API call.
`"panel": "firestore"`, `"cloud-functions"` or `"app-events"` opens the editor's left panel of that name (the
Firestore collections, the Cloud Functions list, the App Events list), its project emptied as the original's test
project is (see `panel_parity`).
```

## ligne 247 — `pub fn start_project(name: &str) -> crate::core::model::Project {`

```text
The project the original's captures were made on: a new blank project named « mytesta », as « Create Blank » makes it.
```

## ligne 298 — `screenshot: Option<egui::Event>,`

```text
A screenshot the app asked for (fullapp_ui::backdrop), given back on the next frame as the window would.
```

## ligne 450 — `fn seed_panel(project: &mut crate::core::model::Project, panel: Option<&str>) {`

```text
The original test project's data, as the captures of panels 07 to 09 show it: `Appointment` (six fields) and
`Todo` data types, the persisted `appointments` app state list, no enum and no API call.
```

## ligne 503 — `let value = if let Some(name) = value.strip_prefix("@asset:") { media.get(name).cloned().unwrap_or_default() }`

```text
"@asset:test-asset.png": the media file the state's project holds under that name; "@page:SecondPage": the id
of the state's page of that name (a page chosen in a list).
```

## ligne 628 — `let (label, nth) = match select.rsplit_once('#') { Some((l, n)) => (l, n.parse().unwrap_or(0)), None => (selec…`

```text
A click on the Widget Tree row (left of 380, under the tree's head), then the pointer leaves the window as the
original's did before each capture.
```

## ligne 775 — `fn test_media(state: &State, dir: &Path) -> Result<std::collections::BTreeMap<String, String>, String> {`

```text
The test images a state's project holds (`"project": {"assets": ["test-asset.png"]}`): 512 × 512 PNGs of the blue the
original's test image shows (0x366ad2), written under `<dir>/_media`, by name → source.
```

## ligne 799 — `if std::env::var_os("FULLAPP_SYNC_MEDIA").is_none() { std::env::set_var("FULLAPP_SYNC_MEDIA", "1"); }`

```text
A web picture, a Lottie or a Rive file is downloaded before the frame is drawn (one pass per state), as the
original's capture shows it once loaded (widgets: 41-lottieanimation, 47-mediadisplay, 48-riveanimation).
```

## ligne 803 — `let chosen: Vec<&State> = states.iter().filter(|s| only.is_none_or(|o| s.capture.contains(o) || s.file.contain…`

```text
The motif matches the capture's name or the states file's (`--only explorer-` : every state of that section).
```

## ligne 818 — `pub fn vignettes(width: u32) -> Result<(), String> {`

```text
`fullapp --vignettes <width>`: each stdin line "source.png<TAB>vignette.jpg" made a JPEG that wide (for
script/parite_settings.py where Pillow is missing).
```

## ligne 909 — `let states = load(&states_folder()).unwrap();`

```text
The tool answers the app's screenshot as the window does: the page behind the wizard is drawn blurred
(fullapp_ui::backdrop), not veiled.
```

## ligne 1142 — `fn glyph_sheet() {`

```text
`GLYPHS=family:e900:ea00 OUT=sheet.png cargo test glyph_sheet -- --ignored`: a sheet of a font's glyphs with their
code points, to find the original's icon among them.
```
