use crate::core::model::{Kind, Node, Project};

pub const NESTED_DYNAMIC_LIMIT: usize = 3;

pub fn nested_dynamic_label(kind: Kind) -> Option<&'static str> {
    Some(match kind {
        Kind::Column => "Column", Kind::Row => "Row", Kind::Flex => "Flex", Kind::Stack => "Stack",
        Kind::Wrap => "Wrap", Kind::ListView => "List View", Kind::GridView => "Grid View",
        _ => return None,
    })
}

pub fn nested_dynamic_levels(n: &Node) -> usize {
    let own = usize::from(n.inspector.dynamic.is_some());
    own + n.children.iter().map(nested_dynamic_levels).max().unwrap_or(0)
}

pub fn nested_dynamic(n: &Node) -> Option<(u8, String)> {
    let name = nested_dynamic_label(n.kind)?;
    (nested_dynamic_levels(n) > NESTED_DYNAMIC_LIMIT)
        .then(|| (1, format!("{name} has a lot of nested widgets with dynamic children. Too many levels of nesting can cause performance issues.")))
}

pub fn multi_child(_: &Project, n: &Node) -> Vec<(u8, String)> {
    nested_dynamic(n).into_iter().collect()
}

pub fn row_column(p: &Project, n: &Node) -> Vec<(u8, String)> {
    let mut v = multi_child(p, n);
    for trigger in [crate::core::model::Trigger::OnScrolledToEnd, crate::core::model::Trigger::OnScrolledToStart, crate::core::model::Trigger::OnScrollDirectionChanged] {
        if n.flows.iter().any(|f| f.trigger == trigger && !f.actions.is_empty()) {
            v.push((1, format!("{}: {} actions aren't exported; only a ListView has this trigger.", n.kind.label(), trigger.label())));
        }
    }
    v
}

pub fn misplaced_spans(n: &Node) -> Vec<(u8, String, u64)> {
    n.children
        .iter()
        .filter(|c| c.kind == Kind::RichTextSpan && n.kind != Kind::RichText)
        .map(|c| (2, "RichTextSpan can only be used as a child of RichText.".to_string(), c.id))
        .collect()
}

pub fn missing_action(n: &Node, page: &str) -> Option<(u8, String)> {
    (matches!(n.kind, Kind::Button | Kind::Calendar) && n.flows.iter().all(|f| f.actions.is_empty()))
        .then(|| (0, format!("{} on {page} has no action", n.display_name())))
}

pub fn is_primary_scroll(n: &Node) -> bool {
    match n.kind {
        Kind::Column => n.props.scroll().scrollable && n.props.scroll().primary,
        Kind::ListView | Kind::GridView => crate::widget::field::of(&n).get("primary").is_some_and(|input| input.value == "true"),
        _ => false,
    }
}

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
