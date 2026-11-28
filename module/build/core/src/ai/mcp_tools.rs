use crate::core::model::Node;

pub fn outline(n: &Node, depth: usize, out: &mut String) {
    let label = if n.props.text().is_empty() { String::new() } else { format!(" \"{}\"", n.props.text().chars().take(40).collect::<String>()) };
    out.push_str(&format!("{}- {:?} #{}{}{}\n", "  ".repeat(depth), n.kind, n.id, if n.name.is_empty() { String::new() } else { format!(" ({})", n.name) }, label));
    for c in &n.children {
        outline(c, depth + 1, out);
    }
}
