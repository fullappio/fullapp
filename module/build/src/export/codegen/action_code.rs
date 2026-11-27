//! The Dart statements of an action flow (`Gen::actions`).

use crate::action::ActionTitle;
use super::*;

thread_local! {
    /// The flows written while a page's or component's file is (`page::promote_outputs`), each as it is in the file.
    pub(crate) static FLOWS: std::cell::RefCell<Option<Vec<String>>> = const { std::cell::RefCell::new(None) };
}

impl Gen<'_> {
    /// A flow's Dart; its numbered outputs (crate::action::numbered_outputs) hold while it is written.
    pub(crate) fn actions(&mut self, ind: usize, actions: &[Action]) {
        let top = self.output_names.is_none();
        if top {
            self.output_names = Some(crate::action::numbered_outputs(actions));
        }
        let start = self.out.len();
        // Settings › Google Analytics › On Actions Start: the flow of the widget being written logs its start, and its
        // actions name the widget in their own events (crate::setting::integration::analytics).
        let _flow = if top { crate::setting::integration::analytics::FlowScope::begin(self.project, actions) } else { None };
        if let Some(log) = _flow.as_ref().and_then(|f| f.start_line.clone()) { self.line(ind, &log); }
        // The flow of a widget or an action block reads its BuildContext's app state once, at its start (lot 4b,
        // crate::export::codegen::state_access): `final appState = context.read<AppState>();`, before any `await`.
        let reads_context = top && (self.page.is_some() || self.component.is_some() || self.in_action_block);
        let read = if reads_context {
            super::state_access::with_access(super::state_access::Access::Flow, || self.flow_actions(ind, actions)).1
        } else {
            self.flow_actions(ind, actions);
            false
        };
        if top {
            self.output_names = None;
            let mut flow = unread_outputs_allowed(&hoist_outputs(&self.out[start..], ind));
            if read {
                flow = format!("{}final {} = context.read<{}>();\n{flow}", "  ".repeat(ind), super::state_access::STATE_LOCAL, self.names.app_state);
            }
            // The flow as written, for the outputs read outside it (`page::promote_outputs`).
            FLOWS.with(|f| if let Some(v) = f.borrow_mut().as_mut() { v.push(flow.clone()) });
            self.out.truncate(start);
            self.out.push_str(&flow);
        }
    }

    fn flow_actions(&mut self, ind: usize, actions: &[Action]) {
        for a in actions {
            // Settings › Google Analytics › On Each Individual Action, On Authentication (crate::setting::integration::analytics).
            for log in crate::setting::integration::analytics::action_lines(self.project, a) { self.line(ind, &log); }
            match a {
                // A page that doesn't exist (deleted) was `HomePageWidget`, which didn't compile in a project without
                // a HomePage; it is said like the catalogue's Navigate To without a page.
                Action::NavigateTo { page } => match self.project.page(*page) {
                    Some(p) => self.line(ind, &format!("context.pushNamed({}.routeName);", self.names.page_class(&p.name))),
                    None => self.line(ind, "// Navigate To: no page selected"),
                },
                Action::NavigateBack => self.line(ind, "context.safePop();"),
                Action::ShowSnackBar { message, millis } => {
                    self.line(ind, "ScaffoldMessenger.of(context).hideCurrentSnackBar();");
                    self.line(ind, "ScaffoldMessenger.of(context).showSnackBar(");
                    self.line(ind + 1, &format!("SnackBar(content: Text({}), duration: Duration(milliseconds: {millis})),", self.text(message)));
                    self.line(ind, ");");
                }
                Action::UpdateAppState { variable, .. } if variable.trim().is_empty() => {
                    self.line(ind, "// Update App State: no field selected");
                }
                Action::UpdateAppState { variable, op, value, index } if op.is_list_op() => {
                    let stmt = list_update_dart(self.project, variable, *op, value, index);
                    if !stmt.starts_with("//") {
                        self.uses_state.set(true);
                    }
                    self.line(ind, &stmt);
                    if !stmt.starts_with("//") && self.rebuilds_after_app_state() {
                        self.line(ind, "safeSetState(() {});");
                    }
                }
                Action::UpdateAppState { variable, op, value, .. } => {
                    self.uses_state.set(true);
                    let v = camel(variable);
                    let ty = self.project.app_state.iter().find(|x| &x.name == variable).map(|x| x.ty).unwrap_or(VarType::String);
                    let list = self.project.app_state.iter().any(|x| &x.name == variable && x.is_list);
                    let lit = if let Some(binding) = crate::editor::code::custom::decode(value) { crate::editor::code::custom::function_dart(&binding, self.project) }
                        // A list set to a typed value: that list (an empty one for none), not a text.
                        else if list && crate::core::bindings::bound(value).is_none() && !value.trim().starts_with("{{") { list_literal(ty, value) }
                        else { state_value(self.project, ty, value) };
                    let (target, value) = (app_state_target(&v), app_state_value(&v));
                    let stmt = match op {
                        StateOp::Set => format!("{target} = {lit};"),
                        StateOp::Toggle => format!("{target} = !{value};"),
                        // An integer plus a value that isn't one (a document's field, a code expression) is a num:
                        // back to an int, as the field is (E-Commerce's totalPrice + the item's price).
                        StateOp::Increment | StateOp::Decrement if ty == VarType::Integer && !list && lit.trim().parse::<i64>().is_err() => {
                            format!("{target} = ({value} {} {lit}).toInt();", if *op == StateOp::Increment { "+" } else { "-" })
                        }
                        StateOp::Increment => format!("{target} = {value} + {lit};"),
                        StateOp::Decrement => format!("{target} = {value} - {lit};"),
                        StateOp::Clear => {
                            let var = self.project.app_state.iter().find(|x| &x.name == variable);
                            let default = var.map(|x| x.default.clone()).unwrap_or_default();
                            // A list goes back to its default list.
                            format!("{target} = {};", if var.is_some_and(|x| x.is_list) { list_literal(ty, &default) } else { literal(ty, &default) })
                        }
                        // The arm above.
                        _ => unreachable!("list operations are written by list_update_dart"),
                    };
                    self.line(ind, &stmt);
                    if self.rebuilds_after_app_state() {
                        self.line(ind, "safeSetState(() {});");
                    }
                }
                Action::LaunchUrl { url } => self.line(ind, &format!("await launchURL({});", self.text(url))),
                Action::Wait { millis } => self.line(ind, &format!("await Future.delayed(const Duration(milliseconds: {millis}));")),
                Action::CopyToClipboard { text } => self.line(ind, &format!("await Clipboard.setData(ClipboardData(text: {}));", self.text(text))),
                Action::ShowAlertDialog { title, message } => {
                    self.line(ind, "await showDialog(");
                    self.line(ind + 1, "context: context,");
                    self.line(ind + 1, "builder: (alertDialogContext) => AlertDialog(");
                    self.line(ind + 2, &format!("title: Text({}),", self.text(title)));
                    self.line(ind + 2, &format!("content: Text({}),", self.text(message)));
                    self.line(ind + 2, "actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: Text('Ok'))],");
                    self.line(ind + 1, "),");
                    self.line(ind, ");");
                }
                // A state update setting several fields: one after the other (crate::action::each_field).
                Action::Do(call) if !crate::action::more_fields(call).is_empty() => {
                    let each: Vec<Action> = crate::action::each_field(call).into_iter().map(Action::Do).collect();
                    self.flow_actions(ind, &each);
                }
                Action::Do(call) => {
                    let title = a.title();
                    if call.disabled {
                        self.line(ind, &format!("// {title} (disabled)"));
                    } else if let Some(old) = crate::action::to_legacy(call).filter(|_| call.kind != "navigate_to") {
                        self.actions(ind, &[old]);
                    } else {
                        for l in crate::action::dart_lines(call, self) {
                            self.line(ind, &l);
                        }
                    }
                }
                Action::Conditional { condition, then, else_ifs, otherwise } => {
                    self.line(ind, &format!("if ({}) {{", crate::action::cond_dart(condition, self.project)));
                    self.actions(ind + 1, then);
                    for e in else_ifs {
                        self.line(ind, &format!("}} else if ({}) {{", crate::action::cond_dart(&e.condition, self.project)));
                        self.actions(ind + 1, &e.actions);
                    }
                    if !otherwise.is_empty() {
                        self.line(ind, "} else {");
                        self.actions(ind + 1, otherwise);
                    }
                    self.line(ind, "}");
                }
                Action::Loop { condition, body } => {
                    self.line(ind, &format!("while ({}) {{", crate::action::cond_dart(condition, self.project)));
                    self.actions(ind + 1, body);
                    self.line(ind, "}");
                }
                Action::Parallel { branches } => {
                    self.line(ind, "await Future.wait([");
                    for b in branches {
                        self.line(ind + 1, "Future(() async {");
                        self.actions(ind + 2, b);
                        self.line(ind + 1, "}),");
                    }
                    self.line(ind, "]);");
                }
                Action::TryCatch { body, catch } => {
                    self.line(ind, "try {");
                    self.actions(ind + 1, body);
                    // Without actions on error, the error is skipped: `catch (_)` says so (`empty_catches`).
                    self.line(ind, if catch.is_empty() { "} catch (_) {" } else { "} catch (e) {" });
                    self.actions(ind + 1, catch);
                    self.line(ind, "}");
                }
                Action::Terminate => self.line(ind, "return;"),
                Action::LoopBreak => self.line(ind, "break;"),
                Action::ToggleDarkMode => {
                    self.line(ind, "setDarkModeSetting(context, Theme.of(context).brightness == Brightness.dark ? ThemeMode.light : ThemeMode.dark);")
                }
            }
            // The flow ends there (Terminate, Return Value, Break): what follows would never run (`dead_code`).
            if matches!(a, Action::Terminate | Action::LoopBreak) || matches!(a, Action::Do(c) if c.kind == "return_value" && !c.disabled) { break; }
        }
    }
}

