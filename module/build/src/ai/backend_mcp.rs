use crate::core::model::{DataType, Project, VarType, Variable};
use crate::core::project_setting::{
    appwrite as aw_set, auth as auth_set, deploy as deploy_set, firebase as fb_set,
    push as push_set, sqlite as sq_set, supabase as sb_set,
};
use crate::setting::app_setting::{
    admin_access, auth as auth_cfg, mobile_deployment, push as push_cfg,
};
use crate::setting::integration::admin::{
    self, Column, Conn, FunctionSpec, Item, Kind, Table, TableSchema,
};
use crate::setting::integration::sqlite::{self, SqlQuery};
use base64::Engine;
use fullapp_build_core::setting::app_setting::push_deploy;
use fullapp_module::mcp::{McpContext, McpTool, McpTools};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

pub const TOOLS: McpTools = McpTools {
    prefix: "backend",
    list: mcp_list,
    call: mcp_call,
};

fn tools_schema() -> Value {
    let backend = json!({
        "type": "string",
        "enum": ["firebase", "supabase", "appwrite", "sqlite"],
        "description": "Target backend: firebase, supabase, appwrite, or sqlite."
    });
    let column = json!({
        "type": "object",
        "properties": {
            "name": { "type": "string" },
            "type": { "type": "string", "description": "Column type: string, integer, double, boolean, datetime, json, etc." },
            "required": { "type": "boolean" },
            "is_list": { "type": "boolean" },
            "default": { "type": "string" }
        },
        "required": ["name", "type"]
    });
    let sqlite_field = json!({
        "type": "object",
        "properties": {
            "name": { "type": "string" },
            "type": { "type": "string" },
            "is_list": { "type": "boolean" },
            "nullable": { "type": "boolean" }
        },
        "required": ["name"]
    });
    json!([
        {
            "name": "status",
            "description": "Complete summary of all four backends (firebase, supabase, appwrite, sqlite), plus top-level app_store, auth, and push status blocks with all prerequisite issues.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "list_tables",
            "description": "List live and project-defined tables or collections for a backend, with row/document counts when admin access is ready.",
            "inputSchema": {
                "type": "object",
                "properties": { "backend": backend },
                "required": ["backend"]
            }
        },
        {
            "name": "get_table_schema",
            "description": "Return the columns/fields of a table or collection from the live backend and/or project.json.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "backend": backend,
                    "table": { "type": "string", "description": "Table or collection name (for Appwrite, 'collection' or 'database/collection')." },
                    "database": { "type": "string", "description": "Optional Appwrite database ID." }
                },
                "required": ["backend", "table"]
            }
        },
        {
            "name": "create_table",
            "description": "Create a table or collection on the live backend and update project.json (collections for Firebase, Supabase/Appwrite Data Types, SQLite .db file). Set local_only: true to update project.json only when a cloud backend has no admin access.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "backend": backend,
                    "name": { "type": "string" },
                    "columns": { "type": "array", "items": column },
                    "database": { "type": "string", "description": "Optional Appwrite database ID." },
                    "local_only": { "type": "boolean", "description": "If true on a cloud backend, update only project.json without calling the live API." }
                },
                "required": ["backend", "name", "columns"]
            }
        },
        {
            "name": "alter_table",
            "description": "Add columns, drop columns, or rename a table/collection on the live backend and update project.json.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "backend": backend,
                    "table": { "type": "string" },
                    "add_columns": { "type": "array", "items": column },
                    "drop_columns": { "type": "array", "items": { "type": "string" } },
                    "rename": { "type": "string" },
                    "database": { "type": "string" },
                    "local_only": { "type": "boolean" }
                },
                "required": ["backend", "table"]
            }
        },
        {
            "name": "delete_table",
            "description": "Drop a table or collection on the live backend and remove it from project.json.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "backend": backend,
                    "table": { "type": "string" },
                    "database": { "type": "string" },
                    "local_only": { "type": "boolean" }
                },
                "required": ["backend", "table"]
            }
        },
        {
            "name": "query_rows",
            "description": "Read rows/documents from a table or collection, or run a SQL query on Supabase or SQLite.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "backend": backend,
                    "table": { "type": "string" },
                    "sql": { "type": "string" },
                    "database": { "type": "string" }
                },
                "required": ["backend"]
            }
        },
        {
            "name": "run_sql",
            "description": "Execute SQL (DDL, migrations, RLS policies, RPC functions, queries) on Supabase or SQLite. On Supabase, refreshes SCHEMA_JSON and Supabase Data Types when a secret key is stored.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "backend": backend,
                    "sql": { "type": "string" }
                },
                "required": ["backend", "sql"]
            }
        },
        {
            "name": "upsert_row",
            "description": "Insert (when id is omitted) or update (when id is given) a row or document on Firebase, Supabase, Appwrite, or SQLite.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "backend": backend,
                    "table": { "type": "string" },
                    "id": { "type": ["string", "integer"] },
                    "values": { "type": "object" },
                    "database": { "type": "string" }
                },
                "required": ["backend", "table", "values"]
            }
        },
        {
            "name": "delete_row",
            "description": "Delete a row or document by id on Firebase, Supabase, Appwrite, or SQLite.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "backend": backend,
                    "table": { "type": "string" },
                    "id": { "type": ["string", "integer"] },
                    "database": { "type": "string" }
                },
                "required": ["backend", "table", "id"]
            }
        },
        {
            "name": "list_functions",
            "description": "List live and project-defined Cloud/Edge/Appwrite functions, or named SQLite read_queries and update_queries.",
            "inputSchema": {
                "type": "object",
                "properties": { "backend": backend },
                "required": ["backend"]
            }
        },
        {
            "name": "deploy_function",
            "description": "Create or deploy a Cloud/Edge/Appwrite function (saving its code into custom_code for Firebase/Supabase), or create/update a named SQLite read or update query.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "backend": backend,
                    "name": { "type": "string" },
                    "code": { "type": "string", "description": "Function source code, or SQL statement for SQLite." },
                    "runtime": { "type": "string" },
                    "verify_jwt": { "type": "boolean" },
                    "query_kind": { "type": "string", "enum": ["read", "update"], "description": "For SQLite: whether the named query is a read or update query (auto-detected if omitted)." },
                    "variables": { "type": "array", "items": sqlite_field, "description": "For SQLite: declared ${var} parameters." },
                    "output_columns": { "type": "array", "items": sqlite_field, "description": "For SQLite read queries: output column definitions." },
                    "local_only": { "type": "boolean" }
                },
                "required": ["backend", "name", "code"]
            }
        },
        {
            "name": "delete_function",
            "description": "Delete a live function (and its custom_code entry for Firebase/Supabase), or delete a named SQLite query.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "backend": backend,
                    "name": { "type": "string" },
                    "local_only": { "type": "boolean" }
                },
                "required": ["backend", "name"]
            }
        },
        {
            "name": "invoke_function",
            "description": "Invoke a live Cloud/Edge/Appwrite function with a JSON payload, or execute a named SQLite query by binding ${var} parameters from payload.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "backend": backend,
                    "name": { "type": "string" },
                    "payload": { "type": "object" }
                },
                "required": ["backend", "name"]
            }
        },
        {
            "name": "storage",
            "description": "Manage storage buckets and files: list_buckets, create_bucket, delete_bucket, list_files, upload_file, delete_file.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "backend": backend,
                    "action": { "type": "string", "enum": ["list_buckets", "create_bucket", "delete_bucket", "list_files", "upload_file", "delete_file"] },
                    "bucket": { "type": "string" },
                    "public": { "type": "boolean" },
                    "path": { "type": "string" },
                    "content_base64": { "type": "string" },
                    "content_text": { "type": "string" },
                    "content_type": { "type": "string" },
                    "file_id": { "type": "string" }
                },
                "required": ["backend", "action"]
            }
        },
        {
            "name": "users",
            "description": "Manage authentication users on a backend: list, create, or delete.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "backend": backend,
                    "action": { "type": "string", "enum": ["list", "create", "delete"] },
                    "email": { "type": "string" },
                    "password": { "type": "string" },
                    "id": { "type": ["string", "integer"] }
                },
                "required": ["backend", "action"]
            }
        },
        {
            "name": "secrets",
            "description": "Manage backend secrets / function environment variables: list, set, or delete.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "backend": backend,
                    "action": { "type": "string", "enum": ["list", "set", "delete"] },
                    "name": { "type": "string" },
                    "value": { "type": "string" }
                },
                "required": ["backend", "action"]
            }
        },
        {
            "name": "rules",
            "description": "Read or deploy Firestore Security Rules.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "backend": backend,
                    "action": { "type": "string", "enum": ["get", "deploy"] },
                    "rules": { "type": "string" }
                },
                "required": ["backend", "action"]
            }
        },
        {
            "name": "send_push",
            "description": "Send a push notification via Firebase FCM or Appwrite Messaging.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "backend": backend,
                    "title": { "type": "string" },
                    "body": { "type": "string" },
                    "target": { "type": "string", "description": "FCM topic/device token or Appwrite target/topic ID." }
                },
                "required": ["backend", "title", "body", "target"]
            }
        },
        {
            "name": "configure",
            "description": "Read (when settings is omitted) or update non-credential backend settings in project.json (Firebase region/database_id/remote_config/crashlytics/app_check/perf/push.* + remote_config parameters; Supabase bucket/private_bucket/signed_expiry/auth_redirect/schema; Appwrite database_id/bucket/redirect_url; SQLite enabled/name/database).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "backend": backend,
                    "settings": { "type": "object" },
                    "remote_config": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "name": { "type": "string" },
                                "type": { "type": "string" },
                                "default": { "type": "string" }
                            },
                            "required": ["name", "type"]
                        }
                    }
                },
                "required": ["backend"]
            }
        },
        {
            "name": "app_store_status",
            "description": "Return Mobile Deployment App Store & Google Play readiness (Team ID, App ID, APNs key, Google iOS Client ID, Android SHA-256, sync state) plus all App Store, Authentication, and Push Notifications prerequisite issues.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "app_store_configure",
            "description": "Configure non-secret Mobile Deployment App Store / Play fields (team_id, app_id, apns_key_id, apns_sandbox, google_ios_client_id, android_sha256, version, build, track) and run 1-click environment sync (sync defaults to true). Private key files (.p8, service account JSON, keystore) stay on disk and are never accepted here.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "team_id": { "type": "string", "description": "10-character Apple Developer Team ID." },
                    "app_id": { "type": "string", "description": "10-digit App Store Connect App ID." },
                    "apns_key_id": { "type": "string", "description": "Apple APNs Key ID." },
                    "apns_sandbox": { "type": "boolean", "description": "Use APNs development/sandbox environment." },
                    "google_ios_client_id": { "type": "string", "description": "iOS Google OAuth Client ID (registers reversed URL scheme in Info.plist)." },
                    "android_sha256": { "type": "string", "description": "Android signing SHA-256 fingerprint (synced with Dynamic Links)." },
                    "version": { "type": "string", "description": "App version (x.y.z or x.y.z+n)." },
                    "build": { "type": "string", "description": "Numeric build number." },
                    "track": { "type": "string", "enum": ["internal", "alpha", "beta", "production"], "description": "Google Play release track." },
                    "sync": { "type": "boolean", "description": "Run sync_all_environments after updating settings (default: true)." }
                }
            }
        },
        {
            "name": "auth_configure",
            "description": "Configure Authentication settings (enabled, backend, platforms, providers, users_collection) and return current auth status plus all prerequisite issues (including iOS Google/Apple App Store requirements).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean", "description": "Enable or disable Authentication." },
                    "backend": { "type": "string", "enum": ["Firebase Auth", "Supabase", "Appwrite", "Custom"], "description": "Authentication backend." },
                    "platforms": {
                        "type": "object",
                        "description": "Target platforms, e.g. {\"ios\": true, \"android\": true, \"web\": false}.",
                        "properties": {
                            "ios": { "type": "boolean" },
                            "android": { "type": "boolean" },
                            "web": { "type": "boolean" }
                        }
                    },
                    "providers": {
                        "type": "object",
                        "description": "Sign-in providers, e.g. {\"google\": true, \"apple\": true, \"email\": true}."
                    },
                    "users_collection": { "type": "string", "description": "Firestore Users Collection name." }
                }
            }
        },
        {
            "name": "push_deploy",
            "description": "Configure Push Notifications (enabled, backend including Firebase FCM Only, Supabase, Appwrite, OneSignal, use_fcm_transport, scheduling, granularity, permission_on_launch, default_topic, android_channel) and automatically deploy push infrastructure when deploy is true (default).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean", "description": "Enable or disable Push Notifications." },
                    "backend": {
                        "type": "string",
                        "enum": ["Firebase", "Firebase FCM Only", "Supabase", "Appwrite", "OneSignal"],
                        "description": "Push notification backend (use \"Firebase FCM Only\" for push without Firebase Auth or Firestore)."
                    },
                    "use_fcm_transport": { "type": "boolean", "description": "Use Firebase Cloud Messaging transport alongside Supabase or Appwrite." },
                    "scheduling": { "type": "boolean", "description": "Enable scheduled push notifications." },
                    "granularity": { "type": "string", "enum": ["1 minute", "5 minutes", "15 minutes", "1 Hour"], "description": "Scheduler granularity." },
                    "permission_on_launch": { "type": "boolean", "description": "Automatically prompt users for permission on launch." },
                    "default_topic": { "type": "string", "description": "Default push notification topic." },
                    "android_channel": { "type": "string", "description": "Android notification channel ID." },
                    "deploy": { "type": "boolean", "description": "Deploy push infrastructure immediately (default: true). Set false to only update settings." }
                }
            }
        }
    ])
}

