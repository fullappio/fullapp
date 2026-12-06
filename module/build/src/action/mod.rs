use fullapp_theme::{color as hue, Role};
use fullapp_i18n::t;
pub use fullapp_build_core::action::*;
use crate::render::widget_icons::IconPaint;
use crate::studio::*;
use crate::core::model::*;
#[cfg(test)]
use crate::render::Runtime;
use crate::editor::preview::Preview;
use egui::{pos2, vec2, Color32, RichText, Sense, Stroke, Ui};
use crate::editor::Editor;
use crate::editor::data::schema::SchemaUi;
mod ff_panel;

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
        "set_app_language" => {
            let code = c.get("language").replace('-', "_");
            if crate::localization::codes(project).contains(&code) { pv.language = Some(code); } else { note = format!("{code} isn't one of the app's languages"); }
        }
        "navigate_to" => {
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
        "scroll_to" => {
            let value = scroll_fraction(c) as f32;
            if let Ok(target) = c.get("widget").parse::<u64>() {
                let state = pv.rt.vals.entry(target).or_default();
                if c.get("mode") == "Pixels" { state.scroll = value.max(0.0); state.scroll_fraction = None; }
                else { state.scroll_fraction = Some(value.clamp(0.0, 1.0)); }
            }
        }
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
        "query_rows" | "algolia_search" | "simple_search" | "sqlite_query" | "appwrite_query_collection" => out = Some("[]".into()),
        "create_document" | "insert_row" | "appwrite_create_document" | "appwrite_read_document" => out = Some("{\"$id\":\"1\"}".into()),
        "appwrite_upload_file" => out = Some("https://example.com/appwrite-file.jpg".into()),
        "upload_save_media" => out = Some("https://example.com/upload.jpg".into()),
        "stop_audio_recording" => out = Some("recording.m4a".into()),
        "stripe_payment" | "braintree" | "razorpay" => out = Some("pay_simulated".into()),
        "revenuecat" => out = Some("true".into()),
        "gemini" | "ai_agent" => out = Some("This is a simulated AI answer.".into()),
        "image_gen" | "video_gen" => out = Some("https://example.com/generated".into()),
        "speech_to_text" => out = Some("hello".into()),
        "share" => pv.snack = Some(("Share sheet opened".into(), time + 2.0)),
        "clear_query_cache" => note = format!("cache of \"{}\" cleared", c.get("query")),
        "call_number" | "send_email" | "send_sms" => pv.snack = Some((format!("{label} doesn't work in Run Mode."), time + 4.0)),
        "date_time_picker" => out = Some("2026-01-01T09:00:00".into()),
        "scan_barcode" => out = Some(String::new()),
        "biometric_verification" => out = Some("true".into()),
        "upload_signature" => out = Some("https://example.com/signature.png".into()),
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
        "register_push_token" => {
            out = Some("simulated_push_token".into());
            let topic = c.get("topic").trim();
            let msg = if topic.is_empty() {
                "🔔 Push token registered (simulated)".to_string()
            } else {
                format!("🔔 Push token registered for topic \"{topic}\" (simulated)")
            };
            pv.snack = Some((msg, time + 3.0));
        }
        "unregister_push_token" => pv.snack = Some(("🔕 Push token unregistered (simulated)".into(), time + 3.0)),
        "subscribe_push_topic" => pv.snack = Some((format!("🔔 Subscribed to topic \"{}\"", c.get("topic").trim()), time + 3.0)),
        "unsubscribe_push_topic" => pv.snack = Some((format!("🔕 Unsubscribed from topic \"{}\"", c.get("topic").trim()), time + 3.0)),
        "cancel_scheduled_push" => pv.snack = Some((format!("🔕 Cancelled scheduled push \"{}\"", c.get("notification_id").trim()), time + 3.0)),
        "onesignal" => pv.snack = Some(("OneSignal Actions doesn't work in Preview Mode.".into(), time + 3.0)),
        "fullrevenue_present_paywall" | "fullrevenue_present_paywall_if_needed" => {
            out = Some("PaywallResult.purchased".into());
            note = format!("paywall \"{}\" (simulated)", if c.get("offering").trim().is_empty() { "current" } else { c.get("offering").trim() });
        }
        "fullrevenue_present_onboarding" => {
            note = format!("onboarding \"{}\" (simulated)", c.get("placement").trim());
        }
        "fullrevenue_resolve_deep_link" => {
            out = Some(r#"{"matched":true,"routePath":"/home"}"#.into());
            note = "deep link resolved (simulated)".into();
        }
        "fullrevenue_create_deep_link" => {
            let domain = crate::setting::integration::payment::fullrevenue::deep_link_domain(project)
                .unwrap_or_else(|| "links.fullrevenue.app".into());
            let slug = if c.get("slug").trim().is_empty() { "link" } else { c.get("slug").trim() };
            out = Some(format!("https://{domain}/{slug}"));
            note = "deep link created (simulated)".into();
        }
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
    pub picking: Option<(Sel, bool)>,
    pub query: String,
    pub trigger_query: String,
    pub pan: egui::Vec2,
    pub zoom: f32,
    pub fit: bool,
    pub laid_out: bool,
    pub left_collapsed: bool,
    pub right_collapsed: bool,
    pub conditions_open: bool,
    pub condition_edit: Option<usize>,
    pub sel_label: Option<String>,
    pub pick_rect: Option<egui::Rect>,
    pub pick_open: bool,
    pub condition_backup: Option<Condition>,
    pub pick_cat: Option<String>,
    pub pick_group: Option<String>,
}

impl FlowEditor {
    pub fn new(target: FlowTarget, trigger: Trigger) -> Self {
        FlowEditor {
            target,
            trigger,
            sel: None,
            picking: None,
            query: String::new(),
            trigger_query: String::new(),
            pan: egui::Vec2::ZERO,
            zoom: 1.0,
            fit: false,
            laid_out: false,
            left_collapsed: false,
            right_collapsed: false,
            conditions_open: false,
            condition_edit: None,
            sel_label: None,
            pick_rect: None,
            pick_open: false,
            condition_backup: None,
            pick_cat: None,
            pick_group: None,
        }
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
        FlowTarget::PageLoad(pid) if matches!(ed.trigger, Trigger::OnShortcut(_)) => Some(editor.project.page(pid)?.root.flows.iter().find(|f| f.trigger == ed.trigger).map(|f| f.actions.clone()).unwrap_or_default()),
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

fn remove_flow(editor: &mut Editor, target: FlowTarget, trigger: Trigger) {
    match target {
        FlowTarget::Widget(id) => {
            if let Some(n) = editor.find_widget_mut(id).as_deref_mut() {
                n.flows.retain(|f| f.trigger != trigger);
            }
        }
        FlowTarget::PageLoad(pid) => {
            if let Some(p) = editor.project.scope().pages.iter_mut().find(|p| p.id == pid) {
                if trigger == PAGE_DISPOSE { p.on_dispose.clear(); } else if trigger == PAGE_LOAD { p.on_load.clear(); }
                else { p.root.flows.retain(|f| f.trigger != trigger); }
            }
        }
        FlowTarget::Block(_) => {}
    }
}

fn branch_labels(ui: &Ui, a: &Action) -> Vec<(String, Color32)> {
    let green = hue(ui, Role::BuildEditorSuccess);
    match a {
        Action::Conditional { else_ifs, .. } if else_ifs.is_empty() => vec![(t!("build-action-branch-true"), green), (t!("build-action-branch-false"), hue(ui, Role::TextMuted))],
        Action::Conditional { else_ifs, .. } => {
            let mut v = vec![(t!("build-action-branch-true"), green)];
            v.extend((0..else_ifs.len()).map(|k| (t!("build-action-branch-else-if", number = k + 1), hue(ui, Role::BuildActionElse))));
            v.push((t!("build-action-branch-else"), hue(ui, Role::TextMuted)));
            v
        }
        Action::Loop { .. } => vec![(t!("build-action-branch-loop-body"), hue(ui, Role::AccentHover))],
        Action::Parallel { branches } => (0..branches.len()).map(|i| (t!("build-action-branch-number", number = i + 1), hue(ui, Role::AccentHover))).collect(),
        Action::TryCatch { .. } => vec![(t!("build-action-branch-try"), green), (t!("build-action-branch-catch"), hue(ui, Role::BuildStudioYellow))],
        _ => vec![],
    }
}

const FLOW_TOP: f32 = 78.0;
const FLOW_INITIAL: f32 = 20.0;
const FIRST_CARD_Y: f32 = 65.0;
const BRANCH_INITIAL: f32 = 92.0;
const BRANCH_LABEL_Y: f32 = 30.0;

fn node_h(a: &Action) -> f32 {
    if matches!(a, Action::Do(_)) { 84.0 } else { 62.0 }
}

fn measure_list(list: &[Action], initial: f32, gap: f32) -> egui::Vec2 {
    let mut w: f32 = NODE_W;
    let mut h = initial;
    for a in list {
        let m = measure_item(a);
        w = w.max(m.x);
        h += m.y + gap;
    }
    vec2(w, h)
}

fn measure_item(a: &Action) -> egui::Vec2 {
    let branches = a.branches();
    if branches.is_empty() && !matches!(a, Action::Parallel { .. }) {
        return vec2(NODE_W, node_h(a));
    }
    let sizes: Vec<egui::Vec2> = branches.iter().map(|b| measure_list(b, BRANCH_INITIAL, GAP)).collect();
    let total: f32 = sizes.iter().map(|s| s.x).sum::<f32>() + BR_GAP * (sizes.len().saturating_sub(1)) as f32;
    let tallest = sizes.iter().map(|s| s.y).fold(0.0, f32::max);
    let side = if matches!(a, Action::Loop { .. }) { 2.0 * LOOP_SIDE } else { 0.0 };
    vec2(NODE_W.max(total + side), node_h(a) + SPLIT + LABEL_H + tallest + MERGE_H)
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
    actions_n: usize,
    conditions_n: usize,
    numbered: Vec<usize>,
    sel_label: Option<String>,
}

impl<'a> Canvas<'a> {
    fn to_screen(&self, p: egui::Pos2) -> egui::Pos2 {
        self.origin + p.to_vec2() * self.zoom
    }

    fn line(&self, a: egui::Pos2, b: egui::Pos2, col: Color32) {
        self.painter.line_segment([self.to_screen(a), self.to_screen(b)], Stroke::new((2.0 * self.zoom).max(1.0), col));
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

    fn plus(&mut self, centre: egui::Pos2, at: Sel, radius: f32) {
        let c = self.to_screen(centre);
        let r = radius * self.zoom;
        let hit = egui::Rect::from_center_size(c, egui::Vec2::splat(2.0 * r + 6.0));
        let active = self.picking.as_ref() == Some(&at);
        let mut hovered = false;
        if hit.intersects(self.rect) {
            let resp = self.ui.interact(hit.intersect(self.rect), self.ui.id().with(("plus", at.path.clone(), at.idx)), Sense::click());
            hovered = resp.hovered();
            if resp.on_hover_text(t!("build-action-add-an-action-here")).clicked() {
                self.ops.push(Op::Insert(at));
            }
        }
        let fill = if active { hue(&*self.ui, Role::Accent) } else if hovered { hue(&*self.ui, Role::AccentHover) } else { hue(&*self.ui, Role::SurfaceRaised) };
        self.painter.circle(c, r, fill, Stroke::new(1.0, if active || hovered { hue(&*self.ui, Role::AccentHover) } else { hue(&*self.ui, Role::BuildPanelEdge) }));
        self.painter.text(c, egui::Align2::CENTER_CENTER, "+", egui::FontId::new(radius * 1.25 * self.zoom, crate::render::bold_family()), if active || hovered { hue(&*self.ui, Role::AccentText) } else { hue(&*self.ui, Role::BuildStudioTextBright) });
    }

    fn card(&mut self, min: egui::Pos2, a: &Action, here: Sel, number: usize) {
        let z = self.zoom;
        let r = egui::Rect::from_min_size(self.to_screen(min), vec2(NODE_W, node_h(a)) * z);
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
                if ui.button(t!("build-action-duplicate-2")).clicked() {
                    ops.push(Op::Duplicate(here.clone()));
                    ui.close();
                }
                if ui.button(t!("build-action-move-up-2")).clicked() {
                    ops.push(Op::Move(here.clone(), -1));
                    ui.close();
                }
                if ui.button(t!("build-action-move-down-2")).clicked() {
                    ops.push(Op::Move(here.clone(), 1));
                    ui.close();
                }
                if matches!(a, Action::Do(_)) && ui.button(if disabled { t!("build-action-enable") } else { t!("build-action-disable") }).clicked() {
                    ops.push(Op::ToggleDisable(here.clone()));
                    ui.close();
                }
                ui.separator();
                if ui.button(RichText::new(t!("build-action-delete-2")).color(hue(ui, Role::BuildStudioRed))).clicked() {
                    ops.push(Op::Delete(here.clone()));
                    ui.close();
                }
            });
            self.ops.extend(ops);
        }
        if !r.intersects(self.rect) {
            return;
        }
        let cr = egui::CornerRadius::same((6.0 * z).min(255.0) as u8);
        let fill = if hovered { hue(&*self.ui, Role::BuildActionCardHover) } else { hue(&*self.ui, Role::BuildActionCard) };
        self.painter.rect(r, cr, fill, Stroke::new(if selected { 1.5 } else { 1.0 }, if selected { hue(&*self.ui, Role::BuildActionCardSelected) } else { hue(&*self.ui, Role::BuildPanelEdge) }), egui::StrokeKind::Inside);
        let (label, title, detail) = match a {
            Action::Conditional { condition, .. } => (t!("build-action-conditional-number", number = self.numbered.pop().unwrap_or(0)), cond_short(condition), String::new()),
            Action::Loop { condition, .. } => (t!("build-action-loop-number", number = self.numbered.pop().unwrap_or(0)), cond_short(condition), String::new()),
            _ => {
                self.actions_n += 1;
                let t = if disabled { t!("build-action-disabled-title", title = a.title()) } else { a.title().to_string() };
                let detail = if matches!(a, Action::Parallel { .. } | Action::TryCatch { .. }) { String::new() } else { summary(a, self.project) };
                let detail = detail.split("  → ").next().unwrap_or_default().to_string();
                (t!("build-action-number", number = self.actions_n), t, detail)
            }
        };
        let _ = number;
        if selected {
            self.sel_label = Some(label.clone());
        }
        let tx = r.left() + 12.0 * z;
        let g = self.text_fit(&label, 12.0, false, NODE_W - 90.0, hue(&*self.ui, Role::TextMuted));
        self.painter.galley(pos2(tx, r.top() + 14.0 * z), g, hue(&*self.ui, Role::TextMuted));
        let g = self.text_fit(&title, 14.0, true, NODE_W - 24.0, if disabled { hue(&*self.ui, Role::TextMuted) } else { hue(&*self.ui, Role::Text) });
        self.painter.galley(pos2(tx, r.top() + 37.0 * z), g, hue(&*self.ui, Role::Text));
        if !detail.is_empty() {
            let g = self.text_fit(&detail, 12.0, false, NODE_W - 24.0, hue(&*self.ui, Role::BuildActionDetail));
            self.painter.galley(pos2(tx, r.top() + 56.0 * z), g, hue(&*self.ui, Role::Text));
        }
        let icons = egui::FontId::new(12.0 * z, egui::FontFamily::Name("lucide-light".into()));
        let glyphs: &[char] = if matches!(a, Action::Conditional { .. }) { &['\u{e0b7}'] } else { &['\u{e0b7}', '\u{e042}', '\u{e04a}'] };
        for (k, glyph) in glyphs.iter().enumerate() {
            self.painter.text(r.right_top() + vec2(-(12.0 + 22.0 * k as f32) * z, 16.0 * z), egui::Align2::CENTER_CENTER, glyph.to_string(), icons.clone(), hue(&*self.ui, Role::TextMuted));
        }
    }

    fn ghost_card(&mut self, min: egui::Pos2, at: Sel) {
        let z = self.zoom;
        let r = egui::Rect::from_min_size(self.to_screen(min), vec2(NODE_W, 84.0) * z);
        if !r.intersects(self.rect) {
            return;
        }
        let resp = self.ui.interact(r.intersect(self.rect), self.ui.id().with(("ghost", at.path.clone(), at.idx)), Sense::click()).on_hover_text(t!("build-action-add-an-action-here"));
        if resp.clicked() {
            self.ops.push(Op::Insert(at));
        }
        let fill = if resp.hovered() { hue(&*self.ui, Role::BuildActionCardHover) } else { hue(&*self.ui, Role::BuildActionCard) };
        self.painter.rect(r, egui::CornerRadius::same((6.0 * z).min(255.0) as u8), fill, Stroke::new(1.0, if resp.hovered() { hue(&*self.ui, Role::BuildActionCardSelected) } else { hue(&*self.ui, Role::BuildPanelEdge) }), egui::StrokeKind::Inside);
        let icons = egui::FontId::new(13.0 * z, egui::FontFamily::Name("lucide-light".into()));
        self.painter.text(r.right_center() - vec2(16.0 * z, 0.0), egui::Align2::CENTER_CENTER, '\u{e0b7}'.to_string(), icons, hue(&*self.ui, Role::TextMuted));
    }

    fn dotted(&self, a: egui::Pos2, b: egui::Pos2, col: Color32) {
        let z = self.zoom;
        self.painter.extend(egui::Shape::dashed_line(&[self.to_screen(a), self.to_screen(b)], Stroke::new((2.0 * z).max(1.0), col), 4.0 * z, 3.0 * z));
    }

    fn list(&mut self, top: egui::Pos2, list: &[Action], path: &[(usize, usize)], tail: bool, initial: f32, gap: f32) -> f32 {
        let x = top.x;
        let mut y = top.y;
        let line_col = hue(&*self.ui, Role::BuildActionLine);
        self.line(pos2(x, y), pos2(x, y + initial), line_col);
        self.plus(pos2(x, y + initial / 2.0), Sel { path: path.to_vec(), idx: 0 }, 12.0);
        y += initial;
        if list.is_empty() && !path.is_empty() {
            self.ghost_card(pos2(x - NODE_W / 2.0, y), Sel { path: path.to_vec(), idx: 0 });
            return y - top.y + 84.0;
        }
        for (i, a) in list.iter().enumerate() {
            self.arrow_down(pos2(x, y), line_col);
            let h = self.item(pos2(x, y), a, path, i, tail && i + 1 == list.len());
            y += h;
            if tail && i + 1 == list.len() {
                self.dotted(pos2(x, y), pos2(x, y + gap), line_col);
            } else {
                self.line(pos2(x, y), pos2(x, y + gap), line_col);
            }
            self.plus(pos2(x, y + gap / 2.0), Sel { path: path.to_vec(), idx: i + 1 }, if tail && i + 1 == list.len() { 16.0 } else { 12.0 });
            y += gap;
        }
        y - top.y
    }

    fn item(&mut self, top: egui::Pos2, a: &Action, path: &[(usize, usize)], i: usize, tail: bool) -> f32 {
        let here = Sel { path: path.to_vec(), idx: i };
        let size = measure_item(a);
        let card_min = pos2(top.x - NODE_W / 2.0, top.y);
        let branches = a.branches();
        let labels = branch_labels(self.ui, a);
        if labels.is_empty() {
            self.card(card_min, a, here, i + 1);
            return size.y;
        }
        if matches!(a, Action::Conditional { .. } | Action::Loop { .. }) { self.conditions_n += 1; self.numbered.push(self.conditions_n); }
        let is_loop = matches!(a, Action::Loop { .. });
        let sizes: Vec<egui::Vec2> = branches.iter().map(|b| measure_list(b, BRANCH_INITIAL, GAP)).collect();
        let total: f32 = sizes.iter().map(|s| s.x).sum::<f32>() + BR_GAP * (sizes.len().saturating_sub(1)) as f32;
        let card_h = node_h(a);
        let split_y = top.y + card_h + SPLIT;
        let mut x0 = top.x - total / 2.0;
        let centres: Vec<f32> = sizes
            .iter()
            .map(|s| {
                let c = x0 + s.x / 2.0;
                x0 += s.x + BR_GAP;
                c
            })
            .collect();
        let line_col = hue(&*self.ui, Role::BuildActionLine);
        self.line(pos2(top.x, top.y + card_h), pos2(top.x, split_y), line_col);
        if let (Some(f), Some(l)) = (centres.first(), centres.last()) {
            self.line(pos2(*f, split_y), pos2(*l, split_y), line_col);
        }
        let start_y = split_y + LABEL_H;
        let mut bottoms = vec![];
        for (b, cx) in centres.iter().enumerate() {
            self.line(pos2(*cx, split_y), pos2(*cx, start_y), line_col);
            let (label, col) = labels.get(b).cloned().unwrap_or(("".into(), hue(&*self.ui, Role::TextMuted)));
            let c = self.to_screen(pos2(*cx, split_y + BRANCH_LABEL_Y));
            if self.rect.contains(c) || self.rect.expand(80.0).contains(c) {
                let g = self.painter.layout_no_wrap(label, egui::FontId::new(11.0 * self.zoom, crate::render::bold_family()), col);
                let pill = egui::Rect::from_center_size(c, g.size() + vec2(16.0, 6.0) * self.zoom);
                let true_label = col == hue(&*self.ui, Role::BuildEditorSuccess);
                let fill = if true_label { hue(&*self.ui, Role::BuildActionTrueFill) } else { hue(&*self.ui, Role::BuildPanelWell) };
                let edge = if true_label { hue(&*self.ui, Role::BuildActionTrueEdge) } else { hue(&*self.ui, Role::BuildPanelEdge) };
                self.painter.rect(pill, egui::CornerRadius::same((pill.height() / 2.0) as u8), fill, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
                self.painter.galley(pill.center() - g.size() / 2.0, g, col);
            }
            let mut sub = path.to_vec();
            sub.push((i, b));
            let empty = vec![];
            let inner = branches.get(b).copied().unwrap_or(&empty);
            let h = self.list(pos2(*cx, start_y), inner, &sub, false, BRANCH_INITIAL, GAP);
            bottoms.push((*cx, start_y + h));
        }
        let end_y = top.y + size.y;
        let merge_y = end_y - MERGE_H / 2.0;
        if is_loop {
            if let Some((cx, by)) = bottoms.first() {
                let right = top.x + total / 2.0 + LOOP_SIDE;
                let blue = hue(&*self.ui, Role::BuildActionLoop);
                self.line(pos2(*cx, *by), pos2(*cx, merge_y), blue);
                self.line(pos2(*cx, merge_y), pos2(right.max(top.x + NODE_W / 2.0 + LOOP_SIDE), merge_y), blue);
                let rx = right.max(top.x + NODE_W / 2.0 + LOOP_SIDE);
                self.line(pos2(rx, merge_y), pos2(rx, top.y + card_h / 2.0), blue);
                self.line(pos2(rx, top.y + card_h / 2.0), pos2(top.x + NODE_W / 2.0, top.y + card_h / 2.0), blue);
                let p = self.to_screen(pos2(top.x + NODE_W / 2.0, top.y + card_h / 2.0));
                let z = self.zoom;
                self.painter.add(egui::Shape::convex_polygon(vec![p + vec2(7.0 * z, -5.0 * z), p + vec2(7.0 * z, 5.0 * z), p], blue, Stroke::NONE));
                let lx = (top.x - total / 2.0 - LOOP_SIDE).min(top.x - NODE_W / 2.0 - LOOP_SIDE);
                self.line(pos2(top.x - NODE_W / 2.0, top.y + card_h / 2.0), pos2(lx, top.y + card_h / 2.0), line_col);
                self.line(pos2(lx, top.y + card_h / 2.0), pos2(lx, end_y - 4.0), line_col);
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
            if tail { self.dotted(pos2(top.x, merge_y), pos2(top.x, end_y), line_col); } else { self.line(pos2(top.x, merge_y), pos2(top.x, end_y), line_col); }
        }
        self.card(card_min, a, here, i + 1);
        size.y
    }
}

fn flow_canvas(ui: &mut Ui, size: egui::Vec2, list: &[Action], ed: &mut FlowEditor, project: &Project, trigger_label: &str) -> Vec<Op> {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let bg = ui.interact(rect, ui.id().with("flow_bg"), Sense::click_and_drag());
    let graph = measure_list(list, FLOW_INITIAL, GAP);
    let graph_w = graph.x + 2.0 * LOOP_SIDE + 40.0;
    let graph_h = FLOW_TOP + graph.y + 40.0;
    if !ed.laid_out {
        ed.zoom = 1.0;
        ed.pan = vec2(rect.width() / 2.0, FIRST_CARD_Y - (FLOW_TOP + FLOW_INITIAL));
        ed.laid_out = true;
        ed.fit = false;
    }
    if ed.fit {
        ed.zoom = ((rect.width() - 32.0) / graph_w).min((rect.height() - 32.0) / graph_h).min(1.0).clamp(ZOOM_MIN, 1.0);
        ed.pan = vec2(rect.width() / 2.0, FIRST_CARD_Y - (FLOW_TOP + FLOW_INITIAL) * ed.zoom);
        ed.fit = false;
    }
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
    let half = graph_w * ed.zoom / 2.0;
    ed.pan.x = ed.pan.x.clamp(-half + 60.0, rect.width() + half - 60.0);
    ed.pan.y = ed.pan.y.clamp(-graph_h * ed.zoom + 80.0, rect.height() - 60.0);

    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, egui::CornerRadius::same(10), hue(ui, Role::BuildActionWell));
    let step = 32.0 * ed.zoom;
    if step > 6.0 {
        let off = vec2(ed.pan.x.rem_euclid(step), ed.pan.y.rem_euclid(step));
        let mut y = rect.top() + off.y;
        while y < rect.bottom() {
            let mut x = rect.left() + off.x;
            while x < rect.right() {
                painter.circle_filled(pos2(x, y), 1.0, hue(ui, Role::BuildActionDot));
                x += step;
            }
            y += step;
        }
    }
    let origin = rect.min + ed.pan;
    let picking = ed.picking.as_ref().filter(|p| !p.1).map(|p| p.0.clone());
    let mut cv = Canvas { ui, painter: painter.clone(), rect, origin, zoom: ed.zoom, ops: vec![], project, sel: ed.sel.clone(), picking, actions_n: 0, conditions_n: 0, numbered: vec![], sel_label: None };
    let z = cv.zoom;
    let tr = egui::Rect::from_min_size(cv.to_screen(pos2(-NODE_W / 2.0, 0.0)), vec2(NODE_W, NODE_H) * z);
    if list.is_empty() && tr.intersects(rect) {
        let cr = egui::CornerRadius::same((10.0 * z) as u8);
        painter.rect(tr, cr, hue(&*cv.ui, Role::BuildStudioSelectedFill), Stroke::new(1.0, hue(&*cv.ui, Role::BuildActionTriggerEdge)), egui::StrokeKind::Inside);
        let g = cv.text_fit(&format!("⚡ {trigger_label}"), 14.0, true, NODE_W - 30.0, hue(&*cv.ui, Role::Text));
        painter.galley(tr.min + vec2(14.0, 12.0) * z, g, hue(&*cv.ui, Role::Text));
        let g = cv.text_fit(&t!("build-action-count", count = list.len()), 12.0, false, NODE_W - 30.0, hue(&*cv.ui, Role::TextMuted));
        painter.galley(tr.min + vec2(14.0, 34.0) * z, g, hue(&*cv.ui, Role::TextMuted));
    }
    cv.list(pos2(0.0, FLOW_TOP), list, &[], true, FLOW_INITIAL, GAP);
    ed.sel_label = cv.sel_label.clone();
    let mut ops = std::mem::take(&mut cv.ops);
    if bg.clicked() {
        ops.push(Op::Deselect);
    }
    let hovering = ui.rect_contains_pointer(rect);
    if hovering {
        let tb = egui::Rect::from_min_size(pos2(rect.right() - 196.0, rect.top() + 10.0), vec2(186.0, 32.0));
        painter.rect(tb, egui::CornerRadius::same(8), hue(ui, Role::SurfacePanel), Stroke::new(1.0, hue(ui, Role::Line)), egui::StrokeKind::Inside);
        let mut x = tb.left() + 4.0;
        for (label, tip, w) in [("−", t!("build-action-zoom-out"), 28.0), ("100%", t!("build-action-actual-size"), 52.0), ("+", t!("build-action-zoom-in"), 28.0), ("⛶ Fit", t!("build-action-fit-the-whole-flow"), 66.0)] {
            let r = egui::Rect::from_min_size(pos2(x, tb.top() + 3.0), vec2(w, 26.0));
            x += w + 2.0;
            let shown = if label == "100%" { format!("{:.0}%", ed.zoom * 100.0) } else if label == "⛶ Fit" { t!("build-action-fit") } else { label.to_string() };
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
        let hint = painter.layout_no_wrap(t!("build-action-drag-or-scroll-to-move").into(), egui::FontId::proportional(11.5), hue(ui, Role::TextMuted));
        let hr = egui::Rect::from_min_size(rect.left_bottom() + vec2(10.0, -hint.size().y - 18.0), hint.size() + vec2(16.0, 8.0));
        painter.rect(hr, egui::CornerRadius::same(6), hue(ui, Role::SurfacePanel), Stroke::new(1.0, hue(ui, Role::Line)), egui::StrokeKind::Inside);
        painter.galley(hr.min + vec2(8.0, 4.0), hint, hue(ui, Role::TextMuted));
    }
    if list.is_empty() {
        painter.text(cv_hint_pos(rect), egui::Align2::CENTER_TOP, t!("build-action-tap-to-add-the-first"), egui::FontId::proportional(13.0), hue(ui, Role::TextMuted));
    }
    ops
}

fn cv_hint_pos(rect: egui::Rect) -> egui::Pos2 {
    pos2(rect.center().x, rect.bottom() - 60.0)
}

pub(crate) fn flow_bound_field(ui: &mut Ui, shown: &str, value: &mut String) -> bool {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    ui.painter().rect(r, egui::CornerRadius::same(8), hue(ui, Role::SurfaceRaised), Stroke::new(1.0, hue(ui, Role::BuildPanelEdge)), egui::StrokeKind::Inside);
    let clear = egui::Rect::from_center_size(pos2(r.right() - 16.0, r.center().y), vec2(24.0, 24.0));
    let resp = ui.interact(clear, ui.id().with(("unbind", r.min.x.to_bits(), r.min.y.to_bits())), Sense::click());
    ui.painter().text(clear.center(), egui::Align2::CENTER_CENTER, "×", egui::FontId::proportional(14.0), if resp.hovered() { hue(ui, Role::Text) } else { hue(ui, Role::TextMuted) });
    let galley = ui.painter().layout_no_wrap(shown.to_string(), egui::FontId::monospace(12.5), hue(ui, Role::Accent));
    ui.painter().with_clip_rect(r.shrink2(vec2(10.0, 7.0)).shrink2(vec2(0.0, 0.0))).galley(pos2(r.left() + 10.0, r.center().y - galley.size().y / 2.0), galley, hue(ui, Role::Accent));
    if resp.clicked() { value.clear(); }
    true
}

fn bound_value_ui(ui: &mut Ui, val: &mut String) -> bool {
    if crate::core::bindings::bound(val).is_none() { return false; }
    let shown = crate::core::bindings::shown_value(val);
    flow_bound_field(ui, &shown, val)
}

fn named_values_ui(ui: &mut Ui, c: &mut ActionCall, prefix: &str, names: &[(String, String)]) {
    for (name, ty) in names {
        flow_label(ui, &format!("{name} ({ty})"));
        let value = c.params.entry(format!("{prefix}{name}")).or_default();
        if bound_value_ui(ui, value) { ui.add_space(10.0); continue; }
        if ty == VarType::Boolean.label() { boolean_value_ui(ui, value); } else { flow_text(ui, value, ""); }
        ui.add_space(10.0);
    }
}

fn analytics_params_ui(ui: &mut Ui, c: &mut ActionCall, info: &Info, salt: usize) {
    ui.label(RichText::new(t!("build-action-event-parameters")).strong());
    ui.add_space(4.0);
    let keys: Vec<String> = c.params.keys().filter_map(|k| k.strip_prefix("param:").map(str::to_string)).collect();
    let mut remove: Option<String> = None;
    for name in &keys {
        ui.horizontal(|ui| {
            ui.label(RichText::new(name.as_str()).color(hue(ui, Role::TextMuted)).size(12.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("✕").on_hover_text(t!("build-action-remove")).clicked() {
                    remove = Some(name.clone());
                }
            });
        });
        let value = c.params.entry(format!("param:{name}")).or_default();
        if !bound_value_ui(ui, value) {
            flow_text_with_vars(ui, value, &t!("build-action-parameter-value"), false, |ui| var_menu(ui, info));
        }
        ui.add_space(6.0);
    }
    if let Some(name) = remove {
        c.params.remove(&format!("param:{name}"));
    }
    let new_id = ui.make_persistent_id(("analytics_new_param", salt));
    let mut new_name: String = ui.data(|d| d.get_temp(new_id)).unwrap_or_default();
    let width = flow_width(ui);
    let input = ui.add_sized([width, 28.0], egui::TextEdit::singleline(&mut new_name).hint_text(t!("build-action-parameter-name")));
    let enter = input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    if enter || ui.add_sized([width, 28.0], egui::Button::new(t!("build-action-add-parameter")).frame(false)).clicked() {
        let key = if !new_name.trim().is_empty() {
            new_name.trim().to_string()
        } else {
            (1usize..).map(|i| format!("param_{i}")).find(|k| !c.params.contains_key(&format!("param:{k}"))).unwrap_or_else(|| "param_1".into())
        };
        c.params.entry(format!("param:{key}")).or_default();
        new_name.clear();
    }
    ui.data_mut(|d| d.insert_temp(new_id, new_name));
    ui.add_space(6.0);
}

fn boolean_value_ui(ui: &mut Ui, val: &mut String) {
    ui.horizontal(|ui| {
        let mut on = val.trim() == "true";
        if crate::editor::property::toggle(ui, &mut on).changed() { *val = on.to_string(); }
        ui.label(RichText::new(if on { t!("build-action-true") } else { t!("build-action-false") }).color(hue(ui, Role::Text)).size(12.5));
    });
}

fn more_fields_ui(ui: &mut Ui, c: &mut ActionCall, project: &Project) {
    let mut fields = more_fields(c);
    let mut changed = false;
    let mut remove = None;
    for (i, f) in fields.iter_mut().enumerate() {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(t!("build-action-field-number", number = i + 2)).font(egui::FontId::new(12.5, crate::render::bold_family())).color(hue(ui, Role::Text)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("×").on_hover_text(t!("build-action-remove-this-field")).clicked() { remove = Some(i); }
            });
        });
        ui.add_space(4.0);
        flow_label(ui, &t!("build-action-variable"));
        let variable = f.entry("variable".into()).or_default();
        changed |= flow_text(ui, variable, "").changed();
        ui.add_space(8.0);
        flow_label(ui, &t!("build-action-operation"));
        let name = variable.clone();
        let op = f.entry("op".into()).or_insert_with(|| "Set Value".into());
        egui::ComboBox::from_id_salt(("more_op", i)).selected_text(op.as_str()).width(flow_width(ui)).show_ui(ui, |ui| {
            for label in APP_OPS { changed |= ui.selectable_value(op, label.to_string(), *label).changed(); }
        });
        ui.add_space(8.0);
        if op_of(op).needs_value() {
            flow_label(ui, &t!("build-action-value"));
            let ty = state_field_type(project, c, &name);
            let value = f.entry("value".into()).or_default();
            if bound_value_ui(ui, value) {}
            else if ty == Some(VarType::Boolean) { let before = value.clone(); boolean_value_ui(ui, value); changed |= *value != before; }
            else { changed |= flow_text(ui, value, "").changed(); }
        }
        ui.add_space(10.0);
    }
    if let Some(i) = remove { fields.remove(i); changed = true; }
    if ui.add_sized([flow_width(ui), 32.0], egui::Button::new(t!("build-action-add-field")).frame(false)).clicked() {
        fields.push(std::collections::BTreeMap::from([("op".to_string(), "Set Value".to_string())]));
        changed = true;
    }
    if changed {
        if fields.is_empty() { c.params.remove("more"); } else { c.params.insert("more".into(), serde_json::to_string(&fields).unwrap_or_default()); }
    }
}

