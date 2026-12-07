use crate::export::codegen::{camel, dart_str, pascal, CodeFile};
use crate::editor::code::custom::Parameter;
use crate::core::model::*;
use crate::action::online::{firebase, firebase_auth, supabase, FIREBASE_SETUP};
use crate::core::project_setting as setting;
use std::collections::BTreeSet;

pub const PUSH_ACTIONS: &[&str] = &[
    "trigger_push_notification",
    "register_push_token",
    "unregister_push_token",
    "subscribe_push_topic",
    "unsubscribe_push_topic",
    "cancel_scheduled_push",
];

pub const KINDS: &[&str] = &[
    "create_document", "update_document", "delete_document", "read_document", "query_collection", "firebase_remote_config_fetch", "insert_row", "update_row", "delete_row", "query_rows", "supabase_signed_url", "sqlite_query", "sqlite_run_query",
    "refresh_database_request", "algolia_search", "simple_search", "login", "logout", "create_account", "reset_password", "phone_sign_in",
    "verify_sms_code", "update_email", "update_password", "delete_user", "send_email_verification", "expand_image", "map_launcher", "tab_bar", "clear_text_fields",
    "set_form_field", "reset_form_fields", "multiselect", "color_picker", "walkthrough", "google_map", "update_text_scaling",
    "update_app_badge_count", "download_file", "firebase_analytics", "upload_save_media", "clear_uploaded_data", "start_audio_recording",
    "stop_audio_recording", "trigger_push_notification", "register_push_token", "unregister_push_token", "subscribe_push_topic", "unsubscribe_push_topic", "cancel_scheduled_push",
    "onesignal", "stripe_payment", "braintree", "razorpay", "revenuecat",
    "fullrevenue_present_paywall", "fullrevenue_present_paywall_if_needed", "fullrevenue_present_onboarding", "fullrevenue_resolve_deep_link", "fullrevenue_create_deep_link",
    "admob",
    "gemini", "ai_agent", "image_gen", "video_gen", "text_to_speech", "speech_to_text",
    "appwrite_create_document", "appwrite_read_document", "appwrite_update_document", "appwrite_delete_document", "appwrite_query_collection", "appwrite_upload_file", "appwrite_delete_file", "appwrite_function_call",
];

const AUTH: &[&str] = &["login", "logout", "create_account", "reset_password", "phone_sign_in", "verify_sms_code", "update_email", "update_password", "delete_user", "send_email_verification"];

const TEXT_FIELDS: &[Kind] = &[Kind::TextField, Kind::PinCode];

fn param(name: &str, ty: &str, list: bool) -> Parameter {
    Parameter { name: name.into(), ty: ty.into(), is_list: list, nullable: false }
}

fn field_ty(ty: VarType) -> &'static str {
    match ty {
        VarType::Integer => "int",
        VarType::Double => "double",
        VarType::Boolean => "bool",
        VarType::String | VarType::ImagePath | VarType::VideoPath | VarType::AudioPath | VarType::Enum => "String",
        VarType::DateTime => "DateTime",
        VarType::Color => "Color",
        _ => "dynamic",
    }
}

pub fn field_value(value: &str, ty: VarType, list: bool, p: &Project) -> String {
    let v = value.trim();
    if v.starts_with("{{") && v.ends_with("}}") || crate::editor::code::custom::decode(v).is_some() {
        let dart = crate::editor::code::custom::value_dart(v, &param("v", "dynamic", false), p);
        if list { return format!("(({dart}) as List?)?.cast<{}>()", files::record_type(ty)); }
        return dart;
    }
    if ty == VarType::DocumentReference && !list {
        return format!("FirebaseFirestore.instance.doc({})", dart_str(v));
    }
    crate::editor::code::custom::value_dart(v, &param("v", field_ty(ty), list), p)
}

fn text(c: &ActionCall, key: &str, p: &Project) -> String {
    let v = c.get(key).trim();
    if v.starts_with("{{") && v.ends_with("}}") && v.matches("{{").count() == 1 {
        crate::editor::code::custom::value_dart(v, &param(key, "String", false), p)
    } else {
        crate::localization::expression(p, c.get(key))
    }
}

fn number(c: &ActionCall, key: &str, p: &Project, default: f64) -> String {
    let v = c.get(key).trim();
    if v.starts_with("{{") {
        return crate::editor::code::custom::value_dart(v, &param(key, "double", false), p);
    }
    let n = v.parse::<f64>().ok().filter(|n| n.is_finite()).unwrap_or(default);
    if n.fract() == 0.0 { format!("{n:.1}") } else { n.to_string() }
}

pub fn field_lines(text: &str) -> Vec<(String, String)> {
    text.lines().filter_map(|l| l.split_once(':')).map(|(k, v)| (k.trim().to_string(), v.trim().to_string())).filter(|(k, _)| !k.is_empty()).collect()
}

pub fn collection<'a>(p: &'a Project, name: &str) -> Option<&'a DataType> {
    p.collections.iter().find(|c| c.name == name.trim() && !name.trim().is_empty())
}

pub fn record_class(name: &str) -> String {
    format!("{}Record", pascal(name))
}

pub fn table<'a>(p: &'a Project, name: &str) -> Option<&'a DataType> {
    p.data_types.iter().find(|t| t.folder == "Supabase" && t.name == name.trim() && !name.trim().is_empty())
}

/// Parses `field [asc|desc]` entries separated by newlines or commas.
pub fn parse_order(spec: &str) -> Vec<(String, bool)> {
    spec.split(|c| c == '\n' || c == ',')
        .filter_map(|part| {
            let mut words = part.trim().split_whitespace();
            let field = words.next()?;
            let desc = words.next().is_some_and(|dir| dir.eq_ignore_ascii_case("desc") || dir.eq_ignore_ascii_case("descending"));
            Some((field.to_string(), desc))
        })
        .collect()
}

pub fn list_filter_value(value: &str, ty: VarType, p: &Project) -> String {
    let v = value.trim();
    if (v.starts_with("{{") && v.ends_with("}}")) || crate::editor::code::custom::decode(v).is_some() {
        return format!("(({}) as List? ?? const [])", field_value(v, ty, false, p));
    }
    let inner = v.strip_prefix('[').and_then(|s| s.strip_suffix(']')).unwrap_or(v);
    let items: Vec<String> = inner
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|item| {
            let unquoted = if item.len() >= 2 && ((item.starts_with('\'') && item.ends_with('\'')) || (item.starts_with('"') && item.ends_with('"'))) {
                &item[1..item.len() - 1]
            } else {
                item
            };
            field_value(unquoted, ty, false, p)
        })
        .collect();
    format!("[{}]", items.join(", "))
}

fn strip_quotes(s: &str) -> &str {
    let s = s.trim();
    if s.len() >= 2 && ((s.starts_with('\'') && s.ends_with('\'')) || (s.starts_with('"') && s.ends_with('"'))) {
        &s[1..s.len() - 1]
    } else {
        s
    }
}