fn mcp_list() -> Vec<McpTool> {
    tools_schema()
        .as_array()
        .into_iter()
        .flatten()
        .map(|t| McpTool {
            name: t["name"].as_str().unwrap_or_default().to_string(),
            description: t["description"].as_str().unwrap_or_default().to_string(),
            input_schema: t["inputSchema"].clone(),
        })
        .collect()
}

fn mcp_call(context: &McpContext, name: &str, args: &Value) -> Result<String, String> {
    call(&context.dir, name, args)
}

fn project_path(dir: &Path) -> (PathBuf, PathBuf) {
    if dir.is_file() || dir.extension().and_then(|e| e.to_str()) == Some("json") {
        let base = dir
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
            .to_path_buf();
        return (dir.to_path_buf(), base);
    }
    let agent_file = dir.join(crate::ai::builder::PROJECT_FILE);
    if agent_file.exists() {
        return (agent_file, dir.to_path_buf());
    }
    let direct = dir.join("project.json");
    if direct.exists() {
        return (direct, dir.to_path_buf());
    }
    (agent_file, dir.to_path_buf())
}

fn load(file: &Path) -> Result<Project, String> {
    let text = std::fs::read_to_string(file)
        .map_err(|e| format!("can't read {}: {e}", file.display()))?;
    let p = crate::core::model::project_from_json(&text)
        .map_err(|e| format!("the project file is damaged: {e}"))?;
    crate::core::model::bump_ids(&p);
    Ok(p)
}

fn save(file: &Path, base_dir: &Path, before: &Project, p: &Project) -> Result<(), String> {
    if p == before {
        return Ok(());
    }
    std::fs::write(file, crate::core::model::project_to_json(p)).map_err(|e| e.to_string())?;
    if base_dir.join(crate::ai::dsl::workspace::DIR).is_dir() {
        crate::ai::dsl::workspace::refresh(base_dir, before, p, &[])
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn call(dir: &Path, name: &str, args: &Value) -> Result<String, String> {
    let name = name.strip_prefix("backend_").unwrap_or(name);
    let (file, base_dir) = project_path(dir);
    let mut p = load(&file)?;
    let before = p.clone();
    let out = match name {
        "status" => tool_status(&p, &base_dir),
        "list_tables" => tool_list_tables(&p, &base_dir, args)?,
        "get_table_schema" => tool_get_table_schema(&p, &base_dir, args)?,
        "create_table" => tool_create_table(&mut p, &base_dir, args)?,
        "alter_table" => tool_alter_table(&mut p, &base_dir, args)?,
        "delete_table" => tool_delete_table(&mut p, &base_dir, args)?,
        "query_rows" => tool_query_rows(&p, &base_dir, args)?,
        "run_sql" => tool_run_sql(&mut p, &base_dir, args)?,
        "upsert_row" => tool_upsert_row(&p, &base_dir, args)?,
        "delete_row" => tool_delete_row(&p, &base_dir, args)?,
        "list_functions" => tool_list_functions(&p, &base_dir, args)?,
        "deploy_function" => tool_deploy_function(&mut p, &base_dir, args)?,
        "delete_function" => tool_delete_function(&mut p, &base_dir, args)?,
        "invoke_function" => tool_invoke_function(&p, &base_dir, args)?,
        "storage" => tool_storage(&p, &base_dir, args)?,
        "users" => tool_users(&p, &base_dir, args)?,
        "secrets" => tool_secrets(&p, &base_dir, args)?,
        "rules" => tool_rules(&p, &base_dir, args)?,
        "send_push" => tool_send_push(&p, &base_dir, args)?,
        "configure" => tool_configure(&mut p, args)?,
        "app_store_status" => tool_app_store_status(&p),
        "app_store_configure" => tool_app_store_configure(&mut p, args)?,
        "auth_configure" => tool_auth_configure(&mut p, args)?,
        "push_deploy" => tool_push_deploy(&mut p, &base_dir, args)?,
        other => return Err(format!("unknown backend tool \"{other}\"")),
    };
    save(&file, &base_dir, &before, &p)?;
    serde_json::to_string_pretty(&out).map_err(|e| e.to_string())
}

pub fn cli(args: &[String]) -> i32 {
    match args.first().map(String::as_str) {
        None => {
            eprintln!("Usage: fullapp --backend list | <project-dir|project.json> <action> [json-args]");
            1
        }
        Some("help" | "--help" | "-h") => {
            println!("Usage: fullapp --backend list | <project-dir|project.json> <action> [json-args]");
            0
        }
        Some("list") => {
            for tool in mcp_list() {
                println!("{:<20} {}", tool.name, tool.description);
            }
            0
        }
        Some(target) => {
            let Some(action) = args.get(1).map(String::as_str) else {
                eprintln!("Usage: fullapp --backend <project-dir|project.json> <action> [json-args]");
                return 1;
            };
            let json_args = match args.get(2) {
                Some(raw) if !raw.trim().is_empty() => match serde_json::from_str::<Value>(raw) {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("Invalid JSON arguments: {e}");
                        return 1;
                    }
                },
                _ => json!({}),
            };
            match call(Path::new(target), action, &json_args) {
                Ok(out) => {
                    println!("{out}");
                    0
                }
                Err(e) => {
                    eprintln!("{e}");
                    1
                }
            }
        }
    }
}

fn parse_kind(a: &Value) -> Result<Kind, String> {
    let raw = a
        .get("backend")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "backend is required (firebase, supabase, appwrite, or sqlite)".to_string())?;
    Kind::of(raw).ok_or_else(|| {
        format!("unknown backend \"{raw}\": expected firebase, supabase, appwrite, or sqlite")
    })
}

fn req_str<'a>(a: &'a Value, key: &str) -> Result<&'a str, String> {
    a.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("{key} is required"))
}

fn opt_str<'a>(a: &'a Value, key: &str) -> Option<&'a str> {
    a.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

fn opt_bool(a: &Value, key: &str, default: bool) -> bool {
    a.get(key).and_then(Value::as_bool).unwrap_or(default)
}

fn opt_id(a: &Value, key: &str) -> Option<String> {
    match a.get(key)? {
        Value::String(s) if !s.trim().is_empty() => Some(s.trim().to_string()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn req_id(a: &Value, key: &str) -> Result<String, String> {
    opt_id(a, key).ok_or_else(|| format!("{key} is required"))
}

fn connect(p: &Project, kind: Kind, base_dir: &Path) -> Result<Conn, String> {
    admin_access::connector_in(p, kind, Some(base_dir))()
}

fn can_call_live(p: &Project, kind: Kind) -> bool {
    match kind {
        Kind::Sqlite => admin::enabled(p, Kind::Sqlite),
        _ => admin_access::ready(p, kind),
    }
}

fn short_table_name(kind: Kind, table: &str) -> &str {
    match kind {
        Kind::Appwrite => table.rsplit('/').next().unwrap_or(table),
        _ => table,
    }
}

fn qualify_table(p: &Project, kind: Kind, table: &str, database: Option<&str>) -> String {
    if kind == Kind::Appwrite && !table.contains('/') {
        let db = database
            .filter(|d| !d.trim().is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| crate::setting::integration::appwrite::database_id(p));
        format!("{db}/{table}")
    } else {
        table.to_string()
    }
}

fn parse_var_type(ty: &str) -> VarType {
    match ty.trim().to_ascii_lowercase().as_str() {
        "int" | "integer" | "bigint" | "smallint" | "int2" | "int4" | "int8" | "serial"
        | "bigserial" => VarType::Integer,
        "double" | "float" | "float4" | "float8" | "real" | "numeric" | "decimal" | "number" => {
            VarType::Double
        }
        "bool" | "boolean" => VarType::Boolean,
        "datetime" | "date" | "timestamp" | "timestamptz" | "time" => VarType::DateTime,
        "json" | "jsonb" | "object" | "map" => VarType::Json,
        "image" | "imagepath" => VarType::ImagePath,
        "video" | "videopath" => VarType::VideoPath,
        "audio" | "audiopath" => VarType::AudioPath,
        "color" => VarType::Color,
        "latlng" | "geopoint" => VarType::LatLng,
        "documentreference" | "reference" | "ref" | "relationship" | "relation" => {
            VarType::DocumentReference
        }
        "enum" => VarType::Enum,
        "datatype" | "struct" => VarType::DataType,
        _ => VarType::String,
    }
}

fn normalize_sqlite_type(ty: &str) -> &'static str {
    match ty.trim().to_ascii_lowercase().as_str() {
        "int" | "integer" | "bigint" => "Integer",
        "double" | "float" | "real" | "number" => "Double",
        "bool" | "boolean" => "Boolean",
        "datetime" | "date" | "timestamp" => "DateTime",
        "json" | "jsonb" => "JSON",
        "imagepath" | "image" => "ImagePath",
        "videopath" | "video" => "VideoPath",
        "audiopath" | "audio" => "AudioPath",
        _ => "String",
    }
}

fn column_to_variable(c: &Column) -> Variable {
    let mut v = Variable::new(
        &c.name,
        parse_var_type(&c.ty),
        c.default.as_deref().unwrap_or(""),
    );
    v.required = c.required;
    v.is_list = c.is_list;
    v
}

fn variable_to_column(v: &Variable) -> Column {
    Column {
        name: v.name.clone(),
        ty: v.ty.label().to_string(),
        required: v.required,
        is_list: v.is_list,
        default: (!v.default.is_empty()).then(|| v.default.clone()),
    }
}

fn column_json(c: &Column) -> Value {
    json!({
        "name": c.name,
        "type": c.ty,
        "required": c.required,
        "is_list": c.is_list,
        "default": c.default,
    })
}

fn item_json(i: &Item) -> Value {
    json!({
        "id": i.id,
        "name": i.name,
        "detail": i.detail,
    })
}

fn parse_columns(v: Option<&Value>) -> Result<Vec<Column>, String> {
    let Some(arr) = v.and_then(Value::as_array) else {
        return Ok(vec![]);
    };
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let name = item
            .get("name")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "each column must have a non-empty \"name\"".to_string())?;
        let ty = item
            .get("type")
            .or_else(|| item.get("ty"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("string");
        let required = item
            .get("required")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let is_list = item
            .get("is_list")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let default = match item.get("default") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) => Some(s.clone()),
            Some(other) => Some(other.to_string()),
        };
        out.push(Column {
            name: name.to_string(),
            ty: ty.to_string(),
            required,
            is_list,
            default,
        });
    }
    Ok(out)
}

fn parse_string_list(v: Option<&Value>) -> Result<Vec<String>, String> {
    let Some(arr) = v.and_then(Value::as_array) else {
        return Ok(vec![]);
    };
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let s = item
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "expected non-empty string items".to_string())?;
        out.push(s.to_string());
    }
    Ok(out)
}

fn known_tables(p: &Project, kind: Kind) -> Vec<String> {
    match kind {
        Kind::Firebase => p.collections.iter().map(|c| c.name.clone()).collect(),
        Kind::Supabase => p
            .data_types
            .iter()
            .filter(|t| t.folder == "Supabase")
            .map(|t| t.name.clone())
            .collect(),
        Kind::Appwrite => p
            .data_types
            .iter()
            .filter(|t| t.folder == "Appwrite")
            .map(|t| t.name.clone())
            .collect(),
        Kind::Sqlite => vec![],
    }
}

fn local_table_schema(p: &Project, kind: Kind, table: &str) -> Option<TableSchema> {
    let short = short_table_name(kind, table);
    let dt = match kind {
        Kind::Firebase => p.collections.iter().find(|c| c.name == table),
        Kind::Supabase => p
            .data_types
            .iter()
            .find(|t| t.folder == "Supabase" && t.name == table),
        Kind::Appwrite => p
            .data_types
            .iter()
            .find(|t| t.folder == "Appwrite" && (t.name == table || t.name == short)),
        Kind::Sqlite => None,
    }?;
    Some(TableSchema {
        id: dt.name.clone(),
        name: dt.name.clone(),
        columns: dt.fields.iter().map(variable_to_column).collect(),
    })
}

