//! The Action Flow Editor: every action type with its settings, control flow
//! (conditions, loops, parallel, try/catch), how Preview runs them and the Flutter code they export.
//! Action names and categories follow the original's action types (FF*Action messages and their
//! labels found in the program, see MECHANICS.md).

use crate::render::widget_icons::IconPaint;
use crate::studio::*;
use crate::core::model::*;
use crate::render::Runtime;
use crate::editor::preview::Preview;
use egui::{pos2, vec2, Color32, RichText, Sense, Stroke, Ui};
use crate::editor::Editor;
use crate::editor::data::schema::SchemaUi;

pub trait ActionTitle {
    fn title(&self) -> &'static str;
}

impl ActionTitle for crate::core::model::Action {
    fn title(&self) -> &'static str {
        match self {
            crate::core::model::Action::NavigateTo { .. } => "Navigate To",
            crate::core::model::Action::NavigateBack => "Navigate Back",
            crate::core::model::Action::ShowSnackBar { .. } => "Show Snack Bar",
            crate::core::model::Action::UpdateAppState { .. } => "Update App State",
            crate::core::model::Action::LaunchUrl { .. } => "Launch URL",
            crate::core::model::Action::Wait { .. } => "Wait (Delay)",
            crate::core::model::Action::CopyToClipboard { .. } => "Copy to Clipboard",
            crate::core::model::Action::ShowAlertDialog { .. } => "Alert Dialog",
            // Older projects' toggle shows under the original's name (the App's strings: "Set Dark Mode").
            crate::core::model::Action::ToggleDarkMode => "Set Dark Mode",
            crate::core::model::Action::Do(c) => crate::action::def(&c.kind).map(|d| d.label).unwrap_or("Action"),
            crate::core::model::Action::Conditional { .. } => "Conditional",
            crate::core::model::Action::Loop { .. } => "Loop (While)",
            crate::core::model::Action::Parallel { .. } => "Parallel Actions",
            crate::core::model::Action::TryCatch { .. } => "Try/Catch",
            crate::core::model::Action::Terminate => "Terminate",
            crate::core::model::Action::LoopBreak => "Break Loop",
        }
    }
}

// ---------------------------------------------------------------- catalogue

#[derive(Clone, Copy, PartialEq)]
pub enum P {
    Text,
    Multiline,
    Number,
    Bool,
    Page,
    Component,
    AppVar,
    PageVar,
    Choice(&'static [&'static str]),
    Widget(&'static [Kind]),
}

pub struct ParamDef {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: P,
    pub default: &'static str,
}

pub struct ActionDef {
    pub id: &'static str,
    pub label: &'static str,
    pub category: &'static str,
    pub glyph: &'static str,
    pub params: &'static [ParamDef],
    pub output: Option<&'static str>,
}

const fn p(key: &'static str, label: &'static str, kind: P, default: &'static str) -> ParamDef {
    ParamDef { key, label, kind, default }
}

const fn a(id: &'static str, label: &'static str, category: &'static str, glyph: &'static str, params: &'static [ParamDef], output: Option<&'static str>) -> ActionDef {
    ActionDef { id, label, category, glyph, params, output }
}

/// Update App State's operations: those of page and component state, then the list ones (`StateOp::ALL`'s labels,
/// test `app_state_operations_are_the_model_s`).
const APP_OPS: &[&str] = &["Set Value", "Toggle Value", "Increment Value", "Decrement Value", "Reset Value",
    "Add to List", "Remove from List", "Remove from Index", "Insert at Index", "Update Item at Index", "Clear List"];
/// The Index row of Update App State, shown for the operations at an index only (not a catalogue param: a new action
/// or an older one opened in the editor keeps the settings it had).
const INDEX_PARAM: ParamDef = ParamDef { key: "index", label: "Index", kind: P::Text, default: "" };

/// Whether an Update App State call's operation takes an index (its Index row is shown).
fn wants_index(c: &ActionCall) -> bool {
    matches!(c.kind.as_str(), "update_app_state" | "update_page_state" | "update_component_state") && op_of(c.get("op")).needs_index()
}
/// FFCurve values; Unset (CURVE_UNDEFINED) is written as `ease`.
const SCROLL_CURVES: &[&str] = &["Unset", "Ease In", "Ease Out", "Ease In Out", "Ease In Out Quint", "Linear", "Bounce Out", "Elastic Out"];

/// The "Scroll To" fraction: projects saved with the old Top / Bottom choice keep it.
fn scroll_fraction(c: &ActionCall) -> f64 {
    match c.params.get("value") {
        Some(v) => v.trim().parse().unwrap_or(0.0),
        None => if c.get("position") == "Bottom" { 1.0 } else { 0.0 },
    }
}

/// Widgets a Scroll To action moves: they get a scroll controller in the export
/// (scrollActionHostTargeting 0x408c70).
pub fn scroll_targets(project: &Project) -> std::collections::HashSet<String> {
    action_targets(project, "scroll_to")
}

/// The action inputs a trigger offers (ActionInputsFrontendModule.hierarchyItems 0x11ef2a0;
/// labels from displayName 0x111d8dc, Dart names from generateBaseVariableCode 0x110a230):
/// group, label and the name the generated callback uses.
pub fn action_inputs(n: &Node, trigger: Trigger) -> Vec<(&'static str, &'static str, &'static str)> {
    if n.kind != Kind::ListView {
        return vec![];
    }
    match trigger {
        Trigger::OnReorder if n.props.list_view().reorderable => vec![
            ("Reorderable ListView", "Old Index", "reorderableOldIndex"),
            ("Reorderable ListView", "New Index", "reorderableNewIndex"),
        ],
        Trigger::OnScrolledToEnd | Trigger::OnScrolledToStart => vec![
            ("List View", "Scroll Offset", "scrollPixels"),
            ("List View", "Max Scroll Extent", "scrollMaxExtent"),
        ],
        Trigger::OnScrollDirectionChanged => vec![("List View", "Scroll Direction", "scrollDirection")],
        _ => vec![],
    }
}

/// ActionInputsModule.baseVariableErrorMessage (0x23f1868) for the inputs a widget's actions use.
pub fn action_input_errors(n: &Node) -> Vec<&'static str> {
    let mut errors = vec![];
    for flow in &n.flows {
        let text = serde_json::to_string(&flow.actions).unwrap_or_default();
        let uses = |name: &str| text.contains(&format!("{{{{{name}}}}}")) || text.contains(&format!("\"{name}\""));
        if (uses("scrollPixels") || uses("scrollMaxExtent")) && !(n.kind == Kind::ListView && matches!(flow.trigger, Trigger::OnScrolledToEnd | Trigger::OnScrolledToStart)) {
            errors.push("Scroll properties are only available for the On Scrolled To End and On Scrolled To Start triggers");
        }
        if uses("scrollDirection") && !(n.kind == Kind::ListView && flow.trigger == Trigger::OnScrollDirectionChanged) {
            errors.push("Scroll direction is only available for the On Scroll Direction Changed trigger");
        }
        if uses("reorderableOldIndex") || uses("reorderableNewIndex") {
            if n.kind == Kind::ListView && !n.props.list_view().reorderable {
                errors.push("ListView must be reorderable to use this action input");
            } else if n.kind != Kind::ListView || flow.trigger != Trigger::OnReorder {
                errors.push("Action input not valid for the current trigger type");
            }
        }
    }
    errors
}

/// Widgets a Scroll To Index action targets.
pub fn index_scroll_targets(project: &Project) -> std::collections::HashSet<String> {
    action_targets(project, "scroll_to_index")
}

/// scrollTargetSupportsItemBranch (0x4094d0): a ListView with generated children that is
/// neither paginated (infinite scroll) nor reorderable.
pub fn supports_item_branch(n: &Node) -> bool {
    n.kind == Kind::ListView
        && n.inspector.dynamic.as_ref().is_some_and(|d| d.value.is_some())
        && !n.inspector.backend.as_ref().is_some_and(|q| q.infinite_scroll)
        && !n.props.list_view().reorderable
}

/// nodeUsesPositionedList (0x408994): the list's scroll branch (0x4089dc) is "item", which a
/// Scroll To Index target that supports it always gets. Such a list is a ScrollablePositionedList.
pub fn uses_positioned_list(project: &Project, n: &Node) -> bool {
    if !supports_item_branch(n) {
        return false;
    }
    let id = n.id.to_string();
    // scrollBranch (0x4089dc): Scroll To Index first; else a binding on the visible items, unless
    // a Scroll To, Start at End or a binding on the scroll offset needs pixel scrolling.
    index_scroll_targets(project).contains(&id)
        || (!needs_pixel_scrolling(project, n) && crate::editor::data::variable_sources::list_reads(project, n.id, &crate::editor::data::variable_sources::ITEM_STATES))
}

/// A list scrolled by pixels (scrollBranch 0x4089dc): a Scroll To target, Start at End, or a
/// binding on its scroll offset (nodeReadsPixelScrollState 0x3f0fcc).
fn needs_pixel_scrolling(project: &Project, n: &Node) -> bool {
    scroll_targets(project).contains(&n.id.to_string())
        || n.props.list_view().start_at_end
        || crate::editor::data::variable_sources::list_reads(project, n.id, &crate::editor::data::variable_sources::PIXEL_STATES)
}

/// _supportsScrollToIndex (0xbfd8e4): the lists a Scroll To Index action may pick, those whose
/// scroll branch isn't "pixel" (a Scroll To target or Start at End, scrollBranch 0x4089dc).
pub fn can_scroll_to_index(project: &Project, n: &Node) -> bool {
    let id = n.id.to_string();
    supports_item_branch(n) && (index_scroll_targets(project).contains(&id) || !needs_pixel_scrolling(project, n))
}

/// What holds a Scroll To Index action on this list (scrollActionHostTargeting 0x408c70): the
/// widget's name, or the page's for an On Page Load action. Start at End is then locked
/// (_startAtEndLockedTooltip 0xd64e7c).
pub fn index_scroll_host(project: &Project, list: u64) -> Option<String> {
    let target = list.to_string();
    let hits = |acts: &[Action]| {
        let mut hit = false;
        walk(acts, &mut |a| {
            if let Action::Do(c) = a {
                hit |= c.kind == "scroll_to_index" && c.get("widget") == target;
            }
        });
        hit
    };
    for page in &project.pages {
        if hits(&page.on_load) || hits(&page.on_dispose) {
            return Some(page.name.clone());
        }
    }
    let roots = project.roots().into_iter();
    for root in roots {
        let mut host = None;
        root.walk(&mut |n| {
            if host.is_none() && n.flows.iter().any(|f| hits(&f.actions)) {
                host = Some(n.display_name());
            }
        });
        if host.is_some() {
            return host;
        }
    }
    None
}

/// ScrollToIndexActionCodeGen errors (0x11cc2bc), in the original's order. `owner` is the page
/// or component holding the action: the list must be in it (haveSameContainingClass).
pub fn scroll_to_index_error(c: &ActionCall, project: &Project, owner: &Node) -> Option<&'static str> {
    let Some(list) = c.get("widget").parse::<u64>().ok().and_then(|id| owner.find(id)) else {
        return Some("Scroll To Index action improperly set.");
    };
    if list.kind != Kind::ListView {
        return Some("Scroll To Index is only supported on ListView.");
    }
    if !list.inspector.dynamic.as_ref().is_some_and(|d| d.value.is_some()) {
        return Some("Scroll To Index requires a dynamic (generated) list.");
    }
    if list.inspector.backend.as_ref().is_some_and(|q| q.infinite_scroll) {
        return Some("Scroll To Index isn't supported on infinite-scroll lists.");
    }
    if list.props.list_view().reorderable {
        return Some("Scroll To Index isn't supported on reorderable lists.");
    }
    if list.props.list_view().start_at_end {
        return Some("A list can't use both Start at End and Scroll To Index.");
    }
    if scroll_targets(project).contains(&list.id.to_string()) {
        return Some("A list can't use both Scroll To and Scroll To Index.");
    }
    None
}

/// FFShaderAnimationAction_ActionType values 1-3.
pub const SHADER_ANIMATION_TYPES: &[&str] = &["Start Shader Animation", "Stop Shader Animation", "Reset Shader Animation"];

/// The shaders some Shader Animation action starts, stops or resets (shaderAnimationActionsByTarget
/// 0x4711b4).
pub fn shader_animation_targets(project: &Project) -> std::collections::HashSet<String> {
    action_targets(project, "shader_animation")
}

/// The FFCurve choices, Unset first.
pub const CURVE_CHOICES: &[&str] = SCROLL_CURVES;

/// The Dart curve of an FFCurve choice (`Curves.<name>`).
pub fn curve_name(curve: &str) -> &'static str {
    curve_dart(curve)
}

/// The Dart curve of an FFCurve choice; Unset (CURVE_UNDEFINED) is `ease`.
fn curve_dart(curve: &str) -> &'static str {
    match curve {
        "Ease In" => "easeIn",
        "Ease Out" => "easeOut",
        "Ease In Out" => "easeInOut",
        "Ease In Out Quint" => "easeInOutQuint",
        "Linear" => "linear",
        "Bounce Out" => "bounceOut",
        "Elastic Out" => "elasticOut",
        _ => "ease",
    }
}

fn action_targets(project: &Project, kind: &str) -> std::collections::HashSet<String> {
    let mut targets = std::collections::HashSet::new();
    let mut visit = |list: &[Action]| {
        walk(list, &mut |a| {
            if let Action::Do(c) = a {
                if c.kind == kind && !c.get("widget").is_empty() {
                    targets.insert(c.get("widget").to_string());
                }
            }
        })
    };
    for p in &project.pages {
        visit(&p.on_load);
        visit(&p.on_dispose);
        p.root.walk(&mut |n| n.flows.iter().for_each(|f| visit(&f.actions)));
    }
    for c in &project.components {
        c.root.walk(&mut |n| n.flows.iter().for_each(|f| visit(&f.actions)));
    }
    targets
}

fn dart_number(v: f64) -> String {
    if v.fract() == 0.0 { format!("{v:.1}") } else { v.to_string() }
}
const METHODS: &[&str] = &["GET", "POST", "PUT", "PATCH", "DELETE"];
const PROVIDERS: &[&str] = &["Email", "Google", "Apple", "Anonymous", "GitHub", "JWT Token"];
/// PageTransitionType values the generator uses (fade, rightToLeft, leftToRight, topToBottom, bottomToTop, scale).
const TRANSITIONS: &[&str] = &["Fade", "Right to Left", "Left to Right", "Top to Bottom", "Bottom to Top", "Scale", "None"];
/// TransitionInfo defaults (template at 0x3f05a2d): `transitionType = PageTransitionType.fade`,
/// `duration = const Duration(milliseconds: 300)`.
pub const TRANSITION_DEFAULT: &str = "Fade";
pub const TRANSITION_DEFAULT_MS: f32 = 300.0;

/// ApiCallResponse.succeeded (template at 0x3ed2758): `statusCode >= 200 && statusCode < 300`.
pub fn api_succeeded(status: i32) -> bool {
    (200..300).contains(&status)
}
const NEXT_PREV_JUMP: &[&str] = &["Next", "Previous", "Jump To"];
const INPUTS: &[Kind] = &[
    Kind::TextField,
    Kind::PinCode,
    Kind::DropDown,
    Kind::Checkbox,
    Kind::Switch,
    Kind::Slider,
    Kind::RadioButton,
    Kind::ChoiceChips,
    Kind::CheckboxGroup,
    Kind::RatingBar,
    Kind::CountController,
];
/// The form fields (Set Form Field, Reset Form Fields).
pub const FORM_FIELDS: &[Kind] = INPUTS;

/// Whether Set Form Field can set a widget of this kind.
pub fn form_field_kind(kind: Kind) -> bool {
    INPUTS.contains(&kind)
}
const LISTS: &[Kind] = &[Kind::ListView, Kind::GridView, Kind::DataTable, Kind::PaginatedDataTable, Kind::StaggeredView, Kind::Column];

pub const CATEGORIES: &[&str] = &[
    "Backend/Database",
    "Authentication",
    "Navigation",
    "Dialogs & Alerts",
    "Widgets",
    "State Management",
    "Utilities",
    "Media",
    "Notifications",
    "Share",
    "Integrations",
    "AI",
    "Custom Code",
    // getBaseActionHierarchy 0x2313478: a group of its own.
    "Custom Class Actions",
];

/// Action types in the picker (the original's FF*Action messages plus the sign-in and database variants).
pub const ACTION_COUNT: usize = 133;

