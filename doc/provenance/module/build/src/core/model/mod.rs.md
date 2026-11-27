# module/build/src/core/model/mod.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 131 — `RichTextSpan,`

```text
FFRichTextSpanClass: one span of a RichText, never in the palette (allowedParents 0x121c778).
```

## ligne 139 — `Flex,`

```text
FFFlexClass: a Row or a Column chosen by "Is Horizontal" (0xd39f5c).
```

## ligne 141 — `ShaderWrapper,`

```text
FFShaderWrapperClass: a material_palette effect drawn over its child (0x473dfc).
```

## ligne 143 — `ShaderFill,`

```text
FFShaderFillClass: a material_palette effect filling its size (0x46fee4).
```

## ligne 145 — `Tab,`

```text
FFTabClass: one tab of a TabBar, never in the palette (allowedParents 0x121c908).
```

## ligne 147 — `DataTableHeader,`

```text
FFDataTableHeader: one column header of a Paginated Data Table (allowedParents 0x121c59c).
```

## ligne 149 — `SlidableActionWidget,`

```text
FFSlidableActionWidget: one action revealed by sliding a ListTile (allowedParents 0x121c820).
```

## ligne 187 — `pub const PALETTE: &[Category] = &[`

```text
Implemented entries from the original palette constructor lists, in their original order.
See evidence/widget-catalog-alignment/catalog-reference.json.
```

## ligne 320 — `pub const PALETTE_ALIASES: &[(&str, &[&str])] = &[`

```text
Other names the original's palette search finds widgets by, inferred from 16 searches typed in
it (panels/01-palette/queries.json: "switch" and "toggle" top Checkbox, Switch and ToggleIcon;
"draw" finds Signature; "zzqx" and "mux" find MuxBroadcast; "mux" then ChoiceChips and
CheckboxGroup; "list" CheckboxGroup; "imag" StaticMap; "but" Counter Button). With them the
scorer gives the original's three top results on 14 of the 16 searches; "dr" and "live" differ
only in how ties are ordered. Inferred: the original's own list of these names wasn't found.

FlutterFlow Studio 7.2.44 (widgets/01-palette/89-recherche-button): « Button » finds ToggleIcon after IconButton,
and Checkbox, Switch, CheckboxListTile, SwitchListTile after RadioButton and Counter Button (which no longer ranks
with Button itself): button names that only contain the word, longer than the widgets' own.
```

## ligne 533 — `pub struct FormExtras {`

```text
Settings of the captured form and display widgets (right/checkbox, switch, slider, divider,
progressbar, image, circleimage, iconbutton, dropdown, radiobutton).
```

## ligne 719 — `pub struct ChipLook {`

```text
One chip look of ChoiceChips ("Selected / Unselected Chip Style" on the capture).
```

## ligne 743 — `pub struct ChipsExtras {`

```text
ChoiceChips settings of the capture besides the options and the selected colour (fill).
```

## ligne 768 — `pub struct TextFieldExtras {`

```text
TextField settings of the live capture (right/textfield): Initial Value, Align Label With
Hint and the Input Decoration Properties.
```

## ligne 777 — `pub not_filled: bool,`

```text
Filled is on unless this is set (the capture's default).
```

## ligne 797 — `pub struct ListViewSettings {`

```text
"ListView Properties" (FFListViewClass.internalPropertyEditors 0xd62f48): "Reorderable",
"Drag Handle" with its component, and "Start at End".
```

## ligne 818 — `pub show_empty: bool,`

```text
"Empty List Widget" (capture right/listview/lv-empty*.png): shown instead of an empty
generated list. Widget Type is "Component" (empty string too) or "Image".
```

## ligne 865 — `pub fn list_separator_component<'a>(project: &'a Project, n: &Node) -> Option<&'a Component> {`

```text
_isSeparatorComponentSetAndValid (0x45e4e8): a list that isn't reorderable, set to a
component separator whose component exists.
```

## ligne 875 — `pub fn list_padding(project: &Project, n: &Node) -> (f32, f32) {`

```text
The padding before the first and after the last item (ListViewCodeGen 0x45b400): the
spacing on both ends with Apply to Start & End (unless a component separates the items),
else Start Spacing and End Spacing.
```

## ligne 933 — `pub fn dart(self) -> Option<&'static str> {`

```text
The physics class generateInternalCodeFlex writes (0x4457a0-0x445810).
```

## ligne 945 — `pub struct ScrollSettings {`

```text
"Scrollable" (ScrollableProperty 0x24bfb7c), Column "Primary", "Scroll Physics" and
"Use Intrinsic Width / Height" (FFColumnClass 0xcebf74, FFRowClass 0xe12c10, FFFlexClass
0xd39f5c). A new Column is created with one switch on (defaultProto 0xee3340), taken as
Primary since a new Column does not scroll.
```

## ligne 964 — `pub struct CarouselSettings {`

