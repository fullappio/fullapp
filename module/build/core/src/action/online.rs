//! The actions that call the project's own online services from the exported app (RESTE_A_FAIRE.md § 1, « Impossible
//! hors ligne »: the editor can't call them, the exported app does): Custom
//! Cloud Function Call, Supabase Edge Function Call and Supabase Rpc Call, Delete Data, the upload of Upload Signature,
//! streaming API responses (the API Call's "Streaming Response Actions") and Cancel Streaming Response Subscription,
//! Generate Current Page Link and Group Chat Action.
//!
//! The editor can't reach these services offline (its preview simulates them), but the exported app calls the
//! project's Firebase or Supabase as FlutterFlow's code does. Their Dart is the original's generators', read in its
//! object pool, where each generator's pieces follow one another in the order it loads them
//! (evidence/page-overview-deep20261111/snapshot/text/pp.txt; MECHANICS.md, "Actions calling online services"). A
//! project without the service an action needs gets a validation error, as the original gives one.

use crate::export::codegen::{camel, dart_str, pascal, CodeFile};
use crate::editor::code::custom::Parameter;
use crate::core::model::*;
use crate::editor::data::sources::SourceFile;
use crate::core::project_setting as setting;
use serde_json::Value;

/// The action kinds of this module (crate::action::CATALOG).
pub const KINDS: &[&str] = &["cloud_function_call", "supabase_edge_function_call", "supabase_rpc_call", "delete_data", "cancel_streaming_response", "generate_current_page_link", "group_chat"];

/// The source category of a project's Supabase Edge Functions (Cloud Functions tab, "Supabase Edge Functions").
pub const EDGE: &str = "Edge Functions";

/// The original's message for a project without Firebase (Settings › Firebase).
pub const FIREBASE_SETUP: &str = "In order to use Firebase in your app, you will need to enable this and setup a Firebase project. You can also do this later in the Settings page.";

/// Chat Action Type (FFChatAction_ChatActionType CREATE_GROUP_CHAT, ADD_GROUP_MEMBERS, REMOVE_GROUP_MEMBERS).
pub const CHAT_TYPES: &[&str] = &["Create Group Chat", "Add Group Members", "Remove Group Members"];
/// Delete Data's destinations: the storage the file was uploaded to.
pub const DESTINATIONS: &[&str] = &["Firebase Storage", "Supabase Storage"];
/// The API Call's own params besides its catalogue ones (crate::ai::dsl reads them as its own).
pub const API_CALL_EXTRA: &[&str] = &["call", "on_message", "on_error", "on_close", "key"];
/// Generate Current Page Link's campaign (FFDynamicLinkCampaign): param and label.
pub const CAMPAIGN: &[(&str, &str)] = &[("campaign_source", "Source"), ("campaign_medium", "Medium"), ("campaign_name", "Name"), ("campaign_term", "Term"), ("campaign_content", "Content")];

// ---------------------------------------------------------------- the services

/// Whether the project has a Firebase project (Settings › Firebase).
pub fn firebase(p: &Project) -> bool {
    !setting::firebase::PROJECT_ID.is_blank(p)
}

/// Whether the project signs in with Firebase Auth.
pub fn firebase_auth(p: &Project) -> bool {
    setting::auth::ENABLED.on(p) && setting::auth::TYPE.str(p) == "Firebase Auth"
}

/// Whether Supabase is enabled (Settings › Supabase).
pub fn supabase(p: &Project) -> bool {
    setting::supabase::ENABLED.on(p)
}

// ---------------------------------------------------------------- what the actions call

/// A Firebase Cloud Function of the project (Cloud Functions tab).
pub fn cloud_function<'a>(p: &'a Project, name: &str) -> Option<&'a SourceFile> {
    p.custom_code.iter().find(|f| f.category == "Cloud Functions" && f.name == name && !name.is_empty())
}

/// A Supabase Edge Function of the project (Cloud Functions tab, "Supabase Edge Functions").
pub fn edge_function<'a>(p: &'a Project, name: &str) -> Option<&'a SourceFile> {
    p.custom_code.iter().find(|f| f.category == EDGE && f.name == name && !name.is_empty())
}

/// A Postgres function of the synced Supabase schema: its arguments, each with whether Postgres has a default for it
/// (an argument with a default "may be left unset").
#[derive(Clone, Debug, PartialEq)]
pub struct RpcFunction {
    pub name: String,
    pub args: Vec<(Parameter, bool)>,
}

/// The Postgres functions of the schema "Get Schema" imported (Settings › Supabase): PostgREST lists each one as the
/// path `/rpc/<name>`, its arguments as the POST body's properties (Swagger 2: the `body` parameter's schema; OpenAPI 3:
/// the JSON request body), the required ones being those without a default.
pub fn rpc_functions(p: &Project) -> Vec<RpcFunction> {
    let Ok(schema) = serde_json::from_str::<Value>(setting::supabase::SCHEMA_JSON.str(p)) else { return vec![] };
    let Some(paths) = schema.get("paths").and_then(Value::as_object) else { return vec![] };
    paths
        .iter()
        .filter_map(|(path, item)| {
            let name = path.strip_prefix("/rpc/")?.trim_matches('/');
            if name.is_empty() {
                return None;
            }
            let body = item
                .pointer("/post/parameters")
                .and_then(Value::as_array)
                .and_then(|params| params.iter().find(|x| x.get("in").and_then(Value::as_str) == Some("body")))
                .and_then(|x| x.get("schema"))
                .or_else(|| item.pointer("/post/requestBody/content/application~1json/schema"));
            let required: Vec<&str> = body.and_then(|b| b.get("required")).and_then(Value::as_array).map(|r| r.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
            let args = body
                .and_then(|b| b.get("properties"))
                .and_then(Value::as_object)
                .map(|props| {
                    props
                        .iter()
                        .map(|(arg, spec)| {
                            let list = spec.get("type").and_then(Value::as_str) == Some("array");
                            let item = if list { spec.get("items").unwrap_or(spec) } else { spec };
                            let ty = match item.get("type").and_then(Value::as_str).unwrap_or("string") {
                                "integer" => "int",
                                "number" => "double",
                                "boolean" => "bool",
                                "string" => "String",
                                _ => "dynamic",
                            };
                            let has_default = !required.contains(&arg.as_str());
                            (Parameter { name: arg.clone(), ty: ty.into(), is_list: list, nullable: has_default }, has_default)
                        })
                        .collect()
                })
                .unwrap_or_default();
            Some(RpcFunction { name: name.to_string(), args })
        })
        .collect()
}

/// The project's API call of that name.
pub fn api_call<'a>(p: &'a Project, name: &str) -> Option<&'a crate::editor::data::schema::ApiCall> {
    p.api_calls.iter().find(|c| c.name == name && !name.is_empty())
}

/// An API call variable as a parameter (its value written as custom code arguments are).
pub fn api_parameter(v: &crate::editor::data::schema::ApiVariable) -> Parameter {
    let ty = match v.ty {
        VarType::Integer => "int",
        VarType::Double => "double",
        VarType::Boolean => "bool",
        VarType::String | VarType::ImagePath | VarType::VideoPath | VarType::AudioPath => "String",
        _ => "dynamic",
    };
    Parameter { name: v.name.clone(), ty: ty.into(), is_list: v.is_list, nullable: true }
}

/// The parameters an action's `arg:<name>` params give values to: those of its cloud function, edge function, Postgres
/// function or API call (None for the other actions).
pub fn arg_parameters(kind: &str, params: &std::collections::BTreeMap<String, String>, p: &Project) -> Option<(String, Vec<Parameter>)> {
    let get = |k: &str| params.get(k).map(String::as_str).unwrap_or("");
    match kind {
        "cloud_function_call" => cloud_function(p, get("name")).map(|f| (f.name.clone(), f.parameters.clone())),
        "supabase_edge_function_call" => edge_function(p, get("name")).map(|f| (f.name.clone(), f.parameters.clone())),
        "supabase_rpc_call" => rpc_functions(p).into_iter().find(|f| f.name == get("function")).map(|f| (f.name, f.args.into_iter().map(|(a, _)| a).collect())),
        "api_call" => api_call(p, get("call")).map(|c| (c.name.clone(), c.variables.iter().map(api_parameter).collect())),
        _ => None,
    }
}

/// Whether the action is one of this module's, or an API Call of a defined call (its variables, streaming).
pub fn handles(c: &ActionCall) -> bool {
    KINDS.contains(&c.kind.as_str()) || (c.kind == "api_call" && !c.get("call").is_empty())
}

// ---------------------------------------------------------------- validation

