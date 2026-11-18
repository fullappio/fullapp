//! The Dart statements of an action flow (`Gen::actions`).

use super::*;

impl Gen<'_> {
    /// A flow's Dart; its numbered outputs (crate::actions::numbered_outputs) hold while it is written.
    pub(crate) fn actions(&mut self, ind: usize, actions: &[Action]) {
        let top = crate::actions::OUTPUT_NAMES.with(|m| m.borrow().is_none());
        if top {
            crate::actions::OUTPUT_NAMES.with(|m| *m.borrow_mut() = Some(crate::actions::numbered_outputs(actions)));
        }
        self.flow_actions(ind, actions);
        if top {
            crate::actions::OUTPUT_NAMES.with(|m| *m.borrow_mut() = None);
        }
    }

    fn flow_actions(&mut self, ind: usize, actions: &[Action]) {
        for a in actions {
            match a {
                Action::NavigateTo { page } => {
                    let name = self.project.page(*page).map(|p| p.name.clone()).unwrap_or("HomePage".into());
                    self.line(ind, &format!("context.pushNamed({}Widget.routeName);", pascal(&name)));
                }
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
                    if !stmt.starts_with("//") {
                        self.line(ind, "safeSetState(() {});");
                    }
                }
                Action::UpdateAppState { variable, op, value, .. } => {
                    self.uses_state.set(true);
                    let v = camel(variable);
                    let ty = self.project.app_state.iter().find(|x| &x.name == variable).map(|x| x.ty).unwrap_or(VarType::String);
                    let lit = if let Some(binding) = crate::custom::decode(value) { crate::custom::function_dart(&binding, self.project) } else { state_value(self.project, ty, value) };
                    let stmt = match op {
                        StateOp::Set => format!("FFAppState().{v} = {lit};"),
                        StateOp::Toggle => format!("FFAppState().{v} = !FFAppState().{v};"),
                        StateOp::Increment => format!("FFAppState().{v} = FFAppState().{v} + {lit};"),
                        StateOp::Decrement => format!("FFAppState().{v} = FFAppState().{v} - {lit};"),
                        StateOp::Clear => format!("FFAppState().{v} = {};", literal(ty, &self.project.app_state.iter().find(|x| &x.name == variable).map(|x| x.default.clone()).unwrap_or_default())),
                        // The arm above.
                        _ => unreachable!("list operations are written by list_update_dart"),
                    };
                    self.line(ind, &stmt);
                    self.line(ind, "safeSetState(() {});");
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
                Action::Do(call) => {
                    let title = a.title();
                    if call.disabled {
                        self.line(ind, &format!("// {title} (disabled)"));
                    } else if let Some(old) = crate::actions::to_legacy(call).filter(|_| call.kind != "navigate_to") {
                        self.actions(ind, &[old]);
                    } else {
                        for l in crate::actions::dart_lines(call, self.project) {
                            self.line(ind, &l);
                        }
                    }
                }
                Action::Conditional { condition, then, else_ifs, otherwise } => {
                    self.line(ind, &format!("if ({}) {{", crate::actions::cond_dart(condition, self.project)));
                    self.actions(ind + 1, then);
                    for e in else_ifs {
                        self.line(ind, &format!("}} else if ({}) {{", crate::actions::cond_dart(&e.condition, self.project)));
                        self.actions(ind + 1, &e.actions);
                    }
                    if !otherwise.is_empty() {
                        self.line(ind, "} else {");
                        self.actions(ind + 1, otherwise);
                    }
                    self.line(ind, "}");
                }
                Action::Loop { condition, body } => {
                    self.line(ind, &format!("while ({}) {{", crate::actions::cond_dart(condition, self.project)));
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
                    self.line(ind, "} catch (e) {");
                    self.actions(ind + 1, catch);
                    self.line(ind, "}");
                }
                Action::Terminate => self.line(ind, "return;"),
                Action::LoopBreak => self.line(ind, "break;"),
                Action::ToggleDarkMode => {
                    self.line(ind, "setDarkModeSetting(context, Theme.of(context).brightness == Brightness.dark ? ThemeMode.light : ThemeMode.dark);")
                }
            }
        }
    }
}