fn upsert_local_table(p: &mut Project, kind: Kind, name: &str, columns: &[Column]) {
    let fields: Vec<Variable> = columns.iter().map(column_to_variable).collect();
    match kind {
        Kind::Firebase => {
            if let Some(existing) = p.collections.iter_mut().find(|c| c.name == name) {
                existing.fields = fields;
            } else {
                p.collections.push(DataType {
                    name: name.to_string(),
                    fields,
                    folder: String::new(),
                });
            }
        }
        Kind::Supabase => {
            if let Some(existing) = p
                .data_types
                .iter_mut()
                .find(|t| t.folder == "Supabase" && t.name == name)
            {
                existing.fields = fields;
            } else {
                p.data_types.push(DataType {
                    name: name.to_string(),
                    fields,
                    folder: "Supabase".into(),
                });
            }
        }
        Kind::Appwrite => {
            let short = short_table_name(Kind::Appwrite, name).to_string();
            if let Some(existing) = p
                .data_types
                .iter_mut()
                .find(|t| t.folder == "Appwrite" && t.name == short)
            {
                existing.fields = fields;
            } else {
                p.data_types.push(DataType {
                    name: short,
                    fields,
                    folder: "Appwrite".into(),
                });
            }
        }
        Kind::Sqlite => {}
    }
}

fn alter_local_table(
    p: &mut Project,
    kind: Kind,
    table: &str,
    add_columns: &[Column],
    drop_columns: &[String],
    rename: Option<&str>,
) {
    let short = short_table_name(kind, table).to_string();
    let target = match kind {
        Kind::Firebase => p.collections.iter_mut().find(|c| c.name == table),
        Kind::Supabase => p
            .data_types
            .iter_mut()
            .find(|t| t.folder == "Supabase" && t.name == table),
        Kind::Appwrite => p
            .data_types
            .iter_mut()
            .find(|t| t.folder == "Appwrite" && (t.name == table || t.name == short)),
        Kind::Sqlite => None,
    };
    if let Some(dt) = target {
        if !drop_columns.is_empty() {
            dt.fields
                .retain(|f| !drop_columns.iter().any(|d| d == &f.name));
        }
        for col in add_columns {
            let var = column_to_variable(col);
            if let Some(existing) = dt.fields.iter_mut().find(|f| f.name == var.name) {
                *existing = var;
            } else {
                dt.fields.push(var);
            }
        }
        if let Some(new_name) = rename {
            dt.name = short_table_name(kind, new_name).to_string();
        }
    } else if kind != Kind::Sqlite && !add_columns.is_empty() {
        upsert_local_table(p, kind, rename.unwrap_or(&short), add_columns);
    }
}

fn remove_local_table(p: &mut Project, kind: Kind, table: &str) {
    let short = short_table_name(kind, table);
    match kind {
        Kind::Firebase => p.collections.retain(|c| c.name != table),
        Kind::Supabase => p
            .data_types
            .retain(|t| !(t.folder == "Supabase" && t.name == table)),
        Kind::Appwrite => p
            .data_types
            .retain(|t| !(t.folder == "Appwrite" && (t.name == table || t.name == short))),
        Kind::Sqlite => {}
    }
}

fn backend_settings_json(p: &Project, kind: Kind) -> Value {
    match kind {
        Kind::Firebase => json!({
            "region": fb_set::REGION.get(p),
            "database_id": fb_set::DATABASE_ID.get(p),
            "remote_config": fb_set::REMOTE_CONFIG.on(p),
            "crashlytics": fb_set::CRASHLYTICS.on(p),
            "app_check": fb_set::APP_CHECK.on(p),
            "perf": fb_set::PERF.on(p),
            "recaptcha_v3": fb_set::RECAPTCHA_V3.get(p),
            "recaptcha_enterprise": fb_set::RECAPTCHA_ENTERPRISE.get(p),
            "app_check_debug_token": fb_set::APP_CHECK_DEBUG_TOKEN.get(p),
            "android_provider": fb_set::ANDROID_PROVIDER.get(p),
            "ios_provider": fb_set::IOS_PROVIDER.get(p),
            "push.enabled": push_set::ENABLED.on(p),
            "push.backend": push_cfg::backend(p),
            "push.use_fcm_transport": push_set::USE_FCM_TRANSPORT.on(p),
            "push.scheduling": push_set::SCHEDULING.on(p),
            "push.granularity": push_set::GRANULARITY.get(p),
            "push.permission_on_launch": push_set::PERMISSION_ON_LAUNCH.on(p),
            "push.default_topic": push_set::DEFAULT_TOPIC.get(p),
            "push.android_channel": push_set::ANDROID_CHANNEL.get(p),
            "remote_config_params": p.remote_config.iter().map(|v| json!({
                "name": v.name,
                "type": v.ty.label(),
                "default": v.default,
            })).collect::<Vec<_>>(),
        }),
        Kind::Supabase => json!({
            "bucket": sb_set::BUCKET.get(p),
            "private_bucket": sb_set::PRIVATE_BUCKET.on(p),
            "signed_expiry": sb_set::SIGNED_EXPIRY.get(p),
            "auth_redirect": sb_set::AUTH_REDIRECT.get(p),
            "schema": sb_set::SCHEMA.get(p),
            "push": sb_set::PUSH.on(p),
        }),
        Kind::Appwrite => json!({
            "database_id": aw_set::DATABASE_ID.get(p),
            "bucket": aw_set::BUCKET.get(p),
            "redirect_url": aw_set::REDIRECT_URL.get(p),
            "push": aw_set::PUSH.on(p),
        }),
        Kind::Sqlite => json!({
            "enabled": sq_set::ENABLED.on(p),
            "name": sq_set::NAME.get(p),
            "database": sq_set::DATABASE.get(p),
        }),
    }
}

fn tool_status(p: &Project, base_dir: &Path) -> Value {
    let mut map = Map::new();
    for kind in Kind::ALL {
        let enabled = admin::enabled(p, kind);
        let admin_ready = admin_access::ready(p, kind);
        let identity = admin::identity(p, kind);
        let tables_count = match kind {
            Kind::Firebase => p.collections.len(),
            Kind::Supabase => p
                .data_types
                .iter()
                .filter(|t| t.folder == "Supabase")
                .count(),
            Kind::Appwrite => p
                .data_types
                .iter()
                .filter(|t| t.folder == "Appwrite")
                .count(),
            Kind::Sqlite => {
                if enabled {
                    connect(p, Kind::Sqlite, base_dir)
                        .and_then(|c| c.tables(&[]))
                        .map(|t| t.len())
                        .unwrap_or(0)
                } else {
                    0
                }
            }
        };
        let functions_count = match kind {
            Kind::Firebase => p
                .custom_code
                .iter()
                .filter(|f| f.category == "Cloud Functions")
                .count(),
            Kind::Supabase => {
                p.custom_code
                    .iter()
                    .filter(|f| f.category == crate::action::online::EDGE)
                    .count()
                    + crate::action::online::rpc_functions(p).len()
            }
            Kind::Appwrite => 0,
            Kind::Sqlite => {
                let r: Vec<SqlQuery> = sq_set::READ_QUERIES.load(p);
                let u: Vec<SqlQuery> = sq_set::UPDATE_QUERIES.load(p);
                r.len() + u.len()
            }
        };
        map.insert(
            kind.name().to_ascii_lowercase(),
            json!({
                "enabled": enabled,
                "admin_ready": admin_ready,
                "identity": identity,
                "tables_count": tables_count,
                "functions_count": functions_count,
                "settings": backend_settings_json(p, kind),
            }),
        );
    }
    map.insert("app_store".into(), tool_app_store_status(p));
    map.insert("auth".into(), auth_status_json(p));
    map.insert("push".into(), push_status_json(p));
    Value::Object(map)
}

fn table_json(t: &Table, kind: Kind, known: &[String]) -> Value {
    let short = short_table_name(kind, &t.id);
    let in_project = known
        .iter()
        .any(|k| k == &t.id || k == &t.name || k == short);
    json!({
        "id": t.id,
        "name": t.name,
        "count": t.count,
        "in_project": in_project,
    })
}

fn tool_list_tables(p: &Project, base_dir: &Path, args: &Value) -> Result<Value, String> {
    let kind = parse_kind(args)?;
    let known = known_tables(p, kind);
    if can_call_live(p, kind) {
        let tables = connect(p, kind, base_dir)?.tables(&known)?;
        let list: Vec<Value> = tables
            .iter()
            .map(|t| table_json(t, kind, &known))
            .collect();
        Ok(json!({
            "backend": kind.name(),
            "live": true,
            "tables": list,
        }))
    } else {
        let list: Vec<Value> = known
            .iter()
            .map(|n| {
                json!({
                    "id": n,
                    "name": n,
                    "count": Value::Null,
                    "in_project": true,
                })
            })
            .collect();
        Ok(json!({
            "backend": kind.name(),
            "live": false,
            "note": if kind == Kind::Sqlite { sqlite::ERROR_OFF } else { admin::NO_ADMIN },
            "tables": list,
        }))
    }
}

fn tool_get_table_schema(p: &Project, base_dir: &Path, args: &Value) -> Result<Value, String> {
    let kind = parse_kind(args)?;
    let table = req_str(args, "table")?;
    let live_table = qualify_table(p, kind, table, opt_str(args, "database"));
    let local = local_table_schema(p, kind, table);
    let live = if can_call_live(p, kind) {
        match connect(p, kind, base_dir)?.table_schema(&live_table) {
            Ok(schema) => Some(schema),
            Err(_) if local.is_some() => None,
            Err(e) => return Err(e),
        }
    } else {
        None
    };
    if live.is_none() && local.is_none() {
        return Err(format!("table \"{table}\" not found on {}", kind.name()));
    }
    let merged: Vec<Value> = match (&live, &local) {
        (Some(s), _) if !s.columns.is_empty() => s.columns.iter().map(column_json).collect(),
        (_, Some(s)) => s.columns.iter().map(column_json).collect(),
        (Some(s), None) => s.columns.iter().map(column_json).collect(),
        (None, None) => vec![],
    };
    Ok(json!({
        "backend": kind.name(),
        "table": table,
        "columns": merged,
        "live_columns": live.as_ref().map(|s| s.columns.iter().map(column_json).collect::<Vec<_>>()),
        "local_columns": local.as_ref().map(|s| s.columns.iter().map(column_json).collect::<Vec<_>>()),
    }))
}

fn tool_create_table(p: &mut Project, base_dir: &Path, args: &Value) -> Result<Value, String> {
    let kind = parse_kind(args)?;
    let name = req_str(args, "name")?;
    let columns = parse_columns(args.get("columns"))?;
    let database = opt_str(args, "database");
    let local_only = opt_bool(args, "local_only", false);
    let mut live_id: Option<String> = None;
    match kind {
        Kind::Sqlite => {
            if !admin::enabled(p, Kind::Sqlite) {
                return Err(sqlite::ERROR_OFF.into());
            }
            let tbl = connect(p, Kind::Sqlite, base_dir)?.create_table(name, &columns, database)?;
            live_id = Some(tbl.id);
        }
        _ if !local_only => {
            let aw_db = (kind == Kind::Appwrite && database.is_none())
                .then(|| crate::setting::integration::appwrite::database_id(p));
            let db_arg = database.or(aw_db.as_deref());
            let tbl = connect(p, kind, base_dir)?.create_table(name, &columns, db_arg)?;
            live_id = Some(tbl.id);
        }
        _ => {}
    }
    upsert_local_table(p, kind, name, &columns);
    Ok(json!({
        "ok": true,
        "backend": kind.name(),
        "id": live_id.as_deref().unwrap_or(name),
        "table": name,
        "live": live_id.is_some(),
        "columns": columns.iter().map(column_json).collect::<Vec<_>>(),
    }))
}

fn tool_alter_table(p: &mut Project, base_dir: &Path, args: &Value) -> Result<Value, String> {
    let kind = parse_kind(args)?;
    let table = req_str(args, "table")?;
    let add_columns = parse_columns(args.get("add_columns"))?;
    let drop_columns = parse_string_list(args.get("drop_columns"))?;
    let rename = opt_str(args, "rename");
    if add_columns.is_empty() && drop_columns.is_empty() && rename.is_none() {
        return Err("provide at least one of add_columns, drop_columns, or rename".into());
    }
    let local_only = opt_bool(args, "local_only", false);
    let mut live_done = false;
    if kind == Kind::Sqlite || !local_only {
        if kind == Kind::Sqlite && !admin::enabled(p, Kind::Sqlite) {
            return Err(sqlite::ERROR_OFF.into());
        }
        let live_table = qualify_table(p, kind, table, opt_str(args, "database"));
        let _ = connect(p, kind, base_dir)?.alter_table(
            &live_table,
            &add_columns,
            &drop_columns,
            rename,
        )?;
        live_done = true;
    }
    alter_local_table(p, kind, table, &add_columns, &drop_columns, rename);
    Ok(json!({
        "ok": true,
        "backend": kind.name(),
        "table": rename.unwrap_or(table),
        "live": live_done,
    }))
}

fn tool_delete_table(p: &mut Project, base_dir: &Path, args: &Value) -> Result<Value, String> {
    let kind = parse_kind(args)?;
    let table = req_str(args, "table")?;
    let local_only = opt_bool(args, "local_only", false);
    let mut live_done = false;
    if kind == Kind::Sqlite || !local_only {
        if kind == Kind::Sqlite && !admin::enabled(p, Kind::Sqlite) {
            return Err(sqlite::ERROR_OFF.into());
        }
        let live_table = qualify_table(p, kind, table, opt_str(args, "database"));
        let _ = connect(p, kind, base_dir)?.delete_table(&live_table)?;
        live_done = true;
    }
    remove_local_table(p, kind, table);
    Ok(json!({
        "ok": true,
        "backend": kind.name(),
        "deleted": table,
        "live": live_done,
    }))
}

