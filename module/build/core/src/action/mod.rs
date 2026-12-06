use crate::core::model::*;
use crate::render::Runtime;
use ecolor::Color32;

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
    AppEvent,
    LocalAppEvent,
    ActionBlock,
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

pub const fn p(key: &'static str, label: &'static str, kind: P, default: &'static str) -> ParamDef {
    ParamDef { key, label, kind, default }
}

pub const fn a(id: &'static str, label: &'static str, category: &'static str, glyph: &'static str, params: &'static [ParamDef], output: Option<&'static str>) -> ActionDef {
    ActionDef { id, label, category, glyph, params, output }
}

pub const APP_OPS: &[&str] = &["Set Value", "Toggle Value", "Increment Value", "Decrement Value", "Reset Value",
    "Add to List", "Remove from List", "Remove from Index", "Insert at Index", "Update Item at Index", "Clear List"];
pub const INDEX_PARAM: ParamDef = ParamDef { key: "index", label: "Index", kind: P::Text, default: "" };

pub fn wants_index(c: &ActionCall) -> bool {
    matches!(c.kind.as_str(), "update_app_state" | "update_page_state" | "update_component_state") && op_of(c.get("op")).needs_index()
}

/// Fields of the App Events actions that the original only shows once they
/// apply: event data when the event carries a payload, and Wait for Completion
/// for global events only.
pub fn event_param_shown(project: &Project, c: &ActionCall, key: &str) -> bool {
    if c.kind != "trigger_app_event" {
        return true;
    }
    let event = project.app_events.iter().find(|e| e.name == c.get("event"));
    match key {
        "data" => event.is_some_and(|e| !e.data_type.is_empty()),
        "wait" => event.map_or(true, |e| e.scope == "GLOBAL"),
        _ => true,
    }
}
pub const SCROLL_CURVES: &[&str] = &["Unset", "Ease In", "Ease Out", "Ease In Out", "Ease In Out Quint", "Linear", "Bounce Out", "Elastic Out"];

pub fn scroll_fraction(c: &ActionCall) -> f64 {
    match c.params.get("value") {
        Some(v) => v.trim().parse().unwrap_or(0.0),
        None => if c.get("position") == "Bottom" { 1.0 } else { 0.0 },
    }
}

pub fn scroll_targets(project: &Project) -> std::collections::HashSet<String> {
    action_targets(project, "scroll_to")
}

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

pub fn index_scroll_targets(project: &Project) -> std::collections::HashSet<String> {
    action_targets(project, "scroll_to_index")
}

pub fn supports_item_branch(n: &Node) -> bool {
    n.kind == Kind::ListView
        && n.inspector.dynamic.as_ref().is_some_and(|d| d.value.is_some())
        && !n.inspector.backend.as_ref().is_some_and(|q| q.infinite_scroll)
        && !n.props.list_view().reorderable
}

pub fn uses_positioned_list(project: &Project, n: &Node) -> bool {
    if !supports_item_branch(n) {
        return false;
    }
    let id = n.id.to_string();
    index_scroll_targets(project).contains(&id)
        || (!needs_pixel_scrolling(project, n) && crate::editor::data::variable_sources::list_reads(project, n.id, &crate::editor::data::variable_sources::ITEM_STATES))
}

pub fn needs_pixel_scrolling(project: &Project, n: &Node) -> bool {
    scroll_targets(project).contains(&n.id.to_string())
        || n.props.list_view().start_at_end
        || crate::editor::data::variable_sources::list_reads(project, n.id, &crate::editor::data::variable_sources::PIXEL_STATES)
}

pub fn can_scroll_to_index(project: &Project, n: &Node) -> bool {
    let id = n.id.to_string();
    supports_item_branch(n) && (index_scroll_targets(project).contains(&id) || !needs_pixel_scrolling(project, n))
}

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

pub const SHADER_ANIMATION_TYPES: &[&str] = &["Start Shader Animation", "Stop Shader Animation", "Reset Shader Animation"];

pub fn shader_animation_targets(project: &Project) -> std::collections::HashSet<String> {
    action_targets(project, "shader_animation")
}

pub const CURVE_CHOICES: &[&str] = SCROLL_CURVES;

pub fn curve_name(curve: &str) -> &'static str {
    curve_dart(curve)
}

pub fn curve_dart(curve: &str) -> &'static str {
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

