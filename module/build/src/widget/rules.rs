//! Rules several kinds share (PLAN_MIGRATION.md, phase 4): a migrated widget's `rules` call them, and
//! `FlowApp::project_issues` calls them for the kinds still outside the registry, at the place their message had.

use crate::core::model::{Kind, Node, Project};

/// Limit of `hasOverlyNestedDynamicChildren` (0x4adb58: `cmp x0, #3`, warn when greater).
pub const NESTED_DYNAMIC_LIMIT: usize = 3;

/// Widgets whose generators warn about nested dynamic children, with the name their
/// message uses (App strings "<Name> has a lot of nested widgets with dynamic children…").
pub fn nested_dynamic_label(kind: Kind) -> Option<&'static str> {
    Some(match kind {
        Kind::Column => "Column", Kind::Row => "Row", Kind::Flex => "Flex", Kind::Stack => "Stack",
        Kind::Wrap => "Wrap", Kind::ListView => "List View", Kind::GridView => "Grid View",
        _ => return None,
    })
}

/// `_numLevelsNestedDynamicChildren` (0x4adb9c): one level for the node when it generates
/// dynamic children, plus the deepest such count among its children.
pub fn nested_dynamic_levels(n: &Node) -> usize {
    let own = usize::from(n.inspector.dynamic.is_some());
    own + n.children.iter().map(nested_dynamic_levels).max().unwrap_or(0)
}

/// multi_child_util.hasOverlyNestedDynamicChildren 0x4adb58: more than 3 nested levels of dynamic children below a
/// multi-child widget (a warning naming the widget).
pub fn nested_dynamic(n: &Node) -> Option<(u8, String)> {
    let name = nested_dynamic_label(n.kind)?;
    (nested_dynamic_levels(n) > NESTED_DYNAMIC_LIMIT)
        .then(|| (1, format!("{name} has a lot of nested widgets with dynamic children. Too many levels of nesting can cause performance issues.")))
}

/// The rules of a multi-child layout (Row, Column, Flex, Stack, Wrap).
pub fn multi_child(_: &Project, n: &Node) -> Vec<(u8, String)> {
    nested_dynamic(n).into_iter().collect()
}

/// The rules of a Row, Column or Flex: a multi-child layout's, then a warning for each scroll trigger holding actions
/// (On Scrolled To End / Start, On Scroll Direction Changed: the agent or an older project could set them; the
/// original offers them on a ListView only, ListViewCodeGen 0x45b400), which the code leaves out.
pub fn row_column(p: &Project, n: &Node) -> Vec<(u8, String)> {
    let mut v = multi_child(p, n);
    for trigger in [crate::core::model::Trigger::OnScrolledToEnd, crate::core::model::Trigger::OnScrolledToStart, crate::core::model::Trigger::OnScrollDirectionChanged] {
        if n.flows.iter().any(|f| f.trigger == trigger && !f.actions.is_empty()) {
            v.push((1, format!("{}: {} actions aren't exported; only a ListView has this trigger.", n.kind.label(), trigger.label())));
        }
    }
    v
}

/// RichTextSpanCodeGen.projectErrorsInternal (0x4e1204): the spans among the children of a widget that isn't a
/// RichText, each an error on the span (its id). `project_issues` checks it on the parent, before the parent's
/// rules (the nested dynamic children warning of a Row came after it), so it stays there rather than in the span's.
pub fn misplaced_spans(n: &Node) -> Vec<(u8, String, u64)> {
    n.children
        .iter()
        .filter(|c| c.kind == Kind::RichTextSpan && n.kind != Kind::RichText)
        .map(|c| (2, "RichTextSpan can only be used as a child of RichText.".to_string(), c.id))
        .collect()
}

/// A Button or a Calendar without any action: a note (severity 0) naming it and its page (FlutterFlow 7.2.44's
/// « Suggestions » count goes up by one for a new Button or Calendar, not for an IconButton: widgets/flutterflow/28, 29,
/// 34). `project_issues` checks it before the widget's other checks, with the page's name, so it stays there rather
/// than in the kinds' rules.
pub fn missing_action(n: &Node, page: &str) -> Option<(u8, String)> {
    (matches!(n.kind, Kind::Button | Kind::Calendar) && n.flows.iter().all(|f| f.actions.is_empty()))
        .then(|| (0, format!("{} on {page} has no action", n.display_name())))
}

/// Whether a widget is a primary scroll view (multi_child_util.hasPrimaryScroll 0x4ad9fc): a
/// scrollable primary Column, or a list or grid whose Additional Properties set Primary.
pub fn is_primary_scroll(n: &Node) -> bool {
    match n.kind {
        Kind::Column => n.props.scroll().scrollable && n.props.scroll().primary,
        Kind::ListView | Kind::GridView => crate::widget::field::of(&n).get("primary").is_some_and(|input| input.value == "true"),
        _ => false,
    }
}

/// hasPrimaryScroll / hasPrimaryScrollDescendant (0x4ad9fc / 0x4ad5e0, FlexCodeGen 0x4b2a10): a primary scroll view
/// holding another one. `project_issues` checks it on every widget before the widget's own checks (actions, focus
/// border, semantic label, the registry's rules), so it stays there rather than in Column's rules.
pub fn nested_primary_scroll(n: &Node) -> Option<(u8, String)> {
    if !is_primary_scroll(n) {
        return None;
    }
    let mut nested = false;
    for c in &n.children {
        c.walk(&mut |d| nested |= is_primary_scroll(d));
    }
    nested.then(|| (1, "Multiple primary scrollable widgets nested within each other. Typically only one should be set as primary.".to_string()))
}
