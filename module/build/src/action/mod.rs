//! The Action Flow Editor: every action type with its settings, control flow
//! (conditions, loops, parallel, try/catch), how Preview runs them and the Flutter code they export.
//! Action names and categories follow the original's action types (FF*Action messages and their
//! labels found in the program, see MECHANICS.md).

pub use fullapp_build_core::action::*;
use crate::render::widget_icons::IconPaint;
use crate::studio::*;
use crate::core::model::*;
use crate::render::Runtime;
use crate::editor::preview::Preview;
use egui::{pos2, vec2, Color32, RichText, Sense, Stroke, Ui};
use crate::editor::Editor;
use crate::editor::data::schema::SchemaUi;

/// Run one catalogue action in the preview. Online services are simulated and say so in the activity log.
pub fn run_call(c: &ActionCall, pv: &mut Preview, project: &Project, ctx: &egui::Context, time: f64) {
    let label = def(&c.kind).map(|d| d.label).unwrap_or("Action");
    let page_id = *pv.stack.last().unwrap_or(&project.initial_page);
    let widget: Option<u64> = c.get("widget").parse().ok();
    let idx = c.get("index").trim().parse::<usize>().unwrap_or(0);
    let mut out: Option<String> = None;
    let mut note = String::new();
    match c.kind.as_str() {
        kind if crate::editor::data::custom_classes::is_class_action(kind) => {
            note = format!("{}: Dart code runs in Dart Preview or Local Run", crate::editor::data::custom_classes::summary(c, project));
            pv.snack = Some(("Open Run → Dart Preview to execute custom Dart code".into(), time + 4.0));
        }
        "custom_action" | "custom_function" => {
            note = format!("{}: Dart code runs in Dart Preview or Local Run", c.get("name"));
            pv.snack = Some(("Open Run → Dart Preview to execute custom Dart code".into(), time + 4.0));
        }
        "hide_snack_bar" => pv.snack = None,
        // The app's texts switch to that language (they stayed in the Display Language: VocoStar's language page
        // changed nothing in the preview).
        "set_app_language" => {
            let code = c.get("language").replace('-', "_");
            if crate::localization::codes(project).contains(&code) { pv.language = Some(code); } else { note = format!("{code} isn't one of the app's languages"); }
        }
        "navigate_to" => {
            // reached only when the page is missing (otherwise the older NavigateTo path runs it)
            note = "no page selected".into();
        }
        "open_drawer" => pv.drawer = Some(c.get("drawer") == "End Drawer"),
        "close_drawer" => pv.drawer = None,
        "bottom_sheet" | "custom_dialog" => {
            if let Ok(id) = c.get("component").parse::<u64>() {
                pv.sheet = Some((id, c.kind == "custom_dialog", c.get("dismissible") != "false"));
            }
        }
        "dismiss_dialog" => {
            pv.sheet = None;
            pv.dialog = None;
            pv.confirm = None;
        }
        "confirm_dialog" => {
            pv.confirm = Some(Confirm {
                title: c.get("title").into(),
                message: pv.rt.resolve(c.get("message")),
                cancel: c.get("cancel").into(),
                ok: c.get("confirm").into(),
                output: if c.output.is_empty() { "confirmDialogResponse".into() } else { c.output.clone() },
            })
        }
        "informational_dialog" => pv.dialog = Some((c.get("title").into(), pv.rt.resolve(c.get("message")))),
        "update_page_state" | "update_component_state" => {
            let vars: Vec<Variable> = project.pages.iter().flat_map(|p| p.state.clone()).collect();
            set_state(&mut pv.rt.page_state, &vars, c.get("variable"), op_of(c.get("op")), c.get("value"));
        }
        "set_dark_mode" => {
            pv.dark = match c.get("mode") {
                "Light" => false,
                "Dark" => true,
                "Toggle" => !pv.dark,
                _ => ctx.style().visuals.dark_mode,
            }
        }
        "page_view" | "carousel" => {
            let n = widget.and_then(|id| crate::studio::find_node(project, id)).map(|n| n.children.len().max(1)).unwrap_or(1);
            if let Some(id) = widget {
                let v = pv.rt.vals.entry(id).or_default();
                let cur = v.sel.unwrap_or(0);
                v.sel = Some(match c.get("action") {
                    "Previous" => (cur + n - 1) % n,
                    "Jump To" => idx.min(n - 1),
                    _ => (cur + 1) % n,
                });
            }
        }
        "tab_bar" => {
            if let Some(id) = widget {
                pv.rt.vals.entry(id).or_default().sel = Some(idx);
            }
        }
        "swipeable_stack" | "clear_swipeable_stack" => {
            if let Some(id) = widget {
                let n = crate::studio::find_node(project, id).map(|n| n.children.len().max(1)).unwrap_or(1);
                let v = pv.rt.vals.entry(id).or_default();
                v.sel = Some(match (c.kind.as_str(), c.get("action")) {
                    ("clear_swipeable_stack", _) => 0,
                    (_, "Undo") => (v.sel.unwrap_or(0) + n - 1) % n,
                    _ => (v.sel.unwrap_or(0) + 1) % n,
                });
                v.num = Some(0.0);
            }
        }
        "flippable_card" | "toggle_expandable" => {
            if let Some(id) = widget {
                let v = pv.rt.vals.entry(id).or_default();
                v.on = Some(!v.on.unwrap_or(false));
            }
        }
        "timer" => {
            if let Some(id) = widget {
                let start = crate::studio::find_node(project, id).map(|n| n.props.value()).unwrap_or(0.0);
                let v = pv.rt.vals.entry(id).or_default();
                match c.get("action") {
                    "Start" => {
                        v.num.get_or_insert(start);
                        v.on = Some(true);
                    }
                    "Pause" => v.on = Some(false),
                    "Reset" => v.num = Some(start),
                    _ => {
                        v.on = Some(false);
                        v.num = Some(start);
                    }
                }
            }
        }
        "clear_text_fields" => {
            let ids: Vec<u64> = match widget {
                Some(id) => vec![id],
                None => widgets_of(project, page_id, &[Kind::TextField, Kind::PinCode]).into_iter().map(|w| w.0).collect(),
            };
            for id in ids {
                pv.rt.vals.entry(id).or_default().text.clear();
            }
        }
        "set_form_field" => {
            if let Some(id) = widget {
                let kind = crate::studio::find_node(project, id).map(|n| (n.kind, n.props.options().clone()));
                let val = pv.rt.resolve(c.get("value"));
                let v = pv.rt.vals.entry(id).or_default();
                match kind {
                    Some((Kind::Checkbox | Kind::Switch, _)) => v.on = Some(val == "true"),
                    Some((Kind::Slider | Kind::RatingBar | Kind::CountController, _)) => v.num = val.parse().ok(),
                    Some((Kind::DropDown | Kind::RadioButton | Kind::ChoiceChips, opts)) => v.sel = opts.iter().position(|o| *o == val),
                    _ => v.text = val,
                }
            }
        }
        "reset_form_fields" => {
            for (id, _) in widgets_of(project, page_id, INPUTS) {
                pv.rt.vals.remove(&id);
            }
        }
        "validate_form" => {
            let form = widget.and_then(|id| crate::studio::find_node(project, id));
            let mut ok = true;
            if let Some(f) = form {
                // Each field by the Form's rule for it (crate::editor::property::form_validation): the message of the first rule it
                // breaks under it until typed in. A Form without rules (an older project's) requires its TextFields.
                let rules = crate::editor::property::form_validation::rules(&f.props);
                f.walk(&mut |n| {
                    let rule = rules.iter().find(|r| r.field == n.id).cloned()
                        .or_else(|| (rules.is_empty() && n.kind == Kind::TextField).then(|| crate::core::model::FieldValidation { field: n.id, required: true, ..Default::default() }));
                    let Some(rule) = rule else { return };
                    let failed = match n.kind {
                        Kind::TextField | Kind::PinCode => {
                            let text = pv.rt.vals.get(&n.id).map(|v| v.text.trim().to_string()).unwrap_or_default();
                            crate::editor::property::form_validation::check(&rule, &text)
                        }
                        _ => None,
                    };
                    match &failed {
                        Some(message) => { pv.rt.constants.insert(format!("error.{}", n.id), message.clone()); }
                        None => { pv.rt.constants.remove(&format!("error.{}", n.id)); }
                    }
                    ok &= failed.is_none();
                });
                // Then the choices, in the rules' order (a DropDown's, a date picked, a file uploaded): the first one
                // missing runs its actions (On Validation Error) and the form isn't valid, as FlutterFlow's code
                // returns there.
                if ok {
                    for r in &rules {
                        if crate::editor::property::form_validation::missing(project, f, r, &pv.rt) != Some(true) { continue; }
                        for x in r.on_error.iter().rev() { pv.queue.push_front(x.clone()); }
                        ok = false;
                        break;
                    }
                }
            }
            out = Some(ok.to_string());
        }
        // The scrollable it targets moves (pixels as given, or a fraction of its furthest offset).
        "scroll_to" => {
            let value = scroll_fraction(c) as f32;
            // The scroll view it targets (the page itself never scrolls: what isn't a scroll view has no controller
            // in the export, and nothing moves).
            if let Ok(target) = c.get("widget").parse::<u64>() {
                let state = pv.rt.vals.entry(target).or_default();
                if c.get("mode") == "Pixels" { state.scroll = value.max(0.0); state.scroll_fraction = None; }
                else { state.scroll_fraction = Some(value.clamp(0.0, 1.0)); }
            }
        }
        // The list scrolls so that the item's leading edge sits at the start (or the middle) of its view, where
        // ScrollablePositionedList puts it (canvas::preview, once the items are laid out).
        "scroll_to_index" => {
            if let Ok(list) = c.get("widget").parse::<u64>() {
                let index = c.get("index").trim().parse::<f64>().unwrap_or(0.0).max(0.0) as usize;
                pv.scroll_to_item = Some((list, index, if c.get("alignment") == "Center" { 0.5 } else { 0.0 }));
            }
        }
        "unfocus" => ctx.memory_mut(|m| {
            if let Some(id) = m.focused() {
                m.surrender_focus(id)
            }
        }),
        "data_table" => {
            if let Some(id) = widget.filter(|_| matches!(c.get("type"), "" | "Control Page")) {
                let v = pv.rt.vals.entry(id).or_default();
                let cur = v.sel.unwrap_or(0);
                v.sel = Some(match c.get("action") {
                    "Previous Page" => cur.saturating_sub(1),
                    "First Page" => 0,
                    "Last Page" => 3,
                    "Page With Row" => cur,
                    _ => (cur + 1) % 4,
                });
            }
        }
        "multiselect" => {
            if let Some(id) = widget {
                let n = crate::studio::find_node(project, id).map(|n| n.props.options().len()).unwrap_or(0);
                let v = pv.rt.vals.entry(id).or_default();
                v.multi = if c.get("action") == "Clear All" { vec![] } else { (0..n).collect() };
            }
        }
        "google_map" => {
            if let Some(id) = widget {
                pv.rt.vals.entry(id).or_default().num = c.get("zoom").parse().ok();
            }
        }
        "color_picker" => out = Some(c.get("initial").to_string()),
        "api_call" => {
            let status = 200;
            let name = if c.output.is_empty() { "apiResult".to_string() } else { c.output.clone() };
            pv.rt.app_state.insert(format!("{name}.statusCode"), status.to_string());
            pv.rt.app_state.insert(format!("{name}.succeeded"), api_succeeded(status).to_string());
            pv.rt.app_state.insert(format!("{name}.jsonBody"), "{}".into());
            out = Some(format!(r#"{{"statusCode":{status},"jsonBody":{{}}}}"#));
            note = format!("{} {} (simulated, offline)", c.get("method"), c.get("url"));
        }
        "query_rows" | "algolia_search" | "simple_search" | "sqlite_query" => out = Some("[]".into()),
        "create_document" | "insert_row" => out = Some("{\"id\":\"1\"}".into()),
        "upload_save_media" => out = Some("https://example.com/upload.jpg".into()),
        "stop_audio_recording" => out = Some("recording.m4a".into()),
        "stripe_payment" | "braintree" | "razorpay" => out = Some("pay_simulated".into()),
        "revenuecat" => out = Some("true".into()),
        "gemini" | "ai_agent" => out = Some("This is a simulated AI answer.".into()),
        "image_gen" | "video_gen" => out = Some("https://example.com/generated".into()),
        "speech_to_text" => out = Some("hello".into()),
        "share" => pv.snack = Some(("Share sheet opened".into(), time + 2.0)),
        "clear_query_cache" => note = format!("cache of \"{}\" cleared", c.get("query")),
        // createCallNumberCode 0x1140844 / createSendEmailCode 0x115a850 / createSendSMSCode
        // 0x115ac88: outside a mobile build these actions only show this snack bar.
        "call_number" | "send_email" | "send_sms" => pv.snack = Some((format!("{label} doesn't work in Run Mode."), time + 4.0)),
        "date_time_picker" => out = Some("2026-01-01T09:00:00".into()),
        "scan_barcode" => out = Some(String::new()),
        "biometric_verification" => out = Some("true".into()),
        "upload_signature" => out = Some("https://example.com/signature.png".into()),
        // The online services aren't reached from the editor: the exported app calls them (crate::action::online).
        "cloud_function_call" => {
            let name = if c.output.is_empty() { "cloudFunction".to_string() } else { c.output.clone() };
            pv.rt.app_state.insert(format!("{name}.succeeded"), "true".into());
            out = Some(r#"{"succeeded":true}"#.into());
            note = format!("cloud function \"{}\" (simulated, offline)", c.get("name"));
        }
        "supabase_edge_function_call" => { out = Some("{}".into()); note = format!("edge function \"{}\" (simulated, offline)", c.get("name")); }
        "supabase_rpc_call" => { out = Some("[]".into()); note = format!("Postgres function \"{}\" (simulated, offline)", c.get("function")); }
        "delete_data" => note = format!("{} file deleted (simulated, offline)", c.get("destination")),
        "cancel_streaming_response" => note = format!("subscription \"{}\" cancelled", c.get("key")),
        "group_chat" => { out = Some(String::new()); note = format!("{} (simulated, offline)", if c.get("type").is_empty() { "Create Group Chat" } else { c.get("type") }); }
        "generate_current_page_link" => {
            let route = pv.stack.last().and_then(|id| project.page(*id)).map(|p| format!("/{}", crate::export::codegen::camel(&p.name))).unwrap_or_else(|| "/".into());
            out = Some(format!("{}{route}", crate::action::online::link_base(project).unwrap_or_default()));
        }
        "start_periodic_action" | "stop_periodic_action" | "play_sound" | "stop_sound" | "clear_signatures" => note = "simulated".into(),
        "login" | "logout" | "create_account" | "verify_sms_code" => {
            let then = c.get("then").parse::<u64>().unwrap_or(0);
            pv.rt.app_state.insert("authenticated".into(), (c.kind != "logout").to_string());
            if project.page(then).is_some() {
                pv.queue.push_front(Action::NavigateTo { page: then });
            }
            note = "simulated sign-in, offline".into();
        }
        "phone_sign_in" => {
            let then = c.get("verify_page").parse::<u64>().unwrap_or(0);
            if project.page(then).is_some() {
                pv.queue.push_front(Action::NavigateTo { page: then });
            }
        }
        "trigger_push_notification" => pv.snack = Some((format!("🔔 {}", c.get("title")), time + 3.0)),
        // "OneSignal Actions doesn't work in Preview Mode."
        "onesignal" => pv.snack = Some(("OneSignal Actions doesn't work in Preview Mode.".into(), time + 3.0)),
        // The canvas draws shaders as stand-ins, so the preview only records the running flag.
        "shader_animation" => {
            if let Ok(id) = c.get("widget").parse::<u64>() {
                if c.get("action") == "Start Shader Animation" { pv.rt.animation_starts.insert(id, time); } else { pv.rt.animation_starts.remove(&id); }
            }
        }
        "widget_animation" => {
            if let Ok(id) = c.get("widget").parse::<u64>() {
                if c.get("action") == "Reset" { pv.rt.animation_starts.remove(&id); }
                else { pv.rt.animation_starts.insert(id, time); }
            }
        }
        "expand_image" => pv.dialog = Some(("Image".into(), c.get("image").into())),
        _ => note = "simulated".into(),
    }
    // A date picked or a file uploaded for a Form's rule: kept under its widget (crate::editor::property::form_validation::KEEP).
    if let (Some(v), Ok(id)) = (&out, c.get(crate::editor::property::form_validation::KEEP).trim().parse::<u64>()) {
        if matches!(c.kind.as_str(), "date_time_picker" | "upload_save_media") { pv.rt.vals.entry(id).or_default().text = v.clone(); }
    }
    if let Some(v) = out {
        let name = if c.output.is_empty() { def(&c.kind).and_then(|d| d.output).unwrap_or("").to_string() } else { c.output.clone() };
        if !name.is_empty() {
            pv.rt.app_state.insert(name, v);
        }
    }
    pv.log.push(if note.is_empty() { format!("Action: {label}") } else { format!("Action: {label} — {note}") });
}

pub struct FlowEditor {
    pub target: FlowTarget,
    pub trigger: Trigger,
    pub sel: Option<Sel>,
    /// Where the action picked next goes, and whether it replaces the selected one.
    pub picking: Option<(Sel, bool)>,
    pub query: String,
    /// Canvas view: offset of the flow's top centre from the canvas corner, and zoom.
    pub pan: egui::Vec2,
    pub zoom: f32,
    /// Re-centre the view on the next frame (on open and when the trigger changes).
    pub fit: bool,
}

impl FlowEditor {
    pub fn new(target: FlowTarget, trigger: Trigger) -> Self {
        FlowEditor { target, trigger, sel: None, picking: None, query: String::new(), pan: egui::Vec2::ZERO, zoom: 1.0, fit: true }
    }
}

fn load(editor: &Editor, ed: &FlowEditor) -> Option<Vec<Action>> {
    match ed.target {
        FlowTarget::Widget(id) => {
            let n = editor.find_widget(id)?;
            Some(n.flows.iter().find(|f| f.trigger == ed.trigger).map(|f| f.actions.clone()).unwrap_or_default())
        }
        FlowTarget::PageLoad(pid) if ed.trigger == PAGE_DISPOSE => Some(editor.project.page(pid)?.on_dispose.clone()),
        FlowTarget::PageLoad(pid) if ed.trigger == PAGE_LOAD => Some(editor.project.page(pid)?.on_load.clone()),
        // On Shortcut Press: on the body's root (crate::action::shortcuts).
        FlowTarget::PageLoad(pid) if matches!(ed.trigger, Trigger::OnShortcut(_)) => Some(editor.project.page(pid)?.root.flows.iter().find(|f| f.trigger == ed.trigger).map(|f| f.actions.clone()).unwrap_or_default()),
        // On Phone Shake (right.rs) keeps no actions yet: none of On Page Load's.
        FlowTarget::PageLoad(_) => Some(vec![]),
        FlowTarget::Block(id) => Some(editor.project.action_blocks.iter().find(|b| b.id == id)?.actions.clone()),
    }
}

fn store(editor: &mut Editor, ed: &FlowEditor, list: Vec<Action>) {
    match ed.target {
        FlowTarget::Widget(id) => {
            let trig = ed.trigger;
            if let Some(n) = editor.find_widget_mut(id).as_deref_mut() {
                match n.flows.iter().position(|f| f.trigger == trig) {
                    Some(i) if list.is_empty() => {
                        n.flows.remove(i);
                    }
                    Some(i) => n.flows[i].actions = list,
                    None if !list.is_empty() => n.flows.push(ActionFlow { trigger: trig, actions: list }),
                    None => {}
                }
            }
        }
        FlowTarget::PageLoad(pid) => {
            if let Some(p) = editor.project.scope().pages.iter_mut().find(|p| p.id == pid) {
                if ed.trigger == PAGE_DISPOSE { p.on_dispose = list; } else if ed.trigger == PAGE_LOAD { p.on_load = list; }
                else if let Trigger::OnShortcut(_) = ed.trigger {
                    let flows = &mut p.root.flows;
                    match flows.iter().position(|f| f.trigger == ed.trigger) {
                        Some(i) if list.is_empty() => { flows.remove(i); }
                        Some(i) => flows[i].actions = list,
                        None if !list.is_empty() => flows.push(ActionFlow { trigger: ed.trigger, actions: list }),
                        None => {}
                    }
                }
            }
        }
        FlowTarget::Block(id) => {
            if let Some(b) = editor.project.scope().action_blocks.iter_mut().find(|b| b.id == id) {
                b.actions = list;
            }
        }
    }
}

fn branch_labels(a: &Action) -> Vec<(String, Color32)> {
    let green = Color32::from_rgb(0x3C, 0xC2, 0x7A);
    match a {
        Action::Conditional { else_ifs, .. } if else_ifs.is_empty() => vec![("TRUE".into(), green), ("FALSE".into(), RED)],
        Action::Conditional { else_ifs, .. } => {
            let mut v = vec![("TRUE".to_string(), green)];
            v.extend((0..else_ifs.len()).map(|k| (format!("ELSE IF {}", k + 1), Color32::from_rgb(0xF2, 0xA6, 0x3B))));
            v.push(("ELSE".into(), RED));
            v
        }
        Action::Loop { .. } => vec![("LOOP BODY".into(), ACCENT_HI)],
        Action::Parallel { branches } => (0..branches.len()).map(|i| (format!("BRANCH {}", i + 1), ACCENT_HI)).collect(),
        Action::TryCatch { .. } => vec![("TRY".into(), green), ("CATCH".into(), YELLOW)],
        _ => vec![],
    }
}

fn measure_list(list: &[Action]) -> egui::Vec2 {
    let mut w: f32 = NODE_W;
    let mut h = GAP;
    for a in list {
        let m = measure_item(a);
        w = w.max(m.x);
        h += m.y + GAP;
    }
    vec2(w, h)
}

fn measure_item(a: &Action) -> egui::Vec2 {
    let branches = a.branches();
    if branches.is_empty() && !matches!(a, Action::Parallel { .. }) {
        return vec2(NODE_W, NODE_H);
    }
    let sizes: Vec<egui::Vec2> = branches.iter().map(|b| measure_list(b)).collect();
    let total: f32 = sizes.iter().map(|s| s.x).sum::<f32>() + BR_GAP * (sizes.len().saturating_sub(1)) as f32;
    let tallest = sizes.iter().map(|s| s.y).fold(0.0, f32::max);
    let side = if matches!(a, Action::Loop { .. }) { 2.0 * LOOP_SIDE } else { 0.0 };
    vec2(NODE_W.max(total + side), NODE_H + SPLIT + LABEL_H + tallest + MERGE_H)
}

struct Canvas<'a> {
    ui: &'a mut Ui,
    painter: egui::Painter,
    rect: egui::Rect,
    origin: egui::Pos2,
    zoom: f32,
    ops: Vec<Op>,
    project: &'a Project,
    sel: Option<Sel>,
    picking: Option<Sel>,
    /// The numbers the cards get in the order they are drawn (« Action 3 », « Conditional Action 2 »).
    actions_n: usize,
    conditions_n: usize,
    /// The number a condition got before its branches were drawn (it is drawn after them).
    numbered: Vec<usize>,
}

impl<'a> Canvas<'a> {
    fn to_screen(&self, p: egui::Pos2) -> egui::Pos2 {
        self.origin + p.to_vec2() * self.zoom
    }

    fn line(&self, a: egui::Pos2, b: egui::Pos2, col: Color32) {
        self.painter.line_segment([self.to_screen(a), self.to_screen(b)], Stroke::new((1.6 * self.zoom).max(1.0), col));
    }

    fn arrow_down(&self, at: egui::Pos2, col: Color32) {
        let p = self.to_screen(at);
        let z = self.zoom;
        self.painter.add(egui::Shape::convex_polygon(vec![p + vec2(-5.0 * z, -7.0 * z), p + vec2(5.0 * z, -7.0 * z), p], col, Stroke::NONE));
    }

    fn text_fit(&self, text: &str, size: f32, bold: bool, width: f32, col: Color32) -> std::sync::Arc<egui::Galley> {
        let fam = if bold { crate::render::bold_family() } else { egui::FontFamily::Proportional };
        let mut job = egui::text::LayoutJob::simple_singleline(text.to_string(), egui::FontId::new(size * self.zoom, fam), col);
        job.wrap = egui::text::TextWrapping { max_width: width * self.zoom, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
        self.painter.layout_job(job)
    }

    /// The + between actions: inserts at `at`.
    fn plus(&mut self, centre: egui::Pos2, at: Sel) {
        let c = self.to_screen(centre);
        let r = 11.0 * self.zoom;
        let hit = egui::Rect::from_center_size(c, egui::Vec2::splat(2.0 * r + 6.0));
        let active = self.picking.as_ref() == Some(&at);
        let mut hovered = false;
        if hit.intersects(self.rect) {
            let resp = self.ui.interact(hit.intersect(self.rect), self.ui.id().with(("plus", at.path.clone(), at.idx)), Sense::click());
            hovered = resp.hovered();
            if resp.on_hover_text("Add an action here").clicked() {
                self.ops.push(Op::Insert(at));
            }
        }
        let fill = if active { ACCENT } else if hovered { ACCENT_HI } else { PANEL2 };
        self.painter.circle(c, r, fill, Stroke::new(1.0, if active || hovered { ACCENT_HI } else { BORDER }));
        self.painter.text(c, egui::Align2::CENTER_CENTER, "+", egui::FontId::new(15.0 * self.zoom, crate::render::bold_family()), Color32::WHITE);
    }

    fn card(&mut self, min: egui::Pos2, a: &Action, here: Sel, number: usize) {
        let z = self.zoom;
        let r = egui::Rect::from_min_size(self.to_screen(min), vec2(NODE_W, NODE_H) * z);
        let selected = self.sel.as_ref() == Some(&here);
        let disabled = matches!(a, Action::Do(c) if c.disabled);
        let mut hovered = false;
        if r.intersects(self.rect) {
            let resp = self.ui.interact(r.intersect(self.rect), self.ui.id().with(("node", here.path.clone(), here.idx)), Sense::click());
            hovered = resp.hovered();
            if resp.clicked() {
                self.ops.push(Op::Select(here.clone()));
            }
            let mut ops = vec![];
            resp.context_menu(|ui| {
                if ui.button("⧉  Duplicate").clicked() {
                    ops.push(Op::Duplicate(here.clone()));
                    ui.close();
                }
                if ui.button("⏶  Move up").clicked() {
                    ops.push(Op::Move(here.clone(), -1));
                    ui.close();
                }
                if ui.button("⏷  Move down").clicked() {
                    ops.push(Op::Move(here.clone(), 1));
                    ui.close();
                }
                if matches!(a, Action::Do(_)) && ui.button(if disabled { "✔  Enable" } else { "⊘  Disable" }).clicked() {
                    ops.push(Op::ToggleDisable(here.clone()));
                    ui.close();
                }
                ui.separator();
                if ui.button(RichText::new("🗑  Delete").color(RED)).clicked() {
                    ops.push(Op::Delete(here.clone()));
                    ui.close();
                }
            });
            self.ops.extend(ops);
        }
        if !r.intersects(self.rect) {
            return;
        }
        // FlutterFlow 7.2.44's card (06b): « Action 2 » or « Conditional Action 1 » small and grey, then the action's name
        // (or the condition, « creditcheck == true ») in bold, then its target in orange; ↑ ↓ ⋮ at the top right.
        let cr = egui::CornerRadius::same((8.0 * z).min(255.0) as u8);
        let fill = if hovered { Color32::from_rgb(0x26, 0x28, 0x2E) } else { Color32::from_rgb(0x1C, 0x1D, 0x22) };
        self.painter.rect(r, cr, fill, Stroke::new(if selected { 1.5 } else { 1.0 }, if selected { Color32::from_rgb(0x8B, 0x84, 0xF7) } else { BORDER }), egui::StrokeKind::Inside);
        let (label, title, detail) = match a {
            Action::Conditional { condition, .. } => (format!("Conditional Action {}", self.numbered.pop().unwrap_or(0)), cond_short(condition), String::new()),
            Action::Loop { condition, .. } => (format!("Loop Action {}", self.numbered.pop().unwrap_or(0)), cond_short(condition), String::new()),
            _ => {
                self.actions_n += 1;
                let t = if disabled { format!("{} (disabled)", a.title()) } else { a.title().to_string() };
                // Its target, not its output (FlutterFlow's card: « userCreditsCheck »).
                let detail = if matches!(a, Action::Parallel { .. } | Action::TryCatch { .. }) { String::new() } else { summary(a, self.project) };
                let detail = detail.split("  → ").next().unwrap_or_default().to_string();
                (format!("Action {}", self.actions_n), t, detail)
            }
        };
        let _ = number;
        let tx = r.left() + 12.0 * z;
        let g = self.text_fit(&label, 11.5, false, NODE_W - 90.0, MUTED);
        self.painter.galley(pos2(tx, r.top() + 12.0 * z), g, MUTED);
        let g = self.text_fit(&title, 13.0, true, NODE_W - 24.0, if disabled { MUTED } else { TEXT });
        self.painter.galley(pos2(tx, r.top() + 30.0 * z), g, TEXT);
        if !detail.is_empty() {
            let g = self.text_fit(&detail, 12.5, false, NODE_W - 24.0, Color32::from_rgb(0xF2, 0x8C, 0x38));
            self.painter.galley(pos2(tx, r.top() + 49.0 * z), g, TEXT);
        }
        let icons = egui::FontId::new(12.0 * z, egui::FontFamily::Name("lucide-light".into()));
        for (k, glyph) in ['\u{e0b7}', '\u{e042}', '\u{e04a}'].iter().enumerate() {
            self.painter.text(r.right_top() + vec2(-(12.0 + 22.0 * k as f32) * z, 16.0 * z), egui::Align2::CENTER_CENTER, glyph.to_string(), icons.clone(), MUTED);
        }
    }

    /// A list of actions with its top centre at `top`; returns its height.
    fn list(&mut self, top: egui::Pos2, list: &[Action], path: &[(usize, usize)]) -> f32 {
        let x = top.x;
        let mut y = top.y;
        self.line(pos2(x, y), pos2(x, y + GAP), BORDER);
        self.plus(pos2(x, y + GAP / 2.0), Sel { path: path.to_vec(), idx: 0 });
        y += GAP;
        for (i, a) in list.iter().enumerate() {
            self.arrow_down(pos2(x, y), BORDER);
            let h = self.item(pos2(x, y), a, path, i);
            y += h;
            self.line(pos2(x, y), pos2(x, y + GAP), BORDER);
            self.plus(pos2(x, y + GAP / 2.0), Sel { path: path.to_vec(), idx: i + 1 });
            y += GAP;
        }
        y - top.y
    }

    fn item(&mut self, top: egui::Pos2, a: &Action, path: &[(usize, usize)], i: usize) -> f32 {
        let here = Sel { path: path.to_vec(), idx: i };
        let size = measure_item(a);
        let card_min = pos2(top.x - NODE_W / 2.0, top.y);
        let branches = a.branches();
        let labels = branch_labels(a);
        if labels.is_empty() {
            self.card(card_min, a, here, i + 1);
            return size.y;
        }
        // A condition is numbered before the actions of its branches (FlutterFlow counts in reading order).
        if matches!(a, Action::Conditional { .. } | Action::Loop { .. }) { self.conditions_n += 1; self.numbered.push(self.conditions_n); }
        let is_loop = matches!(a, Action::Loop { .. });
        let sizes: Vec<egui::Vec2> = branches.iter().map(|b| measure_list(b)).collect();
        let total: f32 = sizes.iter().map(|s| s.x).sum::<f32>() + BR_GAP * (sizes.len().saturating_sub(1)) as f32;
        let split_y = top.y + NODE_H + SPLIT;
        let mut x0 = top.x - total / 2.0;
        let centres: Vec<f32> = sizes
            .iter()
            .map(|s| {
                let c = x0 + s.x / 2.0;
                x0 += s.x + BR_GAP;
                c
            })
            .collect();
        let line_col = Color32::from_rgb(0x4A, 0x4D, 0x55);
        // drop from the card to the split bar, across, and down into each branch
        self.line(pos2(top.x, top.y + NODE_H), pos2(top.x, split_y), line_col);
        if let (Some(f), Some(l)) = (centres.first(), centres.last()) {
            self.line(pos2(*f, split_y), pos2(*l, split_y), line_col);
        }
        let start_y = split_y + LABEL_H;
        let mut bottoms = vec![];
        for (b, cx) in centres.iter().enumerate() {
            self.line(pos2(*cx, split_y), pos2(*cx, start_y), line_col);
            // branch label pill
            let (label, col) = labels.get(b).cloned().unwrap_or(("".into(), MUTED));
            let c = self.to_screen(pos2(*cx, split_y + LABEL_H / 2.0));
            if self.rect.contains(c) || self.rect.expand(80.0).contains(c) {
                let g = self.painter.layout_no_wrap(label, egui::FontId::new(11.0 * self.zoom, crate::render::bold_family()), col);
                let pill = egui::Rect::from_center_size(c, g.size() + vec2(16.0, 6.0) * self.zoom);
                self.painter.rect(pill, egui::CornerRadius::same((pill.height() / 2.0) as u8), BG, Stroke::new(1.0, col), egui::StrokeKind::Inside);
                self.painter.galley(pill.center() - g.size() / 2.0, g, col);
            }
            let mut sub = path.to_vec();
            sub.push((i, b));
            let empty = vec![];
            let inner = branches.get(b).copied().unwrap_or(&empty);
            let h = self.list(pos2(*cx, start_y), inner, &sub);
            bottoms.push((*cx, start_y + h));
        }
        let end_y = top.y + size.y;
        let merge_y = end_y - MERGE_H / 2.0;
        if is_loop {
            // back to the loop card on the right, and out of the loop on the left
            if let Some((cx, by)) = bottoms.first() {
                let right = top.x + total / 2.0 + LOOP_SIDE;
                let blue = Color32::from_rgb(0x6A, 0x9C, 0xF6);
                self.line(pos2(*cx, *by), pos2(*cx, merge_y), blue);
                self.line(pos2(*cx, merge_y), pos2(right.max(top.x + NODE_W / 2.0 + LOOP_SIDE), merge_y), blue);
                let rx = right.max(top.x + NODE_W / 2.0 + LOOP_SIDE);
                self.line(pos2(rx, merge_y), pos2(rx, top.y + NODE_H / 2.0), blue);
                self.line(pos2(rx, top.y + NODE_H / 2.0), pos2(top.x + NODE_W / 2.0, top.y + NODE_H / 2.0), blue);
                let p = self.to_screen(pos2(top.x + NODE_W / 2.0, top.y + NODE_H / 2.0));
                let z = self.zoom;
                self.painter.add(egui::Shape::convex_polygon(vec![p + vec2(7.0 * z, -5.0 * z), p + vec2(7.0 * z, 5.0 * z), p], blue, Stroke::NONE));
                let lx = (top.x - total / 2.0 - LOOP_SIDE).min(top.x - NODE_W / 2.0 - LOOP_SIDE);
                self.line(pos2(top.x - NODE_W / 2.0, top.y + NODE_H / 2.0), pos2(lx, top.y + NODE_H / 2.0), line_col);
                self.line(pos2(lx, top.y + NODE_H / 2.0), pos2(lx, end_y - 4.0), line_col);
                self.line(pos2(lx, end_y - 4.0), pos2(top.x, end_y - 4.0), line_col);
                self.line(pos2(top.x, end_y - 4.0), pos2(top.x, end_y), line_col);
            }
        } else {
            for (cx, by) in &bottoms {
                self.line(pos2(*cx, *by), pos2(*cx, merge_y), line_col);
            }
            if let (Some(f), Some(l)) = (bottoms.first(), bottoms.last()) {
                self.line(pos2(f.0, merge_y), pos2(l.0, merge_y), line_col);
            }
            self.line(pos2(top.x, merge_y), pos2(top.x, end_y), line_col);
        }
        self.card(card_min, a, here, i + 1);
        size.y
    }
}

/// The pannable, zoomable flow area.
fn flow_canvas(ui: &mut Ui, size: egui::Vec2, list: &[Action], ed: &mut FlowEditor, project: &Project, trigger_label: &str) -> Vec<Op> {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let bg = ui.interact(rect, ui.id().with("flow_bg"), Sense::click_and_drag());
    let graph = measure_list(list);
    let graph_w = graph.x + 2.0 * LOOP_SIDE + 40.0;
    let graph_h = NODE_H + graph.y + 40.0;
    if ed.fit {
        // At 100 %, the first action at the top (FlutterFlow 7.2.44 opens the flow so: 06b); wide flows scroll.
        ed.zoom = 1.0;
        ed.pan = vec2(rect.width() / 2.0, 24.0 - NODE_H);
        ed.fit = false;
    }
    // pan by dragging the background or scrolling, zoom with ⌘/Ctrl + scroll (or pinch) around the pointer
    if bg.dragged() {
        ed.pan += bg.drag_delta();
    }
    if ui.rect_contains_pointer(rect) {
        let (scroll, zoom_delta, pointer) = ui.input(|i| (i.smooth_scroll_delta, i.zoom_delta(), i.pointer.hover_pos()));
        if zoom_delta != 1.0 {
            if let Some(p) = pointer {
                let new_zoom = (ed.zoom * zoom_delta).clamp(ZOOM_MIN, ZOOM_MAX);
                let world = (p - rect.min - ed.pan) / ed.zoom;
                ed.pan = p - rect.min - world * new_zoom;
                ed.zoom = new_zoom;
            }
        } else if scroll != egui::Vec2::ZERO {
            ed.pan += scroll;
        }
    }
    // keep at least part of the flow on screen
    let half = graph_w * ed.zoom / 2.0;
    ed.pan.x = ed.pan.x.clamp(-half + 60.0, rect.width() + half - 60.0);
    ed.pan.y = ed.pan.y.clamp(-graph_h * ed.zoom + 80.0, rect.height() - 60.0);

    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, egui::CornerRadius::same(10), Color32::from_rgb(0x12, 0x13, 0x16));
    // dot grid moving with the view
    let step = 24.0 * ed.zoom;
    if step > 6.0 {
        let off = vec2(ed.pan.x.rem_euclid(step), ed.pan.y.rem_euclid(step));
        let mut y = rect.top() + off.y;
        while y < rect.bottom() {
            let mut x = rect.left() + off.x;
            while x < rect.right() {
                painter.circle_filled(pos2(x, y), 1.0, Color32::from_rgb(0x2A, 0x2C, 0x32));
                x += step;
            }
            y += step;
        }
    }
    let origin = rect.min + ed.pan;
    let picking = ed.picking.as_ref().filter(|p| !p.1).map(|p| p.0.clone());
    let mut cv = Canvas { ui, painter: painter.clone(), rect, origin, zoom: ed.zoom, ops: vec![], project, sel: ed.sel.clone(), picking, actions_n: 0, conditions_n: 0, numbered: vec![] };
    // The trigger's card, only while the flow is empty: FlutterFlow 7.2.44 starts with the first action (06b).
    let z = cv.zoom;
    let tr = egui::Rect::from_min_size(cv.to_screen(pos2(-NODE_W / 2.0, 0.0)), vec2(NODE_W, NODE_H) * z);
    if list.is_empty() && tr.intersects(rect) {
        let cr = egui::CornerRadius::same((10.0 * z) as u8);
        painter.rect(tr, cr, Color32::from_rgb(0x26, 0x22, 0x4A), Stroke::new(1.0, Color32::from_rgb(0x3A, 0x33, 0x7A)), egui::StrokeKind::Inside);
        let g = cv.text_fit(&format!("⚡ {trigger_label}"), 14.0, true, NODE_W - 30.0, TEXT);
        painter.galley(tr.min + vec2(14.0, 12.0) * z, g, TEXT);
        let g = cv.text_fit(&format!("{} action(s)", list.len()), 12.0, false, NODE_W - 30.0, MUTED);
        painter.galley(tr.min + vec2(14.0, 34.0) * z, g, MUTED);
    }
    cv.list(pos2(0.0, NODE_H), list, &[]);
    let mut ops = std::mem::take(&mut cv.ops);
    if bg.clicked() {
        ops.push(Op::Deselect);
    }
    // toolbar
    let tb = egui::Rect::from_min_size(pos2(rect.right() - 196.0, rect.top() + 10.0), vec2(186.0, 32.0));
    painter.rect(tb, egui::CornerRadius::same(8), PANEL, Stroke::new(1.0, BORDER), egui::StrokeKind::Inside);
    let mut x = tb.left() + 4.0;
    for (label, tip, w) in [("−", "Zoom Out", 28.0), ("100%", "Actual size", 52.0), ("+", "Zoom In", 28.0), ("⛶ Fit", "Fit the whole flow", 66.0)] {
        let r = egui::Rect::from_min_size(pos2(x, tb.top() + 3.0), vec2(w, 26.0));
        x += w + 2.0;
        let shown = if label == "100%" { format!("{:.0}%", ed.zoom * 100.0) } else { label.to_string() };
        let resp = ui.put(r, egui::Button::new(RichText::new(shown).size(12.5)).frame(false)).on_hover_text(tip);
        if resp.clicked() {
            let c = rect.center() - rect.min;
            let world = (c - ed.pan) / ed.zoom;
            let new_zoom = match label {
                "−" => (ed.zoom / 1.2).max(ZOOM_MIN),
                "+" => (ed.zoom * 1.2).min(ZOOM_MAX),
                "100%" => 1.0,
                _ => {
                    ed.fit = true;
                    ed.zoom
                }
            };
            if !ed.fit {
                ed.pan = c - world * new_zoom;
                ed.zoom = new_zoom;
            }
        }
    }
    let hint = painter.layout_no_wrap("Drag or scroll to move  ·  ⌘ + scroll to zoom  ·  right-click an action for more".into(), egui::FontId::proportional(11.5), MUTED);
    let hr = egui::Rect::from_min_size(rect.left_bottom() + vec2(10.0, -hint.size().y - 18.0), hint.size() + vec2(16.0, 8.0));
    painter.rect(hr, egui::CornerRadius::same(6), PANEL, Stroke::new(1.0, BORDER), egui::StrokeKind::Inside);
    painter.galley(hr.min + vec2(8.0, 4.0), hint, MUTED);
    if list.is_empty() {
        painter.text(cv_hint_pos(rect), egui::Align2::CENTER_TOP, "Tap + to add the first action", egui::FontId::proportional(13.0), MUTED);
    }
    ops
}

fn cv_hint_pos(rect: egui::Rect) -> egui::Pos2 {
    pos2(rect.center().x, rect.bottom() - 60.0)
}

/// A value set from a variable source (`bindings::bound_value`, an import's): what it reads, and × to type a value
/// instead. True when it was one.
fn bound_value_ui(ui: &mut Ui, val: &mut String) -> bool {
    if crate::core::bindings::bound(val).is_none() { return false; }
    ui.horizontal(|ui| {
        let shown = crate::core::bindings::shown_value(val);
        ui.label(RichText::new(&shown).color(ACCENT).size(12.5).monospace()).on_hover_text("Set from a variable");
        if ui.small_button("×").on_hover_text("Clear the variable and type a value").clicked() { val.clear(); }
    });
    true
}

/// The values an action gives to named things (a page's parameters, a component's, an event's): a row each, typed or
/// set from a variable (`prefix` + name in the call's settings).
fn named_values_ui(ui: &mut Ui, c: &mut ActionCall, prefix: &str, names: &[(String, String)]) {
    for (name, ty) in names {
        ui.label(RichText::new(format!("{name} ({ty})")).color(MUTED).size(12.5));
        let value = c.params.entry(format!("{prefix}{name}")).or_default();
        if bound_value_ui(ui, value) { continue; }
        // A Boolean: True / False (never the text « true »).
        if ty == VarType::Boolean.label() { boolean_value_ui(ui, value); } else { ui.add(egui::TextEdit::singleline(value).desired_width(240.0)); }
    }
}

/// A Boolean value: True / False, as the original's Boolean values (a switch and its word).
fn boolean_value_ui(ui: &mut Ui, val: &mut String) {
    ui.horizontal(|ui| {
        let mut on = val.trim() == "true";
        if crate::editor::property::toggle(ui, &mut on).changed() { *val = on.to_string(); }
        ui.label(RichText::new(if on { "True" } else { "False" }).color(TEXT).size(12.5));
    });
}

/// The fields a state update sets after its first (`more_fields`): each « Field n » with its update type and value
/// (True / False for a Boolean), × to remove it, and « Add Field ».
fn more_fields_ui(ui: &mut Ui, c: &mut ActionCall, project: &Project) {
    let mut fields = more_fields(c);
    let mut changed = false;
    let mut remove = None;
    for (i, f) in fields.iter_mut().enumerate() {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("Field {}", i + 2)).strong().size(12.5));
            if ui.small_button("×").on_hover_text("Remove this field").clicked() { remove = Some(i); }
        });
        let variable = f.entry("variable".into()).or_default();
        changed |= ui.add(egui::TextEdit::singleline(variable).desired_width(240.0)).changed();
        let name = variable.clone();
        let op = f.entry("op".into()).or_insert_with(|| "Set Value".into());
        egui::ComboBox::from_id_salt(("more_op", i)).selected_text(op.as_str()).width(220.0).show_ui(ui, |ui| {
            for label in APP_OPS { changed |= ui.selectable_value(op, label.to_string(), *label).changed(); }
        });
        if op_of(op).needs_value() {
            let ty = state_field_type(project, c, &name);
            let value = f.entry("value".into()).or_default();
            if bound_value_ui(ui, value) {}
            else if ty == Some(VarType::Boolean) { let before = value.clone(); boolean_value_ui(ui, value); changed |= *value != before; }
            else { changed |= ui.add(egui::TextEdit::singleline(value).desired_width(240.0)).changed(); }
        }
    }
    if let Some(i) = remove { fields.remove(i); changed = true; }
    if ui.button("+ Add Field").clicked() {
        fields.push(std::collections::BTreeMap::from([("op".to_string(), "Set Value".to_string())]));
        changed = true;
    }
    if changed {
        if fields.is_empty() { c.params.remove("more"); } else { c.params.insert("more".into(), serde_json::to_string(&fields).unwrap_or_default()); }
    }
}

