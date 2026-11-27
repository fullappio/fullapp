//! The editor application: dashboard, builder, preview and their shared state.

use crate::core::model::*;
pub const LUCIDE_ZAP: char = '\u{e1b4}';

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Editing {
    Page(u64),
    Component(u64),
}

/// Find a widget anywhere in the project (pages, then components).
pub fn find_node(p: &Project, id: u64) -> Option<&Node> {
    p.pages.iter().find_map(|pg| pg.find_any(id)).or_else(|| p.components.iter().find_map(|c| c.root.find(id)))
}

pub fn resolve_vars(text: &str, vars: &std::collections::HashMap<String, String>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find("{{") {
        out.push_str(&rest[..i]);
        if let Some(j) = rest[i..].find("}}") {
            let key = rest[i + 2..i + j].trim();
            match crate::action::code_expr::of_key(key) {
                // A code expression (crate::action::code_expr), computed with the variables' values.
                Some(source) => out.push_str(&crate::action::code_expr::parse(source).ok().and_then(|e| crate::action::code_expr::eval(&e, vars)).unwrap_or_default()),
                None => out.push_str(vars.get(key).map(|s| s.as_str()).unwrap_or("")),
            }
            rest = &rest[i + j + 2..];
        } else {
            out.push_str(&rest[i..]);
            rest = "";
        }
    }
    out.push_str(rest);
    out
}
