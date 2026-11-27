//! How the code being written reaches the app state (lot 4b, PLAN_CODE_PROPRE.md phases 4 and 6c).
//!
//! The generator writes the app state as the export says it, according to where the code goes:
//!
//! - in an action flow of a page, a component or an action block (`Gen::actions`): the state its `BuildContext` gives,
//!   read once at the flow's start, before any `await`: `final appState = context.read<AppState>();`, then
//!   `appState.count = appState.count + 1;` (`Access::Flow`);
//! - in a page's or component's build (`Access::Build`): each value it shows is selected at the top of the build
//!   method that shows it, `final count = context.select<AppState, int>((s) => s.count);`, and read as `count` below:
//!   the widget is rebuilt when that value changes, not on the whole state. The generator marks each read
//!   (`/*@state count*/`); the page's assembly declares and names them once the file is finished
//!   (crate::export::codegen::standard_state::select_in_builds), since the build methods are only known after the cuts of
//!   lot 4i and a local mustn't take a name the file already says;
//! - everywhere else (main.dart, field initialisers, the app's services, a widget's code on its own): `AppState.instance`,
//!   the one way to the state without a `BuildContext` (`Access::Instance`).
//!
//! The access is the thread's while the code is written (`with_access`): the bindings, the custom values and the
//! conditions that read the state are written by functions far from the generator, which ask `app_state_value`.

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
    /// Whether the flow being written read the state (its `final appState = …` is written then).
    static FLOW_READ: Cell<bool> = const { Cell::new(false) };
}

/// The local an action flow keeps the state in.
pub(crate) const STATE_LOCAL: &str = "appState";

/// `write` with the state reached as `access` says; whether a flow's code read it.
pub(crate) fn with_access<R>(access: Access, write: impl FnOnce() -> R) -> (R, bool) {
    let before = ACCESS.with(|a| a.replace(access));
    let read_before = FLOW_READ.with(|r| r.replace(false));
    let out = write();
    ACCESS.with(|a| a.set(before));
    let read = FLOW_READ.with(|r| r.replace(read_before));
    (out, read)
}

/// The state itself, as the code being written reaches it: `AppState.instance`, `appState`, or (a build's write or
/// call) `context.read<AppState>()`.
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

/// A value of the state the code reads (`count`): `AppState.instance.count`, `appState.count`, or in a build the mark
/// of a selected value (`/*@state count*/`).
pub(crate) fn app_state_value(name: &str) -> String {
    match ACCESS.with(Cell::get) {
        Access::Build => format!("{BUILD_MARK_START}{name}{BUILD_MARK_END}"),
        _ => format!("{}.{name}", app_state_object()),
    }
}

/// A value of the state the code writes (`count = …`): never a selected value.
pub(crate) fn app_state_target(name: &str) -> String {
    format!("{}.{name}", app_state_object())
}

/// The mark of a value a build reads, resolved by the page's assembly.
pub(crate) const BUILD_MARK_START: &str = "/*@state ";
pub(crate) const BUILD_MARK_END: &str = "*/";

// ---------------------------------------------------------------- the builds' selected values

/// The type of each value of the state (`count` → `int`), as lib/app_state.dart declares its getter: the variables,
/// then the constants (a constant of the same name is the getter that counts).
pub(crate) fn state_types(project: &Project) -> HashMap<String, String> {
    let mut types = HashMap::new();
    for v in project.app_state.iter().chain(&project.constants) {
        let ty = if v.is_list { format!("List<{}>", v.ty.dart()) } else { v.ty.dart().to_string() };
        types.insert(camel(&v.name), ty);
    }
    types
}


/// Whether `code` is only the mark of a value a build reads (a name, once the build selects it).
pub(crate) fn is_build_mark(code: &str) -> bool {
    code.strip_prefix(BUILD_MARK_START).and_then(|m| m.strip_suffix(BUILD_MARK_END)).is_some_and(|name| !name.contains(BUILD_MARK_END) && !name.contains(' '))
}

/// The mark of the order in which some code names the values a build reads (`/*@order a b*/`), when it writes them
/// in another order: a translated text's arguments go in its placeholders' order, but the build selects the values in
/// the order the text names them. Empty when `code` names none. The page's assembly takes it out.
pub(crate) fn read_order(code: &str) -> String {
    let names = marked_values(code);
    if names.is_empty() { return String::new(); }
    format!("{ORDER_MARK_START}{}{BUILD_MARK_END}", names.join(" "))
}

/// The values marked in `code`, in order.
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

/// The mark of the order of some values a build reads (`read_order`).
pub(crate) const ORDER_MARK_START: &str = "/*@order ";