pub fn chat_problems(p: &Project) -> Vec<String> {
    let mut v = vec![];
    let users = setting::auth::USERS_COLLECTION.get(p);
    if !firebase(p) || !firebase_auth(p) || users.trim().is_empty() {
        v.push("Cannot have a chat action if the project does not have chat (or chat is not properly configured).".into());
        return v;
    }
    let sub = |name: &str| setting::collection::subcollection(name).on(p);
    for (name, fields) in [("chats", &[("users", VarType::DocumentReference, true), ("user_a", VarType::DocumentReference, false), ("user_b", VarType::DocumentReference, false)][..]), ("chat_messages", &[][..])] {
        let Some(collection) = p.collections.iter().find(|c| c.name == name) else {
            v.push(format!("\"{name}\" collection does not exist in the project."));
            continue;
        };
        if sub(name) {
            v.push(format!("\"{name}\" collection cannot be a subcollection."));
        }
        for (field, ty, list) in fields {
            if !collection.fields.iter().any(|f| f.name == *field && f.ty == *ty && f.is_list == *list) {
                v.push(format!("\"{field}\" field does not exist in \"{name}\" collection or is improperly configured."));
            }
        }
    }
    v
}

/// What an action of this module (or an API Call of a defined call, Upload Signature) can't run without, with the
/// original's messages; "{owner}" is the page or component where the problem is listed.
pub fn problems(c: &ActionCall, p: &Project) -> Vec<String> {
    let mut v = vec![];
    let missing = |s: &str| s.trim().is_empty();
    let args = |kind: &str, label: &str, v: &mut Vec<String>| {
        if let Some((_, params)) = arg_parameters(kind, &c.params, p) {
            for param in params.iter().filter(|a| !a.nullable && missing(c.get(&format!("arg:{}", a.name)))) {
                v.push(format!("{label} argument \"{}\" is not specified.", param.name));
            }
        }
    };
    match c.kind.as_str() {
        // getCustomCloudFunctionCallErrors (pool 0xda368…0xda390).
        "cloud_function_call" => {
            if !firebase(p) {
                v.push(FIREBASE_SETUP.into());
            }
            match cloud_function(p, c.get("name")) {
                None => v.push("Action refers to cloud function that does not exist".into()),
                Some(f) => {
                    args("cloud_function_call", "Cloud Function", &mut v);
                    if missing(&c.output) {
                        v.push(format!("Cloud Function call {} output variable name is not specified.", f.name));
                    }
                }
            }
        }
        "supabase_edge_function_call" => {
            if !supabase(p) {
                v.push("Supabase Edge Function calls need Supabase: enable it in Settings -> Supabase.".into());
            }
            if missing(c.get("name")) {
                v.push("Edge Function not selected.".into());
            } else if edge_function(p, c.get("name")).is_none() {
                v.push(format!("Edge Function \"{}\" not found.", c.get("name")));
            } else {
                args("supabase_edge_function_call", "Edge Function", &mut v);
            }
        }
        "supabase_rpc_call" => {
            if !supabase(p) {
                v.push("Supabase RPC calls need Supabase: enable it in Settings -> Supabase.".into());
            }
            let name = c.get("function");
            if missing(name) {
                v.push("Postgres function not selected.".into());
            } else if !rpc_functions(p).iter().any(|f| f.name == name) {
                v.push(format!("Postgres function \"{name}\" is not in the synced schema for the current environment. Select a different function or delete this action. If the function still exists in Supabase, run \"Get Schema\" in Settings -> Supabase."));
            } else {
                args("supabase_rpc_call", "Postgres function", &mut v);
            }
        }
        // DeleteData errors (pool 0xd9f58…0xd9f70); the Supabase one is written as the Firebase one.
        "delete_data" => {
            if c.get("destination") == "Supabase Storage" {
                if !supabase(p) {
                    v.push("The destination in Delete Data Action by {owner} is set to Supabase, but Supabase is not enabled in the project.".into());
                }
            } else if !firebase_auth(p) {
                v.push("The destination in Delete Data Action by {owner} is set to Firebase, but Firebase Auth is not enabled in the project.".into());
            }
            if missing(c.get("url")) {
                v.push("The URL specified in Delete Data Action by {owner} is not set properly.".into());
            }
        }
        // UploadSignatureActionCodeGen errors (pool 0xd95c0…0xd95e0).
        "upload_signature" => {
            let id = c.get("widget");
            if missing(id) {
                v.push("{owner} has an Upload Signature action but no signature widgets have been selected.".into());
            } else if crate::studio::find_node(p, id.parse().unwrap_or(0)).is_none_or(|n| n.kind != Kind::Signature) {
                v.push("Upload signature action for {owner} is trying to upload a signature widget that doesn't exist.".into());
            }
            if !firebase_auth(p) {
                v.push("Upload signature action for {owner} requires Firebase authentication to be enabled.".into());
            }
        }
        "cancel_streaming_response" if missing(c.get("key")) => {
            v.push("Stream Subscription Key Variable specified in Cancel Streaming Response Subscription Action by {owner} is not set properly.".into());
        }
        "api_call" if !missing(c.get("call")) => match api_call(p, c.get("call")) {
            None => v.push("API call not found in API configuration.".into()),
            Some(call) => {
                for name in ["on_message", "on_error", "on_close"].into_iter().map(|k| c.get(k)).filter(|n| !missing(n)) {
                    if !p.action_blocks.iter().any(|b| b.name == name) {
                        v.push("Action refers to action block that does not exist.".into());
                    }
                }
                if !call.streaming && ["on_message", "on_error", "on_close", "key"].iter().any(|k| !missing(c.get(k))) {
                    v.push(format!("API call {} has Streaming Response Actions but doesn't process a streaming response (API Calls › Advanced Settings › Process Streaming Response).", call.name));
                }
            }
        },
        // The original's chat checks, then those of the action (pool 0xda4b0…0xda4c8).
        "group_chat" => {
            v.extend(chat_problems(p));
            let ty = c.get("type");
            if matches!(ty, "" | "Create Group Chat") {
                if missing(&c.output) {
                    v.push("Create group chat action must have an output variable name.".into());
                }
            } else if missing(c.get("chat")) {
                v.push("Document variable in update group chat action is not properly set.".into());
            }
            if missing(c.get("users")) {
                v.push("Users variable in update group chat action is not properly set.".into());
            }
            if c.get("navigate") == "true" && matches!(ty, "" | "Create Group Chat") && chat_page(p).is_none() {
                v.push("Navigate to Chat Page in the group chat action for {owner} needs a page holding a ChatPage widget.".into());
            }
        }
        "generate_current_page_link" => {
            if c.get("short") == "true" {
                if !setting::dl::ENABLED.on(p) || setting::dl::DOMAIN.is_blank(p) {
                    v.push("Generate Current Page Link requires FlutterFlow Dynamic Links to be configured in App Settings > Dynamic Links. Firebase Dynamic Links has been retired. For an ordinary deep link, use the Link to Current Page global property.".into());
                }
            } else if link_base(p).is_none() {
                v.push("Generate Current Page Link needs the app's deep link: turn on Enable Deep Linking in App Details › Routing & Deep Linking and set its URL Scheme and Host / Domain.".into());
            }
        }
        _ => {}
    }
    v
}

/// Whether the API Call is a streaming one used where only an API Call action can use it.
pub fn streaming_query_error(p: &Project, call: &str) -> Option<&'static str> {
    api_call(p, call).filter(|c| c.streaming).map(|_| "A streaming API call can only be used as an API call action.")
}

// ---------------------------------------------------------------- generated code

/// A value written as custom code arguments are (crate::editor::code::custom::value_dart).
pub fn value(c: &ActionCall, key: &str, param: &Parameter, p: &Project) -> String {
    crate::editor::code::custom::value_dart(c.get(key), param, p)
}

/// The `{ 'name': value, }` map of the arguments with a value (and of the required ones), as the original writes the
/// arguments of a cloud function, an edge function's body or a Postgres function's params.
pub fn arguments_map(c: &ActionCall, params: &[Parameter], p: &Project, ind: &str) -> String {
    let entries: Vec<String> = params
        .iter()
        .filter(|a| !a.nullable || !c.get(&format!("arg:{}", a.name)).trim().is_empty())
        .map(|a| format!("{ind}  {}: {},", dart_str(&a.name), value(c, &format!("arg:{}", a.name), a, p)))
        .collect();
    if entries.is_empty() { "{}".into() } else { format!("{{\n{}\n{ind}}}", entries.join("\n")) }
}

/// The type of a function's returned data (its return type, list and nullable), `dynamic` for JSON.
pub fn data_type(f: &SourceFile) -> Option<String> {
    match f.return_type.as_str() {
        "void" | "" => None,
        "JSON" | "dynamic" => Some(if f.return_list { "List<dynamic>?".into() } else { "dynamic".into() }),
        t => Some(crate::editor::code::custom::ty(t, f.return_list, true)),
    }
}

/// The class a Cloud Function call returns (generated in custom_cloud_function_response_manager.dart).
pub fn response_class(f: &SourceFile) -> String {
    format!("{}CloudFunctionCallResponse", pascal(&f.name))
}

/// `FirebaseFunctions.instance`, or `instanceFor(region: …)` for a function (or project) in another region than the
/// default us-central1.
pub fn functions_instance(f: &SourceFile, p: &Project) -> String {
    let region = if f.cloud.region.trim().is_empty() { setting::firebase::REGION.get(p) } else { f.cloud.region.trim().to_string() };
    if region.is_empty() || region == "us-central1" { "instance".into() } else { format!("instanceFor(region: '{region}')") }
}