fn param_ui(ui: &mut Ui, pd: &ParamDef, val: &mut String, info: &Info, salt: (usize, &str)) -> Option<usize> {
    let mut open = None;
    ui.label(RichText::new(pd.label).color(MUTED).size(12.5));
    let id = ui.id().with(salt);
    // A value set from a variable source (an import's): shown as what it reads.
    if matches!(pd.kind, P::Text | P::Multiline | P::Number) && bound_value_ui(ui, val) { return None; }
    match pd.kind {
        P::Text | P::Multiline => {
            ui.horizontal(|ui| {
                let w = (ui.available_width() - 48.0).max(120.0);
                if crate::editor::code::custom::decode(val).is_some() { ui.label("Function value"); }
                else if pd.kind == P::Multiline {
                    ui.add(egui::TextEdit::multiline(val).desired_rows(3).desired_width(w).code_editor());
                } else {
                    ui.add(egui::TextEdit::singleline(val).desired_width(w));
                }
                ui.menu_button("{x}", |ui| {
                    ui.label(RichText::new("Insert a value").color(MUTED));
                    for v in info.app_vars.iter().chain(info.constants.iter()).chain(info.page_vars.iter()).chain(info.outputs.iter()) {
                        if ui.button(v).clicked() {
                            val.push_str(&format!("{{{{{v}}}}}"));
                            ui.close();
                        }
                    }
                    let mut group = "";
                    for (g, label, name) in &info.inputs {
                        if g.as_str() != group {
                            ui.label(RichText::new(g).color(MUTED).size(11.0));
                            group = g;
                        }
                        if ui.button(label).clicked() {
                            val.push_str(&format!("{{{{{name}}}}}"));
                            ui.close();
                        }
                    }
                    // Widget State: a widget's value on this page ({{widget:57}}).
                    let valued: Vec<_> = info.widgets.iter().filter(|w| crate::editor::data::variable_sources::value_type(w.1).is_some()).collect();
                    if !valued.is_empty() {
                        ui.label(RichText::new("Widget State").color(MUTED).size(11.0));
                    }
                    for (wid, kind, name) in valued {
                        if ui.button(kind.icon().text(name, 13.0, TEXT)).clicked() {
                            val.push_str(&format!("{{{{{}{wid}}}}}", crate::editor::data::variable_sources::WIDGET_REF));
                            ui.close();
                        }
                    }
                })
                .response
                .on_hover_text("Insert an app state, page state or action output value");
            });
            if pd.kind == P::Text {
                let vars: Vec<_> = info.app_vars.iter().chain(&info.page_vars).chain(&info.outputs).chain(info.inputs.iter().map(|i| &i.2)).cloned().collect();
                open = crate::editor::code::custom::function_value_ui(ui, val, &info.sources, &vars);
            }
        }
        P::Number => {
            let mut x = val.trim().parse::<f64>().unwrap_or(0.0);
            if ui.add(egui::DragValue::new(&mut x).speed(1.0)).changed() {
                *val = if x.fract() == 0.0 { format!("{}", x as i64) } else { format!("{x}") };
            }
        }
        P::Bool => {
            let mut b = val != "false";
            if crate::editor::property::toggle(ui, &mut b).changed() {
                *val = b.to_string();
            }
        }
        // Set App Language offers the project's languages (VocoStar's Korean wasn't in the fixed list).
        P::Choice(_) if pd.key == "language" && !info.languages.is_empty() => {
            egui::ComboBox::from_id_salt(id).selected_text(val.as_str()).width(220.0).show_ui(ui, |ui| {
                for code in &info.languages {
                    ui.selectable_value(val, code.clone(), code);
                }
            });
        }
        P::Choice(opts) => {
            egui::ComboBox::from_id_salt(id).selected_text(val.as_str()).width(220.0).show_ui(ui, |ui| {
                for o in opts {
                    ui.selectable_value(val, o.to_string(), *o);
                }
            });
        }
        P::Page | P::Component => {
            let items = if pd.kind == P::Page { &info.pages } else { &info.comps };
            let cur = items.iter().find(|x| x.0.to_string() == *val).map(|x| x.1.clone()).unwrap_or("Choose…".into());
            egui::ComboBox::from_id_salt(id).selected_text(cur).width(220.0).show_ui(ui, |ui| {
                if items.is_empty() {
                    ui.label(if pd.kind == P::Page { "No pages" } else { "No components yet" });
                }
                for (i, n) in items {
                    ui.selectable_value(val, i.to_string(), n);
                }
            });
        }
        P::AppVar | P::PageVar => {
            let items = if pd.kind == P::AppVar { &info.app_vars } else { &info.page_vars };
            egui::ComboBox::from_id_salt(id).selected_text(if val.is_empty() { "Choose a field…" } else { val.as_str() }).width(220.0).show_ui(ui, |ui| {
                if items.is_empty() {
                    ui.label(if pd.kind == P::AppVar { "Add fields in App State first" } else { "Add fields in Page State first" });
                }
                for v in items {
                    ui.selectable_value(val, v.clone(), v);
                }
            });
        }
        P::Widget(kinds) => {
            let items: Vec<&(u64, Kind, String)> = info.widgets.iter().filter(|w| kinds.is_empty() || kinds.contains(&w.1)).collect();
            let cur = items.iter().find(|w| w.0.to_string() == *val).map(|w| w.2.clone()).unwrap_or(if val.is_empty() { "Choose…".into() } else { "Missing widget".into() });
            egui::ComboBox::from_id_salt(id).selected_text(cur).width(220.0).show_ui(ui, |ui| {
                if items.is_empty() {
                    ui.label("No such widget on this page");
                }
                ui.selectable_value(val, String::new(), "(none / all)");
                for w in items {
                    ui.selectable_value(val, w.0.to_string(), w.1.icon().text(&w.2, 13.0, TEXT));
                }
            });
        }
    }
    ui.add_space(4.0);
    open
}