fn param_ui(ui: &mut Ui, pd: &ParamDef, val: &mut String, info: &Info, salt: (usize, &str)) -> Option<usize> {
    let mut open = None;
    let id = ui.id().with(salt);
    if matches!(pd.kind, P::Text | P::Multiline | P::Number) && crate::core::bindings::bound(val).is_some() {
        flow_label(ui, pd.label);
        bound_value_ui(ui, val);
        ui.add_space(10.0);
        return None;
    }
    if pd.kind == P::Bool {
        let mut b = val != "false";
        if flow_bool_row(ui, pd.label, &mut b) {
            *val = b.to_string();
        }
        ui.add_space(8.0);
        return None;
    }
    flow_label(ui, pd.label);
    match pd.kind {
        P::Text => {
            if crate::editor::code::custom::decode(val).is_some() {
                ui.label(t!("build-action-function-value"));
            } else {
                flow_text_with_vars(ui, val, "", false, |ui| var_menu(ui, info));
            }
            let vars: Vec<_> = info.app_vars.iter().chain(&info.page_vars).chain(&info.outputs).chain(info.inputs.iter().map(|i| &i.2)).cloned().collect();
            open = crate::editor::code::custom::function_value_ui(ui, val, &info.sources, &vars);
        }
        P::Multiline => {
            flow_multiline_with_vars(ui, val, "", |ui| var_menu(ui, info));
        }
        P::Number => {
            flow_text(ui, val, "");
        }
        P::Bool => {}
        P::Choice(_) if pd.key == "language" && !info.languages.is_empty() => {
            egui::ComboBox::from_id_salt(id).selected_text(val.as_str()).width(flow_width(ui)).show_ui(ui, |ui| {
                for code in &info.languages {
                    ui.selectable_value(val, code.clone(), code);
                }
            });
        }
        P::Choice(opts) => {
            egui::ComboBox::from_id_salt(id).selected_text(val.as_str()).width(flow_width(ui)).show_ui(ui, |ui| {
                for o in opts {
                    ui.selectable_value(val, o.to_string(), *o);
                }
            });
        }
        P::Page | P::Component => {
            let items = if pd.kind == P::Page { &info.pages } else { &info.comps };
            let cur = items.iter().find(|x| x.0.to_string() == *val).map(|x| x.1.clone()).unwrap_or(t!("build-action-choose").into());
            egui::ComboBox::from_id_salt(id).selected_text(cur).width(flow_width(ui)).show_ui(ui, |ui| {
                if items.is_empty() {
                    ui.label(if pd.kind == P::Page { t!("build-action-no-pages") } else { t!("build-action-no-components-yet") });
                }
                for (i, n) in items {
                    ui.selectable_value(val, i.to_string(), n);
                }
            });
        }
        P::AppVar | P::PageVar => {
            let items = if pd.kind == P::AppVar { &info.app_vars } else { &info.page_vars };
            egui::ComboBox::from_id_salt(id).selected_text(if val.is_empty() { t!("build-action-choose-a-field") } else { val.as_str().to_string() }).width(flow_width(ui)).show_ui(ui, |ui| {
                if items.is_empty() {
                    ui.label(if pd.kind == P::AppVar { t!("build-action-add-fields-in-app-state") } else { t!("build-action-add-fields-in-page-state") });
                }
                for v in items {
                    ui.selectable_value(val, v.clone(), v);
                }
            });
        }
        P::Widget(kinds) => {
            let items: Vec<&(u64, Kind, String)> = info.widgets.iter().filter(|w| kinds.is_empty() || kinds.contains(&w.1)).collect();
            let cur = items.iter().find(|w| w.0.to_string() == *val).map(|w| w.2.clone()).unwrap_or(if val.is_empty() { t!("build-action-choose").into() } else { t!("build-action-missing-widget").into() });
            egui::ComboBox::from_id_salt(id).selected_text(cur).width(flow_width(ui)).show_ui(ui, |ui| {
                if items.is_empty() {
                    ui.label(t!("build-action-no-such-widget-on-this"));
                }
                ui.selectable_value(val, String::new(), t!("build-action-none-all"));
                for w in items {
                    ui.selectable_value(val, w.0.to_string(), w.1.icon().text(&w.2, 13.0, hue(ui, Role::Text)));
                }
            });
        }
        P::AppEvent | P::LocalAppEvent => {
            let local = pd.kind == P::LocalAppEvent;
            let items: Vec<&(String, String)> = info.app_events.iter().filter(|(_, scope)| !local || scope == "LOCAL").collect();
            let cur = if val.is_empty() { t!("build-action-choose-an-app-event").into() } else { val.clone() };
            egui::ComboBox::from_id_salt(id).selected_text(cur).width(flow_width(ui)).show_ui(ui, |ui| {
                if items.is_empty() {
                    ui.label(if local { t!("build-action-no-local-app-events") } else { t!("build-action-no-app-events") });
                }
                for (name, scope) in items {
                    ui.selectable_value(val, name.clone(), format!("{name}  ·  {scope}"));
                }
            });
        }
        P::ActionBlock => {
            let cur = if val.is_empty() { t!("build-data-select-action-block").into() } else { val.clone() };
            egui::ComboBox::from_id_salt(id).selected_text(cur).width(flow_width(ui)).show_ui(ui, |ui| {
                if info.blocks.is_empty() {
                    ui.label(t!("build-action-no-action-blocks-yet"));
                }
                ui.selectable_value(val, String::new(), t!("build-data-none"));
                for b in &info.blocks {
                    ui.selectable_value(val, b.clone(), b);
                }
            });
        }
    }
    ui.add_space(10.0);
    open
}