fn tool_query_rows(p: &Project, base_dir: &Path, args: &Value) -> Result<Value, String> {
    let kind = parse_kind(args)?;
    if let Some(sql) = opt_str(args, "sql") {
        let result = connect(p, kind, base_dir)?.run_sql(sql)?;
        return Ok(json!({
            "backend": kind.name(),
            "sql": sql,
            "result": result,
        }));
    }
    if let Some(table) = opt_str(args, "table") {
        let live_table = qualify_table(p, kind, table, opt_str(args, "database"));
        let rows = connect(p, kind, base_dir)?.rows(&live_table)?;
        let list: Vec<Value> = rows
            .into_iter()
            .map(|r| json!({ "id": r.id, "values": r.values }))
            .collect();
        return Ok(json!({
            "backend": kind.name(),
            "table": table,
            "count": list.len(),
            "rows": list,
        }));
    }
    Err("provide either table or sql".into())
}

fn tool_run_sql(p: &mut Project, base_dir: &Path, args: &Value) -> Result<Value, String> {
    let kind = parse_kind(args)?;
    let sql = req_str(args, "sql")?;
    let result = connect(p, kind, base_dir)?.run_sql(sql)?;
    let mut schema_refreshed = false;
    if kind == Kind::Supabase {
        if let Some(secret) = admin_access::load(p, admin_access::Slot::SupabaseSecretKey) {
            let url = crate::setting::integration::supabase::page::api_url(p);
            let schema_name = crate::setting::integration::supabase::backend::schema_name(p);
            if !url.is_empty() {
                if let Ok(schema) =
                    crate::setting::integration::supabase::connect::fetch_schema(&url, &secret, &schema_name)
                {
                    if crate::setting::integration::supabase::backend::apply_schema(p, &schema).is_ok() {
                        schema_refreshed = true;
                    }
                }
            }
        }
    }
    Ok(json!({
        "backend": kind.name(),
        "result": result,
        "schema_refreshed": schema_refreshed,
    }))
}

fn tool_upsert_row(p: &Project, base_dir: &Path, args: &Value) -> Result<Value, String> {
    let kind = parse_kind(args)?;
    let table = req_str(args, "table")?;
    let id = opt_id(args, "id");
    let values = args
        .get("values")
        .and_then(Value::as_object)
        .ok_or_else(|| "values must be a JSON object".to_string())?;
    let live_table = qualify_table(p, kind, table, opt_str(args, "database"));
    let _ = connect(p, kind, base_dir)?.save_row(&live_table, id.as_deref(), values)?;
    Ok(json!({
        "ok": true,
        "backend": kind.name(),
        "table": table,
        "id": id,
    }))
}

fn tool_delete_row(p: &Project, base_dir: &Path, args: &Value) -> Result<Value, String> {
    let kind = parse_kind(args)?;
    let table = req_str(args, "table")?;
    let id = req_id(args, "id")?;
    let live_table = qualify_table(p, kind, table, opt_str(args, "database"));
    let _ = connect(p, kind, base_dir)?.delete_row(&live_table, &id)?;
    Ok(json!({
        "ok": true,
        "backend": kind.name(),
        "table": table,
        "deleted_id": id,
    }))
}

fn sql_query_json(q: &SqlQuery) -> Value {
    let fmt = |rows: &[Vec<String>]| -> Vec<Value> {
        rows.iter()
            .map(|r| {
                let (name, ty, is_list, nullable) = sqlite::row_of(r);
                json!({ "name": name, "type": ty, "is_list": is_list, "nullable": nullable })
            })
            .collect()
    };
    json!({
        "name": q.name,
        "sql": q.sql,
        "variables": fmt(&q.variables),
        "output_columns": fmt(&q.columns),
    })
}

fn parse_sqlite_fields(v: Option<&Value>) -> Result<Vec<Vec<String>>, String> {
    let Some(arr) = v.and_then(Value::as_array) else {
        return Ok(vec![]);
    };
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        if let Some(row) = item.as_array() {
            let get = |i: usize| {
                row.get(i)
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .trim()
                    .to_string()
            };
            let name = get(0);
            if name.is_empty() {
                return Err("each SQLite variable/column needs a name".into());
            }
            let raw_ty = get(1);
            let ty = normalize_sqlite_type(if raw_ty.is_empty() { "String" } else { &raw_ty });
            let is_list = if get(2) == "true" { "true" } else { "false" };
            let nullable = if get(3) == "false" { "false" } else { "true" };
            out.push(vec![name, ty.into(), is_list.into(), nullable.into()]);
        } else if let Some(obj) = item.as_object() {
            let name = obj
                .get("name")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "each SQLite variable/column needs a name".to_string())?;
            let ty = obj
                .get("type")
                .or_else(|| obj.get("ty"))
                .and_then(Value::as_str)
                .map(normalize_sqlite_type)
                .unwrap_or("String");
            let is_list = obj
                .get("is_list")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let nullable = obj
                .get("nullable")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            out.push(vec![
                name.to_string(),
                ty.into(),
                is_list.to_string(),
                nullable.to_string(),
            ]);
        } else {
            return Err("SQLite variable/column must be an object or 4-string array".into());
        }
    }
    Ok(out)
}

fn tool_list_functions(p: &Project, base_dir: &Path, args: &Value) -> Result<Value, String> {
    let kind = parse_kind(args)?;
    if kind == Kind::Sqlite {
        let reads: Vec<SqlQuery> = sq_set::READ_QUERIES.load(p);
        let updates: Vec<SqlQuery> = sq_set::UPDATE_QUERIES.load(p);
        return Ok(json!({
            "backend": "Sqlite",
            "read_queries": reads.iter().map(sql_query_json).collect::<Vec<_>>(),
            "update_queries": updates.iter().map(sql_query_json).collect::<Vec<_>>(),
        }));
    }
    let local: Vec<Value> = match kind {
        Kind::Firebase => p
            .custom_code
            .iter()
            .filter(|f| f.category == "Cloud Functions")
            .map(|f| json!({ "name": f.name, "category": f.category, "region": f.cloud.region }))
            .collect(),
        Kind::Supabase => {
            let mut list: Vec<Value> = p
                .custom_code
                .iter()
                .filter(|f| f.category == crate::action::online::EDGE)
                .map(|f| json!({ "name": f.name, "category": f.category }))
                .collect();
            for rpc in crate::action::online::rpc_functions(p) {
                list.push(json!({ "name": rpc.name, "category": "RPC" }));
            }
            list
        }
        _ => vec![],
    };
    let (live, live_error) = if admin_access::ready(p, kind) {
        match connect(p, kind, base_dir).and_then(|c| c.functions()) {
            Ok(items) => (Some(items.iter().map(item_json).collect::<Vec<_>>()), None),
            Err(e) => (None, Some(e)),
        }
    } else {
        (None, Some(admin::NO_ADMIN.to_string()))
    };
    Ok(json!({
        "backend": kind.name(),
        "live": live,
        "live_error": live_error,
        "local": local,
    }))
}

fn tool_deploy_function(p: &mut Project, base_dir: &Path, args: &Value) -> Result<Value, String> {
    let kind = parse_kind(args)?;
    let name = req_str(args, "name")?;
    let code = req_str(args, "code")?;
    if kind == Kind::Sqlite {
        let is_read = match opt_str(args, "query_kind") {
            Some("read") => true,
            Some("update") => false,
            Some(other) => {
                return Err(format!(
                    "query_kind must be \"read\" or \"update\", not \"{other}\""
                ))
            }
            None => sqlite::reads(code),
        };
        let mut variables = parse_sqlite_fields(args.get("variables"))?;
        if variables.is_empty() {
            for var_name in sqlite::sql_variables(code) {
                variables.push(vec![var_name, "String".into(), "false".into(), "true".into()]);
            }
        }
        let columns = parse_sqlite_fields(args.get("output_columns"))?;
        let mut query = SqlQuery {
            name: name.to_string(),
            sql: code.to_string(),
            variables,
            columns,
        };
        sqlite::normalize(&mut query);
        let key = sqlite::queries_key(is_read);
        let other_key = sqlite::queries_key(!is_read);
        let mut list: Vec<SqlQuery> = key.load(p);
        let others: Vec<SqlQuery> = list
            .iter()
            .filter(|q| q.name.trim() != query.name.trim())
            .cloned()
            .collect();
        if let Some(err) = sqlite::query_error(&query, is_read, &others) {
            return Err(err);
        }
        if let Some(existing) = list.iter_mut().find(|q| q.name.trim() == query.name.trim()) {
            *existing = query.clone();
        } else {
            list.push(query.clone());
        }
        key.store(p, &list);
        let mut opposite: Vec<SqlQuery> = other_key.load(p);
        let before_len = opposite.len();
        opposite.retain(|q| q.name.trim() != query.name.trim());
        if opposite.len() != before_len {
            other_key.store(p, &opposite);
        }
        return Ok(json!({
            "ok": true,
            "backend": "Sqlite",
            "query_kind": if is_read { "read" } else { "update" },
            "query": sql_query_json(&query),
        }));
    }

    let local_only = opt_bool(args, "local_only", false);
    let default_runtime = match kind {
        Kind::Firebase => "nodejs20",
        Kind::Supabase => "deno",
        Kind::Appwrite => "node-22",
        Kind::Sqlite => unreachable!(),
    };
    let runtime = opt_str(args, "runtime").unwrap_or(default_runtime);
    let verify_jwt = opt_bool(args, "verify_jwt", true);
    let spec = FunctionSpec {
        id: name.to_string(),
        name: name.to_string(),
        runtime: runtime.to_string(),
        code: code.to_string(),
        verify_jwt,
    };
    let live_item = if !local_only {
        Some(connect(p, kind, base_dir)?.create_or_deploy_function(&spec)?)
    } else {
        None
    };
    let category = match kind {
        Kind::Firebase => Some("Cloud Functions"),
        Kind::Supabase => Some(crate::action::online::EDGE),
        _ => None,
    };
    if let Some(cat) = category {
        if let Some(existing) = p
            .custom_code
            .iter_mut()
            .find(|f| f.category == cat && f.name == name)
        {
            existing.source = code.to_string();
        } else {
            let mut f = crate::editor::code::custom::new_file(p, cat);
            f.name = name.to_string();
            f.source = code.to_string();
            p.custom_code.push(f);
        }
    }
    Ok(json!({
        "ok": true,
        "backend": kind.name(),
        "name": name,
        "runtime": runtime,
        "verify_jwt": verify_jwt,
        "live": live_item.is_some(),
        "function": live_item.as_ref().map(item_json),
    }))
}

fn tool_delete_function(p: &mut Project, base_dir: &Path, args: &Value) -> Result<Value, String> {
    let kind = parse_kind(args)?;
    let name = req_str(args, "name")?;
    if kind == Kind::Sqlite {
        let mut removed = false;
        for key in [sq_set::READ_QUERIES, sq_set::UPDATE_QUERIES] {
            let mut list: Vec<SqlQuery> = key.load(p);
            let before = list.len();
            list.retain(|q| q.name.trim() != name);
            if list.len() != before {
                key.store(p, &list);
                removed = true;
            }
        }
        if !removed {
            return Err(format!("SQLite query \"{name}\" not found"));
        }
        return Ok(json!({
            "ok": true,
            "backend": "Sqlite",
            "deleted": name,
        }));
    }
    let local_only = opt_bool(args, "local_only", false);
    let mut live_done = false;
    if !local_only {
        let _ = connect(p, kind, base_dir)?.delete_function(name)?;
        live_done = true;
    }
    match kind {
        Kind::Firebase => p
            .custom_code
            .retain(|f| !(f.category == "Cloud Functions" && f.name == name)),
        Kind::Supabase => p
            .custom_code
            .retain(|f| !(f.category == crate::action::online::EDGE && f.name == name)),
        _ => {}
    }
    Ok(json!({
        "ok": true,
        "backend": kind.name(),
        "deleted": name,
        "live": live_done,
    }))
}

