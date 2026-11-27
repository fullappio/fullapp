//! The rest of the left rail, as the original has it: Data Schema (Data Types and Enums), App Values (App State
//! and Environment Values), API Calls, App Events, AI Agents and Test Pilot. Texts, limits and rules come from
//! the original's program (see MECHANICS.md, "Left rail sections").

use crate::core::model::*;

pub use crate::core::model::schema::*;

// ---------------------------------------------------------------- data

// ---------------------------------------------------------------- rules

/// Original appEventNameValidator 0x1791c74 and validAppEventCharacters 0x1791e50.
pub fn event_name_error(name: &str, others: &[String]) -> Option<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Some("App event name cannot be empty".into());
    }
    let length = trimmed.encode_utf16().count();
    if length < 2 {
        return Some("App event name must be at least 2 characters long".into());
    }
    if length > 50 {
        return Some("App event name must be at most 50 characters long".into());
    }
    if name != trimmed {
        return Some("App event name cannot start or end with spaces".into());
    }
    if name.contains("  ") {
        return Some("App event name cannot contain consecutive spaces".into());
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == ' ') {
        return Some("App event name contains invalid characters. Only letters, numbers, underscores, and single spaces are allowed".into());
    }
    if others.iter().any(|o| o.eq_ignore_ascii_case(name)) {
        return Some(format!("Duplicate app event name: {name}"));
    }
    None
}

/// Names an enum can't take: Dart's built-in types and keywords (the original refuses some with
/// "Enum cannot be named \"…\"", 0x3f974e0; this list is estimated).
pub const RESERVED: &[&str] = &[
    "String", "int", "double", "bool", "num", "List", "Map", "Set", "Object", "dynamic", "Color", "DateTime", "Enum", "Type", "Function", "Future", "Stream",
    "Widget", "enum", "class", "void", "null", "true", "false", "var", "final", "const", "new", "this", "super", "switch", "case", "default", "if", "else",
    "for", "while", "do", "return", "in", "is", "as",
];

pub fn is_identifier(s: &str) -> bool {
    let mut c = s.chars();
    matches!(c.next(), Some(f) if f.is_ascii_alphabetic() || f == '_') && c.all(|x| x.is_ascii_alphanumeric() || x == '_')
}

pub fn enum_error(e: &EnumDef, all: &[EnumDef]) -> Option<String> {
    if e.name.trim().is_empty() {
        return Some("Enum name cannot be empty".into());
    }
    if !is_identifier(&e.name) {
        return Some("Enum names use letters, numbers and underscores and start with a letter".into());
    }
    if RESERVED.contains(&e.name.as_str()) {
        return Some(format!("Enum cannot be named \"{}\"", e.name));
    }
    if all.iter().filter(|o| o.name == e.name).count() > 1 {
        return Some(format!("Duplicate enum name: {}", e.name));
    }
    if e.values.is_empty() {
        return Some("Add at least one value".into());
    }
    for (i, v) in e.values.iter().enumerate() {
        if !is_identifier(v) {
            return Some(format!("\"{v}\" isn't a valid value name"));
        }
        if e.values[..i].contains(v) {
            return Some(format!("Duplicate enum value: {v}"));
        }
    }
    None
}

/// `[name]` placeholders in API URLs, headers and bodies are replaced by variable values.
/// `text` with each `{{env.<name>}}` replaced by that environment value in the active environment.
pub fn env_text(p: &Project, text: &str) -> String {
    let mut out = text.to_string();
    let env = env_name(&p.current_env);
    let k = crate::setting::project_setup::environment::model::environments(p).iter().position(|e| e == env).unwrap_or(0);
    for v in &p.env_values {
        out = out.replace(&format!("{{{{env.{}}}}}", v.name), v.values.get(k).map(String::as_str).unwrap_or(""));
    }
    out
}

pub fn fill_vars(text: &str, vars: &[(String, String)]) -> String {
    let mut out = text.to_string();
    for (k, v) in vars {
        out = out.replace(&format!("[{k}]"), v);
    }
    out
}

pub fn url_encode(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~[]".contains(&b) {
            o.push(b as char);
        } else {
            o.push_str(&format!("%{b:02X}"));
        }
    }
    o
}