fn var_menu(ui: &mut Ui, info: &Info) -> Option<String> {
    ui.label(RichText::new(t!("build-action-insert-a-value")).color(hue(ui, Role::TextMuted)));
    for v in info.app_vars.iter().chain(info.constants.iter()).chain(info.page_vars.iter()).chain(info.outputs.iter()) {
        if ui.button(v).clicked() {
            ui.close();
            return Some(format!("{{{{{v}}}}}"));
        }
    }
    let mut group = "";
    for (g, label, name) in &info.inputs {
        if g.as_str() != group {
            ui.label(RichText::new(g).color(hue(ui, Role::TextMuted)).size(11.0));
            group = g;
        }
        if ui.button(label).clicked() {
            ui.close();
            return Some(format!("{{{{{name}}}}}"));
        }
    }
    let valued: Vec<_> = info.widgets.iter().filter(|w| crate::editor::data::variable_sources::value_type(w.1).is_some()).collect();
    if !valued.is_empty() {
        ui.label(RichText::new(t!("build-action-widget-state")).color(hue(ui, Role::TextMuted)).size(11.0));
    }
    for (wid, kind, name) in valued {
        if ui.button(kind.icon().text(name, 13.0, hue(ui, Role::Text))).clicked() {
            ui.close();
            return Some(format!("{{{{{}{wid}}}}}", crate::editor::data::variable_sources::WIDGET_REF));
        }
    }
    None
}

fn short_value(s: &str) -> String {
    if crate::core::bindings::bound(s).is_some() { return crate::core::bindings::shown_value(s); }
    let text = s.replace('\n', " ");
    if text.chars().count() > 36 { format!("{}…", text.chars().take(36).collect::<String>()) } else { text }
}

fn check_ui(ui: &mut Ui, c: &mut Condition, info: &Info, salt: &str) {
    flow_label(ui, &t!("build-action-value"));
    let shown = if c.left.is_empty() { t!("build-action-choose-a-value") } else { short_value(&c.left) };
    egui::ComboBox::from_id_salt((salt, "left")).selected_text(shown).width(flow_width(ui)).show_ui(ui, |ui| {
        for (group, items) in [("build-action-app-state", &info.app_vars), ("build-action-constants", &info.constants), ("build-action-page-state", &info.page_vars), ("build-action-action-outputs", &info.outputs)] {
            if !items.is_empty() {
                ui.label(RichText::new(fullapp_i18n::tr(&crate::LOCALE, group)).color(hue(ui, Role::TextMuted)).size(11.0));
            }
            for v in items.iter() {
                ui.selectable_value(&mut c.left, v.clone(), v);
            }
        }
        let mut group = "";
        for (g, label, name) in &info.inputs {
            if g.as_str() != group {
                ui.label(RichText::new(g).color(hue(ui, Role::TextMuted)).size(11.0));
                group = g;
            }
            ui.selectable_value(&mut c.left, name.clone(), label);
        }
        let valued: Vec<_> = info.widgets.iter().filter(|w| crate::editor::data::variable_sources::value_type(w.1).is_some()).collect();
        if !valued.is_empty() {
            ui.label(RichText::new(t!("build-action-widget-state")).color(hue(ui, Role::TextMuted)).size(11.0));
        }
        for (wid, _, name) in valued {
            ui.selectable_value(&mut c.left, format!("{}{wid}", crate::editor::data::variable_sources::WIDGET_REF), name);
        }
    });
    ui.add_space(8.0);
    flow_label(ui, &t!("build-action-check"));
    egui::ComboBox::from_id_salt((salt, "op")).selected_text(c.op.label()).width(flow_width(ui)).show_ui(ui, |ui| {
        for o in CondOp::ALL {
            ui.selectable_value(&mut c.op, o, o.label());
        }
    });
    if !c.op.unary() {
        ui.add_space(8.0);
        flow_label(ui, &t!("build-action-compare-with"));
        flow_text(ui, &mut c.right, "");
    }
}

fn condition_ui(ui: &mut Ui, c: &mut Condition, info: &Info, title: &str, salt: &str) {
    if !title.is_empty() { flow_section(ui, title); }
    check_ui(ui, c, info, salt);
    if !c.extra.is_empty() {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(t!("build-action-combine-with")).color(hue(ui, Role::TextMuted)).size(12.0));
            ui.selectable_value(&mut c.any, false, "AND");
            ui.selectable_value(&mut c.any, true, "OR");
        });
    }
    let join = if c.any { "OR" } else { "AND" };
    let mut del = None;
    for (k, x) in c.extra.iter_mut().enumerate() {
        ui.add_space(8.0);
        egui::Frame::new().fill(hue(ui, Role::SurfacePanel)).stroke(Stroke::new(1.0, hue(ui, Role::BuildPanelEdge))).corner_radius(8).inner_margin(egui::Margin { left: 0, right: 0, top: 8, bottom: 8 }).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(join).font(egui::FontId::new(12.0, crate::render::bold_family())).color(hue(ui, Role::AccentHover)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("✕").clicked() {
                        del = Some(k);
                    }
                });
            });
            ui.add_space(6.0);
            check_ui(ui, x, info, &format!("{salt}-{k}"));
        });
    }
    if let Some(k) = del {
        c.extra.remove(k);
    }
    ui.add_space(8.0);
    if ui.add_sized([flow_width(ui), 32.0], egui::Button::new(t!("build-action-add-condition")).frame(false)).on_hover_text(t!("build-action-combine-another-check-with-and")).clicked() {
        c.extra.push(Condition::default());
    }
}

fn lucide_rich(glyph: char, size: f32, color: Color32) -> RichText { RichText::new(glyph.to_string()).family(egui::FontFamily::Name("lucide-light".into())).size(size).color(color) }

pub(crate) fn flow_label(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).color(hue(ui, Role::TextMuted)).size(12.0));
    ui.add_space(1.0);
}

pub(crate) fn flow_width(ui: &Ui) -> f32 {
    ui.available_width().max(80.0)
}

pub(crate) fn flow_text(ui: &mut Ui, value: &mut String, hint: &str) -> egui::Response {
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    ui.painter().rect(row, egui::CornerRadius::same(8), hue(ui, Role::SurfaceRaised), Stroke::new(1.0, hue(ui, Role::BuildPanelEdge)), egui::StrokeKind::Inside);
    let edit = egui::Rect::from_min_max(pos2(row.left() + 10.0, row.top() + 4.0), pos2(row.right() - 10.0, row.bottom() - 4.0));
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(("flow_field_plain", row.min.x.to_bits(), row.min.y.to_bits())).max_rect(edit).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.add(egui::TextEdit::singleline(value).frame(false).hint_text(hint).margin(egui::Margin::ZERO).desired_width(edit.width()).text_color(hue(&child, Role::Text)))
}

pub(crate) fn flow_text_with_vars(ui: &mut Ui, value: &mut String, hint: &str, replace: bool, menu: impl FnOnce(&mut Ui) -> Option<String>) -> bool {
    let before = value.clone();
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    ui.painter().rect(row, egui::CornerRadius::same(8), hue(ui, Role::SurfaceRaised), Stroke::new(1.0, hue(ui, Role::BuildPanelEdge)), egui::StrokeKind::Inside);
    let edit = egui::Rect::from_min_max(pos2(row.left() + 10.0, row.top() + 4.0), pos2(row.right() - 40.0, row.bottom() - 4.0));
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(("flow_field_text", row.min.x.to_bits(), row.min.y.to_bits())).max_rect(edit).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.add(egui::TextEdit::singleline(value).frame(false).hint_text(hint).margin(egui::Margin::ZERO).desired_width(edit.width()).text_color(hue(&child, Role::Text)));
    let xr = egui::Rect::from_center_size(pos2(row.right() - 16.0, row.center().y), vec2(28.0, 28.0));
    let resp = ui.interact(xr, ui.id().with(("flow_pick", row.min.x.to_bits(), row.min.y.to_bits())), Sense::click());
    ui.painter().text(xr.center(), egui::Align2::CENTER_CENTER, "{x}", egui::FontId::proportional(11.5), if resp.hovered() { hue(ui, Role::Text) } else { hue(ui, Role::TextMuted) });
    let mut pick = None;
    let mut menu = Some(menu);
    egui::Popup::menu(&resp).width(220.0).show(|ui| {
        if let Some(menu) = menu.take() {
            pick = menu(ui);
        }
    });
    if let Some(pick) = pick {
        if replace { *value = pick; } else { value.push_str(&pick); }
    }
    *value != before
}

pub(crate) fn flow_multiline_with_vars(ui: &mut Ui, value: &mut String, hint: &str, menu: impl FnOnce(&mut Ui) -> Option<String>) -> bool {
    let before = value.clone();
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 72.0), Sense::hover());
    ui.painter().rect(row, egui::CornerRadius::same(8), hue(ui, Role::SurfaceRaised), Stroke::new(1.0, hue(ui, Role::BuildPanelEdge)), egui::StrokeKind::Inside);
    let edit = egui::Rect::from_min_max(pos2(row.left() + 10.0, row.top() + 4.0), pos2(row.right() - 40.0, row.bottom() - 4.0));
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(("flow_field_multiline", row.min.x.to_bits(), row.min.y.to_bits())).max_rect(edit).layout(egui::Layout::top_down(egui::Align::Min)));
    child.add(egui::TextEdit::multiline(value).frame(false).hint_text(hint).desired_rows(3).margin(egui::Margin::ZERO).desired_width(edit.width()).text_color(hue(&child, Role::Text)));
    let xr = egui::Rect::from_center_size(pos2(row.right() - 16.0, row.top() + 16.0), vec2(28.0, 28.0));
    let resp = ui.interact(xr, ui.id().with(("flow_pick_ml", row.min.x.to_bits(), row.min.y.to_bits())), Sense::click());
    ui.painter().text(xr.center(), egui::Align2::CENTER_CENTER, "{x}", egui::FontId::proportional(11.5), if resp.hovered() { hue(ui, Role::Text) } else { hue(ui, Role::TextMuted) });
    let mut pick = None;
    let mut menu = Some(menu);
    egui::Popup::menu(&resp).width(220.0).show(|ui| {
        if let Some(menu) = menu.take() {
            pick = menu(ui);
        }
    });
    if let Some(pick) = pick {
        value.push_str(&pick);
    }
    *value != before
}

