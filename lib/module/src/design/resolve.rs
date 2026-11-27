use super::model::{Component, Kind, Node};
use super::theme::Theme;

/// Replace component instances by their resolved trees (inner ids zeroed).
pub fn expand(root: &Node, comps: &[Component]) -> Node {
    let mut n = root.clone();
    expand_in(&mut n, comps, 0);
    n
}

fn expand_in(n: &mut Node, comps: &[Component], guard: usize) {
    if n.kind == Kind::Instance {
        // children of an instance are the content of the component's slot ("$slot")
        let mut slot_content = std::mem::take(&mut n.children);
        for c in slot_content.iter_mut() {
            expand_in(c, comps, guard);
        }
        if guard < 4 {
            if let Some(c) = comps.iter().find(|c| c.id == n.props.component) {
                let mut inner = c.resolve(&n.props.variant, &n.props.params);
                expand_in(&mut inner, comps, guard + 1);
                inner.walk_mut(&mut |x| x.id = 0);
                fill_slot(&mut inner, &mut slot_content);
                n.children.push(inner);
            }
        }
        return;
    }
    for c in n.children.iter_mut() {
        expand_in(c, comps, guard);
    }
}

/// Put an instance's own children where the component has its "$slot" node.
fn fill_slot(n: &mut Node, content: &mut Vec<Node>) -> bool {
    if let Some(i) = n.children.iter().position(|c| c.name == "$slot") {
        let items = std::mem::take(content);
        n.children.splice(i..=i, items);
        return true;
    }
    n.children.iter_mut().any(|c| fill_slot(c, content))
}

/// Font size, line height and weight (100-900) of a text-bearing node.
pub fn text_size(n: &Node, theme: &Theme) -> (f32, f32, f32) {
    let ts = theme.text_style(&n.props.text_style);
    let size = if n.props.font_size > 0.0 && !matches!(n.kind, Kind::Icon | Kind::Avatar) {
        n.props.font_size
    } else {
        ts.size
    };
    let lh = if n.props.line_height > 0.0 { n.props.line_height } else { ts.height };
    let weight = if n.props.weight > 0.0 {
        n.props.weight
    } else if n.props.bold {
        (ts.weight as f32).max(700.0)
    } else {
        ts.weight as f32
    };
    (size, lh, weight)
}

/// The font family a text-bearing node is drawn with: its own "primary" / "secondary" /
/// "mono" choice, else its text style's, named by the theme ("Source Sans 3").
pub fn text_family<'a>(n: &Node, theme: &'a Theme) -> &'a str {
    let role = match n.props.font.as_str() {
        "secondary" => super::theme::FontRole::Secondary,
        "mono" => super::theme::FontRole::Mono,
        "primary" => super::theme::FontRole::Primary,
        _ => theme.text_style(&n.props.text_style).font,
    };
    theme.font_for(role)
}
