# module/build/src/editor/left/palette.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::render::widget_icons::IconPaint;`

```text
The Widget Palette (the rail's first icon, « Add Elements ») as FlutterFlow Studio 7.2.44 draws it in a 1600 × 1000
window (evidence/parite/widgets/flutterflow/01-palette, project mytesta): its tabs (Built-in, Components, Templates,
Theme widgets) in a well, Detach palette and « + », the search with Grid view / List view, the collapsible sections
of tiles or rows, the search's TOP RESULTS, MARKETPLACE and « Request Widget », the Templates' sections and Use My
Theme. The same body serves the docked column, the detached window and the palette « Add a child to this widget »
opens from the Widget Tree.
```

## ligne 122 — `pub fn panel(schema: &mut SchemaUi, canvas: &mut CanvasView, left_panel: &mut LeftPanel, palette: &mut Palette…`

```text
The left column on the palette: one card the column's height (52-373 × 45-965 in a 1600 × 1000 window).
```

## ligne 136 — `let well = Rect::from_min_size(pos2(left, top + MARGIN), vec2(148.0, 32.0));`

```text
The tabs in their well: 148 × 32, each cell 36 wide, the one shown lit in the card's fill.
```

## ligne 403 — `let popover = place == Place::Popover;`

```text
The Widget Tree's palette: tiles 7 apart, 73 high, 1.5 lower under their title and 4.5 more under them
(65-appbar/00-refus-appbar-existe: 85.7 × 73 in 271).
```

## ligne 756 — `pub fn floating(schema: &mut SchemaUi, canvas: &mut CanvasView, left_panel: &mut LeftPanel, palette: &mut Pale…`

```text
« Add Elements », the palette detached (101-palette-detachee): a 300 × 650 window over the canvas's right, a grip,
its title and ×; × closes it (the column stays on the explorer), the rail's palette icon docks it again.
```
