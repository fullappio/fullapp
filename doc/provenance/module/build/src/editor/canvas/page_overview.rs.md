# module/build/src/editor/canvas/page_overview.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::render::widget_icons::IconPaint;`

```text
View All Pages / View All Components, in the canvas's place (FlutterFlow Studio 7.2.44,
evidence/parite/explorer/flutterflow/04-vue-toutes-pages). The device frames preference is kept on the desktop
(0x246cd00 / 0x1748b24 in 7.2.41); the cards draw the pages without running their actions.
```

## ligne 20 — `pub const BEZELS_PREFERENCE: &str = "__builder_v2_page_browser_bezels__";`

```text
0x246cd00 / 0x1748b24, object-pool entry +0x117230.
```

## ligne 40 — `const CARD_W: f32 = 165.0;`

```text
View All Pages (View All Components) as FlutterFlow Studio 7.2.44 shows it (evidence/parite/explorer/flutterflow/
04-vue-toutes-pages): a card 720 wide in the canvas's place, the panels on both sides staying; its title and count,
« + New page », × (Escape); the Pages / Components tabs, « Show device frames », the search (focused as it opens);
then the cards, 165 × 318 and 12 apart, each page drawn whole without its device, its name under it (the open page's
in violet with « Open », the others dimmed until the pointer rests on them).
```

## ligne 157 — `if ui.input(|i| i.key_pressed(egui::Key::Escape)) && (focused || response.lost_focus() || ui.memory(|m| m.focu…`

```text
Escape closes the view, even from the search (capture 08).
```

## ligne 192 — `fn empty(ui: &egui::Ui, card: Rect, glyph: char, message: &str) {`

```text
The empty view: its icon and line, centred in the card (captures 05, 06).
```

## ligne 199 — `fn cards(canvas: &mut CanvasView, page_overview: &mut PageOverview, editor: &mut Editor, ui: &mut egui::Ui, gr…`

```text
The cards: each page (or component) drawn whole in 165 × 318 without its device (with it, « Show device frames »),
its name under it. The open one is named in violet with « Open »; the others are dimmed until the pointer rests on
one (lifted 3 %, its name white, its « ⋯ » menu shown) or the search finds it first. Returns the one clicked.
```

## ligne 240 — `if root.children.is_empty() && matches!(root.kind, crate::core::model::Kind::Column | crate::core::model::Kind…`

```text
An empty page body: « Drag Widgets Into Column » in the card's middle, as the canvas shows it (capture 01).
```