pub const CATALOG: &[ActionDef] = &[
    // Backend / database
    a("api_call", "API Call", "Backend/Database", "⇄", &[p("method", "Method", P::Choice(METHODS), "GET"), p("url", "URL", P::Text, "https://"), p("headers", "Headers (one per line)", P::Multiline, ""), p("body", "Body", P::Multiline, "")], Some("apiResult")),
    a("create_document", "Create Document", "Backend/Database", "🗋", &[p("collection", "Collection", P::Text, "items"), p("fields", "Fields (name: value)", P::Multiline, "name: ")], Some("createdDocument")),
    a("update_document", "Update Document", "Backend/Database", "🗋", &[p("document", "Document reference", P::Text, ""), p("fields", "Fields (name: value)", P::Multiline, ""), p("collection", "Collection (typed fields)", P::Text, "")], None),
    a("delete_document", "Delete Document", "Backend/Database", "🗑", &[p("document", "Document reference", P::Text, "")], None),
    // FlutterFlow's Read Document and Query Collection (Firestore): a document from its reference, the documents of a
    // collection matching filters (« field = value », one per line).
    a("read_document", "Read Document", "Backend/Database", "🗋", &[p("document", "Document reference", P::Text, ""), p("collection", "Collection", P::Text, "")], Some("readDocument")),
    a("query_collection", "Query Collection", "Backend/Database", "🔍", &[p("collection", "Collection", P::Text, "items"), p("filter", "Filters (field = value, one per line)", P::Multiline, ""), p("limit", "Limit (0 = all)", P::Number, "0"), p("single", "Single document", P::Bool, "false")], Some("queryResult")),
    a("insert_row", "Insert Row", "Backend/Database", "▤", &[p("table", "Table", P::Text, "items"), p("fields", "Fields (name: value)", P::Multiline, "")], Some("insertedRow")),
    a("update_row", "Update Row", "Backend/Database", "▤", &[p("table", "Table", P::Text, "items"), p("filter", "Matching rows (filter)", P::Text, "id = 1"), p("fields", "Fields (name: value)", P::Multiline, "")], None),
    a("delete_row", "Delete Row", "Backend/Database", "▤", &[p("table", "Table", P::Text, "items"), p("filter", "Matching rows (filter)", P::Text, "id = 1")], None),
    a("query_rows", "Query Rows", "Backend/Database", "▤", &[p("table", "Table", P::Text, "items"), p("filter", "Filter", P::Text, ""), p("limit", "Limit", P::Number, "10")], Some("rows")),
    a("sqlite_query", "SQLite Query", "Backend/Database", "▤", &[p("query", "Query", P::Multiline, "SELECT * FROM items")], Some("sqliteResult")),
    // ClearQueryCacheActionClass 0x244b12c; generator _createClearQueryCacheActionCode 0x1141860.
    a("clear_query_cache", "Clear Query Cache", "Backend/Database", "⟲", &[p("query", "Query Name", P::Text, ""), p("key", "Unique Key", P::Text, "")], None),
    a("refresh_database_request", "Refresh Database Request", "Backend/Database", "⟳", &[p("widget", "Widget with the request", P::Widget(LISTS), "")], None),
    // CustomCloudFunctionCallActionClass 0x244c9a4, SupabaseEdgeFunctionCallActionClass 0x2454ddc,
    // SupabaseRpcCallActionClass 0x24551c4 (crate::action::online): the function, its arguments as `arg:<name>`. Their
    // labels are the original's action summaries ("Cloud Function", "Edge Function", "Supabase RPC"). The outputs are
    // the bases the original's Add Action closure names a new action with (new_output_name); a call left without one
    // is exported under this name.
    a("cloud_function_call", "Cloud Function", "Backend/Database", "☁", &[p("name", "Cloud Function Name", P::Text, "")], Some("cloudFunction")),
    a("supabase_edge_function_call", "Edge Function", "Backend/Database", "ϟ", &[p("name", "Edge Function", P::Text, "")], Some("edgeFunction")),
    a("supabase_rpc_call", "Supabase RPC", "Backend/Database", "▤", &[p("function", "Postgres Function", P::Text, "")], Some("rpcResult")),
    // CancelStreamingResponseSubscriptionActionClass 0x244ad50 ("Stream Subscription Key").
    a("cancel_streaming_response", "Cancel Streaming Response Subscription", "Backend/Database", "⨯", &[p("key", "Stream Subscription Key", P::Text, "")], None),
    a("algolia_search", "Algolia Search", "Backend/Database", "🔍", &[p("index", "Index", P::Text, "items"), p("term", "Search term", P::Text, ""), p("max", "Max results", P::Number, "20")], Some("algoliaResults")),
    a("simple_search", "Simple Search", "Backend/Database", "🔍", &[p("list", "List to search (App State)", P::AppVar, ""), p("term", "Search term", P::Text, "")], Some("searchResults")),
    // Authentication
    a("login", "Login", "Authentication", "🔑", &[p("provider", "Provider", P::Choice(PROVIDERS), "Email"), p("email", "Email", P::Text, ""), p("password", "Password", P::Text, ""), p("then", "Navigate to after", P::Page, "")], None),
    a("logout", "Log Out", "Authentication", "⎋", &[p("then", "Navigate to after", P::Page, "")], None),
    // Custom authentication's Log In (FlutterFlow's auth LOGIN with customAuthFields): the session the app keeps
    // (variable_sources::custom_auth), from values the flow has (an API call's response, app state…).
    a("custom_auth_update", "Update Authenticated User (Custom Authentication)", "Authentication", "👤", &[p("token", "Authentication Token", P::Text, ""), p("refresh_token", "Refresh Token", P::Text, ""), p("expiry", "Token Expiry Time", P::Text, ""), p("user_id", "User ID", P::Text, ""), p("user_data", "User Data", P::Text, "")], None),
    a("custom_auth_login", "Log In (Custom Authentication)", "Authentication", "🔑", &[p("token", "Authentication Token", P::Text, ""), p("refresh_token", "Refresh Token", P::Text, ""), p("expiry", "Token Expiry Time", P::Text, ""), p("user_id", "User ID", P::Text, ""), p("user_data", "User Data", P::Text, ""), p("then", "Navigate to after", P::Page, "")], None),
    a("create_account", "Create Account", "Authentication", "👤", &[p("email", "Email", P::Text, ""), p("password", "Password", P::Text, ""), p("confirm", "Confirm password", P::Text, ""), p("then", "Navigate to after", P::Page, "")], None),
    a("reset_password", "Reset Password", "Authentication", "🔑", &[p("email", "Email", P::Text, "")], None),
    a("phone_sign_in", "Phone Sign In", "Authentication", "📞", &[p("phone", "Phone number", P::Text, "+1"), p("verify_page", "Verification page", P::Page, "")], None),
    a("verify_sms_code", "Verify SMS Code", "Authentication", "✉", &[p("code", "SMS code", P::Text, ""), p("then", "Navigate to after", P::Page, "")], None),
    a("update_email", "Update Email", "Authentication", "✉", &[p("email", "New email", P::Text, "")], None),
    a("update_password", "Update Password", "Authentication", "🔑", &[p("password", "New password", P::Text, "")], None),
    a("delete_user", "Delete User", "Authentication", "🗑", &[], None),
    a("send_email_verification", "Send Email Verification", "Authentication", "✉", &[], None),
    // Navigation
    a("navigate_to", "Navigate To", "Navigation", "➡", &[p("page", "Page", P::Page, ""), p("allow_back", "Allow navigation back", P::Bool, "true"), p("transition", "Transition", P::Choice(TRANSITIONS), "Fade"), p("duration", "Duration (ms)", P::Number, "300"), p("replace", "Replace route", P::Bool, "false")], None),
    a("navigate_back", "Navigate Back", "Navigation", "⬅", &[], None),
    a("launch_url", "Launch URL", "Navigation", "🔗", &[p("url", "URL", P::Text, "https://")], None),
    a("open_drawer", "Open Drawer", "Navigation", "☰", &[p("drawer", "Which drawer", P::Choice(&["Drawer", "End Drawer"]), "Drawer")], None),
    a("close_drawer", "Close Drawer", "Navigation", "☰", &[], None),
    a("bottom_sheet", "Bottom Sheet", "Navigation", "▁", &[p("component", "Component", P::Component, ""), p("height", "Height (0 = fit)", P::Number, "0"), p("dismissible", "Close by tapping outside", P::Bool, "true"), p("background", "Background color", P::Text, ""), p("barrier", "Barrier color", P::Text, "")], None),
    a("expand_image", "Expand Image", "Navigation", "⤢", &[p("image", "Image URL", P::Text, "")], None),
    a("map_launcher", "Launch Map", "Navigation", "🗺", &[p("latitude", "Latitude", P::Number, "48.8566"), p("longitude", "Longitude", P::Number, "2.3522"), p("title", "Title", P::Text, "")], None),
    // Dialogs and alerts
    a("show_snack_bar", "Show Snack Bar", "Dialogs & Alerts", "▭", &[p("message", "Message", P::Text, "Saved!"), p("duration", "Duration (ms)", P::Number, "4000")], None),
    a("hide_snack_bar", "Hide Snack Bar", "Dialogs & Alerts", "▭", &[], None),
    a("alert_dialog", "Alert Dialog", "Dialogs & Alerts", "⚠", &[p("title", "Title", P::Text, "Heads up"), p("message", "Message", P::Multiline, ""), p("button", "Button text", P::Text, "Ok")], None),
    a("confirm_dialog", "Confirm Dialog", "Dialogs & Alerts", "❔", &[p("title", "Title", P::Text, "Are you sure?"), p("message", "Message", P::Multiline, ""), p("cancel", "Cancel text", P::Text, "Cancel"), p("confirm", "Confirm text", P::Text, "Confirm")], Some("confirmDialogResponse")),
    a("informational_dialog", "Informational Dialog", "Dialogs & Alerts", "ℹ", &[p("title", "Title", P::Text, "Info"), p("message", "Message", P::Multiline, ""), p("button", "Button text", P::Text, "Ok")], None),
    a("custom_dialog", "Custom Dialog", "Dialogs & Alerts", "▣", &[p("component", "Component", P::Component, ""), p("dismissible", "Close by tapping outside", P::Bool, "true")], None),
    a("dismiss_dialog", "Dismiss Dialog", "Dialogs & Alerts", "✕", &[], None),
    // Widgets
    a("page_view", "Page View", "Widgets", "▣", &[p("widget", "Page View", P::Widget(&[Kind::PageView]), ""), p("action", "Action", P::Choice(NEXT_PREV_JUMP), "Next"), p("index", "Page index", P::Number, "0")], None),
    a("tab_bar", "Tab Bar", "Widgets", "⊟", &[p("widget", "Tab Bar", P::Widget(&[Kind::TabBar]), ""), p("index", "Tab index", P::Number, "0")], None),
    a("carousel", "Carousel", "Widgets", "⇆", &[p("widget", "Carousel", P::Widget(&[Kind::Carousel]), ""), p("action", "Action", P::Choice(NEXT_PREV_JUMP), "Next"), p("index", "Item index", P::Number, "0")], None),
    a("swipeable_stack", "Swipeable Stack", "Widgets", "❐", &[p("widget", "Swipeable Stack", P::Widget(&[Kind::SwipeableStack]), ""), p("action", "Action", P::Choice(&["Swipe Left", "Swipe Right", "Swipe Up", "Swipe Down", "Undo"]), "Swipe Left")], None),
    a("clear_swipeable_stack", "Reset Swipeable Stack", "Widgets", "❐", &[p("widget", "Swipeable Stack", P::Widget(&[Kind::SwipeableStack]), "")], None),
    a("flippable_card", "Flippable Card", "Widgets", "⟲", &[p("widget", "Flippable Card", P::Widget(&[Kind::FlippableCard]), "")], None),
    a("toggle_expandable", "Toggle Expandable", "Widgets", "⤢", &[p("widget", "Expandable", P::Widget(&[Kind::Expandable]), "")], None),
    a("timer", "Timer", "Widgets", "⏱", &[p("widget", "Timer", P::Widget(&[Kind::Timer]), ""), p("action", "Action", P::Choice(&["Start", "Pause", "Reset", "Stop"]), "Start")], None),
    a("clear_text_fields", "Clear Text Fields", "Widgets", "✏", &[p("widget", "Text field (empty = all)", P::Widget(&[Kind::TextField, Kind::PinCode]), "")], None),
    a("set_form_field", "Set Form Field", "Widgets", "✏", &[p("widget", "Form field", P::Widget(INPUTS), ""), p("value", "Value", P::Text, "")], None),
    a("reset_form_fields", "Reset Form Fields", "Widgets", "↺", &[], None),
    a("validate_form", "Validate Form", "Widgets", "☑", &[p("widget", "Form", P::Widget(&[Kind::Form]), "")], Some("formValid")),
    // ScrollToPercentageClass (scrollToPercentageProperties 0xc26128): the scrollable to move,
    // "Offset Type", "Scroll To (0-1)" or "Scroll To (px)", "Pixel offset", "Duration (ms)", "Curve".
    a("scroll_to", "Scroll To", "Widgets", "↕", &[
        p("widget", "Scrollable", P::Widget(&[Kind::ListView, Kind::GridView, Kind::Column, Kind::Row, Kind::Flex]), ""),
        p("mode", "Offset Type", P::Choice(&["Percentage", "Pixels"]), "Percentage"),
        p("value", "Scroll To", P::Number, "0"),
        p("offset", "Pixel offset", P::Number, "0"),
        p("duration", "Duration (ms)", P::Number, "100"),
        p("curve", "Curve", P::Choice(SCROLL_CURVES), "Unset"),
    ], None),
    // ScrollToIndexClass (0xc24720, properties 0xc24770): "Index", "Alignment" (Unset,
    // FF_SCROLL_ALIGN_START, FF_SCROLL_ALIGN_CENTER), "Animate", "Duration (ms)", "Curve".
    // A new action (FFScrollToIndex factory 0x11e12c0): index 0, alignment START, animate on,
    // 250 ms.
    a("scroll_to_index", "Scroll To Index", "Widgets", "↧", &[
        p("widget", "ListView", P::Widget(&[Kind::ListView]), ""),
        p("index", "Index", P::Number, "0"),
        p("alignment", "Alignment", P::Choice(&["Unset", "Start", "Center"]), "Start"),
        p("animate", "Animate", P::Bool, "true"),
        p("duration", "Duration (ms)", P::Number, "250"),
        p("curve", "Curve", P::Choice(SCROLL_CURVES), "Unset"),
    ], None),
    a("unfocus", "Unfocus", "Widgets", "⌖", &[], None),
    // DataTableActionClass: "Action Type" (Control Page, Update Sorting, Update Rows Per Page;
    // actionSummary 0x23c5908), "Page Update Type" with "Row Index" (0xc0e334), "Column Index" and
    // "Is Ascending" (0xc0e0d0), "Rows Per Page" (0xc0df3c). A new action is Control Page / Next
    // (initializeAction 0x11df9d8); sorting starts at column 0, ascending (0xc0e7f8).
    a("data_table", "Data Table", "Widgets", "▤", &[
        p("widget", "Data Table", P::Widget(&[Kind::PaginatedDataTable]), ""),
        p("type", "Action Type", P::Choice(&["Control Page", "Update Sorting", "Update Rows Per Page"]), "Control Page"),
        p("action", "Page Update Type", P::Choice(&["Previous Page", "Next Page", "First Page", "Last Page", "Page With Row"]), "Next Page"),
        p("row", "Row Index", P::Text, ""),
        p("column", "Column Index", P::Text, "0"),
        p("ascending", "Is Ascending", P::Bool, "true"),
        p("rows", "Rows Per Page", P::Text, ""),
    ], None),
    a("multiselect", "Multiselect", "Widgets", "☑", &[p("widget", "Widget", P::Widget(&[Kind::CheckboxGroup, Kind::ChoiceChips]), ""), p("action", "Action", P::Choice(&["Select All", "Clear All"]), "Select All")], None),
    a("color_picker", "Color Picker", "Widgets", "🎨", &[p("initial", "Initial color", P::Text, "#4B39EF")], Some("colorPicked")),
    a("lottie_animation", "Lottie Animation", "Widgets", "✺", &[p("widget", "Lottie", P::Widget(&[Kind::LottieAnimation]), ""), p("action", "Action", P::Choice(&["Play", "Pause", "Stop"]), "Play")], None),
    a("rive_animation", "Rive Animation", "Widgets", "✺", &[p("widget", "Rive", P::Widget(&[Kind::RiveAnimation]), ""), p("action", "Action", P::Choice(&["Play", "Pause"]), "Play")], None),
    a("widget_animation", "Widget Animation", "Widgets", "▶", &[p("widget", "Widget", P::Widget(&[]), ""), p("action", "Action", P::Choice(&["Start", "Reset"]), "Start")], None),
    // FFShaderAnimationAction (shaderAnimationProperties 0xbf8df0); the type labels are the
    // enum's names (START / STOP / RESET_SHADER_ANIMATION) in words.
    a("shader_animation", "Shader Animation", "Widgets", "✦", &[p("widget", "Choose Shader Widget", P::Widget(&[Kind::ShaderWrapper, Kind::ShaderFill]), ""), p("action", "Shader Animation Action Type", P::Choice(SHADER_ANIMATION_TYPES), "Start Shader Animation")], None),
    a("walkthrough", "Walkthrough", "Widgets", "☞", &[p("action", "Action", P::Choice(&["Start", "Next", "Skip"]), "Start"), p("tour", "Walkthrough (empty: the first)", P::Text, "")], None),
    a("google_map", "Google Map", "Widgets", "🗺", &[p("widget", "Map", P::Widget(&[Kind::GoogleMap]), ""), p("latitude", "Latitude", P::Number, "48.8566"), p("longitude", "Longitude", P::Number, "2.3522"), p("zoom", "Zoom", P::Number, "12")], None),
    // State
    a("update_app_state", "Update App State", "State Management", "⧉", &[p("variable", "Field", P::AppVar, ""), p("op", "Update type", P::Choice(APP_OPS), "Set Value"), p("value", "Value", P::Text, "")], None),
    a("update_page_state", "Update Page State", "State Management", "⧉", &[p("variable", "Field", P::PageVar, ""), p("op", "Update type", P::Choice(APP_OPS), "Set Value"), p("value", "Value", P::Text, "")], None),
    a("update_component_state", "Update Component State", "State Management", "⧉", &[p("variable", "Field", P::PageVar, ""), p("op", "Update type", P::Choice(APP_OPS), "Set Value"), p("value", "Value", P::Text, "")], None),
    a("rebuild", "Rebuild", "State Management", "⟳", &[p("scope", "Rebuild", P::Choice(&["Current Page", "All Pages", "Containing Component"]), "Current Page")], None),
    a("set_dark_mode", "Set Dark Mode", "State Management", "☾", &[p("mode", "Mode", P::Choice(&["Light", "Dark", "System"]), "Dark")], None),
    a("set_app_language", "Set App Language", "State Management", "🌐", &[p("language", "Language", P::Choice(&["en", "fr", "es", "de", "it", "pt", "ja", "zh", "ar"]), "en")], None),
    a("update_text_scaling", "Update Text Scaling", "State Management", "A", &[p("factor", "Scale factor", P::Number, "1.0")], None),
    a("update_app_badge_count", "Update App Badge Count", "State Management", "●", &[p("count", "Badge count", P::Number, "0")], None),
    // Utilities
    a("wait", "Wait (Delay)", "Utilities", "⏳", &[p("millis", "Duration (ms)", P::Number, "1000")], None),
    a("copy_to_clipboard", "Copy to Clipboard", "Utilities", "⎘", &[p("text", "Text", P::Text, "")], None),
    a("haptic_feedback", "Haptic Feedback", "Utilities", "≋", &[p("type", "Type", P::Choice(&["Light", "Medium", "Heavy", "Selection Click", "Vibrate"]), "Light")], None),
    a("request_permissions", "Request Permissions", "Utilities", "🔒", &[p("permission", "Permission", P::Choice(crate::setting::project_setup::permission::model::PERMISSION_NAMES), "Camera")], None),
    a("debug_log", "Debug Log", "Utilities", "🐞", &[p("message", "Message", P::Text, "")], None),
    a("semantics_announce", "Semantics Announce", "Utilities", "🔊", &[p("message", "Message", P::Text, "")], None),
    a("trigger_app_event", "Trigger App Event", "Utilities", "⚡", &[p("event", "Event name", P::Text, ""), p("data", "Data", P::Text, ""), p("wait", "Wait For Completion", P::Bool, "true")], None),
    // AddLocalAppEventHandlerActionClass 0x2448bd4 / CancelLocalAppEventHandlerActionClass 0x244ac04.
    a("add_local_app_event_handler", "Add Local App Event Handler", "Utilities", "⚡", &[p("event", "Event name", P::Text, ""), p("block", "Action block to run", P::Text, "")], None),
    a("cancel_local_app_event_handler", "Cancel Local App Event Handler", "Utilities", "⚡", &[p("event", "Event name", P::Text, "")], None),
    // Labels from the original's action classes (flutter_webapp/src/actions/actions/*,
    // hierarchyItemsInternal): CallNumber 0x244aaf0, SendEmail 0x24533b8, SendSMS 0x24534c4,
    // DatePicker 0x244e398, StartPeriodic 0x2454578, StopPeriodic 0x2454918,
    // BarcodeScanner 0x244a548, BiometricVerification 0x244a62c, PlaySound 0x24513f8,
    // StopSound 0x2454a4c, ClearSignature 0x244b28c, UploadSignature 0x2456614.
    a("call_number", "Call Number", "Utilities", "📞", &[p("number", "Phone number", P::Text, "")], None),
    a("send_email", "Send Email", "Utilities", "✉", &[p("to", "Email address", P::Text, ""), p("subject", "Subject", P::Text, ""), p("body", "Body", P::Multiline, "")], None),
    a("send_sms", "Send SMS", "Utilities", "💬", &[p("number", "Phone number", P::Text, ""), p("message", "Message", P::Multiline, "")], None),
    a("date_time_picker", "Date/Time Picker", "Utilities", "📅", &[p("mode", "Picker", P::Choice(&["Date", "Time", "Date and Time"]), "Date")], Some("datePicked")),
    a("start_periodic_action", "Start Periodic Action", "Utilities", "⏲", &[p("name", "Periodic action name", P::Text, "periodicAction"), p("interval", "Interval (ms)", P::Number, "1000"), p("start_immediately", "Start immediately", P::Bool, "true"), p("block", "Action block to run", P::Text, "")], None),
    a("stop_periodic_action", "Stop Periodic Action", "Utilities", "⏲", &[p("name", "Periodic action name", P::Text, "periodicAction")], None),
    a("scan_barcode", "Scan Barcode/QR Code", "Utilities", "▥", &[p("cancel", "Cancel button text", P::Text, "Cancel"), p("mode", "Barcode Type", P::Choice(&["QR", "Barcode"]), "QR")], Some("scannedCode")),
    a("biometric_verification", "Biometric Verification", "Authentication", "☝", &[p("reason", "Reason shown to the user", P::Text, ""), p("biometric_only", "Biometric Only", P::Bool, "false")], Some("biometricVerified")),
    a("download_file", "Download File", "Utilities", "⬇", &[p("url", "File URL", P::Text, "https://"), p("filename", "File name", P::Text, "file.pdf")], None),
    a("firebase_analytics", "Log Firebase Event", "Utilities", "📈", &[p("event", "Event name", P::Text, "button_clicked")], None),
    // Media
    a("upload_save_media", "Upload/Save Media", "Media", "⬆", &[p("source", "Source", P::Choice(&["Camera", "Gallery", "Camera or Gallery"]), "Camera or Gallery"), p("media", "Media type", P::Choice(&["Image", "Video", "Image or Video"]), "Image"), p("max_width", "Max width (0 = original)", P::Number, "0")], Some("uploadedFileUrl")),
    a("clear_uploaded_data", "Clear Uploaded Data", "Media", "✕", &[], None),
    a("play_sound", "Play Sound", "Media", "🔊", &[p("audio", "Audio URL or asset path", P::Text, ""), p("volume", "Volume", P::Number, ""), p("name", "Player name", P::Text, ""), p("await", "Wait until it ends", P::Bool, "false")], None),
    a("stop_sound", "Stop Sound", "Media", "🔇", &[p("name", "Player name (empty: the last one)", P::Text, "")], None),
    a("clear_signatures", "Clear Signatures", "Widgets", "✍", &[p("widget", "Signature", P::Widget(&[Kind::Signature]), "")], None),
    // UploadSignatureActionClass: "Signature to Upload", "Crop Exported Image". A new action leaves it off: its
    // initializeAction (0x11e2fc8, 0x50 bytes like the 52 others that only create the empty message) and
    // FFUploadSignature (no factory with defaults, unlike FFScrollToIndex 0x11e12c0) set no value.
    a("upload_signature", "Upload Signature", "Media", "✍", &[p("widget", "Signature to Upload", P::Widget(&[Kind::Signature]), ""), p("crop", "Crop Exported Image", P::Bool, "false")], Some("uploadedSignatureUrl")),
    // DeleteDataActionClass 0x244e614: the storage the file is in and its URL.
    a("delete_data", "Delete Data", "Media", "🗑", &[p("destination", "Destination", P::Choice(crate::action::online::DESTINATIONS), "Firebase Storage"), p("url", "File URL", P::Text, "")], None),
    a("start_audio_recording", "Start Audio Recording", "Media", "🎙", &[], None),
    a("stop_audio_recording", "Stop Audio Recording", "Media", "⏹", &[], Some("recordedAudio")),
    // Notifications
    a("trigger_push_notification", "Trigger Push Notification", "Notifications", "🔔", &[p("title", "Title", P::Text, ""), p("message", "Message", P::Text, ""), p("page", "Page to open", P::Page, ""), p("scheduled_time", "Scheduled Time", P::Text, "")], None),
    // FFOneSignalAction: Add User (its email and SMS subscriptions) or Delete User (strings "OneSignal action to add
    // user.", "OneSignal action to delete user.").
    a("onesignal", "OneSignal", "Notifications", "🔔", &[p("action", "Action", P::Choice(&["Add User", "Delete User"]), "Add User"), p("email", "Email Address", P::Text, ""), p("phone", "Phone Number", P::Text, "")], None),
    // Share
    a("share", "Share", "Share", "⇪", &[p("text", "Text or link", P::Text, ""), p("subject", "Subject", P::Text, "")], None),
    // GenerateCurrentPageLinkActionClass 0x244fc5c: "Generate Short Link" (FlutterFlow Dynamic Links), its Link Preview
    // Properties, iOS Settings and Campaign (optional); off, the app's ordinary deep link to the page.
    a("generate_current_page_link", "Generate Current Page Link", "Share", "🔗", &[
        p("short", "Generate Short Link", P::Bool, "false"),
        p("title", "Title", P::Text, ""),
        p("description", "Description", P::Text, ""),
        p("image", "Preview Image", P::Text, ""),
        p("skip_preview", "Skip Preview Page", P::Bool, "false"),
        p("campaign_source", "Source", P::Text, ""),
        p("campaign_medium", "Medium", P::Text, ""),
        p("campaign_name", "Name", P::Text, ""),
        p("campaign_term", "Term", P::Text, ""),
        p("campaign_content", "Content", P::Text, ""),
    ], Some("currentPageLink")),
    // ChatActionActionClass 0x244b020: "Chat Action Type", "Select User" (Single or Multiple Users), "Chat Document
    // Variable" (to add or remove members); a new group chat is the output.
    a("group_chat", "Group Chat Action", "Widgets", "💬", &[
        p("type", "Chat Action Type", P::Choice(crate::action::online::CHAT_TYPES), "Create Group Chat"),
        p("users_mode", "Single or Multiple Users", P::Choice(&["Multiple Users", "Single User"]), "Multiple Users"),
        p("users", "Select User", P::Text, ""),
        p("chat", "Chat Document Variable", P::Text, ""),
        // "Navigate to Chat Page": "If checked, automatically navigates to the new chat."
        p("navigate", "Navigate to Chat Page", P::Bool, "false"),
    ], Some("groupChat")),
    // Integrations
    a("stripe_payment", "Stripe Payment", "Integrations", "💳", &[p("amount", "Amount (cents)", P::Number, "1000"), p("currency", "Currency", P::Text, "usd"), p("description", "Description", P::Text, ""), p("email", "Customer Email (Required)", P::Text, "")], Some("paymentId")),
    a("braintree", "Braintree Payment", "Integrations", "💳", &[p("amount", "Amount", P::Number, "10"), p("currency", "Currency", P::Text, "USD")], Some("transactionId")),
    a("razorpay", "Razorpay Payment", "Integrations", "💳", &[p("amount", "Amount (paise)", P::Number, "1000"), p("currency", "Currency", P::Text, "INR")], Some("razorpayPaymentId")),
    a("revenuecat", "RevenueCat", "Integrations", "💰", &[p("action", "Action", P::Choice(&["Purchase", "Restore Purchases", "Get Offerings"]), "Purchase"), p("package", "Package id", P::Text, "")], Some("didPurchase")),
    a("admob", "AdMob Interstitial", "Integrations", "Ad", &[p("ad_unit", "Ad unit id", P::Text, "")], None),
    // AI
    a("gemini", "Gemini", "AI", "✦", &[p("prompt", "Prompt", P::Multiline, "")], Some("geminiResponse")),
    a("ai_agent", "AI Agent", "AI", "✦", &[p("agent", "Agent", P::Text, "assistant"), p("message", "Message", P::Text, "")], Some("agentResponse")),
    a("image_gen", "Generate Image", "AI", "🖼", &[p("prompt", "Prompt", P::Text, "")], Some("generatedImage")),
    a("video_gen", "Generate Video", "AI", "▶", &[p("prompt", "Prompt", P::Text, "")], Some("generatedVideo")),
    a("text_to_speech", "Text to Speech", "AI", "🔊", &[p("text", "Text", P::Text, "")], None),
    a("speech_to_text", "Speech to Text", "AI", "🎙", &[p("audio", "Audio URL", P::Text, "")], Some("transcript")),
    // Custom code
    a("custom_action", "Custom Action", "Custom Code", "</>", &[p("name", "Action name", P::Text, "myCustomAction"), p("arguments", "Arguments (name: value)", P::Multiline, ""), p("non_blocking", "Non-blocking (don't wait for it)", P::Bool, "false")], Some("")),
    a("custom_function", "Custom Function", "Custom Code", "ƒ", &[p("name", "Function name", P::Text, "")], Some("")),
    a("action_block", "Action Block", "Custom Code", "▦", &[p("name", "Action block", P::Text, "myActionBlock")], None),
    // FlutterFlow's Terminate with a return value: an action block gives it back to the action that ran it (its
    // output), a flow stops there.
    a("return_value", "Return Value", "Custom Code", "↵", &[p("value", "Value", P::Text, "")], None),
    // FlutterFlow's Custom Code action: Dart statements written in the flow as they are.
    a("custom_code_call", "Custom Code", "Custom Code", "</>", &[p("code", "Dart code", P::Multiline, "")], None),
    // A loop over a list's items (FlutterFlow's Loop › Loop Over List): its counter, a local of the flow (`var name =
    // value;`, then `name = value;` at each turn).
    a("loop_counter", "Loop Counter", "Utilities", "#", &[p("name", "Counter", P::Text, "loopIndex"), p("value", "Value (Dart)", P::Text, "0"), p("assign", "Change it (not declare it)", P::Bool, "false")], None),
    a("execute_callback", "Execute Callback", "Custom Code", "↩", &[p("name", "Callback parameter", P::Text, "onSubmit")], None),
    // CustomInterfaceMethodCallActionClass.hierarchyItemsInternal 0x244c680; settings in
    // custom_classes::editor_ui (0x204f5d8).
    a("class_call_method", "Call Method", "Custom Class Actions", "ƒ", &[], Some("")),
    a("class_set_field", "Set Field", "Custom Class Actions", "=", &[], None),
    a("class_call_static_method", "Call Static Method", "Custom Class Actions", "ƒ", &[], Some("")),
    a("class_set_static_field", "Set Static Field", "Custom Class Actions", "=", &[], None),
];

