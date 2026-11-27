# module/build/src/editor/left/mod.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 23 — `const RAIL_EDGE: Color32 = Color32::from_rgb(0x2B, 0x2E, 0x31);`

```text
Original icon fonts, with the main menu glyphs matched to editor captures.
```

## ligne 29 — `(LeftTab::Storyboard, "flutterflow-icons", '\u{e9b7}', "Storyboard (Tab+4)"),`

```text
Tooltips as the original shows them (captures 11..24); its rail has no Custom Code tab.
```

## ligne 44 — `ui.add_space(7.0);`

```text
The first icon 23 below the bar (68 in a 1600 × 1000 window, 37 to the next), as the original's.
```

## ligne 86 — `if on {`

```text
The open tab: the cards' fill and a 2b2e31 edge (FlutterFlow 7.2.44, 01-pages/01).
```

## ligne 104 — `ui.add_space(5.0);`

```text
37 points from one tab to the next (68, 105, 142… in the original's captures).
```

## ligne 128 — `fn the_tree_lists_the_app_bar_and_a_builders_branches_as_flutterflow() {`

```text
VocoStar in FlutterFlow 7.2.44: the AppBar first (UserLibrary, capture 01), last when made from a template
(SettingsUser, capture 13); a Conditional Builder's branches as If and Else above their widgets.
```

## ligne 147 — `fn rich_text_spans_show_while_the_rich_text_or_one_of_its_spans_is_selected() {`

```text
A RichText's spans show while the RichText (or a span) is selected: beside a newly added Image the original's
RichText row is folded (25-image/01); its own capture (24-richtext/01) and a selected span (24-richtext/08) show
them.
```

## ligne 349 — `app.left_panel.tree_query = "androidmanifest".into();`

```text
Android starts folded and a search leaves it so, its row still listed (FlutterFlow 7.2.44,
01-pages/39: « dart » leaves main.dart folded).
```

## ligne 379 — `pub fn material_icon(name: &str) -> Option<char> {`

```text
Material Icons code points, outlined style, read from the font's own glyph names (`<name>_outlined` in its CFF
charset, mapped through its cmap). The icon names are the ones the original lists in its icon picker, e.g.
`data_object` 0x4071380, `auto_awesome` 0x41aea00, `science` 0x4017cd0, `campaign` 0x432cd90.
```

## ligne 439 — `for font in ui.style_mut().text_styles.values_mut() {`

```text
Inter and the original icon font match the supplied builder captures.
```

## ligne 452 — `let margin = if app.left == LeftTab::Theme { egui::Margin { left: 12, right: 12, top: 20, bottom: 10 } } else …`

```text
The Theme panel's card: its texts start 12 points in and 20 under the card's edge (captures 15-theme).
```

## ligne 482 — `'\u{e207}' | '\u{e59f}' | '\u{e3ae}' => "lucide-light",`

```text
Lucide layout-template, swatch-book and picture-in-picture: the palette's Templates and Theme
widgets tabs and "Detach palette" (panels/01-palette/00-page.png).
```

## ligne 580 — `pub fn panel_width(window: f32) -> f32 {`

```text
The left panel's width in a window `window` wide: the original narrows it with the window, its card's edge at 421
in 1500 (orig/08-custom-items/03) and at 372 in 1342 (evidence/vocostar-panels-20261120/flutterflow/01).
```

## ligne 586 — `pub const CARD_FILL: Color32 = fullapp_ui::control::PANEL;`

```text
The File Explorer and Widget Tree cards as FlutterFlow Studio 7.2.44 draws them (evidence/parite/explorer, project
mytesta, 1600 × 1000): two cards 8 apart sharing the column (45-501 and 509-966), 16181b with a 2e333a edge, 12 round.
```

## ligne 644 — `let (show_explorer, show_tree) = if separated { (!widget_tree_only(&ctx), widget_tree_only(&ctx)) } else { (tr…`

```text
A file open (main.dart…) hides the Widget Tree: the explorer takes the whole column (captures 27-35).
```

## ligne 684 — `pub fn add_menu(schema: &mut SchemaUi, left_panel: &mut LeftPanel, editor: &mut Editor, button: &egui::Respons…`

```text
The « + » menu as FlutterFlow Studio 7.2.44 draws it (01-palette/97…100-menu-plus): 195 wide, 5 below the button and
aligned on its left, rows of 32 (a glyph 19 in, the name 38 in, › 14 from the edge); a submenu 219 wide right
against it, opened by its row under the pointer. Escape leaves it open; a click elsewhere closes it.
```

