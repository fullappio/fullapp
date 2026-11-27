use super::*;
use std::cell::Cell;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Access {
    Instance,
    Flow,
    Build,
}

thread_local! {
    static ACCESS: Cell<Access> = const { Cell::new(Access::Instance) };
    static FLOW_READ: Cell<bool> = const { Cell::new(false) };
}

pub(crate) const STATE_LOCAL: &str = "appState";

pub(crate) fn with_access<R>(access: Access, write: impl FnOnce() -> R) -> (R, bool) {
    let before = ACCESS.with(|a| a.replace(access));
    let read_before = FLOW_READ.with(|r| r.replace(false));
    let out = write();
    ACCESS.with(|a| a.set(before));
    let read = FLOW_READ.with(|r| r.replace(read_before));
    (out, read)
}

pub(crate) fn app_state_object() -> String {
    let n = &Names::STANDARD;
    match ACCESS.with(Cell::get) {
        Access::Instance => format!("{}.instance", n.app_state),
        Access::Flow => {
            FLOW_READ.with(|r| r.set(true));
            STATE_LOCAL.to_string()
        }
        Access::Build => format!("context.read<{}>()", n.app_state),
    }
}

pub(crate) fn app_state_value(name: &str) -> String {
    match ACCESS.with(Cell::get) {
        Access::Build => format!("{BUILD_MARK_START}{name}{BUILD_MARK_END}"),
        _ => format!("{}.{name}", app_state_object()),
    }
}

pub(crate) fn app_state_target(name: &str) -> String {
    format!("{}.{name}", app_state_object())
}

pub(crate) const BUILD_MARK_START: &str = "/*@state ";
pub(crate) const BUILD_MARK_END: &str = "*/";

pub(crate) fn state_types(project: &Project) -> HashMap<String, String> {
    let mut types = HashMap::new();
    for v in project.app_state.iter().chain(&project.constants) {
        let ty = if v.is_list { format!("List<{}>", v.ty.dart()) } else { v.ty.dart().to_string() };
        types.insert(camel(&v.name), ty);
    }
    types
}

pub(crate) fn is_build_mark(code: &str) -> bool {
    code.strip_prefix(BUILD_MARK_START).and_then(|m| m.strip_suffix(BUILD_MARK_END)).is_some_and(|name| !name.contains(BUILD_MARK_END) && !name.contains(' '))
}

pub(crate) fn read_order(code: &str) -> String {
    let names = marked_values(code);
    if names.is_empty() { return String::new(); }
    format!("{ORDER_MARK_START}{}{BUILD_MARK_END}", names.join(" "))
}

fn marked_values(code: &str) -> Vec<&str> {
    let mut out = vec![];
    let mut rest = code;
    while let Some(i) = rest.find(BUILD_MARK_START) {
        let after = &rest[i + BUILD_MARK_START.len()..];
        let Some(end) = after.find(BUILD_MARK_END) else { break };
        out.push(&after[..end]);
        rest = &after[end..];
    }
    out
}

pub(crate) const ORDER_MARK_START: &str = "/*@order ";