fn check_ui(ui: &mut Ui, c: &mut Condition, info: &Info, salt: &str) {
    ui.label(RichText::new("Value").color(MUTED).size(12.5));
    egui::ComboBox::from_id_salt((salt, "left")).selected_text(if c.left.is_empty() { "Choose a value…" } else { c.left.as_str() }).width(240.0).show_ui(ui, |ui| {
        for (group, items) in [("App State", &info.app_vars), ("Constants", &info.constants), ("Page State", &info.page_vars), ("Action Outputs", &info.outputs)] {
            if !items.is_empty() {
                ui.label(RichText::new(group).color(MUTED).size(11.0));
            }
            for v in items.iter() {
                ui.selectable_value(&mut c.left, v.clone(), v);
            }
        }
        let mut group = "";
        for (g, label, name) in &info.inputs {
            if g.as_str() != group {
                ui.label(RichText::new(g).color(MUTED).size(11.0));
                group = g;
            }
            ui.selectable_value(&mut c.left, name.clone(), label);
        }
        // Widget State: a widget's value on this page (widget:57).
        let valued: Vec<_> = info.widgets.iter().filter(|w| crate::editor::data::variable_sources::value_type(w.1).is_some()).collect();
        if !valued.is_empty() {
            ui.label(RichText::new("Widget State").color(MUTED).size(11.0));
        }
        for (wid, _, name) in valued {
            ui.selectable_value(&mut c.left, format!("{}{wid}", crate::editor::data::variable_sources::WIDGET_REF), name);
        }
    });
    ui.label(RichText::new("Check").color(MUTED).size(12.5));
    egui::ComboBox::from_id_salt((salt, "op")).selected_text(c.op.label()).width(240.0).show_ui(ui, |ui| {
        for o in CondOp::ALL {
            ui.selectable_value(&mut c.op, o, o.label());
        }
    });
    if !c.op.unary() {
        ui.label(RichText::new("Compare with").color(MUTED).size(12.5));
        ui.add(egui::TextEdit::singleline(&mut c.right).desired_width(240.0));
    }
}

/// One condition with its combined checks (AND / OR).
fn condition_ui(ui: &mut Ui, c: &mut Condition, info: &Info, title: &str, salt: &str) {
    ui.label(RichText::new(title).strong());
    check_ui(ui, c, info, salt);
    if !c.extra.is_empty() {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Combine with").color(MUTED).size(12.5));
            ui.selectable_value(&mut c.any, false, "AND");
            ui.selectable_value(&mut c.any, true, "OR");
        });
    }
    let join = if c.any { "OR" } else { "AND" };
    let mut del = None;
    for (k, x) in c.extra.iter_mut().enumerate() {
        egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER)).corner_radius(8).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(join).strong().color(ACCENT_HI));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("✕").clicked() {
                        del = Some(k);
                    }
                });
            });
            check_ui(ui, x, info, &format!("{salt}-{k}"));
        });
    }
    if let Some(k) = del {
        c.extra.remove(k);
    }
    if ui.small_button("+ Add condition").on_hover_text("Combine another check with AND / OR").clicked() {
        c.extra.push(Condition::default());
    }
}

fn lucide_rich(glyph: char, size: f32, color: Color32) -> RichText { RichText::new(glyph.to_string()).family(egui::FontFamily::Name("lucide-light".into())).size(size).color(color) }

/// Audit states: the inline panel as the original showed it after each click.
pub fn inline_audit(ctx: &egui::Context, target: FlowTarget, picker: bool, pending: bool, open: Option<&str>, trigger_menu: bool, kebab: bool) {
    let id = egui::Id::new(("inline_action", format!("{target:?}")));
    ctx.data_mut(|d| d.insert_temp(id, InlineState { trigger: None, picker, pending, query: String::new(), open: open.map(str::to_string), group: None, trigger_menu, kebab }));
}

/// The Actions tab once the widget or page has actions, as FlutterFlow 7.2.44 shows it (the user's VocoStar,
/// evidence/vocostar-panels-20261120/flutterflow 02, 04b, 06, 07b): a card per trigger with its count of actions and a
/// ⋮ menu, then « Add New Trigger » (the triggers not used yet); a widget whose actions are all its callbacks (a custom
/// widget's, 05b) shows « Open Action Flow Editor · 5 actions configured » and « Add Action ». The trigger to open in
/// the Action Flow Editor, or None while the tab has no action (the caller draws its empty state).
fn trigger_cards(editor: &mut Editor, ui: &mut Ui, target: FlowTarget, triggers: &[(Trigger, &'static str, bool)]) -> Option<Option<Trigger>> {
    let used: Vec<(Trigger, &'static str, usize)> = triggers.iter()
        .filter_map(|(t, l, _)| { let n = action_count(&load(editor, &FlowEditor::new(target, *t)).unwrap_or_default()); (n > 0).then_some((*t, *l, n)) }).collect();
    if used.is_empty() { return None; }
    let mut open = None;
    let lucide = |_: char, size: f32| egui::FontId::new(size, egui::FontFamily::Name("lucide-light".into()));
    if used.iter().all(|(t, _, _)| matches!(t, Trigger::Callback(_))) {
        let total: usize = used.iter().map(|(_, _, n)| n).sum();
        let card = egui::Frame::new().stroke(Stroke::new(1.0, crate::studio::BORDER)).corner_radius(10).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("Open Action Flow Editor").font(egui::FontId::new(13.0, crate::render::bold_family())).color(TEXT));
            ui.label(RichText::new(if total == 1 { "1 action configured".to_string() } else { format!("{total} actions configured") }).color(MUTED).size(12.0));
        }).response;
        ui.painter().text(card.rect.right_center() - egui::vec2(18.0, 0.0), egui::Align2::CENTER_CENTER, '\u{e04d}'.to_string(), lucide('\u{e04d}', 13.0), MUTED);
        if ui.interact(card.rect, ui.id().with(("open-callback-flow", format!("{target:?}"))), Sense::click()).on_hover_text("Open Action Flow Editor").clicked() { open = Some(used[0].0); }
        ui.add_space(12.0);
        if crate::editor::property::accent_wide(ui, Some(('\u{e13d}', "lucide-light")), "Add Action").clicked() { open = Some(used[0].0); }
        return Some(open);
    }
    let mut delete = None;
    for (t, label, n) in &used {
        let label = if *t == PAGE_DISPOSE && matches!(target, FlowTarget::PageLoad(_)) { "On Dispose" } else { *label };
        // 54 tall as FlutterFlow's (12 above and below, the title, 4, the count), 10 apart.
        let card = egui::Frame::new().stroke(Stroke::new(1.0, crate::studio::BORDER)).corner_radius(10).inner_margin(egui::Margin::symmetric(12, 10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(RichText::new(label).font(egui::FontId::new(13.0, crate::render::bold_family())).color(TEXT));
            ui.label(RichText::new(actions_label(*n)).color(MUTED).size(12.0));
        }).response;
        // ⋮ at the right: open or delete the trigger.
        let kebab = egui::Rect::from_center_size(card.rect.right_center() - egui::vec2(20.0, 0.0), egui::vec2(24.0, 24.0));
        let k = ui.interact(kebab, ui.id().with(("trigger-menu", format!("{target:?}"), label)), Sense::click());
        ui.painter().text(kebab.center(), egui::Align2::CENTER_CENTER, '\u{e0b7}'.to_string(), lucide('\u{e0b7}', 14.0), MUTED);
        egui::Popup::menu(&k).show(|ui| {
            if ui.button("Open Action Flow Editor").clicked() { open = Some(*t); }
            if ui.button("Delete Trigger").clicked() { delete = Some(*t); }
        });
        if !k.hovered() && ui.interact(card.rect, ui.id().with(("trigger-card", format!("{target:?}"), label)), Sense::click()).on_hover_text("Open Action Flow Editor").clicked() { open = Some(*t); }
        ui.add_space(4.0);
    }
    if let Some(t) = delete { store(editor, &FlowEditor::new(target, t), vec![]); }
    // « Add New Trigger »: the triggers this widget has and doesn't use yet (those this version can't run yet greyed:
    // a page's On Phone Shake, 02); none left, no button (a Switch with its On Toggled On and Off, 07b).
    let left: Vec<_> = triggers.iter().filter(|(t, _, _)| !matches!(t, Trigger::Callback(_)) && !used.iter().any(|u| u.0 == *t)).collect();
    if left.is_empty() { return Some(open); }
    let add = crate::editor::property::accent_wide(ui, Some(('\u{e13d}', "lucide-light")), "Add New Trigger");
    egui::Popup::menu(&add).width(add.rect.width()).show(|ui| {
        for (t, label, ok) in left {
            if ui.add_enabled(*ok, egui::Button::new(*label)).clicked() { open = Some(*t); }
        }
    });
    Some(open)
}