## ligne 790 — `fn figma_glyph(p: &egui::Painter, c: egui::Pos2, color: Color32) {`

```text
Figma's mark in outline, 10 × 15: two rounded squares and a drop on the left, a circle on the right.
```

## ligne 831 — `let file=crate::editor::code::custom::new_original(&editor.project,category);`

```text
Named and started as the original's (orig/08-custom-items/03, 27, 46).
```

## ligne 859 — `pub fn explorer_search(ui: &mut Ui, rect: egui::Rect, text: &mut String, hint: &str, id: egui::Id, focus_edge:…`

```text
The explorer's search field (the Widget Tree's too): 33 high, the Lucide search glyph 16 in, the text 31 in, an ×
that clears it once it holds a query (the focus stays), Escape clears it and leaves it. `focus_edge`: the edge turns
violet with the focus (the explorer's), else only once a query is typed (the Widget Tree's, captures 27-28).
```

## ligne 894 — `fn file_explorer(schema: &mut SchemaUi, left_panel: &mut LeftPanel, page_overview: &mut PageOverview, editor: …`

```text
The explorer card: the scopes (All, Pages, Components, Custom Code) in a well, View All Pages outside All, the « + »
menu, the search, then the list (FlutterFlow 7.2.44, evidence/parite/explorer/flutterflow/01-pages).
```

## ligne 929 — `if scope != 0 {`

```text
View All Pages (View All Components on the Components scope) outside All (captures 12-14).
```

## ligne 955 — `const ROW_TEXT: Color32 = Color32::from_rgb(0x92, 0x9B, 0xA4);`

```text
The page selector's and the Widget Tree's rows as FlutterFlow 7.2.44 draws them, sampled on the person's VocoStar
captures (evidence/vocostar-panels-20261120/flutterflow/01, 06, 07, 13).
```

## ligne 962 — `const ROW_LIT: Color32 = Color32::from_rgb(0x17, 0x19, 0x1D);`

```text
The rows a folder under the pointer holds (capture 17).
```

## ligne 1098 — `let code_start = rows.len();`

```text
Flutter, Android and iOS: always listed on All and Custom Code, folded unless opened, whatever the search (« dart »
leaves main.dart folded, « zzz » leaves the three: captures 39, 40).
```

## ligne 1114 — `let lit_folder = ui.ctx().data_mut(|d| d.get_temp::<usize>(egui::Id::new("explorer_hovered_folder")));`

```text
A folder under the pointer lights what it holds, faintly (capture 17).
```

## ligne 1119 — `if index == code_start && index > 0 { ui.add_space(4.0); }`

```text
The project's own files sit 4 below the pages (capture 01: SecondPage 169-195, Flutter 199-225).
```

## ligne 1133 — `let pinned_folders = ui.ctx().data_mut(|d| d.get_persisted::<Vec<String>>(egui::Id::new("explorer_pinned_folde…`

```text
« Pin to top », left of the chevron while the pointer is on the row (capture 18).
```

## ligne 1158 — `let pinned = ui.ctx().data_mut(|d| d.get_persisted::<Vec<(String, u64)>>(egui::Id::new(PINNED)).unwrap_or_defa…`

```text
A page's or component's pin at the row's end, without a tooltip (captures 19-22).
```

## ligne 1169 — `let response = pick_row(ui, depth, &lines, (panel_icon(glyph), 17.0), name, Some(count), Some(open), false);`

```text
The platforms' logos, larger than the folders' (capture 13).
```

## ligne 1207 — `let revealed = egui::Id::new("explorer_revealed_row");`

```text
A row asked to be revealed (keyboard/automation) scrolls the explorer card to it, as does the page or component
just opened (capture 13: SettingsUser brought into view).
```

## ligne 1486 — `const TREE_TITLE_TIP: &str = "When dragging and dropping, the color of the bar indicates how the widget will b…`

```text
The Widget Tree title's tooltip (capture 02-hover-titre).
```

## ligne 1496 — `let y = card.top() + 30.0;`

```text
The header (FlutterFlow 7.2.44, capture 02-arbre/01): the list glyph, « Widget Tree », then lock, separate /
stack and the view's fold, 37 apart.
```

## ligne 1512 — `ui.ctx().data_mut(|data| {`

```text
Original callback 0x14ad87c toggles and saves the user preference.
```

## ligne 1524 — `let collapsed_view = tree_collapsed_view(ui.ctx());`