/// The app's deep link base: `<scheme>://<host>` (the custom scheme when chosen), `https://<host>` without a scheme;
/// None without deep linking or a host.
pub fn link_base(p: &Project) -> Option<String> {
    // App Details (7.2.44) always has a URL scheme and host (the project's name and `<name>.com` until set); only a
    // project whose routing was turned off (an older FlutterFlow project's « Enable Routing ») has none.
    let host = crate::setting::general::app_details::url_host(p).trim().trim_end_matches('/').to_string();
    if setting::app::ROUTING.str(p) == "false" || host.is_empty() {
        return None;
    }
    let custom = setting::routing::CUSTOM_SCHEME_VALUE.get(p);
    let scheme = if setting::routing::CUSTOM_SCHEME.on(p) && !custom.trim().is_empty() { custom.trim().to_string() } else { crate::setting::general::app_details::url_scheme(p).trim().to_string() };
    let host = host.split("://").last().unwrap_or(&host).to_string();
    Some(if scheme.is_empty() { format!("https://{host}") } else { format!("{}://{host}", scheme.trim_end_matches("://")) })
}

/// The users' references (Single or Multiple Users): documentReferences takes one user's or a list's, whatever the
/// variable's declared type.
pub fn users_dart(c: &ActionCall, p: &Project) -> String {
    let n = &crate::export::codegen::Names::STANDARD;
    let any = Parameter { name: "users".into(), ty: "dynamic".into(), is_list: false, nullable: false };
    format!("{document_references}({})", value(c, "users", &any, p), document_references = n.document_references)
}

/// The page holding a ChatPage widget (Navigate to Chat Page opens it).
pub fn chat_page(p: &Project) -> Option<&Page> {
    p.pages.iter().find(|page| page.root.any(&|n| n.kind == Kind::ChatPage))
}

/// Calls an action block with the stream's value as its `data` (the block's actions read it as {{data}}).
pub fn block_call(name: &str, data: Option<&str>) -> String {
    match data {
        Some(d) => format!("await action_blocks.{}(context, data: {d});", crate::action::ident(name)),
        None => format!("await action_blocks.{}(context);", crate::action::ident(name)),
    }
}

/// The Dart of an action of this module (and of an API Call of a defined call), `out` its output's name; None for the
/// other actions.
pub fn dart_lines(c: &ActionCall, g: &crate::export::codegen::Gen, out: &str) -> Option<Vec<String>> {
    if !handles(c) && c.kind != "upload_signature" {
        return None;
    }
    let p = g.project;
    let has_out = !c.output.trim().is_empty();
    // A text value: a variable ({{name}}) itself, else the text (translated when it is one of the app's).
    let text = |key: &str| {
        let v = c.get(key).trim();
        if v.starts_with("{{") && v.ends_with("}}") && v.matches("{{").count() == 1 { value(c, key, &Parameter { name: key.into(), ty: "String".into(), is_list: false, nullable: false }, p) } else { crate::localization::expression(p, c.get(key)) }
    };
    Some(match c.kind.as_str() {
        // createCustomCloudFunctionCallCallCode (pool 0x6b838…0x6b900).
        "cloud_function_call" => {
            let Some(f) = cloud_function(p, c.get("name")) else { return Some(vec![]) };
            let class = response_class(f);
            let data = data_type(f).map(|t| {
                if f.return_list && t != "dynamic" {
                    let item = crate::editor::code::custom::ty(&f.return_type, false, false);
                    format!("data: (result.data as List).map((i) => i as {item}).toList(),")
                } else {
                    "data: result.data,".to_string()
                }
            });
            let call = format!("FirebaseFunctions.{}.httpsCallable('{}').call({});", functions_instance(f, p), f.name, arguments_map(c, &f.parameters, p, "  "));
            let mut lines = vec![format!("{class} {out};"), "try {".into(), format!("  final result = await {call}")];
            lines.push(format!("  {out} = {class}("));
            if let Some(d) = data {
                lines.push(format!("    {d}"));
                lines.extend(["    succeeded: true,".into(), "    resultAsString: result.data.toString(),".into(), "    jsonBody: result.data,".into()]);
            } else {
                lines.extend(["    succeeded: true,".into(), "    jsonBody: result.data,".into()]);
            }
            lines.extend(["  );".into(), "} on FirebaseFunctionsException catch (error) {".into(), format!("  {out} = {class}("), "    errorCode: error.code,".into(), "    succeeded: false,".into(), "  );".into(), "}".into()]);
            lines
        }
        // The Supabase Edge Function generator (pool 0x6b770…0x6b7c8): functions.invoke with the body.
        // Without Supabase there's no client to call (the action's error says so).
        "supabase_edge_function_call" | "supabase_rpc_call" if !supabase(p) => vec![],
        "delete_data" if c.get("destination") == "Supabase Storage" && !supabase(p) => vec![],
        "supabase_edge_function_call" => {
            let Some(f) = edge_function(p, c.get("name")) else { return Some(vec![]) };
            let body = arguments_map(c, &f.parameters, p, "  ");
            let invoke = format!("Supabase.instance.client.functions.invoke(\n  '{}',\n  body: {body},\n);", f.name);
            // The response is `<output name>Response`, else `<function in camelCase>Response`, else
            // `edgeFunctionResponse` (the original's `_<name>` is a local name starting with `_`, which Dart's lints
            // keep for private members).
            let local = if has_out { out.to_string() } else { Some(crate::export::codegen::camel(&f.name)).filter(|n| !n.is_empty()).unwrap_or_else(|| "edgeFunction".into()) };
            let mut lines: Vec<String> = format!("final {local}Response = await {invoke}").lines().map(String::from).collect();
            if !has_out {
                return Some(lines);
            }
            lines.push(match data_type(f) {
                None => format!("final {out} = {out}Response.data;"),
                Some(t) if f.return_list && t != "dynamic" => format!("final {out} = ({out}Response.data as List?)?.map((item) => item as {}).toList();", crate::editor::code::custom::ty(&f.return_type, false, false)),
                Some(t) if t == "dynamic" => format!("final {out} = {out}Response.data;"),
                Some(t) => format!("final {out} = {out}Response.data as {t};"),
            });
            lines
        }
        // The Supabase RPC generator (pool 0x6b628…0x6b650): SupaFlow.client.rpc with the params.
        "supabase_rpc_call" => {
            let Some(f) = rpc_functions(p).into_iter().find(|f| f.name == c.get("function")) else { return Some(vec![]) };
            let params: Vec<Parameter> = f.args.into_iter().map(|(a, _)| a).collect();
            let call = format!("SupaFlow.client.rpc(\n  '{}',\n  params: {},\n);", f.name, arguments_map(c, &params, p, "  "));
            (if has_out { format!("final {out} = await {call}") } else { format!("await {call}") }).lines().map(String::from).collect()
        }
        // The Delete Data generator (pool 0x6b270…0x6b290).
        "delete_data" => {
            if c.get("url").trim().is_empty() {
                return Some(vec![]);
            }
            if c.get("destination") == "Supabase Storage" {
                vec![format!("await deleteSupabaseFileFromPublicUrl({});", text("url"))]
            } else {
                vec![format!("await FirebaseStorage.instance.refFromURL({}).delete();", text("url"))]
            }
        }
        // createUploadSignatureActionCode (0x1166948): the PNG, "Signature is empty." when there's none, the upload to
        // Firebase Storage under the user's folder (getSignatureStoragePath) with its messages.
        "upload_signature" => {
            let id = c.get("widget");
            if !signature_target(c, p) {
                return Some(vec![]);
            }
            // Without Crop Exported Image, the PNG has the signature's size (pool 0x69fe0…0x69ff0: `.toPngBytes(` …
            // `).round()`): a fixed size, else the screen's width and the default height.
            let png = match crate::studio::find_node(p, id.parse().unwrap_or(0)).filter(|_| c.get("crop") != "true") {
                Some(n) => {
                    let w = if n.props.width_mode == SizeMode::Fixed && n.props.width > 0.0 { format!("{}", n.props.width.round() as i64) } else { "MediaQuery.sizeOf(context).width.round()".into() };
                    let h = if n.props.height > 0.0 { format!("{}", n.props.height.round() as i64) } else { "120".into() };
                    format!("toPngBytes(height: {h}, width: {w})")
                }
                None => "toPngBytes()".into(),
            };
            vec![
                format!("final {out}Image = await _signatures['{id}']?.{png};"),
                format!("if ({out}Image == null) {{ showUploadMessage(context, 'Signature is empty.'); return; }}"),
                "showUploadMessage(context, 'Uploading signature...', showLoading: true);".into(),
                format!("final {out} = await uploadData(getSignatureStoragePath(), {out}Image);"),
                "ScaffoldMessenger.of(context).hideCurrentSnackBar();".into(),
                format!("if ({out} != null) {{ showUploadMessage(context, 'Success!'); }} else {{ showUploadMessage(context, 'Failed to upload signature.'); return; }}"),
            ]
        }
        // cancelStreamingResponseSubscriptionCode (pool 0x6bbf0).
        "cancel_streaming_response" => {
            if c.get("key").trim().is_empty() {
                return Some(vec![]);
            }
            vec![format!("await ApiManager.instance.cancelActiveStreamingResponseSubscription({});", text("key"))]
        }
        // The API call action of a defined call: `<Name>Call.call(...)`; a streaming one listens to its Server-Sent
        // Events (pool 0x6b528…0x6b5a8) and registers the subscription under its key.
        "api_call" => {
            let Some(call) = api_call(p, c.get("call")) else { return Some(vec![]) };
            let args: Vec<String> = call
                .variables
                .iter()
                .filter(|v| !c.get(&format!("arg:{}", v.name)).trim().is_empty())
                .map(|v| format!("{}: {}", camel(&v.name), value(c, &format!("arg:{}", v.name), &api_parameter(v), p)))
                .collect();
            let call_dart = format!("{}Call.call({})", pascal(&call.name), args.join(", "));
            let mut lines = vec![format!("final {out} = await {call_dart};")];
            if call.streaming {
                let blocks = |key: &str| Some(c.get(key).trim()).filter(|b| !b.is_empty() && p.action_blocks.iter().any(|x| x.name == *b));
                let on_message = blocks("on_message").map(|b| format!("(onMessageInput) async {{ {} }}", block_call(b, Some("onMessageInput")))).unwrap_or_else(|| "(onMessageInput) {}".into());
                let on_error = blocks("on_error").map(|b| format!("(onErrorInput) async {{ {} }}", block_call(b, Some("onErrorInput")))).unwrap_or_else(|| "(onErrorInput) {}".into());
                let on_close = blocks("on_close").map(|b| format!("() async {{ {} }}", block_call(b, None))).unwrap_or_else(|| "() {}".into());
                lines.extend([
                    format!("if ({out}.succeeded) {{"),
                    format!("  final streamSubscription = {out}.streamedResponse?.stream"),
                    "      .transform(utf8.decoder)".into(),
                    "      .transform(const LineSplitter())".into(),
                    "      .transform(ServerSentEventLineTransformer())".into(),
                    "      .map((m) => ResponseStreamMessage(message: m))".into(),
                    "      .listen(".into(),
                    format!("    {on_message},"),
                    format!("    onError: {on_error},"),
                    format!("    onDone: {on_close},"),
                    "  );".into(),
                    "  // Add the subscription to the active streaming response subscriptions".into(),
                    "  // in API Manager so that it can be cancelled at a later time.".into(),
                    "  ApiManager.instance.addActiveStreamingResponseSubscription(".into(),
                    format!("    {},", text("key")),
                    "    streamSubscription,".into(),
                    "  );".into(),
                    "}".into(),
                ]);
            }
            lines
        }
        // generateCurrentPageLink (pool 0x6b060…0x6b070): without FlutterFlow Dynamic Links, the app's deep link to the
        // page shown (its route, query and fragment).
        "generate_current_page_link" => {
            if c.get("short") == "true" {
                return Some(vec![format!("final {out} = '';")]);
            }
            let base = link_base(p).unwrap_or_default();
            vec![
                format!("final {out} = (() {{"),
                "  final uri = Uri.parse(ModalRoute.of(context)?.settings.name ?? '/');".into(),
                format!("  return '{}${{uri.path}}${{uri.hasQuery ? '?${{uri.query}}' : ''}}${{uri.hasFragment ? '#${{uri.fragment}}' : ''}}';", dart_str(&base).trim_matches('\'')),
                "})();".into(),
            ]
        }
        // The chat action generator (pool 0x6bb38…0x6bb90): ChatManager.createChat / addGroupMembers /
        // removeGroupMembers.
        "group_chat" => {
            if c.get("users").trim().is_empty() {
                return Some(vec![]);
            }
            let users = users_dart(c, p);
            let chat = || value(c, "chat", &Parameter { name: "chat".into(), ty: "dynamic".into(), is_list: false, nullable: false }, p);
            let (call, nothing) = match c.get("type") {
                "Add Group Members" | "Remove Group Members" if c.get("chat").trim().is_empty() => (String::new(), true),
                "Add Group Members" => (format!("{chat_manager}.instance.addGroupMembers({}, {users})", chat(), chat_manager = g.names.chat_manager), false),
                "Remove Group Members" => (format!("{chat_manager}.instance.removeGroupMembers({}!, {users})", chat(), chat_manager = g.names.chat_manager), false),
                _ => (format!("{chat_manager}.instance.createChat({users})", chat_manager = g.names.chat_manager), false),
            };
            if nothing {
                return Some(vec![]);
            }
            // Only a new group chat is the output (adding or removing members changes the chat given).
            let creates = !matches!(c.get("type"), "Add Group Members" | "Remove Group Members");
            let mut lines = vec![if has_out && creates { format!("final {out} = await {call};") } else { format!("await {call};") }];
            // Navigate to Chat Page (pool 0x6bba8…0x6bbd8): the new chat becomes the chat page's, which opens.
            if creates && c.get("navigate") == "true" && !g.in_action_block {
                if let Some(page) = chat_page(p) {
                    let chat = if has_out { out.to_string() } else { "null".into() };
                    lines.push(format!("{chat_manager}.instance.currentChat = {chat};", chat_manager = g.names.chat_manager));
                    lines.push(format!("if ({chat_manager}.instance.currentChat != null) {{ context.pushNamed({}.routeName); }}", g.names.page_class(&page.name), chat_manager = g.names.chat_manager));
                }
            }
            lines
        }
        _ => return None,
    })
}

