# module/build/src/export/codegen/tree.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 7 — `pub fn focus_border_props(n: &Names, f: &crate::editor::property::inspector::FocusBorder) -> Vec<String> {`

```text
generateFocusBorderProps (0x1fb7e4) for FullFocusIndicator: `border:` (Border.all, or
FlutterFlowStyledBorder for a dotted / dashed / dash-dotted style, 0x1fbf70), `borderRadius:` and
`padding:`; unset width or colour are left out.
```

## ligne 63 — `pub(crate) fn scroll_controller(id: u64) -> String {`

```text
A scrollable's controller kept in the page state: its own ScrollController, disposed
with the page (scrollableInitStateCode 0x496a74 / scrollableDisposeCode 0x496990; the
page's PrimaryScrollController is only used when an app bar needs it, not modelled).
```

## ligne 321 — `if crate::editor::property::inspector::allow_focus_border(n) {`

```text
wrapInDisabledState (0x18b50c): "Exclude Focus" takes the widget out of keyboard focus
and disables its semantics while the condition holds.
```

## ligne 330 — `if let Some(order) = n.inspector.focus_order.filter(|o| *o > 0.0) {`

```text
wrapInFocusTraversalWidget (0x1faad4): an order above 0, then the traversal group.
```

## ligne 341 — `let focus = (crate::editor::property::inspector::shows_focus_border(n) && !own.focus_border).then(|| n.inspect…`

```text
wrapWithFocusIndicator (0x1fb460): with a focus border the tap wrapper is a FullFocusIndicator.
```

## ligne 363 — `self.line(ind, &format!("{}(", self.names.focus_indicator));`

```text
ButtonCodeGen (0x41f93c): the button keeps its onPressed; the indicator only draws the
border while the button has keyboard focus.
```