fn sql_literal(v: &Value) -> String {
    match v {
        Value::Null => "NULL".into(),
        Value::Bool(b) => if *b { "1" } else { "0" }.into(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => format!("'{}'", s.replace('\'', "''")),
        Value::Array(_) | Value::Object(_) => format!("'{}'", v.to_string().replace('\'', "''")),
    }
}

fn bind_sqlite_params(q: &SqlQuery, payload: &Value) -> Result<String, String> {
    let declared: Vec<String> = q
        .variables
        .iter()
        .map(|r| sqlite::row_of(r).0)
        .filter(|n| !n.trim().is_empty())
        .collect();
    let placeholders = sqlite::placeholders(&q.sql, &declared);
    let mut out = String::new();
    let mut last = 0;
    for (range, var_name) in placeholders {
        out.push_str(&q.sql[last..range.start]);
        let literal = match payload.get(&var_name) {
            Some(v) => sql_literal(v),
            None => {
                let nullable = q
                    .variables
                    .iter()
                    .find(|r| sqlite::row_of(r).0 == var_name)
                    .map(|r| sqlite::row_of(r).3)
                    .unwrap_or(false);
                if nullable {
                    "NULL".into()
                } else {
                    return Err(format!(
                        "missing required parameter \"{var_name}\" for SQLite query \"{}\"",
                        q.name
                    ));
                }
            }
        };
        out.push_str(&literal);
        last = range.end;
    }
    out.push_str(&q.sql[last..]);
    Ok(out)
}

fn tool_invoke_function(p: &Project, base_dir: &Path, args: &Value) -> Result<Value, String> {
    let kind = parse_kind(args)?;
    let name = req_str(args, "name")?;
    let payload = args.get("payload").cloned().unwrap_or_else(|| json!({}));
    if kind == Kind::Sqlite {
        let (query, is_read) = sqlite::named_query(p, name).ok_or_else(|| {
            format!("SQLite query \"{name}\" not found in read_queries or update_queries")
        })?;
        let bound_sql = bind_sqlite_params(&query, &payload)?;
        let result = connect(p, Kind::Sqlite, base_dir)?.run_sql(&bound_sql)?;
        return Ok(json!({
            "backend": "Sqlite",
            "name": name,
            "query_kind": if is_read { "read" } else { "update" },
            "sql": bound_sql,
            "result": result,
        }));
    }
    let result = connect(p, kind, base_dir)?.invoke_function(name, &payload)?;
    Ok(json!({
        "backend": kind.name(),
        "name": name,
        "result": result,
    }))
}

fn tool_storage(p: &Project, base_dir: &Path, args: &Value) -> Result<Value, String> {
    let kind = parse_kind(args)?;
    let action = req_str(args, "action")?;
    let conn = connect(p, kind, base_dir)?;
    match action {
        "list_buckets" => {
            let buckets = conn.buckets()?;
            Ok(json!({
                "backend": kind.name(),
                "buckets": buckets.iter().map(item_json).collect::<Vec<_>>(),
            }))
        }
        "create_bucket" => {
            let bucket = req_str(args, "bucket")?;
            let public = opt_bool(args, "public", false);
            let item = conn.create_bucket(bucket, public)?;
            Ok(json!({
                "ok": true,
                "backend": kind.name(),
                "bucket": item_json(&item),
                "public": public,
            }))
        }
        "delete_bucket" => {
            let bucket = req_str(args, "bucket")?;
            let _ = conn.delete_bucket(bucket)?;
            Ok(json!({ "ok": true, "backend": kind.name(), "deleted_bucket": bucket }))
        }
        "list_files" => {
            let bucket = req_str(args, "bucket")?;
            let files = conn.files(bucket)?;
            Ok(json!({
                "backend": kind.name(),
                "bucket": bucket,
                "files": files.iter().map(item_json).collect::<Vec<_>>(),
            }))
        }
        "upload_file" => {
            let bucket = req_str(args, "bucket")?;
            let path = req_str(args, "path")?;
            let content_type = opt_str(args, "content_type").unwrap_or("application/octet-stream");
            let bytes = if let Some(b64) = opt_str(args, "content_base64") {
                base64::engine::general_purpose::STANDARD
                    .decode(b64)
                    .map_err(|e| format!("invalid content_base64: {e}"))?
            } else if let Some(text) = args.get("content_text").and_then(Value::as_str) {
                text.as_bytes().to_vec()
            } else {
                return Err("provide either content_base64 or content_text".into());
            };
            let item = conn.upload_file(bucket, path, &bytes, content_type)?;
            Ok(json!({
                "ok": true,
                "backend": kind.name(),
                "bucket": bucket,
                "path": path,
                "bytes": bytes.len(),
                "file": item_json(&item),
            }))
        }
        "delete_file" => {
            let bucket = req_str(args, "bucket")?;
            let target = opt_str(args, "file_id")
                .or_else(|| opt_str(args, "path"))
                .ok_or_else(|| "file_id or path is required".to_string())?;
            let _ = conn.delete_file(bucket, target)?;
            Ok(json!({
                "ok": true,
                "backend": kind.name(),
                "bucket": bucket,
                "deleted": target,
            }))
        }
        other => Err(format!(
            "unknown storage action \"{other}\": expected list_buckets, create_bucket, delete_bucket, list_files, upload_file, or delete_file"
        )),
    }
}

fn tool_users(p: &Project, base_dir: &Path, args: &Value) -> Result<Value, String> {
    let kind = parse_kind(args)?;
    let action = req_str(args, "action")?;
    let conn = connect(p, kind, base_dir)?;
    match action {
        "list" => {
            let users = conn.users()?;
            Ok(json!({
                "backend": kind.name(),
                "users": users.iter().map(item_json).collect::<Vec<_>>(),
            }))
        }
        "create" => {
            let email = req_str(args, "email")?;
            let password = req_str(args, "password")?;
            let _ = conn.add_user(email, password)?;
            Ok(json!({ "ok": true, "backend": kind.name(), "email": email }))
        }
        "delete" => {
            let id = req_id(args, "id")?;
            let _ = conn.delete_user(&id)?;
            Ok(json!({ "ok": true, "backend": kind.name(), "deleted_id": id }))
        }
        other => Err(format!(
            "unknown users action \"{other}\": expected list, create, or delete"
        )),
    }
}

fn tool_secrets(p: &Project, base_dir: &Path, args: &Value) -> Result<Value, String> {
    let kind = parse_kind(args)?;
    let action = req_str(args, "action")?;
    let conn = connect(p, kind, base_dir)?;
    match action {
        "list" => {
            let secrets = conn.secrets()?;
            Ok(json!({
                "backend": kind.name(),
                "secrets": secrets.iter().map(item_json).collect::<Vec<_>>(),
            }))
        }
        "set" => {
            let name = req_str(args, "name")?;
            let value = args
                .get("value")
                .and_then(Value::as_str)
                .ok_or_else(|| "value is required".to_string())?;
            let _ = conn.set_secret(name, value)?;
            Ok(json!({ "ok": true, "backend": kind.name(), "name": name }))
        }
        "delete" => {
            let name = req_str(args, "name")?;
            let _ = conn.delete_secret(name)?;
            Ok(json!({ "ok": true, "backend": kind.name(), "deleted": name }))
        }
        other => Err(format!(
            "unknown secrets action \"{other}\": expected list, set, or delete"
        )),
    }
}

fn tool_rules(p: &Project, base_dir: &Path, args: &Value) -> Result<Value, String> {
    let kind = parse_kind(args)?;
    let action = req_str(args, "action")?;
    let conn = connect(p, kind, base_dir)?;
    match action {
        "get" => {
            let rules = conn.get_rules()?;
            Ok(json!({ "backend": kind.name(), "rules": rules }))
        }
        "deploy" => {
            let rules = req_str(args, "rules")?;
            let _ = conn.deploy_rules(rules)?;
            Ok(json!({ "ok": true, "backend": kind.name() }))
        }
        other => Err(format!(
            "unknown rules action \"{other}\": expected get or deploy"
        )),
    }
}

fn tool_send_push(p: &Project, base_dir: &Path, args: &Value) -> Result<Value, String> {
    let kind = parse_kind(args)?;
    let title = req_str(args, "title")?;
    let body = req_str(args, "body")?;
    let target = req_str(args, "target")?;
    let response = connect(p, kind, base_dir)?.send_push(title, body, target)?;
    Ok(json!({
        "ok": true,
        "backend": kind.name(),
        "title": title,
        "target": target,
        "response": response,
    }))
}

fn val_bool(v: &Value, key: &str) -> Result<bool, String> {
    match v {
        Value::Bool(b) => Ok(*b),
        Value::String(s) if s.eq_ignore_ascii_case("true") => Ok(true),
        Value::String(s) if s.eq_ignore_ascii_case("false") => Ok(false),
        _ => Err(format!("{key} must be a boolean")),
    }
}

fn val_str(v: &Value, key: &str) -> Result<String, String> {
    match v {
        Value::String(s) => Ok(s.clone()),
        Value::Number(n) => Ok(n.to_string()),
        Value::Bool(b) => Ok(b.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(format!("{key} must be a scalar value")),
    }
}

fn tool_configure(p: &mut Project, args: &Value) -> Result<Value, String> {
    let kind = parse_kind(args)?;
    let mut explicit_remote_config = false;
    if let Some(settings) = args.get("settings") {
        let obj = settings
            .as_object()
            .ok_or_else(|| "settings must be a JSON object".to_string())?;
        for (raw_key, val) in obj {
            let k = raw_key.trim();
            match kind {
                Kind::Firebase => match k.strip_prefix("firebase.").unwrap_or(k) {
                    "region" => fb_set::REGION.set(p, val_str(val, k)?),
                    "database_id" => fb_set::DATABASE_ID.set(p, val_str(val, k)?),
                    "remote_config" => {
                        explicit_remote_config = true;
                        fb_set::REMOTE_CONFIG.set(p, val_bool(val, k)?);
                    }
                    "crashlytics" => fb_set::CRASHLYTICS.set(p, val_bool(val, k)?),
                    "app_check" => fb_set::APP_CHECK.set(p, val_bool(val, k)?),
                    "perf" => fb_set::PERF.set(p, val_bool(val, k)?),
                    "recaptcha_v3" => fb_set::RECAPTCHA_V3.set(p, val_str(val, k)?),
                    "recaptcha_enterprise" => fb_set::RECAPTCHA_ENTERPRISE.set(p, val_str(val, k)?),
                    "app_check_debug_token" => {
                        fb_set::APP_CHECK_DEBUG_TOKEN.set(p, val_str(val, k)?)
                    }
                    "android_provider" => fb_set::ANDROID_PROVIDER.set(p, val_str(val, k)?),
                    "ios_provider" => fb_set::IOS_PROVIDER.set(p, val_str(val, k)?),
                    "push.enabled" => push_set::ENABLED.set(p, val_bool(val, k)?),
                    "push.backend" => {
                        let b = parse_push_backend(&val_str(val, k)?)?;
                        push_set::BACKEND.set(p, b);
                    }
                    "push.use_fcm_transport" => {
                        push_set::USE_FCM_TRANSPORT.set(p, val_bool(val, k)?)
                    }
                    "push.scheduling" => push_set::SCHEDULING.set(p, val_bool(val, k)?),
                    "push.granularity" => push_set::GRANULARITY.set(p, val_str(val, k)?),
                    "push.permission_on_launch" => {
                        push_set::PERMISSION_ON_LAUNCH.set(p, val_bool(val, k)?)
                    }
                    "push.default_topic" => push_set::DEFAULT_TOPIC.set(p, val_str(val, k)?),
                    "push.android_channel" => push_set::ANDROID_CHANNEL.set(p, val_str(val, k)?),
                    other => {
                        return Err(format!(
                            "setting \"{other}\" cannot be modified via backend_configure for Firebase (credentials and connection settings are managed in Project Settings › Backend)"
                        ))
                    }
                },
                Kind::Supabase => match k.strip_prefix("supabase.").unwrap_or(k) {
                    "bucket" => sb_set::BUCKET.set(p, val_str(val, k)?),
                    "private_bucket" => sb_set::PRIVATE_BUCKET.set(p, val_bool(val, k)?),
                    "signed_expiry" => sb_set::SIGNED_EXPIRY.set(p, val_str(val, k)?),
                    "auth_redirect" => sb_set::AUTH_REDIRECT.set(p, val_str(val, k)?),
                    "schema" => sb_set::SCHEMA.set(p, val_str(val, k)?),
                    "push" | "push.enabled" => sb_set::PUSH.set(p, val_bool(val, k)?),
                    other => {
                        return Err(format!(
                            "setting \"{other}\" cannot be modified via backend_configure for Supabase (credentials and connection settings are managed in Project Settings › Backend)"
                        ))
                    }
                },
                Kind::Appwrite => match k.strip_prefix("appwrite.").unwrap_or(k) {
                    "database_id" => aw_set::DATABASE_ID.set(p, val_str(val, k)?),
                    "bucket" => aw_set::BUCKET.set(p, val_str(val, k)?),
                    "redirect_url" => aw_set::REDIRECT_URL.set(p, val_str(val, k)?),
                    "push" | "push.enabled" => aw_set::PUSH.set(p, val_bool(val, k)?),
                    other => {
                        return Err(format!(
                            "setting \"{other}\" cannot be modified via backend_configure for Appwrite (credentials and connection settings are managed in Project Settings › Backend)"
                        ))
                    }
                },
                Kind::Sqlite => match k.strip_prefix("sqlite.").unwrap_or(k) {
                    "enabled" => sqlite::turn_on(p, val_bool(val, k)?),
                    "name" => sq_set::NAME.set(p, val_str(val, k)?),
                    "database" => sq_set::DATABASE.set(p, val_str(val, k)?),
                    other => {
                        return Err(format!(
                            "setting \"{other}\" cannot be modified via backend_configure for SQLite"
                        ))
                    }
                },
            }
        }
    }

    if let Some(rc) = args.get("remote_config") {
        if kind != Kind::Firebase {
            return Err("remote_config is only supported for Firebase".into());
        }
        let arr = rc
            .as_array()
            .ok_or_else(|| "remote_config must be an array of {name, type, default}".to_string())?;
        for item in arr {
            let name = item
                .get("name")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "each remote_config parameter needs a non-empty name".to_string())?;
            let ty = item
                .get("type")
                .and_then(Value::as_str)
                .map(parse_var_type)
                .unwrap_or(VarType::String);
            let default = match item.get("default") {
                None | Some(Value::Null) => String::new(),
                Some(Value::String(s)) => s.clone(),
                Some(other) => other.to_string(),
            };
            let var = Variable::new(name, ty, &default);
            if let Some(existing) = p.remote_config.iter_mut().find(|v| v.name == name) {
                *existing = var;
            } else {
                p.remote_config.push(var);
            }
        }
        if !arr.is_empty() && !explicit_remote_config {
            fb_set::REMOTE_CONFIG.set(p, true);
        }
    }

    Ok(json!({
        "backend": kind.name(),
        "settings": backend_settings_json(p, kind),
    }))
}

fn severity_label(sev: u8) -> &'static str {
    match sev {
        2 => "error",
        1 => "warning",
        _ => "info",
    }
}