// ---------------------------------------------------------------- files and packages

/// The kinds of the actions the project runs (pages, components, action blocks), with their calls.
pub fn calls(p: &Project) -> Vec<ActionCall> {
    let mut v = vec![];
    let mut visit = |list: &[Action]| crate::action::walk(list, &mut |a| if let Action::Do(c) = a { if !c.disabled { v.push(c.clone()); } });
    for page in &p.pages {
        visit(&page.on_load);
        visit(&page.on_dispose);
        page.root.walk(&mut |n| n.flows.iter().for_each(|f| visit(&f.actions)));
    }
    for component in &p.components {
        component.root.walk(&mut |n| n.flows.iter().for_each(|f| visit(&f.actions)));
    }
    for block in &p.action_blocks {
        visit(&block.actions);
    }
    v
}

/// What the project's actions need from the exported app.
#[derive(Default)]
pub struct Needs {
    pub cloud_functions: bool,
    pub firebase_storage: bool,
    pub supabase_storage: bool,
    pub signature_upload: bool,
    pub chat: bool,
    pub api_calls: bool,
    pub streaming: bool,
    pub supabase_client: bool,
}

pub fn needs(p: &Project) -> Needs {
    let mut n = Needs::default();
    for c in calls(p) {
        match c.kind.as_str() {
            "cloud_function_call" if cloud_function(p, c.get("name")).is_some() => n.cloud_functions = true,
            "delete_data" if !c.get("url").trim().is_empty() => {
                if c.get("destination") != "Supabase Storage" { n.firebase_storage = true } else if supabase(p) { n.supabase_storage = true }
            }
            "upload_signature" if signature_target(&c, p) => {
                n.firebase_storage = true;
                n.signature_upload = true;
            }
            "group_chat" if !c.get("users").trim().is_empty() => n.chat = true,
            "api_call" if api_call(p, c.get("call")).is_some() => {
                n.api_calls = true;
                n.streaming |= api_call(p, c.get("call")).is_some_and(|x| x.streaming);
            }
            "cancel_streaming_response" if !c.get("key").trim().is_empty() => {
                n.api_calls = true;
                n.streaming = true;
            }
            "supabase_edge_function_call" | "supabase_rpc_call" if supabase(p) => n.supabase_client = true,
            _ => {}
        }
    }
    // Upload/Save Media uploads to Firebase Storage with the signature's helpers (crate::action::export).
    if crate::action::export::uses_media(p) && crate::action::export::media_to_firebase(p) {
        n.firebase_storage = true;
    }
    n.supabase_client |= n.supabase_storage;
    n
}

/// Whether the app needs Firebase initialised for these actions (crate::editor::data::variable_sources initialises it).
pub fn uses_firebase(p: &Project) -> bool {
    let n = needs(p);
    n.cloud_functions || n.firebase_storage || n.chat
}

/// Whether any API call of the project processes a streaming response.
pub fn has_streaming_api(p: &Project) -> bool {
    p.api_calls.iter().any(|c| c.streaming)
}

