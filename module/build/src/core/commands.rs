//! Edits of a project as commands (PLAN_MIGRATION.md, phase 2). The agent's MCP tools go through them; the
//! editor's panels will as their widgets move to the registry (phase 4). Each command checks what it is given and
//! changes nothing when it refuses.

use crate::core::model::{Component, DataType, Node, Page, Project, WidgetProps, Variable};
use serde_json::Value;

pub enum Command {
    AddPage { name: String, route: Option<String>, root: Option<Node>, set_initial: bool },
    DeletePage { page: String },
    InsertWidget { page: String, parent_id: Option<u64>, index: Option<usize>, widget: Node },
    ReplaceWidget { page: String, widget_id: u64, widget: Node },
    DeleteWidget { page: String, widget_id: u64 },
    MoveWidget { page: String, widget_id: u64, parent_id: u64, index: Option<usize> },
    /// Change some props of a widget; the others stay. `props` is a part of the widget's props, as get_page shows them.
    SetProps { page: String, widget_id: u64, props: Value },
    SetAppState(Variable),
    SetDataType(DataType),
    /// A whole page (read from Dart, crate::ai::dsl): it replaces the page `replaces` (keeping its place in the list), or
    /// is added when that is None.
    PutPage { replaces: Option<u64>, page: Page },
    /// A whole component, as PutPage.
    PutComponent { replaces: Option<u64>, component: Component },
}

