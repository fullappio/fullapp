# module/build/src/editor/property/inspector.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::{studio::*, core::{bindings::{Binding, Choice, Input, Source}, model::*}};`

```text
Contextual object inspector. Reference images and field provenance are in
evidence/object-inspector-reference; a saved configuration is never a claim
that an authenticated backend request has succeeded.
```

## ligne 31 — `pub fn allow_focus_border(n: &Node) -> bool {`

```text
allowFocusBorderConfig (0x13f6d94): never a DropDown (it has its own Focus Border Color),
otherwise only a widget with actions. (Tooltips and a Text Field's password icon have their own
cases in the original, not rebuilt. Icon Buttons aren't wrapped by any generator that calls
wrapWithFocusIndicator, so they're left out too.)
```

## ligne 42 — `pub fn password_icon_focusable(n: &Node) -> bool {`

```text
isPasswordIconKeyboardFocusConfigAvailable (0x480ca4): a password field whose eye icon is shown
and can be reached with the keyboard.
```

## ligne 53 — `pub fn focus_border_errors(n: &Node) -> Vec<&'static str> {`

```text
_misconfiguredFocusBorderErrors (0x13f5db4).
```

## ligne 73 — `pub fn dynamic_configurable(node: &Node) -> bool {`

```text
Original inspector predicate 0x1f9cecc: allowDynamicChildren(node) &&
!node.backendQuery.parameter.isList. API responses here are raw JSON;
they still need an explicit list/path selection in the generator.
```

## ligne 85 — `pub fn dynamic_name_error(name: &str) -> Option<&'static str> {`

```text
Default checks observed in 0xbb8cf0, called by 0x1f94d14. Project/library
collision discovery remains the local identifier adapter (see MECHANICS).
```

## ligne 94 — `const RESERVED: &[&str] = &["else","enum","in","assert","super","extends","is","switch",`

```text
Original literal collection PP+0x3b310 (44 words), not an invented list
of every current Dart keyword. Compare its raw and camel-case names.
```

## ligne 108 — `pub fn variable_name_error(name: &str, others: &[&str]) -> Option<String> {`

```text
FlutterFlow's name check of a variable (App State, constants, a data type's fields: variableNameValidator
0x3d058c / 0xbb8cf0, seen in 7.2.41: shots/chasse-bugs/ff/C8), with its exact messages: the rules of
`dynamic_name_error`, the reserved word said by name, then a name another of the list already has.
```

## ligne 225 — `pub fn component_parameter_title(variable: &Variable) -> String {`

```text
ComponentPropertyEditor.get_title, 0x24b743c; parameterTypeTitle,
0x111e990. Data Type/Enum retain this model's local labels.
```

## ligne 233 — `pub fn parameter_title(ui: &mut Ui, salt: &str, variable: &Variable, input: &mut Input, choices: &[Choice]) {`

```text
A parameter's title as FlutterFlow's instance panel writes it (04-…-rightpanel.png): « mediaID  [String] », a red *
when it is required, then the orange ⚙ whose menu sets it from a variable (`choices` of its type).
```

## ligne 271 — `let hint = if !literal_string { "" } else if arguments.contains_key(&variable.name) { "[Empty String]" } else …`

```text
0x24b8010: presence and string length are separate checks. An empty
literal remains a supplied value; clearing it removes its presence.
```

## ligne 293 — `if clear.clicked() { arguments.remove(&variable.name); }`

```text
String clear callback 0x24b82a0 and setter 0x24b8304. The Rust
model represents an absent override by omitting its map entry.
```

## ligne 331 — `if crate::core::model::data_table_columns_dynamic(node) {`

```text
stateVariables 0x490ffc / canAccessStateVariable 0x3feb34: "Dynamic Column Index"
for the widgets inside a table whose columns are generated.
```

## ligne 387 — `fn window_kinds(project: &Project) -> Vec<(&'static str, Option<QueryKind>)> {`

```text
The query types the window offers, in the original's order (orig/05-backend/03): Supabase
only once its tables are imported; Custom Class Query isn't part of this version.
```

## ligne 392 — `if !query_sources(project, QueryKind::Sqlite).is_empty() { v.push(("SQLite Query", Some(QueryKind::Sqlite))); …`