/// The full address of a call: its group's base URL, the call's URL and its query parameters.
pub fn full_url(call: &ApiCall, group: Option<&ApiGroup>, vars: &[(String, String)]) -> String {
    let mut url = match group {
        Some(g) => format!("{}{}", g.base_url.trim_end_matches('/'), if call.url.starts_with('/') || call.url.is_empty() { call.url.clone() } else { format!("/{}", call.url) }),
        None => call.url.clone(),
    };
    url = fill_vars(&url, vars);
    let q: Vec<String> = call.query.iter().filter(|q| !q.key.is_empty()).map(|q| format!("{}={}", url_encode(&q.key), url_encode(&fill_vars(&q.value, vars)))).collect();
    if !q.is_empty() {
        url.push(if url.contains('?') { '&' } else { '?' });
        url.push_str(&q.join("&"));
    }
    url
}

/// JSON paths worth naming in a response ("Recommended"): `$.key`, `$.list[:].key`, up to 4 levels deep.
pub fn recommend_paths(v: &serde_json::Value) -> Vec<(String, String)> {
    fn short(x: &serde_json::Value) -> String {
        let s = x.to_string();
        if s.chars().count() > 40 {
            format!("{}…", s.chars().take(40).collect::<String>())
        } else {
            s
        }
    }
    fn walk(v: &serde_json::Value, path: String, depth: usize, out: &mut Vec<(String, String)>) {
        if out.len() >= 60 || depth > 4 {
            return;
        }
        match v {
            serde_json::Value::Object(m) => {
                for (k, x) in m {
                    let p = format!("{path}.{k}");
                    let sample = match x {
                        serde_json::Value::Array(a) => format!("list ({})", a.len()),
                        serde_json::Value::Object(_) => "object".into(),
                        other => short(other),
                    };
                    out.push((p.clone(), sample));
                    walk(x, p, depth + 1, out);
                }
            }
            serde_json::Value::Array(a) => {
                if let Some(first) = a.first() {
                    walk(first, format!("{path}[:]"), depth + 1, out);
                }
            }
            _ => {}
        }
    }
    let mut out = vec![];
    walk(v, "$".into(), 0, &mut out);
    out
}

/// Reads a JSON path (`$.a.b`, `$.list[0]`, `$.list[:].name`) from a value.
pub fn eval_path(v: &serde_json::Value, path: &str) -> Option<serde_json::Value> {
    let p = path.trim().strip_prefix('$')?;
    let mut cur = vec![v.clone()];
    let mut list = false;
    let mut rest = p;
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix('.') {
            let end = r.find(['.', '[']).unwrap_or(r.len());
            let key = &r[..end];
            cur = cur.into_iter().filter_map(|x| x.get(key).cloned()).collect();
            rest = &r[end..];
        } else if let Some(r) = rest.strip_prefix('[') {
            let end = r.find(']')?;
            let idx = &r[..end];
            if idx == ":" || idx == "*" {
                list = true;
                cur = cur.into_iter().flat_map(|x| x.as_array().cloned().unwrap_or_default()).collect();
            } else {
                let n: usize = idx.parse().ok()?;
                cur = cur.into_iter().filter_map(|x| x.get(n).cloned()).collect();
            }
            rest = &r[end + 1..];
        } else {
            return None;
        }
    }
    if list {
        Some(serde_json::Value::Array(cur))
    } else {
        cur.into_iter().next()
    }
}

// ---------------------------------------------------------------- editor state

#[derive(Clone, Default)]
pub struct ApiResult {
    pub running: bool,
    pub status: Option<u16>,
    pub millis: u64,
    pub body: String,
    pub error: String,
    pub url: String,
}

pub fn env_name(cur: &str) -> &str {
    if cur.is_empty() {
        ENVIRONMENTS[0]
    } else {
        cur
    }
}

// ---------------------------------------------------------------- API Calls

pub const IMPORT_API: &str = "import_api_definitions";

// ---------------------------------------------------------------- AI Agents

/// Original agent validator closure 0x1790e68 supplies maxCharacters=60;
/// 0x179243c supplies [a-zA-Z ]. Shared validator 0x3d058c checks length first.
/// The original snapshot's complete reserved-word table remains unresolved.
pub fn agent_name_error(name: &str) -> Option<&'static str> {
    let length = name.encode_utf16().count();
    if length == 0 { Some("Name cannot be empty") }
    else if length < 2 { Some("Name must be at least 2 characters long.") }
    else if length > 60 { Some("Name must be at most 60 characters long.") }
    else if name.starts_with(|c: char| c.is_ascii_digit()) { Some("First character can't be number.") }
    else if !name.chars().all(|c| c.is_ascii_alphabetic() || c == ' ') { Some("Name contains invalid character.") }
    else { None }
}

