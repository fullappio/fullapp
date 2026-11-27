//! INTEGRATIONS › Google Analytics as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/
//! flutterflow/06-integrations/05-google-analytics): « Enable Google Analytics », then the folding « Automatically
//! Log Events » card and its four switches, each with its ⓘ.
//!
//! The settings are `ga.enabled`, `ga.page_view`, `ga.action_start`, `ga.actions` and `ga.auth`; turning Analytics off
//! keeps the four, as the original. The exported app logs with firebase_analytics (`export_*`): a screen_view per
//! page shown (the navigator's observer), « WIDGET_TRIGGER » when a widget's actions start, « WIDGET_ACTION » for each
//! action, the authentication events.
use crate::studio::FlowApp;
use crate::core::model::Project;
use crate::core::project_setting::{ga, Flag};
use fullapp_ui::control::{self as kit, regular, icon, space, text, BODY, MUTED};
use egui::{pos2, vec2, Align2, Id, Rect, Ui};

pub const DOCS: &str = "https://docs.flutterflow.io/integrations/google-analytics/";
pub const SWITCHES: [(Flag, &str, &str); 4] = [
    (ga::PAGE_VIEW, "On Page Load", "Logs a \"screen_view\" event with the page name."),
    (ga::ACTION_START, "On Actions Start", "Logs \"{WIDGET_NAME}_{TRIGGER_TYPE}\" when a widget starts its actions, e.g. on tap."),
    (ga::ACTIONS, "On Each Individual Action", "Logs \"{WIDGET_NAME}_{ACTION_NAME}\" for every action a widget runs."),
    (ga::AUTH, "On Authentication", "Logs sign up, login, logout and other auth events as \"{ACTION_TYPE}\"."),
];

pub fn on(p: &Project) -> bool { ga::ENABLED.on(p) }

/// The Issues panel's « Firebase Setup » error: Analytics needs the project's Firebase configuration.
pub fn issues(p: &Project) -> Vec<(u8, String)> {
    if on(p) && !crate::setting::integration::firebase_configured(p) {
        return vec![(2, "Firebase Setup: Project uses Firebase Analytics but Firebase config files are not uploaded.".into())];
    }
    vec![]
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    kit::page(ui, "analytics-scroll", |ui, _card, x| {
        let o = ui.cursor().top() - 48.5;
        kit::header_chips(ui, x, "Google Analytics", &[(icon::BOOK_OPEN, "Docs", DOCS)], &[("Track user events. Turn on Analytics in Firebase first.", None)]);
        let p = app.project.scope();
        let enabled = on(p);
        if let (_, Some(nv)) = kit::switch_label(ui, x, o + 150.0, Id::new("ga-enable"), "Enable Google Analytics", enabled, 42.0) { ga::ENABLED.set(p, nv); }
        if !enabled { kit::goto(ui, o + 175.0); return; }
        kit::goto(ui, o + 183.5);
        let right = x + fullapp_ui::control::WIDE;
        kit::fold_card(ui, Id::new("ga-events"), x, right, "Automatically Log Events", Some("Events logged without adding any actions."), |ui, top| {
            for (i, (key, label, tip)) in SWITCHES.iter().enumerate() {
                let cy = top + 88.0 + i as f32 * 31.0;
                let value = key.on(p);
                let (l, nv) = kit::switch_label(ui, x + 24.0, cy, Id::new(("ga-switch", key.name())), label, value, 41.0);
                if let Some(nv) = nv { key.set(p, nv); }
                let info = pos2(l.right() + 13.0, cy + 0.5);
                text(ui, info, Align2::CENTER_CENTER, &icon::INFO.to_string(), kit::lucide(12.5), MUTED);
                kit::tip_below_wrap(ui, Id::new(("ga-tip", key.name())), Rect::from_center_size(info, vec2(14.0, 14.0)).translate(vec2(0.0, 2.0)), tip, 365.0);
            }
            kit::goto(ui, top + 211.5);
        });
        space(ui, 30.0);
    });
    let _ = regular(BODY);
}

// ------------------------------------------------------------------------------------------------ the export

/// The exported app logs to Analytics: on, and Firebase started (its options), without which the SDK can't run.
pub fn exported(p: &Project) -> bool { on(p) && crate::setting::project_setup::firebase::export::initializes(p) }

pub const FILE: &str = "lib/backend/firebase_analytics/analytics.dart";