fn filter_dart(filter: &str, t: &DataType, p: &Project) -> Option<String> {
    let lines: Vec<&str> = filter.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    if lines.is_empty() {
        return None;
    }
    if lines.len() > 1 {
        return lines.iter().map(|l| filter_dart(l, t, p)).collect::<Option<Vec<_>>>().map(|parts| parts.join("."));
    }
    let f = lines[0];
    let end = f.find(|c: char| c.is_whitespace() || "=!<>".contains(c)).unwrap_or(f.len());
    let col = f[..end].trim();
    let field = t.fields.iter().find(|x| x.name == col)?;
    let rest = f[end..].trim_start();
    let lower = rest.to_ascii_lowercase();
    if lower == "is not null" {
        return Some(format!("not({}, 'is', null)", dart_str(col)));
    }
    if lower == "is null" {
        return Some(format!("isFilter({}, null)", dart_str(col)));
    }
    for (op, method) in [("!=", "neqOrNull"), (">=", "gteOrNull"), ("<=", "lteOrNull"), ("==", "eqOrNull"), ("=", "eqOrNull"), (">", "gtOrNull"), ("<", "ltOrNull")] {
        if let Some(after) = rest.strip_prefix(op) {
            let value = strip_quotes(after);
            if value.is_empty() {
                return None;
            }
            return Some(format!("{method}({}, {})", dart_str(col), field_value(value, field.ty, false, p)));
        }
    }
    for op in ["ilike", "like", "contains", "in"] {
        if lower.starts_with(op) && rest[op.len()..].chars().next().is_some_and(char::is_whitespace) {
            let after = rest[op.len()..].trim();
            if after.is_empty() {
                return None;
            }
            return Some(match op {
                "like" => format!("like({}, {})", dart_str(col), field_value(strip_quotes(after), VarType::String, false, p)),
                "ilike" => format!("ilike({}, {})", dart_str(col), field_value(strip_quotes(after), VarType::String, false, p)),
                "contains" => {
                    let val = if field.is_list { list_filter_value(after, field.ty, p) } else { field_value(strip_quotes(after), field.ty, false, p) };
                    format!("contains({}, {val})", dart_str(col))
                }
                "in" => format!("inFilter({}, {})", dart_str(col), list_filter_value(after, field.ty, p)),
                _ => unreachable!(),
            });
        }
    }
    None
}

fn auth_type(p: &Project) -> Option<&'static str> {
    if !setting::auth::ENABLED.on(p) {
        return None;
    }
    match setting::auth::TYPE.str(p) {
        "Supabase" if supabase(p) => Some("Supabase"),
        "Appwrite" if crate::setting::integration::appwrite::active(p) => Some("Appwrite"),
        "Firebase Auth" if firebase(p) => Some("Firebase"),
        _ => None,
    }
}

fn owner_widgets(g: &crate::export::codegen::Gen, kinds: &[Kind]) -> Vec<u64> {
    let mut v = vec![];
    if let Some(root) = g.root() {
        root.walk(&mut |n| if kinds.contains(&n.kind) { v.push(n.id) });
    }
    v
}

fn node<'a>(p: &'a Project, id: &str) -> Option<&'a Node> {
    id.trim().parse::<u64>().ok().and_then(|id| crate::studio::find_node(p, id))
}

pub fn calls(p: &Project) -> Vec<ActionCall> {
    let mut v = vec![];
    let mut visit = |list: &[Action]| crate::action::walk(list, &mut |a| if let Action::Do(c) = a { if !c.disabled { v.push(c.clone()); } });
    for page in &p.pages {
        visit(&page.on_load);
        visit(&page.on_dispose);
        page.root.walk(&mut |n| n.flows.iter().for_each(|f| visit(&f.actions)));
        for slot in page.slots() {
            slot.walk(&mut |n| n.flows.iter().for_each(|f| visit(&f.actions)));
        }
    }
    for component in &p.components {
        visit(&component.root.inspector.component_on_init);
        visit(&component.root.inspector.component_on_dispose);
        component.root.walk(&mut |n| n.flows.iter().for_each(|f| visit(&f.actions)));
    }
    for block in &p.action_blocks {
        visit(&block.actions);
    }
    v
}

pub fn uses(p: &Project, kinds: &[&str]) -> bool {
    calls(p).iter().any(|c| kinds.contains(&c.kind.as_str()) && writes_code(c, p))
}

fn writes_code(c: &ActionCall, p: &Project) -> bool {
    if !KINDS.contains(&c.kind.as_str()) || matches!(c.kind.as_str(), "clear_text_fields" | "set_form_field" | "reset_form_fields" | "multiselect") {
        return true;
    }
    dart_lines(c, &crate::export::codegen::Gen::new(p), "output").is_none_or(|lines| !lines.is_empty())
}

pub fn uses_records(p: &Project) -> bool {
    firebase(p) && (uses(p, &["create_document", "update_document", "delete_document", "read_document", "query_collection"]) || uses(p, &["group_chat"])
        || p.collections.iter().any(|c| {
            let class = record_class(&c.name);
            p.custom_code.iter().any(|f| !f.exclude && f.source.match_indices(&class).any(|(i, _)| !f.source[..i].ends_with(|ch: char| ch.is_ascii_alphanumeric() || ch == '_')
                && !f.source[i + class.len()..].starts_with(|ch: char| ch.is_ascii_alphanumeric() || ch == '_')))
        }))
}
pub fn uses_auth(p: &Project) -> bool {
    auth_type(p) == Some("Appwrite") || (auth_type(p).is_some() && (uses(p, AUTH) || uses(p, &["group_chat", "onesignal"])))
}
pub fn uses_media(p: &Project) -> bool {
    uses(p, &["upload_save_media", "clear_uploaded_data"])
}
pub fn media_to_firebase(p: &Project) -> bool {
    (firebase_auth(p) || crate::run::local_backend::firebase(p)) && firebase(p)
}
/// Upload/Save Media envoie les fichiers dans Supabase Storage.
pub fn supabase_uploads(p: &Project) -> bool {
    !media_to_firebase(p) && supabase(p) && !crate::setting::integration::appwrite::auth(p)
}
pub fn uploads_exported(p: &Project) -> bool {
    media_to_firebase(p) || supabase(p) || appwrite(p)
}
/// Upload/Save Media sends the files to the Appwrite bucket (Firebase first, then Supabase unless Appwrite signs in).
pub fn uploads_to_appwrite(p: &Project) -> bool {
    appwrite(p) && !media_to_firebase(p) && !(supabase(p) && !crate::setting::integration::appwrite::auth(p))
}
/// The SQLite actions write code only when SQLite is switched on (Settings › Backend › SQLite).
pub fn uses_sqlite(p: &Project) -> bool {
    crate::setting::integration::sqlite::exported(p) && uses(p, &["sqlite_query", "sqlite_run_query"])
}
pub fn uses_cloud_calls(p: &Project) -> bool {
    firebase(p) && uses(p, &["stripe_payment", "braintree", "razorpay", "onesignal", "ai_agent", "image_gen", "video_gen", "text_to_speech", "speech_to_text"])
}
pub fn uses_text_scale(p: &Project) -> bool {
    uses(p, &["update_text_scaling"])
}

pub fn targets(p: &Project, kinds: &[&str]) -> BTreeSet<u64> {
    let mut v = BTreeSet::new();
    for c in calls(p).into_iter().filter(|c| kinds.contains(&c.kind.as_str())) {
        if let Ok(id) = c.get("widget").trim().parse::<u64>() {
            v.insert(id);
        }
        if (c.kind == "clear_text_fields" && c.get("widget").trim().is_empty()) || c.kind == "reset_form_fields" {
            v.insert(0);
        }
    }
    v
}

pub fn text_field_is_reset(p: &Project, id: u64) -> bool {
    let t = targets(p, &["clear_text_fields", "set_form_field", "reset_form_fields"]);
    t.contains(&id) || t.contains(&0)
}

pub mod dart;
pub use dart::*;

pub mod code;
pub use code::*;

pub mod files;
pub use files::*;

pub fn uses_table(p: &Project, name: &str) -> bool {
    supabase(p) && calls(p).iter().any(|c| matches!(c.kind.as_str(), "insert_row" | "update_row" | "delete_row" | "query_rows") && c.get("table").trim() == name)
}