pub fn unused_agent_name(agents: &[AiAgent]) -> String {
    // Alphabetic suffixes keep locally generated draft names within the
    // original character set. Automatic naming is a local UI adapter.
    (0usize..).map(|mut index| {
        let mut suffix = String::new();
        loop {
            suffix.insert(0, char::from(b'A' + (index % 26) as u8));
            if index < 26 { break; }
            index = index / 26 - 1;
        }
        format!("Agent {suffix}")
    }).find(|name| !agents.iter().any(|agent| &agent.name == name)).unwrap()
}

// ---------------------------------------------------------------- code

pub fn dart_str(s: &str) -> String {
    format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'").replace('$', "\\$").replace('\n', "\\n").replace('\r', "\\r"))
}

/// `lib/backend/schema/enums/enums.dart`, with the original's enum helpers.
pub fn enums_file(p: &Project) -> Option<crate::export::codegen::CodeFile> {
    let names = &crate::export::codegen::Names::STANDARD;
    if p.enums.is_empty() {
        return None;
    }
    let mut t = String::from("import 'package:collection/collection.dart';\n\n");
    for e in &p.enums {
        t.push_str(&format!("enum {} {{\n", crate::export::codegen::pascal(&e.name)));
        for v in &e.values {
            t.push_str(&format!("  {v},\n"));
        }
        t.push_str("}\n\n");
    }
    t.push_str(&names.apply("extension «enum_extensions»<T extends Enum> on T {\n  String serialize() => name;\n}\n\nextension «enum_list_extensions»<T extends Enum> on Iterable<T> {\n  T? deserialize(String? value) =>\n      firstWhereOrNull((e) => e.serialize() == value);\n}\n\nT? deserializeEnum<T>(String? value) {\n"));
    // `if (T == X)`: a type compared as a value (`case (X):` is a type literal in a pattern, which the lints flag).
    for e in &p.enums {
        let n = crate::export::codegen::pascal(&e.name);
        t.push_str(&format!("  if (T == {n}) {{\n    return {n}.values.deserialize(value) as T?;\n  }}\n"));
    }
    t.push_str("  return null;\n}\n");
    Some(crate::export::codegen::CodeFile { path: "lib/backend/schema/enums/enums.dart".into(), text: t })
}

// lib/app_events/app_events.dart is written by codegen::app_events_file, which follows the
// original's generators (MECHANICS.md, "Decompiled app events").

pub fn dart_value(ty: VarType, v: &str) -> String {
    match ty {
        VarType::Integer => v.trim().parse::<i64>().unwrap_or(0).to_string(),
        VarType::Double => format!("{:?}", v.trim().parse::<f64>().unwrap_or(0.0)),
        VarType::Boolean => (v.trim() == "true").to_string(),
        _ => dart_str(v),
    }
}

pub fn dart_simple(ty: VarType) -> &'static str {
    match ty {
        VarType::Integer => "int",
        VarType::Double => "double",
        VarType::Boolean => "bool",
        _ => "String",
    }
}

/// `lib/environment_values.dart`: the values of the current environment.
pub fn env_file(p: &Project) -> Option<crate::export::codegen::CodeFile> {
    let names = &crate::export::codegen::Names::STANDARD;
    let cur = env_name(&p.current_env);
    let environments = crate::setting::project_setup::environment::model::environments(p);
    let k = environments.iter().position(|e| e == cur).unwrap_or(0);
    let mut t = format!("class {dev_environment} {{\n  static const String currentEnvironment = {locale};\n\n  static final {dev_environment} _instance = {dev_environment}._internal();\n  factory {dev_environment}() => _instance;\n  {dev_environment}._internal();\n",locale=crate::localization::dart_string(cur), dev_environment = names.dev_environment);
    t.push_str(&format!("  static const bool testMode = {};\n",crate::core::project_setting::env::TEST_MODE.on(p)));
    for v in &p.env_values {
        let val = v.values.get(k).cloned().unwrap_or_default();
        let n = crate::export::codegen::camel(&v.name);
        if v.private {
            t.push_str(&format!("\n  // Private: kept out of the app; read it from your backend.\n  final {} {n} = {};\n", dart_simple(v.ty), dart_value(v.ty, "")));
        } else {
            t.push_str(&format!("\n  final {} {n} = {};\n", dart_simple(v.ty), dart_value(v.ty, &val)));
        }
    }
    t.push_str("}\n");
    Some(crate::export::codegen::CodeFile { path: "lib/environment_values.dart".into(), text: t })
}