/// The packages these actions add (pubspec, Project Dependencies). Versions aren't in the original's tables: `any`, as
/// for the other Firebase packages.
pub fn packages(p: &Project) -> Vec<(&'static str, &'static str, &'static str)> {
    let n = needs(p);
    let mut v = vec![];
    // The original's versions (its dependency table, snapshot `_Dependency` objects: MECHANICS.md, "Package versions
    // of the actions").
    if n.cloud_functions || n.firebase_storage || n.chat {
        v.push(("firebase_core", "4.15.2", "Firebase actions"));
    }
    if n.cloud_functions {
        v.push(("cloud_functions", "6.5.1", "Custom Cloud Function Call"));
    }
    if n.firebase_storage {
        v.push(("firebase_storage", "13.6.1", "Delete Data / Upload Signature"));
    }
    if n.signature_upload || n.chat {
        v.push(("firebase_auth", "6.7.1", "Upload Signature / Group Chat Action"));
    }
    if n.chat {
        v.push(("cloud_firestore", "6.10.2", "Group Chat Action"));
    }
    if n.supabase_client {
        v.push(("supabase_flutter", "^2.16.0", "Supabase Edge Function / RPC / Delete Data"));
    }
    if has_streaming_api(p) {
        v.push(("fetch_client", "1.1.2", "Streaming API responses (web)"));
    }
    v
}

/// What widgets.dart exports for these actions (every page and component imports it).
pub fn widget_exports(p: &Project) -> String {
    let names = &crate::export::codegen::Names::STANDARD;
    let n = needs(p);
    let mut s = String::new();
    if n.cloud_functions {
        s.push_str("export 'package:cloud_functions/cloud_functions.dart' show FirebaseFunctions, FirebaseFunctionsException;\nexport '/backend/custom_cloud_functions/custom_cloud_function_response_manager.dart';\n");
    }
    if n.firebase_storage {
        s.push_str("export 'package:firebase_storage/firebase_storage.dart' show FirebaseStorage;\nexport '/backend/firebase_storage/storage.dart';\n");
    }
    if n.signature_upload || (crate::action::export::uses_media(p) && (crate::action::export::media_to_firebase(p) || supabase(p))) {
        s.push_str(&names.apply("export '/«support_dir»/upload_data.dart';\n"));
    }
    if n.supabase_client {
        s.push_str("export '/backend/supabase/supabase.dart' show SupaFlow, Supabase;\n");
    }
    if n.supabase_storage {
        s.push_str("export '/backend/supabase/storage/storage.dart' show deleteSupabaseFileFromPublicUrl;\n");
    }
    if n.chat {
        s.push_str(&names.apply("export 'package:cloud_firestore/cloud_firestore.dart' show DocumentReference;\nexport '/«support_dir»/chat/index.dart';\n"));
    }
    if n.api_calls {
        s.push_str("export '/backend/api_requests/api_calls.dart';\n");
    }
    if n.streaming && has_streaming_api(p) {
        s.push_str("export 'dart:convert' show utf8, LineSplitter;\nexport '/backend/api_requests/api_streaming.dart' show ResponseStreamMessage, ServerSentEventLineTransformer;\n");
    }
    s
}

/// The files these actions need: Cloud Function responses, storage helpers, the chat manager, the streaming API's.
pub fn export_files(p: &Project) -> Vec<CodeFile> {
    let names = &crate::export::codegen::Names::STANDARD;
    let n = needs(p);
    let mut v = vec![];
    if n.cloud_functions {
        // The response classes (pool 0x3d9e0…0x3da18), one per cloud function.
        let mut t = String::from("// The responses of the custom cloud function calls.\n");
        for f in p.custom_code.iter().filter(|f| f.category == "Cloud Functions") {
            let class = response_class(f);
            let data = data_type(f);
            t.push_str(&format!("\nclass {class} {{\n  {class}({{\n    this.errorCode,\n    this.succeeded,\n    this.jsonBody,\n"));
            if data.is_some() {
                t.push_str("    this.resultAsString,\n    this.data,\n");
            }
            t.push_str("  });\n  String? errorCode;\n  bool? succeeded;\n  dynamic jsonBody;\n");
            if let Some(d) = data {
                t.push_str(&format!("  String? resultAsString;\n  {d} data;\n"));
            }
            t.push_str("}\n");
        }
        v.push(CodeFile { path: "lib/backend/custom_cloud_functions/custom_cloud_function_response_manager.dart".into(), text: t });
    }
    if n.firebase_storage {
        v.push(CodeFile { path: "lib/backend/firebase_storage/storage.dart".into(), text: FIREBASE_STORAGE.into() });
    }
    // upload_data.dart: the signature's upload and Upload/Save Media's (crate::action::export::MEDIA_UPLOAD), on
    // Firebase Storage under the user's folder, or Supabase Storage.
    let media = crate::action::export::uses_media(p) && (crate::action::export::media_to_firebase(p) || supabase(p));
    if n.signature_upload || media {
        let firebase_media = crate::action::export::media_to_firebase(p);
        let mut text = if n.signature_upload || firebase_media { UPLOAD_DATA.to_string() } else {
            UPLOAD_DATA.replacen("import 'package:firebase_auth/firebase_auth.dart';\n", "import 'package:supabase_flutter/supabase_flutter.dart';\n", 1)
                .replacen(UPLOAD_SIGNATURE_PATH, "", 1)
        };
        if media {
            text = text.replacen("import 'package:flutter/material.dart';\n", "import 'dart:typed_data';\n\nimport 'package:flutter/material.dart';\nimport 'package:image_picker/image_picker.dart';\n", 1);
            text.push_str(&names.apply(crate::action::export::MEDIA_UPLOAD));
            text.push_str(&if n.signature_upload || firebase_media { names.apply("\nString «upload_user_id»() => FirebaseAuth.instance.currentUser?.uid ?? '';\n") } else { names.apply("\nString «upload_user_id»() => Supabase.instance.client.auth.currentUser?.id ?? '';\n") });
        }
        v.push(CodeFile { path: names.apply("lib/«support_dir»/upload_data.dart"), text });
    }
    if n.supabase_storage {
        v.push(CodeFile { path: "lib/backend/supabase/storage/storage.dart".into(), text: SUPABASE_STORAGE.into() });
    }
    if n.chat {
        let users = setting::auth::USERS_COLLECTION.get(p);
        v.push(CodeFile { path: names.apply("lib/«support_dir»/chat/index.dart"), text: names.apply("export '«chat_manager_file»';\n") });
        let _ = users;
        v.push(CodeFile { path: names.apply("lib/«support_dir»/chat/«chat_manager_file»"), text: names.apply(CHAT_MANAGER) });
    }
    if has_streaming_api(p) {
        v.push(CodeFile { path: "lib/backend/api_requests/api_streaming.dart".into(), text: API_STREAMING.into() });
        v.push(CodeFile { path: "lib/backend/api_requests/get_streamed_response.dart".into(), text: "export 'get_streamed_response_http.dart'\n    if (dart.library.js) 'get_streamed_response_web.dart'\n    if (dart.library.js_interop) 'get_streamed_response_web.dart';\n".into() });
        v.push(CodeFile { path: "lib/backend/api_requests/get_streamed_response_http.dart".into(), text: "import 'package:http/http.dart';\n\nFuture<StreamedResponse> getStreamedResponse(Request request) =>\n    Client().send(request);\n".into() });
        v.push(CodeFile { path: "lib/backend/api_requests/get_streamed_response_web.dart".into(), text: "import 'package:fetch_client/fetch_client.dart';\nimport 'package:http/http.dart';\n\nFuture<StreamedResponse> getStreamedResponse(Request request) async {\n  final FetchClient fetchClient = FetchClient(mode: RequestMode.cors);\n  final FetchResponse response = await fetchClient.send(request);\n  return response;\n}\n".into() });
    }
    v
}

/// The Supabase Edge Functions' sources and their settings (supabase/functions/<name>/index.ts, config.toml).
pub fn edge_files(p: &Project) -> Vec<CodeFile> {
    let edges: Vec<&SourceFile> = p.custom_code.iter().filter(|f| f.category == EDGE && crate::editor::data::sources::source_error(f, &p.custom_code).is_none()).collect();
    if edges.is_empty() {
        return vec![];
    }
    let mut v: Vec<CodeFile> = edges.iter().map(|f| CodeFile { path: crate::editor::data::sources::source_path(f), text: f.source.clone() }).collect();
    let mut config = String::from("# The Edge Functions of this project (supabase functions deploy).\n");
    for f in edges {
        config.push_str(&format!("\n[functions.{}]\nverify_jwt = {}\n", f.name, f.cloud.require_authentication));
    }
    v.push(CodeFile { path: "supabase/config.toml".into(), text: config });
    v
}

/// A new Edge Function's code: Supabase's template, reading the parameters from the request body.
pub fn edge_boilerplate(f: &SourceFile) -> String {
    let names: Vec<&str> = f.parameters.iter().map(|x| x.name.as_str()).filter(|n| !n.is_empty()).collect();
    let read = if names.is_empty() { String::new() } else { format!("  const {{ {} }} = await req.json()\n", names.join(", ")) };
    format!("// Supabase Edge Function \"{name}\": deploy it with `supabase functions deploy {name}`.\nimport \"jsr:@supabase/functions-js/edge-runtime.d.ts\"\n\nDeno.serve(async (req) => {{\n{read}  const data = {{ message: \"Hello from {name}!\" }}\n\n  return new Response(\n    JSON.stringify(data),\n    {{ headers: {{ \"Content-Type\": \"application/json\" }} }},\n  )\n}})\n", name = f.name)
}