/// Apply a command; the result says what changed.
pub fn apply(p: &mut Project, c: Command) -> Result<String, String> {
    match c {
        Command::AddPage { name, route, root, set_initial } => {
            if name.trim().is_empty() {
                return Err("a page needs a name".into());
            }
            // Two pages of one name are two classes of one name in the code (an export error).
            if let Some(error) = crate::core::document_names::name_error(p, &name, None) {
                return Err(format!("Nothing was changed: {name}: {error}"));
            }
            let mut pg = Page::new(&name);
            pg.id = crate::core::model::new_id();
            if let Some(route) = route.filter(|r| !r.is_empty()) {
                pg.route = route;
            }
            if let Some(root) = root {
                pg.root = root;
            }
            let id = pg.id;
            p.pages.push(pg);
            if set_initial {
                p.initial_page = id;
            }
            Ok(format!("Added page {name} (id {id})"))
        }
        Command::DeletePage { page } => {
            let i = p.pages.iter().position(|x| x.name.eq_ignore_ascii_case(&page) || x.id.to_string() == page).ok_or(format!("no page named {page}"))?;
            if p.pages.len() == 1 {
                return Err("the project needs at least one page".into());
            }
            p.pages.remove(i);
            if !p.pages.iter().any(|x| x.id == p.initial_page) {
                p.initial_page = p.pages[0].id;
            }
            Ok(format!("Deleted page {page}"))
        }
        Command::InsertWidget { page, parent_id, index, widget } => {
            let id = widget.id;
            let p_is_page = p.pages.iter().any(|pg| pg.name.eq_ignore_ascii_case(&page) || pg.id.to_string() == page);
            let root = root_mut(p, &page)?;
            let parent = match parent_id {
                Some(pid) => find_mut(root, pid).ok_or(format!("no widget #{pid} on that page"))?,
                None => root,
            };
            // What the editor refuses (a Text under a Text, a span outside a RichText…), the tools refuse too: the
            // export left such a child out without a word.
            if let Some(why) = parent.refusal(widget.kind) {
                return Err(format!("Nothing was changed: #{} ({:?}) can't hold a {:?}: {why}", parent.id, parent.kind, widget.kind));
            }
            if widget.kind == crate::core::model::Kind::ChildSlot && p_is_page {
                return Err("Nothing was changed: a ChildSlot shows a component's Child Widget parameter: it goes in a component, not on a page".into());
            }
            let i = index.map(|i| i.min(parent.children.len())).unwrap_or(parent.children.len());
            parent.children.insert(i, widget);
            Ok(format!("Inserted widget #{id}"))
        }
        Command::ReplaceWidget { page, widget_id, mut widget } => {
            let n = find_mut(root_mut(p, &page)?, widget_id).ok_or(format!("no widget #{widget_id} on that page"))?;
            widget.id = widget_id;
            *n = widget;
            Ok(format!("Replaced widget #{widget_id}"))
        }
        Command::DeleteWidget { page, widget_id } => {
            let root = root_mut(p, &page)?;
            if root.id == widget_id {
                return Err("the page's root widget can't be deleted; replace it instead".into());
            }
            take(root, widget_id).ok_or(format!("no widget #{widget_id} on that page"))?;
            Ok(format!("Deleted widget #{widget_id}"))
        }
        Command::MoveWidget { page, widget_id, parent_id, index } => {
            let root = root_mut(p, &page)?;
            let moved = root.find(widget_id).ok_or(format!("no widget #{widget_id} on that page"))?;
            if moved.find(parent_id).is_some() {
                return Err(format!("widget #{widget_id} can't go inside itself (#{parent_id} is in it)"));
            }
            let Some(parent) = root.find(parent_id) else { return Err(format!("no widget #{parent_id} on that page")) };
            // Checked without the widget moved: put back in its own single-child parent, it fits.
            let mut parent = parent.clone();
            parent.children.retain(|c| c.id != widget_id);
            if let Some(why) = parent.refusal(moved.kind) {
                return Err(format!("Nothing was changed: #{parent_id} ({:?}) can't hold a {:?}: {why}", parent.kind, moved.kind));
            }
            let n = take(root, widget_id).ok_or(format!("widget #{widget_id} is the page's root; it can't move"))?;
            let parent = find_mut(root, parent_id).expect("checked above");
            let i = index.map(|i| i.min(parent.children.len())).unwrap_or(parent.children.len());
            parent.children.insert(i, n);
            Ok(format!("Moved widget #{widget_id}"))
        }
        Command::SetProps { page, widget_id, props } => {
            let n = find_mut(root_mut(p, &page)?, widget_id).ok_or(format!("no widget #{widget_id} on that page"))?;
            // Props under the registry's names (fontSize, textAlign…) go through it; the others are stored fields.
            let names = crate::widget::agent_names(n.kind);
            let mut rest = props.as_object().cloned().ok_or("Nothing was changed: props must be an object")?;
            let mut named: serde_json::Map<String, Value> = names.iter().filter_map(|k| rest.remove(k).map(|v| (k.clone(), v))).collect();
            let mut next = patched_props(&n.props, &Value::Object(rest), &names).map_err(|e| format!("Nothing was changed: {e}"))?;
            crate::widget::set_agent_props(n.kind, &mut next, &mut named).map_err(|e| format!("Nothing was changed: {e}"))?;
            // A binding added under a key the widget doesn't have would do nothing (one it had stays).
            for key in next.bindings.keys().filter(|k| !n.props.bindings.contains_key(*k)) {
                if let Some(problem) = crate::widget::binding_problem(n.kind, key) {
                    return Err(format!("Nothing was changed: {:?} #{widget_id}: {problem}", n.kind));
                }
            }
            n.props = next;
            let keys: Vec<String> = props.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
            Ok(format!("Set {} on widget #{widget_id}", keys.join(", ")))
        }
        Command::SetAppState(v) => {
            // FlutterFlow's check of the name (its App State dialog refuses what fails it: shots/chasse-bugs/ff/C8);
            // changing an existing variable keeps its name.
            if let Some(error) = crate::editor::property::inspector::variable_name_error(&v.name, &[]) {
                return Err(format!("Nothing was changed: App State « {} »: {error}", v.name));
            }
            let name = v.name.clone();
            match p.app_state.iter_mut().find(|x| x.name == name) {
                Some(x) => *x = v,
                None => p.app_state.push(v),
            }
            Ok(format!("App state {name} saved"))
        }
        Command::PutPage { replaces, page } => {
            let (name, id) = (page.name.clone(), page.id);
            if name.trim().is_empty() {
                return Err("a page needs a name".into());
            }
            match replaces {
                Some(old) => {
                    let slot = p.pages.iter_mut().find(|x| x.id == old).ok_or(format!("no page with id {old}"))?;
                    *slot = page;
                    if p.initial_page == old {
                        p.initial_page = id;
                    }
                    Ok(format!("Replaced page {name} (id {id})"))
                }
                None if p.pages.iter().any(|x| x.id == id) => Err(format!("a page already has the id {id}")),
                None => {
                    p.pages.push(page);
                    Ok(format!("Added page {name} (id {id})"))
                }
            }
        }
        Command::PutComponent { replaces, component } => {
            let (name, id) = (component.name.clone(), component.id);
            if name.trim().is_empty() {
                return Err("a component needs a name".into());
            }
            match replaces {
                Some(old) => {
                    let slot = p.components.iter_mut().find(|x| x.id == old).ok_or(format!("no component with id {old}"))?;
                    *slot = component;
                    Ok(format!("Replaced component {name} (id {id})"))
                }
                None if p.components.iter().any(|x| x.id == id) => Err(format!("a component already has the id {id}")),
                None => {
                    p.components.push(component);
                    Ok(format!("Added component {name} (id {id})"))
                }
            }
        }
        Command::SetDataType(d) => {
            if let Some(error) = crate::editor::property::inspector::variable_name_error(&d.name, &[]) {
                return Err(format!("Nothing was changed: data type « {} »: {error}", d.name));
            }
            if d.fields.is_empty() {
                return Err(format!("Nothing was changed: Data Type \"{}\" currently has no fields.", d.name));
            }
            let mut fields: Vec<&str> = vec![];
            for f in &d.fields {
                if let Some(error) = crate::editor::property::inspector::variable_name_error(&f.name, &fields) {
                    return Err(format!("Nothing was changed: field « {} »: {error}", f.name));
                }
                fields.push(&f.name);
            }
            let name = d.name.clone();
            match p.data_types.iter_mut().find(|x| x.name == name) {
                Some(x) => *x = d,
                None => p.data_types.push(d),
            }
            Ok(format!("Data type {name} saved"))
        }
    }
}