pub const API_BASE: &str = r#"import 'dart:convert';

import 'package:http/http.dart' as http;

class ApiCallResponse {
  const ApiCallResponse(this.jsonBody, this.headers, this.statusCode, {this.bodyText = ''});

  final dynamic jsonBody;
  final Map<String, String> headers;
  final int statusCode;
  final String bodyText;

  bool get succeeded => statusCode >= 200 && statusCode < 300;
}

/// Reads a JSON path such as `$.data[:].name`.
dynamic getJsonField(dynamic json, String path) {
  final parts = <String>[];
  final re = RegExp(r'\.([^.\[]+)|\[([^\]]+)\]');
  for (final m in re.allMatches(path)) {
    parts.add(m.group(1) ?? '[${m.group(2)}]');
  }
  dynamic walk(dynamic v, int i) {
    if (i >= parts.length || v == null) return v;
    final p = parts[i];
    if (p == '[:]' || p == '[*]') {
      return v is List ? v.map((e) => walk(e, i + 1)).toList() : null;
    }
    if (p.startsWith('[')) {
      final n = int.tryParse(p.substring(1, p.length - 1));
      return v is List && n != null && n < v.length ? walk(v[n], i + 1) : null;
    }
    return v is Map ? walk(v[p], i + 1) : null;
  }

  return walk(json, 0);
}

class ApiManager {
  static final Map<String, ApiCallResponse> _cache = {};

  static Future<ApiCallResponse> makeApiCall({
    required String method,
    required String url,
    Map<String, String> headers = const {},
    String? body,
    bool decodeJson = true,
    bool cache = false,
  }) async {
    final key = '$method $url $body';
    if (cache && _cache.containsKey(key)) {
      return _cache[key]!;
    }
    final request = http.Request(method, Uri.parse(url));
    request.headers.addAll(headers);
    if (body != null) {
      request.body = body;
    }
    final streamed = await request.send();
    final response = await http.Response.fromStream(streamed);
    dynamic json;
    if (decodeJson) {
      try {
        json = jsonDecode(response.body);
      } catch (_) {}
    }
    final result = ApiCallResponse(json, response.headers, response.statusCode, bodyText: response.body);
    if (cache) {
      _cache[key] = result;
    }
    return result;
  }
}
"#;