pub fn def(id: &str) -> Option<&'static ActionDef> {
    CATALOG.iter().find(|d| d.id == id)
}

/// generateRandomAlphaNumericString's characters (pool 0x79b8).
pub const RANDOM_CHARS: &str = "abcdefghijklmnopqrstuvwxyz1234567890";

/// generateRandomAlphaNumericString(length:): `length` characters drawn from RANDOM_CHARS.
pub fn random_alphanumeric(length: usize) -> String {
    use std::hash::{BuildHasher, Hasher};
    static DRAWS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let chars = RANDOM_CHARS.as_bytes();
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u64(DRAWS.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
    h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
    let mut x = h.finish();
    (0..length).map(|_| { let c = chars[(x % chars.len() as u64) as usize] as char; x /= chars.len() as u64; c }).collect()
}

/// The output name the original's Add Action closure gives a new Custom Cloud Function Call, Supabase Edge Function
/// Call, API Call or Supabase Rpc Call whose output name is empty: "cloudFunction", "edgeFunction" or "apiResult" and 3
/// random characters (the chosen function isn't part of it); for an RPC, the Postgres function's name in camelCase and
/// "Result" (`get_user_stats` → `getUserStatsResult`), "rpcResult" and 3 random characters without a function.
pub fn new_output_name(c: &ActionCall) -> Option<String> {
    let base = match c.kind.as_str() {
        "cloud_function_call" => "cloudFunction",
        "supabase_edge_function_call" => "edgeFunction",
        "api_call" => "apiResult",
        "supabase_rpc_call" => {
            let f = crate::export::codegen::camel(c.get("function").trim());
            if !f.is_empty() { return Some(format!("{f}Result")); }
            "rpcResult"
        }
        _ => return None,
    };
    Some(format!("{base}{}", random_alphanumeric(3)))
}

/// The original's Add Action closure on an action just picked: a new call's output is named (new_output_name), and a
/// Cloud Function or API call is followed by a Conditional on its response's `succeeded`, its two branches empty.
pub fn added(a: Action) -> Vec<Action> {
    let Action::Do(mut c) = a else { return vec![a] };
    // A picked call's output is the catalogue's base (new_call), the original's empty name.
    if c.output.is_empty() || def(&c.kind).and_then(|d| d.output) == Some(c.output.as_str()) {
        if let Some(name) = new_output_name(&c) { c.output = name; }
    }
    let check = (matches!(c.kind.as_str(), "cloud_function_call" | "api_call") && !c.output.is_empty()).then(|| Action::Conditional {
        condition: Condition { left: format!("{}.succeeded", c.output), op: CondOp::IsTrue, ..Default::default() },
        then: vec![],
        else_ifs: vec![],
        otherwise: vec![],
    });
    std::iter::once(Action::Do(c)).chain(check).collect()
}

/// The actions whose output getActionOutputVariableName (0x11dd390) numbers, and the name of AdMob's (it has no
/// output setting here).
const NUMBERED_OUTPUTS: &[&str] = &["stripe_payment", "braintree", "razorpay", "admob"];

fn output_base(c: &ActionCall) -> String {
    if !c.output.is_empty() { return c.output.clone(); }
    if c.kind == "admob" { return "interstitialAdSuccess".into(); }
    def(&c.kind).and_then(|d| d.output).filter(|o| !o.is_empty()).unwrap_or("result").to_string()
}

/// getActionOutputVariableName (0x11dd390) over a flow: a Stripe, Braintree, Razorpay or AdMob action alone of its
/// class keeps its output name; with others, each is `"$base${rank + 1}"` (trimmed), its rank among them in the flow.
/// Keyed by the call's address while the flow is exported (crate::export::codegen::Gen::output_names).
pub fn numbered_outputs(list: &[Action]) -> std::collections::HashMap<usize, String> {
    let mut by_kind: std::collections::BTreeMap<&str, Vec<&ActionCall>> = Default::default();
    walk(list, &mut |a| {
        if let Action::Do(c) = a {
            if NUMBERED_OUTPUTS.contains(&c.kind.as_str()) { by_kind.entry(NUMBERED_OUTPUTS.iter().find(|k| **k == c.kind).unwrap()).or_default().push(c); }
        }
    });
    let mut names = std::collections::HashMap::new();
    for calls in by_kind.values().filter(|v| v.len() > 1) {
        for (rank, c) in calls.iter().enumerate() {
            names.insert(*c as *const ActionCall as usize, ident(format!("{}{}", output_base(c), rank + 1).trim()));
        }
    }
    names
}

/// The Dart name of a call's output: its number in the flow being exported (numbered_outputs), else its name, else
/// the catalogue's.
pub fn output_name(c: &ActionCall, g: &crate::export::codegen::Gen) -> String {
    g.output_names.as_ref().and_then(|m| m.get(&(c as *const ActionCall as usize)).cloned()).unwrap_or_else(|| ident(&output_base(c)))
}

pub fn new_call(d: &ActionDef) -> ActionCall {
    let mut c = ActionCall { kind: d.id.to_string(), ..Default::default() };
    for p in d.params {
        c.params.insert(p.key.to_string(), p.default.to_string());
    }
    c.output = d.output.unwrap_or("").to_string();
    c
}

// ---------------------------------------------------------------- old <-> catalogue

/// The older built-in actions as catalogue calls (the editor shows everything one way).
pub fn to_call(a: &Action) -> Option<ActionCall> {
    let mk = |id: &str, kv: &[(&str, String)]| {
        let mut c = new_call(def(id).unwrap());
        for (k, v) in kv {
            c.params.insert(k.to_string(), v.clone());
        }
        c
    };
    Some(match a {
        Action::NavigateTo { page } => mk("navigate_to", &[("page", page.to_string())]),
        Action::NavigateBack => mk("navigate_back", &[]),
        Action::ShowSnackBar { message, millis } => mk("show_snack_bar", &[("message", message.clone()), ("duration", millis.to_string())]),
        Action::UpdateAppState { variable, op, value, index } => {
            let mut kv = vec![("variable", variable.clone()), ("op", op.label().to_string()), ("value", value.clone())];
            if !index.is_empty() {
                kv.push(("index", index.clone()));
            }
            mk("update_app_state", &kv)
        }
        Action::LaunchUrl { url } => mk("launch_url", &[("url", url.clone())]),
        Action::Wait { millis } => mk("wait", &[("millis", millis.to_string())]),
        Action::CopyToClipboard { text } => mk("copy_to_clipboard", &[("text", text.clone())]),
        Action::ShowAlertDialog { title, message } => mk("alert_dialog", &[("title", title.clone()), ("message", message.clone())]),
        Action::ToggleDarkMode => mk("set_dark_mode", &[("mode", "Toggle".into())]),
        _ => return None,
    })
}

fn op_of(label: &str) -> StateOp {
    StateOp::ALL.into_iter().find(|o| o.label() == label).unwrap_or(StateOp::Set)
}

/// Catalogue calls that the older code paths already run and export.
pub fn to_legacy(c: &ActionCall) -> Option<Action> {
    let num = |k: &str, d: u32| c.get(k).trim().parse::<f64>().map(|v| v as u32).unwrap_or(d);
    Some(match c.kind.as_str() {
        "navigate_to" => Action::NavigateTo { page: c.get("page").parse().unwrap_or(0) },
        "navigate_back" => Action::NavigateBack,
        "show_snack_bar" => Action::ShowSnackBar { message: c.get("message").into(), millis: num("duration", 4000) },
        "update_app_state" => Action::UpdateAppState { variable: c.get("variable").into(), op: op_of(c.get("op")), value: c.get("value").into(), index: c.get("index").into() },
        "launch_url" => Action::LaunchUrl { url: c.get("url").into() },
        "wait" => Action::Wait { millis: num("millis", 1000) },
        "copy_to_clipboard" => Action::CopyToClipboard { text: c.get("text").into() },
        "alert_dialog" => Action::ShowAlertDialog { title: c.get("title").into(), message: c.get("message").into() },
        _ => return None,
    })
}

/// Rewrite older actions (anywhere in nested lists) as catalogue calls.
pub fn normalize(list: &mut [Action]) {
    for a in list.iter_mut() {
        if let Some(c) = to_call(a) {
            *a = Action::Do(c);
        }
        let n = a.branches().len();
        for b in 0..n {
            if let Some(l) = a.branch_mut(b) {
                normalize(l);
            }
        }
    }
}

/// Every action in a list, nested ones included.
pub fn walk<'a>(list: &'a [Action], f: &mut dyn FnMut(&'a Action)) {
    for a in list {
        f(a);
        for b in a.branches() {
            walk(b, f);
        }
    }
}

// ---------------------------------------------------------------- conditions

fn lookup(rt: &Runtime, name: &str) -> Option<String> {
    if let Some(id) = crate::editor::data::variable_sources::widget_ref(name) {
        return rt.widget_value(id.parse().unwrap_or(0));
    }
    rt.app_state.get(name).or_else(|| rt.page_state.get(name)).or_else(|| rt.constants.get(name)).cloned()
}

/// A condition with its combined checks: all must pass (AND) or any (OR).
pub fn eval(c: &Condition, rt: &Runtime) -> bool {
    let first = eval_one(c, rt);
    if c.extra.is_empty() {
        first
    } else if c.any {
        first || c.extra.iter().any(|x| eval_one(x, rt))
    } else {
        first && c.extra.iter().all(|x| eval_one(x, rt))
    }
}

fn eval_one(c: &Condition, rt: &Runtime) -> bool {
    let v = lookup(rt, &c.left).unwrap_or_else(|| c.left.clone());
    let truthy = |s: &str| !(s.is_empty() || s == "false" || s == "0" || s == "null" || s == "[]");
    let right = rt.resolve(&c.right);
    let nums = (v.trim().parse::<f64>(), right.trim().parse::<f64>());
    let cmp = |f: fn(f64, f64) -> bool, g: fn(&str, &str) -> bool| match nums {
        (Ok(a), Ok(b)) => f(a, b),
        _ => g(&v, &right),
    };
    match c.op {
        CondOp::Equal => cmp(|a, b| a == b, |a, b| a == b),
        CondOp::NotEqual => cmp(|a, b| a != b, |a, b| a != b),
        CondOp::Greater => cmp(|a, b| a > b, |a, b| a > b),
        CondOp::Less => cmp(|a, b| a < b, |a, b| a < b),
        CondOp::GreaterOrEqual => cmp(|a, b| a >= b, |a, b| a >= b),
        CondOp::LessOrEqual => cmp(|a, b| a <= b, |a, b| a <= b),
        CondOp::IsTrue => truthy(&v),
        CondOp::IsFalse => !truthy(&v),
        CondOp::IsSet => !v.is_empty() && v != "null",
        CondOp::IsEmpty => v.is_empty() || v == "[]",
        CondOp::Contains => v.contains(&right),
    }
}

pub fn cond_text(c: &Condition) -> String {
    let mut s = cond_text_one(c);
    for x in &c.extra {
        s.push_str(if c.any { " or " } else { " and " });
        s.push_str(&cond_text_one(x));
    }
    s
}

fn cond_text_one(c: &Condition) -> String {
    let shown = crate::core::bindings::shown_value(&c.left);
    let left = if c.left.is_empty() { "(choose a value)" } else { shown.as_str() };
    if c.op.unary() {
        format!("{left} {}", c.op.label().to_lowercase())
    } else {
        format!("{left} {} {}", c.op.label().to_lowercase(), c.right)
    }
}

// ---------------------------------------------------------------- summaries and checks

pub fn summary(a: &Action, project: &Project) -> String {
    match a {
        Action::Do(c) if crate::editor::data::custom_classes::is_class_action(&c.kind) => crate::editor::data::custom_classes::summary(c, project),
        Action::Do(c) => {
            let Some(d) = def(&c.kind) else { return c.kind.clone() };
            let first = d.params.iter().find(|p| !c.get(p.key).is_empty()).map(|p| {
                let v = c.get(p.key);
                match p.kind {
                    P::Page => project.page(v.parse().unwrap_or(0)).map(|x| x.name.clone()).unwrap_or("no page".into()),
                    P::Component => project.component(v.parse().unwrap_or(0)).map(|x| x.name.clone()).unwrap_or("no component".into()),
                    P::Widget(_) => crate::studio::find_node(project, v.parse().unwrap_or(0)).map(|n| n.display_name()).unwrap_or("all".into()),
                    // A value set from a variable as what it reads (never the binding's JSON).
                    _ => crate::core::bindings::shown_value(v).chars().take(40).collect(),
                }
            });
            let mut s = first.unwrap_or_default();
            let more = more_fields(c).len();
            if more > 0 { s = format!("{s} (+{more} field{})", if more == 1 { "" } else { "s" }); }
            if !c.output.is_empty() {
                s = format!("{s}  → {}", c.output);
            }
            s
        }
        Action::Conditional { condition, .. } | Action::Loop { condition, .. } => cond_text(condition),
        Action::Parallel { branches } => format!("{} branches", branches.len()),
        _ => to_call(a).map(|c| summary(&Action::Do(c), project)).unwrap_or_default(),
    }
}

/// Settings an action can't run without (shown as errors in the status bar).
pub fn problems(a: &Action, project: &Project) -> Vec<String> {
    let mut v = vec![];
    match a {
        Action::Do(c) if !c.disabled => {
            let label = def(&c.kind).map(|d| d.label).unwrap_or("Action");
            let need = |k: &str| c.get(k).trim().is_empty() || c.get(k).trim() == "https://";
            if crate::action::online::handles(c) || c.kind == "upload_signature" {
                v.extend(crate::action::online::problems(c, project));
            }
            if crate::action::export::KINDS.contains(&c.kind.as_str()) {
                v.extend(crate::action::export::problems(c, project));
            }
            match c.kind.as_str() {
                "custom_action" | "custom_function" if crate::editor::code::custom::find(project, if c.kind == "custom_action" { "Actions" } else { "Functions" }, c.get("name")).is_none() => v.push(format!("{label} has no definition selected")),
                kind if crate::editor::data::custom_classes::is_class_action(kind) => v.extend(crate::editor::data::custom_classes::problems(c, project)),
                // An action block that doesn't exist (deleted, renamed, or never made) was exported as an empty
                // function (`// TODO: the actions of this block`): the action did nothing, without a word.
                "action_block" if !project.action_blocks.iter().any(|b| b.name == c.get("name")) => v.push(format!("{label} has no action block selected")),
                "start_periodic_action" | "add_local_app_event_handler" if !c.get("block").trim().is_empty() && !project.action_blocks.iter().any(|b| ident(&b.name) == ident(c.get("block"))) =>
                    v.push(format!("{label} runs the action block {} that doesn't exist", c.get("block").trim())),
                // FlutterFlow 7.2.41 (pp+0xdafa0, seen with a deleted page: shots/chasse-bugs/ff/C6-5): the same message
                // whether the page was deleted or never chosen (it clears a deleted page's action).
                "navigate_to" if project.page(c.get("page").parse().unwrap_or(0)).is_none() => v.push("Navigate action for {owner} set to page that doesn't exist.".into()),
                "custom_auth_login" | "custom_auth_update" if !crate::editor::data::variable_sources::custom_auth(project) => v.push(format!("{label} needs Custom authentication (Settings › Authentication)")),
                "api_call" if !c.get("call").is_empty() => {}
                // Launch URL with no address isn't an error of FlutterFlow's (it opens nothing: HealthCare's share
                // button); a call or a download can't run without one.
                "api_call" | "download_file" if need("url") => v.push(format!("{label} needs a URL")),
                "bottom_sheet" | "custom_dialog" if project.component(c.get("component").parse().unwrap_or(0)).is_none() => v.push(format!("{label} needs a component")),
                // dataTableActionErrors 0x11b99a0, in the original's order.
                "data_table" if !project.roots().into_iter()
                    .any(|root| root.find(c.get("widget").parse().unwrap_or(0)).is_some_and(|n| n.kind == Kind::PaginatedDataTable)) =>
                    v.push("Data Table action for {owner} is trying to update a data table that doesn't exist or is dynamic. Simply tap on this issue to fix.".into()),
                "data_table" if matches!(c.get("type"), "" | "Control Page") && c.get("action") == "Page With Row" && c.get("row").trim().parse::<i64>().is_err() =>
                    v.push("Row index to jump to in Control Data Table action improperly set.".into()),
                "data_table" if c.get("type") == "Update Sorting" && c.get("column").trim().parse::<i64>().is_err() =>
                    v.push("Column index in update Data Table sort action improperly set.".into()),
                "data_table" if c.get("type") == "Update Rows Per Page" && c.get("rows").trim().parse::<i64>().is_err() =>
                    v.push("Rows per page in update Data Table action improperly set.".into()),
                // _clearQueryCacheErrors 0x11b59d4.
                "clear_query_cache" if query_cache_id(project, c.get("query")).is_none() => v.push("Clear query cache action called on a non-existent or inaccessible query.".into()),
                // ClearSignatureActionCodeGen.projectErrorsInternal 0x11b5ccc.
                // "{owner}" is replaced by the page or component name where the issue is listed.
                "clear_signatures" if c.get("widget").trim().is_empty() => v.push("{owner} has a Clear Signatures action but no signature fields have been selected.".into()),
                "clear_signatures" if !project.roots().into_iter()
                    .any(|root| root.find(c.get("widget").parse().unwrap_or(0)).is_some_and(|n| n.kind == Kind::Signature)) =>
                    v.push("Clear Signatures action for {owner} is trying to clear a signature field that doesn't exist. Simply tap on this issue to fix.".into()),
                "update_app_state" if !project.app_state.iter().any(|x| x.name == c.get("variable")) => {
                    v.push(format!("Update App State uses an unknown variable \"{}\"", c.get("variable")))
                }
                "update_app_state" if op_of(c.get("op")).is_list_op() && !project.app_state.iter().any(|x| x.name == c.get("variable") && x.is_list) => {
                    v.push(format!("Update App State: {} needs a list variable, and \"{}\" isn't one", op_of(c.get("op")).label(), c.get("variable")))
                }
                "update_app_state" if wants_index(c) && c.get("index").trim().is_empty() => {
                    v.push(format!("Update App State: {} needs an index", op_of(c.get("op")).label()))
                }
                "update_page_state" if !project.pages.iter().any(|p| p.state.iter().any(|x| x.name == c.get("variable"))) => {
                    v.push(format!("{label} uses an unknown page state field \"{}\"", c.get("variable")))
                }
                "update_component_state" if !project.components.iter().any(|component|component.root.inspector.component_state.iter().any(|v|v.name == c.get("variable"))) => {
                    v.push(format!("{label} uses an unknown component state field \"{}\"",c.get("variable")))
                }
                _ => {}
            }
        }
        // FlutterFlow's two errors of a Conditional Action (7.2.41, pp+0x99d70 and the one after it; seen:
        // shots/chasse-bugs/ff/C3-2, C3-3): a check left unset, and no action in either branch.
        Action::Conditional { condition, else_ifs, then, otherwise } => {
            if condition.left.is_empty() || condition.extra.iter().any(|x| x.left.is_empty()) || else_ifs.iter().any(|e| e.condition.left.is_empty()) {
                v.push("Conditional execution for action is improperly set.".into());
            }
            if then.is_empty() && otherwise.is_empty() && else_ifs.iter().all(|e| e.actions.is_empty()) {
                v.push("Conditional action must have a True or False action.".into());
            }
        }
        Action::Loop { condition, .. } if condition.left.is_empty() => v.push(format!("{} has no condition", a.title())),
        _ => {}
    }
    v
}

// ---------------------------------------------------------------- preview

#[derive(Clone)]
pub struct Confirm {
    pub title: String,
    pub message: String,
    pub cancel: String,
    pub ok: String,
    pub output: String,
}

fn set_state(map: &mut std::collections::HashMap<String, String>, vars: &[Variable], name: &str, op: StateOp, value: &str) {
    let Some(var) = vars.iter().find(|v| v.name == name) else { return };
    let cur = map.get(name).cloned().unwrap_or_default();
    let num = |s: &str| s.trim().parse::<f64>().unwrap_or(0.0);
    let fmt = |x: f64| if var.ty == VarType::Integer { format!("{}", x.round() as i64) } else { format!("{x}") };
    let resolved = crate::studio::resolve_vars(value, map);
    let new = match op {
        StateOp::Set => resolved,
        StateOp::Toggle => (cur.trim() != "true").to_string(),
        StateOp::Increment => fmt(num(&cur) + if value.is_empty() { 1.0 } else { num(&resolved) }),
        StateOp::Decrement => fmt(num(&cur) - if value.is_empty() { 1.0 } else { num(&resolved) }),
        StateOp::Clear => var.default.clone(),
        op => list_update(&cur, var.ty, op, &resolved, ""),
    };
    map.insert(name.to_string(), new);
}

/// A list variable's value in the preview (its JSON text) after a list operation; `value` and `index` resolved.
pub fn list_update(cur: &str, ty: VarType, op: StateOp, value: &str, index: &str) -> String {
    let mut list: Vec<serde_json::Value> = serde_json::from_str(cur).unwrap_or_default();
    let item = match ty {
        VarType::Integer | VarType::Double => value.trim().parse::<f64>().ok().and_then(|x| {
            if ty == VarType::Integer { Some(serde_json::json!(x.round() as i64)) } else { serde_json::Number::from_f64(x).map(serde_json::Value::Number) }
        }).unwrap_or(serde_json::Value::Null),
        VarType::Boolean => serde_json::json!(value.trim() == "true"),
        VarType::String | VarType::ImagePath | VarType::Enum => serde_json::json!(value),
        _ => serde_json::from_str(value).unwrap_or_else(|_| serde_json::json!(value)),
    };
    let at = index.trim().parse::<usize>().ok();
    match op {
        StateOp::AddToList => list.push(item),
        StateOp::RemoveFromList => {
            if let Some(i) = list.iter().position(|x| *x == item) {
                list.remove(i);
            }
        }
        StateOp::RemoveAtIndex => {
            if let Some(i) = at.filter(|i| *i < list.len()) {
                list.remove(i);
            }
        }
        StateOp::InsertAtIndex => {
            if let Some(i) = at.filter(|i| *i <= list.len()) {
                list.insert(i, item);
            }
        }
        StateOp::SetAtIndex => {
            if let Some(slot) = at.and_then(|i| list.get_mut(i)) {
                *slot = item;
            }
        }
        StateOp::ClearList => list.clear(),
        _ => return cur.to_string(),
    }
    serde_json::Value::Array(list).to_string()
}

fn widgets_of(project: &Project, page: u64, kinds: &[Kind]) -> Vec<(u64, Kind)> {
    let mut v = vec![];
    if let Some(p) = project.page(page) {
        p.root.walk(&mut |n| {
            if kinds.is_empty() || kinds.contains(&n.kind) {
                v.push((n.id, n.kind));
            }
        });
    }
    v
}

/// Whether a list would fail in the preview (Try/Catch runs its catch branch then).
pub fn would_fail(list: &[Action], project: &Project) -> bool {
    let mut fail = false;
    walk(list, &mut |a| {
        if let Action::Do(c) = a {
            if !c.disabled && !problems(a, project).is_empty() {
                fail = true;
            }
            let _ = c;
        }
    });
    fail
}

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

// ---------------------------------------------------------------- generated code

/// Names of the custom actions and action blocks the project calls (exported as starter functions).
pub fn custom_code_names(project: &Project) -> (Vec<String>, Vec<String>) {
    let (mut acts, mut blocks) = (vec![], vec![]);
    let mut visit = |list: &[Action]| {
        walk(list, &mut |a| {
            if let Action::Do(c) = a {
                match c.kind.as_str() {
                    "custom_action" => acts.push(ident(c.get("name"))),
                    "action_block" => blocks.push(ident(c.get("name"))),
                    // These also call an action block from the exported code.
                    "start_periodic_action" | "add_local_app_event_handler" if !c.get("block").trim().is_empty() => blocks.push(ident(c.get("block"))),
                    _ => {}
                }
            }
        })
    };
    for p in &project.pages {
        visit(&p.on_load);
        visit(&p.on_dispose);
        p.root.walk(&mut |n| {
            for f in &n.flows {
                visit(&f.actions);
            }
        });
    }
    for c in &project.components {
        c.root.walk(&mut |n| {
            for f in &n.flows {
                visit(&f.actions);
            }
        });
    }
    acts.extend(project.custom_code.iter().filter(|f| f.category == "Actions").map(|f| ident(&f.name)));
    blocks.extend(project.app_events.iter().filter(|e| e.scope == "GLOBAL" && !e.handler.trim().is_empty()).map(|e| ident(&e.handler)));
    acts.sort();
    acts.dedup();
    blocks.sort();
    blocks.dedup();
    (acts, blocks)
}

fn q(s: &str) -> String {
    format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'").replace('$', "\\$").replace('\n', "\\n").replace('\r', "\\r"))
}

/// The request id the export gives a cached backend query named `name` (codegen's cache_name).
pub fn query_cache_id(project: &Project, name: &str) -> Option<String> {
    let name = name.trim();
    if name.is_empty() { return None; }
    let mut found = None;
    let mut visit = |root: &Node| root.walk(&mut |n| {
        if let Some(query) = &n.inspector.backend {
            if query.cache.enabled && query.cache.name == name && found.is_none() {
                found = Some(format!("{:?}:{}:{}", query.kind, query.source, query.cache.name));
            }
        }
    });
    for page in &project.pages { visit(&page.root); }
    for component in &project.components { visit(&component.root); }
    found
}

/// The Dart identifier the export uses for a name (blocks, timers, outputs).
pub fn ident_public(s: &str) -> String { ident(s) }

/// The action block `name` the code of `scope` (the page or component being written, None for the app's blocks)
/// calls: its own block first (a Page Level one), else the app's.
pub fn block_named<'a>(project: &'a Project, name: &str, scope: Option<u64>) -> Option<&'a crate::core::model::ActionBlock> {
    let named = |b: &&crate::core::model::ActionBlock| b.name == name || ident(&b.name) == ident(name);
    project.action_blocks.iter().filter(named).find(|b| b.page.is_some() && b.page == scope)
        .or_else(|| project.action_blocks.iter().filter(named).find(|b| b.page.is_none()))
        .or_else(|| project.action_blocks.iter().find(named))
}

