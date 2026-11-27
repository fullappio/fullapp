use crate::core::model::{DataType, Project, VarType, Variable};
use crate::core::project_setting as setting;
use serde_json::Value;

pub fn schema_tables(schema: &Value) -> Vec<DataType> {
    let Some(definitions) = schema
        .get("definitions")
        .or_else(|| schema.pointer("/components/schemas"))
        .and_then(Value::as_object)
    else {
        return vec![];
    };
    definitions
        .iter()
        .filter_map(|(name, definition)| {
            let properties = definition.get("properties")?.as_object()?;
            let fields = properties
                .iter()
                .map(|(name, spec)| {
                    let item = if spec["type"] == "array" { &spec["items"] } else { spec };
                    let ty = match item["type"].as_str().unwrap_or("string") {
                        "integer" => VarType::Integer,
                        "number" => VarType::Double,
                        "boolean" => VarType::Boolean,
                        "string" if matches!(item["format"].as_str(), Some("date" | "date-time" | "timestamp" | "timestamptz")) => VarType::DateTime,
                        _ => VarType::String,
                    };
                    let mut field = Variable::new(name, ty, "");
                    field.is_list = spec["type"] == "array";
                    field
                })
                .collect();
            Some(DataType {
                name: name.clone(),
                fields,
                folder: "Supabase".into(),
            })
        })
        .collect()
}

pub(crate) fn apply_schema(p: &mut Project, schema: &Value) -> Result<usize, String> {
    let tables = schema_tables(schema);
    if tables.is_empty() {
        return Err("No table definitions were found. Import an OpenAPI schema containing definitions or components/schemas.".into());
    }
    let count = tables.len();
    for table in tables {
        if let Some(existing) = p
            .data_types
            .iter_mut()
            .find(|t| t.folder == "Supabase" && t.name == table.name)
        {
            *existing = table;
        } else if !p.data_types.iter().any(|t| t.name == table.name) {
            p.data_types.push(table);
        }
    }
    setting::supabase::SCHEMA_JSON.set(p, schema.to_string());
    Ok(count)
}


pub fn export_file(p: &Project) -> Option<crate::export::codegen::CodeFile> {
    if setting::supabase::ENABLED.on(p) {
        let q = crate::localization::dart_string;
        let mut code = SUPABASE_CODE
            .replace("PROJECT_URL", &q(&crate::setting::integration::supabase::page::api_url(p)))
            .replace("PUBLIC_KEY", &q(&crate::setting::integration::supabase::page::api_key(p)))
            .replace("SCHEMA_NAME", &q(&setting::supabase::SCHEMA.get(p)))
            .replace("BUCKET_NAME", &q(&setting::supabase::BUCKET.get(p)))
            .replace("AUTH_REDIRECT", &q(&setting::supabase::AUTH_REDIRECT.get(p)));
        code = code
            .replace(
                "SIGNED_EXPIRY",
                &setting::supabase::SIGNED_EXPIRY.get(p)
                    .parse::<u32>()
                    .unwrap_or(3600)
                    .max(1)
                    .to_string(),
            )
            .replace(
                "FILE_URL",
                if setting::supabase::PRIVATE_BUCKET.on(p) {
                    "await signedUrl(path)"
                } else {
                    "client.storage.from(defaultBucket).getPublicUrl(path)"
                },
            );
        if p.data_types.iter().any(|t| t.folder == "Supabase" && crate::action::export::uses_table(p, &t.name)) {
            code.push_str(crate::action::export::SUPABASE_TABLE);
        }
        for table in p.data_types.iter().filter(|t| t.folder == "Supabase") {
            if crate::action::export::uses_table(p, &table.name) {
                code.push_str(&format!("\n// Table: {}\nclass {}Table extends SupabaseTable {{\n  {}Table() : super({});\n  static SupabaseQueryBuilder get query => SupaFlow.client.from({});\n}}\n",table.name,crate::export::codegen::pascal(&table.name),crate::export::codegen::pascal(&table.name),q(&table.name),q(&table.name)));
            } else {
                code.push_str(&format!("\n// Table: {}\nclass {}Table {{\n  static SupabaseQueryBuilder get query => SupaFlow.client.from({});\n}}\n",table.name,crate::export::codegen::pascal(&table.name),q(&table.name)));
            }
        }
        if crate::run::local_backend::supabase(p) {
            code = code
                .replacen("import 'package:supabase_flutter/supabase_flutter.dart';\n", "import 'package:supabase_flutter/supabase_flutter.dart';\nimport '/backend/local_backend.dart';\n", 1)
                .replace("  static const projectUrl = String.fromEnvironment(", "  static String get projectUrl => LocalBackend.supabaseUrl;\n  static const configuredUrl = String.fromEnvironment(")
                .replace("  static const publicKey = String.fromEnvironment(", "  static String get publicKey => LocalBackend.supabaseKey;\n  static const configuredKey = String.fromEnvironment(")
                .replace("  static Future<void> initialize() async {\n", "  static Future<void> initialize() async {\n    await LocalBackend.load();\n");
        }
        return Some(crate::export::codegen::CodeFile {
            path: "lib/backend/supabase/supabase.dart".into(),
            text: code,
        });
    }
    None
}