```text
SQLite only once the project has its queries, as Supabase (02-onglets-page/09: FlutterFlow 7.2.44 lists five).
```

## ligne 434 — `fn query_menu(ui: &mut Ui, items: &[&str], selected: Option<usize>) -> Option<usize> {`

```text
The window's dropdown menus (orig/05-backend/03): 30-pixel rows, text 17 pixels in, a lighter
card with a border. Returns the clicked row.
```

## ligne 467 — `fn query_window(editor: &mut Editor, ui: &mut Ui, anchor: egui::Rect) -> Option<BackendQuery> {`

```text
The "Backend Query" window beside the panel (orig/05-backend): its type dropdown, the chosen
type's source (or its picture and what's missing), Cancel and Confirm. Returns the query on Confirm.
Measured on the original: 309 by 599 pixels, 315 left of the panel's button and 49 above it.
```

## ligne 524 — `ready = kind == Some(QueryKind::Sqlite);`

```text
The original lets Confirm through for SQLite only (orig/05-backend/010).
```

## ligne 538 — `let rest = (599.0 - 14.0 - 59.0 - (ui.cursor().min.y - top)).max(0.0);`

```text
The buttons sit at the window's foot (orig/05-backend/03): a line, then Cancel and Confirm.
```

## ligne 571 — `if editor.selected.is_some() { ui.add_space(4.0); }`

```text
Only "Add Query" until there is one (right/tabs/tab-backend-0.png); it opens the
"Backend Query" window to choose the type and source (orig/05-backend).
A widget's tab starts 4 lower than the page's (05-text/42: Add Query at 169).
```

## ligne 576 — `if add.clicked() { ui.data_mut(|d| d.insert_temp(egui::Id::new("backend_query_window"), QueryWindow { open: tr…`

```text
The window opens with its type box closed (02-onglets-page/08-add-query, FlutterFlow 7.2.44).
```

## ligne 800 — `pub fn widget_errors(project: &Project) -> Vec<(u64, u64, String)> {`

```text
The widgets' problems with their page or component and widget ids: FlutterFlow's messages, which name the widget
("Collection not set in backend query for Column", 7.2.41 pp+0xd79a0; seen: shots/chasse-bugs/ff/C10). They were
"Column: Select an existing data source.", which didn't say which of a project's Columns.
```

## ligne 823 — `let source_error = match query.kind {`

```text
FlutterFlow's messages for the source of each kind of query (pp+0xd79a0…, "API call not found", "SQLite
query not found", "Table is not properly set in database query for …").
```

## ligne 838 — `if dynamic_name_error(&dynamic.variable).is_some() {`

```text
FlutterFlow's two messages (pp+0xd7980, pp+0xd7990).
```

## ligne 855 — `fn actions(list: &mut [crate::core::model::Action], ids: &std::collections::HashMap<u64,u64>) {`

```text
An action's widget (Validate Form's Form, Set Form Field's field…): the copy's own when it was copied with it,
as FlutterFlow's paste and Duplicate (shots/chasse-bugs/ff2, D1); a widget outside the copy stays the original.
```

## ligne 915 — `pub struct DraftField { pub var: Variable, pub typed: bool, pub open: bool, pub list_open: bool }`

```text
One field of the State Management draft (rubriques20261114/orig/02-page-tabs): the variable,
whether a type was chosen ("Select type" until then), the card open, the list editor open.
```

## ligne 966 — `pub fn local_state_panel(editor: &mut Editor, ui: &mut Ui) {`

```text
"Local Page State Variables" (State Management, orig/02-page-tabs/09..28): a draft of the
fields, each a "State Field" card (Field Name, Description, Type with its 22 kinds, Is List |
Nullable, Initial Field Value), "+ Add Field", and Cancel / Confirm while it differs.
```

## ligne 1018 — `let rule = ui.min_rect().bottom();`

```text
Measured on orig/02-page-tabs/10-add-field: a rule under the header, fields 32
tall, 22 px from a field to the next label.
```

## ligne 1026 — `if focus == Some(i) { name_edit.request_focus(); }`