/// A flow's Dart with `// ignore: unused_local_variable` above each local it declares and never reads: an action's
/// output nobody uses yet (Action Output Variable Name set, nothing reading it) was an analyzer warning in every app
/// that had one (FlutterFlow keeps outputs in the page's model, where an unread one isn't a warning).
/// An action's output declared in a branch (a parallel branch, an If's) and read after it — as FlutterFlow's outputs
/// are the flow's, whatever branch set them — declared at the flow's start (`dynamic currencyAdd;`), the branch
/// assigning it: `final currencyAdd = …` inside `Future(() async { … })` wasn't seen by the next action.
pub(crate) fn hoist_outputs(flow: &str, ind: usize) -> String {
    static DECLARATION: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"^(\s*)final ([a-z_]\w*) = (.*)$").unwrap());
    let lines: Vec<&str> = flow.lines().collect();
    let base = ind * 2;
    let indent = |l: &str| l.len() - l.trim_start().len();
    let mut hoisted: Vec<String> = vec![];
    // An output declared twice in the flow (two actions giving the same name): one variable, set by both.
    let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for line in &lines { if let Some(c) = DECLARATION.captures(line) { *seen.entry(c[2].to_string()).or_default() += 1; } }
    for (name, n) in &seen {
        if *n > 1 && name != super::state_access::STATE_LOCAL && !name.starts_with('_') && !hoisted.contains(name) { hoisted.push(name.clone()); }
    }
    for (i, line) in lines.iter().enumerate() {
        let Some(c) = DECLARATION.captures(line) else { continue };
        let depth = c[1].len();
        if depth <= base || hoisted.iter().any(|h| h == &c[2]) { continue }
        // The block it is in ends at the first line less indented.
        let Some(end) = lines[i + 1..].iter().position(|l| !l.trim().is_empty() && indent(l) < depth).map(|e| i + 1 + e) else { continue };
        let name = regex::Regex::new(&format!(r"(?:^|[^.\w$]){}\b", regex::escape(&c[2]))).unwrap();
        if lines[end..].iter().any(|l| name.is_match(l)) { hoisted.push(c[2].to_string()); }
    }
    if hoisted.is_empty() { return flow.to_string() }
    let mut out = String::with_capacity(flow.len() + 32 * hoisted.len());
    for h in &hoisted { out.push_str(&format!("{}dynamic {h};\n", " ".repeat(base))); }
    for line in &lines {
        match DECLARATION.captures(line).filter(|c| (c[1].len() > base || seen.get(&c[2]).is_some_and(|n| *n > 1)) && hoisted.iter().any(|h| h == &c[2])) {
            Some(c) => out.push_str(&format!("{}{} = {}", &c[1], &c[2], &c[3])),
            None => out.push_str(line),
        }
        out.push('\n');
    }
    if !flow.ends_with('\n') { out.pop(); }
    out
}