/// `lib/backend/firebase_storage/storage.dart`: uploadData (FlutterFlow's), the content type from the extension.
pub const FIREBASE_STORAGE: &str = r#"import 'dart:typed_data';

import 'package:firebase_storage/firebase_storage.dart';

String? _contentType(String path) {
  final ext = path.split('.').last.toLowerCase();
  return const {
    'png': 'image/png',
    'jpg': 'image/jpeg',
    'jpeg': 'image/jpeg',
    'gif': 'image/gif',
    'webp': 'image/webp',
    'mp4': 'video/mp4',
    'mov': 'video/quicktime',
    'mp3': 'audio/mpeg',
    'm4a': 'audio/mp4',
    'pdf': 'application/pdf',
  }[ext];
}

Future<String?> uploadData(String path, Uint8List data) async {
  final storageRef = FirebaseStorage.instance.ref().child(path);
  final metadata = SettableMetadata(contentType: _contentType(path));
  final result = await storageRef.putData(data, metadata);
  return result.state == TaskState.success ? result.ref.getDownloadURL() : null;
}
"#;

/// `lib/core/upload_data.dart`: where a signature goes (the signed-in user's uploads folder) and the upload
/// messages, as FlutterFlow's.
/// The signature's storage path in UPLOAD_DATA (left out of a Supabase-only upload_data.dart).
pub const UPLOAD_SIGNATURE_PATH: &str = r#"String _firebasePathPrefix() =>
    'users/${FirebaseAuth.instance.currentUser?.uid}/uploads';

String getSignatureStoragePath([String? pathPrefix]) {
  pathPrefix ??= _firebasePathPrefix();
  final timestamp = DateTime.now().microsecondsSinceEpoch;
  return '$pathPrefix/signature_$timestamp.png';
}
"#;

pub const UPLOAD_DATA: &str = r#"import 'package:firebase_auth/firebase_auth.dart';
import 'package:flutter/material.dart';

String _firebasePathPrefix() =>
    'users/${FirebaseAuth.instance.currentUser?.uid}/uploads';

String getSignatureStoragePath([String? pathPrefix]) {
  pathPrefix ??= _firebasePathPrefix();
  final timestamp = DateTime.now().microsecondsSinceEpoch;
  return '$pathPrefix/signature_$timestamp.png';
}

void showUploadMessage(
  BuildContext context,
  String message, {
  bool showLoading = false,
}) {
  ScaffoldMessenger.of(context)
    ..hideCurrentSnackBar()
    ..showSnackBar(
      SnackBar(
        duration: showLoading
            ? const Duration(minutes: 30)
            : const Duration(seconds: 4),
        content: Row(
          children: [
            if (showLoading)
              const Padding(
                padding: EdgeInsetsDirectional.only(end: 10.0),
                child: CircularProgressIndicator(),
              ),
            Text(message),
          ],
        ),
      ),
    );
}
"#;

/// `lib/backend/supabase/storage/storage.dart`: deleteSupabaseFileFromPublicUrl, the original's (pool, the Supabase
/// storage template).
pub const SUPABASE_STORAGE: &str = r#"import '/backend/supabase/supabase.dart';

Future deleteSupabaseFileFromPublicUrl(String publicUrl) async {
  final storagePath = SupaFlow.client.storage.pathFromPublicUrl(publicUrl);
  if (storagePath == null) {
    return;
  }

  final bucketName = storagePath.split('/').first;
  final filePath = storagePath.split('/').skip(1).join('/');
  await SupaFlow.client.storage.from(bucketName).remove([filePath]);
}

extension _SupabaseBucketExtensions on SupabaseStorageClient {
  String? pathFromPublicUrl(String publicUrl) {
    final publicUrlPrefix = '$url/object/public/';
    final urlParts = publicUrl.split(publicUrlPrefix);
    if (urlParts.length != 2) {
      return null;
    }
    final fullStoragePath = urlParts.last;
    final storagePathParts = fullStoragePath.split('/');
    if (storagePathParts.length <= 1) {
      return null;
    }
    return fullStoragePath;
  }
}
"#;

/// `lib/flutter_flow/chat/flutter_flow_chat_manager.dart`: FlutterFlow's FFChatManager group methods (createChat,
/// addGroupMembers, removeGroupMembers, as the original's template), on the "chats" collection and the signed-in user's
/// document. The original's ChatsRecord comes from its Firestore schema code, which this export doesn't generate: the
/// fields the group methods use are read here.
pub const CHAT_MANAGER: &str = r#"import 'package:cloud_firestore/cloud_firestore.dart';

import '/auth/auth_util.dart';
import '/backend/backend.dart';

/// The users of a chat action: one user's reference or a list of them.
List<DocumentReference> «document_references»(dynamic value) => value is Iterable
    ? value.whereType<DocumentReference>().toList()
    : value is DocumentReference
        ? [value]
        : [];

class «chat_manager» {
  «chat_manager»._();

  static «chat_manager»? _instance;
  static «chat_manager» get instance => _instance ??= «chat_manager»._();

  /// The chat Navigate to Chat Page opened (the chat page shows it).
  ChatsRecord? currentChat;

  Future<ChatsRecord?> createChat(List<DocumentReference> otherUsers) async {
    final users = {currentUserReference!, ...otherUsers};
    // Group needs to have at least 3 members.
    if (users.length < 3) {
      return null;
    }
    final chatRef = ChatsRecord.collection.doc();
    final chatData = {'users': users.toList()};
    await chatRef.set(chatData);
    return ChatsRecord.getDocumentFromData(chatData, chatRef);
  }

  Future<ChatsRecord?> addGroupMembers(
      ChatsRecord? chat, List<DocumentReference> users) async {
    if (chat == null) {
      return null;
    }
    final newUsers = {...chat.users, ...users}.toList();
    // Cannot add users to a 1:1 chat.
    if (chat.userA != null || chat.userB != null || users.isEmpty) {
      return chat;
    }
    await chat.reference.update({'users': newUsers});
    chat.users
      ..clear()
      ..addAll(newUsers);
    return chat;
  }

  Future<ChatsRecord> removeGroupMembers(
      ChatsRecord chat, List<DocumentReference> users) async {
    final newUsers = (chat.users.toSet()..removeAll(users)).toList();
    // Can't reduce group chat to fewer than 3 members.
    if (newUsers.length < 3) {
      return chat;
    }
    await chat.reference.update({'users': newUsers});
    chat.users
      ..clear()
      ..addAll(newUsers);
    return chat;
  }
}
"#;

/// `lib/backend/api_requests/api_streaming.dart`, the original's (pool 0xb0898 and the template after it).
pub const API_STREAMING: &str = r#"import 'dart:async';
import 'dart:convert';

class ServerSentEvent {
  final String id;
  final String event;
  final String data;
  late final dynamic _jsonData = _tryJsonDecode(data);
  final int? retry;

  dynamic get jsonData {
    return _jsonData;
  }

  dynamic _tryJsonDecode(String dataString) {
    try {
      return jsonDecode(dataString);
    } catch (_) {
      return null;
    }
  }

  ServerSentEvent({
    required this.id,
    required this.event,
    required this.data,
    this.retry,
  });
}

class ResponseStreamMessage {
  final String message;
  late final ServerSentEvent _serverSentEvent = _parseSseString(message);

  ServerSentEvent get serverSentEvent {
    return _serverSentEvent;
  }

  ResponseStreamMessage({
    required this.message,
  });
  ServerSentEvent _parseSseString(String sseString) {
    String id = '';
    String event = '';
    String data = '';
    int? retry;

    // Split the input string by lines
    final lines = sseString.split('\n');

    for (var line in lines) {
      if (line.startsWith('id:')) {
        id = line.substring(3).trim();
      } else if (line.startsWith('event:')) {
        event = line.substring(6).trim();
      } else if (line.startsWith('data:')) {
        data += '${line.substring(5).trim()}\n';
      } else if (line.startsWith('retry:')) {
        retry = int.tryParse(line.substring(6).trim());
      }
    }

    // Remove the trailing newline character from data
    if (data.endsWith('\n')) {
      data = data.substring(0, data.length - 1);
    }

    return ServerSentEvent(id: id, event: event, data: data, retry: retry);
  }
}

class ServerSentEventLineTransformer
    extends StreamTransformerBase<String, String> {
  @override
  Stream<String> bind(Stream<String> stream) {
    return Stream<String>.eventTransformed(
      stream,
      (EventSink<String> sink) => _NewlineEventSink(sink),
    );
  }
}

class _NewlineEventSink implements EventSink<String> {
  final EventSink<String> _sink;
  String _buffer = '';

  _NewlineEventSink(this._sink);

  @override
  void add(String data) {
    if (data.isEmpty) {
      _sink.add(_buffer);
      _buffer = '';
    } else {
      _buffer += (_buffer.isNotEmpty ? '\n' : '') + data;
    }
  }