pub(crate) fn flow_bool_row(ui: &mut Ui, label: &str, value: &mut bool) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).color(hue(ui, Role::TextMuted)).size(12.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if crate::editor::property::toggle(ui, value).changed() { changed = true; }
        });
    });
    changed
}

pub(crate) fn flow_section(ui: &mut Ui, title: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(title).color(hue(ui, Role::Text)).font(egui::FontId::new(12.5, crate::render::bold_family())));
    ui.add_space(4.0);
}

pub fn inline_audit(ctx: &egui::Context, target: FlowTarget, picker: bool, pending: bool, open: Option<&str>, trigger_menu: bool, kebab: bool) {
    let id = egui::Id::new(("inline_action", format!("{target:?}")));
    ctx.data_mut(|d| d.insert_temp(id, InlineState { trigger: None, picker, pending, query: String::new(), open: open.map(str::to_string), group: None, trigger_menu, kebab }));
}

fn trigger_cards(editor: &mut Editor, ui: &mut Ui, target: FlowTarget, triggers: &[(Trigger, &'static str, bool)]) -> Option<Option<Trigger>> {
    let used: Vec<(Trigger, &'static str, usize)> = triggers.iter()
        .filter_map(|(t, l, _)| { let n = action_count(&load(editor, &FlowEditor::new(target, *t)).unwrap_or_default()); (n > 0).then_some((*t, *l, n)) }).collect();
    if used.is_empty() { return None; }
    let mut open = None;
    let lucide = |_: char, size: f32| egui::FontId::new(size, egui::FontFamily::Name("lucide-light".into()));
    if used.iter().all(|(t, _, _)| matches!(t, Trigger::Callback(_))) {
        let total: usize = used.iter().map(|(_, _, n)| n).sum();
        let card = egui::Frame::new().stroke(Stroke::new(1.0, hue(ui, Role::Line))).corner_radius(10).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(t!("build-action-open-action-flow-editor")).font(egui::FontId::new(13.0, crate::render::bold_family())).color(hue(ui, Role::Text)));
            ui.label(RichText::new(if total == 1 { t!("build-action-1-action-configured").to_string() } else { t!("build-action-actions-configured", count = total) }).color(hue(ui, Role::TextMuted)).size(12.0));
        }).response;
        ui.painter().text(card.rect.right_center() - egui::vec2(18.0, 0.0), egui::Align2::CENTER_CENTER, '\u{e04d}'.to_string(), lucide('\u{e04d}', 13.0), hue(ui, Role::TextMuted));
        if ui.interact(card.rect, ui.id().with(("open-callback-flow", format!("{target:?}"))), Sense::click()).on_hover_text(t!("build-action-open-action-flow-editor")).clicked() { open = Some(used[0].0); }
        ui.add_space(12.0);
        if crate::editor::property::accent_wide(ui, Some(('\u{e13d}', "lucide-light")), &t!("build-action-add-action")).clicked() { open = Some(used[0].0); }
        return Some(open);
    }
    let mut delete = None;
    for (t, label, n) in &used {
        let label = if *t == PAGE_DISPOSE && matches!(target, FlowTarget::PageLoad(_)) { t!("build-action-on-dispose") } else { (*label).to_string() };
        let card = egui::Frame::new().stroke(Stroke::new(1.0, hue(ui, Role::Line))).corner_radius(10).inner_margin(egui::Margin::symmetric(12, 10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(RichText::new(label.as_str()).font(egui::FontId::new(13.0, crate::render::bold_family())).color(hue(ui, Role::Text)));
            ui.label(RichText::new(actions_label(*n)).color(hue(ui, Role::TextMuted)).size(12.0));
        }).response;
        let kebab = egui::Rect::from_center_size(card.rect.right_center() - egui::vec2(20.0, 0.0), egui::vec2(24.0, 24.0));
        let k = ui.interact(kebab, ui.id().with(("trigger-menu", format!("{target:?}"), label.as_str())), Sense::click());
        ui.painter().text(kebab.center(), egui::Align2::CENTER_CENTER, '\u{e0b7}'.to_string(), lucide('\u{e0b7}', 14.0), hue(ui, Role::TextMuted));
        egui::Popup::menu(&k).show(|ui| {
            if ui.button(t!("build-action-open-action-flow-editor")).clicked() { open = Some(*t); }
            if ui.button(t!("build-action-delete-trigger")).clicked() { delete = Some(*t); }
        });
        if !k.hovered() && ui.interact(card.rect, ui.id().with(("trigger-card", format!("{target:?}"), label.as_str())), Sense::click()).on_hover_text(t!("build-action-open-action-flow-editor")).clicked() { open = Some(*t); }
        ui.add_space(4.0);
    }
    if let Some(t) = delete { remove_flow(editor, target, t); }
    let left: Vec<_> = triggers.iter().filter(|(t, _, _)| !matches!(t, Trigger::Callback(_)) && !used.iter().any(|u| u.0 == *t)).collect();
    if left.is_empty() { return Some(open); }
    let add = crate::editor::property::accent_wide(ui, Some(('\u{e13d}', "lucide-light")), &t!("build-action-add-new-trigger"));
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
    let index = st.trigger.unwrap_or_else(|| triggers.iter().position(|(t, _, ok)| *ok && !list_for(editor, *t).is_empty()).unwrap_or(0));
    let Some(&(trigger, trigger_label, _)) = triggers.get(index) else { return None };
    let mut list = list_for(editor, trigger);
    let count = list.len() + usize::from(st.pending && list.is_empty());
    let mut open_editor = None;
    let sub = if count == 0 { t!("build-action-multiple-actions-conditions-and-loops").to_string() } else if count == 1 { t!("build-action-1-action-configured").into() } else { t!("build-action-actions-configured", count = count) };
    if crate::editor::property::page_tabs::flow_card(ui, ("open-action-flow", format!("{target:?}")), &t!("build-action-open-action-flow-editor"), &sub).clicked() { open_editor = Some(trigger); }
    ui.add_space(13.0);
    if count == 0 {
        if crate::editor::property::page_tabs::accent(ui, ("add-action", format!("{target:?}")), Some(('\u{e13d}', "lucide-light")), &t!("build-action-add-action")).clicked() { st.pending = true; st.picker = true; st.query.clear(); }
        ui.data_mut(|d| d.insert_temp(state_id, st));
        return open_editor;
    }
    ui.horizontal(|ui| {
        ui.label(RichText::new(t!("build-action-define-action")).font(egui::FontId::new(14.0, crate::render::bold_family())).color(hue(ui, Role::Text)));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.label(lucide_rich('\u{e5bf}', 15.0, hue(ui, Role::TextMuted))).on_hover_text(t!("build-action-paste-action")); });
    });
    ui.add_space(10.0);
    let (row, hit) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), Sense::click());
    ui.painter().rect_stroke(row, 8, Stroke::new(1.0, hue(ui, Role::Line)), egui::StrokeKind::Inside);
    let w = ui.painter().layout_no_wrap(trigger_label.to_string(), egui::FontId::proportional(13.0), hue(ui, Role::Text)).size().x;
    ui.painter().text(row.left_center() + egui::vec2(10.0, 0.0), egui::Align2::LEFT_CENTER, trigger_label, egui::FontId::proportional(13.0), hue(ui, Role::Text));
    ui.painter().text(row.left_center() + egui::vec2(20.0 + w, 0.0), egui::Align2::CENTER_CENTER, '\u{e0f9}'.to_string(), egui::FontId::new(12.0, egui::FontFamily::Name("lucide-light".into())), hue(ui, Role::TextMuted));
    ui.painter().text(row.right_center() - egui::vec2(14.0, 0.0), egui::Align2::CENTER_CENTER, '\u{e06d}'.to_string(), egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), hue(ui, Role::TextMuted));
    let menu_id = egui::Popup::default_response_id(&hit);
    if std::mem::take(&mut st.trigger_menu) { egui::Popup::open_id(ui.ctx(), menu_id); }
    egui::Popup::menu(&hit).width(row.width()).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        let qid = ui.make_persistent_id("trigger_query");
        let mut q: String = ui.data(|d| d.get_temp(qid)).unwrap_or_default();
        let r = ui.add(egui::TextEdit::singleline(&mut q).hint_text(t!("build-action-select-trigger-type")).desired_width(row.width() - 24.0));
        if q.is_empty() { r.request_focus(); }
        ui.data_mut(|d| d.insert_temp(qid, q.clone()));
        for (i, (_, label, ok)) in triggers.iter().enumerate().filter(|(_, (_, l, _))| l.to_lowercase().contains(&q.to_lowercase())) {
            let resp = ui.add_enabled(*ok, egui::Button::selectable(i == index, *label));
            let resp = if *ok { resp } else { resp.on_disabled_hover_text(t!("build-action-not-part-of-this-version")) };
            if resp.clicked() { st.trigger = Some(i); ui.close(); }
        }
    });
    ui.add_space(12.0);
    let mut delete = false; let mut copy = false; let mut cut = false; let mut disable = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(t!("build-action-action-1")).font(egui::FontId::new(13.5, crate::render::bold_family())).color(hue(ui, Role::Text)));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let kebab = ui.add(egui::Button::new(lucide_rich('\u{e0b7}', 14.0, hue(ui, Role::TextMuted))).frame(false));
            if std::mem::take(&mut st.kebab) { egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(&kebab)); }
            egui::Popup::menu(&kebab).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                ui.set_min_width(220.0);
                let item = |ui: &mut Ui, glyph: char, label: &str, color: Color32| ui.add(egui::Button::new(RichText::new(format!("{glyph}")).family(egui::FontFamily::Name("lucide-light".into())).color(color)).frame(false)).union(ui.add(egui::Button::new(RichText::new(label).color(color)).frame(false)));
                ui.horizontal(|ui| if item(ui, '\u{e09e}', &t!("build-action-copy-action"), hue(ui, Role::Text)).clicked() { copy = true; ui.close(); });
                ui.horizontal(|ui| { if item(ui, '\u{e412}', &t!("build-action-copy-ai-selector"), hue(ui, Role::Text)).clicked() { copy = true; ui.close(); } ui.label(lucide_rich('\u{e0f9}', 12.0, hue(ui, Role::TextMuted))).on_hover_text(t!("build-action-copies-a-reference-fullapp-s")); });
                ui.horizontal(|ui| if item(ui, '\u{e14e}', &t!("build-action-cut-action"), hue(ui, Role::Text)).clicked() { cut = true; ui.close(); });
                ui.horizontal(|ui| if item(ui, '\u{e051}', &t!("build-action-disable-action"), hue(ui, Role::Text)).clicked() { disable = true; ui.close(); });
                ui.separator();
                ui.horizontal(|ui| if item(ui, '\u{e18e}', &t!("build-action-delete-action"), hue(ui, Role::BuildStudioRed)).clicked() { delete = true; ui.close(); });
            });
            ui.add(egui::Button::new(lucide_rich('\u{e1f9}', 14.0, hue(ui, Role::TextMuted))).frame(false)).on_hover_text(t!("build-action-edit-in-the-action-flow")).clicked().then(|| open_editor = Some(trigger));
        });
    });
    ui.add_space(6.0);
    let first = list.first().cloned();
    let (title, detail) = match (&first, st.pending && list.is_empty()) {
        (_, true) | (None, _) => (t!("build-action-not-defined").to_string(), t!("build-action-not-defined").to_string()),
        (Some(Action::Do(c)), _) => (def(&c.kind).map(|d| d.label.to_string()).unwrap_or_else(|| c.kind.clone()), c.params.get("page").or_else(|| c.params.values().find(|v| !v.is_empty())).map(|v| {
            v.parse::<u64>().ok().and_then(|id| editor.project.page(id)).map(|p| p.name.clone()).unwrap_or_else(|| v.clone())
        }).unwrap_or_default()),
        (Some(other), _) => (format!("{:?}", std::mem::discriminant(other)).replace("Discriminant", "Flow"), t!("build-action-open-the-action-flow-editor").into()),
    };
    let (row, hit) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), Sense::click());
    ui.painter().rect_stroke(row, 8, Stroke::new(1.0, hue(ui, Role::Line)), egui::StrokeKind::Inside);
    let tw = ui.painter().layout_no_wrap(title.clone(), egui::FontId::proportional(13.0), hue(ui, Role::Text)).size().x;
    ui.painter().text(row.left_center() + egui::vec2(10.0, 0.0), egui::Align2::LEFT_CENTER, &title, egui::FontId::proportional(13.0), hue(ui, Role::Text));
    ui.painter().with_clip_rect(row.shrink(2.0)).text(row.left_center() + egui::vec2(18.0 + tw, 0.0), egui::Align2::LEFT_CENTER, &detail, egui::FontId::proportional(13.0), hue(ui, Role::TextMuted));
    ui.painter().text(row.right_center() - egui::vec2(14.0, 0.0), egui::Align2::CENTER_CENTER, '\u{e06d}'.to_string(), egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), hue(ui, Role::TextMuted));
    if hit.clicked() { st.picker = !st.picker; st.query.clear(); }
    let mut chosen: Option<Action> = None;
    if st.picker {
        ui.add_space(-2.0);
        egui::Frame::new().stroke(Stroke::new(1.0, hue(ui, Role::Line))).corner_radius(10).inner_margin(egui::Margin { left: 8, right: 8, top: 7, bottom: 8 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let search = ui.add(egui::TextEdit::singleline(&mut st.query).hint_text(t!("build-action-search-for-action")).desired_width(f32::INFINITY).margin(egui::Margin::symmetric(8, 8)));
            if st.query.is_empty() && !search.has_focus() && ui.memory(|m| m.focused().is_none()) { search.request_focus(); }
            ui.separator();
            let q = st.query.to_lowercase();
            let customs: Vec<String> = editor.project.custom_code.iter().filter(|f| f.category == "Actions").map(|f| f.name.clone()).collect();
            let functions: Vec<String> = editor.project.custom_code.iter().filter(|f| f.category == "Cloud Functions").map(|f| f.name.clone()).collect();
            let edge_functions: Vec<String> = editor.project.custom_code.iter().filter(|f| f.category == crate::action::online::EDGE).map(|f| f.name.clone()).collect();
            ui.spacing_mut().item_spacing.y = 4.0;
            let pick_row = |ui: &mut Ui, indent: f32, glyph: Option<char>, label: &str, chevron: Option<bool>| -> egui::Response {
                let (r, h) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 28.0), Sense::click());
                if h.hovered() { ui.painter().rect_filled(r, 6, hue(ui, Role::SurfaceRaised)); }
                if let Some(g) = glyph { ui.painter().text(r.left_center() + egui::vec2(12.0 + indent, 0.0), egui::Align2::CENTER_CENTER, g.to_string(), egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), hue(ui, Role::TextMuted)); }
                ui.painter().text(r.left_center() + egui::vec2(if glyph.is_some() { 28.0 } else { 12.0 } + indent, 0.0), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(13.0), hue(ui, Role::Text));
                if let Some(open) = chevron { ui.painter().text(r.right_center() - egui::vec2(12.0, 0.0), egui::Align2::CENTER_CENTER, if open { '\u{e06d}' } else { '\u{e06f}' }.to_string(), egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), hue(ui, Role::TextMuted)); }
                h
            };
            for (name, glyph, items) in pick_categories() {
                let matches = |label: &str| q.is_empty() || label.to_lowercase().contains(&q);
                if !q.is_empty() {
                    let cat_matches = matches(name);
                    for item in &items {
                        match item {
                            PickItem::Do(label, key) if cat_matches || matches(label) => if pick_row(ui, 0.0, None, label, None).clicked() { chosen = def(key).map(|d| Action::Do(new_call(d))); },
                            PickItem::Group(group, children) => {
                                let group_matches = cat_matches || matches(group);
                                for (label, key) in children.iter().filter(|(l, _)| group_matches || matches(l)) {
                                    let display = format!("{group} › {label}");
                                    if pick_row(ui, 0.0, None, &display, None).clicked() { chosen = def(key).map(|d| Action::Do(new_call(d))); }
                                }
                            }
                            _ => {}
                        }
                    }
                    if name == "Custom Actions" {
                        for c in customs.iter().filter(|c| cat_matches || matches(c)) {
                            if pick_row(ui, 0.0, None, c, None).clicked() {
                                let mut call = new_call(def("custom_action").unwrap());
                                call.params.insert("name".into(), c.clone());
                                chosen = Some(Action::Do(call));
                            }
                        }
                    }
                    if name == "App Events" {
                        for d in CATALOG.iter() {
                            if d.category != name || (!cat_matches && !matches(d.label)) { continue; }
                            if pick_row(ui, 0.0, None, d.label, None).clicked() { chosen = Some(Action::Do(new_call(d))); }
                        }
                    }
                    if name == "App Action Blocks" {
                        for b in editor.project.action_blocks.iter().filter(|b| cat_matches || matches(&b.name)) {
                            if pick_row(ui, 0.0, None, &b.name, None).clicked() {
                                let mut call = new_call(def("action_block").unwrap());
                                call.params.insert("name".into(), b.name.clone());
                                chosen = Some(Action::Do(call));
                            }
                        }
                    }
                    for (category, kind, list) in [("Firebase Cloud Function", "cloud_function_call", &functions), ("Supabase Edge Function", "supabase_edge_function_call", &edge_functions)] {
                        if name == category {
                            for c in list.iter().filter(|c| cat_matches || matches(c)) {
                                if pick_row(ui, 0.0, None, c, None).clicked() {
                                    let mut call = new_call(def(kind).unwrap());
                                    call.params.insert("name".into(), c.clone());
                                    chosen = Some(Action::Do(call));
                                }
                            }
                            if list.is_empty() && cat_matches {
                                if pick_row(ui, 0.0, None, category, None).clicked() { chosen = def(kind).map(|d| Action::Do(new_call(d))); }
                            }
                        }
                    }
                    continue;
                }
                let open = st.open.as_deref() == Some(name);
                if pick_row(ui, 0.0, Some(glyph), name, Some(open)).clicked() { st.open = if open { None } else { Some(name.to_string()) }; st.group = None; }
                if !open { continue; }
                if name == "Custom Actions" {
                    if pick_row(ui, 12.0, Some('\u{e13d}'), &t!("build-action-create-new-action"), None).clicked() { st.picker = false; editor.left = crate::studio::LeftTab::Pages; }
                    for c in &customs { if pick_row(ui, 12.0, None, c, None).clicked() { let mut call = new_call(def("custom_action").unwrap()); call.params.insert("name".into(), c.clone()); chosen = Some(Action::Do(call)); } }
                }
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
                    app_events: editor.project.app_events.iter().map(|e| (e.name.clone(), e.scope.clone())).collect(),
                    blocks: editor.project.action_blocks.iter().map(|b| b.name.clone()).collect(),
                };
                let mut call = c.clone();
                let vars: Vec<String> = info.app_vars.iter().chain(&info.page_vars).chain(&info.constants).cloned().collect();
                let own = crate::action::online::editor_ui(ui, &mut call, &editor.project, &vars).is_some()
                    || crate::action::backend_editor::editor_ui(ui, &mut call, &editor.project, &vars).is_some();
                for pd in d.params.iter().chain(wants_index(&c).then_some(&INDEX_PARAM)).filter(|_| !own)
                    .filter(|pd| crate::setting::app_setting::push::param_shown(&editor.project, d.id, pd.key))
                    .filter(|pd| crate::action::event_param_shown(&editor.project, &c, pd.key)) {
                    let mut v = call.params.get(pd.key).cloned().unwrap_or_else(|| pd.default.to_string());
                    let before = v.clone();
                    let _ = param_ui(ui, pd, &mut v, &info, (0, pd.key));
                    if v != before { call.params.insert(pd.key.into(), v); }
                }
                if call.kind == "firebase_analytics" {
                    analytics_params_ui(ui, &mut call, &info, 0);
                }
                let mut open_handler = None;
                if call.kind == "add_local_app_event_handler" {
                    if let Some(block) = editor.project.action_blocks.iter().find(|b| b.name == call.get("block")) {
                        if ui.button(t!("build-action-open-action-block")).clicked() { open_handler = Some(block.id); }
                    }
                }
                if call != c { list[0] = Action::Do(call); store(editor, &ed, list.clone()); }
                if let Some(id) = open_handler {
                    editor.flow_editor = Some(FlowEditor::new(FlowTarget::Block(id), Trigger::OnTap));
                }
            }
        }
    }
    ui.data_mut(|d| d.insert_temp(state_id, st));
    open_editor
}