```text
A new field's name takes the focus (orig/02-page-tabs/10-add-field).
```

## ligne 1048 — `ui.spacing_mut().item_spacing.y = 0.0;`

```text
One row every 32 px (orig/02-page-tabs/11-type-menu).
```

## ligne 1083 — `ui.add_space(12.0);`

```text
Spacing measured on orig/02-page-tabs/24-add-item.
```

## ligne 1174 — `pub fn variables_ui_with(ui: &mut Ui, variables: &mut Vec<Variable>, types: &[String], base: &str, child_widge…`

```text
`child_widget` also offers the "Child Widget" type (component parameters only,
allowedWidgetClassParametersMap 0xbcc298 includeChildWidget).
```

## ligne 1227 — `pub(crate) const SEMANTIC_PROPERTIES: &[(&str, u8)] = &[`

```text
The advanced semantic properties the original lists, in order (orig/10-documentation/04-06):
a switch, a text field, or a short (half-width) field.
```

## ligne 1238 — `pub(crate) const SEMANTIC_ROLES: &[&str] = &["None", "Main", "Navigation", "Region", "Complementary", "Content…`

```text
The semantic roles (orig/10-documentation/07-09).
```

## ligne 1277 — `pub(crate) fn focus_border_rows(ui: &mut Ui, node: &mut Node, theme: &Theme, choices: &[Choice]) {`

```text
The focus border's rows under Focus Traversal Order, for a widget whose border can show (0x13f6d94): Exclude
Focus, Show Border on Focus and, while on, its width, colour, radius, style, dashes and padding.
```

## ligne 1287 — `let password = password_icon_focusable(node);`

```text
A password field's border is its eye icon's (0x480c24).
```

## ligne 1324 — `if focus.style != before && focus.style.styled() {`

```text
0x2783118: a styled style gets a dash length and gap.
```

## ligne 1349 — `pub fn missing_semantic_label_warning(project: &crate::core::model::Project, n: &Node) -> Option<String> {`

```text
_missingSemanticLabelWarning (0x13fa3c8) when _nodeMissingSemanticLabel (0x13fa4ac) holds.
```

## ligne 1677 — `pub fn bind_column(template: &Node, table: u64, index: usize) -> Node {`

```text
The builder repeats a generated table's first header and cell once per column, each with that
column's "Dynamic Column Index" (FFPaginatedDataTableClass builder 0xb6b608).
```

## ligne 1693 — `match effect {`

```text
getAnimationEffectDefaults (0x1610460), isInSelector=false. The selector
demo has different values; it is not the saved effect's default.
```

## ligne 1731 — `pub use crate::verified::RADIANS_PER_DEGREE;`

```text
Original ffValueDegreesToRadians, 0x1e369c / PP+0x3ff10. Exported to Dart.
```

## ligne 1736 — `let text = if matches!(editor.editing, Editing::Component(_)) { "Animations not allowed for Component" } else …`

```text
The original's page tab: a full-width warning, nothing to configure (orig/06-animations/01).
```

## ligne 1752 — `let cubic = |x1: f32, x2: f32| {`

```text
kCurveNameToCurveMap (0x4ecca8). Solve cubic x before evaluating y;
applying a polynomial directly to time does not match Flutter's Cubic.
```

## ligne 1852 — `assert!(tabs(&app).iter().any(|(tab,_,_)|*tab==RightTab::Animations));`

```text
The page has an Animations tab that only says animations aren't allowed, and no
Documentation tab (right/page-tab4.png, page-tab5.png).
```

## ligne 1871 — `app.right=RightTab::DynamicChildren;`

```text
The settings have their own tab (no block in Properties on the live captures).
```

## ligne 1989 — `if !app.project.api_calls.iter().any(|c|c.name=="getItems") { app.project.setup().api_calls.push(crate::editor…`

```text
Add Query opens the "Backend Query" window (orig/05-backend): a type, a source, Confirm.
```

## ligne 1998 — `app.selected=None;app.right=RightTab::LocalState;let count=app.page().unwrap().state.len();`

```text
State Management (orig/02-page-tabs): Add Field opens a draft "State Field"; it becomes a
page variable once named, typed and confirmed.
```
