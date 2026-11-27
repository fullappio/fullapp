# module/build/src/editor/data/variable_sources.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::{core::{bindings::{Argument, Binding, Bindings, Choice, Input, Source}, model::*}, render::Runtime}…`

```text
Set from Variable sources, configured values and export support.
Rules: original 7.2.41 random_data module, recorded in evidence/variable-sources-deep.
```

## ligne 7 — `const RANDOM_DATE_MAX_EPOCH_SECONDS: i64 = 1735689600;`

```text
Original 7.2.41 random date fallback, 0x1058014 / PP+0x3a968.
```

## ligne 83 — `("Random Integer", Integer, vec![arg("min", "Min", Integer, "0"), arg("max", "Max", Integer, "1000")]),`

```text
Selecting a type follows the original type-change callback 0x205d728.
```

## ligne 91 — `out.push(configured(Source::Sample, "Name", String, vec![options("name_type", "Name Type", &["First and Last N…`

```text
randomDataOptions (0x1204a4c) puts these two types under SAMPLE_DATA.
```

## ligne 131 — `if n.kind == Kind::ListView {`

```text
A list's scroll values (ListViewCodeGen.stateVariables 0x4907fc); the visible items only
on a list that can scroll by item (scrollTargetSupportsItemBranch 0x4094d0).
```

## ligne 146 — `if n.kind == Kind::PaginatedDataTable {`

```text
A paginated data table's values (PaginatedDataTableCodeGen.stateVariables 0x490ffc).
```

## ligne 165 — `const TABLE_VALUES: [(&str, &str, VarType, bool); 4] = [`

```text
The data table's values: label, state name, type and whether it is a list
(stateVariables 0x490ffc).
```

## ligne 174 — `pub const LIST_VALUES: [(&str, &str, VarType, bool); 6] = [`

```text
A ListView's values (ListViewCodeGen.stateVariables 0x4907fc): label, state name, type, list.
Scroll Direction is FFScrollDirection in the original; the rebuild gives its name as text.
```

## ligne 184 — `pub const PIXEL_STATES: [&str; 2] = ["_ScrollOffset_", "_ScrollMaxExtent_"];`

```text
Values read from the scroll position (nodeReadsPixelScrollState 0x3f0fcc).
```

## ligne 186 — `pub const ITEM_STATES: [&str; 3] = ["_FirstVisibleIndex_", "_LastVisibleIndex_", "_VisibleIndexes_"];`

```text
Values read from the visible items (nodeReadsItemPositionsState 0x3f0e60).
```

## ligne 209 — `fn list_value_dart(names: &crate::export::codegen::Names, id: &str, state: &str) -> String {`

```text
stateVarCode (0x3ead5c) / internalGenerateStateInfo (0x49bad4): each list value's field,
0.0 / ListScrollDirection.idle / 0 / [] until the list reports it.
```

## ligne 222 — `fn table_value_dart(id: &str, state: &str) -> String {`

```text
stateVarCode (0x3ebac0): the controller field each table value reads.
```

## ligne 229 — `"_DynamicColumnIndex_" => "columnIndex".into(),`

```text
The generated column's index, in scope inside List.generate (0x464bc0).
```

## ligne 283 — `if matches!(c.binding.source, Source::Random | Source::Sample)`

```text
crossesStringMediaLine / baseVariableErrorMessage: 0x205ba30 / 0x23f6b80.
```

## ligne 326 — `fn move_cursor(rows: &[PickerRow], cursor: Option<&PickerRow>, down: bool) -> Option<PickerRow> {`

```text
Original _onV2KeyEvent 0x1648f78 wraps vertical movement, consumes Tab,
activates with Enter and opens/closes groups with the horizontal arrows.
```

## ligne 338 — `fn resolve_cursor(rows: &[PickerRow], navigation: &PickerNavigation, choices: &[Choice], expected: VarType) ->…`

```text
_resolveCursor 0x1646928 retains the identity, then its visible ancestor,
then clamps the previous index. With no identity, _firstMatchIndex
0x1646ca4 prefers a matching actionable leaf, then a matching row, then 0.
Its matching predicate is literal (0x1646f78), independently of fuzzy filtering.
```

## ligne 477 — `let query = search; let mut found = 0;`

```text
The original stores the typed term without trimming (0x164c078),
then filters the hierarchy with fastSearch + literal matches.
```

## ligne 610 — `let subtree=response.rect.union(body.response.rect);`

```text
0x1615a14 reveals descendants at the end and keeps
their parent visible at the start. When the subtree
exceeds the viewport, anchor its parent at the top.
```

## ligne 621 — `ui.label(RichText::new(if query.is_empty() {`

```text
_buildV2Body 0x1613930–0x1613944, PP+0x1aec60/0x1aec68.
```

## ligne 1136 — `fn random_value(b: &Binding, rt: &Runtime) -> Option<String> {`

```text
Runtime formulas: original contribute 0x1058014, PP+0x3a968 / PP+0x3a970.
Native preview keeps its stable local PRNG so values do not change every repaint.
```

## ligne 1937 — `let mut has_carousel = false;`

```text
Carousel controllers (CarouselCodeGen 0x422410) only where a carousel is.
```

## ligne 1947 — `let mut has_positioned = false;`

```text
Item scroll controllers and positions listeners (scrollableStateCode 0x496b58) only where
a list is moved by Scroll To Index.
```

## ligne 1951 — `let mut starts_at_end = false;`

```text
Start at End (wrapInStartAtEnd 0x45c628) remembers per list that it jumped once.
```

## ligne 1955 — `let mut has_table = false;`

```text
The data tables' controllers (PaginatedDataTableCodeGen.stateVarCode 0x3ebac0).
```

## ligne 1959 — `let table_dispose = if has_table { "    for (final controller in _dataTableControllers.values) { controller.di…`

```text
internalGenerateStateInfo (0x49d818) disposes the table's controller with the page.
```

## ligne 1961 — `let shader_flags = if serde_json::to_string(root).unwrap_or_default().contains("\"shader_animation\"")`

```text
generateShaderAnimStateInfo (0x49ecb0): a running flag per shader a Shader Animation
action drives (`bool <name>ShaderAnimRunning = false;`), kept here in one map by widget id.
```

## ligne 1977 — `let directions = if crate::widget::list_view::uses_scroll_direction_trigger(root) { "  final Map<String, Scrol…`

```text
On Scroll Direction Changed remembers each list's last direction (scrollLastDirectionFieldName 0x45d7a4).
```

## ligne 1979 — `let mut reads = (false, false, false);`

```text
internalGenerateStateInfo (0x49bad4): the values a page reads from its lists.
```

## ligne 2009 — `format!("  final Map<String, dynamic> _values = {{{}}};\n  final Map<String, FocusNode> _focus = {{{}}};\n  fi…`

```text
Signature controllers live in the state, keyed by widget id, so Clear Signatures
and Upload Signature can reach them (createClearSignatureCode 0x1141cc0).
```