/// `props` with `patch` laid over it (objects field by field, colours and other whole values replaced). A field
/// that doesn't exist is refused, with the nearest real name (a stored field or one of `names`).
fn patched_props(props: &WidgetProps, patch: &Value, names: &[String]) -> Result<WidgetProps, String> {
    let before = serde_json::to_value(props).map_err(|e| e.to_string())?;
    let mut v = before.clone();
    lay_over(&mut v, patch);
    let mut unknown = vec![];
    let next: WidgetProps = serde_ignored::deserialize(v, |path| unknown.push(path.to_string())).map_err(|e: serde_json::Error| e.to_string())?;
    if let Some(path) = unknown.first() {
        let (parent, field) = path.rsplit_once('.').unwrap_or(("", path));
        let mut known: Vec<String> = parent.split('.').filter(|s| !s.is_empty()).try_fold(&before, |v, k| v.get(k))
            .and_then(|v| v.as_object()).map(|o| o.keys().cloned().collect()).unwrap_or_default();
        // The registry's names first: on a tie the first nearest name is suggested.
        if parent.is_empty() {
            known.splice(0..0, names.iter().cloned());
        }
        let hint = crate::ai::builder::closest(field, &known).map(|k| format!("; did you mean \"{k}\"?")).unwrap_or_default();
        return Err(format!("\"{path}\" doesn't exist{hint}"));
    }
    Ok(next)
}