/// A page's or component's callback block (`ActionBlock::callback`) written where it is given, as FlutterFlow writes
/// a callback: `(index) async { … }`, its actions reading what the code around reads (a generated list's item, the
/// widgets' values). None for another block (a function, `block_callee`).
pub fn inline_callback(g: &crate::export::codegen::Gen, name: &str) -> Option<String> {
    let block = block_named(g.project, name, g.page.or(g.component)).filter(|b| b.callback && b.page.is_some())?;
    let params: Vec<String> = block.params.iter().map(|v| ident(&v.name)).collect();
    let mut child = g.child();
    child.actions(1, &block.actions);
    g.imports.borrow_mut().extend(child.imports.borrow().iter().copied());
    if child.uses_state.get() { g.uses_state.set(true); }
    Some(format!("({}) async {{\n  if (!context.mounted) return;\n{}}}", params.join(", "), child.out))
}

/// A custom action's call with its callbacks written where they are given (`inline_callback`): the argument
/// `{{block:<name>}}` becomes the callback's Dart (`{{dart:…}}`, read by `custom::value_dart`).
fn with_inline_callbacks(c: &ActionCall, g: &crate::export::codegen::Gen) -> ActionCall {
    let mut c = c.clone();
    for value in c.params.values_mut() {
        let Some(name) = value.strip_prefix("{{block:").and_then(|v| v.strip_suffix("}}")) else { continue };
        if let Some(code) = inline_callback(g, name.trim()) { *value = format!("{{{{dart:{code}}}}}"); }
    }
    c
}