pub(crate) fn unread_outputs_allowed(flow: &str) -> String {
    static DECLARATION: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"^(\s*)(?:final|var|(?:[A-Z]\w*|bool|int|double|num|dynamic)(?:<[^=;]*>)?\??)\s+([a-z_]\w*)\s*(?:=[^=>].*|;)$").unwrap()
    });
    if !flow.lines().any(|l| DECLARATION.is_match(l)) {
        return flow.to_string();
    }
    let lines: Vec<&str> = flow.lines().collect();
    let mut out = String::with_capacity(flow.len() + 64);
    for (i, line) in lines.iter().enumerate() {
        if let Some(c) = DECLARATION.captures(line) {
            // Read: named after its declaration (a local doesn't exist before; a lambda's own `rows` earlier isn't
            // it), not as a member (`response.paymentId`) nor as the target of an assignment (`x = …`).
            // A line whose lambda takes a parameter of that name (`(paymentId) => out = paymentId`) reads its own.
            let name = regex::Regex::new(&format!(r"(?:^|[^.\w$]){}\b(\s*=[^=>])?", regex::escape(&c[2]))).unwrap();
            let parameter = regex::Regex::new(&format!(r"[(,]\s*{}\s*[,)]\s*(?:=>|\{{|async)", regex::escape(&c[2]))).unwrap();
            let read = lines[i + 1..].iter().any(|l| !parameter.is_match(l) && name.captures_iter(l).any(|m| m.get(1).is_none()));
            if !read {
                out.push_str(&c[1]);
                out.push_str("// ignore: unused_local_variable\n");
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    if !flow.ends_with('\n') {
        out.pop();
    }
    out
}