  @override
  void addError(Object error, [StackTrace? stackTrace]) {
    _sink.addError(error, stackTrace);
  }

  @override
  void close() {
    if (_buffer.isNotEmpty) {
      _sink.add(_buffer);
      _buffer = '';
    }
    _sink.close();
  }
}
"#;

/// The streaming parts of ApiManager (pool 0xb0908), added to api_calls.dart when an API call processes a streaming
/// response: the instance, the active subscriptions by key, adding and cancelling one.
pub const API_MANAGER_STREAMING: &str = r#"
  static final ApiManager instance = ApiManager();

  // Map of active streaming response subscriptions
  // Key is a unique identifier for the subscription
  // Value is the stream subscription
  final Map<String, StreamSubscription<ResponseStreamMessage>>
      _activeStreamingResponseSubscriptions = {};

  // Add a new active streaming response subscription
  void addActiveStreamingResponseSubscription(
    String subscriptionKey,
    StreamSubscription<ResponseStreamMessage>? subscription,
  ) {
    // Check if the subscription key is empty or if the subscription is null
    if (subscriptionKey.isEmpty || subscription == null) {
      return;
    }
    // Add the subscription to the map
    _activeStreamingResponseSubscriptions[subscriptionKey] = subscription;
  }

  // Cancel an active streaming response subscription
  Future<void> cancelActiveStreamingResponseSubscription(
    String subscriptionKey,
  ) async {
    // Check if the subscription key is in the map
    if (_activeStreamingResponseSubscriptions.containsKey(subscriptionKey)) {
      // Cancel the subscription
      await _activeStreamingResponseSubscriptions[subscriptionKey]!.cancel();
    }
    // Remove the subscription from the map
    _activeStreamingResponseSubscriptions.remove(subscriptionKey);
  }
"#;

/// Where an Edge Function's source goes: supabase/functions/<name>/index.ts, as the Supabase CLI deploys it.
pub fn edge_path(f: &SourceFile) -> String {
    format!("supabase/functions/{}/index.ts", f.name)
}

/// Whether Upload Signature targets a Signature of the project.
pub fn signature_target(c: &ActionCall, p: &Project) -> bool {
    crate::studio::find_node(p, c.get("widget").parse().unwrap_or(0)).is_some_and(|n| n.kind == Kind::Signature)
}