/// How the code calls the action block `name`: a page's or component's own block is a method of its State
/// (`ActionBlock::page`, as FlutterFlow writes it in the page's model), the app's a function of
/// lib/actions/action_blocks.dart.
pub fn block_callee(project: &Project, name: &str, scope: Option<u64>) -> String {
    match block_named(project, name, scope) {
        Some(b) if b.page.is_some() => ident(&b.name),
        Some(b) => format!("action_blocks.{}", ident(&b.name)),
        None => format!("action_blocks.{}", ident(name)),
    }
}

pub fn ident(s: &str) -> String {
    let c = crate::export::codegen::camel(s);
    if c.is_empty() {
        "result".into()
    } else {
        c
    }
}

pub fn cond_dart(c: &Condition, project: &Project) -> String {
    if c.extra.is_empty() {
        return cond_dart_one(c, project);
    }
    let join = if c.any { " || " } else { " && " };
    std::iter::once(c).chain(c.extra.iter()).map(|x| format!("({})", cond_dart_one(x, project))).collect::<Vec<_>>().join(join)
}

fn cond_dart_one(c: &Condition, project: &Project) -> String {
    // A check with no value yet (the diagnostics warn about it): what the editor's preview gives for it, as a constant
    // the analyzer takes without a warning. `null > 1` didn't compile, and `null == true` was an
    // unnecessary_null_comparison warning (a literal `false` would be dead_code).
    if c.left.trim().is_empty() {
        let holds = eval_one(c, &crate::render::Runtime::default());
        return format!("(null as bool?) {} true /* check with no value */", if holds { "!=" } else { "==" });
    }
    let left = if let Some(b) = crate::core::bindings::bound(&c.left) {
        // A check of a value set from a variable source (an import's condition, a whole expression): `(…) == true`.
        format!("({})", crate::editor::data::variable_sources::dart(&b, project))
    } else if let Some(id) = crate::editor::data::variable_sources::widget_ref(&c.left) {
        crate::editor::data::variable_sources::widget_value_dart(id, project)
    } else if let Some((base, field)) = c.left.split_once('.') {
        format!("{}.{}", ident(base), field)
    } else if project.app_state.iter().chain(project.constants.iter()).any(|v| v.name == c.left) {
        crate::export::codegen::app_state_value(&ident(&c.left))
    } else {
        ident(&c.left)
    };
    // A text variable compares with text (« '5' »), whatever the value looks like.
    let text_left = crate::core::bindings::bound(&c.left).and_then(|b| b.ty).is_some_and(|t| matches!(t, VarType::String | VarType::ImagePath | VarType::VideoPath | VarType::AudioPath | VarType::Enum));
    let right = if !text_left && (c.right.trim().parse::<f64>().is_ok() || c.right == "true" || c.right == "false") { c.right.trim().to_string() } else { q(&c.right) };
    match c.op {
        CondOp::Equal => format!("{left} == {right}"),
        CondOp::NotEqual => format!("{left} != {right}"),
        CondOp::Greater => format!("{left} > {right}"),
        CondOp::Less => format!("{left} < {right}"),
        CondOp::GreaterOrEqual => format!("{left} >= {right}"),
        CondOp::LessOrEqual => format!("{left} <= {right}"),
        CondOp::IsTrue => format!("{left} == true"),
        CondOp::IsFalse => format!("{left} != true"),
        // A text variable (typed, never null) is tested as a text.
        CondOp::IsSet if text_left => format!("{left}.isNotEmpty"),
        CondOp::IsEmpty if text_left => format!("{left}.isEmpty"),
        CondOp::IsSet => format!("({left} != null && '${{{left}}}'.isNotEmpty)"),
        CondOp::IsEmpty => format!("({left} == null || '${{{left}}}'.isEmpty)"),
        CondOp::Contains => format!("'${{{left}}}'.contains({right})"),
    }
}

/// The other fields an Update App / Page / Component State sets after its first (FlutterFlow's one action updating
/// several fields): `more`, a JSON list of {variable, op, value, index}.
pub fn more_fields(c: &ActionCall) -> Vec<std::collections::BTreeMap<String, String>> {
    if !matches!(c.kind.as_str(), "update_app_state" | "update_page_state" | "update_component_state") { return vec![]; }
    c.params.get("more").and_then(|m| serde_json::from_str(m).ok()).unwrap_or_default()
}

/// A state update as one call per field it sets: the first, then each of `more_fields` (the export and the preview
/// run them so, in order).
pub fn each_field(c: &ActionCall) -> Vec<ActionCall> {
    let mut first = c.clone();
    first.params.remove("more");
    let mut out = vec![first];
    for f in more_fields(c) {
        let mut x = ActionCall { kind: c.kind.clone(), disabled: c.disabled, ..Default::default() };
        x.params = f;
        out.push(x);
    }
    out
}

/// A value given to a variable (a page's or component's parameter, a state field) in Dart, of its type: a value set
/// from a variable source or `{{name}}` as it reads, a typed one as a literal.
pub fn variable_value_dart(value: &str, v: &Variable, project: &Project) -> String {
    let ty = if v.ty == VarType::Enum { "String" } else { v.ty.dart() };
    crate::editor::code::custom::value_dart(value.trim(), &crate::editor::code::custom::Parameter { name: v.name.clone(), ty: ty.into(), is_list: v.is_list, nullable: true }, project)
}

/// The values an action passes to a page's or a component's parameters (its `arg:<name>` settings): `'name': value`
/// for a page (its route's arguments), `name: value` for a component, only those it sets.
pub fn passed_arguments(c: &ActionCall, params: &[Variable], project: &Project, map: bool) -> Vec<String> {
    params.iter().filter(|v| !matches!(v.ty, VarType::Action | VarType::ChildWidget) || (!map && v.required)).filter_map(|v| {
        let value = c.params.get(&format!("arg:{}", v.name)).filter(|s| !s.trim().is_empty());
        // A component's required parameter it doesn't give: its default (`required` in the component's constructor).
        let dart = match value {
            Some(value) => variable_value_dart(value, v, project),
            None if !map && v.required => match v.ty {
                // A callback taking its action parameters (Huber Eats' AvailableCountry: `(country) async {}`).
                VarType::Action => format!("({}) async {{}}", (0..v.action_args.len()).map(|i| "_".repeat(i + 1)).collect::<Vec<_>>().join(", ")),
                VarType::ChildWidget => "const SizedBox.shrink()".into(),
                _ if v.is_list => crate::export::codegen::list_literal(v.ty, &v.default),
                _ => crate::export::codegen::state_literal(v.ty, &v.default),
            },
            None => return None,
        };
        Some(if map { format!("{}: {dart}", crate::export::codegen::dart_str(&v.name)) } else { format!("{}: {dart}", ident(&v.name)) })
    }).collect()
}

/// Flutter lines for one catalogue action (the older ones go through codegen's own path).
/// Call Method (`class_call_method`): `<instance>.<member>(<arguments>);`, the arguments (`arg:<name>`) in the order
/// and the form (positional, `{named}`) the method declares in the project's code, its result kept as the output
/// when it has one, awaited when the method returns a Future.
fn class_method_call(c: &ActionCall, project: &Project, out: &str) -> Vec<String> {
    let member = c.get("member").trim();
    let instance = c.get("instance").trim();
    if member.is_empty() || instance.is_empty() { return vec![format!("// Call Method: no {} chosen", if member.is_empty() { "method" } else { "instance" })]; }
    let dynamic = crate::editor::code::custom::Parameter { name: String::new(), ty: "dynamic".into(), is_list: false, nullable: true };
    let receiver = crate::editor::code::custom::value_dart(instance, &dynamic, project);
    // The method's declaration in the project's code: `Future<void> updateCountry(CountryInfo newCountry, {bool x})`.
    let declaration = project.custom_code.iter().filter(|f| !f.exclude).find_map(|f| {
        let src = &f.source;
        let mut from = 0;
        while let Some(i) = src[from..].find(&format!("{member}(")).map(|i| i + from) {
            from = i + member.len() + 1;
            let before = src[..i].chars().next_back();
            if before.is_some_and(|ch| ch.is_alphanumeric() || ch == '_' || ch == '.') { continue }
            let line_start = src[..i].rfind('\n').map(|n| n + 1).unwrap_or(0);
            let head = src[line_start..i].trim();
            // A declaration has a return type before the name (`void`, `Future<…>`, a class), not an assignment or a call.
            if head.is_empty() || head.ends_with('=') || head.ends_with("return") || head.ends_with('(') || head.ends_with(',') || head.contains("new ") { continue }
            let rest = &src[from..];
            let mut depth = 1;
            let end = rest.char_indices().find(|(_, ch)| { match *ch { '(' => depth += 1, ')' => depth -= 1, _ => {} } depth == 0 }).map(|(j, _)| j)?;
            return Some((head.to_string(), rest[..end].to_string()));
        }
        None
    });
    let mut positional: Vec<String> = vec![];
    let mut named: Vec<String> = vec![];
    if let Some((_, params)) = &declaration {
        let mut in_named = false;
        for part in params.split(',') {
            let part = part.trim();
            if part.starts_with('{') || part.starts_with('[') { in_named = part.starts_with('{'); }
            let name = part.trim_matches(|ch: char| "{}[]".contains(ch)).split('=').next().unwrap_or_default().split_whitespace().last().unwrap_or_default().trim_start_matches("this.").to_string();
            if name.is_empty() { continue }
            if in_named { named.push(name) } else { positional.push(name) }
            if part.ends_with('}') || part.ends_with(']') { in_named = false; }
        }
    }
    let arg = |name: &str| c.params.get(&format!("arg:{name}")).map(|v| crate::editor::code::custom::value_dart(v.trim(), &dynamic, project));
    let mut args: Vec<String> = positional.iter().map(|n| arg(n).unwrap_or_else(|| "null".into())).collect();
    args.extend(named.iter().filter_map(|n| arg(n).map(|v| format!("{n}: {v}"))));
    // Arguments the declaration wasn't found for: by name, in the order they were given.
    if declaration.is_none() {
        args.extend(c.params.iter().filter_map(|(k, v)| k.strip_prefix("arg:").map(|n| (n, v))).map(|(n, v)| format!("{n}: {}", crate::editor::code::custom::value_dart(v.trim(), &dynamic, project))));
    }
    let asynchronous = declaration.as_ref().is_some_and(|(head, _)| head.contains("Future"));
    let call = format!("{}({receiver} as dynamic).{member}({})", if asynchronous { "await " } else { "" }, args.join(", "));
    if c.output.trim().is_empty() { vec![format!("{call};")] } else { vec![format!("final {out} = {call};")] }
}

