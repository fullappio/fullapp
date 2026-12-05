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

pub fn apply_schema(p: &mut Project, schema: &Value) -> Result<usize, String> {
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
    if !crate::setting::integration::supabase::page::ready(p) {
        return None;
    }
    let q = crate::localization::dart_string;
    let mut code = SUPABASE_CODE
        .replace("PROJECT_URL", &q(&crate::setting::integration::supabase::page::api_url(p)))
        .replace("PUBLIC_KEY", &q(&crate::setting::integration::supabase::page::api_key(p)))
        .replace("SCHEMA_NAME", &q(&schema_name(p)))
        .replace("BUCKET_NAME", &q(setting::supabase::BUCKET.get(p).trim()))
        .replace("PRIVATE_BUCKET", if setting::supabase::PRIVATE_BUCKET.on(p) { "true" } else { "false" })
        .replace("AUTH_REDIRECT", &q(&crate::setting::integration::supabase::page::auth_redirect(p)))
        .replace("SIGNED_EXPIRY", &signed_expiry(p).to_string());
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
    if crate::setting::app_setting::push::supabase_push_active(p) && crate::setting::project_setup::firebase::export::ready(p) {
        code = code
            .replacen(
                "import 'package:supabase_flutter/supabase_flutter.dart';\n",
                "import 'package:firebase_messaging/firebase_messaging.dart';\nimport 'package:supabase_flutter/supabase_flutter.dart';\n",
                1,
            )
            .replacen(
                "  static Future<String> signedUrl(String path, {int expiresIn = signedUrlExpiry, String? bucket}) => client.storage.from(bucket ?? defaultBucket).createSignedUrl(path, expiresIn);\n}\n",
                "  static Future<String> signedUrl(String path, {int expiresIn = signedUrlExpiry, String? bucket}) => client.storage.from(bucket ?? defaultBucket).createSignedUrl(path, expiresIn);\n  static Future<NotificationSettings> requestPushPermission() => FirebaseMessaging.instance.requestPermission();\n  static Future<String?> getFcmToken() async {\n    if (!kIsWeb && defaultTargetPlatform == TargetPlatform.iOS) {\n      await FirebaseMessaging.instance.getAPNSToken();\n    }\n    return FirebaseMessaging.instance.getToken();\n  }\n}\n",
                1,
            );
    }
    if crate::run::local_backend::supabase(p) {
        code = code
            .replacen("import 'package:supabase_flutter/supabase_flutter.dart';\n", "import 'package:supabase_flutter/supabase_flutter.dart';\nimport '/backend/local_backend.dart';\n", 1)
            .replace("  static const projectUrl = String.fromEnvironment(", "  static String get projectUrl => LocalBackend.supabaseUrl;\n  static const configuredUrl = String.fromEnvironment(")
            .replace("  static const publicKey = String.fromEnvironment(", "  static String get publicKey => LocalBackend.supabaseKey;\n  static const configuredKey = String.fromEnvironment(")
            .replace("  static Future<void> initialize() async {\n", "  static Future<void> initialize() async {\n    await LocalBackend.load();\n");
    }
    Some(crate::export::codegen::CodeFile {
        path: "lib/backend/supabase/supabase.dart".into(),
        text: code,
    })
}

pub fn schema_name(p: &Project) -> String {
    let s = setting::supabase::SCHEMA.get(p).trim().to_string();
    if s.is_empty() { "public".into() } else { s }
}

pub fn signed_expiry(p: &Project) -> u32 {
    setting::supabase::SIGNED_EXPIRY.get(p).trim().parse::<u32>().unwrap_or(3600).max(1)
}