```text
Expanded / Collapsed View: the tooltip names the view shown (captures 05, 25); folding it folds every widget
with children, the AppBar too, the page staying open.
```

## ligne 1570 — `let mut group = std::collections::HashSet::new();`

```text
The selected widget's parent and all it holds are faintly lit, unless that parent is the page's body
(captures 03, 04, 06, 07; not in 05, where it is).
```

## ligne 1577 — `let hovered_row = ui.ctx().data_mut(|d| d.get_temp::<usize>(egui::Id::new("tree_hovered_row")));`

```text
The row under the pointer lights itself and all it holds (captures 06, 09, 11): kept from the last frame.
```

## ligne 1605 — `fn no_tree_results(ui: &mut Ui, list: egui::Rect) {`

```text
The Widget Tree's search found nothing: the original's illustration, « No Results » and its line (capture 29).
```

## ligne 1645 — `const TREE_ROW: f32 = 32.0;`

```text
Widget Tree: 32 px rows, 16 px a level; the icon 9 px in, the name 14 px after the icon's centre; the icons at the
row's end 24 px apart, the chevron at the card's margin (FlutterFlow 7.2.44, VocoStar captures 01, 06, 07, 13).
```

## ligne 1690 — `fn tree_rows<'a>(editor: &Editor, ctx: &egui::Context, root: &'a Node, page: Option<&'a Page>, query: &str) ->…`

```text
The Widget Tree's rows in order, each with its depth: the page (or component), its AppBar first (last for an app bar
made from one of FlutterFlow's templates, as SettingsUser's in capture 13), the body's widgets with a Conditional
Builder's branches as If, Else If, Else, then the Drawer, End Drawer and FloatingActionButton.
```

## ligne 1769 — `let mark = ui.ctx().data_mut(|d| d.get_temp::<(egui::Pos2, bool)>(egui::Id::new("tree_click_mark")));`

```text
Under the pointer: the row and what it holds lit, its name in white semibold (captures 06, 09, 11); selected:
violet, the name white (captures 14-17), lighter still under the pointer (capture 35).
A click leaves the row under the pointer without its hover until the pointer moves; a click on a chevron
marks the selected row brighter (captures 14, 17, 35).
```

## ligne 1777 — `let fill = if selected && chevron_mark { Some(TREE_SELECTED_MARK) } else if selected && hovered && depth == 0 …`

```text
The page's row (depth 0) under the pointer while selected is lighter (capture 06); a widget's stays (34).
```

## ligne 1801 — `let picked = egui::Id::new("tree_root_picked");`

```text
Lit while no widget nor page part is selected: the panel on the right then shows the page (FlutterFlow 7.2.44,
mytesta: 02-arbre/01, 17).
```

## ligne 1978 — `tip_at(ui, &response, tip, egui::pos2(add.center().x, y + TREE_ROW / 2.0 + 6.0), Align2::CENTER_TOP, 365.0);`

```text
Under the button, 6 below its row (captures 07, 10).
```

## ligne 1981 — `ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(TREE_ADD_POPOVER), n.id));`

```text
The widget palette opens beside the tree, its search focused, the widget selected (capture 32); a widget
chosen there becomes this one's last child.
The panel stays on what it showed; the row is lit while its palette is open (31-slidablelisttile/00,
explorer 02-arbre/32: Scaffold's panel, the Column's row lit).
```

## ligne 1992 — `fn span_rows_open(editor: &Editor, ctx: &egui::Context, n: &Node) -> bool {`

```text
A RichText's TextSpans are its builder's children: the tree shows them while the RichText (or one of its spans) is
selected. Beside a newly added Image the original's RichText row is folded (25-image/01); the RichText's own capture
(24-richtext/01) and a selected span (24-richtext/08) show them. A click on the chevron opens them until it is used
again to fold the row.
```

## ligne 2065 — `let parent = editor.root().and_then(|r| r.parent_of(n.id)).and_then(|(p, _)| editor.root().and_then(|r| r.find…`

```text
FFPlaceholderWidgetClass.placeholderLabel (0xbf969c): a page slot is named after its
parent, then " · " and what it holds.
```

## ligne 2084 — `let found = !query.is_empty() && format!("{} {} {} {}", n.kind.label(), n.name, n.props.text(), n.props.label(…`

```text
A widget the search found: its name in white semibold (captures 28, 30).
```

## ligne 2392 — `const SEARCH_MESSAGE_PADDING: f32 = 24.0;`

```text
_SearchPageState::_restingState 0x1d4535c and _noMatches 0x1d451d0.
```