pub fn dart_lines(c: &ActionCall, g: &crate::export::codegen::Gen) -> Vec<String> {
    let project = g.project;
    let label = def(&c.kind).map(|d| d.label).unwrap_or("Action");
    let out = output_name(c, g);
    // The classes of the page or component an argument names.
    let comp = |k: &str| project.component(c.get(k).parse().unwrap_or(0)).map(|x| g.names.component_class(&x.name));
    let page = |k: &str| project.page(c.get(k).parse().unwrap_or(0)).map(|x| g.names.page_class(&x.name));
    let q = |s: &str| crate::localization::expression(project,s);
    if let Some(lines) = crate::action::online::dart_lines(c, g, &out) {
        return lines;
    }
    if let Some(lines) = crate::action::export::dart_lines(c, g, &out) {
        return lines;
    }
    match c.kind.as_str() {
        "navigate_to" => {
            // A page of a FlutterFlow library (an import's): only inside FlutterFlow.
            if page("page").is_none() && !c.get("library_page").is_empty() {
                return vec![format!("// Navigate To: page {} of a library outside this project", c.get("library_page"))];
            }
            let Some(p) = page("page") else { return vec!["// Navigate To: no page selected".into()] };
            // The values given to the page's parameters, its route's arguments.
            let params = project.page(c.get("page").parse().unwrap_or(0)).map(|t| t.params.clone()).unwrap_or_default();
            let args = passed_arguments(c, &params, project, true);
            let arguments = if args.is_empty() { String::new() } else { format!(", arguments: {{{}}}", args.join(", ")) };
            let ty = match c.get("transition") {
                "Right to Left" => "rightToLeft",
                "Left to Right" => "leftToRight",
                "Top to Bottom" => "topToBottom",
                "Bottom to Top" => "bottomToTop",
                "Scale" => "scale",
                _ => "fade",
            };
            let has = c.get("transition") != "None";
            let ms = c.get("duration").trim().parse::<f64>().unwrap_or(TRANSITION_DEFAULT_MS as f64) as i64;
            vec![format!(
                "context.{}({p}.routeName, transition: TransitionInfo(hasTransition: {has}, transitionType: PageTransitionType.{ty}, duration: Duration(milliseconds: {ms})){arguments});",
                if c.get("replace") == "true" { "replaceNamed" } else if c.get("allow_back") == "false" { "goNamed" } else { "pushNamed" }
            )]
        }
        "confirm_dialog" => vec![
            format!("var {out} = await showDialog<bool>("),
            "  context: context,".into(),
            "  builder: (alertDialogContext) => AlertDialog(".into(),
            format!("    title: Text({}),", q(c.get("title"))),
            format!("    content: Text({}),", q(c.get("message"))),
            "    actions: [".into(),
            format!("      TextButton(onPressed: () => Navigator.pop(alertDialogContext, false), child: Text({})),", q(c.get("cancel"))),
            format!("      TextButton(onPressed: () => Navigator.pop(alertDialogContext, true), child: Text({})),", q(c.get("confirm"))),
            "    ],".into(),
            "  ),".into(),
            ") ?? false;".into(),
        ],
        "informational_dialog" => vec![
            "await showDialog(".into(),
            "  context: context,".into(),
            format!("  builder: (alertDialogContext) => AlertDialog(title: Text({}), content: Text({}), actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: Text({}))]),", q(c.get("title")), q(c.get("message")),
                q(if c.params.contains_key("button") { c.get("button") } else { "Ok" })),
            ");".into(),
        ],
        "bottom_sheet" => match comp("component") {
            Some(n) => {
                // The values given to the component's parameters, its background and barrier colours.
                let params = project.component(c.get("component").parse().unwrap_or(0)).map(|x| x.root.inspector.component_parameters.clone()).unwrap_or_default();
                let args = passed_arguments(c, &params, project, false).join(", ");
                let colour = |key: &str| (!c.get(key).trim().is_empty()).then(|| crate::editor::code::custom::value_dart(c.get(key), &crate::editor::code::custom::Parameter { name: key.into(), ty: "Color".into(), is_list: false, nullable: false }, project));
                let colours: String = [("backgroundColor", colour("background")), ("barrierColor", colour("barrier"))].into_iter()
                    .filter_map(|(k, v)| v.map(|v| format!("{k}: {v}, "))).collect();
                // The value its Dismiss gives back, when the flow reads it (the action's output).
                let result = if c.output.trim().is_empty() { String::new() } else { format!("final {out} = ") };
                vec![format!("{result}await showModalBottomSheet(isScrollControlled: true, {colours}isDismissible: {}, enableDrag: {}, context: context, builder: (context) => Padding(padding: MediaQuery.viewInsetsOf(context), child: {n}({args})));", c.get("dismissible") != "false", c.get("dismissible") != "false")]
            }
            None => vec!["// Bottom Sheet: no component selected".into()],
        },
        "custom_dialog" => match comp("component") {
            Some(n) => {
                // The values given to the component's parameters, and the value its Dismiss gives back.
                let params = project.component(c.get("component").parse().unwrap_or(0)).map(|x| x.root.inspector.component_parameters.clone()).unwrap_or_default();
                let args = passed_arguments(c, &params, project, false).join(", ");
                let result = if c.output.trim().is_empty() { String::new() } else { format!("final {out} = ") };
                vec![format!("{result}await showDialog(barrierDismissible: {}, context: context, builder: (dialogContext) => Dialog(child: {n}({args})));", c.get("dismissible") != "false")]
            }
            None => vec!["// Custom Dialog: no component selected".into()],
        },
        // Close the dialog or bottom sheet, with the value it gives back (FlutterFlow's « Dismiss » with a result).
        "dismiss_dialog" if !c.get("result").trim().is_empty() => vec![format!("Navigator.pop(context, {});", crate::editor::code::custom::value_dart(c.get("result").trim(), &crate::editor::code::custom::Parameter { name: "result".into(), ty: "dynamic".into(), is_list: false, nullable: true }, project))],
        "dismiss_dialog" => vec!["Navigator.pop(context);".into()],
        "hide_snack_bar" => vec!["ScaffoldMessenger.of(context).hideCurrentSnackBar();".into()],
        // A page opens its own Scaffold's drawer; a component (which has no scaffoldKey: E-Commerce Sample
        // Application's Modal07) the Scaffold around it.
        "open_drawer" => {
            let scaffold = if g.component.is_some() { "Scaffold.of(context)" } else { "scaffoldKey.currentState!" };
            vec![if c.get("drawer") == "End Drawer" { format!("{scaffold}.openEndDrawer();") } else { format!("{scaffold}.openDrawer();") }]
        }
        // A component's (which has no scaffoldKey: E-Commerce's CartEndDrawer) closes the Scaffold around it.
        "close_drawer" => {
            let scaffold = if g.component.is_some() { "Scaffold.of(context)" } else { "scaffoldKey.currentState!" };
            vec![format!("if ({scaffold}.isDrawerOpen || {scaffold}.isEndDrawerOpen) {{"), "  Navigator.pop(context);".into(), "}".into()]
        }
        "haptic_feedback" => vec![match c.get("type") {
            "Medium" => "HapticFeedback.mediumImpact();".into(),
            "Heavy" => "HapticFeedback.heavyImpact();".into(),
            "Selection Click" => "HapticFeedback.selectionClick();".into(),
            "Vibrate" => "HapticFeedback.vibrate();".into(),
            _ => "HapticFeedback.lightImpact();".into(),
        }],
        "unfocus" => vec!["FocusScope.of(context).unfocus();".into()],
        "set_app_language" => vec![format!("await setAppLanguage(context, {});", q(c.get("language")))],
        "request_permissions" => {
            if c.get("permission") == "Photo Library" {
                let mut lines = vec!["if (!kIsWeb) {".into(), "  if (defaultTargetPlatform == TargetPlatform.android) {".into(), "    await Permission.storage.request();".into()];
                if crate::core::project_setting::android::BROAD_MEDIA.on(project) {
                    lines.push("    await Permission.photos.request();".into());
                }
                lines.extend(["  } else {".into(), "    await Permission.photos.request();".into(), "  }".into(), "}".into()]);
                return lines;
            }
            let permission = match c.get("permission") {
                "Camera" => "camera", "Microphone" => "microphone", "Photo Library" => "photos", "Photo Library Add" => "photosAddOnly",
                "Location" => "locationWhenInUse", "Background Location" => "locationAlways", "Contacts" => "contacts", "Calendar" => "calendarFullAccess",
                "Bluetooth" => "bluetoothConnect", "Notifications" => "notification", "Speech Recognition" => "speech", "Motion" => "sensors",
                "App Tracking" => "appTrackingTransparency", "Storage" => "storage", "Media Video" => "videos", "Media Audio" => "audio", "Exact Alarms" => "scheduleExactAlarm",
                _ => return vec!["// This permission is configured in the platform manifest; it has no standalone runtime permission request.".into()],
            };
            vec![format!("if (!kIsWeb) {{ await Permission.{permission}.request(); }}")]
        }
        "share" => vec![format!("await Share.share({});", q(c.get("text")))],
        "debug_log" => vec![format!("debugPrint({});", q(c.get("message")))],
        "set_dark_mode" => vec![match c.get("mode") {
            "Light" => "setDarkModeSetting(context, ThemeMode.light);".into(),
            "System" => "setDarkModeSetting(context, ThemeMode.system);".into(),
            "Toggle" => "setDarkModeSetting(context, Theme.of(context).brightness == Brightness.dark ? ThemeMode.light : ThemeMode.dark);".into(),
            _ => "setDarkModeSetting(context, ThemeMode.dark);".into(),
        }],
        "api_call" => vec![format!("final {out} = await {api}.call({}, {}, body: {});", q(c.get("method")), q(c.get("url")), q(c.get("body")), api = g.names.api)],
        // createShaderAnimationActionCode (0x113b7dc): the shader's running flag; Reset turns it
        // off, then on again after the next frame.
        "shader_animation" if c.get("widget").is_empty() => vec![],
        "shader_animation" => {
            let flag = format!("_shaderAnimRunning['{}']", c.get("widget"));
            match c.get("action") {
                "Stop Shader Animation" => vec![format!("safeSetState(() => {flag} = false);")],
                "Reset Shader Animation" => vec![
                    format!("safeSetState(() => {flag} = false);"),
                    "SchedulerBinding.instance.addPostFrameCallback((_) {".into(),
                    format!("  safeSetState(() => {flag} = true);"),
                    "});".into(),
                ],
                _ => vec![format!("safeSetState(() => {flag} = true);")],
            }
        }
        "widget_animation" => if crate::editor::property::inspector_export::uses_animations(project) {
            vec![format!("{run_widget_animation}({}, {});",crate::export::codegen::state_literal(VarType::String,c.get("widget")),crate::export::codegen::state_literal(VarType::String,c.get("action")), run_widget_animation = g.names.run_widget_animation)]
        } else { vec![] },
        "update_page_state" | "update_component_state" if c.get("variable").trim().is_empty() => vec![format!("// {label}: no field selected")],
        "update_page_state" | "update_component_state" => {
            let name = c.get("variable");
            let var = ident(name);
            // The component's (or page's) variable of that name, then the other kind's: the code is
            // written where both may hold it.
            // Those of the page or component being written first: another page's « progress » (a Boolean) made a
            // Double's increment `progress + false`.
            let own_page = g.page.and_then(|id| project.page(id)).and_then(|p| p.state.iter().find(|v| v.name == name));
            let own_component = g.component.and_then(|id| project.components.iter().find(|x| x.id == id)).and_then(|x| x.root.inspector.component_state.iter().find(|v| v.name == name));
            let component = || own_component.or_else(|| project.components.iter().flat_map(|c| &c.root.inspector.component_state).find(|v| v.name == name));
            let page = || own_page.or_else(|| project.pages.iter().flat_map(|p| &p.state).find(|v| v.name == name));
            let variable = if c.kind == "update_component_state" { component().or_else(page) } else { page().or_else(component) };
            // A variable it can't find is counted when incremented or decremented.
            let counted = matches!(op_of(c.get("op")), StateOp::Increment | StateOp::Decrement);
            let ty = variable.map(|v| v.ty).unwrap_or(if counted { VarType::Double } else { VarType::String });
            // A number or a boolean given as a whole `{{name}}` is that variable (a widget's value, an action input…);
            // a text interpolates it (q). A value set from a variable source is its value, whatever the type.
            let reference = |s: &str| s.trim().strip_prefix("{{").and_then(|r| r.strip_suffix("}}")).is_some_and(|r| !r.contains("{{") && !r.starts_with("fn:"));
            let lit = |s: &str| match ty {
                _ if crate::core::bindings::bound(s).is_some() => crate::editor::code::custom::value_dart(s.trim(), &Default::default(), project),
                VarType::Integer | VarType::Double | VarType::Boolean if reference(s) => crate::editor::code::custom::value_dart(s.trim(), &Default::default(), project),
                VarType::Integer | VarType::Double => {
                    if s.trim().is_empty() {
                        "1".into()
                    } else {
                        s.trim().to_string()
                    }
                }
                VarType::Boolean => (s.trim() == "true").to_string(),
                _ => q(s),
            };
            let stmt = match op_of(c.get("op")) {
                // A list set to nothing (a value the import couldn't read): its default, not a text.
                StateOp::Set if c.get("value").trim().is_empty() && variable.is_some_and(|v| v.is_list) => format!("{var} = {};", variable.map(|v| crate::export::codegen::list_literal(v.ty, &v.default)).unwrap_or_default()),
                StateOp::Set => format!("{var} = {};", lit(c.get("value"))),
                StateOp::Toggle => format!("{var} = !{var};"),
                // An integer plus a value that isn't one is a num: back to an int, as the field is.
                op @ (StateOp::Increment | StateOp::Decrement) if ty == VarType::Integer && !variable.is_some_and(|v| v.is_list) && lit(c.get("value")).trim().parse::<i64>().is_err() => {
                    format!("{var} = ({var} {} {}).toInt();", if op == StateOp::Increment { "+" } else { "-" }, lit(c.get("value")))
                }
                StateOp::Increment => format!("{var} = {var} + {};", lit(c.get("value"))),
                StateOp::Decrement => format!("{var} = {var} - {};", lit(c.get("value"))),
                StateOp::Clear => format!("{var} = {};",variable.map(|v|if v.is_list {crate::export::codegen::list_literal(v.ty,&v.default)} else {crate::export::codegen::state_literal(v.ty,&v.default)}).unwrap_or_else(||"null".into())),
                // The list operations, on a list field.
                op if !variable.is_some_and(|v| v.is_list) => format!("// {label}: {} needs a list field", op.label()),
                op => {
                    let index = || crate::editor::code::custom::value_dart(c.get("index").trim(), &crate::editor::code::custom::Parameter { name: "index".into(), ty: "int".into(), is_list: false, nullable: false }, project);
                    match op {
                        StateOp::AddToList => format!("{var}.add({});", lit(c.get("value"))),
                        StateOp::RemoveFromList => format!("{var}.remove({});", lit(c.get("value"))),
                        StateOp::RemoveAtIndex => format!("{var}.removeAt({});", index()),
                        StateOp::InsertAtIndex => format!("{var}.insert({}, {});", index(), lit(c.get("value"))),
                        StateOp::SetAtIndex => format!("{var}[{}] = {};", index(), lit(c.get("value"))),
                        _ => format!("{var}.clear();"),
                    }
                }
            };
            vec![stmt, "safeSetState(() {});".into()]
        }
        // Nothing to rebuild in an action block (no page of its own).
        "rebuild" if g.in_action_block => vec![],
        "rebuild" => vec!["safeSetState(() {});".into()],
        // Control Page View / Control Carousel: the widget's controller in the page state (PageController,
        // CarouselSliderController) moves to the next or previous page, or to the page index (at least 0).
        "page_view" | "carousel" => {
            let target = c.get("widget");
            let (kind, map) = if c.kind == "page_view" { (Kind::PageView, "_pageControllers") } else { (Kind::Carousel, "_carouselControllers") };
            if crate::studio::find_node(project, target.parse().unwrap_or(0)).is_none_or(|n| n.kind != kind) {
                return vec![format!("// {label}: no {} selected", if c.kind == "page_view" { "page view" } else { "carousel" })];
            }
            let controller = format!("{map}['{target}']");
            // The index typed, or a variable's value (an import's Jump To).
            let index = if crate::core::bindings::bound(c.get("index")).is_some() {
                crate::editor::code::custom::value_dart(c.get("index"), &crate::editor::code::custom::Parameter { name: "index".into(), ty: "int".into(), is_list: false, nullable: false }, project)
            } else { (c.get("index").trim().parse::<f64>().unwrap_or(0.0).max(0.0) as i64).to_string() };
            vec![match c.get("action") {
                "Previous" => format!("await {controller}?.previousPage(duration: Duration(milliseconds: 300), curve: Curves.ease);"),
                "Jump To" => format!("await {controller}?.animateToPage({index}, duration: Duration(milliseconds: 500), curve: Curves.ease);"),
                _ => format!("await {controller}?.nextPage(duration: Duration(milliseconds: 300), curve: Curves.ease);"),
            }]
        }
        // Toggle Expandable: the Expandable's ExpandableController (widgets::expandable) opens or closes it.
        "toggle_expandable" => {
            let target = c.get("widget");
            if crate::studio::find_node(project, target.parse().unwrap_or(0)).is_none_or(|n| n.kind != Kind::Expandable) {
                return vec![format!("// {label}: no expandable selected")];
            }
            vec![format!("{}?.toggle();", crate::widget::expandable::controller(target))]
        }
        // scrollToPercentageActionCode (0x1159d5c): animateTo on the target's controller.
        "scroll_to" => {
            let target = c.get("widget");
            if target.is_empty() {
                return vec![];
            }
            let controller = format!("_scrollControllers['{target}']");
            let max = format!("{controller}!.position.maxScrollExtent");
            let value = scroll_fraction(c);
            let offset: f64 = c.get("offset").trim().parse().unwrap_or(0.0);
            let target_offset = if c.get("mode") == "Pixels" {
                format!("({}).clamp(0.0, {max})", dart_number(value))
            } else {
                let base = if value == 0.0 { "0".to_string() } else if value == 1.0 { max.clone() } else { format!("{max} * ({})", dart_number(value)) };
                if offset != 0.0 { format!("({base}) + ({})", dart_number(offset)) } else { base }
            };
            let ms = c.get("duration").trim().parse::<f64>().unwrap_or(100.0) as i64;
            let curve = curve_dart(c.get("curve"));
            vec![
                format!("await {controller}?.animateTo("),
                format!("  {target_offset},"),
                format!("  duration: Duration(milliseconds: {ms}),"),
                format!("  curve: Curves.{curve},"),
                ");".into(),
            ]
        }
        // scrollToIndexActionCode (0x1159960): jumpTo, or scrollTo when animated, on the list's
        // ItemScrollController once it is attached; Center aligns at 0.5, anything else at 0.0.
        "scroll_to_index" => {
            let target = c.get("widget");
            if target.is_empty() {
                return vec![];
            }
            let controller = format!("_itemScrollControllers['{target}']");
            let index = c.get("index").trim().parse::<f64>().unwrap_or(0.0).max(0.0) as i64;
            let alignment = if c.get("alignment") == "Center" { "0.5" } else { "0.0" };
            if c.get("animate") != "true" {
                return vec![format!("if ({controller}?.isAttached ?? false) {{ {controller}!.jumpTo(index: {index}, alignment: {alignment}); }}")];
            }
            let ms = c.get("duration").trim().parse::<f64>().unwrap_or(100.0) as i64;
            vec![
                format!("if ({controller}?.isAttached ?? false) {{"),
                format!("  await {controller}!.scrollTo("),
                format!("    index: {index},"),
                format!("    alignment: {alignment},"),
                format!("    duration: Duration(milliseconds: {ms}),"),
                format!("    curve: Curves.{},", curve_dart(c.get("curve"))),
                "  );".into(),
                "}".into(),
            ]
        }
        // createDataTableActionCode (0x1146208): the table's controller pages, sorts or sets the
        // rows per page; nothing when the table is gone.
        "data_table" => {
            let target = c.get("widget");
            let exists = project.roots().into_iter()
                .any(|root| root.find(target.parse().unwrap_or(0)).is_some_and(|n| n.kind == Kind::PaginatedDataTable));
            if !exists {
                return vec![];
            }
            let controller = format!("_dataTableControllers['{target}']");
            let int = |key: &str| c.get(key).trim().parse::<i64>().unwrap_or(0);
            match c.get("type") {
                "Update Sorting" => vec![format!("{controller}?.updateSort(columnIndex: {}, ascending: {},);", int("column"), c.get("ascending") != "false")],
                "Update Rows Per Page" => vec![format!("{controller}?.paginatorController.setRowsPerPage({});", int("rows"))],
                _ => vec![match c.get("action") {
                    "First Page" => format!("{controller}?.paginatorController.goToFirstPage();"),
                    "Last Page" => format!("{controller}?.paginatorController.goToLastPage();"),
                    "Previous Page" => format!("{controller}?.paginatorController.goToPreviousPage();"),
                    "Page With Row" => format!("{controller}?.paginatorController.goToPageWithRow({});", int("row")),
                    _ => format!("{controller}?.paginatorController.goToNextPage();"),
                }],
            }
        }
        "semantics_announce" => vec![format!("SemanticsService.sendAnnouncement(View.of(context), {}, TextDirection.ltr);", q(c.get("message")))],
        // A custom action left out of compilation (a FlutterFlow library's): not called, its output empty.
        "custom_action" if crate::editor::code::custom::find(project, "Actions", c.get("name")).is_some_and(|f| f.exclude) => {
            let mut lines = vec![format!("// Custom Action {}: excluded from compilation, not called", c.get("name"))];
            if !c.output.is_empty() { lines.push(format!("dynamic {out};")); }
            lines
        }
        "custom_action" if c.get("non_blocking") == "true" => {
            // Not waited for (FlutterFlow's nonBlocking): started, the flow goes on.
            let expression = crate::editor::code::custom::action_dart(&with_inline_callbacks(c, g), project);
            vec![format!("{};", expression.strip_prefix("await ").unwrap_or(&expression))]
        }
        "custom_action" | "custom_function" => {
            let expression = crate::editor::code::custom::action_dart(&with_inline_callbacks(c, g), project);
            let file = crate::editor::code::custom::find(project, if c.kind == "custom_action" { "Actions" } else { "Functions" }, c.get("name"));
            if !c.output.is_empty() && file.is_some_and(|f| f.return_type != "void") { vec![format!("final {out} = {expression};")] }
            else { vec![format!("{expression};")] }
        }
        kind if crate::editor::data::custom_classes::is_class_action(kind) => crate::editor::data::custom_classes::dart_lines(c, project),
        "action_block" => {
            let scope = g.page.or(g.component);
            let block = block_named(project, c.get("name"), scope);
            let callee = block_callee(project, c.get("name"), scope);
            let args: Vec<String> = block.map(|b| b.params.iter().filter_map(|v| {
                let value = c.params.get(&format!("arg:{}", v.name)).map(|s| s.trim()).filter(|s| !s.is_empty())?;
                // A value set from a variable source (an import's): its Dart, not its text.
                let bound = crate::core::bindings::bound(value).is_some() || value.starts_with("{{");
                let code = if bound { crate::editor::code::custom::value_dart(value, &crate::editor::code::custom::Parameter { name: v.name.clone(), ty: "dynamic".into(), is_list: v.is_list, nullable: true }, project) }
                    else if v.ty == VarType::String && !value.starts_with(['\'', '"']) { crate::export::codegen::dart_str(value) } else { value.to_string() };
                Some(format!(" {}: {code}", ident(&v.name)))
            }).collect()).unwrap_or_default();
            // The value its Return Value gives back, when the flow reads it (the action's output).
            if c.output.trim().is_empty() { vec![format!("await {callee}(context,{});", args.join(","))] }
            else { vec![format!("final {out} = await {callee}(context,{});", args.join(","))] }
        }
        "custom_code_call" => c.get("code").lines().map(String::from).collect(),
        // Custom Class Actions › Call Method: the method of the instance (a page's or component's state, a variable),
        // its arguments positional or named as the class declares them (SmartPickers' `phonePicker.updateCountry(selection)`
        // wrote nothing).
        "class_call_method" => class_method_call(c, project, &out),
        "return_value" => vec![format!("return {};", crate::editor::code::custom::value_dart(c.get("value").trim(), &crate::editor::code::custom::Parameter { name: "value".into(), ty: "dynamic".into(), is_list: false, nullable: true }, project))],
        "loop_counter" => {
            let name = ident(c.get("name"));
            let value = c.get("value").trim();
            let value = if value.is_empty() { "0" } else { value };
            vec![if c.get("assign") == "true" { format!("{name} = {value};") } else { format!("var {name} = {value};") }]
        }
        // Dart from the original's generators (MECHANICS.md, "Decompiled action code generators").
        "call_number" => vec![format!("await launchUrl(Uri(scheme: 'tel', path: {},));", q(c.get("number")))],
        "send_email" => vec![format!(
            "await launchUrl(Uri(scheme: 'mailto', path: {}, query: {{'subject': {}, 'body': {},}}.entries.map((MapEntry<String, String> e) => '${{Uri.encodeComponent(e.key)}}=${{Uri.encodeComponent(e.value)}}').join('&'),));",
            q(c.get("to")), q(c.get("subject")), q(c.get("body")))],
        "send_sms" => vec![
            format!("if (isiOS) {{ await launchUrl(Uri.parse(\"sms:${{{}}}&body=${{Uri.encodeComponent({})}}\")); }}", q(c.get("number")), q(c.get("message"))),
            format!("else {{ await launchUrl(Uri(scheme: 'sms', path: {}, queryParameters: <String, String>{{'body': {},}},)); }}", q(c.get("number")), q(c.get("message"))),
        ],
        "date_time_picker" => {
            let date = "await showDatePicker(context: context, initialDate: getCurrentTimestamp, firstDate: DateTime(1900), lastDate: DateTime(2050))";
            let time = "await showTimePicker(context: context, initialTime: TimeOfDay.fromDateTime(getCurrentTimestamp))";
            let mut lines = match c.get("mode") {
                "Time" => vec![format!("final {out}Time = {time};"), format!("final {out} = {out}Time == null ? null : DateTime(getCurrentTimestamp.year, getCurrentTimestamp.month, getCurrentTimestamp.day, {out}Time.hour, {out}Time.minute);")],
                "Date and Time" => vec![format!("final {out}Date = {date};"), format!("final {out}Time = {out}Date == null ? null : {time};"), format!("final {out} = {out}Date == null ? null : DateTime({out}Date.year, {out}Date.month, {out}Date.day, {out}Time?.hour ?? 0, {out}Time?.minute ?? 0);")],
                _ => vec![format!("final {out} = {date};")],
            };
            // The date, kept for a Form's rule (crate::editor::property::form_validation::KEEP: `_values['<widget>']`, read by Validate
            // Form) when one was picked.
            if let Some(id) = c.get(crate::editor::property::form_validation::KEEP).trim().parse::<u64>().ok().filter(|_| !g.in_action_block) {
                lines.push(format!("if ({out} != null) {{ safeSetState(() => _values['{id}'] = {out}); }}"));
            }
            lines
        }
        // _createClearQueryCacheActionCode 0x1141860: nothing when no cached query has that name;
        // otherwise clear<Name>Cache() or clear<Name>CacheKey(<key>). The rebuild keeps one
        // cache map, so it clears the entries of that query (and key).
        "clear_query_cache" => {
            let Some(id) = query_cache_id(project, c.get("query")) else { return vec![] };
            let key = c.get("key").trim();
            if key.is_empty() { vec![format!("{clear_query_cache_named}({});", crate::export::codegen::state_literal(VarType::String, &id), clear_query_cache_named = g.names.clear_query_cache_named)] }
            else { vec![format!("{clear_query_cache_named}({}, uniqueKey: {});", crate::export::codegen::state_literal(VarType::String, &id), q(key), clear_query_cache_named = g.names.clear_query_cache_named)] }
        }
        // triggerAppEventCode 0x11629a8: nothing when the event does not exist; otherwise
        // AppEventService.instance.triggerAppEvent(<Event>(data:, timestamp:, waitForCompletion:)).
        "trigger_app_event" => {
            let Some(event) = project.app_events.iter().find(|e| e.name == c.get("event")) else { return vec![] };
            // With a data type the event always gets `data:` — the Data field is a Dart
            // expression; empty gives null (nullable) or an empty struct.
            let data = if event.data_type.is_empty() { String::new() } else {
                let value = c.get("data").trim();
                let value = if !value.is_empty() { value.to_string() } else if event.nullable { "null".into() } else { format!("{}Struct()", crate::export::codegen::pascal(&event.data_type)) };
                format!("data: {value}, ")
            };
            vec![format!("{app_event_service}.instance.triggerAppEvent({}({data}timestamp: DateTime.now(), waitForCompletion: {},), context: context,);",
                crate::export::codegen::pascal(&event.name), c.get("wait") != "false", app_event_service = g.names.app_event_service)]
        }
        // addLocalAppEventHandlerCode 0x1134ec0: subscription to localEventsStream filtered by type.
        "add_local_app_event_handler" => {
            let Some(event) = project.app_events.iter().find(|e| e.name == c.get("event") && e.scope == "LOCAL") else { return vec![] };
            let class = crate::export::codegen::pascal(&event.name);
            let block = c.get("block").trim();
            let data = if event.data_type.is_empty() { "" } else { " data: event.data," };
            let body = if block.is_empty() { String::new() } else { format!(" await {}(context,{data});", block_callee(project, block, g.page.or(g.component))) };
            vec![
                format!("_eventSubscriptions['{class}']?.cancel();"),
                format!("_eventSubscriptions['{class}'] = {app_event_service}.instance.localEventsStream.where((event) => event is {class}).cast<{class}>().listen(({class} event) async {{{body} }});", app_event_service = g.names.app_event_service),
            ]
        }
        // cancelLocalAppEventHandlerCode 0x1140a74: <subscription>?.cancel();
        "cancel_local_app_event_handler" => vec![format!("_eventSubscriptions['{}']?.cancel();", crate::export::codegen::pascal(c.get("event")))],
        // createPeriodicActionCode 0x115d9e4: InstantTimer.periodic(duration, callback, startImmediately).
        "start_periodic_action" => {
            let name = ident(c.get("name"));
            let ms = c.get("interval").trim().parse::<f64>().unwrap_or(1000.0).max(1.0) as i64;
            let block = c.get("block").trim();
            // A page's own periodic actions run in the timer's callback (`inline_callback`).
            let body = if block.is_empty() { String::new() } else if let Some(code) = inline_callback(g, block) { format!(" await ({code})();") } else { format!(" await {}(context);", block_callee(project, block, g.page.or(g.component))) };
            vec![
                format!("{periodic_timers}['{name}']?.cancel();", periodic_timers = g.names.periodic_timers),
                format!("{periodic_timers}['{name}'] = InstantTimer.periodic(duration: Duration(milliseconds: {ms}), callback: (timer) async {{{body} }}, startImmediately: {},);", c.get("start_immediately") != "false", periodic_timers = g.names.periodic_timers),
            ]
        }
        // createStopPeriodicActionCode 0x115e0e0: <timer>?.cancel();
        "stop_periodic_action" => vec![format!("{periodic_timers}['{}']?.cancel();", ident(c.get("name")), periodic_timers = g.names.periodic_timers)],
        // createBarcodeScanActionCode 0x113e08c.
        "scan_barcode" => {
            let mode = if c.get("mode") == "Barcode" { "ScanMode.BARCODE" } else { "ScanMode.QR" };
            vec![format!("final {out} = await FlutterBarcodeScanner.scanBarcode('#C62828', {}, true, {mode},);", q(c.get("cancel")))]
        }
        // createBiometricVerificationActionCode 0x113e26c.
        "biometric_verification" => {
            let options = if c.get("biometric_only") == "true" { ", options: const AuthenticationOptions(biometricOnly: true)" } else { "" };
            vec![
                format!("bool {out} = false;"),
                "final localAuth = LocalAuthentication();".into(),
                "bool isBiometricSupported = await localAuth.isDeviceSupported();".into(),
                "bool canCheckBiometrics = await localAuth.canCheckBiometrics;".into(),
                "if (isBiometricSupported && canCheckBiometrics) {".into(),
                format!("  try {{ {out} = await localAuth.authenticate(localizedReason: {}{options}); }} on PlatformException {{ {out} = false; }}", q(c.get("reason"))),
                "  safeSetState(() {});".into(),
                "}".into(),
            ]
        }
        // createPlaySoundActionCode 0x115587c (just_audio, player "soundPlayer"; a named one is its own player, which
        // Stop Sound names).
        "play_sound" => {
            let audio = c.get("audio").trim();
            let source = if crate::core::bindings::bound(audio).is_some() || audio.starts_with("{{") { format!("setUrl({})", crate::editor::code::custom::string_dart(audio, project)) }
                else if audio.starts_with("http") || audio.is_empty() { format!("setUrl({})", q(audio)) }
                else { format!("setAsset('assets/audios/{}')", audio.rsplit('/').next().unwrap_or(audio)) };
            let player = sound_player(c.get("name"));
            let mut lines = vec![format!("{player} ??= AudioPlayer();"), format!("if ({player}!.playing) {{ await {player}!.stop(); }}")];
            if let Ok(volume) = c.get("volume").trim().parse::<f64>() { lines.push(format!("{player}!.setVolume({volume});")); }
            if c.get("await") == "true" {
                lines.push(format!("await {player}!.{source};"));
                lines.push(format!("await {player}!.play();"));
            } else {
                lines.push(format!("{player}!.{source}.then((_) => {player}!.play());"));
            }
            lines
        }
        // StopSoundActionCodeGen::generateCode 0x115e2cc: <player>?.stop();
        "stop_sound" => vec![format!("{}?.stop();", sound_player(c.get("name")))],
        // Custom authentication's Log In: the session kept (variable_sources::custom_auth), then the page after.
        // Without Custom authentication set up, there is no session to keep (as the other services' actions).
        "custom_auth_login" | "custom_auth_update" if !crate::editor::data::variable_sources::custom_auth(project) => vec![],
        "custom_auth_login" | "custom_auth_update" => {
            let value = |key: &str, ty: &str| crate::editor::code::custom::value_dart(c.get(key), &crate::editor::code::custom::Parameter { name: key.into(), ty: ty.into(), is_list: false, nullable: true }, project);
            let mut lines = vec![format!("{}.signIn(token: {}, refreshToken: {}, expiry: {}, userId: {}, userData: {});", g.names.variable_services,
                value("token", "String"), value("refresh_token", "String"), value("expiry", "DateTime"), value("user_id", "String"), value("user_data", "dynamic"))];
            if let Some(p) = page("then") { lines.push(format!("context.goNamed({p}.routeName);")); }
            lines
        }
        // createClearSignatureCode 0x1141cc0: safeSetState(() { <signature>Controller?.clear(); });
        "clear_signatures" => vec![format!("safeSetState(() {{ _signatures['{}']?.clear(); }});", c.get("widget"))],
        // The widget actions on their widget's controller (controller_fields).
        "timer" | "validate_form" | "swipeable_stack" | "clear_swipeable_stack" | "flippable_card" | "lottie_animation" | "rive_animation" => widget_controller_lines(c, g, &out),
        // Execute Callback: in a component with that Action parameter, `widget.<name>?.call(args)`
        // with each argument's value ("arg:<name>"); elsewhere there is no callback to call.
        "execute_callback" => {
            let name = c.get("name");
            let param = g.component.and_then(|id| project.component(id))
                .and_then(|comp| comp.root.inspector.component_parameters.iter().find(|v| v.ty == VarType::Action && v.name == name).cloned());
            match param {
                Some(param) => {
                    let args: Vec<String> = param.action_args.iter().map(|a| {
                        let v = c.params.get(&format!("arg:{}", a.name)).cloned().unwrap_or_default();
                        // A value set from a variable as its Dart, a typed one as a literal of the argument's type.
                        if v.trim().is_empty() { if a.required { crate::export::codegen::state_literal(a.ty, "") } else { "null".into() } } else { variable_value_dart(&v, a, project) }
                    }).collect();
                    vec![format!("await widget.{}?.call({});", ident(name), args.join(", "))]
                }
                None => vec![format!("// Execute Callback: {} (a component's callback parameter)", ident(name))],
            }
        }
        // Every catalogue action has its Dart above (test every_catalogue_action_exports_code).
        _ => vec![],
    }
}