/// L'app reçoit le retour de Supabase Auth (OAuth, confirmation d'email,
/// réinitialisation du mot de passe) par un lien profond : Supabase Auth est
/// branché et l'URL de retour a un schéma propre à l'app.
pub fn deep_link(p: &Project) -> Option<(String, String)> {
    let auth = setting::auth::ENABLED.on(p) && setting::auth::TYPE.str(p) == "Supabase" && crate::setting::integration::supabase::page::ready(p);
    if !auth { return None; }
    let url = crate::setting::integration::supabase::page::auth_redirect(p);
    let (scheme, rest) = url.split_once("://")?;
    if scheme.is_empty() || scheme.starts_with("http") || !crate::setting::general::app_details::scheme_valid(scheme) { return None; }
    let host = rest.split(['/', '?', '#']).next().unwrap_or("").to_string();
    Some((scheme.to_string(), host))
}

/// Les fichiers des plateformes : le filtre d'intention Android et le schéma
/// d'URL iOS du lien de retour de Supabase Auth.
pub fn platform_file(p: &Project, path: &str, source: String) -> String {
    let Some((scheme, host)) = deep_link(p) else { return source };
    let xml = crate::setting::app_setting::auth::xml;
    match path {
        "android/app/src/main/AndroidManifest.xml" => {
            let data = if host.is_empty() { format!("<data android:scheme=\"{}\" />", xml(&scheme)) } else { format!("<data android:scheme=\"{}\" android:host=\"{}\" />", xml(&scheme), xml(&host)) };
            if source.contains(&data) { return source; }
            let Some(at) = source.find("        </activity>") else { return source };
            let filter = format!("            <!-- Supabase Auth: Google, Apple and GitHub sign-in, email confirmation and password reset come back here -->\n            <intent-filter>\n                <action android:name=\"android.intent.action.VIEW\" />\n                <category android:name=\"android.intent.category.DEFAULT\" />\n                <category android:name=\"android.intent.category.BROWSABLE\" />\n                {data}\n            </intent-filter>\n");
            let mut s = source;
            s.insert_str(at, &filter);
            s
        }
        "ios/Runner/Info.plist" => {
            let entry = format!("<string>{}</string>", xml(&scheme));
            if source.contains(&entry) { return source; }
            let dict = format!("        <dict>\n        <key>CFBundleTypeRole</key>\n        <string>Editor</string>\n        <key>CFBundleURLSchemes</key>\n        <array>\n        {entry}\n        </array>\n        </dict>\n");
            let mut s = source;
            let types = "<key>CFBundleURLTypes</key>\n    <array>\n";
            match s.find(types) {
                Some(at) => s.insert_str(at + types.len(), &dict),
                None => {
                    if let Some(at) = s.rfind("</dict>") {
                        let line = s[..at].rfind('\n').map(|n| n + 1).unwrap_or(at);
                        let at = if s[line..at].trim().is_empty() { line } else { at };
                        s.insert_str(at, &format!("    <key>CFBundleURLTypes</key>\n    <array>\n{dict}    </array>\n"));
                    }
                }
            }
            s
        }
        _ => source,
    }
}

const SUPABASE_CODE: &str = r#"import 'package:flutter/foundation.dart';
import 'package:supabase_flutter/supabase_flutter.dart';
export 'package:supabase_flutter/supabase_flutter.dart';

class SupaFlow {
  static const projectUrl = String.fromEnvironment('SUPABASE_URL', defaultValue: PROJECT_URL);
  static const publicKey = String.fromEnvironment('SUPABASE_ANON_KEY', defaultValue: PUBLIC_KEY);
  static const schema = SCHEMA_NAME;
  static const defaultBucket = BUCKET_NAME;
  static const privateBucket = PRIVATE_BUCKET;
  static const signedUrlExpiry = SIGNED_EXPIRY;
  static const redirectUrl = AUTH_REDIRECT;
  static bool _ready = false;

  /// Supabase answered at start-up: false when its URL or key is missing.
  static bool get ready => _ready;

