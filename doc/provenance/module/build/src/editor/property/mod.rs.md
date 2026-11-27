# module/build/src/editor/property/mod.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 24 — `let app_bar = crate::editor::property::app_bar::selected(app, ui.ctx());`

```text
The head (name, tabs, search) stays put and only the properties scroll under it, as the
original (right/live/*: the head is the same on every scrolled capture).
The page's AppBar has the panel of a widget (crate::editor::property::app_bar).
```

## ligne 43 — `let v = ui.visuals_mut();`

```text
Fields in this panel: its own colour with a thin edge (i-0.png).
```

## ligne 67 — `if let Some(offset) = ui.data(|d| d.get_temp::<f32>(egui::Id::new("audit_right_scroll"))) { scroll = scroll.ve…`

```text
Audit states scrolled like the original's captures (orig/07-properties).
```

## ligne 196 — `pub(crate) fn head_button(ui: &mut Ui, glyph: char, title: &str, hint: &str) -> egui::Response {`

```text
A head button, 38 wide, its glyph 4 right of its centre (◇ at 1523 after a field ending at 1500), a 30 × 31 hover
behind it, and its tooltip under it: the hint, else the title; none when both are empty.
```

## ligne 250 — `fn default_name(project: &Project, n: &Node) -> String {`

```text
The name an instance goes by while it has none of its own: its component's (CardMediaList), its custom widget's
(CameraRecord), as FlutterFlow's panel heads it (04-, 05-…-rightpanel.png); else its kind's.
```

## ligne 305 — `let kind = editor.selected_node().map(|n| n.kind);`

```text
[name] gem · layout-template · swatch-book, 38 apart (i-0.png); two buttons on widgets
without theme widgets, none on Divider, Spacer, VerticalDivider (head_buttons.json).
```

## ligne 308 — `let bare = matches!(kind, Some(Kind::Divider | Kind::Spacer | Kind::VerticalDivider | Kind::ComponentRef | Kin…`

```text
A component's or a custom widget's instance has no buttons (04-, 05-…-rightpanel.png).
A RichTextSpan neither (24-richtext/08: its name over the whole width).
```

## ligne 375 — `if let Some(c) = editor.project.scope().components.iter_mut().find(|c| c.id == id) {`

```text
The component's description (component/comp-0.png).
```

## ligne 610 — `let keep_collapsed = ui.data(|d| d.get_temp::<bool>(egui::Id::new("keep_common_properties_collapsed")).unwrap_…`

```text
Canvas Settings › Keep Common Properties Collapsed (0x1e70fac): Visibility, Padding and
Alignment start folded.
```

## ligne 613 — `let folded = (matches!(title, "Additional Flutter Properties" | "Value Key" | "Empty List Widget" | "Platform"…`

```text
"Additional Flutter Properties" and "Value Key" start folded on the live captures.
"Additional Properties" opens with the TextField's settings showing (right/strips/textfield).
"Platform" too (right/live/switchlisttile-0: folded under Opacity).
```

## ligne 849 — `pub(crate) fn padding_editor(ui: &mut Ui, p: &mut [f32; 4], tokens: &[(String, f32)]) {`

```text
Padding as the live capture: [all sides | each side] toggle, the spacing-token hexagon and
reset on the right, then a box with T / L / R / B fields (one centre field for all sides).
```

## ligne 860 — `let mut each = ui.data(|d| d.get_temp::<bool>(mode_id)).unwrap_or(true);`

```text
Each side by default, as the capture.
```

## ligne 947 — `pub(crate) fn switch_line(ui: &mut Ui, label: &str, bold: bool, value: &mut bool) -> egui::Response {`

```text
A label on the left and a switch on the right, on one row 40 apart (the captures' Auto Size,
Selectable, Shrink Wrap…).
```

## ligne 957 — `pub(crate) fn text_block(ui: &mut Ui, k: Kind, id: u64, p: &mut WidgetProps, theme: &Theme, bindings: &mut cra…`

```text
The text block many widgets share (captures: Badge, Timer, CountController, ProgressBar,
DropDown, RadioButton, list tiles): Theme Text Style, Font Family, Font Weight | Styling, Font
Size | Text Color, Line Height | Letter Spacing, Text Align, Shadows, Text Overflow Replacement.
```

## ligne 1096 — `fn marker_variable_menu(ui: &mut Ui, k: Kind, key: &str, p: &mut WidgetProps, choices: &[crate::core::bindings…`

```text
The specialised widgets' settings (widget_specs.rs) between rows `from` and `to`, in the
captures' order: half rows side by side, rows hidden by their `when`.
```

## ligne 1222 — `label(ui, bindings);`

```text
Shown as typed (no float noise); decimals with ".0" on whole values, as the captures.
```

## ligne 1429 — `pub(crate) fn seg_bar(ui: &mut Ui, id: impl std::hash::Hash, options: &[(char, &str)], selected: usize) -> Opt…`

```text
A full-width segmented control (Main Axis Size, the alignments, Scrollable on the captures):
32 high, filled #1C2026 with an edge, the chosen segment darker (#111215) with its own edge.
```

