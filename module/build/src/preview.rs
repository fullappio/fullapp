use crate::app::{page_state_defaults, Editing};
use crate::editor::Editor;
use crate::model::*;
use crate::actions::ActionTitle;
use crate::render::Runtime;
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PreviewKind {
    #[default]
    Preview,
    Test,
}

pub struct Preview {
    pub rt: Runtime,
    pub stack: Vec<u64>,
    pub t0: f64,
    pub snack: Option<(String, f64)>,
    pub dialog: Option<(String, String)>,
    pub queue: VecDeque<Action>,
    pub wait_until: f64,
    pub dark: bool,
    pub scroll_to_item: Option<(u64, usize, f32)>,
    pub focus_pin: Option<u64>,
    pub key_focus: Option<u64>,
    pub last_tick: f64,
    pub log: Vec<String>,
    pub drawer: Option<bool>,
    pub confirm: Option<crate::actions::Confirm>,
    pub sheet: Option<(u64, bool, bool)>,
    pub loop_guard: u32,
    pub transition: (String, f32),
    pub from: Option<u64>,
    pub next_nav: Option<(String, f32, bool)>,
    pub reorder: Option<(u64, usize, f32)>,
    pub menu: Option<u64>,
    pub menu_search: String,
    pub tooltip: Option<(u64, f64)>,
    pub language: Option<String>,
}

pub struct PreviewState {
    pub running: Option<Preview>,
    pub kind: PreviewKind,
    pub zoom: f32,
    pub screenshot_mode: bool,
    pub fullscreen: bool,
}

impl Default for PreviewState {
    fn default() -> Self {
        PreviewState { running: None, kind: PreviewKind::Preview, zoom: 1.0, screenshot_mode: false, fullscreen: false }
    }
}

impl PreviewState {

    pub fn start(&mut self, editor: &Editor, dark: bool) {
        let first = match editor.editing {
            Editing::Page(id) => id,
            _ => editor.project.initial_page,
        };
        let mut rt = Runtime::from_project(&editor.project);
        for v in &editor.project.app_state {
            rt.app_state.insert(v.name.clone(), crate::render::initial_value(v));
        }
        let mut pv = Preview {
            rt,
            stack: vec![first],
            t0: editor.time,
            snack: None,
            dialog: None,
            queue: VecDeque::new(),
            wait_until: 0.0,
            dark: dark,
            scroll_to_item: None,
            focus_pin: None,
            menu: None,
            menu_search: String::new(),
            tooltip: None,
            key_focus: None,
            last_tick: editor.time,
            log: vec!["Preview started".into()],
            drawer: None,
            confirm: None,
            sheet: None,
            loop_guard: 0,
            transition: ("None".into(), 0.0),
            from: None,
            next_nav: None,
            reorder: None,
            language: None,
        };
        if let Some(p) = editor.project.page(first) {
            pv.queue.extend(p.on_load.iter().cloned());
            pv.rt.page_state = page_state_defaults(p);
        }
        self.running = Some(pv);
        self.kind = PreviewKind::Preview;
        self.zoom = 1.0;
        self.screenshot_mode = false;
    }

    pub fn start_test(&mut self, editor: &Editor, dark: bool) {
        self.start(editor, dark);
        self.kind = PreviewKind::Test;
    }