/// The player of a Play Sound or Stop Sound: its own when named (`soundPlayers['intro']`), else the app's one.
fn sound_player(name: &str) -> String {
    if name.trim().is_empty() { "soundPlayer".into() } else { format!("soundPlayers[{}]", crate::export::codegen::dart_str(name.trim())) }
}

/// The widget kinds whose actions reach a controller kept in the state by widget id: (kind, its actions, the map, its
/// declaration, said with tokens: crate::export::codegen::Names::apply).
const CONTROLLED: [(Kind, &[&str], &str); 6] = [
    (Kind::Timer, &["timer"], "  final Map<String, «timer_controller»> _timerControllers = {};\n"),
    (Kind::Form, &["validate_form"], "  final Map<String, GlobalKey<FormState>> _formKeys = {};\n"),
    (Kind::SwipeableStack, &["swipeable_stack", "clear_swipeable_stack"], "  final Map<String, «swipeable_stack_controller»> _swipeableStackControllers = {};\n"),
    (Kind::FlippableCard, &["flippable_card"], "  final Map<String, FlipCardController> _flipCardControllers = {};\n"),
    (Kind::LottieAnimation, &["lottie_animation"], "  final Map<String, «lottie_controller»> _lottieControllers = {};\n"),
    (Kind::RiveAnimation, &["rive_animation"], "  final Map<String, List<RiveAnimationController>> _riveControllers = {};\n"),
];

/// The maps of the widgets' controllers that the widget actions reach (Timer, Validate Form, Swipeable Stack, Reset
/// Swipeable Stack, Flippable Card, Lottie Animation, Rive Animation), in a page's or a component's state: for each kind
/// that `root` holds (a Lottie only once an action targets one: the others always use theirs), or that an action of
/// `root` (or of its page's On Page Load) runs on a widget of that kind.
pub fn controller_fields(project: &Project, root: &Node) -> String {
    let mut kinds = std::collections::HashSet::new();
    root.walk(&mut |n| { kinds.insert(n.kind); });
    let lottie_targets = action_targets(project, "lottie_animation");
    let mut acted = std::collections::HashSet::new();
    let mut visit = |list: &[Action]| walk(list, &mut |a| {
        if let Action::Do(c) = a {
            if let Some((kind, _, _)) = CONTROLLED.iter().find(|(kind, actions, _)| actions.contains(&c.kind.as_str()) && target_of(project, c.get("widget"), *kind)) { acted.insert(*kind); }
        }
    });
    root.walk(&mut |n| n.flows.iter().for_each(|f| visit(&f.actions)));
    if let Some(page) = project.pages.iter().find(|p| p.root.id == root.id) { visit(&page.on_load); visit(&page.on_dispose); }
    let lottie_here = { let mut found = false; root.walk(&mut |n| found |= n.kind == Kind::LottieAnimation && lottie_targets.contains(&n.id.to_string())); found };
    CONTROLLED.iter()
        .filter(|(kind, _, _)| acted.contains(kind) || if *kind == Kind::LottieAnimation { lottie_here } else { kinds.contains(kind) })
        .map(|(_, _, field)| crate::export::codegen::Names::STANDARD.apply(field))
        .collect()
}