/// `lib/backend/api_requests/api_calls.dart`: one class per call, with its JSON paths as getters.
pub fn api_file(p: &Project) -> Option<crate::export::codegen::CodeFile> {
    if p.api_calls.is_empty() {
        return None;
    }
    let mut t = String::from(API_BASE);
    // A call processing a streaming response (crate::action::online): the response keeps the stream, which
    // getStreamedResponse opens (fetch_client on the web), and ApiManager keeps the subscriptions by key.
    if crate::action::online::has_streaming_api(p) {
        t = t.replacen("import 'dart:convert';\n", "import 'dart:async';\nimport 'dart:convert';\n", 1)
            .replacen("import 'package:http/http.dart' as http;\n", "import 'package:http/http.dart' as http;\n\nimport 'api_streaming.dart';\nimport 'get_streamed_response.dart';\n\nexport 'api_streaming.dart' show ResponseStreamMessage;\n", 1)
            .replacen("  const ApiCallResponse(this.jsonBody, this.headers, this.statusCode, {this.bodyText = ''});", "  const ApiCallResponse(this.jsonBody, this.headers, this.statusCode, {this.bodyText = '', this.streamedResponse});", 1)
            .replacen("  final String bodyText;\n", "  final String bodyText;\n  final http.StreamedResponse? streamedResponse;\n", 1)
            .replacen("class ApiManager {\n", &format!("class ApiManager {{\n{}", crate::action::online::API_MANAGER_STREAMING), 1)
            .replacen("    bool cache = false,\n  }) async {\n", "    bool cache = false,\n    bool isStreamingApi = false,\n  }) async {\n", 1)
            .replacen("    final streamed = await request.send();\n", "    if (isStreamingApi) {\n      final streamed = await getStreamedResponse(request);\n      return ApiCallResponse(null, streamed.headers, streamed.statusCode, streamedResponse: streamed);\n    }\n    final streamed = await request.send();\n", 1);
    }
    for saved in &p.api_calls {
        let mut connected=saved.clone();
        if connected.group=="Supabase" {
            let url=crate::setting::integration::supabase::page::api_url(p);
            if let Some((_,path))=connected.url.split_once("/rest/v1/") {connected.url=format!("{}/rest/v1/{path}",url.trim_end_matches('/'));}
            for header in &mut connected.headers {if header.key.eq_ignore_ascii_case("apikey") {header.value=crate::setting::integration::supabase::page::api_key(p);}}
        }
        let c=&connected;
        let class = format!("{}Call", crate::export::codegen::pascal(&c.name));
        let group = p.api_groups.iter().find(|g| g.name == c.group);
        let mut params = vec![];
        for v in &c.variables {
            let n = crate::export::codegen::camel(&v.name);
            if v.is_list {
                params.push(format!("List<{}>? {n}", dart_simple(v.ty)));
            } else if v.default.is_empty() {
                params.push(format!("{}? {n}", dart_simple(v.ty)));
            } else {
                params.push(format!("{} {n} = {}", dart_simple(v.ty), dart_value(v.ty, &v.default)));
            }
        }
        let fill = |s: &str| -> String {
            let mut out = s.replace('\\', "\\\\").replace('\'', "\\'").replace('$', "\\$").replace('\n', "\\n").replace('\r', "\\r");
            for v in &c.variables {
                out = out.replace(&format!("[{}]", v.name), &format!("${{{}}}", crate::export::codegen::camel(&v.name)));
            }
            // An environment value ({{env.apiBaseUrl}}: Settings › Dev Environments), read from the environment's class.
            for v in &p.env_values {
                out = out.replace(&format!("{{{{env.{}}}}}", v.name), &format!("${{{}().{}}}", crate::export::codegen::Names::STANDARD.dev_environment, crate::export::codegen::camel(&v.name)));
            }
            format!("'{out}'")
        };
        let url = full_url(c, group, &[]);
        let sig = if params.is_empty() { String::new() } else { format!("{{\n    {},\n  }}", params.join(",\n    ")) };
        t.push_str(&format!("\nclass {class} {{\n  static Future<ApiCallResponse> call({sig}) async {{\n"));
        let mut headers: Vec<KeyValue> = group.map(|g| g.headers.clone()).unwrap_or_default();
        headers.extend(c.headers.iter().cloned());
        t.push_str(&format!("    return ApiManager.makeApiCall(\n      method: '{}',\n      url: {},\n      headers: {{\n", c.method, fill(&url)));
        for h in headers.iter().filter(|h| !h.key.is_empty()) {
            t.push_str(&format!("        {}: {},\n", dart_str(&h.key), fill(&h.value)));
        }
        let with_body = !matches!(c.method.as_str(), "GET" | "HEAD") && c.body_type != "None";
        if with_body && c.body_type == "JSON" && !headers.iter().any(|h| h.key.eq_ignore_ascii_case("content-type")) {
            t.push_str("        'Content-Type': 'application/json',\n");
        }
        t.push_str("      },\n");
        if with_body && !c.body.is_empty() {
            t.push_str(&format!("      body: {},\n", fill(&c.body)));
        }
        let streaming = if c.streaming { "      isStreamingApi: true,\n" } else { "" };
        t.push_str(&format!("      decodeJson: {},\n      cache: {},\n{streaming}    );\n  }}\n", c.decode_json, c.cache));
        for jp in c.json_paths.iter().filter(|j| !j.key.is_empty()) {
            t.push_str(&format!("\n  static dynamic {}(dynamic response) => getJsonField(response, r'{}');\n", crate::export::codegen::camel(&jp.key), jp.value.replace('\'', "")));
        }
        // The response parsed into its Data Type (Best practices › Typed data).
        if let Some(dt) = p.data_types.iter().find(|d| !c.response_data_type.is_empty() && d.name == c.response_data_type) {
            let class = format!("{}Struct", crate::export::codegen::pascal(&dt.name));
            t.push_str(&format!("\n  static {class}? dataType(dynamic response) => response is Map<String, dynamic> ? {class}.fromMap(response) : null;\n"));
        }
        t.push_str("}\n");
    }
    // What the calls use: the environment values in their URLs, the Data Types their responses are parsed into.
    let mut imports = String::new();
    if p.api_calls.iter().any(|c| p.api_groups.iter().filter(|g| g.name == c.group).map(|g| g.base_url.as_str()).chain([c.url.as_str()]).chain(c.headers.iter().map(|h| h.value.as_str())).chain(c.body.lines()).any(|s| s.contains("{{env."))) {
        imports.push_str("import '/environment_values.dart';\n");
    }
    for dt in p.data_types.iter().filter(|d| p.api_calls.iter().any(|c| c.response_data_type == d.name)) {
        imports.push_str(&format!("import '/backend/schema/structs/{}_struct.dart';\n", crate::export::codegen::snake(&dt.name)));
    }
    if !imports.is_empty() {
        t = t.replacen("import 'package:http/http.dart' as http;\n", &format!("import 'package:http/http.dart' as http;\n\n{imports}"), 1);
    }
    Some(crate::export::codegen::CodeFile { path: "lib/backend/api_requests/api_calls.dart".into(), text: t })
}

