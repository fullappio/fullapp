# module/build/src/editor/canvas/mod.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 129 — `let mut tile = Node::new(Kind::SlidableListTile);`

```text
A slidable tile whose action shows a snack bar (ListTileCodeGen 0x45ab84).
```

## ligne 310 — `use crate::studio::format_relative_timestamp as age;`

```text
formatRelativeTimestamp 0x28996d4.
```

## ligne 327 — `assert_eq!(crate::render::overflow_pixels(80.0), "80");`

```text
_formatPixels 0xfe9bf0: toStringAsFixed(0) / (1) / toStringAsPrecision(3).
```

## ligne 369 — `app.canvas.settings.show_overflows = true;`

```text
Show Overflows (0x1e710e0): Flutter's band, 3 × 60 = 180 in a 100 high column.
```

## ligne 466 — `for key in ["status", "frame", "safe_area", "keyboard", "dark"] {`

```text
"status" first: it is only offered while the frame is on (0x28090cc).
```

## ligne 719 — `let fit = fit_scale(canvas_area, dsize).min(canvas.fit_max);`

```text
Fit never zooms in past 100 %, as FlutterFlow's (390 dp wide at 1:1 beside its panels,
evidence/vocostar-panels-20261120/pairs).
```

## ligne 728 — `let component_size = if let Editing::Component(_) = editor.editing {`

```text
A component is shown on its own, in a box of its own size (at most the device's width) on
the canvas, no phone around it: the original's "Custom" canvas (VocoStar Header 390x60,
ButtonSettings, CardVocalList, Paycreditv1 captures, 2026-11-15).
```

## ligne 805 — `if let Ok(path) = std::env::var("FULLAPP_LAYOUT_DUMP") {`

```text
FULLAPP_LAYOUT_DUMP=<file>: every widget's box in screen dp, to measure a rebuild against
the original's captures instead of guessing.
```

## ligne 907 — `let outlined = editor.selected.map(|id| match editor.root().and_then(|r| r.find(id)) {`

```text
A span has no box of its own: its RichText is outlined (generateOverlay 0xc9a8d8).
```

## ligne 914 — `if sel.rect.width() >= 1.0 && sel.rect.height() >= 1.0 { body_clip.rect_stroke(sel.rect, CornerRadius::ZERO, S…`

```text
round13/canvas-settings.png, image-selected.png: a 1 px outline and a tag in SELECTION_TEAL.
widgets/flutterflow/23-text, 28-button/01-ajout: a square 1 px outline (#3C877E) and the name on a tag 17.5
high sitting on the outline's top left corner, above the widget (over the app bar for the body's first
widget), its top corners rounded, the name in white semibold 12, 7 in.
A widget without width or height (a Spacer in a Column): its tag alone (widgets/flutterflow/09-spacer/01-ajout).
```

## ligne 1066 — `let cs = Rect::from_center_size(pos2(full.right() - 31.0, tb.center().y), vec2(36.0, 36.0));`

```text
Canvas Settings (WorkspaceOptionsBar closure 0x1fa5de8: NewFFIcons 0xe9c1) beside the device.
```

## ligne 1089 — `let buttons = if canvas.frame { 6.0 } else { 5.0 };`

```text
PreviewQuickToggles.build (0x2808cc0): device frame ("bezel", Lucide 0xe163), system UI
("system_ui", 0xe435) and safe area ("safe_area", 0xe1cb); a divider; the keyboard
("keyboard", 0xe284); a divider; light or dark ("app_brightness": sun 0xe178 while dark,
moon 0xe11e while light). Download screenshot is the older bar's (0x3fa6c00). These are
view preferences, not project edits.
"system UI" is only offered while the frame is on (0x28090cc).
```

## ligne 1100 — `let bottom_btn = |ui: &mut Ui, bx: &mut f32, key: &str, (glyph, font): (String, FontId), toggle: Option<bool>,…`

```text
`toggle`: the preference a button switches (`None`: a plain button, the screenshot's, which opens a dialog).
```

## ligne 1220 — `pub struct CanvasSettings {`

```text
Canvas Settings (CanvasSettingsMenuWidgetState 0x1e6f4e8, modern layout).
```

## ligne 1240 — `pub const TEXT_STEPS: [(&str, f32); 7] = [("Smallest", 0.8), ("Smaller", 0.85), ("Small", 0.9), ("Default", 1.…`

```text
The "Scale:" slider's steps (_buildTextScalerSlider 0x1e72a00 names them; the factors are
estimated from the platforms' accessibility text sizes).
```

## ligne 1243 — `pub const OVERFLOW_BAND_SHARE: f32 = 0.1;`