pub fn action_targets(project: &Project, kind: &str) -> std::collections::HashSet<String> {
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

pub fn dart_number(v: f64) -> String {
    if v.fract() == 0.0 { format!("{v:.1}") } else { v.to_string() }
}
pub const METHODS: &[&str] = &["GET", "POST", "PUT", "PATCH", "DELETE"];
pub const PROVIDERS: &[&str] = &["Email", "Google", "Apple", "Anonymous", "GitHub", "JWT Token"];
pub const TRANSITIONS: &[&str] = &["Fade", "Right to Left", "Left to Right", "Top to Bottom", "Bottom to Top", "Scale", "None"];
pub const TRANSITION_DEFAULT: &str = "Fade";
pub const TRANSITION_DEFAULT_MS: f32 = 300.0;

pub fn api_succeeded(status: i32) -> bool {
    (200..300).contains(&status)
}
pub const NEXT_PREV_JUMP: &[&str] = &["Next", "Previous", "Jump To"];
pub const INPUTS: &[Kind] = &[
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
pub const FORM_FIELDS: &[Kind] = INPUTS;

pub fn form_field_kind(kind: Kind) -> bool {
    INPUTS.contains(&kind)
}
pub const LISTS: &[Kind] = &[Kind::ListView, Kind::GridView, Kind::DataTable, Kind::PaginatedDataTable, Kind::StaggeredView, Kind::Column];

pub const CATEGORIES: &[&str] = &[
    "Backend/Database",
    "Authentication",
    "Navigation",
    "Dialogs & Alerts",
    "Widgets",
    "State Management",
    "App Events",
    "Utilities",
    "Media",
    "Notifications",
    "Share",
    "Integrations",
    "AI",
    "Custom Code",
    "Custom Class Actions",
];

pub const ACTION_COUNT: usize = 154;

pub const CATALOG: &[ActionDef] = &[
    a("api_call", "API Call", "Backend/Database", "⇄", &[p("method", "Method", P::Choice(METHODS), "GET"), p("url", "URL", P::Text, "https://"), p("headers", "Headers (one per line)", P::Multiline, ""), p("body", "Body", P::Multiline, "")], Some("apiResult")),
    a("create_document", "Create Document", "Backend/Database", "🗋", &[p("collection", "Collection", P::Text, "items"), p("document_id", "Document ID (blank = auto)", P::Text, ""), p("fields", "Fields (name: value)", P::Multiline, "name: ")], Some("createdDocument")),
    a("update_document", "Update Document", "Backend/Database", "🗋", &[p("document", "Document reference", P::Text, ""), p("fields", "Fields (name: value)", P::Multiline, ""), p("collection", "Collection (typed fields)", P::Text, "")], None),
    a("delete_document", "Delete Document", "Backend/Database", "🗑", &[p("document", "Document reference", P::Text, "")], None),
    a("read_document", "Read Document", "Backend/Database", "🗋", &[p("document", "Document reference", P::Text, ""), p("collection", "Collection", P::Text, "")], Some("readDocument")),
    a("query_collection", "Query Collection", "Backend/Database", "🔍", &[p("collection", "Collection", P::Text, "items"), p("filter", "Filters (field operator value, one per line)", P::Multiline, ""), p("order", "Order by (field asc|desc)", P::Text, ""), p("limit", "Limit (0 = all)", P::Number, "0"), p("single", "Single document", P::Bool, "false")], Some("queryResult")),
    a("insert_row", "Insert Row", "Backend/Database", "▤", &[p("table", "Table", P::Text, "items"), p("fields", "Fields (name: value)", P::Multiline, "")], Some("insertedRow")),
    a("update_row", "Update Row", "Backend/Database", "▤", &[p("table", "Table", P::Text, "items"), p("filter", "Matching rows (filter)", P::Multiline, "id = 1"), p("fields", "Fields (name: value)", P::Multiline, "")], None),
    a("delete_row", "Delete Row", "Backend/Database", "▤", &[p("table", "Table", P::Text, "items"), p("filter", "Matching rows (filter)", P::Multiline, "id = 1")], None),
    a("query_rows", "Query Rows", "Backend/Database", "▤", &[p("table", "Table", P::Text, "items"), p("filter", "Filters (column operator value, one per line)", P::Multiline, ""), p("order", "Order by (field asc|desc)", P::Text, ""), p("limit", "Limit", P::Number, "10"), p("single", "Single row", P::Bool, "false")], Some("rows")),
    a("sqlite_query", "SQLite Query", "Backend/Database", "▤", &[p("query", "Query", P::Multiline, "SELECT * FROM items")], Some("sqliteResult")),
    a("sqlite_run_query", "SQLite Run Query", "Backend/Database", "▤", &[p("query", "Query (Settings › Backend › SQLite)", P::Text, "")], Some("sqliteRows")),
    a("clear_query_cache", "Clear Query Cache", "Backend/Database", "⟲", &[p("query", "Query Name", P::Text, ""), p("key", "Unique Key", P::Text, "")], None),
    a("refresh_database_request", "Refresh Database Request", "Backend/Database", "⟳", &[p("widget", "Widget with the request", P::Widget(LISTS), "")], None),
    a("cloud_function_call", "Cloud Function", "Backend/Database", "☁", &[p("name", "Cloud Function Name", P::Text, "")], Some("cloudFunction")),
    a("firebase_remote_config_fetch", "Fetch Remote Config", "Backend/Database", "⟳", &[], Some("remoteConfigUpdated")),
    a("supabase_edge_function_call", "Edge Function", "Backend/Database", "ϟ", &[p("name", "Edge Function", P::Text, "")], Some("edgeFunction")),
    a("supabase_rpc_call", "Supabase RPC", "Backend/Database", "▤", &[p("function", "Postgres Function", P::Text, "")], Some("rpcResult")),
    a("supabase_signed_url", "Supabase Signed URL", "Backend/Database", "🔗", &[p("bucket", "Bucket (blank = default)", P::Text, ""), p("path", "File path", P::Text, ""), p("expires_in", "Expires in (seconds)", P::Number, "3600")], Some("signedUrl")),
    a("appwrite_create_document", "Appwrite Create Document", "Backend/Database", "🗋", &[p("collection", "Collection", P::Text, "todos"), p("document_id", "Document ID (blank for a new one)", P::Text, ""), p("fields", "Fields (name: value)", P::Multiline, "title: ") ], Some("createdDocument")),
    a("appwrite_read_document", "Appwrite Read Document", "Backend/Database", "🗋", &[p("collection", "Collection", P::Text, "todos"), p("document", "Document ID", P::Text, "")], Some("readDocument")),
    a("appwrite_update_document", "Appwrite Update Document", "Backend/Database", "🗋", &[p("collection", "Collection", P::Text, "todos"), p("document", "Document ID", P::Text, ""), p("fields", "Fields (name: value)", P::Multiline, "")], None),
    a("appwrite_delete_document", "Appwrite Delete Document", "Backend/Database", "🗑", &[p("collection", "Collection", P::Text, "todos"), p("document", "Document ID", P::Text, "")], None),
    a("appwrite_query_collection", "Appwrite Query Collection", "Backend/Database", "🔍", &[p("collection", "Collection", P::Text, "todos"), p("filter", "Filters (field operator value, one per line)", P::Multiline, ""), p("order", "Order by (field asc|desc)", P::Text, ""), p("limit", "Limit (0 = all)", P::Number, "0"), p("single", "Single document", P::Bool, "false")], Some("queryResult")),
    a("appwrite_upload_file", "Appwrite Upload File", "Backend/Database", "⤒", &[p("bucket", "Bucket (blank = the default one)", P::Text, ""), p("path", "File path", P::Text, "")], Some("uploadedFileUrl")),
    a("appwrite_delete_file", "Appwrite Delete File", "Backend/Database", "🗑", &[p("bucket", "Bucket (blank = the default one)", P::Text, ""), p("file_id", "File ID or URL", P::Text, "")], None),
    a("appwrite_function_call", "Appwrite Function", "Backend/Database", "ϟ", &[p("function_id", "Function ID", P::Text, ""), p("body", "JSON Body", P::Multiline, ""), p("async", "Run asynchronously", P::Bool, "false")], Some("appwriteFunctionResult")),
    a("cancel_streaming_response", "Cancel Streaming Response Subscription", "Backend/Database", "⨯", &[p("key", "Stream Subscription Key", P::Text, "")], None),
    a("algolia_search", "Algolia Search", "Backend/Database", "🔍", &[p("index", "Index", P::Text, "items"), p("term", "Search term", P::Text, ""), p("max", "Max results", P::Number, "20")], Some("algoliaResults")),
    a("simple_search", "Simple Search", "Backend/Database", "🔍", &[p("list", "List to search (App State)", P::AppVar, ""), p("term", "Search term", P::Text, "")], Some("searchResults")),
    a("login", "Login", "Authentication", "🔑", &[p("provider", "Provider", P::Choice(PROVIDERS), "Email"), p("email", "Email", P::Text, ""), p("password", "Password", P::Text, ""), p("then", "Navigate to after", P::Page, "")], None),
    a("logout", "Log Out", "Authentication", "⎋", &[p("then", "Navigate to after", P::Page, "")], None),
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
    a("navigate_to", "Navigate To", "Navigation", "➡", &[p("page", "Page", P::Page, ""), p("allow_back", "Allow navigation back", P::Bool, "true"), p("transition", "Transition", P::Choice(TRANSITIONS), "Fade"), p("duration", "Duration (ms)", P::Number, "300"), p("replace", "Replace route", P::Bool, "false")], None),
    a("navigate_back", "Navigate Back", "Navigation", "⬅", &[], None),
    a("launch_url", "Launch URL", "Navigation", "🔗", &[p("url", "URL", P::Text, "https://")], None),
    a("open_drawer", "Open Drawer", "Navigation", "☰", &[p("drawer", "Which drawer", P::Choice(&["Drawer", "End Drawer"]), "Drawer")], None),
    a("close_drawer", "Close Drawer", "Navigation", "☰", &[], None),
    a("bottom_sheet", "Bottom Sheet", "Navigation", "▁", &[p("component", "Component", P::Component, ""), p("height", "Height (0 = fit)", P::Number, "0"), p("dismissible", "Close by tapping outside", P::Bool, "true"), p("background", "Background color", P::Text, ""), p("barrier", "Barrier color", P::Text, "")], None),
    a("expand_image", "Expand Image", "Navigation", "⤢", &[p("image", "Image URL", P::Text, "")], None),
    a("map_launcher", "Launch Map", "Navigation", "🗺", &[p("latitude", "Latitude", P::Number, "48.8566"), p("longitude", "Longitude", P::Number, "2.3522"), p("title", "Title", P::Text, "")], None),
    a("show_snack_bar", "Show Snack Bar", "Dialogs & Alerts", "▭", &[p("message", "Message", P::Text, "Saved!"), p("duration", "Duration (ms)", P::Number, "4000")], None),
    a("hide_snack_bar", "Hide Snack Bar", "Dialogs & Alerts", "▭", &[], None),
    a("alert_dialog", "Alert Dialog", "Dialogs & Alerts", "⚠", &[p("title", "Title", P::Text, "Heads up"), p("message", "Message", P::Multiline, ""), p("button", "Button text", P::Text, "Ok")], None),
    a("confirm_dialog", "Confirm Dialog", "Dialogs & Alerts", "❔", &[p("title", "Title", P::Text, "Are you sure?"), p("message", "Message", P::Multiline, ""), p("cancel", "Cancel text", P::Text, "Cancel"), p("confirm", "Confirm text", P::Text, "Confirm")], Some("confirmDialogResponse")),
    a("informational_dialog", "Informational Dialog", "Dialogs & Alerts", "ℹ", &[p("title", "Title", P::Text, "Info"), p("message", "Message", P::Multiline, ""), p("button", "Button text", P::Text, "Ok"), p("non_blocking", "Non-Blocking", P::Bool, "false")], None),
    a("custom_dialog", "Custom Dialog", "Dialogs & Alerts", "▣", &[p("component", "Component", P::Component, ""), p("dismissible", "Close by tapping outside", P::Bool, "true")], None),
    a("dismiss_dialog", "Dismiss Dialog", "Dialogs & Alerts", "✕", &[], None),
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
    a("scroll_to", "Scroll To", "Widgets", "↕", &[
        p("widget", "Scrollable", P::Widget(&[Kind::ListView, Kind::GridView, Kind::Column, Kind::Row, Kind::Flex]), ""),
        p("mode", "Offset Type", P::Choice(&["Percentage", "Pixels"]), "Percentage"),
        p("value", "Scroll To", P::Number, "0"),
        p("offset", "Pixel offset", P::Number, "0"),
        p("duration", "Duration (ms)", P::Number, "100"),
        p("curve", "Curve", P::Choice(SCROLL_CURVES), "Unset"),
    ], None),
    a("scroll_to_index", "Scroll To Index", "Widgets", "↧", &[
        p("widget", "ListView", P::Widget(&[Kind::ListView]), ""),
        p("index", "Index", P::Number, "0"),
        p("alignment", "Alignment", P::Choice(&["Unset", "Start", "Center"]), "Start"),
        p("animate", "Animate", P::Bool, "true"),
        p("duration", "Duration (ms)", P::Number, "250"),
        p("curve", "Curve", P::Choice(SCROLL_CURVES), "Unset"),
    ], None),
    a("unfocus", "Unfocus", "Widgets", "⌖", &[], None),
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
    a("shader_animation", "Shader Animation", "Widgets", "✦", &[p("widget", "Choose Shader Widget", P::Widget(&[Kind::ShaderWrapper, Kind::ShaderFill]), ""), p("action", "Shader Animation Action Type", P::Choice(SHADER_ANIMATION_TYPES), "Start Shader Animation")], None),
    a("walkthrough", "Walkthrough", "Widgets", "☞", &[p("action", "Action", P::Choice(&["Start", "Next", "Skip"]), "Start"), p("tour", "Walkthrough (empty: the first)", P::Text, "")], None),
    a("google_map", "Google Map", "Widgets", "🗺", &[p("widget", "Map", P::Widget(&[Kind::GoogleMap]), ""), p("latitude", "Latitude", P::Number, "48.8566"), p("longitude", "Longitude", P::Number, "2.3522"), p("zoom", "Zoom", P::Number, "12")], None),
    a("update_app_state", "Update App State", "State Management", "⧉", &[p("variable", "Field", P::AppVar, ""), p("op", "Update type", P::Choice(APP_OPS), "Set Value"), p("value", "Value", P::Text, "")], None),
    a("update_page_state", "Update Page State", "State Management", "⧉", &[p("variable", "Field", P::PageVar, ""), p("op", "Update type", P::Choice(APP_OPS), "Set Value"), p("value", "Value", P::Text, "")], None),
    a("update_component_state", "Update Component State", "State Management", "⧉", &[p("variable", "Field", P::PageVar, ""), p("op", "Update type", P::Choice(APP_OPS), "Set Value"), p("value", "Value", P::Text, "")], None),
    a("rebuild", "Rebuild", "State Management", "⟳", &[p("scope", "Rebuild", P::Choice(&["Current Page", "All Pages", "Containing Component"]), "Current Page")], None),
    a("set_dark_mode", "Set Dark Mode", "State Management", "☾", &[p("mode", "Mode", P::Choice(&["Light", "Dark", "System"]), "Dark")], None),
    a("set_app_language", "Set App Language", "State Management", "🌐", &[p("language", "Language", P::Choice(&["en", "fr", "es", "de", "it", "pt", "ja", "zh", "ar"]), "en")], None),
    a("update_text_scaling", "Update Text Scaling", "State Management", "A", &[p("factor", "Scale factor", P::Number, "1.0")], None),
    a("update_app_badge_count", "Update App Badge Count", "State Management", "●", &[p("count", "Badge count", P::Number, "0")], None),
    a("wait", "Wait (Delay)", "Utilities", "⏳", &[p("millis", "Duration (ms)", P::Number, "1000")], None),
    a("copy_to_clipboard", "Copy to Clipboard", "Utilities", "⎘", &[p("text", "Text", P::Text, "")], None),
    a("haptic_feedback", "Haptic Feedback", "Utilities", "≋", &[p("type", "Type", P::Choice(&["Light", "Medium", "Heavy", "Selection Click", "Vibrate"]), "Light")], None),
    a("request_permissions", "Request Permissions", "Utilities", "🔒", &[p("permission", "Permission", P::Choice(crate::setting::project_setup::permission::model::PERMISSION_NAMES), "Camera")], None),
    a("debug_log", "Debug Log", "Utilities", "🐞", &[p("message", "Message", P::Text, "")], None),
    a("semantics_announce", "Semantics Announce", "Utilities", "🔊", &[p("message", "Message", P::Text, "")], None),
    a("trigger_app_event", "Trigger App Event", "App Events", "⚡", &[
        p("event", "Event to Trigger", P::AppEvent, ""),
        p("data", "App Event Data", P::Text, ""),
        p("wait", "Wait for Completion", P::Bool, "true"),
        p("debug", "Debug ID (optional)", P::Text, ""),
    ], None),
    a("add_local_app_event_handler", "Add Local App Event Handler", "App Events", "⚡", &[
        p("event", "Local App Event to Handle", P::LocalAppEvent, ""),
        p("block", "Handler Action Block", P::ActionBlock, ""),
    ], None),
    a("cancel_local_app_event_handler", "Cancel Local App Event Handler", "App Events", "⚡", &[
        p("event", "Local App Event Handler to Cancel", P::LocalAppEvent, ""),
    ], None),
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
    a("upload_save_media", "Upload/Save Media", "Media", "⬆", &[p("source", "Source", P::Choice(&["Camera", "Gallery", "Camera or Gallery"]), "Camera or Gallery"), p("media", "Media type", P::Choice(&["Image", "Video", "Image or Video"]), "Image"), p("max_width", "Max width (0 = original)", P::Number, "0")], Some("uploadedFileUrl")),
    a("clear_uploaded_data", "Clear Uploaded Data", "Media", "✕", &[], None),
    a("play_sound", "Play Sound", "Media", "🔊", &[p("audio", "Audio URL or asset path", P::Text, ""), p("volume", "Volume", P::Number, ""), p("name", "Player name", P::Text, ""), p("await", "Wait until it ends", P::Bool, "false")], None),
    a("stop_sound", "Stop Sound", "Media", "🔇", &[p("name", "Player name (empty: the last one)", P::Text, "")], None),
    a("clear_signatures", "Clear Signatures", "Widgets", "✍", &[p("widget", "Signature", P::Widget(&[Kind::Signature]), "")], None),
    a("upload_signature", "Upload Signature", "Media", "✍", &[p("widget", "Signature to Upload", P::Widget(&[Kind::Signature]), ""), p("crop", "Crop Exported Image", P::Bool, "false")], Some("uploadedSignatureUrl")),
    a("delete_data", "Delete Data", "Media", "🗑", &[p("destination", "Destination", P::Choice(crate::action::online::DESTINATIONS), "Firebase Storage"), p("url", "File URL", P::Text, "")], None),
    a("start_audio_recording", "Start Audio Recording", "Media", "🎙", &[], None),
    a("stop_audio_recording", "Stop Audio Recording", "Media", "⏹", &[], Some("recordedAudio")),
    a("trigger_push_notification", "Trigger Push Notification", "Notifications", "🔔", &[p("title", "Title", P::Text, ""), p("message", "Message", P::Text, ""), p("page", "Page to open", P::Page, ""), p("users", "Recipient user reference(s) (blank = all)", P::Text, ""), p("image_url", "Image URL", P::Text, ""), p("scheduled_time", "Scheduled Time", P::Text, "")], None),
    a("register_push_token", "Register Push Token", "Notifications", "🔔", &[p("topic", "Topic (optional)", P::Text, ""), p("ask_permission", "Ask Permission", P::Bool, "true")], Some("pushToken")),
    a("unregister_push_token", "Unregister Push Token", "Notifications", "🔕", &[], None),
    a("subscribe_push_topic", "Subscribe to Push Topic", "Notifications", "🔔", &[p("topic", "Topic", P::Text, "")], None),
    a("unsubscribe_push_topic", "Unsubscribe from Push Topic", "Notifications", "🔕", &[p("topic", "Topic", P::Text, "")], None),
    a("cancel_scheduled_push", "Cancel Scheduled Push", "Notifications", "🔕", &[p("notification_id", "Notification ID", P::Text, "")], None),
    a("onesignal", "OneSignal", "Notifications", "🔔", &[p("action", "Action", P::Choice(&["Add User", "Delete User"]), "Add User"), p("email", "Email Address", P::Text, ""), p("phone", "Phone Number", P::Text, "")], None),
    a("share", "Share", "Share", "⇪", &[p("text", "Text or link", P::Text, ""), p("subject", "Subject", P::Text, "")], None),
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
    a("group_chat", "Group Chat Action", "Widgets", "💬", &[
        p("type", "Chat Action Type", P::Choice(crate::action::online::CHAT_TYPES), "Create Group Chat"),
        p("users_mode", "Single or Multiple Users", P::Choice(&["Multiple Users", "Single User"]), "Multiple Users"),
        p("users", "Select User", P::Text, ""),
        p("chat", "Chat Document Variable", P::Text, ""),
        p("navigate", "Navigate to Chat Page", P::Bool, "false"),
    ], Some("groupChat")),
    a("stripe_payment", "Stripe Payment", "Integrations", "💳", &[p("amount", "Amount (cents)", P::Number, "1000"), p("currency", "Currency", P::Text, "usd"), p("description", "Description", P::Text, ""), p("email", "Customer Email (Required)", P::Text, "")], Some("paymentId")),
    a("braintree", "Braintree Payment", "Integrations", "💳", &[p("amount", "Amount", P::Number, "10"), p("currency", "Currency", P::Text, "USD")], Some("transactionId")),
    a("razorpay", "Razorpay Payment", "Integrations", "💳", &[p("amount", "Amount (paise)", P::Number, "1000"), p("currency", "Currency", P::Text, "INR")], Some("razorpayPaymentId")),
    a("revenuecat", "RevenueCat", "Integrations", "💰", &[p("action", "Action", P::Choice(&["Purchase", "Restore Purchases", "Get Offerings"]), "Purchase"), p("package", "Package id", P::Text, "")], Some("didPurchase")),
    a("fullrevenue_present_paywall", "Present Paywall", "Integrations", "💎", &[
        p("offering", "Offering ID (blank = current)", P::Text, ""),
        p("custom_variables", "Custom Variables (key=value per line)", P::Multiline, ""),
    ], Some("paywallResult")),
    a("fullrevenue_present_paywall_if_needed", "Present Paywall If Needed", "Integrations", "💎", &[
        p("entitlement", "Entitlement ID", P::Text, "pro"),
        p("offering", "Offering ID (blank = current)", P::Text, ""),
        p("custom_variables", "Custom Variables (key=value per line)", P::Multiline, ""),
    ], Some("paywallResult")),
    a("fullrevenue_present_onboarding", "Present Onboarding", "Integrations", "🧭", &[
        p("placement", "Placement / Onboarding ID", P::Text, "onboarding"),
        p("app_user_id", "App User ID (optional)", P::Text, ""),
        p("locale", "Locale (optional)", P::Text, ""),
        p("auto_present_paywall", "Auto-present Paywall", P::Bool, "true"),
    ], None),
    a("fullrevenue_resolve_deep_link", "Resolve Deep Link", "Integrations", "🔗", &[
        p("url", "Deep Link URL (optional)", P::Text, ""),
        p("play_install_referrer", "Play Install Referrer (optional)", P::Text, ""),
        p("app_user_id", "App User ID (optional)", P::Text, ""),
        p("is_first_launch", "Is First Launch", P::Bool, "false"),
    ], Some("deepLinkResult")),
    a("fullrevenue_create_deep_link", "Create Deep Link", "Integrations", "🔗", &[
        p("route_path", "Route Path", P::Text, "/home"),
        p("slug", "Slug (optional)", P::Text, ""),
        p("payload", "Payload (JSON or key=value)", P::Multiline, ""),
        p("utm_source", "UTM Source (optional)", P::Text, ""),
        p("utm_campaign", "UTM Campaign (optional)", P::Text, ""),
    ], Some("createdDeepLink")),
    a("admob", "AdMob Interstitial", "Integrations", "Ad", &[p("ad_unit", "Ad unit id", P::Text, "")], None),
    a("gemini", "Gemini", "AI", "✦", &[p("prompt", "Prompt", P::Multiline, "")], Some("geminiResponse")),
    a("ai_agent", "AI Agent", "AI", "✦", &[p("agent", "Agent", P::Text, "assistant"), p("message", "Message", P::Text, "")], Some("agentResponse")),
    a("image_gen", "Generate Image", "AI", "🖼", &[p("prompt", "Prompt", P::Text, "")], Some("generatedImage")),
    a("video_gen", "Generate Video", "AI", "▶", &[p("prompt", "Prompt", P::Text, "")], Some("generatedVideo")),
    a("text_to_speech", "Text to Speech", "AI", "🔊", &[p("text", "Text", P::Text, "")], None),
    a("speech_to_text", "Speech to Text", "AI", "🎙", &[p("audio", "Audio URL", P::Text, "")], Some("transcript")),
    a("custom_action", "Custom Action", "Custom Code", "</>", &[p("name", "Action name", P::Text, "myCustomAction"), p("arguments", "Arguments (name: value)", P::Multiline, ""), p("non_blocking", "Non-blocking (don't wait for it)", P::Bool, "false")], Some("")),
    a("custom_function", "Custom Function", "Custom Code", "ƒ", &[p("name", "Function name", P::Text, "")], Some("")),
    a("action_block", "Action Block", "Custom Code", "▦", &[p("name", "Action block", P::Text, "myActionBlock"), p("update_page_after", "Update Page After", P::Bool, "true"), p("non_blocking", "Non-Blocking", P::Bool, "false")], None),
    a("return_value", "Return Value", "Custom Code", "↵", &[p("value", "Value", P::Text, "")], None),
    a("custom_code_call", "Custom Code", "Custom Code", "</>", &[p("code", "Dart code", P::Multiline, "")], None),
    a("loop_counter", "Loop Counter", "Utilities", "#", &[p("name", "Counter", P::Text, "loopIndex"), p("value", "Value (Dart)", P::Text, "0"), p("assign", "Change it (not declare it)", P::Bool, "false")], None),
    a("execute_callback", "Execute Callback", "Custom Code", "↩", &[p("name", "Callback parameter", P::Text, "onSubmit")], None),
    a("class_call_method", "Call Method", "Custom Class Actions", "ƒ", &[], Some("")),
    a("class_set_field", "Set Field", "Custom Class Actions", "=", &[], None),
    a("class_call_static_method", "Call Static Method", "Custom Class Actions", "ƒ", &[], Some("")),
    a("class_set_static_field", "Set Static Field", "Custom Class Actions", "=", &[], None),
];

pub fn def(id: &str) -> Option<&'static ActionDef> {
    CATALOG.iter().find(|d| d.id == id)
}

pub const RANDOM_CHARS: &str = "abcdefghijklmnopqrstuvwxyz1234567890";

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
        "appwrite_create_document" => "createdDocument",
        "appwrite_read_document" => "readDocument",
        "appwrite_query_collection" => "queryResult",
        "appwrite_upload_file" => "uploadedFileUrl",
        "appwrite_function_call" => "appwriteFunctionResult",
        "supabase_signed_url" => "signedUrl",
        "firebase_remote_config_fetch" => "remoteConfigUpdated",
        "sqlite_run_query" => "sqliteRows",
        _ => return None,
    };
    Some(format!("{base}{}", random_alphanumeric(3)))
}