/// `lib/ai_agents/ai_agents.dart`: each agent's settings.
pub fn agents_file(p: &Project) -> Option<crate::export::codegen::CodeFile> {
    let names = &crate::export::codegen::Names::STANDARD;
    if p.ai_agents.is_empty() {
        return None;
    }
    let mut t = String::from(&names.apply("/// Saved AI agent configuration. Provider deployment is configured separately.\nclass «ai_agent» {\n  const «ai_agent»({\n    required this.name,\n    required this.provider,\n    required this.model,\n    required this.systemMessage,\n    required this.temperature,\n    required this.topP,\n    required this.maxTokens,\n    required this.responseType,\n    required this.inputTypes,\n    this.preloadedMessages = const [],\n  });\n\n  final String name;\n  final String provider;\n  final String model;\n  final String systemMessage;\n  final double temperature;\n  final double topP;\n  final int maxTokens;\n  final String responseType;\n  final List<String> inputTypes;\n  final List<Map<String, String>> preloadedMessages;\n}\n\nconst «ai_agents» = <String, «ai_agent»>{\n"));
    for a in &p.ai_agents {
        let mut inputs = vec!["'TEXT'".to_string()];
        for (on, n) in [(a.image, "IMAGE"), (a.audio && a.provider == "GOOGLE", "AUDIO"), (a.video && a.provider == "GOOGLE", "VIDEO"), (a.pdf && a.provider != "OPENAI", "PDF")] {
            if on {
                inputs.push(format!("'{n}'"));
            }
        }
        let pre: Vec<String> = a.preloaded.iter().map(|m| format!("{{'role': {}, 'content': {}}}", dart_str(&m.key), dart_str(&m.value))).collect();
        t.push_str(&format!(
            "  {}: {ai_agent}(\n    name: {},\n    provider: '{}',\n    model: {},\n    systemMessage: {},\n    temperature: {:?},\n    topP: {:?},\n    maxTokens: {},\n    responseType: '{}',\n    inputTypes: [{}],\n    preloadedMessages: [{}],\n  ),\n",
            dart_str(&a.name),
            dart_str(&a.name),
            a.provider,
            dart_str(&a.model),
            dart_str(&a.system_message),
            a.temperature as f64,
            a.top_p as f64,
            a.max_tokens,
            a.response_type,
            inputs.join(", "),
            pre.join(", "),
            ai_agent = names.ai_agent,
        ));
    }
    t.push_str("};\n");
    Some(crate::export::codegen::CodeFile { path: "lib/ai_agents/ai_agents.dart".into(), text: t })
}