/// Whether `id` is a widget of `kind` in the project.
fn target_of(project: &Project, id: &str, kind: Kind) -> bool {
    id.parse::<u64>().ok().and_then(|id| crate::studio::find_node(project, id)).is_some_and(|n| n.kind == kind)
}

/// Whether a Lottie is the target of a Lottie Animation action (it is then written in FullLottieAnimation).
pub fn lottie_is_controlled(project: &Project, id: u64) -> bool {
    action_targets(project, "lottie_animation").contains(&id.to_string())
}

/// A widget action on its widget's controller (controller_fields): nothing without a widget of its kind (Validate Form
/// is then false).
fn widget_controller_lines(c: &ActionCall, g: &crate::export::codegen::Gen, out: &str) -> Vec<String> {
    let project = g.project;
    let id = c.get("widget");
    let kind = CONTROLLED.iter().find(|(_, actions, _)| actions.contains(&c.kind.as_str())).map_or(Kind::Timer, |(kind, _, _)| *kind);
    // An action block has no page state, so no controller to reach.
    if !target_of(project, id, kind) || g.in_action_block {
        return if c.kind == "validate_form" { vec![format!("final {out} = false;")] } else { vec![] };
    }
    match c.kind.as_str() {
        // The Timer action's types (Start, Pause, Reset, Stop), as the preview runs them.
        "timer" => {
            let method = match c.get("action") { "Pause" => "pause", "Reset" => "reset", "Stop" => "stop", _ => "start" };
            vec![format!("_timerControllers['{id}']?.{method}();")]
        }
        "validate_form" => {
            // The choices that must be made, after the fields' validators (crate::editor::property::form_validation): a DropDown's, a
            // date picked, a file uploaded. The first one missing runs its actions (On Validation Error), as
            // FlutterFlow's code does before it returns.
            let checks = id.parse::<u64>().map(|form| crate::editor::property::form_validation::choice_checks(project, form)).unwrap_or_default();
            let validate = format!("_formKeys['{id}']?.currentState?.validate() ?? false");
            let all = |list: &[crate::editor::property::form_validation::ChoiceCheck]| list.iter().map(|c| format!(" && {}", c.passes)).collect::<String>();
            if checks.is_empty() { return vec![format!("final {out} = {validate};")]; }
            if checks.iter().all(|c| c.rule.on_error.is_empty()) { return vec![format!("final {out} = ({validate}){};", all(&checks))]; }
            let mut lines = vec![format!("final {out}Fields = {validate};")];
            for (i, check) in checks.iter().enumerate().filter(|(_, c)| !c.rule.on_error.is_empty()) {
                lines.push(format!("if ({out}Fields{} && {}) {{", all(&checks[..i]), check.fails));
                let mut body = g.child();
                body.actions(1, &check.rule.on_error);
                g.imports.borrow_mut().extend(body.imports.borrow().iter().copied());
                if body.uses_state.get() { g.uses_state.set(true); }
                lines.extend(body.out.lines().map(String::from));
                lines.push("}".into());
            }
            lines.push(format!("final {out} = {out}Fields{};", all(&checks)));
            lines
        }
        "swipeable_stack" => {
            let method = match c.get("action") { "Swipe Right" => "swipeRight", "Swipe Up" => "swipeUp", "Swipe Down" => "swipeDown", "Undo" => "undo", _ => "swipeLeft" };
            vec![format!("_swipeableStackControllers['{id}']?.{method}();")]
        }
        "clear_swipeable_stack" => vec![format!("_swipeableStackControllers['{id}']?.reset();")],
        "flippable_card" => vec![format!("await _flipCardControllers['{id}']?.toggleCard();")],
        "lottie_animation" => {
            let method = match c.get("action") { "Pause" => "pause", "Stop" => "stop", _ => "play" };
            vec![format!("_lottieControllers['{id}']?.{method}();")]
        }
        // Rive Animation: its animations' controllers play or pause.
        _ => vec![format!("for (final controller in _riveControllers['{id}'] ?? <RiveAnimationController>[]) {{ controller.isActive = {}; }}", c.get("action") != "Pause")],
    }
}

// ---------------------------------------------------------------- the editor window

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FlowTarget {
    Widget(u64),
    /// A page's own triggers: On Page Load (`Trigger::OnTap`), On Dispose (`PAGE_DISPOSE`).
    PageLoad(u64),
    /// An app action block's actions.
    Block(u64),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Sel {
    pub path: Vec<(usize, usize)>,
    pub idx: usize,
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

/// The trigger standing for a page's On Dispose in `FlowTarget::PageLoad` (On Page Load is `PAGE_LOAD`).
pub const PAGE_DISPOSE: Trigger = Trigger::OnDoubleTap;
/// The trigger standing for a page's On Page Load in `FlowTarget::PageLoad`.
pub const PAGE_LOAD: Trigger = Trigger::OnTap;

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

fn list_mut<'a>(root: &'a mut Vec<Action>, path: &[(usize, usize)]) -> Option<&'a mut Vec<Action>> {
    let mut cur = root;
    for (i, b) in path {
        cur = cur.get_mut(*i)?.branch_mut(*b)?;
    }
    Some(cur)
}

#[derive(Clone)]
struct Info {
    /// The lists Scroll To Index may pick (_supportsScrollToIndex 0xbfd8e4).
    index_lists: Vec<u64>,
    /// The trigger's action inputs: group, label and Dart name.
    inputs: Vec<(String, String, String)>,
    pages: Vec<(u64, String)>,
    comps: Vec<(u64, String)>,
    app_vars: Vec<String>,
    constants: Vec<String>,
    page_vars: Vec<String>,
    widgets: Vec<(u64, Kind, String)>,
    outputs: Vec<String>,
    sources: Vec<crate::editor::data::sources::SourceFile>,
    /// The project's languages (App Settings › Languages), for Set App Language.
    languages: Vec<String>,
}

enum Op {
    Select(Sel),
    Insert(Sel),
    Delete(Sel),
    Duplicate(Sel),
    Move(Sel, i32),
    ToggleDisable(Sel),
    Deselect,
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

fn glyph(a: &Action) -> &'static str {
    match a {
        Action::Do(c) => def(&c.kind).map(|d| d.glyph).unwrap_or("⚡"),
        Action::Conditional { .. } => "⑂",
        Action::Loop { .. } => "↻",
        Action::Parallel { .. } => "⇉",
        Action::TryCatch { .. } => "⚠",
        Action::Terminate => "■",
        Action::LoopBreak => "⤓",
        _ => "⚡",
    }
}

// ---------------------------------------------------------------- flow canvas
//
// The flow is laid out by hand in "world" units and drawn with a painter, so nested branches never
// overlap and the view can be panned and zoomed freely. screen = canvas.min + pan + world * zoom,
// with the flow's top centre at world (0, 0).

// The cards of FlutterFlow 7.2.44's Action Flow Editor at 100 % (evidence/vocostar-panels-20261120/flutterflow/06b):
// 235 × 78, « Action 2 », the action's name, its target in orange.
const NODE_W: f32 = 235.0;
const NODE_H: f32 = 78.0;
const GAP: f32 = 46.0;
const BR_GAP: f32 = 44.0;
const SPLIT: f32 = 16.0;
const LABEL_H: f32 = 40.0;
const MERGE_H: f32 = 30.0;
const LOOP_SIDE: f32 = 26.0;
/// The original's flow view is an InteractiveViewer that sets `minScale` but never `maxScale`
/// (only "minScale" is among the program's named arguments), so Flutter's default maximum 2.5 applies.
pub const ZOOM_MAX: f32 = 2.5;
/// Its `minScale` value isn't readable as text: estimated.
pub const ZOOM_MIN: f32 = 0.3;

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

/// A condition as the original's cards say it: « creditcheck == true », « 2 Conditions (OR) ».
pub fn cond_short(c: &Condition) -> String {
    if !c.extra.is_empty() { return format!("{} Conditions ({})", c.extra.len() + 1, if c.any { "OR" } else { "AND" }); }
    let left = if c.left.trim().is_empty() { "(choose a value)".to_string() } else { crate::core::bindings::shown_value(&c.left) };
    let op = match c.op {
        CondOp::Equal => "==", CondOp::NotEqual => "!=", CondOp::Greater => ">", CondOp::Less => "<", CondOp::GreaterOrEqual => ">=",
        CondOp::LessOrEqual => "<=", CondOp::IsTrue => return left, CondOp::IsFalse => return format!("!{left}"),
        CondOp::IsSet => return format!("{left} is set and not empty"), CondOp::IsEmpty => return format!("{left} is empty"),
        CondOp::Contains => "contains",
    };
    format!("{left}  {op}  {}", c.right)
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

/// The type of the state field a state update sets (app state, else the page's or component's state of that name).
fn state_field_type(project: &Project, c: &ActionCall, name: &str) -> Option<VarType> {
    let field = match c.kind.as_str() {
        "update_app_state" => project.app_state.iter().find(|v| v.name == name),
        "update_page_state" => project.pages.iter().flat_map(|p| &p.state).find(|v| v.name == name),
        "update_component_state" => project.components.iter().flat_map(|x| &x.root.inspector.component_state).find(|v| v.name == name),
        _ => None,
    }?;
    (!field.is_list).then_some(field.ty)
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

/// One item of the original's action picker: a catalog action, or a group of them (›).
enum PickItem { Do(&'static str, &'static str), Group(&'static str, &'static [(&'static str, &'static str)]) }

/// The original's 13 action categories and their items, in its order (rubriques20261114/orig/
/// 04-actions/18..80), each mapped to this app's catalog.
fn pick_categories() -> Vec<(&'static str, char, Vec<PickItem>)> {
    use PickItem::*;
    vec![
        ("Navigation", '\u{e09b}', vec![Do("Navigate To", "navigate_to"), Do("Navigate Back", "navigate_back"), Do("Close Dialog, Drawer, etc. (pop)", "dismiss_dialog")]),
        ("Backend/Database", '\u{e0ad}', vec![
            Group("Firestore", &[("Create Document", "create_document"), ("Update Document", "update_document"), ("Delete Document", "delete_document")]),
            Do("API Call", "api_call"), Do("Cancel Streaming Response Subscription", "cancel_streaming_response"), Do("SQLite Query", "sqlite_query"), Do("Refresh Database Request", "refresh_database_request"),
            Do("Simple Search (On Device)", "simple_search"), Do("Google Analytics Event", "firebase_analytics"),
            Group("Supabase", &[("Insert Row", "insert_row"), ("Update Row", "update_row"), ("Delete Row", "delete_row"), ("Query Rows", "query_rows"), ("Supabase RPC", "supabase_rpc_call")]),
            Group("Authentication", &[("Login", "login"), ("Create Account", "create_account"), ("Log Out", "logout"), ("Reset Password", "reset_password"),
                ("Update Email", "update_email"), ("Update Password", "update_password"), ("Delete User", "delete_user"), ("Phone Sign In", "phone_sign_in"), ("Verify SMS Code", "verify_sms_code"),
                ("Log In (Custom Authentication)", "custom_auth_login"), ("Update Authenticated User", "custom_auth_update")]),
            Do("Algolia Search", "algolia_search"), Do("Generate Current Page Link", "generate_current_page_link")]),
        ("State Management", '\u{e473}', vec![Do("Update App State", "update_app_state"), Do("Rebuild Page", "rebuild"), Do("Update Page State", "update_page_state"),
            Do("Clear Query Cache", "clear_query_cache"), Do("Set Form Field", "set_form_field"), Do("Reset Form Fields", "reset_form_fields"), Do("Toggle Expandable Widget", "toggle_expandable")]),
        ("Widget/UI Interactions", '\u{e412}', vec![Do("Bottom Sheet", "bottom_sheet"), Do("Date/Time Picker", "date_time_picker"), Do("Color Picker", "color_picker"),
            Do("Scroll To", "scroll_to"), Do("Scroll To Index", "scroll_to_index"), Do("Scan Barcode/QR Code", "scan_barcode"), Do("Launch Map", "map_launcher"),
            Do("Control Data Table", "data_table"), Do("Validate Form", "validate_form"), Do("Clear Text Fields/Pin Codes", "clear_text_fields"), Do("Clear All/Select All", "multiselect"),
            Group("Drawer", &[("Open Drawer", "open_drawer"), ("Close Drawer", "close_drawer")]), Do("Control Page View", "page_view"), Do("Control Tab Bar", "tab_bar"),
            Do("Timer", "timer"), Do("Expand Image", "expand_image"), Group("Google Map", &[("Google Map", "google_map")]), Do("Control Flippable Card", "flippable_card"), Do("Group Chat Action", "group_chat")]),
        ("Alerts/Notifications", '\u{e059}', vec![Group("Alert Dialog", &[("Informational Dialog", "informational_dialog"), ("Confirm Dialog", "confirm_dialog"), ("Custom Dialog", "custom_dialog")]),
            Do("Dismiss Custom Dialog", "dismiss_dialog"), Do("Show Snack Bar", "show_snack_bar"), Do("Hide Snack Bar", "hide_snack_bar"), Do("Haptic Feedback", "haptic_feedback"),
            Do("Request Permissions", "request_permissions"), Do("Play Sound", "play_sound"), Do("Stop Sound", "stop_sound"), Do("Trigger Push Notification", "trigger_push_notification"),
            Do("Update App Badge Count", "update_app_badge_count")]),
        ("Utilities", '\u{e1b1}', vec![Group("Upload Data", &[("Upload/Save Media", "upload_save_media"), ("Upload Signature", "upload_signature")]), Do("Delete Data", "delete_data"),
            Do("Wait (Delay)", "wait"), Do("Start Periodic Action", "start_periodic_action"), Do("Stop Periodic Action", "stop_periodic_action"), Do("Set Dark Mode Settings", "set_dark_mode"),
            Do("Set App Language", "set_app_language"), Do("Copy to Clipboard", "copy_to_clipboard"), Do("Biometric Verification", "biometric_verification"),
            Do("Start Audio Recording", "start_audio_recording"), Do("Stop Audio Recording", "stop_audio_recording"), Do("Download File", "download_file"),
            Do("Execute Custom Code", "custom_function"), Do("Debug Log", "debug_log"), Do("Clear Uploaded Data", "clear_uploaded_data"), Do("Execute Callback", "execute_callback")]),
        ("Share", '\u{e156}', vec![Do("Share", "share"), Do("Launch URL", "launch_url"), Do("Send Email", "send_email"), Do("Call Number", "call_number"), Do("Send SMS", "send_sms")]),
        ("Animation", '\u{e13c}', vec![Do("Widget Animation", "widget_animation"), Do("Lottie Animation", "lottie_animation"), Do("Rive Animation", "rive_animation"), Do("Shader Animation", "shader_animation")]),
        ("Integrations", '\u{e37f}', vec![Group("RevenueCat", &[("RevenueCat", "revenuecat")]), Do("Stripe Payment", "stripe_payment"), Do("Braintree Payment", "braintree"),
            Do("Razorpay Payment", "razorpay"), Group("OneSignal", &[("OneSignal Notification", "onesignal")]), Group("AdMob", &[("AdMob Interstitial", "admob")]),
            Group("AI Agent", &[("AI Agent", "ai_agent"), ("Gemini", "gemini")]), Group("TTS Agent", &[("Text to Speech", "text_to_speech")]),
            Group("STT Agent", &[("Speech to Text", "speech_to_text")]), Group("Image Generation Agent", &[("Generate Image", "image_gen")]), Group("Video Generation Agent", &[("Generate Video", "video_gen")])]),
        ("Custom Actions", '\u{e093}', vec![]),
        ("Firebase Cloud Function", '\u{e0d2}', vec![]),
        ("Supabase Edge Function", '\u{e1b4}', vec![]),
        ("Accessibility", '\u{e297}', vec![Do("Semantics Announce", "semantics_announce"), Do("Update Text Scaling Factor", "update_text_scaling")]),
    ]
}

/// The inline panel's own state, per target: trigger, picker, a not-yet-defined action...
#[derive(Clone, Default)]
struct InlineState { trigger: Option<usize>, picker: bool, pending: bool, query: String, open: Option<String>, group: Option<String>, trigger_menu: bool, kebab: bool }

fn lucide_rich(glyph: char, size: f32, color: Color32) -> RichText { RichText::new(glyph.to_string()).family(egui::FontFamily::Name("lucide-light".into())).size(size).color(color) }

/// Audit states: the inline panel as the original showed it after each click.
pub fn inline_audit(ctx: &egui::Context, target: FlowTarget, picker: bool, pending: bool, open: Option<&str>, trigger_menu: bool, kebab: bool) {
    let id = egui::Id::new(("inline_action", format!("{target:?}")));
    ctx.data_mut(|d| d.insert_temp(id, InlineState { trigger: None, picker, pending, query: String::new(), open: open.map(str::to_string), group: None, trigger_menu, kebab }));
}

/// The original's inline "Define Action" panel (rubriques20261114/orig/04-actions): the
/// "Open Action Flow Editor" card, "+ Add Action", then the trigger, "Action 1" (✎, ⋮ Copy / Copy
/// AI Selector / Cut / Disable / Delete), the action dropdown with its categorized picker, and the
/// chosen action's settings. `triggers`: (trigger, label, available here). Returns the trigger to
/// open in the full Action Flow Editor.
/// The actions of a flow as the original counts them (« 5 actions »): every action, those inside conditions, loops and
/// branches too, not the conditions themselves.
pub fn action_count(list: &[Action]) -> usize {
    let mut n = 0;
    walk(list, &mut |a| if !matches!(a, Action::Conditional { .. } | Action::Loop { .. } | Action::Parallel { .. } | Action::TryCatch { .. }) { n += 1 });
    n
}

/// « 1 action », « 5 actions ».
fn actions_label(n: usize) -> String { if n == 1 { "1 action".into() } else { format!("{n} actions") } }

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

pub fn _unused(_: Color32) {}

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
pub mod export;
pub mod online;
pub mod shortcuts;
