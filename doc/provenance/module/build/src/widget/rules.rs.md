# module/build/src/widget/rules.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 6 — `pub const NESTED_DYNAMIC_LIMIT: usize = 3;`

```text
Limit of `hasOverlyNestedDynamicChildren` (0x4adb58: `cmp x0, #3`, warn when greater).
```

## ligne 19 — `pub fn nested_dynamic_levels(n: &Node) -> usize {`

```text
`_numLevelsNestedDynamicChildren` (0x4adb9c): one level for the node when it generates
dynamic children, plus the deepest such count among its children.
```

## ligne 26 — `pub fn nested_dynamic(n: &Node) -> Option<(u8, String)> {`

```text
multi_child_util.hasOverlyNestedDynamicChildren 0x4adb58: more than 3 nested levels of dynamic children below a
multi-child widget (a warning naming the widget).
```

## ligne 39 — `pub fn row_column(p: &Project, n: &Node) -> Vec<(u8, String)> {`

```text
The rules of a Row, Column or Flex: a multi-child layout's, then a warning for each scroll trigger holding actions
(On Scrolled To End / Start, On Scroll Direction Changed: the agent or an older project could set them; the
original offers them on a ListView only, ListViewCodeGen 0x45b400), which the code leaves out.
```

## ligne 52 — `pub fn misplaced_spans(n: &Node) -> Vec<(u8, String, u64)> {`

```text
RichTextSpanCodeGen.projectErrorsInternal (0x4e1204): the spans among the children of a widget that isn't a
RichText, each an error on the span (its id). `project_issues` checks it on the parent, before the parent's
rules (the nested dynamic children warning of a Row came after it), so it stays there rather than in the span's.
```

## ligne 63 — `pub fn missing_action(n: &Node, page: &str) -> Option<(u8, String)> {`

```text
A Button or a Calendar without any action: a note (severity 0) naming it and its page (FlutterFlow 7.2.44's
« Suggestions » count goes up by one for a new Button or Calendar, not for an IconButton: widgets/flutterflow/28, 29,
34). `project_issues` checks it before the widget's other checks, with the page's name, so it stays there rather
than in the kinds' rules.
```

## ligne 72 — `pub fn is_primary_scroll(n: &Node) -> bool {`

```text
Whether a widget is a primary scroll view (multi_child_util.hasPrimaryScroll 0x4ad9fc): a
scrollable primary Column, or a list or grid whose Additional Properties set Primary.
```

## ligne 82 — `pub fn nested_primary_scroll(n: &Node) -> Option<(u8, String)> {`

```text
hasPrimaryScroll / hasPrimaryScrollDescendant (0x4ad9fc / 0x4ad5e0, FlexCodeGen 0x4b2a10): a primary scroll view
holding another one. `project_issues` checks it on every widget before the widget's own checks (actions, focus
border, semantic label, the registry's rules), so it stays there rather than in Column's rules.
```