/// `integration_test/test_pilot_test.dart`: each Test Pilot test as a Flutter integration test to fill in.
pub fn tests_file(p: &Project) -> Option<crate::export::codegen::CodeFile> {
    if p.test_groups.iter().all(|g| g.tests.is_empty()) {
        return None;
    }
    let mut t = String::from("import 'package:flutter_test/flutter_test.dart';\nimport 'package:integration_test/integration_test.dart';\n\nvoid main() {\n  IntegrationTestWidgetsFlutterBinding.ensureInitialized();\n");
    for g in &p.test_groups {
        t.push_str(&format!("\n  group({}, () {{\n", dart_str(&g.name)));
        for test in &g.tests {
            let desc = crate::editor::test_pilot::instructions(p, test);
            t.push_str(&format!("    testWidgets({}, (tester) async {{\n", dart_str(&test.name)));
            for l in desc.lines() {
                t.push_str(&format!("      // {l}\n"));
            }
            let entry = test.entry_page.and_then(|id| p.page(id)).map(|page| page.route.as_str()).unwrap_or("App default");
            t.push_str(&format!("      // Entry page {}\n      // Restart before test {}\n", entry, test.restart_before_test));
            for line in test.expected_outcome.lines() {
                t.push_str(&format!("      // Expected outcome {line}\n"));
            }
            if test.disabled { t.push_str("      // Disabled in Test Pilot.\n"); }
            t.push_str("      // TODO: pump the app and follow the steps above.\n    }, skip: true); // Implement the steps before enabling this template.\n");
        }
        t.push_str("  });\n");
    }
    t.push_str("}\n");
    Some(crate::export::codegen::CodeFile { path: "integration_test/test_pilot_test.dart".into(), text: t })
}

pub fn extra_files(p: &Project) -> Vec<crate::export::codegen::CodeFile> {
    [enums_file(p), env_file(p), api_file(p), agents_file(p), tests_file(p)].into_iter().flatten().collect()
}