```text
FFCarousel fields (FFCarouselClass.internalPropertyEditors 0xccb064) with the defaults
of its default proto (0xee1010): initial index 1, loop on, items not centred, auto play
off with an 800 ms transition and a 4000 ms delay, no replay, horizontal. The viewport
fraction and shrink factor are boxed pool Doubles (estimated).
```

## ligne 1000 — `pub struct PageViewSettings {`

```text
FFPageView fields (FFPageViewClass.internalPropertyEditors 0xd6c26c). The indicator
colours (ACCENT_1 inactive, PRIMARY active) and the horizontal axis come from the default
proto (0xee8484); its sizes, alignment and paddings are boxed pool Doubles (estimated).
```

## ligne 1039 — `update_on_swipe: false,`

```text
round14/pageview (a new PageView in the original): Update Page on Swipe off,
Margin bottom 40, indicator at (0, 1) with 16 below, dots 8 × 8, expansion 1,
spacing 8, radius 8.
```

## ligne 1065 — `pub struct DataTableSettings {`

```text
FFPaginatedDataTable fields. Colours, the column count and the divider switches come from
FFPaginatedDataTableClass.defaultProto (0xee8874); its heights, spacing, radius and
thicknesses are boxed pool Doubles that can't be read statically (estimated).
```

## ligne 1164 — `pub fn data_table_parts(n: &Node) -> (Vec<&Node>, Vec<&Node>) {`

```text
A Paginated Data Table's column headers (DataTableHeader nodes, each holding its
label) and the cells of one data row, in column order (createDefaultChildren
0xee8d70 keeps them as "headers" and "columns").
```

## ligne 1171 — `pub fn data_table_columns_dynamic(n: &Node) -> bool {`

```text
areDataTableColumnsDynamic (0x3f7c00): the columns are generated when "Number of Columns" is
set from a variable (numColumnsValue.hasVariable, 0x185434).
```

## ligne 1177 — `pub fn builder_column_count(t: &DataTableSettings) -> u32 {`

```text
The builder's count of generated columns (0xb6b608): "UI Builder Number of Columns" when set,
else the variable's value, else 4 (the setting's help text, 0xd6eb40). The rebuild stops
drawing at 1000 columns, as it does for rows.
```

## ligne 1332 — `pub fn dart(self) -> &'static str {`

```text
_maybeOverflowReplacementCode (0x41d310).
```

## ligne 1343 — `pub enum GradientDirection {`

```text
FFTextGradient_FFGradientDirection (FFTextGradientDirectionExt 0x41d1e8).
```

## ligne 1377 — `fn default() -> Self {`

```text
kTextLinearGradientTemplates (0xe2a4e0) "Primary to Secondary", used when the gradient is
switched on (0xe2a0f0), which then sets the radius to 1.0.
```

## ligne 1384 — `pub const TEXT_GRADIENT_RADIUS: f32 = 1.0;`