const SUPABASE_CODE: &str = r#"import 'dart:typed_data';
import 'package:supabase_flutter/supabase_flutter.dart';
export 'package:supabase_flutter/supabase_flutter.dart';

class SupaFlow {
  static const projectUrl = String.fromEnvironment('SUPABASE_URL', defaultValue: PROJECT_URL);
  static const publicKey = String.fromEnvironment('SUPABASE_ANON_KEY', defaultValue: PUBLIC_KEY);
  static const schema = SCHEMA_NAME;
  static const defaultBucket = BUCKET_NAME;
  static const redirectUrl = AUTH_REDIRECT;
  static SupabaseClient get client => Supabase.instance.client;
  static User? get currentUser => client.auth.currentUser;
  static Future<void> initialize() async {
    if (projectUrl.isEmpty || publicKey.isEmpty) { throw StateError('Set Supabase URL and public key for this environment.'); }
    await Supabase.initialize(url: projectUrl, publishableKey: publicKey, postgrestOptions: const PostgrestClientOptions(schema: schema));
  }
  static SupabaseQueryBuilder table(String name) => client.from(name);
  static Future<AuthResponse> signIn(String email, String password) => client.auth.signInWithPassword(email: email, password: password);
  static Future<AuthResponse> signUp(String email, String password) => client.auth.signUp(email: email, password: password, emailRedirectTo: redirectUrl.isEmpty ? null : redirectUrl);
  static Future<void> signOut() => client.auth.signOut();
  static Future<void> resetPassword(String email) => client.auth.resetPasswordForEmail(email, redirectTo: redirectUrl.isEmpty ? null : redirectUrl);
  static Future<bool> signInWithOAuth(OAuthProvider provider) => client.auth.signInWithOAuth(provider, redirectTo: redirectUrl.isEmpty ? null : redirectUrl);
  static Future<String> upload(String path, Uint8List bytes) => client.storage.from(defaultBucket).uploadBinary(path, bytes);
  static Future<String> fileUrl(String path) async => FILE_URL;
  static Future<String> signedUrl(String path, {int expiresIn = SIGNED_EXPIRY}) => client.storage.from(defaultBucket).createSignedUrl(path, expiresIn);
}
"#;


#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn schema_sync_and_export_connect_client_and_follow_environment() {
        let mut p = Project::blank("Supabase");
        let schema = json!({"definitions":{"profiles":{"properties":{"id":{"type":"string"},"active":{"type":"boolean"}}}}});
        assert_eq!(apply_schema(&mut p, &schema).unwrap(), 1);
        assert_eq!(apply_schema(&mut p, &schema).unwrap(), 1);
        assert_eq!(p.data_types.len(), 1);
        setting::supabase::ENABLED.set(&mut p, true);
        for (key, value) in [
            (setting::supabase::URL, "https://prod.example"),
            (setting::supabase::ANON_KEY, "public-client-key"),
            (setting::supabase::ACCESS_TOKEN, "private-management-token"),
        ] {
            key.set(&mut p, value);
        }
        p.current_env = "Development".into();
        crate::setting::project_setup::environment::model::connection(&p, &setting::supabase::URL).set(&mut p, "https://dev.example");
        crate::setting::project_setup::environment::model::connection(&p, &setting::supabase::ANON_KEY).set(&mut p, "dev-public-key");
        let files = crate::export::codegen::all_files(&p);
        let text = files
            .iter()
            .map(|f| f.text.clone())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("https://dev.example"));
        assert!(!text.contains("https://prod.example"));
        assert!(!text.contains("private-management-token"));
        assert!(files
            .iter()
            .find(|f| f.path == "lib/main.dart")
            .unwrap()
            .text
            .contains("await SupaFlow.initialize()"));
        assert!(text.contains("class ProfilesTable"));
        assert!(text.contains("supabase_flutter:"));
    }
}