/// Every section filled in, for tests and the export check.
pub fn fill_sample(p: &mut Project) {
    p.enums.push(EnumDef { name: "TaskStatus".into(), values: vec!["todo".into(), "doing".into(), "done".into()], folder: "Tasks".into() });
    p.schema_folders.push("Tasks".into());
    p.env_values.push(EnvValue { name: "apiBase".into(), ty: VarType::String, private: false, values: vec!["https://api.example.com".into(), "https://dev.example.com".into()] });
    p.env_values.push(EnvValue { name: "secretKey".into(), ty: VarType::String, private: true, values: vec!["s3cr3t".into(), "dev".into()] });
    p.api_groups.push(ApiGroup { name: "Todos".into(), base_url: "https://jsonplaceholder.typicode.com".into(), headers: vec![kv("Accept", "application/json")] });
    p.api_calls.push(ApiCall {
        name: "Get Todo".into(),
        group: "Todos".into(),
        url: "/todos/[id]".into(),
        variables: vec![ApiVariable { name: "id".into(), ty: VarType::Integer, default: "1".into(), ..Default::default() }],
        json_paths: vec![kv("title", "$.title"), kv("done", "$.completed")],
        ..Default::default()
    });
    p.api_calls.push(ApiCall {
        name: "Create Post".into(),
        method: "POST".into(),
        url: "https://jsonplaceholder.typicode.com/posts".into(),
        body: "{\"title\": \"[title]\", \"price\": \"$5\"}".into(),
        variables: vec![ApiVariable { name: "title".into(), ..Default::default() }],
        ..Default::default()
    });
    p.app_events.push(AppEvent { name: "Cart Updated".into(), description: "Sent when the cart changes.".into(), ..Default::default() });
    p.app_events.push(AppEvent { name: "user_signed_out".into(), scope: "GLOBAL".into(), handler: "onSignOut".into(), wait: true, ..Default::default() });
    p.ai_agents.push(AiAgent { name: "Support Bot".into(), preloaded: vec![kv("user", "Hi"), kv("assistant", "Hello! How can I help?")], image: true, ..Default::default() });
    p.test_groups.push(TestGroup { name: "Sign in".into(), tests: vec![PilotTest { name: "Signs in".into(), description: "Type {{email}} and tap Sign in.\nThe Home page shows.".into(), params: vec![kv("email", "me@example.com")], ..Default::default() }], ..Default::default() });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_names() {
        assert_eq!(event_name_error("", &[]).as_deref(), Some("App event name cannot be empty"));
        assert!(event_name_error(" x", &[]).unwrap().contains("at least 2"));
        assert!(event_name_error(" xy", &[]).unwrap().contains("start or end"));
        assert!(event_name_error("\txy", &[]).unwrap().contains("start or end"));
        assert!(event_name_error(" \t ", &[]).unwrap().contains("cannot be empty"));
        assert!(event_name_error("x", &[]).unwrap().contains("at least 2"));
        assert!(event_name_error("a-b", &[]).unwrap().contains("invalid characters"));
        assert!(event_name_error("a  b", &[]).unwrap().contains("consecutive spaces"));
        assert!(event_name_error(&"a".repeat(51), &[]).unwrap().contains("at most 50"));
        assert!(event_name_error("Cart Updated", &[]).is_none());
        assert!(event_name_error("Cart", &["cart".into()]).is_some());
    }

    #[test]
    fn event_payloads_and_pilot_definitions_keep_documented_defaults_and_export() {
        let legacy: PilotTest = serde_json::from_str(r#"{"name":"Legacy","description":"Tap Save"}"#).unwrap();
        assert!(!legacy.disabled && !legacy.restart_before_test);
        assert!(legacy.entry_page.is_none() && legacy.expected_outcome.is_empty());
        let mut project = Project::blank("Events");
        project.app_events.push(AppEvent {
            name: "Cart Updated".into(), data_type: "Cart".into(), nullable: false,
            scope: "GLOBAL".into(), ..Default::default()
        });
        assert!(project.app_events[0].wait);
        let code = crate::export::codegen::all_files(&project).into_iter().find(|f| f.path == "lib/app_events/app_events.dart").unwrap().text;
        assert!(code.contains("class CartUpdated extends AppEvent"));
        assert!(code.contains("required super.timestamp}) : super(scope: AppEventScope.GLOBAL)"));
        assert!(code.find("_localEvents.add(event)").unwrap() < code.find("handleGlobalEvent(event, context)").unwrap());
        let test = PilotTest {
            name: "Save profile".into(), entry_page: Some(project.pages[0].id),
            expected_outcome: "Profile updated".into(), restart_before_test: true,
            ..Default::default()
        };
        project.test_groups.push(TestGroup { name: "Profile".into(), tests: vec![test], ..Default::default() });
        let code = tests_file(&project).unwrap().text;
        assert!(code.contains("// Expected outcome Profile updated"));
        assert!(code.contains("// Restart before test true"));
        let restored: Project = serde_json::from_str(&serde_json::to_string(&project).unwrap()).unwrap();
        assert_eq!(restored, project);
    }

    #[test]
    fn enum_rules() {
        let a = EnumDef { name: "Status".into(), values: vec!["a".into(), "b".into()], ..Default::default() };
        assert!(enum_error(&a, &[a.clone()]).is_none());
        assert!(enum_error(&a, &[a.clone(), a.clone()]).unwrap().starts_with("Duplicate enum name"));
        let s = EnumDef { name: "String".into(), values: vec!["a".into()], ..Default::default() };
        assert_eq!(enum_error(&s, &[s.clone()]).as_deref(), Some("Enum cannot be named \"String\""));
        let d = EnumDef { name: "X".into(), values: vec!["a".into(), "a".into()], ..Default::default() };
        assert!(enum_error(&d, &[d.clone()]).unwrap().contains("Duplicate enum value"));
    }

    #[test]
    fn api_urls_and_paths() {
        let g = ApiGroup { name: "G".into(), base_url: "https://x.io/".into(), headers: vec![] };
        let c = ApiCall { url: "users/[id]".into(), query: vec![kv("q", "a b")], ..Default::default() };
        assert_eq!(full_url(&c, Some(&g), &[("id".into(), "7".into())]), "https://x.io/users/7?q=a%20b");
        let j: serde_json::Value = serde_json::from_str(r#"{"data":[{"name":"A"},{"name":"B"}],"n":2}"#).unwrap();
        assert_eq!(eval_path(&j, "$.data[:].name").unwrap(), serde_json::json!(["A", "B"]));
        assert_eq!(eval_path(&j, "$.data[1].name").unwrap(), serde_json::json!("B"));
        assert!(recommend_paths(&j).iter().any(|p| p.0 == "$.data[:].name"));
    }

    #[test]
    fn generated_files_are_balanced() {
        let mut p = Project::blank("x");
        fill_sample(&mut p);
        // App events moved to codegen::app_events_file; it is checked here with the others.
        let mut files = extra_files(&p);
        assert_eq!(files.len(), 5);
        files.extend(crate::export::codegen::all_files(&p).into_iter().filter(|f| f.path == "lib/app_events/app_events.dart"));
        assert_eq!(files.len(), 6);
        for f in files {
            let mut depth = 0i32;
            let mut in_str = false;
            for ch in f.text.chars() {
                match ch {
                    '\'' => in_str = !in_str,
                    '{' | '(' | '[' if !in_str => depth += 1,
                    '}' | ')' | ']' if !in_str => depth -= 1,
                    _ => {}
                }
            }
            assert_eq!(depth, 0, "{}", f.path);
        }
    }
}