pub fn define_action_panel(editor: &mut Editor, ui: &mut Ui, target: FlowTarget, triggers: &[(Trigger, &'static str, bool)]) -> Option<Trigger> {
    if let Some(open) = trigger_cards(editor, ui, target, triggers) { return open; }
    let state_id = egui::Id::new(("inline_action", format!("{target:?}")));
    let mut st: InlineState = ui.data(|d| d.get_temp(state_id)).unwrap_or_default();
    let list_for = |editor: &crate::editor::Editor, trigger: Trigger| -> Vec<Action> { load(editor, &FlowEditor::new(target, trigger)).unwrap_or_default() };
    // The trigger shown: the chosen one, else the first with actions, else the first.
    let index = st.trigger.unwrap_or_else(|| triggers.iter().position(|(t, _, ok)| *ok && !list_for(editor, *t).is_empty()).unwrap_or(0));
    let Some(&(trigger, trigger_label, _)) = triggers.get(index) else { return None };
    let mut list = list_for(editor, trigger);
    let count = list.len() + usize::from(st.pending && list.is_empty());
    let mut open_editor = None;
    // "Open Action Flow Editor" and what it holds.
    // As FlutterFlow 7.2.44 draws it (crate::editor::property::page_tabs, 02-onglets-page/01: the card 56 high, the button 13 under it).
    let sub = if count == 0 { "Multiple actions, conditions, and loops".to_string() } else if count == 1 { "1 action configured".into() } else { format!("{count} actions configured") };
    if crate::editor::property::page_tabs::flow_card(ui, ("open-action-flow", format!("{target:?}")), "Open Action Flow Editor", &sub).clicked() { open_editor = Some(trigger); }
    ui.add_space(13.0);
    if count == 0 {
        if crate::editor::property::page_tabs::accent(ui, ("add-action", format!("{target:?}")), Some(('\u{e13d}', "lucide-light")), "Add Action").clicked() { st.pending = true; st.picker = true; st.query.clear(); }
        ui.data_mut(|d| d.insert_temp(state_id, st));
        return open_editor;
    }
    // "Define Action" and the trigger.
    ui.horizontal(|ui| {
        ui.label(RichText::new("Define Action").font(egui::FontId::new(14.0, crate::render::bold_family())).color(TEXT));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.label(lucide_rich('\u{e5bf}', 15.0, MUTED)).on_hover_text("Paste Action"); });
    });
    // Spacing measured on orig/04-actions/18-open-navigation: trigger box 497..529, the action box
    // 581..613, the search box 32 tall, menu rows every 32 px.
    ui.add_space(10.0);
    let (row, hit) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), Sense::click());
    ui.painter().rect_stroke(row, 8, Stroke::new(1.0, crate::studio::BORDER), egui::StrokeKind::Inside);
    let w = ui.painter().layout_no_wrap(trigger_label.to_string(), egui::FontId::proportional(13.0), TEXT).size().x;
    ui.painter().text(row.left_center() + egui::vec2(10.0, 0.0), egui::Align2::LEFT_CENTER, trigger_label, egui::FontId::proportional(13.0), TEXT);
    ui.painter().text(row.left_center() + egui::vec2(20.0 + w, 0.0), egui::Align2::CENTER_CENTER, '\u{e0f9}'.to_string(), egui::FontId::new(12.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
    ui.painter().text(row.right_center() - egui::vec2(14.0, 0.0), egui::Align2::CENTER_CENTER, '\u{e06d}'.to_string(), egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
    let menu_id = egui::Popup::default_response_id(&hit);
    if std::mem::take(&mut st.trigger_menu) { egui::Popup::open_id(ui.ctx(), menu_id); }
    egui::Popup::menu(&hit).width(row.width()).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        let qid = ui.make_persistent_id("trigger_query");
        let mut q: String = ui.data(|d| d.get_temp(qid)).unwrap_or_default();
        let r = ui.add(egui::TextEdit::singleline(&mut q).hint_text("Select trigger type...").desired_width(row.width() - 24.0));
        if q.is_empty() { r.request_focus(); }
        ui.data_mut(|d| d.insert_temp(qid, q.clone()));
        for (i, (_, label, ok)) in triggers.iter().enumerate().filter(|(_, (_, l, _))| l.to_lowercase().contains(&q.to_lowercase())) {
            let resp = ui.add_enabled(*ok, egui::Button::selectable(i == index, *label));
            let resp = if *ok { resp } else { resp.on_disabled_hover_text("Not part of this version.") };
            if resp.clicked() { st.trigger = Some(i); ui.close(); }
        }
    });
    ui.add_space(12.0);
    // "Action 1" with ✎ and ⋮.
    let mut delete = false; let mut copy = false; let mut cut = false; let mut disable = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new("Action 1").font(egui::FontId::new(13.5, crate::render::bold_family())).color(TEXT));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let kebab = ui.add(egui::Button::new(lucide_rich('\u{e0b7}', 14.0, MUTED)).frame(false));
            if std::mem::take(&mut st.kebab) { egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(&kebab)); }
            egui::Popup::menu(&kebab).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                ui.set_min_width(220.0);
                let item = |ui: &mut Ui, glyph: char, label: &str, color: Color32| ui.add(egui::Button::new(RichText::new(format!("{glyph}")).family(egui::FontFamily::Name("lucide-light".into())).color(color)).frame(false)).union(ui.add(egui::Button::new(RichText::new(label).color(color)).frame(false)));
                ui.horizontal(|ui| if item(ui, '\u{e09e}', "Copy Action", TEXT).clicked() { copy = true; ui.close(); });
                ui.horizontal(|ui| { if item(ui, '\u{e412}', "Copy AI Selector", TEXT).clicked() { copy = true; ui.close(); } ui.label(lucide_rich('\u{e0f9}', 12.0, MUTED)).on_hover_text("Copies a reference FullApp's AI agent can use to find this action."); });
                ui.horizontal(|ui| if item(ui, '\u{e14e}', "Cut Action", TEXT).clicked() { cut = true; ui.close(); });
                ui.horizontal(|ui| if item(ui, '\u{e051}', "Disable Action", TEXT).clicked() { disable = true; ui.close(); });
                ui.separator();
                ui.horizontal(|ui| if item(ui, '\u{e18e}', "Delete Action", crate::studio::RED).clicked() { delete = true; ui.close(); });
            });
            ui.add(egui::Button::new(lucide_rich('\u{e1f9}', 14.0, MUTED)).frame(false)).on_hover_text("Edit in the Action Flow Editor").clicked().then(|| open_editor = Some(trigger));
        });
    });
    // The action dropdown: "Not defined  Not defined", or the action and its summary.
    ui.add_space(6.0);
    let first = list.first().cloned();
    let (title, detail) = match (&first, st.pending && list.is_empty()) {
        (_, true) | (None, _) => ("Not defined".to_string(), "Not defined".to_string()),
        (Some(Action::Do(c)), _) => (def(&c.kind).map(|d| d.label.to_string()).unwrap_or_else(|| c.kind.clone()), c.params.get("page").or_else(|| c.params.values().find(|v| !v.is_empty())).map(|v| {
            v.parse::<u64>().ok().and_then(|id| editor.project.page(id)).map(|p| p.name.clone()).unwrap_or_else(|| v.clone())
        }).unwrap_or_default()),
        (Some(other), _) => (format!("{:?}", std::mem::discriminant(other)).replace("Discriminant", "Flow"), "Open the Action Flow Editor".into()),
    };
    let (row, hit) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), Sense::click());
    ui.painter().rect_stroke(row, 8, Stroke::new(1.0, crate::studio::BORDER), egui::StrokeKind::Inside);
    let tw = ui.painter().layout_no_wrap(title.clone(), egui::FontId::proportional(13.0), TEXT).size().x;
    ui.painter().text(row.left_center() + egui::vec2(10.0, 0.0), egui::Align2::LEFT_CENTER, &title, egui::FontId::proportional(13.0), TEXT);
    ui.painter().with_clip_rect(row.shrink(2.0)).text(row.left_center() + egui::vec2(18.0 + tw, 0.0), egui::Align2::LEFT_CENTER, &detail, egui::FontId::proportional(13.0), MUTED);
    ui.painter().text(row.right_center() - egui::vec2(14.0, 0.0), egui::Align2::CENTER_CENTER, '\u{e06d}'.to_string(), egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
    if hit.clicked() { st.picker = !st.picker; st.query.clear(); }
    let mut chosen: Option<Action> = None;
    if st.picker {
        // The menu's frame 4 px under the action box, the search 7 px inside it.
        ui.add_space(-2.0);
        egui::Frame::new().stroke(Stroke::new(1.0, crate::studio::BORDER)).corner_radius(10).inner_margin(egui::Margin { left: 8, right: 8, top: 7, bottom: 8 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let search = ui.add(egui::TextEdit::singleline(&mut st.query).hint_text("Search for action...").desired_width(f32::INFINITY).margin(egui::Margin::symmetric(8, 8)));
            if st.query.is_empty() && !search.has_focus() && ui.memory(|m| m.focused().is_none()) { search.request_focus(); }
            ui.separator();
            let q = st.query.to_lowercase();
            let customs: Vec<String> = editor.project.custom_code.iter().filter(|f| f.category == "Actions").map(|f| f.name.clone()).collect();
            let functions: Vec<String> = editor.project.custom_code.iter().filter(|f| f.category == "Cloud Functions").map(|f| f.name.clone()).collect();
            let edge_functions: Vec<String> = editor.project.custom_code.iter().filter(|f| f.category == crate::action::online::EDGE).map(|f| f.name.clone()).collect();
            // Rows 28 px tall, 4 apart (the open row's fill spans 671..699 on the original).
            ui.spacing_mut().item_spacing.y = 4.0;
            let pick_row = |ui: &mut Ui, indent: f32, glyph: Option<char>, label: &str, chevron: Option<bool>| -> egui::Response {
                let (r, h) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 28.0), Sense::click());
                if h.hovered() { ui.painter().rect_filled(r, 6, crate::studio::PANEL2); }
                if let Some(g) = glyph { ui.painter().text(r.left_center() + egui::vec2(12.0 + indent, 0.0), egui::Align2::CENTER_CENTER, g.to_string(), egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), MUTED); }
                ui.painter().text(r.left_center() + egui::vec2(if glyph.is_some() { 28.0 } else { 12.0 } + indent, 0.0), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(13.0), TEXT);
                if let Some(open) = chevron { ui.painter().text(r.right_center() - egui::vec2(12.0, 0.0), egui::Align2::CENTER_CENTER, if open { '\u{e06d}' } else { '\u{e06f}' }.to_string(), egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), MUTED); }
                h
            };
            for (name, glyph, items) in pick_categories() {
                let matches = |label: &str| q.is_empty() || label.to_lowercase().contains(&q);
                if !q.is_empty() {
                    // A search lists the matching actions of every category.
                    for item in &items {
                        match item {
                            PickItem::Do(label, key) if matches(label) => if pick_row(ui, 0.0, None, label, None).clicked() { chosen = def(key).map(|d| Action::Do(new_call(d))); },
                            PickItem::Group(_, children) => for (label, key) in children.iter().filter(|(l, _)| matches(l)) {
                                if pick_row(ui, 0.0, None, label, None).clicked() { chosen = def(key).map(|d| Action::Do(new_call(d))); }
                            },
                            _ => {}
                        }
                    }
                    continue;
                }
                let open = st.open.as_deref() == Some(name);
                if pick_row(ui, 0.0, Some(glyph), name, Some(open)).clicked() { st.open = if open { None } else { Some(name.to_string()) }; st.group = None; }
                if !open { continue; }
                if name == "Custom Actions" {
                    if pick_row(ui, 12.0, Some('\u{e13d}'), "Create New Action", None).clicked() { st.picker = false; editor.left = crate::studio::LeftTab::Pages; }
                    for c in &customs { if pick_row(ui, 12.0, None, c, None).clicked() { let mut call = new_call(def("custom_action").unwrap()); call.params.insert("name".into(), c.clone()); chosen = Some(Action::Do(call)); } }
                }
                // Each cloud or edge function of the project (orig/04-actions/38, 40: empty without any).
                for (category, kind, list) in [("Firebase Cloud Function", "cloud_function_call", &functions), ("Supabase Edge Function", "supabase_edge_function_call", &edge_functions)] {
                    if name == category {
                        for c in list { if pick_row(ui, 12.0, None, c, None).clicked() { let mut call = new_call(def(kind).unwrap()); call.params.insert("name".into(), c.clone()); chosen = Some(Action::Do(call)); } }
                    }
                }
                for item in &items {
                    match item {
                        PickItem::Do(label, key) => if pick_row(ui, 12.0, None, label, None).clicked() { chosen = def(key).map(|d| Action::Do(new_call(d))); },
                        PickItem::Group(label, children) => {
                            let gopen = st.group.as_deref() == Some(*label);
                            if pick_row(ui, 12.0, None, label, Some(gopen)).clicked() { st.group = if gopen { None } else { Some(label.to_string()) }; }
                            if gopen { for (l, key) in children.iter() { if pick_row(ui, 28.0, None, l, None).clicked() { chosen = def(key).map(|d| Action::Do(new_call(d))); } } }
                        }
                    }
                }
            }
        });
    }
    let ed = FlowEditor::new(target, trigger);
    if let Some(action) = chosen {
        let mut new = added(action);
        if list.is_empty() { list.append(&mut new); } else { list[0] = new.remove(0); for (i, a) in new.into_iter().enumerate() { list.insert(1 + i, a); } }
        st.pending = false; st.picker = false;
        store(editor, &ed, list.clone());
    }
    if copy || cut { if let Some(a) = list.first() { ui.ctx().copy_text(serde_json::to_string(a).unwrap_or_default()); } }
    if delete || cut {
        if st.pending && list.is_empty() { st.pending = false; } else if !list.is_empty() { list.remove(0); store(editor, &ed, list.clone()); ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("action_deleted_toast"), true)); }
        st.picker = false;
    }
    if disable { if let Some(Action::Do(c)) = list.first_mut() { c.disabled = !c.disabled; store(editor, &ed, list.clone()); } }
    // The chosen action's own settings (Select Page, Allow Back Navigation... for Navigate To).
    if !st.picker {
        if let Some(Action::Do(c)) = list.first().cloned() {
            if let Some(d) = def(&c.kind) {
                ui.add_space(8.0);
                let page_id = match (target, editor.editing) { (FlowTarget::PageLoad(p), _) => p, (_, Editing::Page(p)) => p, _ => editor.project.initial_page };
                let info = Info {
                    index_lists: vec![], inputs: vec![],
                    pages: editor.project.pages.iter().map(|p| (p.id, p.name.clone())).collect(),
                    comps: editor.project.components.iter().map(|c| (c.id, c.name.clone())).collect(),
                    app_vars: editor.project.app_state.iter().map(|v| v.name.clone()).collect(),
                    constants: editor.project.constants.iter().map(|v| v.name.clone()).collect(),
                    page_vars: editor.project.page(page_id).map(|p| p.state.iter().map(|v| v.name.clone()).collect()).unwrap_or_default(),
                    widgets: { let mut w = vec![]; if let Some(root) = editor.root() { root.walk(&mut |n| w.push((n.id, n.kind, n.display_name()))); } w },
                    outputs: vec![], sources: editor.project.custom_code.clone(),
                    languages: crate::localization::codes(&editor.project),
                };
                let mut call = c.clone();
                let vars: Vec<String> = info.app_vars.iter().chain(&info.page_vars).chain(&info.constants).cloned().collect();
                let own = crate::action::online::editor_ui(ui, &mut call, &editor.project, &vars).is_some();
                for pd in d.params.iter().chain(wants_index(&c).then_some(&INDEX_PARAM)).filter(|_| !own).filter(|pd| crate::setting::app_setting::push::param_shown(&editor.project, d.id, pd.key)) {
                    let mut v = call.params.get(pd.key).cloned().unwrap_or_else(|| pd.default.to_string());
                    let before = v.clone();
                    let _ = param_ui(ui, pd, &mut v, &info, (0, pd.key));
                    if v != before { call.params.insert(pd.key.into(), v); }
                }
                if call != c { list[0] = Action::Do(call); store(editor, &ed, list.clone()); }
            }
        }
    }
    ui.data_mut(|d| d.insert_temp(state_id, st));
    open_editor
}

fn picker(ui: &mut Ui, ed: &mut FlowEditor, sources: &[crate::editor::data::sources::SourceFile]) -> Option<Action> {
    let mut chosen = None;
    ui.label(RichText::new("Select Action").strong().size(15.0));
    crate::editor::left::search_box(ui, &mut ed.query, "Search actions...");
    ui.add_space(6.0);
    let q = ed.query.to_lowercase();
    let replacing = ed.picking.as_ref().map(|p| p.1).unwrap_or(false);
    if q.is_empty() && !replacing {
        ui.label(RichText::new("CONTROL FLOW").size(11.5).color(MUTED).strong());
        ui.horizontal_wrapped(|ui| {
            let mut add = |ui: &mut Ui, label: &str, a: Action| {
                if ui.button(label).clicked() {
                    chosen = Some(a);
                }
            };
            add(ui, "⑂ Add Conditional", Action::Conditional { condition: Condition::default(), then: vec![], else_ifs: vec![], otherwise: vec![] });
            add(ui, "↻ Add Loop", Action::Loop { condition: Condition::default(), body: vec![] });
            add(ui, "⇉ Add Parallel", Action::Parallel { branches: vec![vec![], vec![]] });
            add(ui, "⚠ Try/Catch", Action::TryCatch { body: vec![], catch: vec![] });
            add(ui, "■ Terminate", Action::Terminate);
            add(ui, "⤓ Break Loop", Action::LoopBreak);
        });
        ui.add_space(6.0);
    }
    egui::ScrollArea::vertical().id_salt("picker").auto_shrink([false, false]).show(ui, |ui| {
        for category in ["Actions", "Functions"] {
            let files: Vec<_> = sources.iter().filter(|f| f.category == category && (q.is_empty() || f.name.to_lowercase().contains(&q))).collect();
            if !files.is_empty() {
                egui::CollapsingHeader::new(crate::editor::code::custom::label(category)).default_open(true).show(ui, |ui| {
                    for file in files {
                        if ui.button(format!("{{ }}  {}", file.name)).on_hover_text(&file.description).clicked() {
                            let mut call = new_call(def(if category == "Actions" { "custom_action" } else { "custom_function" }).unwrap());
                            call.params.insert("name".into(), file.name.clone());
                            chosen = Some(Action::Do(call));
                        }
                    }
                });
            }
        }
        // A project's cloud and edge functions, each the call of that function (crate::action::online).
        for (category, kind, title) in [("Cloud Functions", "cloud_function_call", "Firebase Cloud Function"), (crate::action::online::EDGE, "supabase_edge_function_call", "Supabase Edge Function")] {
            let files: Vec<_> = sources.iter().filter(|f| f.category == category && (q.is_empty() || f.name.to_lowercase().contains(&q))).collect();
            if !files.is_empty() {
                egui::CollapsingHeader::new(title).default_open(true).show(ui, |ui| {
                    for file in files {
                        if ui.button(format!("ƒ  {}", file.name)).on_hover_text(&file.description).clicked() {
                            let mut call = new_call(def(kind).unwrap());
                            call.params.insert("name".into(), file.name.clone());
                            chosen = Some(Action::Do(call));
                        }
                    }
                });
            }
        }
        for cat in CATEGORIES {
            let items: Vec<&ActionDef> = CATALOG.iter().filter(|d| d.category == *cat && (q.is_empty() || d.label.to_lowercase().contains(&q))).collect();
            if items.is_empty() {
                continue;
            }
            egui::CollapsingHeader::new(RichText::new(format!("{cat}  ({})", items.len())).strong()).id_salt(("cat", *cat)).default_open(!q.is_empty()).show(ui, |ui| {
                for d in items {
                    let r = ui.add(egui::Button::new(format!("{}   {}", d.glyph, d.label)).frame(false).min_size(vec2(ui.available_width(), 24.0)));
                    if r.clicked() {
                        chosen = Some(Action::Do(new_call(d)));
                    }
                }
            });
        }
    });
    chosen
}