fn lay_over(v: &mut Value, patch: &Value) {
    let (Some(o), Some(patch)) = (v.as_object_mut(), patch.as_object()) else { return };
    for (k, pv) in patch {
        match o.get_mut(k) {
            Some(cur) if cur.is_object() && pv.is_object() && !crate::core::storage::taken_whole(k, cur, pv) => lay_over(cur, pv),
            _ => { o.insert(k.clone(), pv.clone()); }
        }
    }
}

/// The root widget of a page or component, found by name (any case) or id.
pub fn root_mut<'a>(p: &'a mut Project, page: &str) -> Result<&'a mut Node, String> {
    let id: Option<u64> = page.parse().ok();
    if let Some(pg) = p.pages.iter_mut().find(|pg| pg.name.eq_ignore_ascii_case(page) || Some(pg.id) == id) {
        return Ok(&mut pg.root);
    }
    if let Some(c) = p.components.iter_mut().find(|c| c.name.eq_ignore_ascii_case(page) || Some(c.id) == id) {
        return Ok(&mut c.root);
    }
    Err(format!("no page or component named {page}"))
}

pub fn find_mut(n: &mut Node, id: u64) -> Option<&mut Node> {
    if n.id == id {
        return Some(n);
    }
    n.children.iter_mut().find_map(|c| find_mut(c, id))
}

fn take(n: &mut Node, id: u64) -> Option<Node> {
    if let Some(i) = n.children.iter().position(|c| c.id == id) {
        return Some(n.children.remove(i));
    }
    n.children.iter_mut().find_map(|c| take(c, id))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page_with_text() -> (Project, u64) {
        let mut p = Project::blank("Commands");
        let mut text = Node::new(crate::core::model::Kind::Text);
        *text.props.text_mut() = "Hello".into();
        let id = text.id;
        p.pages[0].root.children.push(text);
        (p, id)
    }

    #[test]
    fn set_props_changes_only_what_it_is_given() {
        let (mut p, id) = page_with_text();
        apply(&mut p, Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "font_size": 28.0, "bold": true }) }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.text().as_str(), n.props.font_size(), n.props.bold()), ("Hello", 28.0, true));
    }

    #[test]
    fn set_props_refuses_a_field_that_does_not_exist() {
        let (mut p, id) = page_with_text();
        let before = p.clone();
        let e = apply(&mut p, Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "fontsize": 28 }) }).unwrap_err();
        assert_eq!(e, "Nothing was changed: \"fontsize\" doesn't exist; did you mean \"fontSize\"?");
        assert_eq!(p, before);
    }

    #[test]
    fn a_widget_cannot_move_inside_itself() {
        let mut p = Project::blank("Move");
        let mut outer = Node::new(crate::core::model::Kind::Column);
        let inner = Node::new(crate::core::model::Kind::Row);
        let (outer_id, inner_id) = (outer.id, inner.id);
        outer.children.push(inner);
        p.pages[0].root.children.push(outer);
        let before = p.clone();
        assert!(apply(&mut p, Command::MoveWidget { page: "HomePage".into(), widget_id: outer_id, parent_id: inner_id, index: None }).is_err());
        assert_eq!(p, before);
    }
}

#[cfg(test)]
mod registry_tests {
    use super::*;

    #[test]
    fn set_props_takes_flutter_names_for_a_text() {
        let mut p = Project::blank("Names");
        let text = Node::new(crate::core::model::Kind::Text);
        let id = text.id;
        p.pages[0].root.children.push(text);
        apply(&mut p, Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "fontSize": 28, "textAlign": "center", "color": "#FF5722", "maxLines": 2 }) }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.font_size(), n.props.text_align(), n.props.max_lines()), (28.0, crate::core::model::TextAlignment::Center, 2));
        assert_eq!(*n.props.color(), crate::core::model::ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]));
        let e = apply(&mut p, Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "fontSze": 12 }) }).unwrap_err();
        assert!(e.contains("did you mean \"fontSize\"?"), "{e}");
        let e = apply(&mut p, Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "textAlign": "middle" }) }).unwrap_err();
        assert!(e.contains("one of start, center, end, justify"), "{e}");
    }
}