fn issue_json(sev: u8, message: String, section: Option<&str>) -> Value {
    match section {
        Some(sec) => json!({
            "severity": severity_label(sev),
            "message": message,
            "section": sec,
        }),
        None => json!({
            "severity": severity_label(sev),
            "message": message,
        }),
    }
}

fn app_store_issues_json(p: &Project) -> Vec<Value> {
    let mut list = Vec::new();
    for (sev, msg) in mobile_deployment::issues(p) {
        list.push(issue_json(sev, msg, Some("Mobile Deployment")));
    }
    for (sev, msg, sec) in auth_cfg::prerequisite_issues(p) {
        list.push(issue_json(sev, msg, Some(sec)));
    }
    for (sev, msg, sec) in push_cfg::prerequisite_issues(p) {
        list.push(issue_json(sev, msg, Some(sec)));
    }
    list
}

fn tool_app_store_status(p: &Project) -> Value {
    let mut summary = mobile_deployment::readiness_summary(p);
    let issues = app_store_issues_json(p);
    if let Some(obj) = summary.as_object_mut() {
        obj.insert("issues".into(), Value::Array(issues));
    }
    summary
}

fn auth_status_json(p: &Project) -> Value {
    let kind = auth_cfg::auth_type(p);
    let mut platforms = Map::new();
    for plat in auth_cfg::PLATFORMS {
        platforms.insert(
            plat.to_ascii_lowercase(),
            Value::Bool(auth_cfg::platform_enabled(p, plat)),
        );
    }
    let mut providers = Map::new();
    let provider_list: Vec<&str> = {
        let known = auth_cfg::providers_of(&kind);
        if known.is_empty() {
            vec![
                "Google",
                "Apple",
                "Email",
                "Facebook",
                "GitHub",
                "Phone",
                "Anonymous",
            ]
        } else {
            known.iter().map(|pr| pr.name).collect()
        }
    };
    for prov in provider_list {
        providers.insert(
            prov.to_ascii_lowercase(),
            Value::Bool(auth_cfg::provider_enabled(p, prov)),
        );
    }
    let prereq: Vec<Value> = auth_cfg::prerequisite_issues(p)
        .into_iter()
        .map(|(sev, msg, sec)| issue_json(sev, msg, Some(sec)))
        .collect();
    let prereq_msgs: std::collections::HashSet<String> = prereq
        .iter()
        .filter_map(|v| v.get("message").and_then(Value::as_str).map(str::to_string))
        .collect();
    let mut issues: Vec<Value> = auth_cfg::issues(p)
        .into_iter()
        .filter(|(_, msg)| !prereq_msgs.contains(msg))
        .map(|(sev, msg)| issue_json(sev, msg, Some("Authentication")))
        .collect();
    issues.extend(prereq);
    json!({
        "enabled": auth_cfg::enabled(p),
        "backend": kind,
        "users_collection": auth_set::USERS_COLLECTION.get(p),
        "platforms": platforms,
        "providers": providers,
        "issues": issues,
    })
}

fn push_status_json(p: &Project) -> Value {
    let issues: Vec<Value> = push_cfg::prerequisite_issues(p)
        .into_iter()
        .map(|(sev, msg, sec)| issue_json(sev, msg, Some(sec)))
        .collect();
    json!({
        "enabled": push_cfg::enabled(p),
        "backend": push_cfg::backend(p),
        "is_fcm_only": push_cfg::is_fcm_only(p),
        "uses_fcm_transport": push_cfg::uses_fcm_transport(p),
        "use_fcm_transport": push_set::USE_FCM_TRANSPORT.on(p),
        "ios_push_active": push_cfg::ios_push_active(p),
        "active_backend_ready": push_cfg::active_backend_ready(p),
        "deployed": push_cfg::deployed(p),
        "deployed_backend": push_set::DEPLOYED_BACKEND.get(p),
        "deployed_at": push_set::DEPLOYED_AT.get(p),
        "scheduling": push_set::SCHEDULING.on(p),
        "granularity": push_cfg::granularity(p),
        "permission_on_launch": push_set::PERMISSION_ON_LAUNCH.on(p),
        "default_topic": push_set::DEFAULT_TOPIC.get(p),
        "android_channel": push_set::ANDROID_CHANNEL.get(p),
        "issues": issues,
    })
}

fn parse_auth_backend(raw: &str) -> Result<&'static str, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "firebase" | "firebase auth" | "firebase_auth" => Ok("Firebase Auth"),
        "supabase" | "supabase auth" => Ok("Supabase"),
        "appwrite" | "appwrite auth" => Ok("Appwrite"),
        "custom" | "custom auth" => Ok("Custom"),
        other => Err(format!(
            "unknown auth backend \"{other}\": expected \"Firebase Auth\", \"Supabase\", \"Appwrite\", or \"Custom\""
        )),
    }
}

fn parse_push_backend(raw: &str) -> Result<&'static str, String> {
    let trimmed = raw.trim();
    if let Some((canonical, _)) = push_cfg::BACKENDS
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(trimmed))
    {
        return Ok(*canonical);
    }
    match trimmed.to_ascii_lowercase().as_str() {
        "fcm" | "fcm_only" | "firebase_fcm_only" | "fcm only" => Ok("Firebase FCM Only"),
        other => Err(format!(
            "unknown push backend \"{other}\": expected \"Firebase\", \"Firebase FCM Only\", \"Supabase\", \"Appwrite\", or \"OneSignal\""
        )),
    }
}

fn tool_app_store_configure(p: &mut Project, args: &Value) -> Result<Value, String> {
    for forbidden in [
        "asc_private_key",
        "apns_private_key",
        "play_service_account",
        "keystore",
    ] {
        if args.get(forbidden).is_some() {
            return Err(format!(
                "\"{forbidden}\" cannot be set via MCP (upload key files in Settings › Mobile Deployment so private keys stay on disk)"
            ));
        }
    }
    if let Some(v) = args.get("team_id") {
        let tid = val_str(v, "team_id")?.trim().to_uppercase();
        if !tid.is_empty() && !mobile_deployment::team_id_valid(&tid) {
            return Err("team_id must be 10 uppercase letters or digits".into());
        }
        mobile_deployment::put(p, &deploy_set::TEAM_ID, tid);
    }
    if let Some(v) = args.get("app_id") {
        let app_id = val_str(v, "app_id")?.trim().to_string();
        if !mobile_deployment::app_id_valid(&app_id) {
            return Err("app_id must be a 10-digit number (or empty)".into());
        }
        mobile_deployment::put(p, &deploy_set::APP_ID, app_id);
    }
    if let Some(v) = args.get("apns_key_id") {
        let key_id = val_str(v, "apns_key_id")?.trim().to_string();
        mobile_deployment::put(p, &deploy_set::APNS_KEY_ID, key_id);
    }
    if let Some(v) = args.get("apns_sandbox") {
        let on = val_bool(v, "apns_sandbox")?;
        mobile_deployment::put(p, &deploy_set::APNS_SANDBOX, if on { "true" } else { "" });
    }
    if let Some(v) = args.get("google_ios_client_id") {
        let cid = val_str(v, "google_ios_client_id")?.trim().to_string();
        mobile_deployment::put(p, &deploy_set::GOOGLE_IOS_CLIENT_ID, cid);
    }
    if let Some(v) = args.get("android_sha256") {
        let sha = val_str(v, "android_sha256")?.trim().to_uppercase();
        mobile_deployment::put(p, &deploy_set::ANDROID_SHA256, sha);
    }
    if let Some(v) = args.get("version") {
        let ver = val_str(v, "version")?.trim().to_string();
        if !ver.is_empty() && !mobile_deployment::version_valid(&ver) {
            return Err("version must match x.y.z or x.y.z+n".into());
        }
        mobile_deployment::put(p, &deploy_set::VERSION, ver);
    }
    if let Some(v) = args.get("build") {
        let build = val_str(v, "build")?.trim().to_string();
        if !build.is_empty() && !build.chars().all(|c| c.is_ascii_digit()) {
            return Err("build must contain digits only".into());
        }
        mobile_deployment::put(p, &deploy_set::BUILD, build);
    }
    if let Some(v) = args.get("track") {
        let raw = val_str(v, "track")?.trim().to_string();
        if raw.is_empty() {
            mobile_deployment::put(p, &deploy_set::TRACK, "");
        } else {
            let matched = mobile_deployment::TRACKS
                .iter()
                .find(|t| t.eq_ignore_ascii_case(&raw))
                .ok_or_else(|| {
                    format!(
                        "unknown track \"{raw}\": expected internal, alpha, beta, or production"
                    )
                })?;
            mobile_deployment::put(p, &deploy_set::TRACK, matched.to_ascii_lowercase());
        }
    }
    let sync = opt_bool(args, "sync", true);
    let sync_report = if sync {
        let report = mobile_deployment::sync_all_environments(p);
        serde_json::to_value(&report).map_err(|e| e.to_string())?
    } else {
        Value::Null
    };
    Ok(json!({
        "readiness": mobile_deployment::readiness_summary(p),
        "sync": sync_report,
        "issues": app_store_issues_json(p),
    }))
}

fn tool_auth_configure(p: &mut Project, args: &Value) -> Result<Value, String> {
    if let Some(v) = args.get("enabled") {
        auth_cfg::set_enabled(p, val_bool(v, "enabled")?);
    }
    if let Some(v) = args.get("backend") {
        let backend = parse_auth_backend(&val_str(v, "backend")?)?;
        auth_set::TYPE.set(p, backend);
    }
    if let Some(v) = args.get("users_collection") {
        auth_set::USERS_COLLECTION.set(p, val_str(v, "users_collection")?.trim());
    }
    if let Some(platforms) = args.get("platforms") {
        let obj = platforms.as_object().ok_or_else(|| {
            "platforms must be a JSON object (e.g. {\"ios\": true, \"android\": true, \"web\": false})"
                .to_string()
        })?;
        for (k, v) in obj {
            let matched = auth_cfg::PLATFORMS
                .iter()
                .find(|plat| plat.eq_ignore_ascii_case(k.trim()))
                .ok_or_else(|| {
                    format!("unknown auth platform \"{k}\": expected ios, android, or web")
                })?;
            let on = val_bool(v, k)?;
            auth_cfg::set_platform_enabled(p, matched, on);
        }
    }
    if let Some(providers) = args.get("providers") {
        let obj = providers.as_object().ok_or_else(|| {
            "providers must be a JSON object (e.g. {\"google\": true, \"apple\": true, \"email\": true})"
                .to_string()
        })?;
        let kind = auth_cfg::auth_type(p);
        let allowed_for_kind = auth_cfg::providers_of(&kind);
        let all_known = [
            "google",
            "apple",
            "email",
            "facebook",
            "github",
            "phone",
            "anonymous",
        ];
        for (k, v) in obj {
            let slug = k.trim().to_ascii_lowercase();
            let valid = if !allowed_for_kind.is_empty() {
                allowed_for_kind
                    .iter()
                    .any(|pr| pr.name.eq_ignore_ascii_case(&slug))
            } else {
                all_known.contains(&slug.as_str())
            };
            if !valid {
                return Err(format!(
                    "unknown auth provider \"{k}\" for backend \"{kind}\""
                ));
            }
            let on = val_bool(v, k)?;
            auth_cfg::set_provider_enabled(p, &slug, on);
        }
    }
    Ok(auth_status_json(p))
}