fn picker(ui: &mut Ui, ed: &mut FlowEditor, sources: &[crate::editor::data::sources::SourceFile], project: &Project) -> Option<Action> {
    let mut chosen = None;
    let hint = t!("build-action-search-actions");
    crate::editor::left::search_box(ui, &mut ed.query, &hint);
    ui.add_space(6.0);
    let q = ed.query.to_lowercase();
    let replacing = ed.picking.as_ref().map(|p| p.1).unwrap_or(false);
    if q.is_empty() && !replacing {
        ui.label(RichText::new("CONTROL FLOW").size(11.5).color(hue(ui, Role::TextMuted)).strong());
        ui.horizontal_wrapped(|ui| {
            let mut add = |ui: &mut Ui, label: &str, a: Action| {
                if ui.button(label).clicked() {
                    chosen = Some(a);
                }
            };
            add(ui, &t!("build-action-add-conditional"), Action::Conditional { condition: Condition::default(), then: vec![], else_ifs: vec![], otherwise: vec![] });
            add(ui, &t!("build-action-add-loop"), Action::Loop { condition: Condition::default(), body: vec![] });
            add(ui, &t!("build-action-add-parallel"), Action::Parallel { branches: vec![vec![], vec![]] });
            add(ui, &t!("build-action-try-catch"), Action::TryCatch { body: vec![], catch: vec![] });
            add(ui, &t!("build-action-terminate"), Action::Terminate);
            add(ui, &t!("build-action-break-loop"), Action::LoopBreak);
        });
        ui.add_space(6.0);
    }
    let customs: Vec<String> = sources.iter().filter(|f| f.category == "Actions").map(|f| f.name.clone()).collect();
    let functions: Vec<String> = sources.iter().filter(|f| f.category == "Cloud Functions").map(|f| f.name.clone()).collect();
    let edge: Vec<String> = sources.iter().filter(|f| f.category == crate::action::online::EDGE).map(|f| f.name.clone()).collect();
    egui::ScrollArea::vertical().id_salt("picker").auto_shrink([false, false]).max_height(475.0).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let row = |ui: &mut Ui, indent: f32, glyph: Option<char>, label: &str, chevron: Option<bool>| -> egui::Response {
            let (r, h) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
            if h.hovered() || chevron == Some(true) {
                ui.painter().rect_filled(r, 8, hue(ui, Role::SurfaceRaised));
            }
            if let Some(g) = glyph {
                ui.painter().text(pos2(r.left() + 12.0 + indent, r.center().y), egui::Align2::CENTER_CENTER, g.to_string(), egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), hue(ui, Role::TextMuted));
            }
            let tx = r.left() + if glyph.is_some() { 30.0 } else { 12.0 } + indent;
            ui.painter().with_clip_rect(egui::Rect::from_min_max(pos2(r.left() + 2.0, r.top()), pos2(r.right() - 24.0, r.bottom()))).text(pos2(tx, r.center().y), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(13.0), hue(ui, Role::Text));
            if let Some(open) = chevron {
                ui.painter().text(pos2(r.right() - 14.0, r.center().y), egui::Align2::CENTER_CENTER, if open { '\u{e06d}' } else { '\u{e06f}' }.to_string(), egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), hue(ui, Role::TextMuted));
            }
            h
        };
        let matches = |label: &str| q.is_empty() || label.to_lowercase().contains(&q);
        for (name, glyph, items) in pick_categories() {
            if !q.is_empty() {
                let cat_matches = matches(name);
                for item in &items {
                    match item {
                        PickItem::Do(label, key) if cat_matches || matches(label) => {
                            if row(ui, 0.0, None, label, None).clicked() { chosen = def(key).map(|d| Action::Do(new_call(d))); }
                        }
                        PickItem::Group(group, children) => {
                            let group_matches = cat_matches || matches(group);
                            for (label, key) in children.iter().filter(|(l, _)| group_matches || matches(l)) {
                                let display = format!("{group} › {label}");
                                if row(ui, 0.0, None, &display, None).clicked() { chosen = def(key).map(|d| Action::Do(new_call(d))); }
                            }
                        }
                        _ => {}
                    }
                }
                if name == "Custom Actions" {
                    for c in customs.iter().filter(|c| cat_matches || matches(c)) {
                        if row(ui, 0.0, None, c, None).clicked() {
                            let mut call = new_call(def("custom_action").unwrap());
                            call.params.insert("name".into(), c.clone());
                            chosen = Some(Action::Do(call));
                        }
                    }
                }
                if name == "App Events" {
                    for d in CATALOG.iter() {
                        if d.category != name || (!cat_matches && !matches(d.label)) { continue; }
                        if row(ui, 0.0, None, d.label, None).clicked() { chosen = Some(Action::Do(new_call(d))); }
                    }
                }
                if name == "App Action Blocks" {
                    for b in project.action_blocks.iter().filter(|b| cat_matches || matches(&b.name)) {
                        if row(ui, 0.0, None, &b.name, None).clicked() {
                            let mut call = new_call(def("action_block").unwrap());
                            call.params.insert("name".into(), b.name.clone());
                            chosen = Some(Action::Do(call));
                        }
                    }
                }
                for (category, kind, list) in [("Firebase Cloud Function", "cloud_function_call", &functions), ("Supabase Edge Function", "supabase_edge_function_call", &edge)] {
                    if name == category {
                        for c in list.iter().filter(|c| cat_matches || matches(c)) {
                            if row(ui, 0.0, None, c, None).clicked() {
                                let mut call = new_call(def(kind).unwrap());
                                call.params.insert("name".into(), c.clone());
                                chosen = Some(Action::Do(call));
                            }
                        }
                        if list.is_empty() && cat_matches {
                            if row(ui, 0.0, None, category, None).clicked() { chosen = def(kind).map(|d| Action::Do(new_call(d))); }
                        }
                    }
                }
                continue;
            }
            let open = ed.pick_cat.as_deref() == Some(name);
            if row(ui, 0.0, Some(glyph), name, Some(open)).clicked() {
                ed.pick_cat = if open { None } else { Some(name.to_string()) };
                ed.pick_group = None;
            }
            if !open { continue; }
            if name == "Custom Actions" {
                for c in &customs {
                    if row(ui, 12.0, None, c, None).clicked() {
                        let mut call = new_call(def("custom_action").unwrap());
                        call.params.insert("name".into(), c.clone());
                        chosen = Some(Action::Do(call));
                    }
                }
            }
            if name == "App Events" {
                for d in CATALOG.iter() {
                    if d.category != name { continue; }
                    if row(ui, 12.0, None, d.label, None).clicked() { chosen = Some(Action::Do(new_call(d))); }
                }
            }
            if name == "App Action Blocks" {
                for b in &project.action_blocks {
                    if row(ui, 12.0, None, &b.name, None).clicked() {
                        let mut call = new_call(def("action_block").unwrap());
                        call.params.insert("name".into(), b.name.clone());
                        chosen = Some(Action::Do(call));
                    }
                }
            }
            for (category, kind, list) in [("Firebase Cloud Function", "cloud_function_call", &functions), ("Supabase Edge Function", "supabase_edge_function_call", &edge)] {
                if name == category {
                    for c in list {
                        if row(ui, 12.0, None, c, None).clicked() {
                            let mut call = new_call(def(kind).unwrap());
                            call.params.insert("name".into(), c.clone());
                            chosen = Some(Action::Do(call));
                        }
                    }
                }
            }
            for item in &items {
                match item {
                    PickItem::Do(label, key) => if row(ui, 12.0, None, label, None).clicked() { chosen = def(key).map(|d| Action::Do(new_call(d))); },
                    PickItem::Group(label, children) => {
                        let gopen = ed.pick_group.as_deref() == Some(*label);
                        if row(ui, 12.0, None, label, Some(gopen)).clicked() {
                            ed.pick_group = if gopen { None } else { Some(label.to_string()) };
                        }
                        if gopen {
                            for (l, key) in children.iter() {
                                if row(ui, 28.0, None, l, None).clicked() { chosen = def(key).map(|d| Action::Do(new_call(d))); }
                            }
                        }
                    }
                }
            }
        }
    });
    chosen
}
pub fn editor(schema: &mut SchemaUi, editor: &mut Editor, ctx: &egui::Context) {
    crate::studio::look::over(ctx, || editor_now(schema, editor, ctx));
}