/// The Action Flow Editor window.
pub fn editor(schema: &mut SchemaUi, editor: &mut Editor, ctx: &egui::Context) {
    let Some(mut ed) = editor.flow_editor.take() else { return };
    let Some(original) = load(editor, &ed) else {
        return;
    };
    let mut list = original.clone();
    normalize(&mut list);

    // what the settings can point at
    let page_id = match (ed.target, editor.editing) {
        (FlowTarget::PageLoad(p), _) => p,
        (_, Editing::Page(p)) => p,
        _ => editor.project.initial_page,
    };
    let mut outputs = vec![];
    walk(&list, &mut |a| {
        if let Action::Do(c) = a {
            if !c.output.is_empty() {
                outputs.push(c.output.clone());
                if c.kind == "api_call" {
                    for f in ["succeeded", "statusCode", "jsonBody"] {
                        outputs.push(format!("{}.{f}", c.output));
                    }
                }
                // A Cloud Function call's response (<Name>CloudFunctionCallResponse).
                if c.kind == "cloud_function_call" {
                    for f in ["succeeded", "errorCode", "resultAsString", "jsonBody", "data"] {
                        outputs.push(format!("{}.{f}", c.output));
                    }
                }
            }
        }
    });
    outputs.sort();
    outputs.dedup();
    let mut widgets = vec![];
    if let Some(root) = editor.root() {
        root.walk(&mut |n| widgets.push((n.id, n.kind, n.display_name())));
    }
    let mut index_lists = vec![];
    if let Some(root) = editor.root() {
        root.walk(&mut |n| if can_scroll_to_index(&editor.project, n) { index_lists.push(n.id) });
    }
    // The trigger's action inputs (ActionInputsFrontendModule.hierarchyItems 0x11ef2a0).
    let inputs: Vec<(String, String, String)> = match ed.target {
        FlowTarget::Widget(id) => editor.find_widget(id).map(|n| action_inputs(n, ed.trigger).into_iter().map(|(g, l, v)| (g.to_string(), l.to_string(), v.to_string())).collect()).unwrap_or_default(),
        FlowTarget::PageLoad(_) | FlowTarget::Block(_) => vec![],
    };
    let info = Info {
        index_lists,
        inputs,
        pages: editor.project.pages.iter().map(|p| (p.id, p.name.clone())).collect(),
        comps: editor.project.components.iter().map(|c| (c.id, c.name.clone())).collect(),
        app_vars: editor.project.app_state.iter().map(|v| v.name.clone()).collect(),
        constants: editor.project.constants.iter().map(|v| v.name.clone()).collect(),
        page_vars: if matches!(editor.editing,Editing::Component(_)) { editor.root().map(|n|n.inspector.component_state.iter().map(|v|v.name.clone()).collect()).unwrap_or_default() }
            else { editor.project.page(page_id).map(|p| p.state.iter().map(|v| v.name.clone()).collect()).unwrap_or_default() },
        widgets,
        outputs,
        sources: editor.project.custom_code.clone(),
        languages: crate::localization::codes(&editor.project),
    };
    let target_name = match ed.target {
        FlowTarget::Widget(id) => editor.find_widget(id).map(|n| n.display_name()).unwrap_or_default(),
        FlowTarget::PageLoad(p) => editor.project.page(p).map(|p| p.name.clone()).unwrap_or_default(),
        FlowTarget::Block(id) => editor.project.action_blocks.iter().find(|b| b.id == id).map(|b| b.name.clone()).unwrap_or_default(),
    };
    let counts: Vec<(Trigger, usize)> = match ed.target {
        FlowTarget::Widget(id) => editor.find_widget(id).map(crate::editor::property::inspector::triggers).unwrap_or_default()
            .into_iter()
            .map(|t| (t, editor.find_widget(id).and_then(|n| n.flows.iter().find(|f| f.trigger == t)).map(|f| f.actions.len()).unwrap_or(0)))
            .collect(),
        FlowTarget::PageLoad(_) | FlowTarget::Block(_) => vec![],
    };

    let screen = ctx.content_rect();
    let w = (screen.width() - 80.0).min(1500.0);
    let h = (screen.height() - 80.0).min(940.0);
    let mut close = false;
    let mut switch_trigger = None;
    let mut ops: Vec<Op> = vec![];
    let mut open_source = None;
    let mut create_source = None;
    // The edited component's Action parameters (what Execute Callback can call).
    let callbacks: Vec<crate::core::model::Variable> = match editor.editing {
        Editing::Component(id) => editor.project.component(id).map(|c| c.root.inspector.component_parameters.iter()
            .filter(|v| v.ty == crate::core::model::VarType::Action).cloned().collect()).unwrap_or_default(),
        _ => vec![],
    };
    let project = editor.project.clone();
    // The edited block's settings, and blocks to create or open from an Action Block action.
    let mut block_meta = match ed.target { FlowTarget::Block(id) => project.action_blocks.iter().find(|b| b.id == id).cloned(), _ => None };
    let mut create_block: Option<(String, Sel)> = None;
    let mut open_block: Option<u64> = None;
    egui::Modal::new(egui::Id::new("flow_editor"))
        .frame(egui::Frame::new().fill(BG).stroke(Stroke::new(1.0, BORDER)).corner_radius(14).inner_margin(egui::Margin::same(14)))
        .show(ctx, |ui| {
            ui.set_width(w);
            ui.set_height(h);
            ui.horizontal(|ui| {
                ui.label(RichText::new("⚡ Action Flow Editor").size(18.0).strong());
                ui.label(RichText::new(format!("·  {target_name}")).color(MUTED));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(RichText::new("Close").color(Color32::WHITE)).fill(ACCENT)).clicked() {
                        close = true;
                    }
                    ui.label(RichText::new("Changes save as you go").color(MUTED).size(12.0));
                });
            });
            ui.separator();
            let body_h = h - 50.0;
            ui.horizontal_top(|ui| {
                // triggers
                ui.allocate_ui_with_layout(vec2(190.0, body_h), egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_min_size(vec2(190.0, body_h));
                    ui.label(RichText::new("TRIGGERS").size(11.5).color(MUTED).strong());
                    match ed.target {
                        FlowTarget::Widget(_) => {
                            for (t, n) in &counts {
                                let on = ed.trigger == *t;
                                let label = if *n > 0 { format!("{}   {}", t.label(), n) } else { t.label().to_string() };
                                if ui.add(egui::Button::new(RichText::new(label).color(if on { Color32::WHITE } else { TEXT })).fill(if on { ACCENT } else { PANEL2 }).min_size(vec2(180.0, 32.0))).clicked() {
                                    switch_trigger = Some(*t);
                                }
                            }
                        }
                        FlowTarget::PageLoad(_) => {
                            for (t, label) in [(Trigger::OnTap, "On Page Load"), (PAGE_DISPOSE, "On Dispose")] {
                                let on = ed.trigger == t;
                                if ui.add(egui::Button::new(RichText::new(label).color(if on { Color32::WHITE } else { TEXT })).fill(if on { ACCENT } else { PANEL2 }).min_size(vec2(180.0, 32.0))).clicked() {
                                    switch_trigger = Some(t);
                                }
                            }
                        }
                        FlowTarget::Block(_) => {
                            if let Some(block) = block_meta.as_mut() { block_settings(ui, block); }
                        }
                    }
                });
                ui.separator();
                // flow
                let center_w = w - 190.0 - 400.0 - 40.0;
                ui.allocate_ui_with_layout(vec2(center_w, body_h), egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_min_size(vec2(center_w, body_h));
                    let trig = match ed.target {
                        FlowTarget::Widget(_) => ed.trigger.label(),
                        FlowTarget::PageLoad(_) if ed.trigger == PAGE_DISPOSE => "On Dispose",
                        FlowTarget::PageLoad(_) => "On Page Load",
                        FlowTarget::Block(_) => "Action Block",
                    };
                    ops = flow_canvas(ui, vec2(center_w, body_h), &list, &mut ed, &project, trig);
                });
                ui.separator();
                // properties or picker
                ui.allocate_ui_with_layout(vec2(390.0, body_h), egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_min_size(vec2(390.0, body_h));
                    ui.set_max_width(390.0);
                    if ed.picking.is_some() {
                        if ui.button("← Back").clicked() {
                            ed.picking = None;
                        } else if let Some(new) = picker(ui, &mut ed, &info.sources) {
                            let (at, replace) = ed.picking.take().unwrap();
                            if let Some(l) = list_mut(&mut list, &at.path) {
                                let mut new = added(new).into_iter();
                                let first = new.next().unwrap();
                                let at_idx = if replace && at.idx < l.len() {
                                    l[at.idx] = first;
                                    at.idx
                                } else {
                                    l.insert(at.idx.min(l.len()), first);
                                    at.idx.min(l.len() - 1)
                                };
                                for (i, a) in new.enumerate() { l.insert(at_idx + 1 + i, a); }
                                ed.sel = Some(at);
                            }
                        }
                        return;
                    }
                    let Some(sel) = ed.sel.clone() else {
                        ui.label(RichText::new("Select an action to change its settings, or tap + to add one.").color(MUTED));
                        return;
                    };
                    let mut remove = false;
                    let mut dup = false;
                    let mut mv: i32 = 0;
                    let mut change = false;
                    {
                        let Some(l) = list_mut(&mut list, &sel.path) else {
                            ed.sel = None;
                            return;
                        };
                        let Some(a) = l.get_mut(sel.idx) else {
                            ed.sel = None;
                            return;
                        };
                        egui::ScrollArea::vertical().id_salt("props").auto_shrink([false, false]).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(glyph(a)).size(18.0));
                                ui.label(RichText::new(a.title()).strong().size(16.0));
                            });
                            if let Action::Do(c) = a {
                                if let Some(d) = def(&c.kind) {
                                    ui.label(RichText::new(d.category).color(MUTED).size(12.0));
                                }
                            }
                            ui.horizontal(|ui| {
                                if ui.small_button("⏶").on_hover_text("Move up").clicked() {
                                    mv = -1;
                                }
                                if ui.small_button("⏷").on_hover_text("Move down").clicked() {
                                    mv = 1;
                                }
                                if ui.small_button("⧉ Duplicate").clicked() {
                                    dup = true;
                                }
                                if ui.small_button("⇄ Change").on_hover_text("Pick another action type").clicked() {
                                    change = true;
                                }
                                if ui.small_button(RichText::new("🗑 Delete").color(RED)).clicked() {
                                    remove = true;
                                }
                            });
                            ui.separator();
                            match a {
                                Action::Do(c) => {
                                    if let Some(d) = def(&c.kind) {
                                        if c.kind == "custom_action" || c.kind == "custom_function" {
                                            let category = if c.kind == "custom_action" { "Actions" } else { "Functions" };
                                            let name = c.params.entry("name".into()).or_default();
                                            ui.label(RichText::new(crate::editor::code::custom::label(category)).color(MUTED));
                                            egui::ComboBox::from_id_salt("custom_source").selected_text(if name.is_empty() { "Choose…" } else { name.as_str() }).width(280.0).show_ui(ui, |ui| {
                                                for file in info.sources.iter().filter(|f| f.category == category) { ui.selectable_value(name, file.name.clone(), &file.name); }
                                            });
                                            let file = info.sources.iter().enumerate().find(|(_, f)| f.category == category && f.name == *name);
                                            if let Some((idx, file)) = file {
                                                if ui.button("</> Open code").clicked() { open_source = Some(idx); }
                                                let vars: Vec<_> = info.app_vars.iter().chain(&info.page_vars).chain(&info.outputs).chain(info.inputs.iter().map(|i| &i.2)).cloned().collect();
                                                crate::editor::code::custom::arguments_ui(ui, file, &mut c.params, "arg:", &vars);
                                                ui.label(RichText::new("Runs in Dart Preview, Local Run or the exported app.").color(MUTED).size(11.5));
                                            } else { ui.colored_label(RED, "Select an existing definition, or create one below."); }
                                            if ui.button("+ Create new definition").clicked() { create_source = Some((category.to_string(), sel.clone())); }
                                        } else if crate::editor::data::custom_classes::is_class_action(&c.kind) {
                                            let vars: Vec<_> = info.app_vars.iter().chain(&info.page_vars).chain(&info.outputs).chain(info.inputs.iter().map(|i| &i.2)).cloned().collect();
                                            crate::editor::data::custom_classes::editor_ui(ui, c, &info.sources, &vars);
                                        } else if {
                                            // The actions calling online services draw their own settings (crate::action::online).
                                            let vars: Vec<_> = info.app_vars.iter().chain(&info.page_vars).chain(&info.constants).chain(&info.outputs).chain(info.inputs.iter().map(|i| &i.2)).cloned().collect();
                                            crate::action::online::editor_ui(ui, c, &project, &vars).is_some()
                                        } {
                                        } else {
                                            // scrollToIndexProperties (0xc24770): Duration and Curve only while Animate is on,
                                            // and only the lists that support it as targets.
                                            let animate = c.params.get("animate").map(String::as_str).unwrap_or("true") == "true";
                                            let scoped = (d.id == "scroll_to_index").then(|| Info { widgets: info.widgets.iter().filter(|w| info.index_lists.contains(&w.0)).cloned().collect(), ..info.clone() });
                                            for pd in d.params {
                                                if !crate::setting::app_setting::push::param_shown(&project, d.id, pd.key) { continue; }
                                                if d.id == "scroll_to_index" && matches!(pd.key, "duration" | "curve") && !animate {
                                                    continue;
                                                }
                                                // _dataTableActionProperties (0xc0de5c): only the chosen type's settings.
                                                if d.id == "data_table" {
                                                    let kind = c.params.get("type").cloned().unwrap_or_default();
                                                    let page = c.params.get("action").cloned().unwrap_or_default();
                                                    let shown = match pd.key {
                                                        "action" => matches!(kind.as_str(), "" | "Control Page"),
                                                        "row" => matches!(kind.as_str(), "" | "Control Page") && page == "Page With Row",
                                                        "column" | "ascending" => kind == "Update Sorting",
                                                        "rows" => kind == "Update Rows Per Page",
                                                        _ => true,
                                                    };
                                                    if !shown {
                                                        continue;
                                                    }
                                                }
                                                // Update App State: no Value for the list operations that take none.
                                                if d.id == "update_app_state" && pd.key == "value" && op_of(c.get("op")).is_list_op() && !op_of(c.get("op")).needs_value() {
                                                    continue;
                                                }
                                                // A Boolean field's value: True / False, as the original shows it (never the text « true »).
                                                if pd.key == "value" && state_field_type(&project, c, c.get("variable")) == Some(VarType::Boolean) && crate::core::bindings::bound(c.get("value")).is_none() {
                                                    ui.label(RichText::new(pd.label).color(MUTED).size(12.5));
                                                    let v = c.params.entry(pd.key.to_string()).or_insert_with(|| "false".into());
                                                    boolean_value_ui(ui, v);
                                                    continue;
                                                }
                                                let v = c.params.entry(pd.key.to_string()).or_insert_with(|| pd.default.to_string());
                                                if let Some(idx) = param_ui(ui, pd, v, scoped.as_ref().unwrap_or(&info), (sel.idx, pd.key)) { open_source = Some(idx); }
                                            }
                                            // The operations at an index: their Index row, after the others.
                                            if wants_index(c) {
                                                let v = c.params.entry(INDEX_PARAM.key.to_string()).or_default();
                                                if let Some(idx) = param_ui(ui, &INDEX_PARAM, v, scoped.as_ref().unwrap_or(&info), (sel.idx, INDEX_PARAM.key)) { open_source = Some(idx); }
                                            }
                                            // The other fields the same update sets (FlutterFlow's « Add Field »), each with its update type and value.
                                            if matches!(c.kind.as_str(), "update_app_state" | "update_page_state" | "update_component_state") {
                                                more_fields_ui(ui, c, &project);
                                            }
                                        }
                                        if c.kind == "action_block" {
                                            match project.action_blocks.iter().find(|b| b.name == c.get("name")) {
                                                Some(block) => {
                                                    let params: Vec<(String, String)> = block.params.iter().map(|v| (v.name.clone(), v.ty.label().to_string())).collect();
                                                    named_values_ui(ui, c, "arg:", &params);
                                                    if ui.button("Open action block").clicked() { open_block = Some(block.id); }
                                                }
                                                None => {
                                                    if project.action_blocks.is_empty() { ui.label(RichText::new("No action blocks yet").color(MUTED).size(11.5)); }
                                                    if ui.button("Create Action Block").clicked() { create_block = Some((c.get("name").to_string(), sel.clone())); }
                                                }
                                            }
                                        }
                                        // The values given to the page's or the component's parameters (Navigate To, Bottom Sheet), and
                                        // the event's parameters (Log Firebase Event).
                                        if c.kind == "navigate_to" {
                                            let params: Vec<(String, String)> = project.page(c.get("page").parse().unwrap_or(0)).map(|p| p.params.iter().map(|v| (v.name.clone(), v.ty.label().to_string())).collect()).unwrap_or_default();
                                            if !params.is_empty() { ui.label(RichText::new("Parameters").strong()); }
                                            named_values_ui(ui, c, "arg:", &params);
                                        }
                                        if c.kind == "bottom_sheet" {
                                            let params: Vec<(String, String)> = project.component(c.get("component").parse().unwrap_or(0)).map(|x| x.root.inspector.component_parameters.iter()
                                                .filter(|v| !matches!(v.ty, VarType::Action | VarType::ChildWidget)).map(|v| (v.name.clone(), v.ty.label().to_string())).collect()).unwrap_or_default();
                                            if !params.is_empty() { ui.label(RichText::new("Parameters").strong()); }
                                            named_values_ui(ui, c, "arg:", &params);
                                        }
                                        if c.kind == "firebase_analytics" {
                                            let params: Vec<(String, String)> = c.params.keys().filter_map(|k| k.strip_prefix("param:")).map(|k| (k.to_string(), "String".to_string())).collect();
                                            if !params.is_empty() { ui.label(RichText::new("Event Parameters").strong()); }
                                            named_values_ui(ui, c, "param:", &params);
                                        }
                                        if c.kind == "execute_callback" {
                                            match callbacks.iter().find(|v| v.name == c.get("name")) {
                                                Some(callback) => for a in &callback.action_args {
                                                    ui.label(RichText::new(format!("{} ({})", a.name, a.ty.label())).color(MUTED).size(12.5));
                                                    let value = c.params.entry(format!("arg:{}", a.name)).or_default();
                                                    ui.add(egui::TextEdit::singleline(value).desired_width(240.0));
                                                },
                                                None if !callbacks.is_empty() => {
                                                    let names: Vec<&str> = callbacks.iter().map(|v| v.name.as_str()).collect();
                                                    ui.label(RichText::new(format!("Action Parameters: {}", names.join(", "))).color(MUTED).size(11.5));
                                                }
                                                None => {}
                                            }
                                        }
                                        let returns_value = if crate::editor::data::custom_classes::is_class_action(&c.kind) { crate::editor::data::custom_classes::returns_value(c, &info.sources) } else { info.sources.iter().find(|f| f.name == c.get("name") && ((c.kind == "custom_action" && f.category == "Actions") || (c.kind == "custom_function" && f.category == "Functions"))).map(|f| f.return_type != "void").unwrap_or(true) };
                                        if d.output.is_some() && returns_value {
                                            ui.separator();
                                            ui.label(RichText::new("Action Output Variable Name").color(MUTED).size(12.5));
                                            ui.add(egui::TextEdit::singleline(&mut c.output).desired_width(240.0));
                                            ui.label(RichText::new("Later actions and conditions can use this value.").color(MUTED).size(11.5));
                                        }
                                    }
                                    ui.separator();
                                    ui.horizontal(|ui| {
                                        ui.label("Disable Action");
                                        crate::editor::property::toggle(ui, &mut c.disabled);
                                    });
                                }
                                Action::Conditional { condition, else_ifs, .. } => {
                                    condition_ui(ui, condition, &info, "If", "if");
                                    let mut del = None;
                                    for (k, e) in else_ifs.iter_mut().enumerate() {
                                        ui.separator();
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new(format!("Else If {}", k + 1)).strong().color(Color32::from_rgb(0xF2, 0xA6, 0x3B)));
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                if ui.small_button("✕ Remove").clicked() {
                                                    del = Some(k);
                                                }
                                            });
                                        });
                                        condition_ui(ui, &mut e.condition, &info, "", &format!("elseif{k}"));
                                    }
                                    if let Some(k) = del {
                                        else_ifs.remove(k);
                                    }
                                    ui.separator();
                                    if ui.button("+ Add Else If").clicked() {
                                        else_ifs.push(ElseIf::default());
                                    }
                                    ui.label(RichText::new("The first check that passes runs its branch; if none passes, the ELSE (FALSE) branch runs.").color(MUTED).size(11.5));
                                }
                                Action::Loop { condition, .. } => {
                                    condition_ui(ui, condition, &info, "Condition", "loop");
                                    ui.label(RichText::new("Repeats the loop body while the check passes (Preview stops after 1000 rounds).").color(MUTED).size(11.5));
                                }
                                Action::Parallel { branches } => {
                                    ui.label(RichText::new("Every branch starts at the same time.").color(MUTED));
                                    ui.horizontal(|ui| {
                                        if ui.button("+ Add branch").clicked() {
                                            branches.push(vec![]);
                                        }
                                        if branches.len() > 2 && ui.button("− Remove last branch").clicked() {
                                            branches.pop();
                                        }
                                    });
                                }
                                Action::TryCatch { .. } => {
                                    ui.label(RichText::new("If an action in TRY fails, the CATCH actions run instead.").color(MUTED));
                                }
                                Action::Terminate => {
                                    ui.label(RichText::new("Stops this action flow here.").color(MUTED));
                                }
                                Action::LoopBreak => {
                                    ui.label(RichText::new("Leaves the loop it is in.").color(MUTED));
                                }
                                _ => {}
                            }
                        });
                    }
                    if let Some(l) = list_mut(&mut list, &sel.path) {
                        if remove && sel.idx < l.len() {
                            l.remove(sel.idx);
                            ed.sel = None;
                        } else if dup && sel.idx < l.len() {
                            let c = l[sel.idx].clone();
                            l.insert(sel.idx + 1, c);
                            ed.sel = Some(Sel { path: sel.path.clone(), idx: sel.idx + 1 });
                        } else if mv != 0 {
                            let j = sel.idx as i32 + mv;
                            if j >= 0 && (j as usize) < l.len() {
                                l.swap(sel.idx, j as usize);
                                ed.sel = Some(Sel { path: sel.path.clone(), idx: j as usize });
                            }
                        } else if change {
                            ed.picking = Some((sel.clone(), true));
                        }
                    }
                });
            });
        });
    // Delete key removes the selected action (when no text box is being typed in)
    if let Some(sel) = ed.sel.clone() {
        if !ctx.wants_keyboard_input() && ctx.input(|i| i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace)) {
            ops.push(Op::Delete(sel));
        }
    }
    for op in ops {
        match op {
            Op::Select(s) => {
                ed.sel = Some(s);
                ed.picking = None;
            }
            Op::Insert(s) => {
                ed.picking = Some((s, false));
                ed.query.clear();
            }
            Op::Deselect => {
                ed.sel = None;
            }
            Op::Delete(s) => {
                if let Some(l) = list_mut(&mut list, &s.path) {
                    if s.idx < l.len() {
                        l.remove(s.idx);
                    }
                }
                if ed.sel.as_ref().map(|x| x.path.starts_with(&s.path) || *x == s).unwrap_or(false) {
                    ed.sel = None;
                }
                ed.picking = None;
            }
            Op::Duplicate(s) => {
                if let Some(l) = list_mut(&mut list, &s.path) {
                    if s.idx < l.len() {
                        let c = l[s.idx].clone();
                        l.insert(s.idx + 1, c);
                        ed.sel = Some(Sel { path: s.path.clone(), idx: s.idx + 1 });
                    }
                }
            }
            Op::Move(s, d) => {
                if let Some(l) = list_mut(&mut list, &s.path) {
                    let j = s.idx as i32 + d;
                    if s.idx < l.len() && j >= 0 && (j as usize) < l.len() {
                        l.swap(s.idx, j as usize);
                        ed.sel = Some(Sel { path: s.path.clone(), idx: j as usize });
                    }
                }
            }
            Op::ToggleDisable(s) => {
                if let Some(Action::Do(c)) = list_mut(&mut list, &s.path).and_then(|l| l.get_mut(s.idx)) {
                    c.disabled = !c.disabled;
                }
            }
        }
    }
    if let Some((category, sel)) = create_source {
        let file = crate::editor::code::custom::new_file(&editor.project, &category);
        if let Some(Action::Do(call)) = list_mut(&mut list, &sel.path).and_then(|l| l.get_mut(sel.idx)) { call.params.insert("name".into(), file.name.clone()); }
        editor.project.scope().custom_code.push(file);
        open_source = Some(editor.project.custom_code.len() - 1);
    }
    if let Some(block) = block_meta {
        if let Some(saved) = editor.project.scope().action_blocks.iter_mut().find(|b| b.id == block.id) {
            saved.name = block.name;
            saved.description = block.description;
            saved.params = block.params;
        }
    }
    if let Some((name, sel)) = create_block {
        let mut name = if name.trim().is_empty() { "newActionBlock".to_string() } else { ident(&name) };
        let base = name.clone();
        let mut n = 1;
        while editor.project.action_blocks.iter().any(|b| b.name == name) { n += 1; name = format!("{base}{n}"); }
        if let Some(Action::Do(call)) = list_mut(&mut list, &sel.path).and_then(|l| l.get_mut(sel.idx)) { call.params.insert("name".into(), name.clone()); }
        let id = crate::core::model::new_id();
        editor.project.scope().action_blocks.push(crate::core::model::ActionBlock { id, name, ..Default::default() });
        open_block = Some(id);
    }
    if list != original {
        store(editor, &ed, list);
    }
    if let Some(id) = open_block {
        editor.flow_editor = Some(FlowEditor::new(FlowTarget::Block(id), Trigger::OnTap));
        return;
    }
    if let Some(idx) = open_source {
        schema.code_sel = idx;
        schema.code_tab = 0;
        schema.code_return = Some(ed);
        editor.left = LeftTab::CustomCode;
        return;
    }
    if let Some(t) = switch_trigger {
        ed.trigger = t;
        ed.sel = None;
        ed.picking = None;
        ed.fit = true;
    }
    if !close && !ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        editor.flow_editor = Some(ed);
    }
}