pub fn uses_appwrite_table(p: &Project, name: &str) -> bool {
    appwrite(p) && calls(p).iter().any(|c| c.kind.starts_with("appwrite_") && c.get("collection").trim() == name)
}

pub fn appwrite_tables(p: &Project) -> Vec<String> {
    let mut names: Vec<String> = calls(p).into_iter().filter(|c| c.kind.starts_with("appwrite_")).map(|c| c.get("collection").trim().to_string()).filter(|name| !name.is_empty()).collect();
    names.sort();
    names.dedup();
    names
}

pub fn appwrite(p: &Project) -> bool {
    crate::setting::integration::appwrite::active(p)
}

pub fn appwrite_collection<'a>(p: &'a Project, name: &str) -> Option<&'a DataType> {
    p.data_types.iter().find(|t| t.folder == "Appwrite" && t.name == name.trim() && !name.trim().is_empty())
}

/// A document ID: typed text, or a bound value (`{{…}}`) read at run time.
pub fn appwrite_id(c: &ActionCall, key: &str, p: &Project) -> String {
    crate::editor::code::custom::value_dart(c.get(key).trim(), &param("id", "String", false), p)
}

fn appwrite_value(schema: Option<&DataType>, field: &str, value: &str, list: bool, p: &Project) -> String {
    match schema.and_then(|t| t.fields.iter().find(|f| f.name == field)) {
        Some(f) if f.ty != VarType::DocumentReference => field_value(value, f.ty, list && f.is_list, p),
        Some(_) => crate::editor::code::custom::value_dart(value, &Parameter { name: "v".into(), ty: "dynamic".into(), is_list: false, nullable: false }, p),
        None => field_value(value, VarType::String, false, p),
    }
}

pub fn appwrite_entries(c: &ActionCall, p: &Project) -> Vec<(String, String)> {
    let schema = appwrite_collection(p, c.get("collection"));
    field_lines(c.get("fields")).into_iter().map(|(k, v)| {
        let dart = appwrite_value(schema, &k, &v, true, p);
        (dart_str(&k), dart)
    }).collect()
}

pub fn appwrite_data(c: &ActionCall, p: &Project) -> String {
    format!("{{{}}}", appwrite_entries(c, p).into_iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join(", "))
}