```text
Show Overflows draws the App's DebugOverflowIndicatorMixin: the last tenth of the box
(_calculateOverflowRegions 0xfeacc0, PP+0x4978), the label 8.5 from the edge (PP+0x1b2a58),
stripes repeating every Offset(10, 10) (_indicatorPaint 0xfeb4ec); label size 7.5 estimated.
```

## ligne 1248 — `pub static OVERFLOW_LABEL_OFFSET: f64 = 8.5;`

```text
Distance of the label from the overflowing edge (Offset(0, 8.5) PP+0x1b2a58, Offset(8.5, 0) PP+0x1b2a20).
```

## ligne 1252 — `pub const SELECTION_TEAL: Color32 = Color32::from_rgb(0x3C, 0x87, 0x7E);`

```text
The canvas selection's outline and name tag (measured on the live captures, converted from the
display profile to sRGB: #239689, the theme's Success #249689).
```

## ligne 1256 — `pub const SNAP_DEFAULT: f32 = 1.0;`

```text
Snap grid width and height: ↳ Width / ↳ Height 1.0 on round13/snapping-on.png.
```

## ligne 1265 — `pub(crate) fn device_menu(canvas: &mut CanvasView, ui: &mut egui::Ui) {`

```text
The canvas device menu as the original's (theme/20-devices.png): "Search devices...",
"Frequently used", the Phones / Foldables / Tablets / Desktop groups with year and physical
pixels under each name, and "Custom size (px)" with Apply.
```

## ligne 1361 — `fn canvas_settings_menu(ui: &mut Ui, cs: &mut CanvasSettings, project: &mut crate::core::model::Project) {`

```text
Canvas Settings as the live menu (round13/canvas-settings.png, snapping-on.png): CANVAS (Enable
Snapping with ↳ Width / ↳ Height, Show Resize Bars, Set Canvas Color), PREVIEW (Show Overflows,
Adjust Text Sizing, Display Language) and PROPERTIES PANEL. The builder's light look is a
command ("Light Mode" / "Dark Mode") of the search bar, not an item of this menu.
```

## ligne 1367 — `let header = |ui: &mut Ui, text: &str| {`

```text
_buildSectionHeader 0x1e733d8.
```

## ligne 1391 — `ui.horizontal(|ui| {`

```text
_buildCanvasColorRow (0x1e7129c): CanvasSettingsLabelWithTooltip.
```

## ligne 1406 — `ui.spacing_mut().slider_width = 116.0;`

```text
_buildTextScalerSlider (0x1e72a00): 116 wide, 6 divisions from 0 to 6.
```

## ligne 1430 — `fn widget_resize_handles(canvas: &mut CanvasView, editor: &mut Editor, ui: &mut Ui, placed: &[crate::render::P…`

```text
The widget resize handles (round13/image-selected.png): on the selected widget, a pill on the
right edge when its width is fixed and one on the bottom edge when its height is fixed, filled
#C8E5E2 with a #324E4B edge (sRGB). Dragging resizes the widget (both sides move for a centred
widget, as image-resized.png: 200 → 273.9 for a 37 px pull); with Enable Snapping the size
goes to multiples of ↳ Width / ↳ Height. Only on the device's screen (`body`, the page's area): a widget laid out
past it (a Row that overflows) keeps its handles hidden with it, cut like its outline.
```

## ligne 1486 — `fn screen_resize_bars(canvas: &mut CanvasView, ui: &mut Ui, screen: Rect, dsize: egui::Vec2, s: f32) {`

```text
Show Resize Bars (round13/resize-bars-on.png, resize-dragged.png): grips 4 × 20 (#636A72) 9
from the right and bottom edges of the screen and a corner grip; dragging resizes the preview
screen about its centre and the device becomes "Custom" (the scale stays while dragging).
```

## ligne 1539 — `pub(crate) fn preview_quick_toggles(canvas: &mut CanvasView, ui: &mut Ui, full: Rect) {`

```text
PreviewQuickToggles (0x2808cc0), shared by Preview Mode and Test Mode's session.
```

## ligne 1590 — `if header && !preview.screenshot_mode {`

```text
Preview App as FlutterFlow's preview page: breadcrumb and Share above, Known Issues/Screenshot
Mode/zoom below, the preview rail on the left, then the device.
```

## ligne 1647 — `let row2 = Rect::from_min_size(pos2(full.left(), full.top() + 52.0), vec2(full.width(), 42.0));`

```text
Row 2: Known Issues, Screenshot Mode, zoom, fullscreen, settings.
```

## ligne 2768 — `mod exact_canvas {`

```text
The canvas laid out by the exact engine (doc/phase5/conception_mise_en_page.md, steps 3 to 8), drawn off screen.
Where it differs from the canvas before step 8 (which imitated the builder's captures) it shows what the app shows;
each test says why.
```
