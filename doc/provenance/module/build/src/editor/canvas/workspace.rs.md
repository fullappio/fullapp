# module/build/src/editor/canvas/workspace.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 70 — `let area = ui.available_rect_before_wrap();`

```text
panels/14-appevents/00-page: the bolt, then the title, its two lines and the button, as the original
centres them (1600 × 1000 window: 617, 655, 681/702, 743).
```

## ligne 139 — `pub(crate) fn resource_style(ui: &mut Ui) {`

```text
Dimensions and colours sampled from report captures 201–216, 300 and 361.
```

## ligne 278 — `let full = body.expand(4.0);`

```text
App Settings as the original lays it out (evidence/settings-parite-20261121, 1600×1000): the column's card
from 52 to 374 under the top bar (45), the page's card from 380 to 10 short of the window's edge, 47 down;
both end 966 down, over the status bar.
```

## ligne 287 — `if column { card_frame().fill(egui::Color32::from_rgb(0x15, 0x18, 0x1B)).stroke(Stroke::new(1.0, egui::Color32…`

```text
The original's cards: 0x15181b with a 0x2e333a edge (the column), 0x16181b with 0x23272d (the page).
```

## ligne 355 — `fn schema_list(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {`

```text
Data Schema's folder tree (the original's data_schema_folder_tree and data_schema_context_menu): Data Types and
Enums, each grouped by folder. "Create Folder" (0x3c84000) with "New Folder Name..." (0x412da60); right-click an
item for "Move to folder..." (0x3d6bf30) and "Move to New Folder" (0x42301d0).
```