fn editor_now(schema: &mut SchemaUi, editor: &mut Editor, ctx: &egui::Context) {
    let Some(mut ed) = editor.flow_editor.take() else { return };
    let Some(original) = load(editor, &ed) else {
        return;
    };
    let mut list = original.clone();
    normalize(&mut list);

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
        page_vars: if matches!(editor.editing, Editing::Component(_)) { editor.root().map(|n| n.inspector.component_state.iter().map(|v| v.name.clone()).collect()).unwrap_or_default() }
            else { editor.project.page(page_id).map(|p| p.state.iter().map(|v| v.name.clone()).collect()).unwrap_or_default() },
        widgets,
        outputs,
        sources: editor.project.custom_code.clone(),
        languages: crate::localization::codes(&editor.project),
        app_events: editor.project.app_events.iter().map(|e| (e.name.clone(), e.scope.clone())).collect(),
        blocks: editor.project.action_blocks.iter().map(|b| b.name.clone()).collect(),
    };
    let target_name = match ed.target {
        FlowTarget::Widget(id) => editor.find_widget(id).map(|n| n.display_name()).unwrap_or_default(),
        FlowTarget::PageLoad(p) => editor.project.page(p).map(|p| p.name.clone()).unwrap_or_default(),
        FlowTarget::Block(id) => editor.project.action_blocks.iter().find(|b| b.id == id).map(|b| b.name.clone()).unwrap_or_default(),
    };
    let all_triggers: Vec<Trigger> = match ed.target {
        FlowTarget::Widget(id) => editor.find_widget(id).map(crate::editor::property::inspector::triggers).unwrap_or_default(),
        FlowTarget::PageLoad(_) | FlowTarget::Block(_) => vec![],
    };
    let used: Vec<(Trigger, usize)> = match ed.target {
        FlowTarget::Widget(id) => all_triggers.iter().filter_map(|t| {
            let flow = editor.find_widget(id).and_then(|n| n.flows.iter().find(|f| f.trigger == *t));
            (flow.is_some() || ed.trigger == *t).then(|| (*t, flow.map(|f| action_count(&f.actions)).unwrap_or(0)))
        }).collect(),
        FlowTarget::PageLoad(pid) => {
            let page = editor.project.page(pid);
            let load = page.map(|p| action_count(&p.on_load)).unwrap_or(0);
            let dispose = page.map(|p| action_count(&p.on_dispose)).unwrap_or(0);
            [(PAGE_LOAD, load), (PAGE_DISPOSE, dispose)].into_iter().filter(|(t, n)| *n > 0 || ed.trigger == *t).collect()
        }
        FlowTarget::Block(_) => vec![],
    };
    let available: Vec<(Trigger, &'static str, bool)> = all_triggers.iter()
        .filter(|t| !matches!(t, Trigger::Callback(_)) && !used.iter().any(|u| u.0 == **t))
        .map(|t| (*t, t.label(), true))
        .collect();
    let mut issues = 0usize;
    walk(&list, &mut |a| {
        if let Action::Do(c) = a {
            if def(&c.kind).is_none() && !crate::editor::data::custom_classes::is_class_action(&c.kind) {
                issues += 1;
            }
            if matches!(c.kind.as_str(), "custom_action" | "custom_function") {
                let category = if c.kind == "custom_action" { "Actions" } else { "Functions" };
                if !info.sources.iter().any(|f| f.category == category && f.name == c.get("name")) {
                    issues += 1;
                }
            }
        }
    });

    let screen = ctx.content_rect();
    let w = (screen.width() - 150.0).max(900.0);
    let h = (screen.height() - 100.0).max(600.0);
    let left_w = if ed.left_collapsed { 0.0 } else { 300.0 };
    let right_w = if ed.right_collapsed { 0.0 } else { 338.0 };
    let header_h = 52.0;
    let modal_rect = egui::Rect::from_center_size(screen.center(), vec2(w, h));
    let panel_rect = egui::Rect::from_min_size(pos2(modal_rect.right() - 338.0, modal_rect.top() + header_h), vec2(338.0, h - header_h));
    let surface = hue(ctx, Role::BuildActionSurface);
    let edge = hue(ctx, Role::BuildStudioMenuEdge);

    let mut close = false;
    let mut switch_trigger = None;
    let mut add_trigger = None;
    let mut delete_trigger = None;
    let mut ops: Vec<Op> = vec![];
    let mut open_source = None;
    let mut create_source = None;
    let callbacks: Vec<crate::core::model::Variable> = match editor.editing {
        Editing::Component(id) => editor.project.component(id).map(|c| c.root.inspector.component_parameters.iter()
            .filter(|v| v.ty == crate::core::model::VarType::Action).cloned().collect()).unwrap_or_default(),
        _ => vec![],
    };
    let project = editor.project.clone();
    let mut block_meta = match ed.target { FlowTarget::Block(id) => project.action_blocks.iter().find(|b| b.id == id).cloned(), _ => None };
    let mut create_block: Option<(String, Sel)> = None;
    let mut open_block: Option<u64> = None;
    egui::Modal::new(egui::Id::new("flow_editor"))
        .frame(egui::Frame::new().fill(surface).stroke(Stroke::new(1.0, edge)).corner_radius(12).inner_margin(egui::Margin::ZERO))
        .show(ctx, |ui| {
            ui.set_width(w);
            ui.set_height(h);
            let (full, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
            let header = egui::Rect::from_min_size(full.min, vec2(w, header_h));
            let body = egui::Rect::from_min_max(pos2(full.left(), header.bottom()), full.max);
            let left_rect = egui::Rect::from_min_size(body.min, vec2(left_w, body.height()));
            let right_rect = egui::Rect::from_min_size(pos2(body.right() - right_w, body.top()), vec2(right_w, body.height()));
            let center_rect = egui::Rect::from_min_max(pos2(left_rect.right(), body.top()), pos2(right_rect.left(), body.bottom()));
            let painter = ui.painter_at(full);
            painter.rect_filled(center_rect, egui::CornerRadius::same(0), hue(ui, Role::BuildActionWell));
            painter.line_segment([pos2(full.left(), header.bottom()), pos2(full.right(), header.bottom())], Stroke::new(1.0, hue(ui, Role::BuildPanelEdge)));
            if left_w > 0.0 {
                painter.line_segment([pos2(left_rect.right(), header.top()), pos2(left_rect.right(), full.bottom())], Stroke::new(1.0, hue(ui, Role::BuildPanelEdge)));
            }

            if left_w > 0.0 {
                let mut lh = ui.new_child(egui::UiBuilder::new().id_salt("flow_left_header").max_rect(egui::Rect::from_min_size(header.min, vec2(left_w, header_h)).shrink2(vec2(16.0, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
                flow_branch_icon(&mut lh, 17.0);
                lh.add_space(14.0);
                lh.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(RichText::new(t!("build-action-action-flow-editor")).font(egui::FontId::new(14.0, crate::render::bold_family())).color(hue(ui, Role::Text)));
                    ui.label(RichText::new(&target_name).size(12.0).color(hue(ui, Role::TextMuted)));
                });
                lh.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if flow_collapse_button(ui, &t!("build-action-toggle-triggers")).clicked() {
                        ed.left_collapsed = true;
                    }
                });
            }
            {
                let mut rh = ui.new_child(egui::UiBuilder::new().id_salt("flow_right_header").max_rect(egui::Rect::from_min_size(pos2(header.left() + left_w, header.top()), vec2(w - left_w, header_h)).shrink2(vec2(16.0, 0.0))).layout(egui::Layout::right_to_left(egui::Align::Center)));
                if flow_close_button(&mut rh).clicked() {
                    close = true;
                }
                rh.add_space(15.0);
                if flow_panel_button(&mut rh, &t!("build-action-toggle-settings")).clicked() {
                    ed.right_collapsed = !ed.right_collapsed;
                }
                rh.add_space(16.0);
                flow_issues(&mut rh, issues);
                if ed.left_collapsed {
                    rh.add_space(8.0);
                    if flow_panel_button(&mut rh, &t!("build-action-toggle-triggers")).clicked() {
                        ed.left_collapsed = false;
                    }
                }
            }

            if left_w > 0.0 {
                let mut left = ui.new_child(egui::UiBuilder::new().id_salt("flow_left_panel").max_rect(left_rect.shrink2(vec2(16.0, 17.0))).layout(egui::Layout::top_down(egui::Align::Min)));
                left.set_width(left_w - 32.0);
                left.set_min_height(body.height() - 24.0);
                match ed.target {
                    FlowTarget::Block(_) => {
                        if let Some(block) = block_meta.as_mut() { block_settings(&mut left, block); }
                    }
                    _ => {
                        let (row, _) = left.allocate_exact_size(vec2(left.available_width(), 31.0), Sense::hover());
                        let search = egui::Rect::from_min_size(row.min, vec2(row.width() - 39.0, 31.0));
                        let plus = egui::Rect::from_min_size(pos2(search.right() + 8.0, row.top()), vec2(31.0, 31.0));
                        let border = hue(&left, Role::BuildPanelEdge);
                        left.painter().rect(search, egui::CornerRadius::same(8), surface, Stroke::new(1.0, border), egui::StrokeKind::Inside);
                        let icon_at = pos2(search.left() + 15.0, search.center().y);
                        left.painter().circle_stroke(icon_at, 4.5, Stroke::new(1.2, hue(&left, Role::TextMuted)));
                        left.painter().line_segment([icon_at + vec2(3.0, 3.0), icon_at + vec2(7.0, 7.0)], Stroke::new(1.2, hue(&left, Role::TextMuted)));
                        let mut te = left.new_child(egui::UiBuilder::new().id_salt("flow_trigger_search").max_rect(search.shrink2(vec2(29.0, 4.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
                        te.add(egui::TextEdit::singleline(&mut ed.trigger_query).frame(false).hint_text(t!("build-action-search-action-triggers")).desired_width(f32::INFINITY).margin(egui::Margin::ZERO).text_color(hue(&te, Role::Text)));
                        let pr = left.interact(plus, left.id().with("add-trigger"), Sense::click());
                        let pbg = if pr.hovered() { hue(&left, Role::SurfaceRaised) } else { surface };
                        left.painter().rect(plus, egui::CornerRadius::same(8), pbg, Stroke::new(1.0, border), egui::StrokeKind::Inside);
                        left.painter().text(plus.center(), egui::Align2::CENTER_CENTER, "+", egui::FontId::proportional(18.0), hue(&left, Role::Text));
                        pr.clone().on_hover_text(t!("build-action-add-trigger"));
                        egui::Popup::menu(&pr).width(220.0).show(|ui| {
                            for (t, label, ok) in &available {
                                if ui.add_enabled(*ok, egui::Button::new(*label)).clicked() {
                                    add_trigger = Some(*t);
                                    ui.close();
                                }
                            }
                        });
                        left.add_space(8.0);
                        let q = ed.trigger_query.to_lowercase();
                        let shown: Vec<(Trigger, usize)> = used.iter().copied().filter(|(t, _)| q.is_empty() || flow_trigger_label(ed.target, *t).to_lowercase().contains(&q)).collect();
                        for (t, _) in shown {
                            let label = flow_trigger_label(ed.target, t);
                            let (r, resp) = left.allocate_exact_size(vec2(left.available_width(), 31.0), Sense::click());
                            let on = ed.trigger == t;
                            let bg = if on { hue(&left, Role::BuildPanelWell) } else if resp.hovered() { hue(&left, Role::SurfaceRaised) } else { Color32::TRANSPARENT };
                            if on || resp.hovered() {
                                left.painter().rect_filled(r, egui::CornerRadius::same(8), bg);
                            }
                            left.painter().text(pos2(r.left() + 8.0, r.center().y), egui::Align2::LEFT_CENTER, &label, egui::FontId::new(14.0, if on { crate::render::bold_family() } else { egui::FontFamily::Proportional }), if on { hue(&left, Role::Text) } else { hue(&left, Role::TextMuted) });
                            let trash = egui::Rect::from_center_size(pos2(r.right() - 16.0, r.center().y), vec2(22.0, 22.0));
                            let tr = left.interact(trash, left.id().with(("delete-trigger", label.as_str())), Sense::click());
                            if on || resp.hovered() || tr.hovered() {
                                left.painter().text(trash.center(), egui::Align2::CENTER_CENTER, '\u{e18e}'.to_string(), egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), if tr.hovered() { hue(&left, Role::Text) } else { hue(&left, Role::TextMuted) });
                            }
                            if tr.clicked() {
                                delete_trigger = Some(t);
                            } else if resp.clicked() {
                                switch_trigger = Some(t);
                            }
                            left.add_space(4.0);
                        }
                    }
                }
            }

            {
                let mut center = ui.new_child(egui::UiBuilder::new().id_salt("flow_center").max_rect(center_rect).layout(egui::Layout::top_down(egui::Align::Min)));
                let trig = match ed.target {
                    FlowTarget::Widget(_) => flow_trigger_label(ed.target, ed.trigger),
                    FlowTarget::PageLoad(_) if ed.trigger == PAGE_DISPOSE => t!("build-action-on-dispose").to_string(),
                    FlowTarget::PageLoad(_) => t!("build-action-on-page-load").to_string(),
                    FlowTarget::Block(_) => t!("build-action-action-block").to_string(),
                };
                ops = flow_canvas(&mut center, center_rect.size(), &list, &mut ed, &project, &trig);
            }

            if right_w > 0.0 {
                let mut right = ui.new_child(egui::UiBuilder::new().id_salt("flow_right_panel").max_rect(right_rect.shrink2(vec2(12.0, 13.0))).layout(egui::Layout::top_down(egui::Align::Min)));
                right.set_width(right_w - 24.0);
                right.set_max_width(right_w - 24.0);
                right.set_min_height(body.height() - 24.0);
                let full_pick = match ed.picking {
                    Some((_, false)) => true,
                    Some((_, true)) => ed.pick_rect.is_none(),
                    None => false,
                };
                if full_pick {
                    if right.button(t!("build-action-back")).clicked() {
                        ed.picking = None;
                    } else if let Some(new) = picker(&mut right, &mut ed, &info.sources, &project) {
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
                    right.label(RichText::new(t!("build-action-select-an-action-to-change")).color(hue(&right, Role::TextMuted)));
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
                    egui::ScrollArea::vertical().id_salt("props").auto_shrink([false, false]).show(&mut right, |ui| {
                        ui.set_max_width(right_w - 24.0);
                        ui.spacing_mut().interact_size.y = 32.0;
                        let conditional = matches!(a, Action::Conditional { .. });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(if conditional { t!("build-action-set-condition-for-action") } else { t!("build-action-define-action") }).font(egui::FontId::new(14.0, crate::render::bold_family())).color(hue(ui, Role::Text)));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.add(egui::Button::new(lucide_rich('\u{e09e}', 14.0, hue(ui, Role::TextMuted))).frame(false)).on_hover_text(t!("build-action-copy-action")).clicked() {
                                    ui.ctx().copy_text(serde_json::to_string(a).unwrap_or_default());
                                }
                            });
                        });
                        ui.add_space(7.0);
                        let label = ed.sel_label.clone().unwrap_or_else(|| a.title().to_string());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(label).font(egui::FontId::new(14.0, crate::render::bold_family())).color(hue(ui, Role::Text)));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let kebab = ui.add(egui::Button::new(lucide_rich('\u{e0b7}', 14.0, hue(ui, Role::TextMuted))).frame(false));
                                egui::Popup::menu(&kebab).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                                    ui.set_min_width(170.0);
                                    if ui.button(t!("build-action-duplicate")).clicked() { dup = true; ui.close(); }
                                    if ui.button(t!("build-action-move-up")).clicked() { mv = -1; ui.close(); }
                                    if ui.button(t!("build-action-move-down")).clicked() { mv = 1; ui.close(); }
                                    if matches!(a, Action::Do(_)) {
                                        let disabled = matches!(a, Action::Do(c) if c.disabled);
                                        if ui.button(if disabled { t!("build-action-enable") } else { t!("build-action-disable") }).clicked() {
                                            if let Action::Do(c) = a { c.disabled = !c.disabled; }
                                            ui.close();
                                        }
                                    }
                                    ui.separator();
                                    if ui.button(RichText::new(t!("build-action-delete")).color(hue(ui, Role::BuildStudioRed))).clicked() { remove = true; ui.close(); }
                                });
                                if flow_pencil_button(ui).on_hover_text(t!("build-action-change")).clicked() {
                                    change = true;
                                }
                            });
                        });
                        ui.add_space(2.0);
                        match a {
                            Action::Do(c) => {
                                let captured = matches!(c.kind.as_str(), "custom_action" | "action_block" | "navigate_to" | "play_sound" | "informational_dialog");
                                if captured {
                                    let res = crate::action::ff_panel::action_form(ui, c, &info, &project, &callbacks, &sel);
                                    if res.change { change = true; }
                                    if let Some(rect) = res.pick {
                                        ed.picking = Some((sel.clone(), true));
                                        ed.pick_rect = Some(rect);
                                        ed.pick_open = true;
                                        ed.query.clear();
                                        ed.pick_cat = None;
                                        ed.pick_group = None;
                                    }
                                    if res.open_source.is_some() { open_source = res.open_source; }
                                    if res.create_source.is_some() { create_source = res.create_source; }
                                    if res.open_block.is_some() { open_block = res.open_block; }
                                    if res.create_block.is_some() { create_block = res.create_block; }
                                } else {
                                    let pick = crate::action::ff_panel::top_select(ui, c, &project);
                                    if pick.clicked() {
                                        change = true;
                                        ed.picking = Some((sel.clone(), true));
                                        ed.pick_rect = Some(pick.rect);
                                        ed.pick_open = true;
                                        ed.query.clear();
                                        ed.pick_cat = None;
                                        ed.pick_group = None;
                                    }
                                    ui.add_space(7.0);
                                    if let Some(d) = def(&c.kind) {
                                    if c.kind == "custom_action" || c.kind == "custom_function" {
                                        let category = if c.kind == "custom_action" { "Actions" } else { "Functions" };
                                        let name = c.params.entry("name".into()).or_default();
                                        ui.label(RichText::new(crate::editor::code::custom::label(category)).color(hue(ui, Role::TextMuted)));
                                        egui::ComboBox::from_id_salt("custom_source").selected_text(if name.is_empty() { t!("build-action-choose") } else { name.as_str().to_string() }).width(flow_width(ui)).show_ui(ui, |ui| {
                                            for file in info.sources.iter().filter(|f| f.category == category) { ui.selectable_value(name, file.name.clone(), &file.name); }
                                        });
                                        let file = info.sources.iter().enumerate().find(|(_, f)| f.category == category && f.name == *name);
                                        if let Some((idx, file)) = file {
                                            if ui.add_sized([flow_width(ui), 32.0], egui::Button::new(t!("build-action-open-code"))).clicked() { open_source = Some(idx); }
                                            let vars: Vec<_> = info.app_vars.iter().chain(&info.page_vars).chain(&info.outputs).chain(info.inputs.iter().map(|i| &i.2)).cloned().collect();
                                            crate::editor::code::custom::arguments_ui(ui, file, &mut c.params, "arg:", &vars);
                                            ui.label(RichText::new(t!("build-action-runs-in-dart-preview-local")).color(hue(ui, Role::TextMuted)).size(11.5));
                                        } else { ui.colored_label(hue(ui, Role::BuildStudioRed), t!("build-action-select-an-existing-definition-or")); }
                                        if ui.add_sized([flow_width(ui), 32.0], egui::Button::new(t!("build-action-create-new-definition"))).clicked() { create_source = Some((category.to_string(), sel.clone())); }
                                    } else if crate::editor::data::custom_classes::is_class_action(&c.kind) {
                                        let vars: Vec<_> = info.app_vars.iter().chain(&info.page_vars).chain(&info.outputs).chain(info.inputs.iter().map(|i| &i.2)).cloned().collect();
                                        crate::editor::data::custom_classes::editor_ui(ui, c, &info.sources, &vars);
                                    } else if {
                                        let vars: Vec<_> = info.app_vars.iter().chain(&info.page_vars).chain(&info.constants).chain(&info.outputs).chain(info.inputs.iter().map(|i| &i.2)).cloned().collect();
                                        crate::action::online::editor_ui(ui, c, &project, &vars).is_some() || crate::action::backend_editor::editor_ui(ui, c, &project, &vars).is_some()
                                    } {
                                    } else {
                                        let animate = c.params.get("animate").map(String::as_str).unwrap_or("true") == "true";
                                        let scoped = (d.id == "scroll_to_index").then(|| Info { widgets: info.widgets.iter().filter(|w| info.index_lists.contains(&w.0)).cloned().collect(), ..info.clone() });
                                        for pd in d.params {
                                            if !crate::setting::app_setting::push::param_shown(&project, d.id, pd.key) { continue; }
                                            if !crate::action::event_param_shown(&project, c, pd.key) { continue; }
                                            if d.id == "scroll_to_index" && matches!(pd.key, "duration" | "curve") && !animate {
                                                continue;
                                            }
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
                                            if d.id == "update_app_state" && pd.key == "value" && op_of(c.get("op")).is_list_op() && !op_of(c.get("op")).needs_value() {
                                                continue;
                                            }
                                            if pd.key == "value" && state_field_type(&project, c, c.get("variable")) == Some(VarType::Boolean) && crate::core::bindings::bound(c.get("value")).is_none() {
                                                ui.label(RichText::new(pd.label).color(hue(ui, Role::TextMuted)).size(12.5));
                                                let v = c.params.entry(pd.key.to_string()).or_insert_with(|| "false".into());
                                                boolean_value_ui(ui, v);
                                                continue;
                                            }
                                            let v = c.params.entry(pd.key.to_string()).or_insert_with(|| pd.default.to_string());
                                            if let Some(idx) = param_ui(ui, pd, v, scoped.as_ref().unwrap_or(&info), (sel.idx, pd.key)) { open_source = Some(idx); }
                                        }
                                        if wants_index(c) {
                                            let v = c.params.entry(INDEX_PARAM.key.to_string()).or_default();
                                            if let Some(idx) = param_ui(ui, &INDEX_PARAM, v, scoped.as_ref().unwrap_or(&info), (sel.idx, INDEX_PARAM.key)) { open_source = Some(idx); }
                                        }
                                        if matches!(c.kind.as_str(), "update_app_state" | "update_page_state" | "update_component_state") {
                                            more_fields_ui(ui, c, &project);
                                        }
                                        if c.kind == "add_local_app_event_handler" {
                                            if let Some(block) = project.action_blocks.iter().find(|b| b.name == c.get("block")) {
                                                if ui.add_sized([flow_width(ui), 32.0], egui::Button::new(t!("build-action-open-action-block"))).clicked() {
                                                    open_block = Some(block.id);
                                                }
                                            }
                                        }
                                    }
                                    if c.kind == "action_block" {
                                        match project.action_blocks.iter().find(|b| b.name == c.get("name")) {
                                            Some(block) => {
                                                let params: Vec<(String, String)> = block.params.iter().map(|v| (v.name.clone(), v.ty.label().to_string())).collect();
                                                named_values_ui(ui, c, "arg:", &params);
                                                if ui.add_sized([flow_width(ui), 32.0], egui::Button::new(t!("build-action-open-action-block"))).clicked() { open_block = Some(block.id); }
                                            }
                                            None => {
                                                if project.action_blocks.is_empty() { ui.label(RichText::new(t!("build-action-no-action-blocks-yet")).color(hue(ui, Role::TextMuted)).size(11.5)); }
                                                if ui.add_sized([flow_width(ui), 32.0], egui::Button::new(t!("build-action-create-action-block"))).clicked() { create_block = Some((c.get("name").to_string(), sel.clone())); }
                                            }
                                        }
                                    }
                                    if c.kind == "navigate_to" {
                                        let params: Vec<(String, String)> = project.page(c.get("page").parse().unwrap_or(0)).map(|p| p.params.iter().map(|v| (v.name.clone(), v.ty.label().to_string())).collect()).unwrap_or_default();
                                        if !params.is_empty() { ui.label(RichText::new(t!("build-action-parameters")).strong()); }
                                        named_values_ui(ui, c, "arg:", &params);
                                    }
                                    if c.kind == "bottom_sheet" {
                                        let params: Vec<(String, String)> = project.component(c.get("component").parse().unwrap_or(0)).map(|x| x.root.inspector.component_parameters.iter()
                                            .filter(|v| !matches!(v.ty, VarType::Action | VarType::ChildWidget)).map(|v| (v.name.clone(), v.ty.label().to_string())).collect()).unwrap_or_default();
                                        if !params.is_empty() { ui.label(RichText::new(t!("build-action-parameters")).strong()); }
                                        named_values_ui(ui, c, "arg:", &params);
                                    }
                                    if c.kind == "firebase_analytics" {
                                        analytics_params_ui(ui, c, &info, sel.idx);
                                    }
                                    if c.kind == "execute_callback" {
                                        match callbacks.iter().find(|v| v.name == c.get("name")) {
                                            Some(callback) => for a in &callback.action_args {
                                                flow_label(ui, &format!("{} ({})", a.name, a.ty.label()));
                                                let value = c.params.entry(format!("arg:{}", a.name)).or_default();
                                                flow_text(ui, value, "");
                                                ui.add_space(8.0);
                                            },
                                            None if !callbacks.is_empty() => {
                                                let names: Vec<&str> = callbacks.iter().map(|v| v.name.as_str()).collect();
                                                ui.label(RichText::new(t!("build-action-action-parameters", names = names.join(", "))).color(hue(ui, Role::TextMuted)).size(11.5));
                                            }
                                            None => {}
                                        }
                                    }
                                    let returns_value = if crate::editor::data::custom_classes::is_class_action(&c.kind) { crate::editor::data::custom_classes::returns_value(c, &info.sources) } else { info.sources.iter().find(|f| f.name == c.get("name") && ((c.kind == "custom_action" && f.category == "Actions") || (c.kind == "custom_function" && f.category == "Functions"))).map(|f| f.return_type != "void").unwrap_or(true) };
                                    if d.output.is_some() && returns_value {
                                        ui.separator();
                                        flow_label(ui, &t!("build-action-action-output-variable-name"));
                                        flow_text(ui, &mut c.output, "");
                                        ui.add_space(4.0);
                                        ui.label(RichText::new(t!("build-action-later-actions-and-conditions-can")).color(hue(ui, Role::TextMuted)).size(11.5));
                                    }
                                }
                            }
                            }
                            Action::Conditional { condition, else_ifs, .. } => {
                                ui.add_space(4.0);
                                let multiple = !condition.extra.is_empty();
                                let mut m = multiple;
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(t!("build-action-multiple-conditions")).color(hue(ui, Role::TextMuted)).size(14.0));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if flow_switch(ui, m).clicked() { m = !m; }
                                    });
                                });
                                if m != multiple {
                                    if m { condition.extra.push(Condition::default()); } else { condition.extra.clear(); }
                                }
                                let n = 1 + condition.extra.len();
                                let operator = if condition.any { t!("build-action-or") } else { t!("build-action-and") };
                                let summary = if n <= 1 { t!("build-action-one-condition").to_string() } else { t!("build-action-condition-count", count = n, operator = operator).to_string() };
                                ui.add_space(7.0);
                                if flow_condition_summary(ui, &summary).clicked() {
                                    ed.condition_backup = Some(condition.clone());
                                    ed.conditions_open = true;
                                }
                                ui.add_space(10.0);
                                let _ = else_ifs;
                            }
                            Action::Loop { condition, .. } => {
                                condition_ui(ui, condition, &info, "Condition", "loop");
                                ui.label(RichText::new(t!("build-action-repeats-the-loop-body-while")).color(hue(ui, Role::TextMuted)).size(11.5));
                            }
                            Action::Parallel { branches } => {
                                ui.label(RichText::new(t!("build-action-every-branch-starts-at-the")).color(hue(ui, Role::TextMuted)));
                                ui.horizontal(|ui| {
                                    if ui.button(t!("build-action-add-branch")).clicked() {
                                        branches.push(vec![]);
                                    }
                                    if branches.len() > 2 && ui.button(t!("build-action-remove-last-branch")).clicked() {
                                        branches.pop();
                                    }
                                });
                            }
                            Action::TryCatch { .. } => {
                                ui.label(RichText::new(t!("build-action-if-an-action-in-try")).color(hue(ui, Role::TextMuted)));
                            }
                            Action::Terminate => {
                                ui.label(RichText::new(t!("build-action-stops-this-action-flow-here")).color(hue(ui, Role::TextMuted)));
                            }
                            Action::LoopBreak => {
                                ui.label(RichText::new(t!("build-action-leaves-the-loop-it-is")).color(hue(ui, Role::TextMuted)));
                            }
                            _ => {}
                        }
                    });
                }
                if let Some((at, true)) = ed.picking.clone() {
                    if let Some(rect) = ed.pick_rect {
                        let anchor = right.interact(rect, right.id().with("ff_pick_anchor"), Sense::click());
                        let mut open = ed.pick_open;
                        let mut chosen = None;
                        egui::Popup::menu(&anchor).id(right.id().with("ff_pick_menu")).open_bool(&mut open).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).gap(5.0).width(313.0).show(|ui| {
                            ui.set_min_width(313.0);
                            ui.set_max_width(313.0);
                            chosen = picker(ui, &mut ed, &info.sources, &project);
                        });
                        ed.pick_open = open;
                        if let Some(new) = chosen {
                            if let Some(l) = list_mut(&mut list, &at.path) {
                                let mut new = added(new).into_iter();
                                let first = new.next().unwrap();
                                let at_idx = if at.idx < l.len() {
                                    l[at.idx] = first;
                                    at.idx
                                } else {
                                    l.insert(at.idx.min(l.len()), first);
                                    at.idx.min(l.len() - 1)
                                };
                                for (i, a) in new.enumerate() { l.insert(at_idx + 1 + i, a); }
                                ed.sel = Some(at);
                            }
                            ed.picking = None;
                            ed.pick_rect = None;
                            ed.pick_open = false;
                        } else if !open {
                            ed.picking = None;
                            ed.pick_rect = None;
                        }
                    }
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
            }
        });
    if ed.conditions_open {
        if let Some(sel) = ed.sel.clone() {
            if let Some(Action::Conditional { condition, .. }) = list_mut(&mut list, &sel.path).and_then(|l| l.get_mut(sel.idx)) {
                let n = 1 + condition.extra.len();
                let operator = if condition.any { t!("build-action-or") } else { t!("build-action-and") };
                let summary = if n <= 1 { t!("build-action-one-condition").to_string() } else { t!("build-action-condition-count", count = n, operator = operator).to_string() };
                let backup = ed.condition_backup.clone();
                let outcome = crate::action::ff_panel::condition_dialog(ctx, panel_rect, &summary, condition, &info, &mut ed.conditions_open, &mut ed.condition_edit);
                if outcome == Some(false) {
                    if let Some(b) = backup { *condition = b; }
                }
                if outcome.is_some() { ed.condition_backup = None; }
            } else {
                ed.conditions_open = false;
                ed.condition_edit = None;
            }
        }
    }
    if let Some(sel) = ed.sel.clone() {
        if !ctx.wants_keyboard_input() && ctx.input(|i| i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace)) {
            ops.push(Op::Delete(sel));
        }
    }
    if let Some(t) = add_trigger {
        if let FlowTarget::Widget(id) = ed.target {
            if let Some(n) = editor.find_widget_mut(id).as_deref_mut() {
                if !n.flows.iter().any(|f| f.trigger == t) {
                    n.flows.push(ActionFlow { trigger: t, actions: vec![] });
                }
            }
        }
        switch_trigger = Some(t);
    }
    if let Some(t) = delete_trigger {
        remove_flow(editor, ed.target, t);
        if ed.trigger == t {
            let next = match ed.target {
                FlowTarget::Widget(id) => editor.find_widget(id).and_then(|n| n.flows.first().map(|f| f.trigger)),
                FlowTarget::PageLoad(pid) => editor.project.page(pid).and_then(|p| if !p.on_load.is_empty() { Some(PAGE_LOAD) } else if !p.on_dispose.is_empty() { Some(PAGE_DISPOSE) } else { None }),
                FlowTarget::Block(_) => None,
            };
            match next {
                Some(t) => switch_trigger = Some(t),
                None => close = true,
            }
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
        ed.fit = false;
        ed.laid_out = false;
        ed.conditions_open = false;
        ed.condition_edit = None;
        ed.sel_label = None;
    }
    if !close && !ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        editor.flow_editor = Some(ed);
    }
}