pub fn added(a: Action) -> Vec<Action> {
    let Action::Do(mut c) = a else { return vec![a] };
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

pub const NUMBERED_OUTPUTS: &[&str] = &["stripe_payment", "braintree", "razorpay", "admob"];

pub fn output_base(c: &ActionCall) -> String {
    if !c.output.is_empty() { return c.output.clone(); }
    if c.kind == "admob" { return "interstitialAdSuccess".into(); }
    def(&c.kind).and_then(|d| d.output).filter(|o| !o.is_empty()).unwrap_or("result").to_string()
}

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

pub fn op_of(label: &str) -> StateOp {
    StateOp::ALL.into_iter().find(|o| o.label() == label).unwrap_or(StateOp::Set)
}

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

pub fn walk<'a>(list: &'a [Action], f: &mut dyn FnMut(&'a Action)) {
    for a in list {
        f(a);
        for b in a.branches() {
            walk(b, f);
        }
    }
}

pub fn lookup(rt: &Runtime, name: &str) -> Option<String> {
    if let Some(id) = crate::editor::data::variable_sources::widget_ref(name) {
        return rt.widget_value(id.parse().unwrap_or(0));
    }
    rt.app_state.get(name).or_else(|| rt.page_state.get(name)).or_else(|| rt.constants.get(name)).cloned()
}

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

pub fn eval_one(c: &Condition, rt: &Runtime) -> bool {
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

pub fn cond_text_one(c: &Condition) -> String {
    let shown = crate::core::bindings::shown_value(&c.left);
    let left = if c.left.is_empty() { "(choose a value)" } else { shown.as_str() };
    if c.op.unary() {
        format!("{left} {}", c.op.label().to_lowercase())
    } else {
        format!("{left} {} {}", c.op.label().to_lowercase(), c.right)
    }
}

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
                "action_block" if !project.action_blocks.iter().any(|b| b.name == c.get("name")) => v.push(format!("{label} has no action block selected")),
                "start_periodic_action" | "add_local_app_event_handler" if !c.get("block").trim().is_empty() && !project.action_blocks.iter().any(|b| ident(&b.name) == ident(c.get("block"))) =>
                    v.push(format!("{label} runs the action block {} that doesn't exist", c.get("block").trim())),
                "navigate_to" if project.page(c.get("page").parse().unwrap_or(0)).is_none() => v.push("Navigate action for {owner} set to page that doesn't exist.".into()),
                "custom_auth_login" | "custom_auth_update" if !crate::editor::data::variable_sources::custom_auth(project) => v.push(format!("{label} needs Custom authentication (Settings › Authentication)")),
                "api_call" if !c.get("call").is_empty() => {}
                "api_call" | "download_file" if need("url") => v.push(format!("{label} needs a URL")),
                "bottom_sheet" | "custom_dialog" if project.component(c.get("component").parse().unwrap_or(0)).is_none() => v.push(format!("{label} needs a component")),
                "data_table" if !project.roots().into_iter()
                    .any(|root| root.find(c.get("widget").parse().unwrap_or(0)).is_some_and(|n| n.kind == Kind::PaginatedDataTable)) =>
                    v.push("Data Table action for {owner} is trying to update a data table that doesn't exist or is dynamic. Simply tap on this issue to fix.".into()),
                "data_table" if matches!(c.get("type"), "" | "Control Page") && c.get("action") == "Page With Row" && c.get("row").trim().parse::<i64>().is_err() =>
                    v.push("Row index to jump to in Control Data Table action improperly set.".into()),
                "data_table" if c.get("type") == "Update Sorting" && c.get("column").trim().parse::<i64>().is_err() =>
                    v.push("Column index in update Data Table sort action improperly set.".into()),
                "data_table" if c.get("type") == "Update Rows Per Page" && c.get("rows").trim().parse::<i64>().is_err() =>
                    v.push("Rows per page in update Data Table action improperly set.".into()),
                "clear_query_cache" if query_cache_id(project, c.get("query")).is_none() => v.push("Clear query cache action called on a non-existent or inaccessible query.".into()),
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

#[derive(Clone)]
pub struct Confirm {
    pub title: String,
    pub message: String,
    pub cancel: String,
    pub ok: String,
    pub output: String,
}

pub fn set_state(map: &mut std::collections::HashMap<String, String>, vars: &[Variable], name: &str, op: StateOp, value: &str) {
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

pub fn widgets_of(project: &Project, page: u64, kinds: &[Kind]) -> Vec<(u64, Kind)> {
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

pub fn custom_code_names(project: &Project) -> (Vec<String>, Vec<String>) {
    let (mut acts, mut blocks) = (vec![], vec![]);
    let mut visit = |list: &[Action]| {
        walk(list, &mut |a| {
            if let Action::Do(c) = a {
                match c.kind.as_str() {
                    "custom_action" => acts.push(ident(c.get("name"))),
                    "action_block" => blocks.push(ident(c.get("name"))),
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

pub fn q(s: &str) -> String {
    format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'").replace('$', "\\$").replace('\n', "\\n").replace('\r', "\\r"))
}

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

pub fn ident_public(s: &str) -> String { ident(s) }

pub fn block_named<'a>(project: &'a Project, name: &str, scope: Option<u64>) -> Option<&'a crate::core::model::ActionBlock> {
    let named = |b: &&crate::core::model::ActionBlock| b.name == name || ident(&b.name) == ident(name);
    project.action_blocks.iter().filter(named).find(|b| b.page.is_some() && b.page == scope)
        .or_else(|| project.action_blocks.iter().filter(named).find(|b| b.page.is_none()))
        .or_else(|| project.action_blocks.iter().find(named))
}

pub fn inline_callback(g: &crate::export::codegen::Gen, name: &str) -> Option<String> {
    let block = block_named(g.project, name, g.page.or(g.component)).filter(|b| b.callback && b.page.is_some())?;
    let params: Vec<String> = block.params.iter().map(|v| ident(&v.name)).collect();
    let mut child = g.child();
    child.actions(1, &block.actions);
    g.imports.borrow_mut().extend(child.imports.borrow().iter().copied());
    if child.uses_state.get() { g.uses_state.set(true); }
    Some(format!("({}) async {{\n  if (!context.mounted) return;\n{}}}", params.join(", "), child.out))
}

pub fn with_inline_callbacks(c: &ActionCall, g: &crate::export::codegen::Gen) -> ActionCall {
    let mut c = c.clone();
    for value in c.params.values_mut() {
        let Some(name) = value.strip_prefix("{{block:").and_then(|v| v.strip_suffix("}}")) else { continue };
        if let Some(code) = inline_callback(g, name.trim()) { *value = format!("{{{{dart:{code}}}}}"); }
    }
    c
}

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

pub fn cond_dart_one(c: &Condition, project: &Project) -> String {
    if c.left.trim().is_empty() {
        let holds = eval_one(c, &crate::render::Runtime::default());
        return format!("(null as bool?) {} true /* check with no value */", if holds { "!=" } else { "==" });
    }
    let left = if let Some(b) = crate::core::bindings::bound(&c.left) {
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
        CondOp::IsSet if text_left => format!("{left}.isNotEmpty"),
        CondOp::IsEmpty if text_left => format!("{left}.isEmpty"),
        CondOp::IsSet => format!("({left} != null && '${{{left}}}'.isNotEmpty)"),
        CondOp::IsEmpty => format!("({left} == null || '${{{left}}}'.isEmpty)"),
        CondOp::Contains => format!("'${{{left}}}'.contains({right})"),
    }
}

pub fn more_fields(c: &ActionCall) -> Vec<std::collections::BTreeMap<String, String>> {
    if !matches!(c.kind.as_str(), "update_app_state" | "update_page_state" | "update_component_state") { return vec![]; }
    c.params.get("more").and_then(|m| serde_json::from_str(m).ok()).unwrap_or_default()
}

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

pub fn variable_value_dart(value: &str, v: &Variable, project: &Project) -> String {
    let ty = if v.ty == VarType::Enum { "String" } else { v.ty.dart() };
    crate::editor::code::custom::value_dart(value.trim(), &crate::editor::code::custom::Parameter { name: v.name.clone(), ty: ty.into(), is_list: v.is_list, nullable: true }, project)
}

pub fn passed_arguments(c: &ActionCall, params: &[Variable], project: &Project, map: bool) -> Vec<String> {
    params.iter().filter(|v| !matches!(v.ty, VarType::Action | VarType::ChildWidget) || (!map && v.required)).filter_map(|v| {
        let value = c.params.get(&format!("arg:{}", v.name)).filter(|s| !s.trim().is_empty());
        let dart = match value {
            Some(value) => variable_value_dart(value, v, project),
            None if !map && v.required => match v.ty {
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

pub fn class_method_call(c: &ActionCall, project: &Project, out: &str) -> Vec<String> {
    let member = c.get("member").trim();
    let instance = c.get("instance").trim();
    if member.is_empty() || instance.is_empty() { return vec![format!("// Call Method: no {} chosen", if member.is_empty() { "method" } else { "instance" })]; }
    let dynamic = crate::editor::code::custom::Parameter { name: String::new(), ty: "dynamic".into(), is_list: false, nullable: true };
    let receiver = crate::editor::code::custom::value_dart(instance, &dynamic, project);
    let declaration = project.custom_code.iter().filter(|f| !f.exclude).find_map(|f| {
        let src = &f.source;
        let mut from = 0;
        while let Some(i) = src[from..].find(&format!("{member}(")).map(|i| i + from) {
            from = i + member.len() + 1;
            let before = src[..i].chars().next_back();
            if before.is_some_and(|ch| ch.is_alphanumeric() || ch == '_' || ch == '.') { continue }
            let line_start = src[..i].rfind('\n').map(|n| n + 1).unwrap_or(0);
            let head = src[line_start..i].trim();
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
            if page("page").is_none() && !c.get("library_page").is_empty() {
                return vec![format!("// Navigate To: page {} of a library outside this project", c.get("library_page"))];
            }
            let Some(p) = page("page") else { return vec!["// Navigate To: no page selected".into()] };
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
        "informational_dialog" => {
            // Non-Blocking: FlutterFlow starts the dialog and moves on to the
            // next action; without the toggle the flow waits until it closes.
            let opening = if c.get("non_blocking") == "true" { "showDialog(" } else { "await showDialog(" };
            vec![
                opening.into(),
                "  context: context,".into(),
                format!("  builder: (alertDialogContext) => AlertDialog(title: Text({}), content: Text({}), actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: Text({}))]),", q(c.get("title")), q(c.get("message")),
                    q(if c.params.contains_key("button") { c.get("button") } else { "Ok" })),
                ");".into(),
            ]
        }
        "bottom_sheet" => match comp("component") {
            Some(n) => {
                let params = project.component(c.get("component").parse().unwrap_or(0)).map(|x| x.root.inspector.component_parameters.clone()).unwrap_or_default();
                let args = passed_arguments(c, &params, project, false).join(", ");
                let colour = |key: &str| (!c.get(key).trim().is_empty()).then(|| crate::editor::code::custom::value_dart(c.get(key), &crate::editor::code::custom::Parameter { name: key.into(), ty: "Color".into(), is_list: false, nullable: false }, project));
                let colours: String = [("backgroundColor", colour("background")), ("barrierColor", colour("barrier"))].into_iter()
                    .filter_map(|(k, v)| v.map(|v| format!("{k}: {v}, "))).collect();
                let result = if c.output.trim().is_empty() { String::new() } else { format!("final {out} = ") };
                vec![format!("{result}await showModalBottomSheet(isScrollControlled: true, {colours}isDismissible: {}, enableDrag: {}, context: context, builder: (context) => Padding(padding: MediaQuery.viewInsetsOf(context), child: {n}({args})));", c.get("dismissible") != "false", c.get("dismissible") != "false")]
            }
            None => vec!["// Bottom Sheet: no component selected".into()],
        },
        "custom_dialog" => match comp("component") {
            Some(n) => {
                let params = project.component(c.get("component").parse().unwrap_or(0)).map(|x| x.root.inspector.component_parameters.clone()).unwrap_or_default();
                let args = passed_arguments(c, &params, project, false).join(", ");
                let result = if c.output.trim().is_empty() { String::new() } else { format!("final {out} = ") };
                vec![format!("{result}await showDialog(barrierDismissible: {}, context: context, builder: (dialogContext) => Dialog(child: {n}({args})));", c.get("dismissible") != "false")]
            }
            None => vec!["// Custom Dialog: no component selected".into()],
        },
        "dismiss_dialog" if !c.get("result").trim().is_empty() => vec![format!("Navigator.pop(context, {});", crate::editor::code::custom::value_dart(c.get("result").trim(), &crate::editor::code::custom::Parameter { name: "result".into(), ty: "dynamic".into(), is_list: false, nullable: true }, project))],
        "dismiss_dialog" => vec!["Navigator.pop(context);".into()],
        "hide_snack_bar" => vec!["ScaffoldMessenger.of(context).hideCurrentSnackBar();".into()],
        "open_drawer" => {
            let scaffold = if g.component.is_some() { "Scaffold.of(context)" } else { "scaffoldKey.currentState!" };
            vec![if c.get("drawer") == "End Drawer" { format!("{scaffold}.openEndDrawer();") } else { format!("{scaffold}.openDrawer();") }]
        }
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
            let own_page = g.page.and_then(|id| project.page(id)).and_then(|p| p.state.iter().find(|v| v.name == name));
            let own_component = g.component.and_then(|id| project.components.iter().find(|x| x.id == id)).and_then(|x| x.root.inspector.component_state.iter().find(|v| v.name == name));
            let component = || own_component.or_else(|| project.components.iter().flat_map(|c| &c.root.inspector.component_state).find(|v| v.name == name));
            let page = || own_page.or_else(|| project.pages.iter().flat_map(|p| &p.state).find(|v| v.name == name));
            let variable = if c.kind == "update_component_state" { component().or_else(page) } else { page().or_else(component) };
            let counted = matches!(op_of(c.get("op")), StateOp::Increment | StateOp::Decrement);
            let ty = variable.map(|v| v.ty).unwrap_or(if counted { VarType::Double } else { VarType::String });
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
                StateOp::Set if c.get("value").trim().is_empty() && variable.is_some_and(|v| v.is_list) => format!("{var} = {};", variable.map(|v| crate::export::codegen::list_literal(v.ty, &v.default)).unwrap_or_default()),
                StateOp::Set => format!("{var} = {};", lit(c.get("value"))),
                StateOp::Toggle => format!("{var} = !{var};"),
                op @ (StateOp::Increment | StateOp::Decrement) if ty == VarType::Integer && !variable.is_some_and(|v| v.is_list) && lit(c.get("value")).trim().parse::<i64>().is_err() => {
                    format!("{var} = ({var} {} {}).toInt();", if op == StateOp::Increment { "+" } else { "-" }, lit(c.get("value")))
                }
                StateOp::Increment => format!("{var} = {var} + {};", lit(c.get("value"))),
                StateOp::Decrement => format!("{var} = {var} - {};", lit(c.get("value"))),
                StateOp::Clear => format!("{var} = {};",variable.map(|v|if v.is_list {crate::export::codegen::list_literal(v.ty,&v.default)} else {crate::export::codegen::state_literal(v.ty,&v.default)}).unwrap_or_else(||"null".into())),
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
        "rebuild" if g.in_action_block => vec![],
        "rebuild" => vec!["safeSetState(() {});".into()],
        "page_view" | "carousel" => {
            let target = c.get("widget");
            let (kind, map) = if c.kind == "page_view" { (Kind::PageView, "_pageControllers") } else { (Kind::Carousel, "_carouselControllers") };
            if crate::studio::find_node(project, target.parse().unwrap_or(0)).is_none_or(|n| n.kind != kind) {
                return vec![format!("// {label}: no {} selected", if c.kind == "page_view" { "page view" } else { "carousel" })];
            }
            let controller = format!("{map}['{target}']");
            let index = if crate::core::bindings::bound(c.get("index")).is_some() {
                crate::editor::code::custom::value_dart(c.get("index"), &crate::editor::code::custom::Parameter { name: "index".into(), ty: "int".into(), is_list: false, nullable: false }, project)
            } else { (c.get("index").trim().parse::<f64>().unwrap_or(0.0).max(0.0) as i64).to_string() };
            vec![match c.get("action") {
                "Previous" => format!("await {controller}?.previousPage(duration: Duration(milliseconds: 300), curve: Curves.ease);"),
                "Jump To" => format!("await {controller}?.animateToPage({index}, duration: Duration(milliseconds: 500), curve: Curves.ease);"),
                _ => format!("await {controller}?.nextPage(duration: Duration(milliseconds: 300), curve: Curves.ease);"),
            }]
        }
        "toggle_expandable" => {
            let target = c.get("widget");
            if crate::studio::find_node(project, target.parse().unwrap_or(0)).is_none_or(|n| n.kind != Kind::Expandable) {
                return vec![format!("// {label}: no expandable selected")];
            }
            vec![format!("{}?.toggle();", crate::widget::expandable::controller(target))]
        }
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
        "custom_action" if crate::editor::code::custom::find(project, "Actions", c.get("name")).is_some_and(|f| f.exclude) => {
            let mut lines = vec![format!("// Custom Action {}: excluded from compilation, not called", c.get("name"))];
            if !c.output.is_empty() { lines.push(format!("dynamic {out};")); }
            lines
        }
        "custom_action" if c.get("non_blocking") == "true" => {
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
                let bound = crate::core::bindings::bound(value).is_some() || value.starts_with("{{");
                let code = if bound { crate::editor::code::custom::value_dart(value, &crate::editor::code::custom::Parameter { name: v.name.clone(), ty: "dynamic".into(), is_list: v.is_list, nullable: true }, project) }
                    else if v.ty == VarType::String && !value.starts_with(['\'', '"']) { crate::export::codegen::dart_str(value) } else { value.to_string() };
                Some(format!(" {}: {code}", ident(&v.name)))
            }).collect()).unwrap_or_default();
            let non_blocking = c.get("non_blocking") == "true";
            // FlutterFlow's "Update Page After" (proto field `shouldSetState`)
            // rebuilds the page once the block has run: an action block is a
            // plain function, so its state updates only show after this call
            // site asks for a rebuild. Inside an action block there is no
            // State to refresh, hence the guard.
            let update_page_after = c.get("update_page_after") != "false" && !g.in_action_block;
            let call = format!("{callee}(context,{})", args.join(","));
            let mut lines = if c.output.trim().is_empty() {
                if non_blocking { vec![format!("{call};")] } else { vec![format!("await {call};")] }
            } else if non_blocking {
                // Non-blocking means the flow doesn't wait: the output variable
                // holds the pending Future, as FlutterFlow leaves it.
                vec![format!("final {out} = {call};")]
            } else {
                vec![format!("final {out} = await {call};")]
            };
            if update_page_after {
                if non_blocking {
                    // Refresh when the block finishes without making the flow wait.
                    let line = lines[0].trim_end_matches(';').to_string();
                    lines[0] = format!("{line}.whenComplete(() => safeSetState(() {{}}));");
                } else {
                    lines.push("safeSetState(() {});".into());
                }
            }
            lines
        }
        "custom_code_call" => c.get("code").lines().map(String::from).collect(),
        "class_call_method" => class_method_call(c, project, &out),
        "return_value" => vec![format!("return {};", crate::editor::code::custom::value_dart(c.get("value").trim(), &crate::editor::code::custom::Parameter { name: "value".into(), ty: "dynamic".into(), is_list: false, nullable: true }, project))],
        "loop_counter" => {
            let name = ident(c.get("name"));
            let value = c.get("value").trim();
            let value = if value.is_empty() { "0" } else { value };
            vec![if c.get("assign") == "true" { format!("{name} = {value};") } else { format!("var {name} = {value};") }]
        }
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
            if let Some(id) = c.get(crate::editor::property::form_validation::KEEP).trim().parse::<u64>().ok().filter(|_| !g.in_action_block) {
                lines.push(format!("if ({out} != null) {{ safeSetState(() => _values['{id}'] = {out}); }}"));
            }
            lines
        }
        "clear_query_cache" => {
            let Some(id) = query_cache_id(project, c.get("query")) else { return vec![] };
            let key = c.get("key").trim();
            if key.is_empty() { vec![format!("{clear_query_cache_named}({});", crate::export::codegen::state_literal(VarType::String, &id), clear_query_cache_named = g.names.clear_query_cache_named)] }
            else { vec![format!("{clear_query_cache_named}({}, uniqueKey: {});", crate::export::codegen::state_literal(VarType::String, &id), q(key), clear_query_cache_named = g.names.clear_query_cache_named)] }
        }
        "trigger_app_event" => {
            let Some(event) = project.app_events.iter().find(|e| e.name == c.get("event")) else { return vec![] };
            let data = if event.data_type.is_empty() { String::new() } else {
                let value = c.get("data").trim();
                let value = if !value.is_empty() { value.to_string() } else if event.nullable { "null".into() } else { format!("{}Struct()", crate::export::codegen::pascal(&event.data_type)) };
                format!("data: {value}, ")
            };
            let mut extra = String::new();
            if event.scope == "GLOBAL" { extra.push_str(&format!("waitForCompletion: {},", c.get("wait") != "false")); }
            let debug = c.get("debug").trim();
            if !debug.is_empty() {
                if !extra.is_empty() { extra.push(' '); }
                extra.push_str(&format!("debugId: {},", crate::editor::code::custom::string_dart(debug, project)));
            }
            let call = if extra.is_empty() { format!("{data}timestamp: DateTime.now(),") } else { format!("{data}timestamp: DateTime.now(), {extra}") };
            vec![format!("{app_event_service}.instance.triggerAppEvent({}({call}), context: context,);",
                crate::export::codegen::pascal(&event.name), app_event_service = g.names.app_event_service)]
        }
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
        "cancel_local_app_event_handler" => vec![format!("_eventSubscriptions['{}']?.cancel();", crate::export::codegen::pascal(c.get("event")))],
        "start_periodic_action" => {
            let name = ident(c.get("name"));
            let ms = c.get("interval").trim().parse::<f64>().unwrap_or(1000.0).max(1.0) as i64;
            let block = c.get("block").trim();
            let body = if block.is_empty() { String::new() } else if let Some(code) = inline_callback(g, block) { format!(" await ({code})();") } else { format!(" await {}(context);", block_callee(project, block, g.page.or(g.component))) };
            vec![
                format!("{periodic_timers}['{name}']?.cancel();", periodic_timers = g.names.periodic_timers),
                format!("{periodic_timers}['{name}'] = InstantTimer.periodic(duration: Duration(milliseconds: {ms}), callback: (timer) async {{{body} }}, startImmediately: {},);", c.get("start_immediately") != "false", periodic_timers = g.names.periodic_timers),
            ]
        }
        "stop_periodic_action" => vec![format!("{periodic_timers}['{}']?.cancel();", ident(c.get("name")), periodic_timers = g.names.periodic_timers)],
        "scan_barcode" => {
            let mode = if c.get("mode") == "Barcode" { "ScanMode.BARCODE" } else { "ScanMode.QR" };
            vec![format!("final {out} = await FlutterBarcodeScanner.scanBarcode('#C62828', {}, true, {mode},);", q(c.get("cancel")))]
        }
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
        "stop_sound" => vec![format!("{}?.stop();", sound_player(c.get("name")))],
        "custom_auth_login" | "custom_auth_update" if !crate::editor::data::variable_sources::custom_auth(project) => vec![],
        "custom_auth_login" | "custom_auth_update" => {
            let value = |key: &str, ty: &str| crate::editor::code::custom::value_dart(c.get(key), &crate::editor::code::custom::Parameter { name: key.into(), ty: ty.into(), is_list: false, nullable: true }, project);
            let mut lines = vec![format!("{}.signIn(token: {}, refreshToken: {}, expiry: {}, userId: {}, userData: {});", g.names.variable_services,
                value("token", "String"), value("refresh_token", "String"), value("expiry", "DateTime"), value("user_id", "String"), value("user_data", "dynamic"))];
            if let Some(p) = page("then") { lines.push(format!("context.goNamed({p}.routeName);")); }
            lines
        }
        "clear_signatures" => vec![format!("safeSetState(() {{ _signatures['{}']?.clear(); }});", c.get("widget"))],
        "timer" | "validate_form" | "swipeable_stack" | "clear_swipeable_stack" | "flippable_card" | "lottie_animation" | "rive_animation" => widget_controller_lines(c, g, &out),
        "execute_callback" => {
            let name = c.get("name");
            let param = g.component.and_then(|id| project.component(id))
                .and_then(|comp| comp.root.inspector.component_parameters.iter().find(|v| v.ty == VarType::Action && v.name == name).cloned());
            match param {
                Some(param) => {
                    let args: Vec<String> = param.action_args.iter().map(|a| {
                        let v = c.params.get(&format!("arg:{}", a.name)).cloned().unwrap_or_default();
                        if v.trim().is_empty() { if a.required { crate::export::codegen::state_literal(a.ty, "") } else { "null".into() } } else { variable_value_dart(&v, a, project) }
                    }).collect();
                    vec![format!("await widget.{}?.call({});", ident(name), args.join(", "))]
                }
                None => vec![format!("// Execute Callback: {} (a component's callback parameter)", ident(name))],
            }
        }
        _ => vec![],
    }
}

pub fn sound_player(name: &str) -> String {
    if name.trim().is_empty() { "soundPlayer".into() } else { format!("soundPlayers[{}]", crate::export::codegen::dart_str(name.trim())) }
}

pub const CONTROLLED: [(Kind, &[&str], &str); 6] = [
    (Kind::Timer, &["timer"], "  final Map<String, «timer_controller»> _timerControllers = {};\n"),
    (Kind::Form, &["validate_form"], "  final Map<String, GlobalKey<FormState>> _formKeys = {};\n"),
    (Kind::SwipeableStack, &["swipeable_stack", "clear_swipeable_stack"], "  final Map<String, «swipeable_stack_controller»> _swipeableStackControllers = {};\n"),
    (Kind::FlippableCard, &["flippable_card"], "  final Map<String, FlipCardController> _flipCardControllers = {};\n"),
    (Kind::LottieAnimation, &["lottie_animation"], "  final Map<String, «lottie_controller»> _lottieControllers = {};\n"),
    (Kind::RiveAnimation, &["rive_animation"], "  final Map<String, List<RiveAnimationController>> _riveControllers = {};\n"),
];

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

pub fn target_of(project: &Project, id: &str, kind: Kind) -> bool {
    id.parse::<u64>().ok().and_then(|id| crate::studio::find_node(project, id)).is_some_and(|n| n.kind == kind)
}

pub fn lottie_is_controlled(project: &Project, id: u64) -> bool {
    action_targets(project, "lottie_animation").contains(&id.to_string())
}

pub fn widget_controller_lines(c: &ActionCall, g: &crate::export::codegen::Gen, out: &str) -> Vec<String> {
    let project = g.project;
    let id = c.get("widget");
    let kind = CONTROLLED.iter().find(|(_, actions, _)| actions.contains(&c.kind.as_str())).map_or(Kind::Timer, |(kind, _, _)| *kind);
    if !target_of(project, id, kind) || g.in_action_block {
        return if c.kind == "validate_form" { vec![format!("final {out} = false;")] } else { vec![] };
    }
    match c.kind.as_str() {
        "timer" => {
            let method = match c.get("action") { "Pause" => "pause", "Reset" => "reset", "Stop" => "stop", _ => "start" };
            vec![format!("_timerControllers['{id}']?.{method}();")]
        }
        "validate_form" => {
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
        _ => vec![format!("for (final controller in _riveControllers['{id}'] ?? <RiveAnimationController>[]) {{ controller.isActive = {}; }}", c.get("action") != "Pause")],
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FlowTarget {
    Widget(u64),
    PageLoad(u64),
    Block(u64),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Sel {
    pub path: Vec<(usize, usize)>,
    pub idx: usize,
}

pub const PAGE_DISPOSE: Trigger = Trigger::OnDoubleTap;
pub const PAGE_LOAD: Trigger = Trigger::OnTap;

pub fn list_mut<'a>(root: &'a mut Vec<Action>, path: &[(usize, usize)]) -> Option<&'a mut Vec<Action>> {
    let mut cur = root;
    for (i, b) in path {
        cur = cur.get_mut(*i)?.branch_mut(*b)?;
    }
    Some(cur)
}

#[derive(Clone)]
pub struct Info {
    pub index_lists: Vec<u64>,
    pub inputs: Vec<(String, String, String)>,
    pub pages: Vec<(u64, String)>,
    pub comps: Vec<(u64, String)>,
    pub app_vars: Vec<String>,
    pub constants: Vec<String>,
    pub page_vars: Vec<String>,
    pub widgets: Vec<(u64, Kind, String)>,
    pub outputs: Vec<String>,
    pub sources: Vec<crate::editor::data::sources::SourceFile>,
    pub languages: Vec<String>,
    pub app_events: Vec<(String, String)>,
    pub blocks: Vec<String>,
}

pub enum Op {
    Select(Sel),
    Insert(Sel),
    Delete(Sel),
    Duplicate(Sel),
    Move(Sel, i32),
    ToggleDisable(Sel),
    Deselect,
}

pub fn glyph(a: &Action) -> &'static str {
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

pub const NODE_W: f32 = 235.0;
pub const NODE_H: f32 = 78.0;
pub const GAP: f32 = 100.0;
pub const BR_GAP: f32 = 44.0;
pub const SPLIT: f32 = 30.0;
pub const LABEL_H: f32 = 0.0;
pub const MERGE_H: f32 = 30.0;
pub const LOOP_SIDE: f32 = 26.0;
pub const ZOOM_MAX: f32 = 2.5;
pub const ZOOM_MIN: f32 = 0.3;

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

pub fn state_field_type(project: &Project, c: &ActionCall, name: &str) -> Option<VarType> {
    let field = match c.kind.as_str() {
        "update_app_state" => project.app_state.iter().find(|v| v.name == name),
        "update_page_state" => project.pages.iter().flat_map(|p| &p.state).find(|v| v.name == name),
        "update_component_state" => project.components.iter().flat_map(|x| &x.root.inspector.component_state).find(|v| v.name == name),
        _ => None,
    }?;
    (!field.is_list).then_some(field.ty)
}

pub enum PickItem { Do(&'static str, &'static str), Group(&'static str, &'static [(&'static str, &'static str)]) }

pub fn pick_categories() -> Vec<(&'static str, char, Vec<PickItem>)> {
    use PickItem::*;
    vec![
        ("Navigation", '\u{e09b}', vec![Do("Navigate To", "navigate_to"), Do("Navigate Back", "navigate_back"), Do("Close Dialog, Drawer, etc. (pop)", "dismiss_dialog")]),
        ("Backend/Database", '\u{e0ad}', vec![
            Group("Firestore", &[("Create Document", "create_document"), ("Read Document", "read_document"), ("Update Document", "update_document"), ("Delete Document", "delete_document"), ("Query Collection", "query_collection"), ("Fetch Remote Config", "firebase_remote_config_fetch")]),
            Do("API Call", "api_call"), Do("Cancel Streaming Response Subscription", "cancel_streaming_response"), Do("SQLite Query", "sqlite_query"), Do("SQLite Run Query", "sqlite_run_query"), Do("Refresh Database Request", "refresh_database_request"),
            Do("Simple Search (On Device)", "simple_search"), Do("Google Analytics Event", "firebase_analytics"),
            Group("Supabase", &[("Insert Row", "insert_row"), ("Update Row", "update_row"), ("Delete Row", "delete_row"), ("Query Rows", "query_rows"), ("Supabase RPC", "supabase_rpc_call"), ("Supabase Signed URL", "supabase_signed_url")]),
            Group("Appwrite", &[("Create Document", "appwrite_create_document"), ("Read Document", "appwrite_read_document"), ("Update Document", "appwrite_update_document"), ("Delete Document", "appwrite_delete_document"), ("Query Collection", "appwrite_query_collection"), ("Upload File", "appwrite_upload_file"), ("Delete File", "appwrite_delete_file"), ("Appwrite Function", "appwrite_function_call")]),
            Group("Authentication", &[("Login", "login"), ("Create Account", "create_account"), ("Log Out", "logout"), ("Reset Password", "reset_password"),
                ("Update Email", "update_email"), ("Update Password", "update_password"), ("Delete User", "delete_user"), ("Send Email Verification", "send_email_verification"), ("Phone Sign In", "phone_sign_in"), ("Verify SMS Code", "verify_sms_code"),
                ("Log In (Custom Authentication)", "custom_auth_login"), ("Update Authenticated User", "custom_auth_update")]),
            Do("Algolia Search", "algolia_search"), Do("Generate Current Page Link", "generate_current_page_link")]),
        ("App Events", '\u{e13c}', vec![]),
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
            Do("Register Push Token", "register_push_token"), Do("Unregister Push Token", "unregister_push_token"),
            Do("Subscribe to Push Topic", "subscribe_push_topic"), Do("Unsubscribe from Push Topic", "unsubscribe_push_topic"),
            Do("Cancel Scheduled Push", "cancel_scheduled_push"),
            Do("Update App Badge Count", "update_app_badge_count")]),
        ("Utilities", '\u{e1b1}', vec![Group("Upload Data", &[("Upload/Save Media", "upload_save_media"), ("Upload Signature", "upload_signature")]), Do("Delete Data", "delete_data"),
            Do("Wait (Delay)", "wait"), Do("Start Periodic Action", "start_periodic_action"), Do("Stop Periodic Action", "stop_periodic_action"), Do("Set Dark Mode Settings", "set_dark_mode"),
            Do("Set App Language", "set_app_language"), Do("Copy to Clipboard", "copy_to_clipboard"), Do("Biometric Verification", "biometric_verification"),
            Do("Start Audio Recording", "start_audio_recording"), Do("Stop Audio Recording", "stop_audio_recording"), Do("Download File", "download_file"),
            Do("Execute Custom Code", "custom_function"), Do("Debug Log", "debug_log"), Do("Clear Uploaded Data", "clear_uploaded_data"), Do("Execute Callback", "execute_callback")]),
        ("Share", '\u{e156}', vec![Do("Share", "share"), Do("Launch URL", "launch_url"), Do("Send Email", "send_email"), Do("Call Number", "call_number"), Do("Send SMS", "send_sms")]),
        ("Animation", '\u{e13c}', vec![Do("Widget Animation", "widget_animation"), Do("Lottie Animation", "lottie_animation"), Do("Rive Animation", "rive_animation"), Do("Shader Animation", "shader_animation")]),
        ("Integrations", '\u{e37f}', vec![
            Group("RevenueCat", &[("RevenueCat", "revenuecat")]),
            Group("FullRevenue", &[
                ("Present Paywall", "fullrevenue_present_paywall"),
                ("Present Paywall If Needed", "fullrevenue_present_paywall_if_needed"),
                ("Present Onboarding", "fullrevenue_present_onboarding"),
                ("Resolve Deep Link", "fullrevenue_resolve_deep_link"),
                ("Create Deep Link", "fullrevenue_create_deep_link"),
            ]),
            Do("Stripe Payment", "stripe_payment"), Do("Braintree Payment", "braintree"),
            Do("Razorpay Payment", "razorpay"), Group("OneSignal", &[("OneSignal Notification", "onesignal")]), Group("AdMob", &[("AdMob Interstitial", "admob")]),
            Group("AI Agent", &[("AI Agent", "ai_agent"), ("Gemini", "gemini")]), Group("TTS Agent", &[("Text to Speech", "text_to_speech")]),
            Group("STT Agent", &[("Speech to Text", "speech_to_text")]), Group("Image Generation Agent", &[("Generate Image", "image_gen")]), Group("Video Generation Agent", &[("Generate Video", "video_gen")])]),
        ("App Action Blocks", '\u{e093}', vec![]),
        ("Custom Actions", '\u{e093}', vec![]),
        ("Firebase Cloud Function", '\u{e0d2}', vec![]),
        ("Supabase Edge Function", '\u{e1b4}', vec![]),
        ("Accessibility", '\u{e297}', vec![Do("Semantics Announce", "semantics_announce"), Do("Update Text Scaling Factor", "update_text_scaling")]),
    ]
}

#[derive(Clone, Default)]
pub struct InlineState { pub trigger: Option<usize>, pub picker: bool, pub pending: bool, pub query: String, pub open: Option<String>, pub group: Option<String>, pub trigger_menu: bool, pub kebab: bool }

pub fn action_count(list: &[Action]) -> usize {
    let mut n = 0;
    walk(list, &mut |a| if !matches!(a, Action::Conditional { .. } | Action::Loop { .. } | Action::Parallel { .. } | Action::TryCatch { .. }) { n += 1 });
    n
}

pub fn actions_label(n: usize) -> String { if n == 1 { "1 action".into() } else { format!("{n} actions") } }

pub fn _unused(_: Color32) {}

pub mod code_expr;
pub mod export;
pub mod online;
pub mod shortcuts;

#[cfg(test)]
mod tests {
    use super::*;

    fn call(kind: &str) -> ActionCall {
        new_call(def(kind).expect("the action is in the catalogue"))
    }

    fn block_lines(non_blocking: &str, update_page_after: &str, in_action_block: bool) -> Vec<String> {
        let mut p = Project::blank("Action blocks");
        p.action_blocks.push(ActionBlock { id: crate::core::model::new_id(), name: "refresh".into(), ..Default::default() });
        let mut c = call("action_block");
        c.params.insert("name".into(), "refresh".into());
        c.params.insert("non_blocking".into(), non_blocking.into());
        c.params.insert("update_page_after".into(), update_page_after.into());
        let g = crate::export::codegen::Gen { page: Some(p.pages[0].id), in_action_block, ..crate::export::codegen::Gen::new(&p) };
        dart_lines(&c, &g)
    }

    #[test]
    fn action_blocks_are_awaited_and_update_the_page_by_default() {
        assert_eq!(block_lines("false", "true", false).join("\n"), "await action_blocks.refresh(context,);\nsafeSetState(() {});");
    }

    #[test]
    fn action_blocks_honour_non_blocking_and_update_page_after() {
        // Non-Blocking: the flow moves on; Update Page After still refreshes
        // once the block finishes.
        assert_eq!(block_lines("true", "true", false).join("\n"), "action_blocks.refresh(context,).whenComplete(() => safeSetState(() {}));");
        assert_eq!(block_lines("true", "false", false).join("\n"), "action_blocks.refresh(context,);");
        assert_eq!(block_lines("false", "false", false).join("\n"), "await action_blocks.refresh(context,);");
        // An action block has no State of its own: it can't refresh a page.
        assert_eq!(block_lines("false", "true", true).join("\n"), "await action_blocks.refresh(context,);");
    }

    #[test]
    fn informational_dialogs_wait_unless_non_blocking() {
        let p = Project::blank("Dialogs");
        let g = crate::export::codegen::Gen::new(&p);
        let mut c = call("informational_dialog");
        let waited = dart_lines(&c, &g);
        assert_eq!(waited.first().map(String::as_str), Some("await showDialog("));
        assert_eq!(waited.last().map(String::as_str), Some(");"));
        c.params.insert("non_blocking".into(), "true".into());
        let started = dart_lines(&c, &g);
        assert_eq!(started.first().map(String::as_str), Some("showDialog("));
        assert_eq!(&started[1..], &waited[1..]);
    }

    #[test]
    fn the_catalogue_carries_the_flutterflow_toggles() {
        let block = call("action_block");
        assert_eq!((block.get("update_page_after"), block.get("non_blocking")), ("true", "false"));
        let dialog = call("informational_dialog");
        assert_eq!(dialog.get("non_blocking"), "false");
        // The custom action keeps the Non-Blocking it already had.
        let custom = call("custom_action");
        assert_eq!(custom.get("non_blocking"), "false");
    }
}