fn tool_push_deploy(p: &mut Project, base_dir: &Path, args: &Value) -> Result<Value, String> {
    if let Some(v) = args.get("enabled") {
        push_set::ENABLED.set(p, val_bool(v, "enabled")?);
    }
    if let Some(v) = args.get("backend") {
        let backend = parse_push_backend(&val_str(v, "backend")?)?;
        push_set::BACKEND.set(p, backend);
    }
    if let Some(v) = args.get("use_fcm_transport") {
        push_set::USE_FCM_TRANSPORT.set(p, val_bool(v, "use_fcm_transport")?);
    }
    if let Some(v) = args.get("scheduling") {
        push_set::SCHEDULING.set(p, val_bool(v, "scheduling")?);
    }
    if let Some(v) = args.get("granularity") {
        let raw = val_str(v, "granularity")?.trim().to_string();
        let matched = push_cfg::GRANULARITIES
            .iter()
            .find(|g| g.eq_ignore_ascii_case(&raw))
            .ok_or_else(|| {
                format!(
                    "unknown granularity \"{raw}\": expected \"1 minute\", \"5 minutes\", \"15 minutes\", or \"1 Hour\""
                )
            })?;
        push_set::GRANULARITY.set(p, *matched);
    }
    if let Some(v) = args.get("permission_on_launch") {
        push_set::PERMISSION_ON_LAUNCH.set(p, val_bool(v, "permission_on_launch")?);
    }
    if let Some(v) = args.get("default_topic") {
        push_set::DEFAULT_TOPIC.set(p, val_str(v, "default_topic")?.trim());
    }
    if let Some(v) = args.get("android_channel") {
        push_set::ANDROID_CHANNEL.set(p, val_str(v, "android_channel")?.trim());
    }
    let deploy = opt_bool(args, "deploy", true);
    let report = if deploy {
        let active_kind = match push_cfg::backend(p) {
            "Firebase" => Some(Kind::Firebase),
            "Supabase" => Some(Kind::Supabase),
            "Appwrite" => Some(Kind::Appwrite),
            _ => None,
        };
        let conn = match active_kind {
            Some(kind) if admin_access::ready(p, kind) => Some(connect(p, kind, base_dir)?),
            _ => None,
        };
        let sa = if push_cfg::backend(p) == "Appwrite" {
            admin_access::load(p, admin_access::Slot::FirebaseServiceAccount)
        } else {
            None
        };
        let rep = push_deploy::deploy_push_backend(p, conn.as_ref(), sa.as_deref())?;
        serde_json::to_value(&rep).map_err(|e| e.to_string())?
    } else {
        Value::Null
    };
    let status = push_status_json(p);
    let issues = status.get("issues").cloned().unwrap_or_else(|| json!([]));
    Ok(json!({
        "ok": true,
        "report": report,
        "push": status,
        "issues": issues,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_project_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "fullapp-backend-mcp-{label}-{}-{}",
            std::process::id(),
            crate::core::model::new_id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        crate::ai::builder::write_project_file(&dir, &Project::blank("BackendMcpTest")).unwrap();
        dir
    }

    fn call_json(dir: &Path, name: &str, args: Value) -> Value {
        let out = call(dir, name, &args).unwrap_or_else(|e| panic!("{name} failed: {e}"));
        serde_json::from_str(&out).unwrap_or_else(|e| panic!("{name} non-JSON ({e}): {out}"))
    }

    #[test]
    fn tools_list_has_all_24_tools_with_valid_schemas() {
        let list = (TOOLS.list)();
        assert_eq!(TOOLS.prefix, "backend");
        assert_eq!(list.len(), 24);
        let names: Vec<&str> = list.iter().map(|t| t.name.as_str()).collect();
        for expected in [
            "status",
            "list_tables",
            "get_table_schema",
            "create_table",
            "alter_table",
            "delete_table",
            "query_rows",
            "run_sql",
            "upsert_row",
            "delete_row",
            "list_functions",
            "deploy_function",
            "delete_function",
            "invoke_function",
            "storage",
            "users",
            "secrets",
            "rules",
            "send_push",
            "configure",
            "app_store_status",
            "app_store_configure",
            "auth_configure",
            "push_deploy",
        ] {
            assert!(names.contains(&expected), "missing tool {expected}");
        }
        for tool in &list {
            assert!(!tool.description.trim().is_empty(), "{}", tool.name);
            assert_eq!(
                tool.input_schema.get("type").and_then(Value::as_str),
                Some("object"),
                "invalid schema for {}",
                tool.name
            );
            assert!(
                tool.input_schema.get("properties").is_some(),
                "missing properties in {}",
                tool.name
            );
        }
    }

    #[test]
    fn sqlite_end_to_end_lifecycle_through_mcp_tools() {
        let dir = temp_project_dir("sqlite");

        // 1. Enable SQLite via configure
        let cfg = call_json(
            &dir,
            "configure",
            json!({ "backend": "sqlite", "settings": { "enabled": true, "name": "shop data" } }),
        );
        assert_eq!(cfg["settings"]["enabled"], json!(true));
        assert_eq!(cfg["settings"]["name"], json!("shop data"));

        // 2. Create table
        let created = call_json(
            &dir,
            "create_table",
            json!({
                "backend": "sqlite",
                "name": "todos",
                "columns": [
                    { "name": "title", "type": "string", "required": true },
                    { "name": "done", "type": "boolean" }
                ]
            }),
        );
        assert_eq!(created["ok"], json!(true));
        assert_eq!(created["live"], json!(true));

        // 3. Inspect schema
        let schema = call_json(
            &dir,
            "get_table_schema",
            json!({ "backend": "sqlite", "table": "todos" }),
        );
        let col_names: Vec<&str> = schema["columns"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|c| c["name"].as_str())
            .collect();
        assert!(col_names.contains(&"title"), "{col_names:?}");
        assert!(col_names.contains(&"done"), "{col_names:?}");

        // 4. Alter table (add column)
        call_json(
            &dir,
            "alter_table",
            json!({
                "backend": "sqlite",
                "table": "todos",
                "add_columns": [{ "name": "priority", "type": "integer", "default": "1" }]
            }),
        );
        let schema_after = call_json(
            &dir,
            "get_table_schema",
            json!({ "backend": "sqlite", "table": "todos" }),
        );
        assert!(
            schema_after["columns"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c["name"] == "priority"),
            "{schema_after}"
        );

        // 5. Upsert row + query_rows
        call_json(
            &dir,
            "upsert_row",
            json!({
                "backend": "sqlite",
                "table": "todos",
                "values": { "title": "Buy milk", "done": 0, "priority": 3 }
            }),
        );
        let rows = call_json(
            &dir,
            "query_rows",
            json!({ "backend": "sqlite", "table": "todos" }),
        );
        assert_eq!(rows["count"], json!(1));
        let row_id = rows["rows"][0]["id"].as_str().unwrap().to_string();
        assert_eq!(rows["rows"][0]["values"]["title"], json!("Buy milk"));

        // 6. run_sql
        let sql_res = call_json(
            &dir,
            "run_sql",
            json!({ "backend": "sqlite", "sql": "SELECT COUNT(*) AS n FROM todos" }),
        );
        assert_eq!(sql_res["result"][0]["n"], json!(1), "{sql_res}");

        // 7. deploy_function (named SQLite Read query with ${var}) + invoke_function
        let deployed = call_json(
            &dir,
            "deploy_function",
            json!({
                "backend": "sqlite",
                "name": "FindByPriority",
                "query_kind": "read",
                "code": "SELECT title, priority FROM todos WHERE priority >= ${minPriority}",
                "variables": [{ "name": "minPriority", "type": "Integer", "nullable": false }],
                "output_columns": [
                    { "name": "title", "type": "String" },
                    { "name": "priority", "type": "Integer" }
                ]
            }),
        );
        assert_eq!(deployed["ok"], json!(true));
        let invoked = call_json(
            &dir,
            "invoke_function",
            json!({
                "backend": "sqlite",
                "name": "FindByPriority",
                "payload": { "minPriority": 2 }
            }),
        );
        assert!(
            invoked["result"].to_string().contains("Buy milk"),
            "{invoked}"
        );

        // 8. delete_row
        call_json(
            &dir,
            "delete_row",
            json!({ "backend": "sqlite", "table": "todos", "id": row_id }),
        );
        let after_del = call_json(
            &dir,
            "query_rows",
            json!({ "backend": "sqlite", "table": "todos" }),
        );
        assert_eq!(after_del["count"], json!(0));

        // 9. delete_function
        call_json(
            &dir,
            "delete_function",
            json!({ "backend": "sqlite", "name": "FindByPriority" }),
        );
        let funcs = call_json(&dir, "list_functions", json!({ "backend": "sqlite" }));
        assert!(funcs["read_queries"].as_array().unwrap().is_empty());

        // 10. delete_table
        call_json(
            &dir,
            "delete_table",
            json!({ "backend": "sqlite", "table": "todos" }),
        );
        let tables = call_json(&dir, "list_tables", json!({ "backend": "sqlite" }));
        assert!(
            !tables["tables"]
                .as_array()
                .unwrap()
                .iter()
                .any(|t| t["name"] == "todos"),
            "{tables}"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn firebase_local_schema_and_configuration_through_mcp_tools() {
        let dir = temp_project_dir("firebase");

        // 1. Create collection in p.collections
        let created = call_json(
            &dir,
            "create_table",
            json!({
                "backend": "firebase",
                "name": "posts",
                "local_only": true,
                "columns": [
                    { "name": "title", "type": "string", "required": true },
                    { "name": "views", "type": "integer" }
                ]
            }),
        );
        assert_eq!(created["ok"], json!(true));
        let (file, _) = project_path(&dir);
        let p = load(&file).unwrap();
        assert_eq!(p.collections.len(), 1);
        assert_eq!(p.collections[0].name, "posts");
        assert_eq!(p.collections[0].fields.len(), 2);

        // 2. Alter collection (add + drop fields)
        call_json(
            &dir,
            "alter_table",
            json!({
                "backend": "firebase",
                "table": "posts",
                "local_only": true,
                "add_columns": [{ "name": "published", "type": "boolean" }],
                "drop_columns": ["views"]
            }),
        );
        let p = load(&file).unwrap();
        let field_names: Vec<&str> = p.collections[0]
            .fields
            .iter()
            .map(|f| f.name.as_str())
            .collect();
        assert_eq!(field_names, vec!["title", "published"]);

        // 3. Configure Firebase settings + Remote Config parameters + Push
        let cfg = call_json(
            &dir,
            "configure",
            json!({
                "backend": "firebase",
                "settings": {
                    "region": "europe-west1",
                    "remote_config": true,
                    "push.enabled": true,
                    "push.backend": "Firebase FCM Only",
                    "push.use_fcm_transport": true,
                    "push.scheduling": true,
                    "push.default_topic": "news",
                    "push.android_channel": "alerts"
                },
                "remote_config": [
                    { "name": "welcome_banner", "type": "String", "default": "Hello" },
                    { "name": "max_items", "type": "Integer", "default": "25" }
                ]
            }),
        );
        assert_eq!(cfg["settings"]["region"], json!("europe-west1"));
        assert_eq!(cfg["settings"]["remote_config"], json!(true));
        assert_eq!(cfg["settings"]["push.enabled"], json!(true));
        assert_eq!(cfg["settings"]["push.backend"], json!("Firebase FCM Only"));
        assert_eq!(cfg["settings"]["push.use_fcm_transport"], json!(true));
        assert_eq!(cfg["settings"]["push.scheduling"], json!(true));
        assert_eq!(cfg["settings"]["push.default_topic"], json!("news"));
        assert_eq!(cfg["settings"]["push.android_channel"], json!("alerts"));
        let p = load(&file).unwrap();
        assert_eq!(p.remote_config.len(), 2);
        assert_eq!(p.remote_config[0].name, "welcome_banner");
        assert_eq!(p.remote_config[1].ty, VarType::Integer);

        // Reject credential edits
        assert!(call(
            &dir,
            "configure",
            &json!({ "backend": "firebase", "settings": { "project_id": "hijacked" } })
        )
        .is_err());

        // 4. Delete collection
        call_json(
            &dir,
            "delete_table",
            json!({ "backend": "firebase", "table": "posts", "local_only": true }),
        );
        let p = load(&file).unwrap();
        assert!(p.collections.is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cli_lists_tools_and_reports_status() {
        let dir = temp_project_dir("cli");
        assert_eq!(cli(&["list".to_string()]), 0);
        assert_eq!(cli(&[dir.display().to_string(), "status".to_string()]), 0);
        let (file, _) = project_path(&dir);
        assert_eq!(cli(&[file.display().to_string(), "status".to_string()]), 0);
        assert_eq!(cli(&[dir.display().to_string(), "unknown_action".to_string()]), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn app_store_status_and_configure_sync_into_dynamic_links() {
        let dir = temp_project_dir("appstore");

        let before = call_json(&dir, "app_store_status", json!({}));
        assert_eq!(before["team_id"], json!(""));
        assert_eq!(before["synced"], json!(false));
        assert!(before["issues"].is_array());

        // Private keys must never be accepted via MCP
        for forbidden in [
            "asc_private_key",
            "apns_private_key",
            "play_service_account",
            "keystore",
        ] {
            assert!(
                call(&dir, "app_store_configure", &json!({ forbidden: "/tmp/secret" })).is_err(),
                "{forbidden} should be rejected"
            );
        }

        let res = call_json(
            &dir,
            "app_store_configure",
            json!({
                "team_id": "abcde12345",
                "app_id": "1234567890",
                "apns_key_id": "KEY1234567",
                "apns_sandbox": true,
                "google_ios_client_id": "12345-xyz.apps.googleusercontent.com",
                "android_sha256": "aa:bb:cc",
                "version": "1.2.3",
                "build": "42",
                "track": "Beta"
            }),
        );
        assert_eq!(res["readiness"]["team_id"], json!("ABCDE12345"));
        assert_eq!(res["readiness"]["team_id_valid"], json!(true));
        assert_eq!(res["readiness"]["app_id"], json!("1234567890"));
        assert_eq!(res["readiness"]["apns_key_id"], json!("KEY1234567"));
        assert_eq!(res["readiness"]["apns_sandbox"], json!(true));
        assert_eq!(
            res["readiness"]["google_ios_url_scheme"],
            json!("com.googleusercontent.apps.12345-xyz")
        );
        assert_eq!(res["readiness"]["android_sha256"], json!("AA:BB:CC"));
        assert_eq!(res["readiness"]["version"], json!("1.2.3+42"));
        assert_eq!(res["readiness"]["play_track"], json!("beta"));
        assert_eq!(res["readiness"]["synced"], json!(true));
        assert!(res["sync"]["applied"].as_array().is_some_and(|a| !a.is_empty()));

        // Verify 1-click sync propagated into Dynamic Links
        let (file, _) = project_path(&dir);
        let p = load(&file).unwrap();
        assert_eq!(crate::core::project_setting::dl::TEAM_ID.str(&p), "ABCDE12345");
        assert_eq!(
            crate::core::project_setting::dl::ANDROID_SHA256.str(&p),
            "AA:BB:CC"
        );

        // Verify backend_status includes app_store, auth, and push blocks
        let status = call_json(&dir, "status", json!({}));
        assert_eq!(status["app_store"]["team_id"], json!("ABCDE12345"));
        assert!(status["auth"].is_object());
        assert!(status["push"].is_object());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn auth_configure_reports_and_clears_ios_app_store_prerequisites() {
        let dir = temp_project_dir("auth-prereq");

        let res = call_json(
            &dir,
            "auth_configure",
            json!({
                "enabled": true,
                "backend": "Supabase",
                "platforms": { "ios": true, "android": true, "web": false },
                "providers": { "google": true, "apple": true, "email": true }
            }),
        );
        assert_eq!(res["enabled"], json!(true));
        assert_eq!(res["backend"], json!("Supabase"));
        assert_eq!(res["platforms"]["ios"], json!(true));
        assert_eq!(res["platforms"]["web"], json!(false));
        assert_eq!(res["providers"]["google"], json!(true));
        assert_eq!(res["providers"]["apple"], json!(true));
        assert_eq!(res["providers"]["email"], json!(true));

        let msgs = |v: &Value| -> Vec<String> {
            v["issues"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|i| i["message"].as_str().map(str::to_string))
                .collect()
        };
        let before_msgs = msgs(&res);
        assert!(
            before_msgs.iter().any(|m| m == auth_cfg::ERROR_IOS_GOOGLE_APP_STORE),
            "{before_msgs:?}"
        );
        assert!(
            before_msgs.iter().any(|m| m == auth_cfg::WARNING_IOS_GOOGLE_CLIENT_ID),
            "{before_msgs:?}"
        );
        assert!(
            before_msgs.iter().any(|m| m == auth_cfg::ERROR_IOS_APPLE_APP_STORE),
            "{before_msgs:?}"
        );

        // Configure App Store Connect credentials + Team ID + Google iOS Client ID
        let (file, _) = project_path(&dir);
        let mut p = load(&file).unwrap();
        mobile_deployment::put(&mut p, &deploy_set::ASC_ISSUER, "issuer-1");
        mobile_deployment::put(&mut p, &deploy_set::ASC_KEY_ID, "KEY1234567");
        mobile_deployment::put(&mut p, &deploy_set::ASC_PRIVATE_KEY, "/tmp/AuthKey.p8");
        std::fs::write(&file, crate::core::model::project_to_json(&p)).unwrap();

        call_json(
            &dir,
            "app_store_configure",
            json!({
                "team_id": "ABCDE12345",
                "app_id": "1234567890",
                "google_ios_client_id": "99999-ios.apps.googleusercontent.com"
            }),
        );

        let after = call_json(&dir, "auth_configure", json!({}));
        let after_msgs = msgs(&after);
        assert!(
            !after_msgs.iter().any(|m| m == auth_cfg::ERROR_IOS_GOOGLE_APP_STORE),
            "{after_msgs:?}"
        );
        assert!(
            !after_msgs.iter().any(|m| m == auth_cfg::WARNING_IOS_GOOGLE_CLIENT_ID),
            "{after_msgs:?}"
        );
        assert!(
            !after_msgs.iter().any(|m| m == auth_cfg::ERROR_IOS_APPLE_APP_STORE),
            "{after_msgs:?}"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn push_deploy_supports_fcm_only_and_deferred_backend_configuration() {
        let dir = temp_project_dir("push-deploy");
        let (file, _) = project_path(&dir);

        // Connect Firebase WITHOUT Firebase Auth, then deploy Firebase FCM Only
        let mut p = load(&file).unwrap();
        crate::setting::project_setup::firebase::export::connect_for_tests(&mut p, "demo-fcm");
        std::fs::write(&file, crate::core::model::project_to_json(&p)).unwrap();

        let fcm = call_json(
            &dir,
            "push_deploy",
            json!({
                "enabled": true,
                "backend": "Firebase FCM Only",
                "default_topic": "updates",
                "android_channel": "high_priority"
            }),
        );
        assert_eq!(fcm["ok"], json!(true));
        assert_eq!(fcm["report"]["deployed"], json!(true));
        assert_eq!(fcm["report"]["backend"], json!("Firebase FCM Only"));
        assert_eq!(fcm["push"]["deployed"], json!(true));
        assert_eq!(fcm["push"]["is_fcm_only"], json!(true));
        assert_eq!(fcm["push"]["default_topic"], json!("updates"));
        assert_eq!(fcm["push"]["android_channel"], json!("high_priority"));

        // Configure Supabase push settings without deploying live
        let supa = call_json(
            &dir,
            "push_deploy",
            json!({
                "enabled": true,
                "backend": "Supabase",
                "use_fcm_transport": true,
                "scheduling": true,
                "granularity": "5 minutes",
                "permission_on_launch": false,
                "deploy": false
            }),
        );
        assert_eq!(supa["ok"], json!(true));
        assert_eq!(supa["report"], Value::Null);
        assert_eq!(supa["push"]["backend"], json!("Supabase"));
        assert_eq!(supa["push"]["use_fcm_transport"], json!(true));
        assert_eq!(supa["push"]["scheduling"], json!(true));
        assert_eq!(supa["push"]["granularity"], json!("5 minutes"));
        assert_eq!(supa["push"]["permission_on_launch"], json!(false));
        assert!(
            supa["issues"]
                .as_array()
                .unwrap()
                .iter()
                .any(|i| i["message"] == push_cfg::ERROR_SUPABASE_BACKEND),
            "{supa}"
        );

        // Configure Appwrite push settings without deploying live
        let aw = call_json(
            &dir,
            "push_deploy",
            json!({
                "enabled": true,
                "backend": "Appwrite",
                "use_fcm_transport": false,
                "deploy": false
            }),
        );
        assert_eq!(aw["ok"], json!(true));
        assert_eq!(aw["report"], Value::Null);
        assert_eq!(aw["push"]["backend"], json!("Appwrite"));
        assert_eq!(aw["push"]["use_fcm_transport"], json!(false));
        assert!(
            aw["issues"]
                .as_array()
                .unwrap()
                .iter()
                .any(|i| i["message"] == push_cfg::ERROR_APPWRITE_BACKEND),
            "{aw}"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn agent_merge_preserves_safe_backend_settings_and_locks_credentials() {
        let mut current = Project::blank("MergeCheck");
        fb_set::PROJECT_ID.set(&mut current, "real-firebase-id");
        sb_set::URL.set(&mut current, "https://real.supabase.co");
        sb_set::ANON_KEY.set(&mut current, "sb_publishable_real");
        deploy_set::ASC_PRIVATE_KEY.set(&mut current, "/real/AuthKey.p8");
        deploy_set::APNS_PRIVATE_KEY.set(&mut current, "/real/ApnsKey.p8");
        deploy_set::PLAY_SERVICE_ACCOUNT.set(&mut current, "/real/play-sa.json");
        deploy_set::KEYSTORE.set(&mut current, "/real/upload.jks");

        let mut incoming = current.clone();
        fb_set::PROJECT_ID.set(&mut incoming, "evil-id");
        sb_set::URL.set(&mut incoming, "https://evil.supabase.co");
        deploy_set::ASC_PRIVATE_KEY.set(&mut incoming, "/evil/AuthKey.p8");
        deploy_set::APNS_PRIVATE_KEY.set(&mut incoming, "/evil/ApnsKey.p8");
        deploy_set::PLAY_SERVICE_ACCOUNT.set(&mut incoming, "/evil/play-sa.json");
        deploy_set::KEYSTORE.set(&mut incoming, "/evil/upload.jks");
        fb_set::REGION.set(&mut incoming, "europe-west1");
        push_set::ENABLED.set(&mut incoming, true);
        sq_set::ENABLED.set(&mut incoming, true);
        sq_set::NAME.set(&mut incoming, "local db");
        auth_set::ENABLED.set(&mut incoming, true);
        auth_set::TYPE.set(&mut incoming, "Supabase");
        auth_set::GOOGLE.set(&mut incoming, true);
        auth_set::provider("apple").set(&mut incoming, true);
        auth_set::platform("web").set(&mut incoming, false);
        auth_set::USERS_COLLECTION.set(&mut incoming, "profiles");
        deploy_set::TEAM_ID.set(&mut incoming, "ABCDE12345");
        deploy_set::APP_ID.set(&mut incoming, "1234567890");
        deploy_set::APNS_KEY_ID.set(&mut incoming, "KEY1234567");
        deploy_set::APNS_SANDBOX.set(&mut incoming, true);
        deploy_set::GOOGLE_IOS_CLIENT_ID.set(&mut incoming, "123-ios.apps.googleusercontent.com");
        deploy_set::ANDROID_SHA256.set(&mut incoming, "AA:BB:CC");
        deploy_set::VERSION.set(&mut incoming, "2.0.0");
        deploy_set::BUILD.set(&mut incoming, "9");
        deploy_set::TRACK.set(&mut incoming, "beta");
        deploy_set::SYNCED_HASH.set(&mut incoming, "hash123");

        let text = crate::core::model::project_to_json(&incoming);
        let merged = crate::ai::builder::load_agent_project(&text, &current).unwrap();
        assert_eq!(fb_set::PROJECT_ID.get(&merged), "real-firebase-id");
        assert_eq!(sb_set::URL.get(&merged), "https://real.supabase.co");
        assert_eq!(sb_set::ANON_KEY.get(&merged), "sb_publishable_real");
        assert_eq!(deploy_set::ASC_PRIVATE_KEY.get(&merged), "/real/AuthKey.p8");
        assert_eq!(deploy_set::APNS_PRIVATE_KEY.get(&merged), "/real/ApnsKey.p8");
        assert_eq!(
            deploy_set::PLAY_SERVICE_ACCOUNT.get(&merged),
            "/real/play-sa.json"
        );
        assert_eq!(deploy_set::KEYSTORE.get(&merged), "/real/upload.jks");
        assert_eq!(fb_set::REGION.get(&merged), "europe-west1");
        assert!(push_set::ENABLED.on(&merged));
        assert!(sq_set::ENABLED.on(&merged));
        assert_eq!(sq_set::NAME.get(&merged), "local db");
        assert!(auth_set::ENABLED.on(&merged));
        assert_eq!(auth_set::TYPE.get(&merged), "Supabase");
        assert!(auth_set::GOOGLE.on(&merged));
        assert!(auth_set::provider("apple").on(&merged));
        assert!(!auth_set::platform("web").on(&merged));
        assert_eq!(auth_set::USERS_COLLECTION.get(&merged), "profiles");
        assert_eq!(deploy_set::TEAM_ID.get(&merged), "ABCDE12345");
        assert_eq!(deploy_set::APP_ID.get(&merged), "1234567890");
        assert_eq!(deploy_set::APNS_KEY_ID.get(&merged), "KEY1234567");
        assert!(deploy_set::APNS_SANDBOX.on(&merged));
        assert_eq!(
            deploy_set::GOOGLE_IOS_CLIENT_ID.get(&merged),
            "123-ios.apps.googleusercontent.com"
        );
        assert_eq!(deploy_set::ANDROID_SHA256.get(&merged), "AA:BB:CC");
        assert_eq!(deploy_set::VERSION.get(&merged), "2.0.0");
        assert_eq!(deploy_set::BUILD.get(&merged), "9");
        assert_eq!(deploy_set::TRACK.get(&merged), "beta");
        assert_eq!(deploy_set::SYNCED_HASH.get(&merged), "hash123");
    }
}