## ligne 1474 — `pub(crate) fn value_box(ui: &mut Ui, id: impl std::hash::Hash, value: &mut f32) -> bool {`

```text
A number in a 30-high outlined box that shows 0 too ("0.0" on the captures).
```

## ligne 1495 — `text = number_text(&text);`

```text
As FlutterFlow's number fields (seen in FlutterFlow 7.2.41, shots/chasse-bugs/ff/C2): only digits and one
`.` are taken while typing (`1e40` reads 140, `inf` and `NaN` nothing, which keeps the value); a leading `-`
stays for the fields that take negative values. `inf`, `NaN` or `1e40` were read as infinite here, and a
project saved with one no longer opened.
```

## ligne 1550 — `pub(crate) fn align_grid(ui: &mut Ui, a: &mut Align9) {`

```text
Alignment as the live capture: X and Y fields on the left, reset, and a 3×3 dot grid.
```

## ligne 1587 — `let mut text = if a_center { String::new() } else { format!("{:.1}", *value) };`

```text
Centre shows as unset, as the capture's empty fields.
```

## ligne 1770 — `let label_w = (ui.available_width() / 2.0 - ui.spacing().item_spacing.x + 1.0).max(90.0);`

```text
The lock pair starts where the second column does (orig/07-properties/03).
```

## ligne 1856 — `pub(crate) fn optional_box(ui: &mut Ui, id: impl std::hash::Hash, value: &mut Option<f32>) {`

```text
An optional number as the captures' fields: a 30-high box, empty while unset.
```

## ligne 1935 — `let paginated = n.inspector.backend.as_ref().is_some_and(|q| q.infinite_scroll);`

```text
_startAtEndLockedTooltip (0xd64e7c) and "Cannot enable reordering when infinite scrolling is enabled."
```

## ligne 1945 — `if k == Kind::Text && matches_query(&q, "Text Properties text") {`

```text
The Text's priority field, above Visibility (right/text/t-top.png).
```

## ligne 2016 — `let vertical = parent_kind != Some(Kind::Row);`

```text
"Expansion ⓘ  [Flex]  [fold | unfold | move]" (right/hover/exp-*, i-exp). widgets/flutterflow/23-text/01-ajout:
a row 32 high 10 under the previous rule and 10 above its own; the bar of 94 (#23282E, its cells 28 × 26
three in, the chosen one #16181B) at the content's end, the Flex box 56 wide 9 before it.
```

## ligne 2103 — `if k == Kind::TextField {`

```text
TextField: Width and Min / Max Lines in an untitled group first (tf-0.png; crate::widget::ui::text_field::LEAD).
```

## ligne 2177 — `if !matches!(k, Kind::Row | Kind::Column | Kind::Flex | Kind::ListView | Kind::Text | Kind::Image | Kind::Circ…`

```text
Row, Column, ListView and Text show no "Additional Properties" (captures): their
settings sit in their own sections.
Nor do Image, CircleImage, GridView and Stack (right/strips).
```

## ligne 2274 — `ColorRef::None => "Unset".into(),`

```text
An unset colour reads "Unset" with no × (captures: Icon Color, Border Color…).
```

## ligne 2286 — `let wide = ui.data(|d| d.get_temp::<bool>(egui::Id::new("color_chip_wide"))).unwrap_or(false);`

```text
The chip fills its half column (orig/07-properties/03: 159 wide), the name cut with "…".
A wide chip when asked (a Text gradient's colours: 05-text/36), else at most 160.
```

## ligne 2333 — `ui.horizontal(|ui| {`

```text
Rows 40 apart, as FlutterFlow's Scaffold switches (01-userlibrary-nothing-selected.png).
```

## ligne 2353 — `fn a_number_field_takes_what_flutterflows_takes() {`

```text
FlutterFlow's number fields keep digits and one `.` (7.2.41, Font Size: `1e40` → 140, `inf` / `NaN` → the value
before, `1.2.3` → 1.2; shots/chasse-bugs/ff/C2); `inf` and `NaN` were infinite here.
```

## ligne 2528 — `if v.ty == VarType::Action {`

```text
round15/action-arg.png: "Action Parameter N" cards (name, description, type, Is
List, Nullable) and their own "+ Add Parameter".
```

## ligne 2750 — `pub(crate) fn action_blocks_view(editor: &mut Editor, ui: &mut Ui) {`

```text
round19/action-blocks-tab.png: "Scope" (App Level), the blocks, or the empty state.
```

## ligne 2754 — `let scope_id = egui::Id::new("action_block_scope_page");`

```text
Scope: App Level ✓ / Page Level (orig/04-actions/09-scope-menu).
```

## ligne 2862 — `let switch_id = egui::Id::new("actions_tab_blocks");`

```text
round19/action-blocks-tab.png: "Actions | Action Blocks" at the top of the tab.
```

## ligne 2865 — `ui.spacing_mut().item_spacing.y = 0.0;`

```text
FlutterFlow 7.2.44's spacing (02-onglets-page/01): the bar 31 high, the card 18 under it, the button 13 under it.
```

## ligne 2892 — `let pid = pg.id;`

```text
The page's triggers (orig/04-actions/91): On Page Load and On Dispose are part of this version.
```