fn flow_trigger_label(target: FlowTarget, t: Trigger) -> String {
    match target {
        FlowTarget::PageLoad(_) if t == PAGE_DISPOSE => t!("build-action-on-dispose").to_string(),
        FlowTarget::PageLoad(_) => t!("build-action-on-page-load").to_string(),
        _ => t.label().to_string(),
    }
}

fn flow_condition_summary(ui: &mut Ui, text: &str) -> egui::Response {
    let resp = ui.add(egui::Button::new("").frame(false).min_size(vec2(ui.available_width(), 32.0)));
    let r = resp.rect;
    ui.painter().rect(r, egui::CornerRadius::same(8), Color32::TRANSPARENT, Stroke::new(1.0, hue(ui, Role::BuildPanelEdge)), egui::StrokeKind::Inside);
    let icon = egui::Rect::from_center_size(pos2(r.left() + 18.0, r.center().y), vec2(13.0, 11.0));
    ui.painter().rect_stroke(icon, egui::CornerRadius::same(2), Stroke::new(1.0, hue(ui, Role::TextMuted)), egui::StrokeKind::Inside);
    ui.painter().line_segment([pos2(icon.left() + 3.0, icon.center().y - 2.0), pos2(icon.right() - 3.0, icon.center().y - 2.0)], Stroke::new(1.0, hue(ui, Role::TextMuted)));
    ui.painter().line_segment([pos2(icon.left() + 3.0, icon.center().y + 2.0), pos2(icon.right() - 5.0, icon.center().y + 2.0)], Stroke::new(1.0, hue(ui, Role::TextMuted)));
    ui.painter().text(pos2(r.left() + 34.0, r.center().y), egui::Align2::LEFT_CENTER, text, egui::FontId::proportional(14.0), hue(ui, Role::BuildActionDetail));
    ui.painter().text(pos2(r.right() - 16.0, r.center().y), egui::Align2::CENTER_CENTER, '\u{e1f9}'.to_string(), egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), hue(ui, Role::TextMuted));
    resp
}

fn flow_switch(ui: &mut Ui, on: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(30.0, 18.0), Sense::click());
    ui.painter().rect_filled(r, egui::CornerRadius::same(9), hue(ui, Role::BuildPanelEdge));
    let knob = pos2(if on { r.right() - 9.0 } else { r.left() + 9.0 }, r.center().y);
    ui.painter().circle_filled(knob, 6.5, Color32::WHITE);
    resp
}

fn flow_pencil_button(ui: &mut Ui) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, egui::CornerRadius::same(4), hue(ui, Role::SurfaceRaised));
    }
    let color = if resp.hovered() { hue(ui, Role::Text) } else { hue(ui, Role::TextMuted) };
    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, '\u{e1f9}'.to_string(), egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), color);
    resp
}

fn flow_branch_icon(ui: &mut Ui, size: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    let c = r.center();
    let k = size / 22.0;
    let col = hue(ui, Role::TextMuted);
    let stroke = Stroke::new(1.3 * k, col);
    let top = pos2(c.x - 5.0 * k, c.y - 5.0 * k);
    let bottom = pos2(c.x - 5.0 * k, c.y + 5.0 * k);
    let right = pos2(c.x + 5.0 * k, c.y);
    let joint = pos2(c.x + 1.0 * k, c.y);
    ui.painter().line_segment([top, joint], stroke);
    ui.painter().line_segment([bottom, joint], stroke);
    ui.painter().line_segment([joint, right], stroke);
    ui.painter().circle_stroke(top, 2.0 * k, stroke);
    ui.painter().circle_stroke(bottom, 2.0 * k, stroke);
    ui.painter().circle_stroke(right, 2.0 * k, stroke);
}

fn flow_icon_frame(ui: &mut Ui, size: egui::Vec2) -> (egui::Rect, egui::Response) {
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    let bg = if resp.hovered() { hue(ui, Role::SurfaceRaised) } else { hue(ui, Role::SurfacePanel) };
    ui.painter().rect(r, egui::CornerRadius::same(8), bg, Stroke::new(1.0, hue(ui, Role::BuildPanelEdge)), egui::StrokeKind::Inside);
    (r, resp)
}

fn flow_close_button(ui: &mut Ui) -> egui::Response {
    let (r, resp) = flow_icon_frame(ui, vec2(63.0, 32.0));
    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, t!("close"), egui::FontId::proportional(12.5), hue(ui, Role::Text));
    resp
}

fn flow_panel_button(ui: &mut Ui, tip: &str) -> egui::Response {
    let (r, resp) = flow_icon_frame(ui, vec2(32.0, 32.0));
    let c = r.center();
    let col = hue(ui, Role::Text);
    let body = egui::Rect::from_center_size(c, vec2(15.0, 12.0));
    ui.painter().rect_stroke(body, egui::CornerRadius::same(2), Stroke::new(1.2, col), egui::StrokeKind::Inside);
    ui.painter().line_segment([pos2(body.center().x - 3.0, body.top()), pos2(body.center().x - 3.0, body.bottom())], Stroke::new(1.2, col));
    ui.painter().rect_filled(egui::Rect::from_min_size(pos2(body.center().x - 1.5, body.top() + 3.0), vec2(4.0, 4.0)), egui::CornerRadius::same(1), col);
    resp.on_hover_text(tip)
}

fn flow_collapse_button(ui: &mut Ui, tip: &str) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, egui::CornerRadius::same(6), hue(ui, Role::SurfaceRaised));
    }
    let c = r.center();
    let col = hue(ui, Role::TextMuted);
    ui.painter().line_segment([pos2(c.x - 5.0, c.y - 6.0), pos2(c.x - 5.0, c.y + 6.0)], Stroke::new(1.2, col));
    ui.painter().add(egui::Shape::convex_polygon(vec![pos2(c.x + 2.0, c.y - 4.0), pos2(c.x + 2.0, c.y + 4.0), pos2(c.x - 2.0, c.y)], col, Stroke::NONE));
    resp.on_hover_text(tip)
}

fn flow_issues(ui: &mut Ui, issues: usize) {
    let (text, color) = if issues == 0 {
        (t!("build-action-no-issues").to_string(), hue(ui, Role::BuildEditorSuccess))
    } else if issues == 1 {
        (t!("build-action-one-issue").to_string(), hue(ui, Role::BuildStudioRed))
    } else {
        (t!("build-action-issues", count = issues).to_string(), hue(ui, Role::BuildStudioRed))
    };
    let width = ui.painter().layout_no_wrap(text.clone(), egui::FontId::proportional(12.0), color).size().x + 20.0;
    let (r, _) = ui.allocate_exact_size(vec2(width, 24.0), Sense::hover());
    let at = pos2(r.left() + 7.0, r.center().y);
    if issues == 0 {
        ui.painter().circle_stroke(at, 7.0, Stroke::new(1.2, color));
        ui.painter().text(at, egui::Align2::CENTER_CENTER, "✓", egui::FontId::proportional(9.0), color);
    } else {
        ui.painter().circle_filled(at, 7.0, color);
        ui.painter().text(at, egui::Align2::CENTER_CENTER, "!", egui::FontId::proportional(9.0), Color32::WHITE);
    }
    ui.painter().text(pos2(r.left() + 16.0, r.center().y), egui::Align2::LEFT_CENTER, text, egui::FontId::proportional(12.0), color);
}