    pub fn run_actions(&mut self, project: &Project, ctx: &egui::Context, time: f64) {
        let Some(pv) = self.running.as_mut() else { return };
        if time - pv.last_tick >= 1.0 {
            pv.last_tick = time;
            for v in pv.rt.vals.values_mut() {
                if v.on == Some(true) {
                    if let Some(n) = v.num.as_mut() {
                        if *n > 0.0 {
                            *n -= 1.0;
                        }
                    }
                }
            }
        }
        let mut navigated = false;
        while time >= pv.wait_until && !navigated {
            if pv.dialog.is_some() || pv.confirm.is_some() || pv.sheet.is_some() {
                break;
            }
            let Some(a) = pv.queue.pop_front() else { break };
            if !matches!(a, Action::Do(_) | Action::Conditional { .. } | Action::Loop { .. } | Action::Parallel { .. } | Action::TryCatch { .. }) {
                pv.log.push(format!("Action: {}", a.title()));
            }
            match a {
                Action::NavigateTo { page } => {
                    if let Some(pg) = project.page(page) {
                        let (kind, ms, allow_back) = pv.next_nav.take().unwrap_or((crate::actions::TRANSITION_DEFAULT.into(), crate::actions::TRANSITION_DEFAULT_MS, true));
                        pv.transition = (kind, ms);
                        let is_nav = project.show_nav_bar && pg.nav_item.is_some();
                        pv.from = pv.stack.last().copied();
                        if is_nav || !allow_back {
                            pv.stack = vec![page];
                        } else {
                            pv.stack.push(page);
                        }
                        pv.t0 = time;
                        pv.queue.extend(pg.on_load.iter().cloned());
                        pv.rt.page_state = page_state_defaults(pg);
                        navigated = true;
                    }
                }
                Action::NavigateBack => {
                    pv.from = pv.stack.last().copied();
                    if pv.stack.len() > 1 {
                        pv.stack.pop();
                    } else {
                        let home = project.initial_page;
                        if let Some(pg) = project.page(home) {
                            pv.rt.page_state = page_state_defaults(pg);
                        }
                        if pv.stack.last() == Some(&home) {
                            continue;
                        }
                        pv.stack = vec![home];
                        if let Some(pg) = project.page(home) {
                            pv.queue.extend(pg.on_load.iter().cloned());
                        }
                    }
                    pv.t0 = time;
                    navigated = true;
                }
                Action::ShowSnackBar { message, millis } => {
                    let msg = pv.rt.resolve(&message);
                    pv.snack = Some((msg, time + millis as f64 / 1000.0));
                }
                Action::UpdateAppState { variable, op, value, index } => {
                    let ty = project.app_state.iter().find(|v| v.name == variable).map(|v| (v.ty, v.default.clone()));
                    if let Some((ty, default)) = ty {
                        let cur = pv.rt.app_state.get(&variable).cloned().unwrap_or_default();
                        let num = |s: &str| s.trim().parse::<f64>().unwrap_or(0.0);
                        let fmt = |x: f64| if ty == VarType::Integer { format!("{}", x.round() as i64) } else { format!("{x}") };
                        let new = match op {
                            StateOp::Set => pv.rt.resolve(&value),
                            StateOp::Toggle => (cur.trim() != "true").to_string(),
                            StateOp::Increment => fmt(num(&cur) + if value.is_empty() { 1.0 } else { num(&value) }),
                            StateOp::Decrement => fmt(num(&cur) - if value.is_empty() { 1.0 } else { num(&value) }),
                            StateOp::Clear => default,
                            op => crate::actions::list_update(&cur, ty, op, &pv.rt.resolve(&value), &pv.rt.resolve(&index)),
                        };
                        pv.rt.app_state.insert(variable, new);
                    }
                }
                Action::LaunchUrl { url } => ctx.open_url(egui::OpenUrl::new_tab(url)),
                Action::Wait { millis } => pv.wait_until = time + millis as f64 / 1000.0,
                Action::CopyToClipboard { text } => {
                    ctx.copy_text(pv.rt.resolve(&text));
                    pv.snack = Some(("Copied to clipboard".into(), time + 2.0));
                }
                Action::ShowAlertDialog { title, message } => {
                    pv.dialog = Some((title, pv.rt.resolve(&message)));
                }
                Action::ToggleDarkMode => pv.dark = !pv.dark,
                Action::Do(call) => {
                    if call.disabled {
                        continue;
                    }
                    if !crate::actions::more_fields(&call).is_empty() {
                        for each in crate::actions::each_field(&call).into_iter().rev() { pv.queue.push_front(Action::Do(each)); }
                        continue;
                    }
                    if let Some(old) = crate::actions::to_legacy(&call) {
                        if call.kind == "navigate_to" {
                            let ms = call.get("duration").trim().parse::<f32>().unwrap_or(crate::actions::TRANSITION_DEFAULT_MS);
                            pv.next_nav = Some((call.get("transition").to_string(), ms, call.get("allow_back") != "false"));
                        }
                        pv.queue.push_front(old);
                        continue;
                    }
                    crate::actions::run_call(&call, pv, project, ctx, time);
                }
                Action::Conditional { condition, then, else_ifs, otherwise } => {
                    let (label, list) = if crate::actions::eval(&condition, &pv.rt) {
                        ("TRUE".to_string(), then)
                    } else if let Some((k, e)) = else_ifs.iter().enumerate().find(|(_, e)| crate::actions::eval(&e.condition, &pv.rt)) {
                        (format!("ELSE IF {}", k + 1), e.actions.clone())
                    } else {
                        (if else_ifs.is_empty() { "FALSE" } else { "ELSE" }.to_string(), otherwise)
                    };
                    pv.log.push(format!("Conditional: {} → {label}", crate::actions::cond_text(&condition)));
                    for x in list.into_iter().rev() {
                        pv.queue.push_front(x);
                    }
                }
                Action::Loop { condition, body } => {
                    pv.loop_guard += 1;
                    if pv.loop_guard < 1000 && crate::actions::eval(&condition, &pv.rt) {
                        pv.queue.push_front(Action::Loop { condition, body: body.clone() });
                        for x in body.into_iter().rev() {
                            pv.queue.push_front(x);
                        }
                    }
                }
                Action::LoopBreak => {
                    while let Some(x) = pv.queue.pop_front() {
                        if matches!(x, Action::Loop { .. }) {
                            break;
                        }
                    }
                }
                Action::Terminate => pv.queue.clear(),
                Action::Parallel { branches } => {
                    for x in branches.into_iter().flatten().collect::<Vec<_>>().into_iter().rev() {
                        pv.queue.push_front(x);
                    }
                }
                Action::TryCatch { body, catch } => {
                    let fails = crate::actions::would_fail(&body, project);
                    pv.log.push(format!("Try/Catch → {}", if fails { "CATCH" } else { "TRY" }));
                    for x in (if fails { catch } else { body }).into_iter().rev() {
                        pv.queue.push_front(x);
                    }
                }
            }
        }
        if pv.snack.as_ref().map(|s| time > s.1).unwrap_or(false) {
            pv.snack = None;
        }
    }
}