/// An action block's settings in the flow editor's left column.
fn block_settings(ui: &mut Ui, block: &mut crate::core::model::ActionBlock) {
    use crate::core::model::{VarType, Variable};
    egui::ScrollArea::vertical().id_salt("block-settings").auto_shrink([false, false]).show(ui, |ui| {
        ui.label(RichText::new("Action Block Name (Required)").color(MUTED).size(12.0));
        let mut name = block.name.clone();
        if ui.add(egui::TextEdit::singleline(&mut name).desired_width(180.0)).changed() && !ident(&name).is_empty() { block.name = ident(&name); }
        ui.label(RichText::new("Action Block Description (Optional)").color(MUTED).size(12.0));
        ui.add(egui::TextEdit::multiline(&mut block.description).desired_rows(2).desired_width(180.0));
        ui.add_space(8.0);
        ui.label(RichText::new("Define parameters that can be used in variables within this action block.").color(MUTED).size(11.5));
        let mut remove = None;
        for (i, v) in block.params.iter_mut().enumerate() {
            ui.push_id(("block-param", i), |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("Action Block Parameter {}", i + 1)).size(12.0).strong());
                    if ui.small_button("✕").clicked() { remove = Some(i); }
                });
                ui.add(egui::TextEdit::singleline(&mut v.name).hint_text("Parameter Name").desired_width(180.0));
                egui::ComboBox::from_id_salt("type").width(180.0).selected_text(v.ty.label()).show_ui(ui, |ui| {
                    for ty in VarType::ALL { ui.selectable_value(&mut v.ty, ty, ty.label()); }
                });
                ui.horizontal(|ui| {
                    ui.checkbox(&mut v.is_list, "Is List");
                    let mut nullable = !v.required;
                    if ui.checkbox(&mut nullable, "Nullable").changed() { v.required = !nullable; }
                });
            });
        }
        if let Some(i) = remove { block.params.remove(i); }
        if ui.button("+ Add Parameter").clicked() {
            let mut v = Variable::new(&format!("param{}", block.params.len() + 1), VarType::String, "");
            v.required = false;
            block.params.push(v);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page's On Phone Shake and On Shortcut Press keep no actions: they showed On Page Load's (VocoStar's
    /// UserLibrary, evidence/vocostar-panels-20261120/pairs/02), and editing them replaced it.
    #[test]
    fn page_triggers_other_than_load_and_dispose_hold_no_actions() {
        let ctx = egui::Context::default();
        let mut app = crate::studio::FlowApp::for_test_sample(&ctx);
        let mut project = Project::blank("Page triggers");
        project.pages[0].on_load = vec![Action::NavigateBack];
        project.pages[0].on_dispose = vec![Action::NavigateBack, Action::NavigateBack];
        let page = project.pages[0].id;
        app.open_project(project, None);
        let count = |app: &crate::studio::FlowApp, t: Trigger| action_count(&load(app, &FlowEditor::new(FlowTarget::PageLoad(page), t)).unwrap_or_default());
        assert_eq!((count(&app, PAGE_LOAD), count(&app, PAGE_DISPOSE)), (1, 2));
        for t in [Trigger::OnLongPress, Trigger::OnChanged] {
            assert_eq!(count(&app, t), 0, "{t:?}");
            store(&mut app, &FlowEditor::new(FlowTarget::PageLoad(page), t), vec![]);
        }
        assert_eq!((count(&app, PAGE_LOAD), count(&app, PAGE_DISPOSE)), (1, 2));
    }

    /// A Conditional whose check has no value yet (a warning in the diagnostics, the export goes on) was written
    /// `null > 3`, which doesn't compile, or `null == true`, an analyzer warning (golden/project/tiny.json). It is now
    /// what the preview gives for it, as a constant the analyzer takes.
    #[test]
    fn a_check_with_no_value_exports_the_previews_result_as_dart_that_compiles() {
        let p = Project::blank("Unset");
        let cond = |op: CondOp, right: &str| Condition { left: String::new(), op, right: right.into(), ..Default::default() };
        assert_eq!(cond_dart(&cond(CondOp::IsTrue, ""), &p), "(null as bool?) == true /* check with no value */");
        assert_eq!(cond_dart(&cond(CondOp::Greater, "3"), &p), "(null as bool?) == true /* check with no value */");
        assert_eq!(cond_dart(&cond(CondOp::IsFalse, ""), &p), "(null as bool?) != true /* check with no value */");
        assert_eq!(cond_dart(&cond(CondOp::IsEmpty, ""), &p), "(null as bool?) != true /* check with no value */");
        let rt = crate::render::Runtime::default();
        for op in [CondOp::Equal, CondOp::Greater, CondOp::Less, CondOp::IsTrue, CondOp::IsFalse, CondOp::IsSet, CondOp::IsEmpty, CondOp::Contains] {
            let c = cond(op, "3");
            assert_eq!(cond_dart(&c, &p).contains("!= true"), eval(&c, &rt), "{op:?}");
        }
    }

    /// The project of the list operations' tests, also exported for T2 (`list_operations_t2_project`): app state lists
    /// of strings (persisted) and integers, a page with one button per operation, each in the short form and as a
    /// catalogue call, and a reorderable list whose On Reorder moves an item.
    pub(crate) fn list_operations_project() -> Project {
        let mut p = Project::blank("List ops");
        let mut items = Variable::new("items", VarType::String, "[\"Milk\",\"Eggs\"]");
        items.is_list = true;
        items.persisted = true;
        let mut ids = Variable::new("ids", VarType::Integer, "[1,2,3]");
        ids.is_list = true;
        p.app_state = vec![items, ids, Variable::new("newItem", VarType::String, "Bread"), Variable::new("position", VarType::Integer, "1")];
        let ops = [
            (StateOp::AddToList, "{{newItem}}", ""),
            (StateOp::RemoveFromList, "Milk", ""),
            (StateOp::RemoveAtIndex, "", "0"),
            (StateOp::InsertAtIndex, "Jam {{newItem}}", "{{position}}"),
            (StateOp::SetAtIndex, "Butter", "1"),
            (StateOp::ClearList, "", ""),
        ];
        for (op, value, index) in ops {
            let short = Action::UpdateAppState { variable: "items".into(), op, value: value.into(), index: index.into() };
            let mut call = to_call(&short).unwrap();
            call.params.insert("variable".into(), "ids".into());
            if !value.is_empty() {
                call.params.insert("value".into(), if op == StateOp::AddToList { "{{position}}" } else { "7" }.into());
            }
            let button = Node::new(Kind::Button).with(|b| *b.text_mut() = op.label().into()).on_tap(short);
            let mut other = Node::new(Kind::Button).with(|b| *b.text_mut() = format!("{} (ids)", op.label()));
            other.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::Do(call)] });
            p.pages[0].root.children.extend([button, other]);
        }
        let mut list = Node::new(Kind::ListView);
        list.props.list_view_mut().reorderable = true;
        list.children.push(Node::new(Kind::Text));
        list.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: "item".into(), value: Some(crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "ids")), max_items: 0 });
        list.flows.push(ActionFlow { trigger: Trigger::OnReorder, actions: vec![
            Action::UpdateAppState { variable: "position".into(), op: StateOp::Set, value: "{{reorderableOldIndex}}".into(), index: String::new() },
            Action::UpdateAppState { variable: "ids".into(), op: StateOp::RemoveAtIndex, value: String::new(), index: "{{reorderableOldIndex}}".into() },
            Action::UpdateAppState { variable: "ids".into(), op: StateOp::InsertAtIndex, value: "{{position}}".into(), index: "{{reorderableNewIndex}}".into() },
        ] });
        list.props.height_mode = SizeMode::Fixed;
        list.props.height = 300.0;
        p.pages[0].root.children.push(list);
        p
    }

    /// The operation menu of Update App State is the model's: the five it had, then the list ones.
    #[test]
    fn app_state_operations_are_the_model_s() {
        assert_eq!(APP_OPS, StateOp::ALL.map(StateOp::label));
        for op in StateOp::ALL {
            assert_eq!(op_of(op.label()), op);
        }
    }

    /// Each list operation exports as the list copied, changed and assigned back (in the short form and as a catalogue
    /// call alike); the operations that were there read and write as before (no index saved).
    #[test]
    fn list_operations_export_and_save() {
        let p = list_operations_project();
        let code = crate::export::codegen::page_file(&p, &p.pages[0]).text;
        for line in [
            "appState.items = appState.items.toList()..add(appState.newItem);",
            "appState.items = appState.items.toList()..remove('Milk');",
            "appState.items = appState.items.toList()..removeAt(0);",
            "appState.items = appState.items.toList()..insert(appState.position, 'Jam ${appState.newItem}');",
            "appState.items = appState.items.toList()..[1] = 'Butter';",
            "appState.items = [];",
            "appState.ids = appState.ids.toList()..add(appState.position);",
            "appState.ids = appState.ids.toList()..remove(7);",
            "appState.ids = appState.ids.toList()..insert(appState.position, 7);",
            "appState.ids = appState.ids.toList()..[1] = 7;",
            "appState.ids = [];",
            "appState.ids = appState.ids.toList()..removeAt(reorderableOldIndex);",
            "appState.ids = appState.ids.toList()..insert(reorderableNewIndex, appState.position);",
        ] {
            assert!(code.contains(line), "missing {line}\n{code}");
        }
        // The page is rebuilt by the values it selects (lot 4i): no `safeSetState(() {})` after an update.
        assert_eq!(code.matches("safeSetState(() {});").count(), 0);
        // No problem in the project made of them.
        let issues: Vec<String> = p.pages[0].root.children.iter().flat_map(|n| &n.flows).flat_map(|f| &f.actions).flat_map(|a| problems(a, &p)).collect();
        assert!(issues.is_empty(), "{issues:?}");
        // Saved: the index only where there is one; an action saved before reads the same and is written the same.
        let old = r#"{"UpdateAppState":{"variable":"count","op":"Increment","value":"1"}}"#;
        let a: Action = serde_json::from_str(old).unwrap();
        assert_eq!(serde_json::to_string(&a).unwrap(), old);
        assert_eq!(to_call(&a).unwrap().params.len(), 3);
        let at = Action::UpdateAppState { variable: "items".into(), op: StateOp::InsertAtIndex, value: "x".into(), index: "2".into() };
        assert_eq!(serde_json::to_string(&at).unwrap(), r#"{"UpdateAppState":{"variable":"items","op":"InsertAtIndex","value":"x","index":"2"}}"#);
        assert_eq!(to_legacy(&to_call(&at).unwrap()), Some(at));
    }

    /// The project's diagnostics: a list operation on a variable that isn't a list, an operation at an index without one.
    #[test]
    fn list_operations_say_what_they_miss() {
        let p = list_operations_project();
        let on = |variable: &str, op: StateOp, index: &str| problems(&Action::Do(to_call(&Action::UpdateAppState { variable: variable.into(), op, value: "x".into(), index: index.into() }).unwrap()), &p);
        assert_eq!(on("newItem", StateOp::AddToList, ""), ["Update App State: Add to List needs a list variable, and \"newItem\" isn't one"]);
        assert_eq!(on("items", StateOp::RemoveAtIndex, ""), ["Update App State: Remove from Index needs an index"]);
        assert!(on("items", StateOp::RemoveAtIndex, "0").is_empty() && on("newItem", StateOp::Set, "").is_empty());
        // Exported, the wrong variable is a comment rather than code that doesn't compile.
        assert_eq!(crate::export::codegen::list_update_dart(&p, "newItem", StateOp::AddToList, "x", ""), "// Update App State: Add to List needs a list variable");
    }

    /// In the preview, each operation changes the list as the app will.
    #[test]
    fn list_operations_run_in_the_preview() {
        let s = |cur: &str, op, value: &str, index: &str| list_update(cur, VarType::String, op, value, index);
        assert_eq!(s(r#"["a"]"#, StateOp::AddToList, "b", ""), r#"["a","b"]"#);
        assert_eq!(s(r#"["a","b","a"]"#, StateOp::RemoveFromList, "a", ""), r#"["b","a"]"#);
        assert_eq!(s(r#"["a","b"]"#, StateOp::RemoveAtIndex, "", "0"), r#"["b"]"#);
        assert_eq!(s(r#"["a","b"]"#, StateOp::InsertAtIndex, "c", "1"), r#"["a","c","b"]"#);
        assert_eq!(s(r#"["a","b"]"#, StateOp::SetAtIndex, "c", "1"), r#"["a","c"]"#);
        assert_eq!(s(r#"["a","b"]"#, StateOp::ClearList, "", ""), "[]");
        // Out of range: nothing happens; numbers stay numbers.
        assert_eq!(s(r#"["a"]"#, StateOp::RemoveAtIndex, "", "5"), r#"["a"]"#);
        assert_eq!(list_update("[1,2]", VarType::Integer, StateOp::AddToList, "3", ""), "[1,2,3]");
    }

    /// T2 for the list operations: `FULLAPP_T2_OUT=<file.json> cargo test list_operations_t2_project -- --ignored`
    /// writes their project, to export and analyze with Flutter.
    #[test]
    #[ignore = "writes a project for flutter analyze (FULLAPP_T2_OUT)"]
    fn list_operations_t2_project() {
        let out = std::env::var("FULLAPP_T2_OUT").expect("FULLAPP_T2_OUT=<file.json>");
        std::fs::write(out, crate::core::model::project_to_json(&list_operations_project())).unwrap();
    }

    #[test]
    fn added_actions_export_the_original_generator_shapes() {
        let project = Project::blank("Generator shapes");
        let lines = |id: &str, params: &[(&str, &str)]| {
            let mut c = new_call(def(id).unwrap());
            for (k, v) in params { c.params.insert((*k).into(), (*v).into()); }
            dart_lines(&c, &crate::export::codegen::Gen::new(&project)).join("\n")
        };
        assert!(lines("call_number", &[("number", "+331")]).starts_with("await launchUrl(Uri(scheme: 'tel', path: "));
        assert!(lines("send_email", &[]).contains("scheme: 'mailto'") && lines("send_email", &[]).contains(".join('&')"));
        assert!(lines("send_sms", &[]).starts_with("if (isiOS) {"));
        assert!(lines("scan_barcode", &[("mode", "Barcode")]).contains("FlutterBarcodeScanner.scanBarcode('#C62828', 'Cancel', true, ScanMode.BARCODE,)"));
        assert!(lines("biometric_verification", &[("biometric_only", "true")]).contains("AuthenticationOptions(biometricOnly: true)"));
        assert!(lines("play_sound", &[("audio", "ding.mp3"), ("volume", "0.5")]).contains("soundPlayer!.setVolume(0.5);\nsoundPlayer!.setAsset('assets/audios/ding.mp3')"));
        assert_eq!(lines("stop_sound", &[]), "soundPlayer?.stop();");
        assert_eq!(lines("clear_signatures", &[("widget", "7")]), "safeSetState(() { _signatures['7']?.clear(); });");
        // Upload Signature of a signature that doesn't exist writes nothing (the original reports it as an error); its
        // code with one is crate::action::online's tests'.
        assert_eq!(lines("upload_signature", &[("widget", "7")]), "");
        let mut clear = new_call(def("clear_signatures").unwrap());
        assert_eq!(problems(&Action::Do(clear.clone()), &project), vec!["{owner} has a Clear Signatures action but no signature fields have been selected.".to_string()]);
        clear.params.insert("widget".into(), "424242".into());
        assert!(problems(&Action::Do(clear), &project)[0].starts_with("Clear Signatures action for {owner} is trying to clear"));
        let mut sig = Node::new(Kind::Signature);
        assert_eq!(crate::core::model::signature_pen_width(&sig.props), 2.0);
        *sig.props.pen_stroke_width_mut() = 3.5;
        assert_eq!(crate::core::model::signature_pen_width(&sig.props), 3.5);
        assert!(lines("start_periodic_action", &[("start_immediately", "false")]).contains("InstantTimer.periodic(duration: Duration(milliseconds: 1000)") );
        assert!(lines("start_periodic_action", &[("start_immediately", "false")]).contains("startImmediately: false,"));
    }

    #[test]
    fn app_events_export_the_original_generator_shapes() {
        let mut project = Project::blank("Events");
        project.app_events.push(crate::editor::data::schema::AppEvent { name: "refresh list".into(), scope: "LOCAL".into(), ..Default::default() });
        project.app_events.push(crate::editor::data::schema::AppEvent { name: "ping".into(), scope: "GLOBAL".into(), handler: "onPing".into(), ..Default::default() });
        let lines = |id: &str, params: &[(&str, &str)]| {
            let mut c = new_call(def(id).unwrap());
            for (k, v) in params { c.params.insert((*k).into(), (*v).into()); }
            dart_lines(&c, &crate::export::codegen::Gen::new(&project)).join("\n")
        };
        assert!(lines("trigger_app_event", &[("event", "ping")]).starts_with("AppEventService.instance.triggerAppEvent(Ping(timestamp: DateTime.now(), waitForCompletion: true,)"));
        assert_eq!(lines("trigger_app_event", &[("event", "missing")]), "");
        let add = lines("add_local_app_event_handler", &[("event", "refresh list"), ("block", "reload")]);
        assert!(add.contains("AppEventService.instance.localEventsStream.where((event) => event is RefreshList).cast<RefreshList>().listen((RefreshList event) async { await action_blocks.reload(context,); })"));
        assert_eq!(lines("cancel_local_app_event_handler", &[("event", "refresh list")]), "_eventSubscriptions['RefreshList']?.cancel();");
        let events = crate::export::codegen::all_files(&project).into_iter().find(|f| f.path == "lib/app_events/app_events.dart").unwrap().text;
        assert!(events.contains("class RefreshList extends AppEvent") && events.contains("scope: AppEventScope.LOCAL"));
        assert!(events.contains("case Ping():\n      await action_blocks.onPing(context,);"));
        let blocks = crate::export::codegen::all_files(&project).into_iter().find(|f| f.path == "lib/actions/action_blocks.dart").unwrap().text;
        assert!(blocks.contains("Future onPing(BuildContext context, {dynamic data})"));
    }

    #[test]
    fn clear_query_cache_follows_the_original_generator() {
        let mut project = Project::blank("Cache");
        let mut query = crate::editor::property::inspector::BackendQuery::default();
        query.cache.enabled = true;
        query.cache.name = "items".into();
        let expected = format!("{:?}:{}:items", query.kind, query.source);
        project.pages[0].root.inspector.backend = Some(query);
        let mut c = new_call(def("clear_query_cache").unwrap());
        assert_eq!(problems(&Action::Do(c.clone()), &project), vec!["Clear query cache action called on a non-existent or inaccessible query.".to_string()]);
        assert!(dart_lines(&c, &crate::export::codegen::Gen::new(&project)).is_empty());
        c.params.insert("query".into(), "items".into());
        assert!(problems(&Action::Do(c.clone()), &project).is_empty());
        assert_eq!(dart_lines(&c, &crate::export::codegen::Gen::new(&project)), vec![format!("clearQueryCacheNamed('{expected}');")]);
        c.params.insert("key".into(), "user42".into());
        assert_eq!(dart_lines(&c, &crate::export::codegen::Gen::new(&project)), vec![format!("clearQueryCacheNamed('{expected}', uniqueKey: 'user42');")]);
    }

    /// T2 fixture (PLAN_PARITE.md): a project whose page runs every catalogue action, exported
    /// to target/test-scratch/all-actions-export for `flutter pub get` and `dart analyze`.
    #[test]
    fn export_every_action_fixture() {
        let mut project = Project::blank("All Actions");
        project.data_types.push(DataType { name: "Cart".into(), fields: vec![], folder: String::new() });
        project.app_events.push(crate::editor::data::schema::AppEvent { name: "refresh".into(), scope: "LOCAL".into(), data_type: "Cart".into(), nullable: true, description: "Reload the list".into(), ..Default::default() });
        project.app_events.push(crate::editor::data::schema::AppEvent { name: "ping".into(), scope: "GLOBAL".into(), handler: "onPing".into(), data_type: "Cart".into(), nullable: false, ..Default::default() });
        let signature = Node::new(Kind::Signature);
        let signature_id = signature.id.to_string();
        let mut query = crate::editor::property::inspector::BackendQuery::default();
        query.cache.enabled = true;
        query.cache.name = "items".into();
        query.source = "items".into();
        project.collections.push(DataType { name: "items".into(), fields: vec![], folder: String::new() });
        project.pages[0].root.inspector.backend = Some(query);
        project.pages[0].root.children.push(signature);
        // Phase B widgets also go through T2.
        let mut row_flex = Node::new(Kind::Flex);
        *row_flex.props.flex_horizontal_mut() = true;
        row_flex.children.push(Node::new(Kind::Text));
        row_flex.children.push(Node::new(Kind::Text));
        *row_flex.props.spacing_mut() = 8.0;
        project.pages[0].root.children.push(row_flex);
        let mut column_flex = Node::new(Kind::Flex);
        column_flex.children.push(Node::new(Kind::Text));
        project.pages[0].root.children.push(column_flex);
        // Icon picker sources: Font Awesome (solid and regular), a custom font and a toggle.
        for icon in ["fa:house", "fa:addressBook", "custom:MyIcons:e800:rocket"] {
            let mut node = Node::new(Kind::Icon);
            *node.props.icon_mut() = icon.into();
            project.pages[0].root.children.push(node);
        }
        let mut toggle = Node::new(Kind::ToggleIcon);
        *toggle.props.icon_mut() = "fa:star".into();
        project.pages[0].root.children.push(toggle);
        let mut button = Node::new(Kind::Button);
        *button.props.icon_mut() = "fa:solidStar".into();
        button.props.button_mut().icon_trailing = true;
        project.pages[0].root.children.push(button);
        // Row / Column start and end spacing, Main Axis Size, TextField decoration, ChoiceChips
        // looks, the AppBar's heights and an Empty List Widget (captures of 13 November 2026).
        let mut row = Node::new(Kind::Row);
        *row.props.spacing_mut() = 8.0;
        row.props.list_view_mut().apply_to_start_end = true;
        crate::widget::field::write(&mut row.props, "mainAxisSize", crate::core::bindings::Input::literal(VarType::String, "min"));
        row.children.push(Node::new(Kind::Text));
        project.pages[0].root.children.push(row);
        let mut column = Node::new(Kind::Column);
        column.props.list_view_mut().start_spacing = Some(4.0);
        column.props.list_view_mut().end_spacing = Some(12.0);
        column.children.push(Node::new(Kind::Text));
        project.pages[0].root.children.push(column);
        let mut field = Node::new(Kind::TextField);
        *field.props.text_field_mut() = crate::core::model::TextFieldExtras { initial_value: "Marie".into(), align_label_with_hint: true, border_type: "Underline".into(), not_filled: true,
            focus_border_color: ColorRef::theme("Primary"), error_border_color: ColorRef::theme("Error"), hover_color: ColorRef::theme("Alternate"), content_padding: [12.0, 8.0, 12.0, 8.0], dense: true };
        *field.props.text_align_mut() = crate::core::model::TextAlignment::Center;
        field.props.button_mut().letter_spacing = 0.5;
        project.pages[0].root.children.push(field);
        let mut chips = Node::new(Kind::ChoiceChips);
        chips.props.chips_mut().multiselect = true;
        chips.props.chips_mut().initial_option = chips.props.options().first().cloned().unwrap_or_default();
        chips.props.chips_mut().alignment = "Center".into();
        chips.props.chips_mut().selected.icon_size = Some(18.0);
        project.pages[0].root.children.push(chips);
        if let Some(bar) = project.pages[0].app_bar.as_mut() { bar.appbar_height = Some(72.0); bar.toolbar_height = Some(60.0); bar.back_button = true; bar.button_color = ColorRef::theme("Primary Text"); }
        let empty = crate::core::model::Component { id: crate::core::model::new_id(), name: "EmptyState".into(), root: Node::new(Kind::Column) };
        let empty_id = empty.id;
        project.components.push(empty);
        let mut names = crate::core::model::Variable::new("names", VarType::String, "[\"A\",\"B\"]");
        names.is_list = true;
        project.app_state.push(names);
        let mut list = Node::new(Kind::ListView);
        list.children.push(Node::new(Kind::Text));
        let mut value = crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "names");
        value.ty = Some(VarType::String);
        list.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: "name".into(), value: Some(value), max_items: 0 });
        list.props.list_view_mut().show_empty = true;
        list.props.list_view_mut().empty_component = empty_id;
        list.props.list_view_mut().empty_center = true;
        list.props.height = 200.0;
        list.props.height_mode = SizeMode::Fixed;
        project.pages[0].root.children.push(list);
        // The widgets captured on the test page ModulesTest, with their settings changed.
        let mut image = Node::new(Kind::Image);
        *image.props.image_path_mut() = "https://picsum.photos/seed/818/600".into();
        *image.props.image_fit_mut() = crate::core::model::ImageFit::ScaleDown;
        image.props.form_mut().cached = true;
        image.props.form_mut().hero = true;
        image.props.form_mut().expandable = true;
        image.props.form_mut().error_image = true;
        image.props.form_mut().image_align = crate::core::model::Align9 { x: -1, y: 1 };
        project.pages[0].root.children.push(image);
        let mut icon_button = Node::new(Kind::IconButton);
        *icon_button.props.border_color_mut() = ColorRef::theme("Alternate");
        *icon_button.props.border_width_mut() = 1.0;
        icon_button.props.form_mut().loading = true;
        icon_button.props.button_mut().hover_style = true;
        icon_button.props.button_mut().hover_color = ColorRef::theme("Accent 1");
        project.pages[0].root.children.push(icon_button);
        let mut divider = Node::new(Kind::Divider);
        divider.props.form_mut().indent = Some(8.0);
        divider.props.form_mut().end_indent = Some(8.0);
        divider.props.form_mut().line_width = Some(120.0);
        project.pages[0].root.children.push(divider);
        let mut progress = Node::new(Kind::ProgressBar);
        progress.props.form_mut().start_angle = Some(90.0);
        project.pages[0].root.children.push(progress);
        let mut checkbox = Node::new(Kind::Checkbox);
        checkbox.props.form_mut().circular_check = true;
        checkbox.props.form_mut().density = "Standard".into();
        project.pages[0].root.children.push(checkbox);
        project.pages[0].root.children.push(Node::new(Kind::Switch));
        let mut slider = Node::new(Kind::Slider);
        slider.props.form_mut().step = Some(1.0);
        slider.props.form_mut().show_value = true;
        project.pages[0].root.children.push(slider);
        let mut dropdown = Node::new(Kind::DropDown);
        dropdown.props.form_mut().initial_option = "Option 1".into();
        dropdown.props.form_mut().disabled = true;
        project.pages[0].root.children.push(dropdown);
        let mut radio = Node::new(Kind::RadioButton);
        radio.props.form_mut().initial_option = "Option 2".into();
        project.pages[0].root.children.push(radio);
        for kind in [Kind::RatingBar, Kind::CountController, Kind::Badge, Kind::Timer, Kind::ToggleIcon, Kind::ListTile, Kind::CheckboxListTile, Kind::SwitchListTile] {
            let mut node = Node::new(kind);
            node.props.form_mut().vertical = true;
            node.props.form_mut().count_min = Some(0.0);
            node.props.form_mut().count_up = true;
            node.props.form_mut().timer_format = "HH:mm:ss".into();
            node.props.form_mut().off_icon = "star_border".into();
            node.props.button_mut().letter_spacing = 1.0;
            project.pages[0].root.children.push(node);
        }
        let mut wrap = Node::new(Kind::Wrap);
        wrap.props.form_mut().wrap_alignment = "Space Between".into();
        wrap.props.form_mut().clip = "Anti Alias".into();
        wrap.props.form_mut().vertical_up = true;
        wrap.children.push(Node::new(Kind::Text));
        project.pages[0].root.children.push(wrap);
        let mut grid = Node::new(Kind::GridView);
        grid.props.form_mut().main_spacing = Some(4.0);
        grid.props.list_view_mut().start_spacing = Some(8.0);
        grid.children.push(Node::new(Kind::Text));
        project.pages[0].root.children.push(grid);
        let mut blur = Node::new(Kind::Blur);
        blur.props.form_mut().sigma_y = Some(3.0);
        blur.children.push(Node::new(Kind::Text));
        project.pages[0].root.children.push(blur);
        let mut tip = Node::new(Kind::Tooltip);
        tip.props.form_mut().tooltip_trigger = "Long Press".into();
        tip.children.push(Node::new(Kind::Text));
        project.pages[0].root.children.push(tip);
        let mut markdown = Node::new(Kind::Markdown);
        markdown.props.form_mut().selectable = true;
        project.pages[0].root.children.push(markdown);
        // The specialised widgets (widget_specs.rs) with some settings changed.
        let specs: &[(Kind, &[(&str, &str)])] = &[
            (Kind::PinCode, &[("animation", "Fade"), ("curve", "Ease In"), ("duration", "300"), ("background", "Accent 1"), ("error_w", "1"), ("cursor_color", "Primary")]),
            (Kind::CheckboxGroup, &[("initial", "Option 1"), ("item_pad", "4,0,4,0")]),
            (Kind::CreditCardForm, &[("border_type", "Underline"), ("border", "Alternate")]),
            (Kind::Calendar, &[("selection", "Date Range"), ("monday", "true"), ("initial", "2026-11-13"), ("week_numbers", "true"), ("booked", "2026-11-20\n2026-11-21")]),
            (Kind::LanguageSelector, &[("items", "Secondary Background"), ("icon", "Primary"), ("hide_flags", "false"), ("gap", "6")]),
            (Kind::AudioPlayer, &[("title", "Sample")]),
            (Kind::VideoPlayer, &[("aspect", "1.78"), ("speed", "true")]),
            (Kind::YoutubePlayer, &[("mute", "true")]),
            (Kind::MediaDisplay, &[("path", "https://assets.mixkit.co/videos/529/529-720.mp4")]),
            (Kind::PdfViewer, &[("horizontal", "true"), ("custom_proxy", "true"), ("proxy_url", "https://proxy.example/?url=")]),
            (Kind::WebView, &[("html_on", "true"), ("html", "<p>Hi</p>"), ("vertical", "true")]),
            (Kind::GoogleMap, &[("map_style", "Dark"), ("map_type", "Hybrid"), ("gestures", "true"), ("compass", "true"), ("markers", "Multiple"), ("marker_type", "LatLng"), ("marker_latlngs", "13.1, -59.6\n13.2, -59.7"), ("marker_color", "Azure")]),
            (Kind::PdfViewer, &[("path", "https://example.com/sample.pdf")]),
            (Kind::StaticMap, &[("key", "pk.test"), ("marker_color", "Primary")]),
            (Kind::PlacePicker, &[("elevation", "2")]),
            (Kind::Barcode, &[("dims", "1D Barcode"), ("show_text", "true")]),
            (Kind::Chart, &[("dots", "true"), ("dashed", "true"), ("grid", "true")]),
            (Kind::Expandable, &[("initial", "true"), ("background", "Alternate")]),
            (Kind::RiveAnimation, &[("animations", "Intro, Main Loop")]),
            (Kind::LottieAnimation, &[("auto", "true"), ("frame_rate", "30")]),
            (Kind::SwipeableStack, &[("loop", "true"), ("direction", "Horizontal")]),
            (Kind::Draggable, &[("type", "Integer"), ("value", "7")]),
            (Kind::MouseRegion, &[("cursor", "Grab"), ("opaque", "true")]),
            (Kind::FlippableCard, &[("direction", "Vertical")]),
            (Kind::Transform, &[("type", "Rotate"), ("rotate", "15"), ("animate", "true")]),
            (Kind::Tooltip, &[("wait", "200"), ("show", "1500"), ("focus", "true")]),
            (Kind::RadioButton, &[("axis", "Horizontal"), ("position", "Right"), ("spacing", "8")]),
            (Kind::DropDown, &[("multi", "true")]),
            (Kind::TextField, &[("label.custom", "true"), ("label.size", "12"), ("error.custom", "true")]),
        ];
        for (kind, values) in specs {
            let mut node = Node::new(*kind);
            for (key, value) in values.iter() { node.props.spec.insert(key.to_string(), value.to_string()); }
            if matches!(kind, Kind::Expandable | Kind::Transform | Kind::MouseRegion | Kind::Draggable | Kind::Tooltip) && node.children.is_empty() { node.children.push(Node::new(Kind::Text)); }
            project.pages[0].root.children.push(node);
        }
        let mut search = Node::new(Kind::DropDown);
        search.props.spec.insert("search".into(), "true".into());
        project.pages[0].root.children.push(search);
        // Switches and checkboxes with "… Disable Options" (round13): an App State condition and
        // disabled colours; list tiles with padding, corners, Dense, Leading and title styles.
        project.app_state.push(crate::core::model::Variable::new("formLocked", crate::core::model::VarType::Boolean, "false"));
        for kind in [Kind::Switch, Kind::Checkbox, Kind::SwitchListTile, Kind::CheckboxListTile] {
            let mut node = Node::new(kind);
            let mut locked = crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "formLocked");
            locked.ty = Some(crate::core::model::VarType::Boolean);
            node.props.bindings.insert("disabled".into(), locked);
            node.props.form_mut().disable_options = true;
            node.props.form_mut().disabled_colors = [crate::core::model::ColorRef::theme("Alternate"), crate::core::model::ColorRef::theme("Secondary Text"), crate::core::model::ColorRef::None, crate::core::model::ColorRef::theme("Accent 1")];
            node.props.list_tile_mut().leading = true;
            node.props.list_tile_mut().dense = true;
            node.props.list_tile_mut().radius = Some([8.0, 8.0, 0.0, 0.0]);
            node.props.list_tile_mut().title.weight = 700;
            node.props.list_tile_mut().title.italic = true;
            node.props.list_tile_mut().subtitle.overflow = Some(crate::core::model::TextOverflowMode::Ellipsis);
            node.props.list_tile_mut().subtitle.align = crate::core::model::TextAlignment::Center;
            project.pages[0].root.children.push(node);
        }
        // Button Disable Options (condition, colours) and Hover Style (border, elevation); an
        // Android (Material) slider and switch (Platform Type).
        let mut guarded = Node::new(Kind::Button);
        let mut locked = crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "formLocked");
        locked.ty = Some(crate::core::model::VarType::Boolean);
        guarded.props.bindings.insert("disabled".into(), locked);
        guarded.props.button_mut().disable_options = true;
        guarded.props.button_mut().disabled_color = crate::core::model::ColorRef::theme("Alternate");
        guarded.props.button_mut().hover_style = true;
        guarded.props.button_mut().hover_border_color = crate::core::model::ColorRef::theme("Primary");
        guarded.props.button_mut().hover_elevation = Some(3.0);
        project.pages[0].root.children.push(guarded);
        for kind in [Kind::Slider, Kind::Switch, Kind::SwitchListTile] {
            let mut node = Node::new(kind);
            node.props.form_mut().platform_android = true;
            project.pages[0].root.children.push(node);
        }
        // Theme › Scrollbar exported as ScrollbarThemeData.
        crate::core::project_setting::theme::SCROLLBAR_THUMB.set(&mut project, "Primary");
        crate::core::project_setting::theme::SCROLLBAR_THICKNESS.set(&mut project, "6");
        crate::core::project_setting::theme::SCROLLBAR_ALWAYS.set(&mut project, true);
        let mut styled_tabs = Node::new(Kind::TabBar);
        styled_tabs.props.tab_bar_mut().unselected_size = 14.0;
        styled_tabs.props.tab_bar_mut().unselected_weight = 400;
        styled_tabs.props.tab_bar_mut().unselected_shadows = vec![[1.0, 1.0, 2.0]];
        *styled_tabs.props.font_size_mut() = 16.0;
        styled_tabs.props.tab_bar_mut().padding = [4.0; 4];
        project.pages[0].root.children.push(styled_tabs);
        // Tab Bars: indicator style with an icon and a tappable tab, and a toggle-button
        // style placed under its pages.
        let mut tabs = Node::new(Kind::TabBar);
        *tabs.children[0].props.icon_mut() = "home".into();
        *tabs.children[2].props.icon_mut() = "star".into();
        *tabs.children[2].props.icon_inline_mut() = true;
        tabs.children[4] = tabs.children[4].clone().on_tap(Action::ShowSnackBar { message: "third".into(), millis: 4000 });
        tabs.props.height_mode = crate::core::model::SizeMode::Fixed;
        tabs.props.height = 300.0;
        project.pages[0].root.children.push(tabs);
        let mut toggle_tabs = Node::new(Kind::TabBar);
        toggle_tabs.props.tab_bar_mut().style = crate::core::model::TabBarStyle::ToggleButton;
        toggle_tabs.props.tab_bar_mut().at_bottom = true;
        toggle_tabs.props.tab_bar_mut().prevent_swipe = true;
        toggle_tabs.props.tab_bar_mut().scrollable = true;
        toggle_tabs.props.tab_bar_mut().keep_alive = true;
        project.pages[0].root.children.push(toggle_tabs);
        // Scrollable Column (not primary, bouncing, intrinsic width), Row and Flex.
        let mut scroll_column = Node::new(Kind::Column);
        scroll_column.props.scroll_mut().scrollable = true;
        scroll_column.props.scroll_mut().primary = false;
        scroll_column.props.scroll_mut().physics = crate::core::model::ScrollPhysics::Bouncing;
        scroll_column.props.scroll_mut().intrinsic = true;
        scroll_column.children.push(Node::new(Kind::Text));
        let scroll_target = scroll_column.id.to_string();
        // A generated ListView moved by Scroll To Index (built as a ScrollablePositionedList).
        let mut index_items = crate::core::model::Variable::new("indexItems", crate::core::model::VarType::String, "[\"A\",\"B\",\"C\"]");
        index_items.is_list = true;
        project.app_state.push(index_items);
        let mut index_list = Node::new(Kind::ListView);
        index_list.children.push(Node::new(Kind::Text));
        *index_list.props.spacing_mut() = 8.0;
        let mut index_value = crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "indexItems");
        index_value.ty = Some(crate::core::model::VarType::String);
        index_list.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: "indexItem".into(), value: Some(index_value), max_items: 0 });
        let index_target = index_list.id.to_string();
        // A paginated data table for the Data Table action (FullDataTable, 0x464bc0).
        let mut table = Node::new(Kind::PaginatedDataTable);
        // Its rows come from the indexItems list (data: <list>, PaginatedDataTableCodeGen 0x464bc0).
        let mut table_rows = crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "indexItems");
        table_rows.ty = Some(crate::core::model::VarType::String);
        table.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: "tableItem".into(), value: Some(table_rows), max_items: 0 });
        let table_target = table.id.to_string();
        // A text showing the table's rows per page and selected rows (stateVariables 0x490ffc).
        let mut table_values = Node::new(Kind::Text);
        let mut rows_binding = crate::core::bindings::Binding::new(crate::core::bindings::Source::WidgetState, &format!("{}:_RowsPerPage_", table.id));
        // As the value picker prepares it for a text (variable_sources::prepare): To String.
        rows_binding.ty = Some(crate::core::model::VarType::String);
        rows_binding.operation = "To String".into();
        table_values.props.bindings.insert("text".into(), rows_binding);
        project.pages[0].root.children.push(table);
        project.pages[0].root.children.push(table_values);
        // A table whose columns follow the columnCount App State value (areDataTableColumnsDynamic
        // 0x3f7c00); its first header and cell show the Dynamic Column Index (0x464bc0).
        project.app_state.push(crate::core::model::Variable::new("columnCount", crate::core::model::VarType::Integer, "3"));
        let mut column_table = Node::new(Kind::PaginatedDataTable);
        let mut column_rows = crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "indexItems");
        column_rows.ty = Some(crate::core::model::VarType::String);
        column_table.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: "columnRow".into(), value: Some(column_rows), max_items: 0 });
        let mut column_count = crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "columnCount");
        column_count.ty = Some(crate::core::model::VarType::Integer);
        column_table.props.bindings.insert("num_columns".into(), column_count);
        let mut column_index = crate::core::bindings::Binding::new(crate::core::bindings::Source::WidgetState, &format!("{}:_DynamicColumnIndex_", column_table.id));
        column_index.ty = Some(crate::core::model::VarType::String);
        column_index.operation = "To String".into();
        column_table.children[0].children[0].props.bindings.insert("text".into(), column_index.clone());
        column_table.children.iter_mut().find(|c| c.kind != Kind::DataTableHeader).unwrap().props.bindings.insert("text".into(), column_index);
        project.pages[0].root.children.push(column_table);
        // Shader Wrapper and Shader Fill (material_palette, 0x473dfc / 0x46fee4): the default
        // Ripple over a text, a tappable preset with explicit timing, and the default fill.
        let mut shader_wrapper = Node::new(Kind::ShaderWrapper);
        let shader_target = shader_wrapper.id.to_string();
        shader_wrapper.children.push(Node::new(Kind::Text));
        project.pages[0].root.children.push(shader_wrapper);
        let mut tappable_shader = Node::new(Kind::ShaderWrapper);
        tappable_shader.props.shader_mut().preset = "TAPPABLE_SMOKE".into();
        tappable_shader.props.shader_mut().animation_mode = crate::render::shaders::AnimationMode::Explicit;
        tappable_shader.props.shader_mut().curve = Some("Ease In".into());
        tappable_shader.props.shader_mut().looping = true;
        tappable_shader.props.shader_mut().range_end = Some(0.8);
        tappable_shader.props.shader_mut().persist_taps = Some(true);
        // Tap Animation (generateShaderTapConfigProp 0x471d68).
        tappable_shader.props.shader_mut().tap.duration_ms = Some(800.0);
        tappable_shader.props.shader_mut().tap.curve = Some("Ease In Out".into());
        tappable_shader.props.shader_mut().tap.reverse = Some(true);
        tappable_shader.props.shader_mut().tap.range_end = Some(0.9);
        tappable_shader.children.push(Node::new(Kind::Container));
        project.pages[0].root.children.push(tappable_shader);
        project.pages[0].root.children.push(Node::new(Kind::ShaderFill));
        // Custom shaders from a project .frag file (0x473f74 / 0x46ffd8); the file is our own.
        let frag = crate::repo::root().join("target/test-scratch/glow.frag");
        let _ = std::fs::create_dir_all(frag.parent().unwrap());
        let _ = std::fs::write(&frag, "#version 460 core\n#include <flutter/runtime_effect.glsl>\nuniform vec2 uSize;\nuniform float uTime;\nuniform float uGlow;\nout vec4 fragColor;\nvoid main() {\n  vec2 p = FlutterFragCoord().xy / uSize;\n  fragColor = vec4(p.x, p.y, 0.5 + 0.5 * sin(uTime * uGlow), 1.0);\n}\n");
        let mut custom_fill = Node::new(Kind::ShaderFill);
        custom_fill.props.shader_mut().custom = true;
        custom_fill.props.shader_mut().asset = frag.to_string_lossy().to_string();
        custom_fill.props.shader_mut().uniforms = vec![1.5];
        project.pages[0].root.children.push(custom_fill);
        let mut custom_wrap = Node::new(Kind::ShaderWrapper);
        custom_wrap.props.shader_mut().custom = true;
        custom_wrap.props.shader_mut().asset = frag.to_string_lossy().to_string();
        custom_wrap.children.push(Node::new(Kind::Text));
        project.pages[0].root.children.push(custom_wrap);
        // Buttons with a keyboard focus border, solid and dashed (FullFocusIndicator, 0x1fb460).
        for style in [crate::editor::property::inspector::FocusBorderStyle::Unset, crate::editor::property::inspector::FocusBorderStyle::DashDotted] {
            let mut focused = Node::new(Kind::Container);
            focused.flows.push(crate::core::model::ActionFlow { trigger: crate::core::model::Trigger::OnTap, actions: vec![Action::ShowSnackBar { message: "Focus".into(), millis: 4000 }] });
            focused.inspector.focus_border = Some(crate::editor::property::inspector::FocusBorder { show: true, width: Some(2.0), color: crate::core::model::ColorRef::theme("Primary"), radius: 8.0,
                style, dash_length: Some(4.0), dash_gap: Some(4.0), padding: 2.0, border_text: false });
            if style == crate::editor::property::inspector::FocusBorderStyle::DashDotted {
                // Focus order, traversal group and Exclude Focus (0x1faad4, 0x18b50c).
                focused.inspector.focus_order = Some(1.0);
                focused.inspector.focus_traversal_group = true;
                focused.inspector.exclude_focus = true;
            }
            project.pages[0].root.children.push(focused);
        }
        // A button with a focus border (ButtonCodeGen 0x41f93c).
        let mut focus_button = Node::new(Kind::Button);
        focus_button.flows.push(crate::core::model::ActionFlow { trigger: crate::core::model::Trigger::OnTap, actions: vec![Action::ShowSnackBar { message: "Button".into(), millis: 4000 }] });
        focus_button.inspector.focus_border = Some(crate::editor::property::inspector::FocusBorder { show: true, width: Some(2.0), color: crate::core::model::ColorRef::theme("Primary"), radius: 8.0, ..Default::default() });
        project.pages[0].root.children.push(focus_button);
        // A Rich Text span with a focus border (WidgetSpan, 0x46e2b4).
        let mut focus_rich = Node::new(Kind::RichText);
        if let Some(span) = focus_rich.children.iter_mut().find(|c| c.kind == Kind::RichTextSpan) {
            span.flows.push(crate::core::model::ActionFlow { trigger: crate::core::model::Trigger::OnTap, actions: vec![Action::ShowSnackBar { message: "Span".into(), millis: 4000 }] });
            span.inspector.focus_border = Some(crate::editor::property::inspector::FocusBorder { show: true, width: Some(2.0), color: crate::core::model::ColorRef::theme("Primary"), ..Default::default() });
        }
        project.pages[0].root.children.push(focus_rich);
        // A selectable text (SelectionArea, textCodeBuild 0x41c35c).
        let mut selectable = Node::new(Kind::Text);
        *selectable.props.selectable_mut() = true;
        project.pages[0].root.children.push(selectable);
        // A text whose style changes are animated (AnimatedDefaultTextStyle, 0x41ccc4).
        let mut animated = Node::new(Kind::Text);
        *animated.props.text_animation_mut() = Some(crate::core::model::TextAnimation { duration_ms: 600.0, curve: Some("Ease In Out".into()) });
        project.pages[0].root.children.push(animated);
        // Text gradients (GradientText, linear and radial) and auto size (AutoSizeText), 0x41c35c.
        let mut gradient_text = Node::new(Kind::Text);
        *gradient_text.props.text_gradient_mut() = Some(crate::core::model::TextGradient::default());
        project.pages[0].root.children.push(gradient_text);
        let mut radial_text = Node::new(Kind::Text);
        *radial_text.props.text_gradient_mut() = Some(crate::core::model::TextGradient { radial: true, radius: 0.8, ..Default::default() });
        project.pages[0].root.children.push(radial_text);
        let mut auto_text = Node::new(Kind::Text);
        *auto_text.props.auto_size_mut() = true;
        *auto_text.props.min_font_size_mut() = Some(10.0);
        *auto_text.props.max_lines_mut() = 1;
        // Text Overflow Replacement (0x41d310).
        *auto_text.props.text_overflow_mut() = Some(crate::core::model::TextOverflowMode::Ellipsis);
        project.pages[0].root.children.push(auto_text);
        // Texts bound to list values (ListViewCodeGen.stateVariables 0x4907fc): the visible items
        // of a generated list and the scroll offset and direction of the Start at End log list.
        let mut values_list = Node::new(Kind::ListView);
        values_list.children.push(Node::new(Kind::Text));
        let mut values_items = crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "indexItems");
        values_items.ty = Some(crate::core::model::VarType::String);
        values_list.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: "valuesItem".into(), value: Some(values_items), max_items: 0 });
        let values_id = values_list.id;
        project.pages[0].root.children.push(values_list);
        for (list, state) in [(values_id, "_FirstVisibleIndex_"), (values_id, "_VisibleIndexes_")] {
            let mut text = Node::new(Kind::Text);
            let mut binding = crate::core::bindings::Binding::new(crate::core::bindings::Source::WidgetState, &format!("{list}:{state}"));
            binding.ty = Some(crate::core::model::VarType::String);
            if state == "_VisibleIndexes_" {
                binding.operation = "Item at Index".into();
                binding.args.insert("index".into(), crate::core::bindings::Input::literal(crate::core::model::VarType::Integer, "0"));
            } else {
                binding.operation = "To String".into();
            }
            text.props.bindings.insert("text".into(), binding);
            project.pages[0].root.children.push(text);
        }
        let mut selected_values = Node::new(Kind::Text);
        let mut selected_binding = crate::core::bindings::Binding::new(crate::core::bindings::Source::WidgetState, &format!("{table_target}:_SelectedIndexes_"));
        // A list for a text: Number of Items would be an Integer; take the first selected row.
        selected_binding.ty = Some(crate::core::model::VarType::String);
        selected_binding.operation = "Item at Index".into();
        selected_binding.args.insert("index".into(), crate::core::bindings::Input::literal(crate::core::model::VarType::Integer, "0"));
        selected_values.props.bindings.insert("text".into(), selected_binding);
        project.pages[0].root.children.push(selected_values);
        project.pages[0].root.children.push(index_list);
        // Reorderable generated ListViews (ListViewCodeGen 0x45b400): the whole item dragged and
        // Start at End, then a component as the drag handle, each with an On Reorder action.
        let grip = crate::core::model::Component { id: crate::core::model::new_id(), name: "DragGrip".into(), root: Node::new(Kind::Container) };
        let grip_id = grip.id;
        project.components.push(grip);
        for handle in [crate::core::model::DragHandle::EntireItem, crate::core::model::DragHandle::Custom, crate::core::model::DragHandle::Default] {
            let mut list = Node::new(Kind::ListView);
            list.children.push(Node::new(Kind::Text));
            let mut value = crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "indexItems");
            value.ty = Some(crate::core::model::VarType::String);
            list.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: "reorderItem".into(), value: Some(value), max_items: 0 });
            list.props.list_view_mut().reorderable = true;
            list.props.list_view_mut().drag_handle = handle;
            list.props.list_view_mut().drag_component = grip_id;
            list.props.list_view_mut().start_at_end = handle == crate::core::model::DragHandle::EntireItem;
            list.flows.push(crate::core::model::ActionFlow { trigger: crate::core::model::Trigger::OnReorder, actions: vec![Action::ShowSnackBar { message: "Moved {{reorderableOldIndex}} to {{reorderableNewIndex}}".into(), millis: 4000 }] });
            project.pages[0].root.children.push(list);
        }
        // A plain list that opens at its end.
        let mut log = Node::new(Kind::ListView);
        log.children.push(Node::new(Kind::Text));
        log.props.list_view_mut().start_at_end = true;
        // On Scrolled To End / Start and On Scroll Direction Changed (_wrapInScrollNotificationListener 0x45d174).
        for trigger in [crate::core::model::Trigger::OnScrolledToEnd, crate::core::model::Trigger::OnScrolledToStart, crate::core::model::Trigger::OnScrollDirectionChanged] {
            let message = if trigger == crate::core::model::Trigger::OnScrollDirectionChanged { "Now {{scrollDirection}}".to_string() } else { format!("{} at {{{{scrollPixels}}}} of {{{{scrollMaxExtent}}}}", trigger.label()) };
            log.flows.push(crate::core::model::ActionFlow { trigger, actions: vec![Action::ShowSnackBar { message, millis: 4000 }] });
        }
        let log_id = log.id;
        project.pages[0].root.children.push(log);
        for state in ["_ScrollOffset_", "_ScrollMaxExtent_", "_ScrollDirection_"] {
            let mut text = Node::new(Kind::Text);
            let mut binding = crate::core::bindings::Binding::new(crate::core::bindings::Source::WidgetState, &format!("{log_id}:{state}"));
            binding.ty = Some(crate::core::model::VarType::String);
            if state != "_ScrollDirection_" {
                binding.operation = "To String".into();
            }
            text.props.bindings.insert("text".into(), binding);
            project.pages[0].root.children.push(text);
        }
        // A component between the items, with start / end spacing, then spacing on both ends.
        let mut separated = Node::new(Kind::ListView);
        separated.children = vec![Node::new(Kind::Text), Node::new(Kind::Text)];
        separated.props.list_view_mut().separator = crate::core::model::SeparatorType::Component;
        separated.props.list_view_mut().separator_component = grip_id;
        separated.props.list_view_mut().separator_height = Some(12.0);
        separated.props.list_view_mut().start_spacing = Some(16.0);
        separated.props.list_view_mut().end_spacing = Some(24.0);
        project.pages[0].root.children.push(separated);
        let mut padded = Node::new(Kind::ListView);
        padded.children = vec![Node::new(Kind::Text), Node::new(Kind::Text)];
        *padded.props.spacing_mut() = 8.0;
        padded.props.list_view_mut().apply_to_start_end = true;
        project.pages[0].root.children.push(padded);
        project.pages[0].root.children.push(scroll_column);
        let mut scroll_row = Node::new(Kind::Row);
        scroll_row.props.scroll_mut().scrollable = true;
        scroll_row.children.push(Node::new(Kind::Text));
        project.pages[0].root.children.push(scroll_row);
        let mut scroll_flex = Node::new(Kind::Flex);
        scroll_flex.props.scroll_mut().scrollable = true;
        scroll_flex.props.scroll_mut().physics = crate::core::model::ScrollPhysics::Clamping;
        project.pages[0].root.children.push(scroll_flex);
        // A PageView and a Carousel with their default PlaceholderWidget pages.
        project.pages[0].root.children.push(Node::new(Kind::PageView));
        project.pages[0].root.children.push(Node::new(Kind::Carousel));
        // A component with a Child Widget parameter, placed with its slot filled.
        let mut shell = crate::core::model::Component { id: crate::core::model::new_id(), name: "SlotShell".into(), root: Node::new(Kind::Column) };
        shell.root.inspector.component_parameters.push(crate::core::model::Variable::new("content", crate::core::model::VarType::ChildWidget, ""));
        let mut child_slot = Node::new(Kind::ChildSlot);
        *child_slot.props.label_mut() = "content".into();
        shell.root.children.push(child_slot);
        let mut instance = Node::new(Kind::ComponentRef).with(|p| *p.component_mut() = shell.id);
        let mut filled = Node::new(Kind::PlaceholderWidget);
        filled.name = "content".into();
        filled.children.push(Node::new(Kind::Text));
        instance.children.push(filled);
        project.components.push(shell);
        project.pages[0].root.children.push(instance);
        // A Slidable List Tile with two actions, one of them with an On Tap action.
        let mut slide = Node::new(Kind::SlidableListTile);
        slide.children.push(Node::new(Kind::SlidableActionWidget).on_tap(Action::ShowSnackBar { message: "archived".into(), millis: 4000 }));
        project.pages[0].root.children.push(slide);
        // A Paginated Data Table: sortable header, fixed-width header, selectable rows,
        // vertical dividers.
        let mut table = Node::new(Kind::PaginatedDataTable);
        *table.children[0].props.sortable_mut() = true;
        table.children[1].props.width_mode = crate::core::model::SizeMode::Fixed;
        table.children[1].props.width = 140.0;
        table.props.data_table_mut().selectable = true;
        table.props.data_table_mut().add_vertical_dividers = true;
        project.pages[0].root.children.push(table);
        // RichText with its seven default spans, one of them tappable.
        let mut rich = Node::new(Kind::RichText);
        *rich.props.text_align_mut() = crate::core::model::TextAlignment::Center;
        *rich.props.max_lines_mut() = 3;
        rich.children[1] = rich.children[1].clone().on_tap(Action::ShowSnackBar { message: "bold".into(), millis: 4000 });
        *rich.children[3].props.color_mut() = crate::core::model::ColorRef::theme("Primary");
        *rich.children[3].props.font_size_mut() = 18.0;
        project.pages[0].root.children.push(rich);
        // Password fields with the eye icon (0x47f494), one whose icon has a focus border (0x4805f8).
        for focused in [false, true] {
            let mut password = Node::new(Kind::TextField);
            *password.props.obscure_mut() = true;
            *password.props.password_toggle_mut() = true;
            *password.props.password_icon_traversal_mut() = focused;
            if focused {
                let mut focus = crate::editor::property::inspector::FocusBorder::default();
                focus.show = true;
                focus.width = Some(2.0);
                focus.color = crate::core::model::ColorRef::theme("Primary");
                password.inspector.focus_border = Some(focus);
            }
            project.pages[0].root.children.push(password);
        }
        // A Radio Button with a dashed focus border around the radio only (0x46ca64).
        let mut radio = Node::new(Kind::RadioButton);
        radio.flows.push(crate::core::model::ActionFlow { trigger: crate::core::model::Trigger::OnChanged, actions: vec![Action::ShowSnackBar { message: "picked".into(), millis: 4000 }] });
        let mut focus = crate::editor::property::inspector::FocusBorder::default();
        focus.show = true;
        focus.width = Some(2.0);
        focus.color = crate::core::model::ColorRef::theme("Primary");
        focus.style = crate::editor::property::inspector::FocusBorderStyle::Dashed;
        radio.inspector.focus_border = Some(focus);
        project.pages[0].root.children.push(radio);
        let mut actions = vec![];
        let mut tools = crate::editor::code::custom::new_file(&project, "Actions");
        tools.name = "counterTools".into();
        crate::editor::code::custom::update_signature(&mut tools);
        tools.source.push_str("\nclass Counter {\n  Counter(this.start);\n  final int start;\n  int total = 0;\n  static int created = 0;\n  static String label = 'none';\n  static Future<int> load(String key, {int retries = 1, required bool fresh}) async => retries;\n  static void reset([int to = 0, int step = 1]) {\n    created = to + step;\n  }\n  int add(int value) => total += value;\n}\n");
        project.custom_code.push(tools);
        // Custom actions/functions need a definition in the project; they have their own export tests.
        for d in CATALOG.iter().filter(|d| !matches!(d.id, "custom_action" | "custom_function")) {
            let mut c = new_call(d);
            if c.params.contains_key("widget") && matches!(d.id, "clear_signatures" | "upload_signature") { c.params.insert("widget".into(), signature_id.clone()); }
            if c.params.contains_key("event") { c.params.insert("event".into(), if d.id == "trigger_app_event" { "ping".into() } else { "refresh".into() }); }
            if c.params.contains_key("block") { c.params.insert("block".into(), "onTick".into()); }
            if d.id == "clear_query_cache" { c.params.insert("query".into(), "items".into()); }
            if d.id == "data_table" {
                c.params.insert("widget".into(), table_target.clone());
            }
            // Reset: the flag goes off, then on after the next frame (0x113b7dc).
            if d.id == "shader_animation" {
                c.params.insert("widget".into(), shader_target.clone());
                c.params.insert("action".into(), "Reset Shader Animation".into());
            }
            if d.id == "scroll_to_index" {
                c.params.insert("widget".into(), index_target.clone());
                c.params.insert("index".into(), "2".into());
                c.params.insert("alignment".into(), "Center".into());
                c.params.insert("animate".into(), "true".into());
            }
            if crate::editor::data::custom_classes::is_class_action(d.id) {
                c.params.insert("class".into(), "Counter".into());
                c.params.insert("instance".into(), "Counter(1)".into());
                let (member, value) = match d.id {
                    "class_call_method" => ("add", ("arg:value", "2")),
                    "class_set_field" => ("total", ("value", "5")),
                    "class_call_static_method" => ("load", ("arg:key", "k")),
                    _ => ("label", ("value", "hello")),
                };
                c.params.insert("member".into(), member.into());
                c.params.insert(value.0.into(), value.1.into());
                if d.id == "class_call_static_method" {
                    c.params.insert("arg:fresh".into(), "true".into());
                    c.output = "loaded".into();
                }
            }
            if d.id == "scroll_to" {
                c.params.insert("widget".into(), scroll_target.clone());
                c.params.insert("value".into(), "0.5".into());
                c.params.insert("offset".into(), "16".into());
            }
            actions.push(Action::Do(c));
        }
        project.pages[0].on_load = actions;
        // LatLng values: app state, a data type field, and maps whose markers read them.
        let mut home_spot = crate::core::model::Variable::new("homeSpot", crate::core::model::VarType::LatLng, "13.1, -59.6");
        home_spot.persisted = true;
        let mut spots = crate::core::model::Variable::new("spots", crate::core::model::VarType::LatLng, "[\"13.1, -59.6\", \"13.2, -59.7\"]");
        spots.is_list = true;
        project.data_types.push(DataType { name: "Place".into(), fields: vec![crate::core::model::Variable::new("title", crate::core::model::VarType::String, ""), crate::core::model::Variable::new("location", crate::core::model::VarType::LatLng, "")], folder: String::new() });
        let mut places = crate::core::model::Variable::new("places", crate::core::model::VarType::DataType, "[]");
        places.is_list = true;
        places.data_type = "Place".into();
        project.app_state.extend([home_spot, spots, places]);
        for (kind, source_key, source) in [("LatLng", "marker_latlngs", "spots"), ("Data Type", "marker_datas", "places")] {
            let mut map = Node::new(Kind::GoogleMap);
            for (key, value) in [("markers", "Multiple"), ("marker_type", kind), (source_key, source)] { map.props.spec.insert(key.into(), value.into()); }
            project.pages[0].root.children.push(map);
        }
        // An app action block with parameters, called with arguments.
        let mut count = crate::core::model::Variable::new("count", crate::core::model::VarType::Integer, "");
        count.required = false;
        project.action_blocks.push(crate::core::model::ActionBlock {
            id: crate::core::model::new_id(), name: "myActionBlock".into(), description: "Shows a message.".into(),
            params: vec![count, crate::core::model::Variable::new("label", crate::core::model::VarType::String, "")],
            actions: vec![Action::ShowSnackBar { message: "Block ran".into(), millis: 2000 }], page: None, callback: false,
        });
        for a in project.pages[0].on_load.iter_mut() {
            if let Action::Do(c) = a { if c.kind == "action_block" { c.params.insert("arg:count".into(), "3".into()); c.params.insert("arg:label".into(), "Hi".into()); } }
        }
        // A Custom Nav Bar Component over two nav pages.
        project.pages[0].nav_item = Some(crate::core::model::NavItem { label: "Home".into(), icon: "home".into() });
        let mut second = crate::core::model::Page::new("SecondTab");
        second.nav_item = Some(crate::core::model::NavItem { label: "Second".into(), icon: "favorite".into() });
        project.pages.push(second);
        project.show_nav_bar = true;
        // A Navigate To goes to a page that exists (FlutterFlow can't generate one to no page: shots/chasse-bugs/ff/C6).
        let target = project.pages[1].id;
        let pages: Vec<u64> = project.pages.iter().map(|pg| pg.id).collect();
        for a in project.pages[0].on_load.iter_mut() {
            match a {
                Action::Do(c) if c.kind == "navigate_to" && !pages.contains(&c.get("page").parse().unwrap_or(0)) => { c.params.insert("page".into(), target.to_string()); }
                Action::NavigateTo { page } if !pages.contains(page) => *page = target,
                _ => {}
            }
        }
        crate::core::project_setting::navbar::STYLE.set(&mut project, "Custom Nav Bar Component");
        crate::setting::general::nav_bar_component::create_nav_bar_component(&mut project).unwrap();
        // Enable Text Selection: pages in SelectionArea, RichText registered with it (0x46df44).
        crate::core::project_setting::app::TEXT_SELECTION.set(&mut project, true);
        let dir = crate::repo::root().join("target/test-scratch/all-actions-export");
        let _ = std::fs::create_dir_all(&dir);
        crate::export::codegen::export(&project, &dir).unwrap();
        assert!(dir.join("lib/app_events/app_events.dart").exists());
    }

    #[test]
    fn catalogue_is_complete_and_unique() {
        assert_eq!(CATALOG.len(), ACTION_COUNT);
        let mut ids = std::collections::HashSet::new();
        for d in CATALOG {
            assert!(ids.insert(d.id), "duplicate {}", d.id);
            assert!(CATEGORIES.contains(&d.category), "{} has an unknown category", d.id);
        }
    }

    #[test]
    fn conditions_compare_numbers_and_text() {
        let mut rt = Runtime::default();
        rt.app_state.insert("count".into(), "3".into());
        rt.page_state.insert("name".into(), "Alex".into());
        let c = |left: &str, op, right: &str| Condition { left: left.into(), op, right: right.into(), ..Default::default() };
        assert!(eval(&c("count", CondOp::Greater, "2"), &rt));
        assert!(!eval(&c("count", CondOp::Less, "2"), &rt));
        assert!(eval(&c("name", CondOp::Equal, "Alex"), &rt));
        assert!(eval(&c("name", CondOp::Contains, "le"), &rt));
        // combined checks: AND needs all, OR needs any
        let mut both = c("count", CondOp::Greater, "2");
        both.extra.push(c("name", CondOp::Equal, "Sam"));
        assert!(!eval(&both, &rt));
        both.any = true;
        assert!(eval(&both, &rt));
        assert_eq!(cond_text(&both), "count greater than 2 or name equal to Sam");
    }
}

pub mod code_expr;
pub mod online;
pub mod shortcuts;