fn block_settings(ui: &mut Ui, block: &mut crate::core::model::ActionBlock) {
    use crate::core::model::{VarType, Variable};
    egui::ScrollArea::vertical().id_salt("block-settings").auto_shrink([false, false]).show(ui, |ui| {
        ui.label(RichText::new(t!("build-action-action-block-name-required")).color(hue(ui, Role::TextMuted)).size(12.0));
        let mut name = block.name.clone();
        if ui.add(egui::TextEdit::singleline(&mut name).desired_width(180.0)).changed() && !ident(&name).is_empty() { block.name = ident(&name); }
        ui.label(RichText::new(t!("build-action-action-block-description-optional")).color(hue(ui, Role::TextMuted)).size(12.0));
        ui.add(egui::TextEdit::multiline(&mut block.description).desired_rows(2).desired_width(180.0));
        ui.add_space(8.0);
        ui.label(RichText::new(t!("build-action-define-parameters-that-can-be")).color(hue(ui, Role::TextMuted)).size(11.5));
        let mut remove = None;
        for (i, v) in block.params.iter_mut().enumerate() {
            ui.push_id(("block-param", i), |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t!("build-action-block-parameter-number", number = i + 1)).size(12.0).strong());
                    if ui.small_button("✕").clicked() { remove = Some(i); }
                });
                ui.add(egui::TextEdit::singleline(&mut v.name).hint_text(t!("build-action-parameter-name")).desired_width(180.0));
                egui::ComboBox::from_id_salt("type").width(180.0).selected_text(v.ty.label()).show_ui(ui, |ui| {
                    for ty in VarType::ALL { ui.selectable_value(&mut v.ty, ty, ty.label()); }
                });
                ui.horizontal(|ui| {
                    ui.checkbox(&mut v.is_list, t!("build-action-is-list"));
                    let mut nullable = !v.required;
                    if ui.checkbox(&mut nullable, t!("build-action-nullable")).changed() { v.required = !nullable; }
                });
            });
        }
        if let Some(i) = remove { block.params.remove(i); }
        if ui.button(t!("build-action-add-parameter")).clicked() {
            let mut v = Variable::new(&format!("param{}", block.params.len() + 1), VarType::String, "");
            v.required = false;
            block.params.push(v);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn a_widget_trigger_survives_while_empty_and_leaves_with_its_flow() {
        let ctx = egui::Context::default();
        let mut app = crate::studio::FlowApp::for_test_sample(&ctx);
        let mut project = Project::blank("Empty trigger");
        let mut button = Node::new(Kind::Button);
        button.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::NavigateBack] });
        let id = button.id;
        project.pages[0].root.children.push(button);
        app.open_project(project, None);
        store(&mut app, &FlowEditor::new(FlowTarget::Widget(id), Trigger::OnTap), vec![]);
        let node = app.find_widget(id).unwrap();
        assert!(node.flows.iter().any(|f| f.trigger == Trigger::OnTap && f.actions.is_empty()), "clearing a trigger keeps it, as FlutterFlow does");
        remove_flow(&mut app, FlowTarget::Widget(id), Trigger::OnTap);
        assert!(app.find_widget(id).unwrap().flows.is_empty(), "the trash icon removes the trigger itself");
    }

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

    #[test]
    fn app_state_operations_are_the_model_s() {
        assert_eq!(APP_OPS, StateOp::ALL.map(StateOp::label));
        for op in StateOp::ALL {
            assert_eq!(op_of(op.label()), op);
        }
    }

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
        assert_eq!(code.matches("safeSetState(() {});").count(), 0);
        let issues: Vec<String> = p.pages[0].root.children.iter().flat_map(|n| &n.flows).flat_map(|f| &f.actions).flat_map(|a| problems(a, &p)).collect();
        assert!(issues.is_empty(), "{issues:?}");
        let old = r#"{"UpdateAppState":{"variable":"count","op":"Increment","value":"1"}}"#;
        let a: Action = serde_json::from_str(old).unwrap();
        assert_eq!(serde_json::to_string(&a).unwrap(), old);
        assert_eq!(to_call(&a).unwrap().params.len(), 3);
        let at = Action::UpdateAppState { variable: "items".into(), op: StateOp::InsertAtIndex, value: "x".into(), index: "2".into() };
        assert_eq!(serde_json::to_string(&at).unwrap(), r#"{"UpdateAppState":{"variable":"items","op":"InsertAtIndex","value":"x","index":"2"}}"#);
        assert_eq!(to_legacy(&to_call(&at).unwrap()), Some(at));
    }

    #[test]
    fn list_operations_say_what_they_miss() {
        let p = list_operations_project();
        let on = |variable: &str, op: StateOp, index: &str| problems(&Action::Do(to_call(&Action::UpdateAppState { variable: variable.into(), op, value: "x".into(), index: index.into() }).unwrap()), &p);
        assert_eq!(on("newItem", StateOp::AddToList, ""), ["Update App State: Add to List needs a list variable, and \"newItem\" isn't one"]);
        assert_eq!(on("items", StateOp::RemoveAtIndex, ""), ["Update App State: Remove from Index needs an index"]);
        assert!(on("items", StateOp::RemoveAtIndex, "0").is_empty() && on("newItem", StateOp::Set, "").is_empty());
        assert_eq!(crate::export::codegen::list_update_dart(&p, "newItem", StateOp::AddToList, "x", ""), "// Update App State: Add to List needs a list variable");
    }

    #[test]
    fn list_operations_run_in_the_preview() {
        let s = |cur: &str, op, value: &str, index: &str| list_update(cur, VarType::String, op, value, index);
        assert_eq!(s(r#"["a"]"#, StateOp::AddToList, "b", ""), r#"["a","b"]"#);
        assert_eq!(s(r#"["a","b","a"]"#, StateOp::RemoveFromList, "a", ""), r#"["b","a"]"#);
        assert_eq!(s(r#"["a","b"]"#, StateOp::RemoveAtIndex, "", "0"), r#"["b"]"#);
        assert_eq!(s(r#"["a","b"]"#, StateOp::InsertAtIndex, "c", "1"), r#"["a","c","b"]"#);
        assert_eq!(s(r#"["a","b"]"#, StateOp::SetAtIndex, "c", "1"), r#"["a","c"]"#);
        assert_eq!(s(r#"["a","b"]"#, StateOp::ClearList, "", ""), "[]");
        assert_eq!(s(r#"["a"]"#, StateOp::RemoveAtIndex, "", "5"), r#"["a"]"#);
        assert_eq!(list_update("[1,2]", VarType::Integer, StateOp::AddToList, "3", ""), "[1,2,3]");
    }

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
        assert_eq!(lines("upload_signature", &[("widget", "7")]), "dynamic uploadedSignatureUrl;");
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
    fn trigger_app_event_fields_follow_the_selected_event() {
        let mut project = Project::blank("Event actions");
        project.data_types.push(DataType { name: "Cart".into(), fields: vec![], folder: String::new() });
        project.app_events.push(crate::editor::data::schema::AppEvent { name: "ping".into(), scope: "GLOBAL".into(), data_type: "Cart".into(), nullable: true, ..Default::default() });
        project.app_events.push(crate::editor::data::schema::AppEvent { name: "refresh".into(), scope: "LOCAL".into(), ..Default::default() });
        let call = |event: &str, debug: &str| {
            let mut c = new_call(def("trigger_app_event").unwrap());
            c.params.insert("event".into(), event.into());
            c.params.insert("debug".into(), debug.into());
            c
        };
        let global = call("ping", "home");
        let generated = dart_lines(&global, &crate::export::codegen::Gen::new(&project)).join("\n");
        assert!(generated.contains("waitForCompletion: true,"), "{generated}");
        assert!(generated.contains("debugId: 'home',"), "{generated}");
        assert!(event_param_shown(&project, &global, "data"));
        assert!(event_param_shown(&project, &global, "wait"));
        let local = call("refresh", "");
        assert!(!event_param_shown(&project, &local, "data"));
        assert!(!event_param_shown(&project, &local, "wait"));
        let generated = dart_lines(&local, &crate::export::codegen::Gen::new(&project)).join("\n");
        assert!(!generated.contains("waitForCompletion"), "{generated}");
        assert!(!generated.contains("debugId"), "{generated}");
    }

    #[test]
    fn an_event_handler_block_takes_its_data_as_dynamic() {
        let mut project = Project::blank("Event handlers");
        let mut data = Variable::new("data", VarType::DataType, "");
        data.data_type = "Cart".into();
        project.action_blocks.push(ActionBlock { id: crate::core::model::new_id(), name: "handleCart".into(), params: vec![data.clone()], ..Default::default() });
        project.action_blocks.push(ActionBlock { id: crate::core::model::new_id(), name: "handlePageCart".into(), params: vec![data], page: Some(project.pages[0].id), ..Default::default() });
        let blocks = crate::export::codegen::all_files(&project).into_iter().find(|f| f.path == "lib/actions/action_blocks.dart").unwrap().text;
        assert!(blocks.contains("Future handleCart(BuildContext context, {dynamic data})"), "{blocks}");
        assert!(!blocks.contains("dynamic? data"), "{blocks}");
        let page = crate::export::codegen::page_file(&project, &project.pages[0]).text;
        assert!(page.contains("Future handlePageCart(BuildContext context, {dynamic data})"), "{page}");
        assert!(!page.contains("dynamic data, dynamic data"), "{page}");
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
        let mut row_flex = Node::new(Kind::Flex);
        *row_flex.props.flex_horizontal_mut() = true;
        row_flex.children.push(Node::new(Kind::Text));
        row_flex.children.push(Node::new(Kind::Text));
        *row_flex.props.spacing_mut() = 8.0;
        project.pages[0].root.children.push(row_flex);
        let mut column_flex = Node::new(Kind::Flex);
        column_flex.children.push(Node::new(Kind::Text));
        project.pages[0].root.children.push(column_flex);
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
        let mut scroll_column = Node::new(Kind::Column);
        scroll_column.props.scroll_mut().scrollable = true;
        scroll_column.props.scroll_mut().primary = false;
        scroll_column.props.scroll_mut().physics = crate::core::model::ScrollPhysics::Bouncing;
        scroll_column.props.scroll_mut().intrinsic = true;
        scroll_column.children.push(Node::new(Kind::Text));
        let scroll_target = scroll_column.id.to_string();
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
        let mut table = Node::new(Kind::PaginatedDataTable);
        let mut table_rows = crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "indexItems");
        table_rows.ty = Some(crate::core::model::VarType::String);
        table.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: "tableItem".into(), value: Some(table_rows), max_items: 0 });
        let table_target = table.id.to_string();
        let mut table_values = Node::new(Kind::Text);
        let mut rows_binding = crate::core::bindings::Binding::new(crate::core::bindings::Source::WidgetState, &format!("{}:_RowsPerPage_", table.id));
        rows_binding.ty = Some(crate::core::model::VarType::String);
        rows_binding.operation = "To String".into();
        table_values.props.bindings.insert("text".into(), rows_binding);
        project.pages[0].root.children.push(table);
        project.pages[0].root.children.push(table_values);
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
        tappable_shader.props.shader_mut().tap.duration_ms = Some(800.0);
        tappable_shader.props.shader_mut().tap.curve = Some("Ease In Out".into());
        tappable_shader.props.shader_mut().tap.reverse = Some(true);
        tappable_shader.props.shader_mut().tap.range_end = Some(0.9);
        tappable_shader.children.push(Node::new(Kind::Container));
        project.pages[0].root.children.push(tappable_shader);
        project.pages[0].root.children.push(Node::new(Kind::ShaderFill));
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
        for style in [crate::editor::property::inspector::FocusBorderStyle::Unset, crate::editor::property::inspector::FocusBorderStyle::DashDotted] {
            let mut focused = Node::new(Kind::Container);
            focused.flows.push(crate::core::model::ActionFlow { trigger: crate::core::model::Trigger::OnTap, actions: vec![Action::ShowSnackBar { message: "Focus".into(), millis: 4000 }] });
            focused.inspector.focus_border = Some(crate::editor::property::inspector::FocusBorder { show: true, width: Some(2.0), color: crate::core::model::ColorRef::theme("Primary"), radius: 8.0,
                style, dash_length: Some(4.0), dash_gap: Some(4.0), padding: 2.0, border_text: false });
            if style == crate::editor::property::inspector::FocusBorderStyle::DashDotted {
                focused.inspector.focus_order = Some(1.0);
                focused.inspector.focus_traversal_group = true;
                focused.inspector.exclude_focus = true;
            }
            project.pages[0].root.children.push(focused);
        }
        let mut focus_button = Node::new(Kind::Button);
        focus_button.flows.push(crate::core::model::ActionFlow { trigger: crate::core::model::Trigger::OnTap, actions: vec![Action::ShowSnackBar { message: "Button".into(), millis: 4000 }] });
        focus_button.inspector.focus_border = Some(crate::editor::property::inspector::FocusBorder { show: true, width: Some(2.0), color: crate::core::model::ColorRef::theme("Primary"), radius: 8.0, ..Default::default() });
        project.pages[0].root.children.push(focus_button);
        let mut focus_rich = Node::new(Kind::RichText);
        if let Some(span) = focus_rich.children.iter_mut().find(|c| c.kind == Kind::RichTextSpan) {
            span.flows.push(crate::core::model::ActionFlow { trigger: crate::core::model::Trigger::OnTap, actions: vec![Action::ShowSnackBar { message: "Span".into(), millis: 4000 }] });
            span.inspector.focus_border = Some(crate::editor::property::inspector::FocusBorder { show: true, width: Some(2.0), color: crate::core::model::ColorRef::theme("Primary"), ..Default::default() });
        }
        project.pages[0].root.children.push(focus_rich);
        let mut selectable = Node::new(Kind::Text);
        *selectable.props.selectable_mut() = true;
        project.pages[0].root.children.push(selectable);
        let mut animated = Node::new(Kind::Text);
        *animated.props.text_animation_mut() = Some(crate::core::model::TextAnimation { duration_ms: 600.0, curve: Some("Ease In Out".into()) });
        project.pages[0].root.children.push(animated);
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
        *auto_text.props.text_overflow_mut() = Some(crate::core::model::TextOverflowMode::Ellipsis);
        project.pages[0].root.children.push(auto_text);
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
        selected_binding.ty = Some(crate::core::model::VarType::String);
        selected_binding.operation = "Item at Index".into();
        selected_binding.args.insert("index".into(), crate::core::bindings::Input::literal(crate::core::model::VarType::Integer, "0"));
        selected_values.props.bindings.insert("text".into(), selected_binding);
        project.pages[0].root.children.push(selected_values);
        project.pages[0].root.children.push(index_list);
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
        let mut log = Node::new(Kind::ListView);
        log.children.push(Node::new(Kind::Text));
        log.props.list_view_mut().start_at_end = true;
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
        project.pages[0].root.children.push(Node::new(Kind::PageView));
        project.pages[0].root.children.push(Node::new(Kind::Carousel));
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
        let mut slide = Node::new(Kind::SlidableListTile);
        slide.children.push(Node::new(Kind::SlidableActionWidget).on_tap(Action::ShowSnackBar { message: "archived".into(), millis: 4000 }));
        project.pages[0].root.children.push(slide);
        let mut table = Node::new(Kind::PaginatedDataTable);
        *table.children[0].props.sortable_mut() = true;
        table.children[1].props.width_mode = crate::core::model::SizeMode::Fixed;
        table.children[1].props.width = 140.0;
        table.props.data_table_mut().selectable = true;
        table.props.data_table_mut().add_vertical_dividers = true;
        project.pages[0].root.children.push(table);
        let mut rich = Node::new(Kind::RichText);
        *rich.props.text_align_mut() = crate::core::model::TextAlignment::Center;
        *rich.props.max_lines_mut() = 3;
        rich.children[1] = rich.children[1].clone().on_tap(Action::ShowSnackBar { message: "bold".into(), millis: 4000 });
        *rich.children[3].props.color_mut() = crate::core::model::ColorRef::theme("Primary");
        *rich.children[3].props.font_size_mut() = 18.0;
        project.pages[0].root.children.push(rich);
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
        for d in CATALOG.iter().filter(|d| !matches!(d.id, "custom_action" | "custom_function")) {
            let mut c = new_call(d);
            if c.params.contains_key("widget") && matches!(d.id, "clear_signatures" | "upload_signature") { c.params.insert("widget".into(), signature_id.clone()); }
            if c.params.contains_key("event") { c.params.insert("event".into(), if d.id == "trigger_app_event" { "ping".into() } else { "refresh".into() }); }
            if c.params.contains_key("block") { c.params.insert("block".into(), "onTick".into()); }
            if d.id == "clear_query_cache" { c.params.insert("query".into(), "items".into()); }
            if d.id == "data_table" {
                c.params.insert("widget".into(), table_target.clone());
            }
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
        project.pages[0].nav_item = Some(crate::core::model::NavItem { label: "Home".into(), icon: "home".into() });
        let mut second = crate::core::model::Page::new("SecondTab");
        second.nav_item = Some(crate::core::model::NavItem { label: "Second".into(), icon: "favorite".into() });
        project.pages.push(second);
        project.show_nav_bar = true;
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
        crate::core::project_setting::app::TEXT_SELECTION.set(&mut project, true);
        let dir = crate::repo::root().join("target/test-scratch/all-actions-export");
        let _ = std::fs::create_dir_all(&dir);
        crate::export::codegen::export(&project, &dir).unwrap();
        assert!(dir.join("lib/app_events/app_events.dart").exists());
    }

    #[test]
    fn appwrite_actions_appear_in_the_backend_picker() {
        let groups = pick_categories();
        let (_, _, items) = groups.iter().find(|(name, _, _)| *name == "Backend/Database").expect("the Backend/Database category");
        let appwrite = items.iter().find_map(|item| match item {
            PickItem::Group(name, items) if *name == "Appwrite" => Some(*items),
            _ => None,
        }).expect("an Appwrite group");
        assert!(appwrite.len() >= 6);
        for (label, id) in appwrite {
            assert!(def(id).is_some(), "{label}");
            assert!(CATALOG.iter().any(|d| d.id == *id), "{label}");
        }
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
        let mut both = c("count", CondOp::Greater, "2");
        both.extra.push(c("name", CondOp::Equal, "Sam"));
        assert!(!eval(&both, &rt));
        both.any = true;
        assert!(eval(&both, &rt));
        assert_eq!(cond_text(&both), "count greater than 2 or name equal to Sam");
    }
}

pub mod backend_editor;
pub mod code_expr;
pub mod online;
pub mod shortcuts;