/// A project using every action of this module, with the services they need (golden/project/online_actions.json is
/// this project, exported by the T5 gate and checked with `flutter analyze`).
#[cfg(any(test, feature = "test-support"))]
pub fn sample_project() -> Project {
    let mut p = Project::blank("Online Actions");
    for (key, value) in [
        (&setting::firebase::PROJECT_ID, "online-actions-demo"),
        (setting::auth::ENABLED.key(), "true"),
        (&setting::auth::TYPE, "Firebase Auth"),
        (&setting::auth::USERS_COLLECTION, "users"),
        (setting::supabase::ENABLED.key(), "true"),
        (&setting::supabase::URL, "https://example.supabase.co"),
        (&setting::supabase::ANON_KEY, "public-anon-key"),
        (setting::app::ROUTING.key(), "true"),
        (&setting::routing::SCHEME, "onlineactions"),
        (&setting::routing::HOST, "onlineactions.app"),
        (setting::supabase::SCHEMA_JSON.key(), r#"{"swagger":"2.0","paths":{"/rpc/add_numbers":{"post":{"parameters":[{"name":"args","in":"body","required":true,"schema":{"type":"object","required":["a"],"properties":{"a":{"type":"integer","format":"integer"},"b":{"type":"integer","format":"integer"}}}}]}}},"definitions":{}}"#),
    ] {
        key.set(&mut p, value);
    }
    let reference = |name: &str, list: bool| Variable { is_list: list, ..Variable::new(name, VarType::DocumentReference, "") };
    p.collections.push(DataType { name: "users".into(), fields: vec![Variable::new("display_name", VarType::String, "")], folder: String::new() });
    p.collections.push(DataType { name: "chats".into(), fields: vec![reference("users", true), reference("user_a", false), reference("user_b", false), Variable::new("last_message", VarType::String, "")], folder: String::new() });
    p.collections.push(DataType { name: "chat_messages".into(), fields: vec![reference("user", false), reference("chat", false), Variable::new("text", VarType::String, "")], folder: String::new() });
    let int = |name: &str| Parameter { name: name.into(), ty: "int".into(), is_list: false, nullable: false };
    let mut cloud = crate::editor::code::custom::new_file(&p, "Cloud Functions");
    cloud.name = "addNumbers".into();
    cloud.parameters = vec![int("a"), int("b")];
    cloud.return_type = "int".into();
    crate::editor::code::custom::update_signature(&mut cloud);
    p.custom_code.push(cloud);
    let mut edge = crate::editor::code::custom::new_file(&p, EDGE);
    edge.name = "greet".into();
    edge.parameters = vec![Parameter { name: "name".into(), ..Default::default() }];
    edge.return_type = "String".into();
    edge.source = edge_boilerplate(&edge);
    p.custom_code.push(edge);
    p.api_calls.push(crate::editor::data::schema::ApiCall {
        name: "ChatStream".into(),
        method: "POST".into(),
        url: "https://example.com/chat/stream".into(),
        body: "{\"prompt\": \"[prompt]\"}".into(),
        variables: vec![crate::editor::data::schema::ApiVariable { name: "prompt".into(), ..Default::default() }],
        streaming: true,
        ..Default::default()
    });
    let log = |message: &str| {
        let mut c = crate::action::new_call(crate::action::def("debug_log").unwrap());
        c.params.insert("message".into(), message.into());
        Action::Do(c)
    };
    for (id, name, message) in [(9101, "onChunk", "Chunk: {{data.serverSentEvent.data}}"), (9102, "onStreamError", "Stream error: {{data}}"), (9103, "onStreamClosed", "Stream closed")] {
        p.action_blocks.push(ActionBlock { id, name: name.into(), description: String::new(), params: vec![], actions: vec![log(message)], page: None, callback: false });
    }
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
    let mut signature = Node::new(Kind::Signature);
    signature.id = 9201;
    let button = |id: u64, label: &str, actions: Vec<Action>| {
        let mut b = Node::new(Kind::Button);
        b.id = id;
        *b.props.text_mut() = label.into();
        b.flows.push(ActionFlow { trigger: Trigger::OnTap, actions });
        b
    };
    let page = &mut p.pages[0];
    page.state.push(Variable::new("fileUrl", VarType::String, ""));
    page.state.push(Variable { is_list: true, ..Variable::new("selectedUsers", VarType::DocumentReference, "") });
    page.state.push(Variable::new("chat", VarType::Document, ""));
    page.root.children = vec![
        signature,
        button(9301, "Functions", vec![
            call("cloud_function_call", &[("name", "addNumbers"), ("arg:a", "1"), ("arg:b", "2")], Some("sum")),
            log("Sum: {{sum.data}}"),
            call("supabase_edge_function_call", &[("name", "greet"), ("arg:name", "Ada")], Some("greeting")),
            call("supabase_rpc_call", &[("function", "add_numbers"), ("arg:a", "3")], Some("rpcResult")),
        ]),
        button(9302, "Files", vec![
            call("upload_signature", &[("widget", "9201")], None),
            call("delete_data", &[("destination", "Firebase Storage"), ("url", "{{fileUrl}}")], None),
            call("delete_data", &[("destination", "Supabase Storage"), ("url", "{{fileUrl}}")], None),
        ]),
        button(9303, "Stream", vec![
            call("api_call", &[("call", "ChatStream"), ("arg:prompt", "Hello"), ("on_message", "onChunk"), ("on_error", "onStreamError"), ("on_close", "onStreamClosed"), ("key", "chat")], Some("streamingApiResult")),
        ]),
        button(9304, "Stop", vec![call("cancel_streaming_response", &[("key", "chat")], None)]),
        button(9305, "Share", vec![
            call("generate_current_page_link", &[], None),
            call("share", &[("text", "{{currentPageLink}}")], None),
        ]),
        button(9306, "Chat", vec![
            call("group_chat", &[("users", "{{selectedUsers}}"), ("navigate", "true")], Some("groupChat")),
            call("group_chat", &[("type", "Add Group Members"), ("chat", "{{groupChat}}"), ("users", "{{selectedUsers}}")], None),
            call("group_chat", &[("type", "Remove Group Members"), ("chat", "{{groupChat}}"), ("users_mode", "Single User"), ("users", "{{selectedUsers.first}}")], None),
        ]),
    ];
    let mut chat_room = Page::new("ChatRoom");
    chat_room.id = 9600;
    let mut chat_widget = Node::new(Kind::ChatPage);
    chat_widget.id = 9601;
    chat_room.root.children = vec![chat_widget];
    p.pages.push(chat_room);
    add_all_actions(&mut p);
    p
}

/// The rest of the catalogue's actions (crate::action::export), each with the service it needs, on a page of their own.
#[cfg(any(test, feature = "test-support"))]
pub fn add_all_actions(p: &mut Project) {
    for (key, value) in [
        (setting::algolia::ENABLED.key(), "true"), (&setting::algolia::APP_ID, "APPID"), (&setting::algolia::SEARCH_KEY, "search-key"),
        (setting::push::ENABLED.key(), "true"), (setting::onesignal::ENABLED.key(), "true"), (&setting::onesignal::APP_ID, "onesignal-app"), (&setting::onesignal::API_KEY, "onesignal-key"),
        (setting::stripe::ENABLED.key(), "true"), (&setting::stripe::PUBLISHABLE, "pk_test_123"), (&setting::stripe::SECRET, "sk_test_123"), (&setting::stripe::MERCHANT, "Online Actions"), (&setting::stripe::COUNTRY, "US"),
        (setting::braintree::ENABLED.key(), "true"), (&setting::braintree::TOKENIZATION_KEY, "sandbox_key"), (&setting::braintree::MERCHANT_ID, "merchant"), (&setting::braintree::PUBLIC_KEY, "public"), (&setting::braintree::PRIVATE_KEY, "private"),
        (setting::razorpay::ENABLED.key(), "true"), (&setting::razorpay::KEY_ID, "rzp_test_123"), (&setting::razorpay::TEST_SECRET, "rzp_secret_123"), (&setting::razorpay::BUSINESS_NAME, "Online Actions"),
        (setting::revenuecat::ENABLED.key(), "true"), (&setting::revenuecat::APPLE, "appl_key"), (&setting::revenuecat::GOOGLE, "goog_key"),
        (setting::admob::ENABLED.key(), "true"), (&setting::admob::ANDROID_APP, "ca-app-pub-1~1"), (&setting::admob::IOS_APP, "ca-app-pub-1~2"), (setting::admob::TEST_ADS.key(), "true"),
        (setting::gemini::ENABLED.key(), "true"), (&setting::gemini::API_KEY, "gemini-key"), (setting::gemini::WEB_KEY_RESTRICTED.key(), "true"),
        (setting::sqlite::ENABLED.key(), "true"), (&setting::sqlite::DATABASE, "golden/sqlite/online_actions.db"),
    ] {
        key.set(p, value);
    }
    p.app_state.push(Variable { is_list: true, ..Variable::new("tags", VarType::String, "[\"red\",\"green\"]") });
    p.collections.push(DataType { name: "items".into(), fields: vec![Variable::new("name", VarType::String, ""), Variable::new("count", VarType::Integer, "0"), Variable::new("owner", VarType::DocumentReference, "")], folder: String::new() });
    p.data_types.push(DataType { name: "notes".into(), fields: vec![Variable::new("id", VarType::Integer, ""), Variable::new("title", VarType::String, "")], folder: "Supabase".into() });
    p.api_calls.push(crate::editor::data::schema::ApiCall { name: "GetNotes".into(), url: "https://example.com/notes".into(), ..Default::default() });
    p.ai_agents.push(crate::editor::data::schema::AiAgent { name: "helper".into(), provider: "OPENAI".into(), model: "gpt-4o-mini".into(), ..Default::default() });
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
    let with_id = |kind: Kind, id: u64| { let mut n = Node::new(kind); n.id = id; n };
    let button = |id: u64, label: &str, actions: Vec<Action>| {
        let mut b = Node::new(Kind::Button);
        b.id = id;
        *b.props.text_mut() = label.into();
        b.flows.push(ActionFlow { trigger: Trigger::OnTap, actions });
        b
    };
    let mut boxes = with_id(Kind::CheckboxGroup, 9402);
    *boxes.props.options_mut() = vec!["One".into(), "Two".into()];
    let mut list = with_id(Kind::ListView, 9405);
    list.inspector.backend = Some(crate::editor::property::inspector::BackendQuery { kind: crate::editor::property::inspector::QueryKind::Api, source: "GetNotes".into(), ..Default::default() });
    list.children.push(Node::new(Kind::Text));
    let mut tab_bar = Node::new(Kind::TabBar);
    tab_bar.id = 9403;
    let page_id = 9500;
    let home = p.pages[0].id;
    let mut page = Page::new("ActionsPage");
    page.id = page_id;
    page.root.children = vec![
        with_id(Kind::TextField, 9401), boxes, tab_bar, with_id(Kind::GoogleMap, 9404), list,
        button(9501, "Firestore", vec![
            call("create_document", &[("collection", "items"), ("fields", "name: Apple\ncount: 3\nowner: {{currentOwner}}")], Some("createdItem")),
            call("update_document", &[("document", "{{createdItem.reference}}"), ("collection", "items"), ("fields", "count: 4")], None),
            call("delete_document", &[("document", "items/old")], None),
            call("read_document", &[("document", "items/old"), ("collection", "items")], Some("readItem")),
            call("query_collection", &[("collection", "items"), ("filter", "count > 2"), ("limit", "5")], Some("bigItems")),
        ]),
        button(9502, "Supabase", vec![
            call("insert_row", &[("table", "notes"), ("fields", "title: Hello")], Some("insertedRow")),
            call("update_row", &[("table", "notes"), ("filter", "id = 1"), ("fields", "title: Hi")], None),
            call("delete_row", &[("table", "notes"), ("filter", "id = 2")], None),
            call("query_rows", &[("table", "notes"), ("filter", "id > 0"), ("limit", "5")], Some("rows")),
        ]),
        button(9503, "Search", vec![
            call("sqlite_query", &[("query", "SELECT * FROM items")], None),
            call("refresh_database_request", &[("widget", "9405")], None),
            call("algolia_search", &[("index", "items"), ("term", "apple")], None),
            call("simple_search", &[("list", "tags"), ("term", "re")], None),
        ]),
        button(9504, "Sign in", vec![
            call("login", &[("email", "ada@example.com"), ("password", "secret"), ("then", &home.to_string())], None),
            call("create_account", &[("email", "ada@example.com"), ("password", "secret"), ("confirm", "secret")], None),
            call("reset_password", &[("email", "ada@example.com")], None),
            call("phone_sign_in", &[("phone", "+33600000000"), ("verify_page", &page_id.to_string())], None),
            call("verify_sms_code", &[("code", "123456"), ("then", &home.to_string())], None),
            call("update_email", &[("email", "new@example.com")], None),
            call("update_password", &[("password", "newsecret")], None),
            call("delete_user", &[], None),
            call("send_email_verification", &[], None),
            call("logout", &[("then", &home.to_string())], None),
        ]),
        button(9505, "Widgets", vec![
            call("expand_image", &[("image", "https://picsum.photos/400")], None),
            call("map_launcher", &[("title", "Paris")], None),
            call("tab_bar", &[("widget", "9403"), ("index", "1")], None),
            call("clear_text_fields", &[("widget", "9401")], None),
            call("set_form_field", &[("widget", "9401"), ("value", "Typed")], None),
            call("reset_form_fields", &[], None),
            call("multiselect", &[("widget", "9402")], None),
            call("color_picker", &[], None),
            call("walkthrough", &[], None),
            call("google_map", &[("widget", "9404")], None),
            call("update_text_scaling", &[("factor", "1.2")], None),
            call("update_app_badge_count", &[("count", "3")], None),
        ]),
        button(9506, "Media", vec![
            call("download_file", &[("url", "https://example.com/file.pdf"), ("filename", "file.pdf")], None),
            call("firebase_analytics", &[("event", "button_clicked")], None),
            call("upload_save_media", &[], None),
            call("clear_uploaded_data", &[], None),
            call("start_audio_recording", &[], None),
            call("stop_audio_recording", &[], None),
            call("trigger_push_notification", &[("title", "Hello"), ("message", "World"), ("page", &home.to_string())], None),
            call("onesignal", &[("email", "ada@example.com")], None),
        ]),
        button(9507, "Integrations", vec![
            call("stripe_payment", &[("email", "ada@example.com")], None),
            call("braintree", &[], None),
            call("razorpay", &[], None),
            call("revenuecat", &[("package", "monthly")], None),
            call("admob", &[("ad_unit", "ca-app-pub-1/2")], None),
            call("gemini", &[("prompt", "Hello")], None),
            call("ai_agent", &[("agent", "helper"), ("message", "Hello")], None),
            call("image_gen", &[("prompt", "A cat")], None),
            call("video_gen", &[("prompt", "A cat")], None),
            call("text_to_speech", &[("text", "Hello")], None),
            call("speech_to_text", &[("audio", "https://example.com/audio.m4a")], None),
        ]),
    ];
    page.state.push(Variable::new("currentOwner", VarType::DocumentReference, ""));
    p.pages.push(page);
    let tours = vec![crate::setting::visual::Tour { id: 1, name: "Intro".into(), page: page_id, steps: vec![crate::setting::visual::TourStep { id: 2, target: 9501, title: "Firestore".into(), description: "Writes items.".into(), placement: "Bottom".into(), ..Default::default() }], ..Default::default() }];
    setting::walk::TOURS.store(p, &tours);
}