  /// Where Supabase Auth sends the user back (OAuth, email confirmation,
  /// password reset): the app's deep link on Android and iOS, the Site URL of
  /// the Supabase project on the web.
  static String? get authRedirect => kIsWeb || redirectUrl.isEmpty ? null : redirectUrl;
  static SupabaseClient get client => Supabase.instance.client;
  static User? get currentUser => _ready ? client.auth.currentUser : null;
  static Future<void> initialize() async {
    if (projectUrl.isEmpty || publicKey.isEmpty) {
      debugPrint('Supabase is not configured: set its URL and public key in Project Settings > Backend > Supabase.');
      return;
    }
    await Supabase.initialize(url: projectUrl, publishableKey: publicKey, postgrestOptions: const PostgrestClientOptions(schema: schema));
    _ready = true;
  }
  static SupabaseQueryBuilder table(String name) => client.from(name);
  static Future<AuthResponse> signIn(String email, String password) => client.auth.signInWithPassword(email: email, password: password);
  static Future<AuthResponse> signUp(String email, String password) => client.auth.signUp(email: email, password: password, emailRedirectTo: authRedirect);
  static Future<void> signOut() => client.auth.signOut();
  static Future<void> resetPassword(String email) => client.auth.resetPasswordForEmail(email, redirectTo: authRedirect);
  static Future<bool> signInWithOAuth(OAuthProvider provider) => client.auth.signInWithOAuth(provider, redirectTo: authRedirect);
  static Future<String> upload(String path, Uint8List bytes, {String? bucket}) => client.storage.from(bucket ?? defaultBucket).uploadBinary(path, bytes);

  /// The URL of an uploaded file: a signed URL for a private bucket, the
  /// public URL otherwise.
  static Future<String> fileUrl(String path, {String? bucket}) async {
    final storage = client.storage.from(bucket ?? defaultBucket);
    return privateBucket ? await storage.createSignedUrl(path, signedUrlExpiry) : storage.getPublicUrl(path);
  }
  static Future<String> signedUrl(String path, {int expiresIn = signedUrlExpiry, String? bucket}) => client.storage.from(bucket ?? defaultBucket).createSignedUrl(path, expiresIn);
}
"#;

#[cfg(any(test, feature = "test-support"))]
pub const TEST_PROJECT_FILE: &str = "golden/project/supabase_actions.json";
#[cfg(any(test, feature = "test-support"))]
pub const TEST_URL: &str = "https://example.supabase.co";
/// La clé publique factice du projet de test, la même que celle de
/// l'émulateur Supabase des tests de bout en bout.
#[cfg(any(test, feature = "test-support"))]
pub const TEST_KEY: &str = "supabase_anon_key_example";
#[cfg(any(test, feature = "test-support"))]
pub const TEST_SCHEMA: &str = r#"{"swagger":"2.0","paths":{"/todos":{},"/rpc/add_numbers":{"post":{"parameters":[{"name":"args","in":"body","required":true,"schema":{"type":"object","required":["a","b"],"properties":{"a":{"type":"integer","format":"integer"},"b":{"type":"integer","format":"integer"}}}}]}}},"definitions":{"todos":{"required":["id"],"properties":{"id":{"type":"integer","format":"bigint"},"title":{"type":"string","format":"text"},"completed":{"type":"boolean","format":"boolean"}}}}}"#;