```text
The radius the gradient switch writes (0xe2a0f0: `fmov d0, #1.0`).
```

## ligne 1387 — `pub fn set_text_gradient(p: &mut WidgetProps, on: bool) {`

```text
The Text "Gradient" switch (0xe2a0f0): on copies the template and turns Auto Size off; off
removes the gradient.
```

## ligne 1407 — `fn default() -> Self {`

```text
The toggle's callback (0xe29fb8) starts at 600 ms with no curve.
```

## ligne 1413 — `pub const TEXT_ANIMATION_MS: f32 = 600.0;`

```text
FFTextClass "Animate Changes" default duration (0xe29fb8: 600 passed to IntToFFValue).
```

## ligne 1437 — `pub struct TabBarSettings {`

```text
FFTabBar fields with the defaults of FFTabBarClass.defaultProto (0xeee874). The label
colour and label style are the node's `color` (PRIMARY_TEXT) and `style` (TITLE_MEDIUM).
```

## ligne 1470 — `pub border_width: f32,`

```text
"Border Width" 2.0 and "Border Radius" 8.0 (fmov d0 at 0xeeeabc / 0xeeead4).
```

## ligne 1474 — `pub button_margin: [f32; 4],`

```text
"Button Margin" (start/end) and "Tab Bar Margin" (all sides): set by the default
proto from boxed pool Doubles PP+0x24c20 and PP+0x4558 whose values aren't read.
```

## ligne 1500 — `custom_unselected_style: true,`

```text
On for a new Tab Bar on both captures (right/tabbar, round13/tabbar).
```

## ligne 1556 — `pub fn nests_tab_bar(root: &Node, parent: u64, node: &Node) -> bool {`

```text
A TabBar's children alternate tab and page (tabChildren 0x47c144 keeps even
positions, tabViewChildren 0x47c040 odd ones). Each page is a PlaceholderWidget
slot ("TabBar Page") holding the page content.
Whether putting `node` under `parent` would put a TabBar inside another TabBar
(FFTabBarClass.shouldBeAdded 0xc8d5b0).
```

## ligne 1592 — `pub fn signature_pen_width(p: &WidgetProps) -> f32 {`

```text
Pen width a signature draws with: its own value, or 2.0 when unset (0xb8ca74).
```

## ligne 1611 — `OnReorder,`

```text
ON_REORDER (ListViewCodeGen 0x45b400), "On Reorder".
```

## ligne 1613 — `OnScrolledToEnd,`

```text
ON_SCROLLED_TO_END, ON_SCROLLED_TO_START, ON_SCROLL_DIRECTION_CHANGED (0x45b4c4-0x45b52c).
```

## ligne 2127 — `pub fn can_take(&self, kind: Kind) -> bool {`

```text
Whether `kind` may be put inside this widget. A RichText takes only its spans
(shouldAddChildInternal 0xb9e500) and a span goes only in a RichText (0x121c778).
A TabBar gets its tabs and pages only from its "Active Tab" selector
(shouldAddChildInternal 0xb9eb1c) and a Tab only lives in a TabBar (0x121c908).
```

## ligne 2154 — `Some("Add a SlidableActionWidget in the ListTile \"Slidable Properties\"".into())`

```text
FFListTileClass.shouldAddChildInternal (0xb9e424).
```

## ligne 2157 — `Some("Cannot add a widget directly to the Paginated Data Table widget.".into())`

```text
FFPaginatedDataTableClass.shouldAddChildInternal (0xb9e4d4).
```

## ligne 2198 — `pub template: String,`

```text
The FlutterFlow template the bar was made from (templateType, e.g. BACK_BUTTON_LEFT_TITLE); empty for a bar of
widgets. The Widget Tree lists a template's bar after the body (VocoStar SettingsUser in FlutterFlow 7.2.44).
```

## ligne 2202 — `pub after_body: bool,`

```text
The Widget Tree lists the bar after the page's body, as FlutterFlow 7.2.44 does for a page made blank (mytesta:
Column, then AppBar); a project whose outline names the bar first (VocoStar's UserLibrary) keeps it first.
```

## ligne 2322 — `pub exclude_background_dismiss_from_accessibility: bool,`

```text
Captured Scaffold controls; false preserves existing saved projects.
```

## ligne 2532 — `pub fn select_safe_area_mode(&mut self, independent: bool) {`

```text
Original onSelectMode 0x2063be4: independent mode preserves any enabled
edges; a missing/empty mask starts with all four. Uniform mode enables
Safe Area and removes the mask.
```

## ligne 2582 — `ChildWidget,`

```text
A component's "Child Widget" parameter (FFBaseDataType ChildSlotParam, title from
parameterTypeTitle 0x111e990): a widget the component shows where a ChildSlot is.
Offered for component parameters only (allowedWidgetClassParametersMap 0xbcc298).
```

## ligne 2586 — `CustomClass,`

```text
"Custom Class" (round13/childwidget/custom-class-type.png): an instance of a class of the
project's custom code, its class name in `data_type` (Source / Class menus).
```

## ligne 2594 — `VideoPath,`

```text
The rest of the original's field types (rubriques20261114/orig/02-page-tabs/11..13).
```

## ligne 2786 — `c("Accent 4", 0xFFFFFF, 0x262D34),`

```text
round14/theme-colors-dark.png: #262D34 at 70 % in dark mode.
```

## ligne 2788 — `c("Success", 0x249689, 0x249689),`

```text
Order and values of the original's Semantic Colors (theme/05-presets.png).
```

## ligne 2799 — `colors[11].light = [0xFF, 0xFF, 0xFF, 0xCC];`

```text
Accent 4 is white at 80 % (constant 0xCCFFFFFF in the snapshot).
```

## ligne 3023 — `pub page: Option<u64>,`

```text
A Page Level block belongs to this page (Action Blocks › Scope: orig/04-actions/09).
```

## ligne 3103 — `pub fn bundle_id(project: &Project) -> String {`

```text
App Details › Package Name: "app.package_id", by default "com.mycompany." and the project
name's letters and digits in lower case ("My App" → com.mycompany.myapp, round13/app-details.png;
the fallback "myapp" for a name without any is estimated).
```

## ligne 3113 — `let mut words: Vec<String> = vec![];`

```text
As FlutterFlow names the pubspec (7.2.41, shots/chasse-bugs/ff C9: "FullApp chasse bugs" → full_app_chasse_bugs):
the project's name in snake_case, its words split at a capital too (FullApp → full_app).
```

## ligne 3145 — `pub fn project_name_error(name: &str) -> Option<String> {`

```text
FlutterFlow's check of a project's name (7.2.41: the editor's, pp+0xf8780, then the code generator's, pp+0x9aa78;
seen: shots/chasse-bugs/ff/C9), with its messages.
```

## ligne 3418 — `*c.props.cross_axis_mut() = CrossAxis::Center;`

```text
A blank page's Column: Cross Axis Alignment Center (FlutterFlow 7.2.44, captures 03-column).
```

## ligne 3433 — `pub fn project_from_template(template: &str, name: &str) -> Project {`

```text
A starter project. "Travel App" is the sample the editor opens for screenshots.
```