/// `logFirebaseEvent`, the one function the generated code calls (exported by the support library).
pub fn export_file(p: &Project) -> Option<crate::export::codegen::CodeFile> {
    exported(p).then(|| crate::export::codegen::CodeFile { path: FILE.into(), text: "import 'package:firebase_analytics/firebase_analytics.dart';\n\n/// Logs an event to Google Analytics (Settings › Google Analytics): its name made of letters, digits and « _ », 40\n/// at most, as Analytics takes them.\nvoid logFirebaseEvent(String eventName, {Map<String, Object>? parameters}) {\n  var name = eventName.replaceAll(RegExp(r'[^A-Za-z0-9_]'), '_');\n  if (name.length > 40) name = name.substring(0, 40);\n  FirebaseAnalytics.instance.logEvent(name: name, parameters: parameters);\n}\n".into() })
}

thread_local! {
    /// The widgets being written (innermost last): their name and their flows' triggers and actions.
    static NODES: std::cell::RefCell<Vec<(String, Vec<(String, Vec<crate::core::model::Action>)>)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// The widget whose flow is being written (its name), for « On Each Individual Action ».
    static WIDGET: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// The name an event gives a node: its name, else its kind.
pub fn widget_name(n: &crate::core::model::Node) -> String {
    let name = n.name.trim();
    if name.is_empty() { format!("{:?}", n.kind) } else { name.to_string() }
}

/// A widget being written (codegen::tree::widget), until dropped.
pub struct WidgetScope;
impl WidgetScope {
    pub fn enter(n: &crate::core::model::Node) -> WidgetScope {
        let flows = n.flows.iter().map(|f| (crate::export::codegen::snake(&format!("{:?}", f.trigger)).to_uppercase(), f.actions.clone())).collect();
        NODES.with(|s| s.borrow_mut().push((widget_name(n), flows)));
        WidgetScope
    }
}
impl Drop for WidgetScope {
    fn drop(&mut self) { NODES.with(|s| { s.borrow_mut().pop(); }); }
}

/// A widget's flow being written (codegen::action_code), until dropped: the line that logs `WIDGET_TRIGGER` (« On
/// Actions Start »), and the widget its actions' events name.
pub struct FlowScope { pub start_line: Option<String>, previous: Option<String> }
impl FlowScope {
    pub fn begin(p: &Project, actions: &[crate::core::model::Action]) -> Option<FlowScope> {
        if !exported(p) || actions.is_empty() { return None; }
        let found = NODES.with(|s| s.borrow().iter().rev().find_map(|(name, flows)| flows.iter().find(|(_, a)| a.as_slice() == actions).map(|(t, _)| (name.clone(), t.clone()))));
        let (name, trigger) = found?;
        let previous = WIDGET.with(|w| w.borrow_mut().replace(name.clone()));
        let start_line = ga::ACTION_START.on(p).then(|| format!("logFirebaseEvent({});", crate::export::codegen::dart_str(&format!("{name}_{trigger}"))));
        Some(FlowScope { start_line, previous })
    }
}
impl Drop for FlowScope {
    fn drop(&mut self) { let previous = self.previous.take(); WIDGET.with(|w| *w.borrow_mut() = previous); }
}

/// An action's name in its events: its kind (« login », « navigate_to »…).
pub fn action_kind(a: &crate::core::model::Action) -> String {
    match a {
        crate::core::model::Action::Do(c) => c.kind.clone(),
        other => {
            let s = format!("{other:?}");
            let head: String = s.chars().take_while(|c| c.is_alphanumeric()).collect();
            crate::export::codegen::snake(&head)
        }
    }
}

const AUTH: [&str; 9] = ["login", "logout", "create_account", "reset_password", "delete_user", "update_email", "update_password", "phone_sign_in", "verify_sms_code"];

/// « On Each Individual Action » (`WIDGET_ACTION`) and « On Authentication » (the auth action's kind): the lines
/// written before an action.
pub fn action_lines(p: &Project, a: &crate::core::model::Action) -> Vec<String> {
    if !exported(p) { return vec![]; }
    let kind = action_kind(a);
    let mut v = vec![];
    if ga::ACTIONS.on(p) {
        if let Some(w) = WIDGET.with(|w| w.borrow().clone()) {
            v.push(format!("logFirebaseEvent({});", crate::export::codegen::dart_str(&format!("{w}_{kind}"))));
        }
    }
    if ga::AUTH.on(p) && AUTH.contains(&kind.as_str()) {
        v.push(format!("logFirebaseEvent({});", crate::export::codegen::dart_str(&kind)));
    }
    v
}