/// Un projet branché sur Supabase (valeurs factices) qui se sert de chaque
/// action Supabase : lignes, requête d'un widget, RPC, Edge Function, envoi
/// de médias, et toute l'authentification (email, Google, Apple, GitHub,
/// changement d'email et de mot de passe).
#[cfg(any(test, feature = "test-support"))]
pub fn test_project() -> Project {
    use crate::core::bindings::{Binding, Source};
    use crate::core::model::*;
    let call = |kind: &str, params: &[(&str, String)], output: Option<&str>| {
        let mut c = crate::action::new_call(crate::action::def(kind).unwrap());
        for (k, v) in params { c.params.insert((*k).into(), v.clone()); }
        if let Some(o) = output { c.output = o.into(); }
        Action::Do(c)
    };
    let s = |v: &str| v.to_string();
    let with_id = |kind: Kind, id: u64| { let mut n = Node::new(kind); n.id = id; n };
    let field = |id: u64, label: &str, password: bool| {
        let mut n = with_id(Kind::TextField, id);
        *n.props.label_mut() = label.into();
        *n.props.obscure_mut() = password;
        n
    };
    let button = |id: u64, label: &str, actions: Vec<Action>| {
        let mut b = with_id(Kind::Button, id);
        *b.props.text_mut() = label.into();
        b.flows.push(ActionFlow { trigger: Trigger::OnTap, actions });
        b
    };
    let title = |id: u64, text: &str| { let mut n = with_id(Kind::Text, id); *n.props.text_mut() = text.into(); n };
    let mut p = project_from_template("Blank", "supabase_actions");
    setting::supabase::ENABLED.set(&mut p, true);
    setting::supabase::URL.set(&mut p, TEST_URL);
    setting::supabase::ANON_KEY.set(&mut p, TEST_KEY);
    setting::supabase::PROJECT_REF.set(&mut p, "example");
    setting::supabase::PROJECT_NAME.set(&mut p, "Example");
    setting::supabase::ORGANIZATION.set(&mut p, "acme");
    setting::supabase::BUCKET.set(&mut p, "media");
    setting::supabase::PRIVATE_BUCKET.set(&mut p, true);
    setting::supabase::SIGNED_EXPIRY.set(&mut p, "600");
    apply_schema(&mut p, &serde_json::from_str(TEST_SCHEMA).unwrap()).unwrap();
    let mut edge = crate::editor::code::custom::new_file(&p, crate::action::online::EDGE);
    edge.name = "greet".into();
    edge.parameters = vec![crate::editor::code::custom::Parameter { name: "name".into(), ..Default::default() }];
    edge.return_type = "String".into();
    edge.source = crate::action::online::edge_boilerplate(&edge);
    p.custom_code.push(edge);
    let home = p.pages[0].id;
    let mut login = Page::new("LoginPage");
    login.id = 9700;
    let w = |id: u64| format!("{{{{{}{id}}}}}", crate::editor::data::variable_sources::WIDGET_REF);
    login.root.children = vec![
        title(9705, "Sign in"),
        field(9701, "Email", false),
        field(9702, "Password", true),
        button(9703, "Log In", vec![call("login", &[("email", w(9701)), ("password", w(9702)), ("then", home.to_string())], None)]),
        button(9704, "Create Account", vec![call("create_account", &[("email", w(9701)), ("password", w(9702)), ("confirm", w(9702)), ("then", home.to_string())], None)]),
        button(9706, "Forgot password?", vec![call("reset_password", &[("email", w(9701))], None)]),
        button(9707, "Continue with Google", vec![call("login", &[("provider", s("Google")), ("then", home.to_string())], None)]),
        button(9708, "Continue with Apple", vec![call("login", &[("provider", s("Apple")), ("then", home.to_string())], None)]),
        button(9709, "Continue with GitHub", vec![call("login", &[("provider", s("GitHub")), ("then", home.to_string())], None)]),
    ];
    let mut user = with_id(Kind::Text, 9721);
    let mut binding = Binding::new(Source::Global, "Authenticated User / Email");
    binding.ty = Some(VarType::String);
    user.props.bindings.insert("text".into(), binding);
    let mut list = with_id(Kind::ListView, 9722);
    list.inspector.backend = Some(crate::editor::property::inspector::BackendQuery {
        kind: crate::editor::property::inspector::QueryKind::Supabase,
        source: "todos".into(),
        limit: 20,
        ..Default::default()
    });
    list.children.push(title(9723, "Todo"));
    p.pages[0].root.children = vec![
        title(9720, "Todos"),
        user,
        list,
        button(9731, "Rows", vec![
            call("insert_row", &[("table", s("todos")), ("fields", s("title: From FullApp\ncompleted: false"))], Some("insertedRow")),
            call("update_row", &[("table", s("todos")), ("filter", s("id = 1")), ("fields", s("completed: true"))], None),
            call("query_rows", &[("table", s("todos")), ("filter", s("id > 0")), ("limit", s("5"))], Some("rows")),
            call("delete_row", &[("table", s("todos")), ("filter", s("id = 2"))], None),
        ]),
        button(9732, "Functions", vec![
            call("supabase_rpc_call", &[("function", s("add_numbers")), ("arg:a", s("2")), ("arg:b", s("3"))], Some("sum")),
            call("supabase_edge_function_call", &[("name", s("greet")), ("arg:name", s("Ada"))], Some("greeting")),
        ]),
        button(9733, "Upload", vec![call("upload_save_media", &[("source", s("Gallery"))], Some("uploadedFileUrl"))]),
        button(9734, "Account", vec![
            call("update_email", &[("email", s("new@example.com"))], None),
            call("update_password", &[("password", s("new-password"))], None),
        ]),
        button(9735, "Log Out", vec![call("logout", &[("then", login.id.to_string())], None)]),
    ];
    let entry = login.id;
    p.pages.push(login);
    crate::setting::app_setting::auth::set_enabled(&mut p, true);
    setting::auth::TYPE.set(&mut p, "Supabase");
    setting::auth::ENTRY_PAGE.set(&mut p, entry.to_string());
    p.initial_page = entry;
    setting::app::LOGGED_IN_PAGE.set(&mut p, home.to_string());
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn golden() -> Project {
        let text = std::fs::read_to_string(crate::repo::root().join(TEST_PROJECT_FILE)).expect(TEST_PROJECT_FILE);
        crate::core::model::project_from_json(&text).unwrap()
    }

    fn all_text(files: &[crate::export::codegen::CodeFile]) -> String {
        files.iter().map(|f| f.text.as_str()).collect::<Vec<_>>().join("\n")
    }

    fn platform(p: &Project, path: &str) -> String {
        crate::editor::code::file_editor::export_files(p).into_iter().find(|f| f.path == path).map(|f| f.text).unwrap_or_else(|| panic!("no {path}"))
    }

    #[test]
    #[ignore = "writes golden/project/supabase_actions.json from test_project()"]
    fn write_the_test_project() {
        std::fs::write(crate::repo::root().join(TEST_PROJECT_FILE), crate::core::model::project_to_json(&test_project())).unwrap();
    }

    #[test]
    fn a_connected_project_exports_every_supabase_action() {
        let p = golden();
        assert!(crate::setting::integration::supabase::page::ready(&p));
        assert!(crate::setting::app_setting::auth::issues(&p).is_empty(), "{:?}", crate::setting::app_setting::auth::issues(&p));
        assert!(crate::setting::integration::supabase::page::issues(&p).is_empty());
        let calls = crate::action::export::calls(&p);
        assert_eq!(calls.len(), 16);
        for c in &calls {
            assert!(crate::action::export::problems(c, &p).is_empty(), "{}: {:?}", c.kind, crate::action::export::problems(c, &p));
        }
        let files = crate::export::codegen::all_files(&p);
        let all = all_text(&files);
        for want in [
            "final insertedRow = await TodosTable().insert({'title': 'From FullApp', 'completed': false});",
            "await TodosTable().update(data: {'completed': true}, matchingRows: (rows) => rows.eqOrNull('id', 1),);",
            "final rows = await TodosTable().queryRows(queryFn: (q) => q.gtOrNull('id', 0), limit: 5,);",
            "await TodosTable().delete(matchingRows: (rows) => rows.eqOrNull('id', 2),);",
            "SupaFlow.client.rpc(",
            "'add_numbers',",
            "Supabase.instance.client.functions.invoke(",
            "'greet',",
            "await uploadSupabaseStorageFiles(bucketName: 'media', selectedFiles: selectedMedia,)",
            "return SupaFlow.fileUrl(selectedFile.storagePath, bucket: bucketName);",
            "authManager.signInWithEmail(context,",
            "authManager.createAccountWithEmail(context,",
            "authManager.resetPassword(",
            "await authManager.signInWithGoogle(context)",
            "await authManager.signInWithApple(context)",
            "await authManager.signInWithGithub(context)",
            "await authManager.updateEmail(",
            "await authManager.updatePassword(",
            "authManager.signOut()",
            "signInWithOAuth(provider, redirectTo: SupaFlow.authRedirect)",
            "emailRedirectTo: SupaFlow.authRedirect",
            "resetPasswordForEmail(email.trim(), redirectTo: SupaFlow.authRedirect)",
        ] {
            assert!(all.contains(want), "{want}");
        }
        let supabase = files.iter().find(|f| f.path == "lib/backend/supabase/supabase.dart").unwrap();
        for want in [
            "defaultValue: 'https://example.supabase.co'",
            "static const defaultBucket = 'media';",
            "static const privateBucket = true;",
            "static const signedUrlExpiry = 600;",
            "static const redirectUrl = 'supabaseactions://login-callback';",
            "class TodosTable extends SupabaseTable {",
        ] {
            assert!(supabase.text.contains(want), "{want}\n{}", supabase.text);
        }
        let main = files.iter().find(|f| f.path == "lib/main.dart").unwrap();
        assert!(main.text.contains("  try {\n    await SupaFlow.initialize();\n  } catch (e) {"), "{}", main.text);
        let manifest = platform(&p, "android/app/src/main/AndroidManifest.xml");
        assert!(manifest.contains("Supabase Auth:") && manifest.contains("<data android:scheme=\"supabaseactions\" android:host=\"login-callback\" />"), "{manifest}");
        let plist = platform(&p, "ios/Runner/Info.plist");
        assert!(plist.contains("<string>supabaseactions</string>"), "{plist}");
    }

    #[test]
    fn nothing_supabase_is_exported_when_it_is_off_or_incomplete() {
        let connected = golden();
        let mut off = connected.clone();
        setting::supabase::ENABLED.set(&mut off, false);
        let mut no_key = connected.clone();
        setting::supabase::ANON_KEY.clear(&mut no_key);
        let mut no_url = connected.clone();
        setting::supabase::URL.clear(&mut no_url);
        for (name, p) in [("off", &off), ("no key", &no_key), ("no url", &no_url)] {
            assert!(!crate::setting::integration::supabase::page::ready(p), "{name}");
            let files = crate::export::codegen::all_files(p);
            assert!(!files.iter().any(|f| f.path.starts_with("lib/backend/supabase/")), "{name}: {:?}", files.iter().map(|f| &f.path).collect::<Vec<_>>());
            let main = files.iter().find(|f| f.path == "lib/main.dart").unwrap();
            assert!(!main.text.contains("SupaFlow") && !main.text.contains("backend/supabase"), "{name}");
            let all = all_text(&files);
            assert!(!all.contains("TodosTable().") && !all.contains("SupaFlow.client.rpc(") && !all.contains("functions.invoke("), "{name}");
            for c in crate::action::export::calls(p).iter().filter(|c| matches!(c.kind.as_str(), "insert_row" | "supabase_rpc_call" | "supabase_edge_function_call")) {
                assert!(!crate::action::problems(&crate::core::model::Action::Do(c.clone()), p).is_empty(), "{name}: {} is reported", c.kind);
            }
            assert!(!crate::setting::app_setting::auth::issues(p).is_empty(), "{name}: Supabase Auth is reported");
            assert!(!platform(p, "android/app/src/main/AndroidManifest.xml").contains("Supabase Auth:"), "{name}");
        }
    }

    #[test]
    fn an_upload_without_a_bucket_is_a_problem_not_an_empty_upload() {
        let mut p = golden();
        setting::supabase::BUCKET.clear(&mut p);
        let upload = crate::action::export::calls(&p).into_iter().find(|c| c.kind == "upload_save_media").unwrap();
        assert!(!crate::action::export::problems(&upload, &p).is_empty());
        assert!(!all_text(&crate::export::codegen::all_files(&p)).contains("uploadSupabaseStorageFiles(bucketName: ''"));
    }

    #[test]
    fn a_web_or_http_redirect_adds_no_deep_link() {
        let mut p = golden();
        assert_eq!(deep_link(&p), Some(("supabaseactions".into(), "login-callback".into())));
        setting::supabase::AUTH_REDIRECT.set(&mut p, "https://example.com/welcome");
        assert_eq!(deep_link(&p), None);
        setting::supabase::AUTH_REDIRECT.set(&mut p, "myapp://auth");
        assert_eq!(deep_link(&p), Some(("myapp".into(), "auth".into())));
        assert!(platform(&p, "android/app/src/main/AndroidManifest.xml").contains("android:scheme=\"myapp\""));
    }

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

/// Le code exporté contre l'émulateur Supabase (GoTrue et PostgREST, voir
/// AGENTS.md) : compte, connexion, déconnexion, changement de mot de passe et
/// d'email, réinitialisation, puis insertion, modification, lecture et
/// suppression de lignes, avec les classes et l'authManager exportés.
#[cfg(test)]
mod end_to_end {
    use super::*;
    use std::path::PathBuf;
    use std::process::Command;

    fn flutter() -> PathBuf {
        if let Some(f) = std::env::var_os("FLUTTER") { return f.into(); }
        let home = PathBuf::from(std::env::var("HOME").unwrap_or_default());
        ["flutter/bin/flutter", "development/flutter/bin/flutter"].iter().map(|p| home.join(p)).find(|p| p.is_file()).unwrap_or_else(|| "flutter".into())
    }

    const DART_TEST: &str = r#"import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:__PACKAGE__/auth/auth_util.dart';
import 'package:__PACKAGE__/backend/supabase/supabase.dart';

void main() {
  testWidgets('Supabase: auth and rows through the exported code', (tester) async {
    HttpOverrides.global = null;
    SharedPreferences.setMockInitialValues({});
    // The deep links of Supabase Auth (app_links) have no platform side in tests.
    final messenger = TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;
    for (final name in ['com.llfbandit.app_links/events', 'com.llfbandit.app_links/messages']) {
      messenger.setMockMethodCallHandler(MethodChannel(name), (call) async => null);
    }
    late BuildContext context;
    await tester.pumpWidget(MaterialApp(home: Scaffold(body: Builder(builder: (c) {
      context = c;
      return const SizedBox();
    }))));
    await tester.runAsync(() async {
      await SupaFlow.initialize();
      expect(SupaFlow.ready, isTrue);
      final email = Platform.environment['FULLAPP_SUPABASE_EMAIL']!;
      final created = await authManager.createAccountWithEmail(context, email, 'first-password');
      expect(created?.email, email);
      expect(currentUserEmail, email);
      expect(currentUserUid, created!.id);
      await authManager.signOut();
      expect(currentUserUid, '');
      final again = await authManager.signInWithEmail(context, email, 'first-password');
      expect(again?.id, created.id);
      await authManager.updatePassword(newPassword: 'second-password', context: context);
      final changed = 'changed-$email';
      await authManager.updateEmail(email: changed, context: context);
      expect((await SupaFlow.client.auth.getUser()).user?.email, changed);
      await authManager.signOut();
      final back = await authManager.signInWithEmail(context, changed, 'second-password');
      expect(back?.id, created.id);
      expect(currentUserEmail, changed);
      await authManager.resetPassword(email: changed, context: context);
      stdout.writeln('SUPABASE_AUTH_OK ${created.id}');

      final inserted = await TodosTable().insert({'title': 'From FullApp', 'completed': false});
      final id = inserted['id'];
      expect(id, isNotNull);
      await TodosTable().update(data: {'completed': true}, matchingRows: (rows) => rows.eqOrNull('id', id));
      final rows = await TodosTable().queryRows(queryFn: (q) => q.eqOrNull('id', id), limit: 5);
      expect(rows.single['completed'], isTrue);
      expect(rows.single['title'], 'From FullApp');
      await TodosTable().delete(matchingRows: (rows) => rows.eqOrNull('id', id));
      expect(await TodosTable().queryRows(queryFn: (q) => q.eqOrNull('id', id)), isEmpty);
      stdout.writeln('SUPABASE_ROWS_OK $id');
      await authManager.signOut();
    });
    await tester.pumpWidget(const SizedBox());
  });
}
"#;

    #[test]
    #[ignore = "needs the Supabase emulator (AGENTS.md, port 4200) and Flutter: cargo test -p fullapp-build-core supabase_end_to_end -- --ignored --nocapture"]
    fn supabase_end_to_end() {
        let base = std::env::var("FULLAPP_SUPABASE").unwrap_or_else(|_| "http://127.0.0.1:4200".into()).trim_end_matches('/').to_string();
        let client = fullapp_platform::http::client().unwrap();
        let up = client.get(format!("{base}/rest/v1/todos?limit=1")).header("apikey", TEST_KEY).send().map(|r| r.status().is_success()).unwrap_or(false);
        assert!(up, "the Supabase emulator does not answer on {base}: start it (AGENTS.md › Émulateurs locaux) or set FULLAPP_SUPABASE");
        let text = std::fs::read_to_string(crate::repo::root().join(TEST_PROJECT_FILE)).unwrap();
        let p = crate::core::model::project_from_json(&text).unwrap();
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
        let dir = std::env::temp_dir().join(format!("fullapp-supabase-e2e-{stamp}"));
        std::fs::create_dir_all(&dir).unwrap();
        crate::export::codegen::export_report(&p, &dir).unwrap_or_else(|e| panic!("export: {e}"));
        let pubspec_path = dir.join("pubspec.yaml");
        let pubspec = std::fs::read_to_string(&pubspec_path).unwrap();
        let package = pubspec.lines().find_map(|l| l.strip_prefix("name: ")).unwrap().trim().to_string();
        let pubspec = if pubspec.contains("  flutter_test:") {
            pubspec.replacen("dev_dependencies:\n", "dev_dependencies:\n  shared_preferences: any\n", 1)
        } else {
            pubspec.replacen("dev_dependencies:\n", "dev_dependencies:\n  flutter_test:\n    sdk: flutter\n  shared_preferences: any\n", 1)
        };
        std::fs::write(&pubspec_path, pubspec).unwrap();
        std::fs::create_dir_all(dir.join("test")).unwrap();
        std::fs::write(dir.join("test/supabase_e2e_test.dart"), DART_TEST.replace("__PACKAGE__", &package)).unwrap();
        let flutter = flutter();
        let got = Command::new(&flutter).args(["pub", "get", "--suppress-analytics"]).current_dir(&dir).output().unwrap();
        assert!(got.status.success(), "flutter pub get: {}{}", String::from_utf8_lossy(&got.stdout), String::from_utf8_lossy(&got.stderr));
        let email = format!("fullapp-test-{stamp}@example.com");
        let run = Command::new(&flutter)
            .args(["test", "--suppress-analytics", &format!("--dart-define=SUPABASE_URL={base}"), &format!("--dart-define=SUPABASE_ANON_KEY={TEST_KEY}"), "test/supabase_e2e_test.dart"])
            .current_dir(&dir).env("FULLAPP_SUPABASE_EMAIL", &email).output().unwrap();
        let out = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(run.status.success() && out.contains("SUPABASE_AUTH_OK") && out.contains("SUPABASE_ROWS_OK"), "flutter test failed:\n{out}");
        println!("Supabase end to end ({base}): account {email} created, signed out, signed in, password and email changed, reset sent; a todo inserted, updated, read and deleted");
    }
}