/// The filter operators of Appwrite Query Collection, as written in a filter line, with their Appwrite query.
pub const APPWRITE_OPERATORS: [(&str, &str); 13] = [
    ("=", "equal"), ("!=", "notEqual"), (">", "greaterThan"), (">=", "greaterThanEqual"), ("<", "lessThan"), ("<=", "lessThanEqual"),
    ("contains", "contains"), ("not contains", "notContains"), ("starts with", "startsWith"), ("ends with", "endsWith"),
    ("search", "search"), ("is null", "isNull"), ("is not null", "isNotNull"),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppwriteFilter { pub field: String, pub op: &'static str, pub value: String }

impl AppwriteFilter {
    pub fn line(&self) -> String {
        if self.op.starts_with("is ") { format!("{} {}", self.field, self.op) } else { format!("{} {} {}", self.field, self.op, self.value).trim_end().to_string() }
    }
    pub fn method(&self) -> &'static str { APPWRITE_OPERATORS.iter().find(|(o, _)| *o == self.op).map(|(_, m)| *m).unwrap_or("equal") }
}

/// Reads one filter line: `field operator value`, spaces around symbols optional (`done=true`), word operators in
/// any case (`title starts with Mi`), the value optionally quoted. `None` when the line can't be read.
pub fn parse_appwrite_filter(line: &str) -> Option<AppwriteFilter> {
    let line = line.trim();
    let end = line.find(|c: char| c.is_whitespace() || "=!<>".contains(c)).unwrap_or(line.len());
    let field = line[..end].trim();
    if field.is_empty() || field.starts_with('{') { return None; }
    let rest = line[end..].trim_start();
    let lower = rest.to_ascii_lowercase();
    let symbol = ["!=", ">=", "<=", "==", "=", ">", "<"].into_iter().find(|o| rest.starts_with(o));
    let (op, after): (&'static str, &str) = if let Some(o) = symbol {
        (if o == "==" { "=" } else { APPWRITE_OPERATORS.iter().find(|(x, _)| *x == o).map(|(x, _)| *x)? }, &rest[o.len()..])
    } else {
        let mut words: Vec<&'static str> = APPWRITE_OPERATORS.iter().map(|(o, _)| *o).filter(|o| o.chars().next().is_some_and(|c| c.is_ascii_alphabetic())).collect();
        words.sort_by_key(|o| std::cmp::Reverse(o.len()));
        let o = words.into_iter().find(|o| lower.starts_with(o) && lower[o.len()..].chars().next().is_none_or(char::is_whitespace))?;
        (o, &rest[o.len()..])
    };
    let mut value = after.trim();
    if op.starts_with("is ") && !value.is_empty() { return None; }
    if value.len() >= 2 && ((value.starts_with('\'') && value.ends_with('\'')) || (value.starts_with('"') && value.ends_with('"'))) { value = &value[1..value.len() - 1]; }
    Some(AppwriteFilter { field: field.to_string(), op, value: value.to_string() })
}

/// The filter lines that can't be read (1-based line numbers), blank lines aside.
pub fn appwrite_unreadable_filters(c: &ActionCall) -> Vec<usize> {
    c.get("filter").lines().enumerate().filter(|(_, l)| !l.trim().is_empty() && parse_appwrite_filter(l).is_none()).map(|(i, _)| i + 1).collect()
}

pub fn appwrite_queries(c: &ActionCall, p: &Project) -> Vec<String> {
    let schema = appwrite_collection(p, c.get("collection"));
    c.get("filter").lines().filter_map(parse_appwrite_filter).map(|f| {
        if f.op.starts_with("is ") { return format!("AppwriteFilters.{}({})", f.method(), dart_str(&f.field)); }
        let value = if matches!(f.op, "starts with" | "ends with" | "search") { field_value(&f.value, VarType::String, false, p) } else { appwrite_value(schema, &f.field, &f.value, false, p) };
        format!("AppwriteFilters.{}({}, {value})", f.method(), dart_str(&f.field))
    }).collect()
}

pub const SUPABASE_TABLE: &str = r#"
abstract class SupabaseTable {
  SupabaseTable(this.tableName);
  final String tableName;

  Future<Map<String, dynamic>> insert(Map<String, dynamic> data) async {
    final rows = await SupaFlow.client.from(tableName).insert(data).select();
    return Map<String, dynamic>.from(rows.first);
  }

  Future<List<Map<String, dynamic>>> update({
    required Map<String, dynamic> data,
    required PostgrestFilterBuilder Function(PostgrestFilterBuilder) matchingRows,
    bool returnRows = false,
  }) async {
    final update = matchingRows(SupaFlow.client.from(tableName).update(data));
    if (!returnRows) {
      await update;
      return [];
    }
    return List<Map<String, dynamic>>.from(await update.select());
  }

  Future<List<Map<String, dynamic>>> delete({
    required PostgrestFilterBuilder Function(PostgrestFilterBuilder) matchingRows,
    bool returnRows = false,
  }) async {
    final delete = matchingRows(SupaFlow.client.from(tableName).delete());
    if (!returnRows) {
      await delete;
      return [];
    }
    return List<Map<String, dynamic>>.from(await delete.select());
  }

  Future<List<Map<String, dynamic>>> queryRows({
    required PostgrestTransformBuilder Function(PostgrestFilterBuilder) queryFn,
    int? limit,
  }) async {
    final query = queryFn(SupaFlow.client.from(tableName).select());
    return List<Map<String, dynamic>>.from(await (limit != null ? query.limit(limit) : query));
  }
}

extension NullSafePostgrestFilters on PostgrestFilterBuilder {
  PostgrestFilterBuilder eqOrNull(String column, dynamic value) => value != null ? eq(column, value) : this;
  PostgrestFilterBuilder neqOrNull(String column, dynamic value) => value != null ? neq(column, value) : this;
  PostgrestFilterBuilder ltOrNull(String column, dynamic value) => value != null ? lt(column, value) : this;
  PostgrestFilterBuilder lteOrNull(String column, dynamic value) => value != null ? lte(column, value) : this;
  PostgrestFilterBuilder gtOrNull(String column, dynamic value) => value != null ? gt(column, value) : this;
  PostgrestFilterBuilder gteOrNull(String column, dynamic value) => value != null ? gte(column, value) : this;
}
"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PushExportMode {
    FirebaseFull,
    FirebaseFcmOnly,
    Supabase,
    Appwrite,
}

pub fn push_export_mode(p: &Project) -> Option<PushExportMode> {
    use crate::setting::app_setting::push;
    if push::enabled(p) {
        match push::backend(p) {
            "Firebase" => (firebase(p) && firebase_auth(p)).then_some(PushExportMode::FirebaseFull),
            "Firebase FCM Only" => firebase(p).then_some(PushExportMode::FirebaseFcmOnly),
            "Supabase" => supabase(p).then_some(PushExportMode::Supabase),
            "Appwrite" => appwrite(p).then_some(PushExportMode::Appwrite),
            _ => None,
        }
    } else if push::supabase_push_active(p) && supabase(p) {
        Some(PushExportMode::Supabase)
    } else if push::appwrite_push_active(p) && appwrite(p) {
        Some(PushExportMode::Appwrite)
    } else {
        None
    }
}

pub fn exports_push_util(p: &Project) -> bool {
    let Some(mode) = push_export_mode(p) else { return false };
    let used = uses(p, PUSH_ACTIONS);
    let auto = crate::setting::app_setting::push::enabled(p)
        && crate::setting::app_setting::push::active_backend_ready(p);
    match mode {
        PushExportMode::FirebaseFull | PushExportMode::FirebaseFcmOnly => firebase(p) && (used || auto),
        PushExportMode::Supabase => supabase(p) && (used || auto),
        PushExportMode::Appwrite => appwrite(p) && (used || auto),
    }
}

pub fn exports_firebase_push_functions(p: &Project) -> bool {
    push_export_mode(p) == Some(PushExportMode::FirebaseFull)
        && firebase(p)
        && (uses(p, PUSH_ACTIONS) || crate::setting::app_setting::push::active_backend_ready(p))
}

pub fn push_users_collection(p: &Project) -> Option<String> {
    (push_export_mode(p) == Some(PushExportMode::FirebaseFull)
        && (uses(p, PUSH_ACTIONS) || crate::setting::app_setting::push::active_backend_ready(p))
        && !crate::run::local_backend::firebase(p))
    .then(|| setting::auth::USERS_COLLECTION.str(p).trim().to_string())
}

pub fn push_auto_register(p: &Project) -> bool {
    use crate::setting::app_setting::push;
    if !push::enabled(p) || crate::run::local_backend::firebase(p) {
        return false;
    }
    match push::backend(p) {
        "Supabase" => {
            crate::setting::integration::supabase::page::ready(p)
                && setting::auth::ENABLED.on(p)
                && setting::auth::TYPE.str(p) == "Supabase"
        }
        "Appwrite" => {
            crate::setting::integration::appwrite::active(p)
                && crate::setting::integration::appwrite::auth(p)
        }
        "Firebase FCM Only" => crate::setting::project_setup::firebase::export::ready(p),
        _ => false,
    }
}

pub fn is_walkthrough_target(p: &Project, id: u64) -> bool {
    uses(p, &["walkthrough"]) && crate::setting::visual::tours(p).iter().any(|t| t.steps.iter().any(|s| s.target == id))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Project {
        let mut p = crate::action::online::sample_project();
        if let Some(page) = p.pages.iter_mut().find(|pg| pg.id == 9500) {
            let call = |kind: &str, params: &[(&str, &str)], output: Option<&str>| {
                let mut c = crate::action::new_call(crate::action::def(kind).unwrap());
                for (k, v) in params {
                    c.params.insert((*k).into(), (*v).into());
                }
                if let Some(o) = output {
                    c.output = o.into();
                }
                Action::Do(c)
            };
            let mut b = Node::new(Kind::Button);
            b.id = 9509;
            *b.props.text_mut() = "Push".into();
            b.flows.push(ActionFlow {
                trigger: Trigger::OnTap,
                actions: vec![
                    call("register_push_token", &[("topic", "news"), ("ask_permission", "true")], Some("pushToken")),
                    call("unregister_push_token", &[], None),
                    call("subscribe_push_topic", &[("topic", "news")], None),
                    call("unsubscribe_push_topic", &[("topic", "news")], None),
                    call("cancel_scheduled_push", &[("notification_id", "notif_1")], None),
                ],
            });
            page.root.children.push(b);
        }
        p
    }

    fn page_calls(p: &Project) -> Vec<(ActionCall, u64)> {
        let mut v = vec![];
        for page in &p.pages {
            page.root.walk(&mut |n| for f in &n.flows {
                crate::action::walk(&f.actions, &mut |a| if let Action::Do(c) = a { v.push((c.clone(), page.id)); });
            });
        }
        v
    }

    fn lines_on(p: &Project, c: &ActionCall, page: u64) -> String {
        let file = crate::export::codegen::page_file(p, p.page(page).unwrap()).text;
        let _ = file;
        crate::action::dart_lines(c, &crate::export::codegen::Gen::new(p)).join("\n")
    }

    #[test]
    fn every_catalogue_action_exports_code() {
        let p = sample();
        let calls = page_calls(&p);
        for kind in KINDS.iter().chain(crate::action::online::KINDS) {
            let (c, page) = calls.iter().find(|(c, _)| c.kind == *kind).unwrap_or_else(|| panic!("{kind} isn't in the sample"));
            let code = crate::action::dart_lines(c, &crate::export::codegen::Gen::new(&p)).join("\n");
            let page_code = crate::export::codegen::page_file(&p, p.page(*page).unwrap()).text;
            assert!(!code.trim().is_empty() || page_code.contains("ffFormValues") || matches!(*kind, "clear_text_fields" | "set_form_field" | "reset_form_fields" | "multiselect"), "{kind} writes nothing");
            assert!(!code.lines().any(|l| l.trim_start().starts_with("//") && !l.contains("Add the subscription") && !l.contains("in API Manager")), "{kind}: {code}");
        }
        let source = include_str!("../mod.rs");
        assert!(!source.contains("needs its online service set up"), "the comment fallback is back");
        let actions_page = crate::export::codegen::page_file(&p, p.page(9500).unwrap()).text;
        for expected in ["_values['9401'] = ''; _values['9401#']", "_values['9402'] = <String>['One', 'Two'];", "ValueKey('9401-${_values['9401#'] ?? 0}')", "animateTab('9403', 1);", "key: tabKey('9403')", "mapId: '9404'", "KeyedSubtree(key: walkthroughKey('9501'), child:", ":${backendRefreshes['9405'] ?? 0}'"] {
            assert!(actions_page.contains(expected), "{expected} missing");
        }
    }

    #[test]
    fn backend_actions_are_the_originals_calls() {
        let p = sample();
        let calls = page_calls(&p);
        let code = |kind: &str| { let (c, page) = calls.iter().find(|(c, _)| c.kind == kind).unwrap(); lines_on(&p, c, *page) };
        assert_eq!(code("create_document"), "var createdItemReference = ItemsRecord.collection.doc();\nawait createdItemReference.set(createItemsRecordData(name: 'Apple', count: 3, owner: currentOwner,));\nfinal createdItem = ItemsRecord.getDocumentFromData(createItemsRecordData(name: 'Apple', count: 3, owner: currentOwner,), createdItemReference);");
        assert_eq!(code("delete_document"), "await FirebaseFirestore.instance.doc('items/old').delete();");
        assert_eq!(code("insert_row"), "final insertedRow = await NotesTable().insert({'title': 'Hello'});");
        assert_eq!(code("appwrite_create_document"), "final createdAppwriteDocument = await AppwriteNotesTable().insert({'title': 'Hello', 'done': false});");
        assert_eq!(code("appwrite_read_document"), "final readAppwriteDocument = await AppwriteNotesTable().read('1');");
        assert_eq!(code("appwrite_update_document"), "await AppwriteNotesTable().update('1', {'title': 'Hi'});");
        assert_eq!(code("appwrite_delete_document"), "await AppwriteNotesTable().delete('2');");
        assert_eq!(code("appwrite_query_collection"), "final appwriteRows = await AppwriteNotesTable().queryRows(queries: [AppwriteFilters.equal('done', true)], limit: 5);");
        assert_eq!(code("appwrite_upload_file"), "final appwriteFileUrl = await AppwriteBackend.uploadFile('/tmp/avatar.png');");
        assert_eq!(code("update_row"), "await NotesTable().update(data: {'title': 'Hi'}, matchingRows: (rows) => rows.eqOrNull('id', 1),);");
        assert_eq!(code("query_rows"), "final rows = await NotesTable().queryRows(queryFn: (q) => q.gtOrNull('id', 0), limit: 5,);");
        assert!(code("simple_search").starts_with("final searchResults = TextSearch(AppState.instance.tags.map((str) => TextSearchItem.fromTerms(str, [str])).toList(),).search('re')"));
        assert_eq!(code("login"), "{\nfinal user = await authManager.signInWithEmail(context, 'ada@example.com', 'secret',);\nif (user == null) { return; }\ncontext.goNamed(HomePage.routeName);\n}");
        let files = crate::export::codegen::all_files(&p);
        let backend = files.iter().find(|f| f.path == "lib/backend/backend.dart").unwrap();
        assert!(backend.text.contains("class ItemsRecord {") && backend.text.contains("Map<String, dynamic> createItemsRecordData({"));
        let supabase = files.iter().find(|f| f.path == "lib/backend/supabase/supabase.dart").unwrap();
        assert!(supabase.text.contains("class NotesTable extends SupabaseTable {") && supabase.text.contains("abstract class SupabaseTable {"));
        assert!(files.iter().any(|f| f.path == "functions/index.js" && f.text.contains("require('./stripe.js')")));
        let package = files.iter().find(|f| f.path == "functions/package.json").unwrap();
        assert!(package.text.contains("\"stripe\"") && package.text.contains("\"braintree\""));
        let deps = crate::setting::project_setup::dependency::model::detected_dependencies(&p);
        for (name, version) in [("cloud_firestore", "6.10.2"), ("text_search", "1.0.1"), ("purchases_flutter", "10.2.3"), ("image_picker", "1.1.2")] {
            assert!(deps.iter().any(|d| d.name == name && d.version == version), "{name} {version}");
        }
    }

    #[test]
    fn appwrite_auth_uploads_the_selected_media_to_its_bucket() {
        let mut p = Project::blank("Appwrite media");
        setting::appwrite::ENABLED.set(&mut p, true);
        setting::appwrite::ENDPOINT.set(&mut p, "https://appwrite.example.com/v1");
        setting::appwrite::PROJECT_ID.set(&mut p, "demo");
        setting::appwrite::BUCKET.set(&mut p, "avatars");
        setting::auth::ENABLED.set(&mut p, true);
        setting::auth::TYPE.set(&mut p, "Appwrite");
        let mut c = crate::action::new_call(crate::action::def("upload_save_media").unwrap());
        c.output = "photo".into();
        let code = crate::action::dart_lines(&c, &crate::export::codegen::Gen::new(&p)).join("\n");
        assert!(code.contains("AppwriteBackend.uploadBytes(m.bytes, m.storagePath.split('/').last)"), "{code}");
        assert!(!code.contains("uploadData("), "{code}");
        let backend = crate::export::codegen::all_files(&p).into_iter().find(|f| f.path == "lib/backend/appwrite/appwrite.dart").unwrap();
        assert!(backend.text.contains("defaultValue: 'avatars'") && backend.text.contains("Future<String> uploadBytes"), "{}", backend.text);
    }

    #[test]
    fn without_their_service_the_actions_say_so() {
        let mut p = sample();
        for key in [&setting::firebase::PROJECT_ID, setting::supabase::ENABLED.key(), setting::auth::ENABLED.key(), setting::algolia::ENABLED.key(), setting::stripe::ENABLED.key(), setting::onesignal::ENABLED.key(), setting::revenuecat::ENABLED.key(), setting::admob::ENABLED.key(), setting::gemini::ENABLED.key(), &setting::gemini::API_KEY, &setting::gemini::ANDROID_KEY, &setting::gemini::IOS_KEY, setting::push::ENABLED.key(), setting::sqlite::ENABLED.key(), setting::braintree::ENABLED.key(), setting::razorpay::ENABLED.key(), setting::appwrite::ENABLED.key()] {
            key.clear(&mut p);
        }
        let calls = page_calls(&p);
        for (c, _) in calls.iter().filter(|(c, _)| ["create_document", "insert_row", "login", "algolia_search", "stripe_payment", "onesignal", "revenuecat", "fullrevenue_present_paywall", "fullrevenue_present_paywall_if_needed", "fullrevenue_present_onboarding", "fullrevenue_resolve_deep_link", "fullrevenue_create_deep_link", "admob", "gemini", "trigger_push_notification", "register_push_token", "unregister_push_token", "subscribe_push_topic", "unsubscribe_push_topic", "cancel_scheduled_push", "sqlite_query", "sqlite_run_query", "braintree", "razorpay", "ai_agent", "upload_save_media", "firebase_analytics", "firebase_remote_config_fetch", "supabase_signed_url", "appwrite_create_document", "appwrite_read_document", "appwrite_update_document", "appwrite_delete_document", "appwrite_query_collection", "appwrite_upload_file", "appwrite_delete_file", "appwrite_function_call"].contains(&c.kind.as_str())) {
            assert!(!problems(c, &p).is_empty(), "{} has no error", c.kind);
            assert!(crate::action::dart_lines(c, &crate::export::codegen::Gen::new(&p)).is_empty(), "{} writes code", c.kind);
        }
        let login = calls.iter().find(|(c, _)| c.kind == "login").unwrap();
        assert_eq!(problems(&login.0, &p), vec!["Login cannot be used because authentication is not enabled.".to_string()]);
    }

    #[test]
    fn appwrite_auth_does_not_pull_supabase_flutter() {
        let mut p = Project::blank("Appwrite auth");
        setting::appwrite::ENABLED.set(&mut p, true);
        setting::appwrite::ENDPOINT.set(&mut p, "https://appwrite.example.com/v1");
        setting::appwrite::PROJECT_ID.set(&mut p, "demo");
        setting::auth::ENABLED.set(&mut p, true);
        setting::auth::TYPE.set(&mut p, "Appwrite");
        let pkgs = packages(&p);
        assert!(!pkgs.iter().any(|(name, _, _)| *name == "supabase_flutter"), "{pkgs:?}");
        let deps = crate::setting::project_setup::dependency::model::detected_dependencies(&p);
        assert!(!deps.iter().any(|d| d.name == "supabase_flutter"), "{deps:?}");
        assert!(deps.iter().any(|d| d.name == "appwrite"), "{deps:?}");
    }

    #[test]
    fn appwrite_functions_delete_file_and_order_export_valid_dart() {
        let mut p = Project::blank("Appwrite extras");
        setting::appwrite::ENABLED.set(&mut p, true);
        setting::appwrite::ENDPOINT.set(&mut p, "https://appwrite.example.com/v1");
        setting::appwrite::PROJECT_ID.set(&mut p, "demo");
        setting::appwrite::BUCKET.set(&mut p, "media");
        p.data_types.push(DataType { name: "todos".into(), fields: vec![Variable::new("title", VarType::String, ""), Variable::new("priority", VarType::Integer, "0")], folder: "Appwrite".into() });
        let g = crate::export::codegen::Gen::new(&p);

        let mut func = crate::action::new_call(crate::action::def("appwrite_function_call").unwrap());
        func.params.insert("function_id".into(), "send-email".into());
        func.params.insert("body".into(), r#"{"to":"a@b.com"}"#.into());
        func.params.insert("async".into(), "true".into());
        func.output = "res".into();
        assert_eq!(crate::action::dart_lines(&func, &g).join("\n"), "final res = await AppwriteBackend.executeFunction('send-email', body: '{\"to\":\"a@b.com\"}', xasync: true);");

        let mut del_id = crate::action::new_call(crate::action::def("appwrite_delete_file").unwrap());
        del_id.params.insert("file_id".into(), "file-42".into());
        del_id.params.insert("bucket".into(), "avatars".into());
        assert_eq!(crate::action::dart_lines(&del_id, &g).join("\n"), "await AppwriteBackend.deleteFile('file-42', bucketId: 'avatars');");

        let mut del_url = crate::action::new_call(crate::action::def("appwrite_delete_file").unwrap());
        del_url.params.insert("file_id".into(), "https://appwrite.example.com/v1/storage/buckets/media/files/f1/view?project=demo".into());
        assert_eq!(crate::action::dart_lines(&del_url, &g).join("\n"), "await AppwriteBackend.deleteFileByUrl('https://appwrite.example.com/v1/storage/buckets/media/files/f1/view?project=demo');");

        let mut del_data = crate::action::new_call(crate::action::def("delete_data").unwrap());
        del_data.params.insert("destination".into(), "Appwrite Storage".into());
        del_data.params.insert("url".into(), "{{fileUrl}}".into());
        assert_eq!(crate::action::dart_lines(&del_data, &g).join("\n"), "await AppwriteBackend.deleteFileByUrl(fileUrl);");

        let mut query = crate::action::new_call(crate::action::def("appwrite_query_collection").unwrap());
        query.params.insert("collection".into(), "todos".into());
        query.params.insert("order".into(), "priority desc, title asc".into());
        query.output = "rows".into();
        assert_eq!(crate::action::dart_lines(&query, &g).join("\n"), "final rows = await TodosTable().queryRows(queries: [AppwriteFilters.orderDesc('priority'), AppwriteFilters.orderAsc('title')]);");

        p.pages[0].on_load.push(Action::Do(del_data));
        assert!(crate::setting::integration::appwrite::uses(&p));
        let backend = crate::export::codegen::all_files(&p).into_iter().find(|f| f.path == crate::setting::integration::appwrite::BACKEND_FILE).unwrap();
        for want in ["static Functions get functions => Functions(client);", "static Future<String> executeFunction(", "static Future<void> deleteFile(", "static Future<void> deleteFileByUrl("] {
            assert!(backend.text.contains(want), "{want} missing");
        }
    }

    #[test]
    fn supabase_auth_resend_storage_sign_url_and_query_enhancements() {
        let mut p = Project::blank("Supabase extras");
        setting::supabase::ENABLED.set(&mut p, true);
        setting::supabase::URL.set(&mut p, "https://example.supabase.co");
        setting::supabase::ANON_KEY.set(&mut p, "anon");
        setting::supabase::BUCKET.set(&mut p, "docs");
        setting::auth::ENABLED.set(&mut p, true);
        setting::auth::TYPE.set(&mut p, "Supabase");
        p.data_types.push(DataType {
            name: "items".into(),
            fields: vec![
                Variable::new("id", VarType::Integer, ""),
                Variable::new("title", VarType::String, ""),
                Variable::new("deleted_at", VarType::String, ""),
                Variable { is_list: true, ..Variable::new("tags", VarType::String, "") },
            ],
            folder: "Supabase".into(),
        });
        // Auth verification email calls _auth.resend
        let verify = crate::action::new_call(crate::action::def("send_email_verification").unwrap());
        p.pages[0].on_load.push(Action::Do(verify));
        let auth_file = export_files(&p).into_iter().find(|f| f.path == "lib/auth/auth_util.dart").unwrap();
        assert!(auth_file.text.contains("await _auth.resend(type: OtpType.signup, email: email, emailRedirectTo: SupaFlow.authRedirect);"), "{}", auth_file.text);

        let g = crate::export::codegen::Gen::new(&p);

        // pathFromPublicUrl handles /object/sign/ and /object/authenticated/ and strips query strings
        assert!(crate::action::online::SUPABASE_STORAGE.contains("'/object/sign/'") && crate::action::online::SUPABASE_STORAGE.contains("'/object/authenticated/'") && crate::action::online::SUPABASE_STORAGE.contains("split('?').first"));

        // supabase_signed_url
        let mut signed = crate::action::new_call(crate::action::def("supabase_signed_url").unwrap());
        signed.params.insert("bucket".into(), "private".into());
        signed.params.insert("path".into(), "a/b.pdf".into());
        signed.params.insert("expires_in".into(), "120".into());
        signed.output = "url".into();
        assert_eq!(crate::action::dart_lines(&signed, &g).join("\n"), "final url = await SupaFlow.signedUrl('a/b.pdf', expiresIn: 120, bucket: 'private');");

        // query_rows with operators, order, and single
        let mut q = crate::action::new_call(crate::action::def("query_rows").unwrap());
        q.params.insert("table".into(), "items".into());
        q.params.insert("filter".into(), "title ilike %milk%\nid in 1, 2\ntags contains dairy\ndeleted_at is null".into());
        q.params.insert("order".into(), "id desc".into());
        q.params.insert("single".into(), "true".into());
        q.output = "row".into();
        let code = crate::action::dart_lines(&q, &g).join("\n");
        assert!(code.contains(".ilike('title', '%milk%').inFilter('id', [1, 2]).contains('tags', ['dairy']).isFilter('deleted_at', null).order('id', ascending: false)"), "{code}");
        assert!(code.contains("final row = rowList.isEmpty ? null : rowList.first;"), "{code}");

        // update_row & delete_row with output bind returnRows: true
        let mut upd = crate::action::new_call(crate::action::def("update_row").unwrap());
        upd.params.insert("table".into(), "items".into());
        upd.params.insert("filter".into(), "deleted_at is not null".into());
        upd.params.insert("fields".into(), "title: Restored".into());
        upd.output = "updated".into();
        assert_eq!(crate::action::dart_lines(&upd, &g).join("\n"), "final updated = await ItemsTable().update(data: {'title': 'Restored'}, matchingRows: (rows) => rows.not('deleted_at', 'is', null), returnRows: true,);");

        let mut del = crate::action::new_call(crate::action::def("delete_row").unwrap());
        del.params.insert("table".into(), "items".into());
        del.params.insert("filter".into(), "id = 7".into());
        del.output = "deleted".into();
        assert_eq!(crate::action::dart_lines(&del, &g).join("\n"), "final deleted = await ItemsTable().delete(matchingRows: (rows) => rows.eqOrNull('id', 7), returnRows: true,);");

        // Providers include GitHub, Phone, Anonymous
        let names: Vec<&str> = crate::setting::app_setting::auth::SUPABASE_PROVIDERS.iter().map(|x| x.name).collect();
        for want in ["GitHub", "Phone", "Anonymous"] {
            assert!(names.contains(&want), "{names:?}");
        }
    }

    #[test]
    fn firebase_remote_config_query_operators_push_and_sqlite_bindings() {
        let mut p = Project::blank("Firebase and SQLite");
        crate::setting::project_setup::firebase::export::connect_for_tests(&mut p, "demo-proj");
        setting::auth::ENABLED.set(&mut p, true);
        setting::auth::TYPE.set(&mut p, "Firebase Auth");
        setting::auth::USERS_COLLECTION.set(&mut p, "users");
        setting::push::ENABLED.set(&mut p, true);
        setting::sqlite::ENABLED.set(&mut p, true);
        p.collections.push(DataType {
            name: "posts".into(),
            fields: vec![
                Variable::new("status", VarType::String, ""),
                Variable::new("score", VarType::Integer, "0"),
                Variable::new("archived_at", VarType::String, ""),
                Variable { is_list: true, ..Variable::new("tags", VarType::String, "") },
            ],
            folder: String::new(),
        });
        p.app_state.push(Variable::new("minScore", VarType::Integer, "5"));

        // firebase_remote_config_fetch
        let mut rc = crate::action::new_call(crate::action::def("firebase_remote_config_fetch").unwrap());
        rc.output = "updated".into();
        p.pages[0].on_load.push(Action::Do(rc.clone()));
        let g = crate::export::codegen::Gen::new(&p);
        assert_eq!(crate::action::dart_lines(&rc, &g).join("\n"), "final updated = await FirebaseRemoteConfig.instance.fetchAndActivate();");
        assert!(packages(&p).iter().any(|(name, _, _)| *name == "firebase_remote_config"));
        assert!(widget_exports(&p).contains("package:firebase_remote_config/firebase_remote_config.dart"));

        // query_collection with new operators and order
        let mut qc = crate::action::new_call(crate::action::def("query_collection").unwrap());
        qc.params.insert("collection".into(), "posts".into());
        qc.params.insert("filter".into(), "tags array-contains news\nstatus in published, featured\narchived_at is null".into());
        qc.params.insert("order".into(), "score desc".into());
        qc.output = "posts".into();
        let qc_code = crate::action::dart_lines(&qc, &g).join("\n");
        assert!(qc_code.contains(".where('tags', arrayContains: 'news').where('status', whereIn: ['published', 'featured']).where('archived_at', isNull: true).orderBy('score', descending: true)"), "{qc_code}");

        // trigger_push_notification with users & image_url
        let mut push = crate::action::new_call(crate::action::def("trigger_push_notification").unwrap());
        push.params.insert("title".into(), "Hi".into());
        push.params.insert("message".into(), "Body".into());
        push.params.insert("users".into(), "users/u1, users/u2".into());
        push.params.insert("image_url".into(), "https://example.com/pic.png".into());
        let push_code = crate::action::dart_lines(&push, &g).join("\n");
        assert!(push_code.contains("notificationImageUrl: 'https://example.com/pic.png',") && push_code.contains("userRefs: [FirebaseFirestore.instance.doc('users/u1'), FirebaseFirestore.instance.doc('users/u2')],"), "{push_code}");

        // sqlite_query with {{var}} bindings vs plain SQL
        let mut sq = crate::action::new_call(crate::action::def("sqlite_query").unwrap());
        sq.params.insert("query".into(), "SELECT * FROM items WHERE score >= {{minScore}} AND name = '{{title}}'".into());
        sq.output = "rows".into();
        assert_eq!(crate::action::dart_lines(&sq, &g).join("\n"), "final rows = await SQLiteManager.instance.read('SELECT * FROM items WHERE score >= ? AND name = ?', [AppState.instance.minScore, title]);");

        let mut plain = crate::action::new_call(crate::action::def("sqlite_query").unwrap());
        plain.params.insert("query".into(), "SELECT * FROM items".into());
        plain.output = "rows".into();
        assert_eq!(crate::action::dart_lines(&plain, &g).join("\n"), "final rows = await SQLiteManager.instance.read('SELECT * FROM items');");

        // upload_signature on Supabase & Appwrite when Firebase is off
        let mut supa = Project::blank("Supabase sig");
        setting::supabase::ENABLED.set(&mut supa, true);
        setting::supabase::URL.set(&mut supa, "https://example.supabase.co");
        setting::supabase::ANON_KEY.set(&mut supa, "anon");
        setting::supabase::BUCKET.set(&mut supa, "media");
        let mut sig_node = Node::new(Kind::Signature);
        sig_node.id = 8801;
        supa.pages[0].root.children.push(sig_node.clone());
        let mut sig_call = crate::action::new_call(crate::action::def("upload_signature").unwrap());
        sig_call.params.insert("widget".into(), "8801".into());
        let supa_sig = crate::action::dart_lines(&sig_call, &crate::export::codegen::Gen::new(&supa)).join("\n");
        assert!(supa_sig.contains("await SupaFlow.upload(") && supa_sig.contains("await SupaFlow.fileUrl("), "{supa_sig}");

        let mut aw = Project::blank("Appwrite sig");
        setting::appwrite::ENABLED.set(&mut aw, true);
        setting::appwrite::ENDPOINT.set(&mut aw, "https://appwrite.example.com/v1");
        setting::appwrite::PROJECT_ID.set(&mut aw, "demo");
        aw.pages[0].root.children.push(sig_node);
        let aw_sig = crate::action::dart_lines(&sig_call, &crate::export::codegen::Gen::new(&aw)).join("\n");
        assert!(aw_sig.contains("await AppwriteBackend.uploadBytes("), "{aw_sig}");
    }

    #[test]
    fn multi_backend_push_actions_export_clean_dart_without_leaking_firebase() {
        let make_calls = || -> Vec<ActionCall> {
            let mk = |kind: &str, params: &[(&str, &str)], output: Option<&str>| {
                let mut c = crate::action::new_call(crate::action::def(kind).unwrap());
                for (k, v) in params {
                    c.params.insert((*k).into(), (*v).into());
                }
                if let Some(o) = output {
                    c.output = o.into();
                }
                c
            };
            vec![
                mk("trigger_push_notification", &[("title", "Hi"), ("message", "Body"), ("users", "u1, u2"), ("image_url", "https://example.com/a.png")], None),
                mk("register_push_token", &[("topic", "alerts"), ("ask_permission", "true")], Some("tok")),
                mk("unregister_push_token", &[], None),
                mk("subscribe_push_topic", &[("topic", "alerts")], None),
                mk("unsubscribe_push_topic", &[("topic", "alerts")], None),
                mk("cancel_scheduled_push", &[("notification_id", "n-42")], None),
            ]
        };

        let attach = |p: &mut Project, calls: &[ActionCall]| {
            for c in calls {
                p.pages[0].on_load.push(Action::Do(c.clone()));
            }
        };

        // 1. Firebase full backend
        let mut fb = Project::blank("FB Push");
        crate::setting::project_setup::firebase::export::connect_for_tests(&mut fb, "demo-fb");
        setting::auth::ENABLED.set(&mut fb, true);
        setting::auth::TYPE.set(&mut fb, "Firebase Auth");
        setting::auth::USERS_COLLECTION.set(&mut fb, "users");
        setting::push::ENABLED.set(&mut fb, true);
        let fb_calls = make_calls();
        attach(&mut fb, &fb_calls);
        let g = crate::export::codegen::Gen::new(&fb);
        for c in &fb_calls {
            assert!(problems(c, &fb).is_empty(), "Firebase {}: {:?}", c.kind, problems(c, &fb));
        }
        assert!(crate::action::dart_lines(&fb_calls[0], &g).join("\n").starts_with("triggerPushNotification("));
        assert_eq!(crate::action::dart_lines(&fb_calls[1], &g).join("\n"), "final tok = await AppPushService.registerDeviceToken(askPermission: true, topic: 'alerts');");
        assert_eq!(crate::action::dart_lines(&fb_calls[2], &g).join("\n"), "await AppPushService.unregisterDeviceToken();");
        assert_eq!(crate::action::dart_lines(&fb_calls[3], &g).join("\n"), "await AppPushService.subscribeToTopic('alerts');");
        assert_eq!(crate::action::dart_lines(&fb_calls[4], &g).join("\n"), "await AppPushService.unsubscribeFromTopic('alerts');");
        assert_eq!(crate::action::dart_lines(&fb_calls[5], &g).join("\n"), "await AppPushService.cancelScheduledNotification('n-42');");
        let fb_util = export_files(&fb).into_iter().find(|f| f.path == "lib/backend/push_notifications/push_notifications_util.dart").unwrap();
        assert!(fb_util.text.contains("void triggerPushNotification(") && fb_util.text.contains("class AppPushService {"));
        assert!(firebase_push_functions_js("users").contains("const kUsersCollection = 'users';"));

        // 2. Firebase FCM Only (NO Firebase Auth, NO Firestore!)
        let mut fcm = Project::blank("FCM Only");
        crate::setting::project_setup::firebase::export::connect_for_tests(&mut fcm, "demo-fcm");
        setting::push::ENABLED.set(&mut fcm, true);
        setting::push::BACKEND.set(&mut fcm, "Firebase FCM Only");
        let fcm_calls = make_calls();
        attach(&mut fcm, &fcm_calls);
        let g = crate::export::codegen::Gen::new(&fcm);
        for c in &fcm_calls {
            assert!(problems(c, &fcm).is_empty(), "FCM Only {}: {:?}", c.kind, problems(c, &fcm));
        }
        assert!(crate::action::dart_lines(&fcm_calls[0], &g).join("\n").contains("await AppPushService.triggerPushNotification("));
        let fcm_files = crate::export::codegen::all_files(&fcm);
        let fcm_util = fcm_files.iter().find(|f| f.path == "lib/backend/push_notifications/push_notifications_util.dart").unwrap();
        assert!(fcm_util.text.contains("firebase_messaging") && !fcm_util.text.contains("cloud_firestore") && !fcm_util.text.contains("firebase_auth"), "{}", fcm_util.text);
        let fcm_main = fcm_files.iter().find(|f| f.path == "lib/main.dart").unwrap();
        assert!(fcm_main.text.contains("AppPushService.initializeAutoRegistration();"), "{}", fcm_main.text);
        assert!(!fcm_files.iter().any(|f| f.path == "functions/push_notifications.js"));

        // 3. Supabase Push ONLY (ZERO Firebase imports or packages anywhere!)
        let mut sb = Project::blank("Supabase Push");
        setting::supabase::ENABLED.set(&mut sb, true);
        setting::supabase::URL.set(&mut sb, "https://example.supabase.co");
        setting::supabase::ANON_KEY.set(&mut sb, "anon");
        setting::auth::ENABLED.set(&mut sb, true);
        setting::auth::TYPE.set(&mut sb, "Supabase");
        setting::push::ENABLED.set(&mut sb, true);
        setting::push::BACKEND.set(&mut sb, "Supabase");
        let sb_calls = make_calls();
        attach(&mut sb, &sb_calls);
        let g = crate::export::codegen::Gen::new(&sb);
        for c in &sb_calls {
            assert!(problems(c, &sb).is_empty(), "Supabase {}: {:?}", c.kind, problems(c, &sb));
        }
        let sb_trig = crate::action::dart_lines(&sb_calls[0], &g).join("\n");
        assert!(sb_trig.contains("await AppPushService.triggerPushNotification(") && sb_trig.contains("userIds: <String>['u1', 'u2']") && !sb_trig.contains("FirebaseFirestore"), "{sb_trig}");
        let sb_files = crate::export::codegen::all_files(&sb);
        let sb_util = sb_files.iter().find(|f| f.path == "lib/backend/push_notifications/push_notifications_util.dart").unwrap();
        assert!(sb_util.text.contains("SupaFlow.client.from('push_tokens')") && sb_util.text.contains("send-push-notification"), "{}", sb_util.text);
        for forbidden in ["firebase_core", "firebase_messaging", "cloud_firestore", "firebase_auth", "FirebaseFirestore", "FirebaseAuth"] {
            assert!(!sb_util.text.contains(forbidden), "Supabase push util leaked {forbidden}:\n{}", sb_util.text);
        }
        let sb_pubspec = sb_files.iter().find(|f| f.path == "pubspec.yaml").unwrap();
        assert!(!sb_pubspec.text.contains("firebase_messaging") && !sb_pubspec.text.contains("firebase_core"), "{}", sb_pubspec.text);
        let sb_main = sb_files.iter().find(|f| f.path == "lib/main.dart").unwrap();
        assert!(sb_main.text.contains("AppPushService.initializeAutoRegistration();"), "{}", sb_main.text);
        assert!(widget_exports(&sb).contains("/backend/push_notifications/push_notifications_util.dart"));

        // 4. Appwrite Push ONLY (ZERO Firebase imports or packages anywhere!)
        let mut aw = Project::blank("Appwrite Push");
        setting::appwrite::ENABLED.set(&mut aw, true);
        setting::appwrite::ENDPOINT.set(&mut aw, "https://appwrite.example.com/v1");
        setting::appwrite::PROJECT_ID.set(&mut aw, "proj1");
        setting::auth::ENABLED.set(&mut aw, true);
        setting::auth::TYPE.set(&mut aw, "Appwrite");
        setting::push::ENABLED.set(&mut aw, true);
        setting::push::BACKEND.set(&mut aw, "Appwrite");
        let aw_calls = make_calls();
        attach(&mut aw, &aw_calls);
        let _g = crate::export::codegen::Gen::new(&aw);
        for c in &aw_calls {
            assert!(problems(c, &aw).is_empty(), "Appwrite {}: {:?}", c.kind, problems(c, &aw));
        }
        let aw_files = crate::export::codegen::all_files(&aw);
        let aw_util = aw_files.iter().find(|f| f.path == "lib/backend/push_notifications/push_notifications_util.dart").unwrap();
        assert!(aw_util.text.contains("createPushTarget") && aw_util.text.contains("AppwriteBackend.executeFunction"), "{}", aw_util.text);
        for forbidden in ["firebase_core", "firebase_messaging", "cloud_firestore", "firebase_auth", "FirebaseFirestore", "FirebaseAuth"] {
            assert!(!aw_util.text.contains(forbidden), "Appwrite push util leaked {forbidden}:\n{}", aw_util.text);
        }
        let aw_pubspec = aw_files.iter().find(|f| f.path == "pubspec.yaml").unwrap();
        assert!(!aw_pubspec.text.contains("firebase_messaging") && !aw_pubspec.text.contains("firebase_core"), "{}", aw_pubspec.text);
        let aw_main = aw_files.iter().find(|f| f.path == "lib/main.dart").unwrap();
        assert!(aw_main.text.contains("AppPushService.initializeAutoRegistration();"), "{}", aw_main.text);
    }
}
