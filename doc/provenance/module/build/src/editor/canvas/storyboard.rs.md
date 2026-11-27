# module/build/src/editor/canvas/storyboard.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 13 — `const GAP_X: f32 = 160.0;`

```text
computeStoryboardLayout 0x1ed6eb8: PP 0x10d5a0 = 160, PP 0x20ad8 = 120.
```

## ligne 19 — `use crate::verified::STORYBOARD_ZOOM_MIN as ZOOM_MIN;`

```text
StoryboardController::ctor 0x22dc658 and InfiniteCanvasController zoom helpers.
```

## ligne 22 — `const ZOOM_IN: f32 = 1.25;`

```text
0x1edb64c
0x1edb568, PP 0x59208
0x1edb788, PP 0xdbe00 (viewport pixels)
focusPage 0x1edeea8, PP 0x174b90
storyboardEdgeHiddenAtOverview 0x1117800 and storyboardEdgeTierColor 0x1115e78.
```

## ligne 30 — `const EDGE_WIDTH: f32 = 2.5;`

```text
_StoryboardEdgePainter::paint 0x1113e28..0x1113eb4 uses view-space widths.
```

## ligne 33 — `const EDGE_DASH_LENGTH: f32 = 9.0;`

```text
_dashPath 0x1114e7c and _LegendLinePainter::paint 0x1127dd4.
```

## ligne 35 — `const EDGE_CORNER_RADIUS: f32 = 12.0;`

```text
_orthogonalPath 0x1115b78..0x1115c5c: min(12, min(lengths) / 2), curve iff >= 1.
```

## ligne 38 — `use crate::verified::STORYBOARD_ARROW_HALF_WIDTH as EDGE_ARROW_HALF_WIDTH;`

```text
_paintArrowHead 0x1115394: PP 0x16d7e8 = IEEE-754 0x4015999999999999.
```

## ligne 42 — `const MINIMAP_SIZE: Vec2 = vec2(190.0, 132.0);`

```text
_StoryboardMiniMap layout 0x27be4e8, PP 0x121dd0.
```

## ligne 64 — `pub fn color(self) -> Color32 {`

```text
Neutral connections visible in the original 200_storyboard capture.
```

## ligne 117 — `fn focus_neighborhood(&self, edges: &[Edge]) -> HashSet<u64> {`

```text
focusNeighborhood 0x1118150: selected keys plus their incoming/outgoing neighbours.
```

## ligne 131 — `self.show_nav && (focus.is_empty() || focus.contains(&edge.from) || focus.contains(&edge.to))`

```text
computeStoryboardEdgeScene 0x1116950..0x1116984 tests either endpoint.
```

## ligne 136 — `if let Some(active) = &self.edge {`

```text
tierFor 0x111807c: an active edge identity takes precedence over page selection.
```

## ligne 256 — `fn reduce_crossings(columns: &mut BTreeMap<usize, Vec<u64>>, depth: &HashMap<u64, usize>, edges: &[Edge], entr…`

```text
Original three-pass row ordering, recovered from 0x1ed84e4..0x1ed9304.
```

## ligne 299 — `rows[..=index].rotate_right(1);`

```text
0x1ed8e40..0x1ed8eb4 removes the entry and inserts it at index zero.
```

## ligne 342 — `let total_height = rows.len() as f32 * step.y - GAP_Y;`

```text
Original 0x1ed7b4c starts at -120 before summing height+120,
then 0x1ed7c4c..50 starts the column at -total_height / 2.
```

## ligne 374 — `fn route(a: Pos2, b: Pos2, z: f32) -> Vec<Pos2> {`

```text
Orthogonal routes with rounded corners, as seen in capture 200_storyboard.
Lane spacing remains a renderer choice; rounding follows the original painter below.
```

## ligne 415 — `let delta = end - previous;`

```text
Original 0x1115278..0x11152b4 normalizes the final segment and uses (1,0) for zero length.
```

## ligne 447 — `fn fit_pose(bounds: Rect, viewport: Rect, padding: f32) -> Option<(f32, Vec2)> {`

```text
InfiniteCanvasController::_fitPose (0x1edb8d4). Padding is removed from
the viewport before computing the scale; it does not expand world bounds.
```

## ligne 1369 — `let viewport = Rect::from_min_size(pos2(56.0, 106.0), vec2(896.0, 596.0));`

```text
A 400x200 scene in an 896x596 viewport leaves 800x500 after padding:
width limits zoom to 2, regardless of the world's origin.
```

## ligne 1548 — `for (page, id) in project.pages.iter_mut().zip(fixed_ids) { page.id = id; }`

```text
Original 0x1ed9114 uses StringBase.compareTo after equal scores.
Global IDs from other parallel tests can cross 99/100, so creation
order is not the expected tie order. Exercise both key shapes.
```
