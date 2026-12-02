use super::*;
use std::path::Path;

fn fixture(name: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("fixture").join(name)).unwrap()
}

fn config() -> Config {
    Config { endpoint: "https://api.example.test/v1".into(), project: "project-1".into(), recovery_url: "https://example.test/recovery".into() }
}

fn client(replies: Vec<Result<Response, Error>>) -> (Client, std::sync::Arc<Recorded>) {
    let recorded = Recorded::new(replies);
    (Client::with_transport(config(), recorded.clone()), recorded)
}

/// Un envoi multipart retenu par le faux transport.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Uploaded {
    path: String,
    fields: Vec<(String, String)>,
    field: String,
    name: String,
    bytes: Vec<u8>,
    session: Option<String>,
}

/// Un faux transport pour le stockage : il garde les requêtes et les envois, et rend les réponses données.
struct Fake {
    replies: std::sync::Mutex<std::collections::VecDeque<Result<Response, Error>>>,
    sent: std::sync::Mutex<Vec<Request>>,
    uploaded: std::sync::Mutex<Vec<Uploaded>>,
}

impl Fake {
    fn new(replies: Vec<Result<Response, Error>>) -> std::sync::Arc<Fake> {
        std::sync::Arc::new(Fake { replies: std::sync::Mutex::new(replies.into()), sent: std::sync::Mutex::new(Vec::new()), uploaded: std::sync::Mutex::new(Vec::new()) })
    }

    fn reply(&self) -> Result<Response, Error> {
        self.replies.lock().unwrap_or_else(|lock| lock.into_inner()).pop_front().unwrap_or(Err(Error::Unreachable))
    }

    fn requests(&self) -> Vec<Request> {
        self.sent.lock().unwrap_or_else(|lock| lock.into_inner()).clone()
    }

    fn uploads(&self) -> Vec<Uploaded> {
        self.uploaded.lock().unwrap_or_else(|lock| lock.into_inner()).clone()
    }
}

impl Transport for Fake {
    fn send(&self, _config: &Config, request: &Request) -> Result<Response, Error> {
        self.sent.lock().unwrap_or_else(|lock| lock.into_inner()).push(request.clone());
        self.reply()
    }

    fn upload(&self, _config: &Config, path: &str, fields: Vec<(String, String)>, file: (&str, &str, &[u8]), session: Option<&str>) -> Result<Response, Error> {
        self.uploaded.lock().unwrap_or_else(|lock| lock.into_inner()).push(Uploaded {
            path: path.to_string(),
            fields,
            field: file.0.to_string(),
            name: file.1.to_string(),
            bytes: file.2.to_vec(),
            session: session.map(str::to_string),
        });
        self.reply()
    }
}

fn fake_client(replies: Vec<Result<Response, Error>>) -> (Client, std::sync::Arc<Fake>) {
    let fake = Fake::new(replies);
    let transport: std::sync::Arc<dyn Transport> = fake.clone();
    (Client::with_transport(config(), transport), fake)
}

/// Une fiche de fichier complète, telle que le serveur la renvoie.
const CLOUD_FILE: &str = r#"{
    "$id": "p1",
    "name": "project.json",
    "sizeOriginal": 7,
    "folder": "u/projets/p1",
    "key": "p1",
    "$permissions": ["read(\"user:u\")", "update(\"user:u\")", "delete(\"user:u\")"],
    "$createdAt": "2026-12-01T10:00:00.000+00:00",
    "$updatedAt": "2026-12-02T11:00:00.000+00:00"
}"#;

#[test]
fn signing_up_sends_a_new_user_and_reads_the_account() {
    let (client, recorded) = client(vec![Ok(Response::json(201, &fixture("user.json")))]);
    let user = client.sign_up(" Probe ", " fullapp-probe-1795916527@example.com ", "probe-pass-1234").unwrap();
    assert_eq!(user.id, "6b0b82f0c7768b8c66bf");
    assert_eq!(user.name, "Probe");
    assert_eq!(user.email, "fullapp-probe-1795916527@example.com");
    assert!(!user.email_verified);
    let sent = recorded.requests();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].method, Method::Post);
    assert_eq!(sent[0].path, "/account");
    assert_eq!(sent[0].session, None);
    let body = sent[0].body.clone().unwrap();
    assert_eq!(body["userId"], "unique()");
    assert_eq!(body["name"], "Probe");
    assert_eq!(body["email"], "fullapp-probe-1795916527@example.com");
}

#[test]
fn the_session_secret_comes_from_the_fallback_cookie_then_the_cookie_then_the_body() {
    let session = fixture("session.json");
    let fallback = Response::json(201, &session).with_header("X-Fallback-Cookies", r#"{"a_session_project-1":"secret-from-fallback"}"#);
    let cookie = Response::json(201, &session)
        .with_header("Set-Cookie", "a_session_project-1_legacy=legacy; Path=/; HttpOnly")
        .with_header("Set-Cookie", "a_session_project-1=secret-from-cookie; Path=/; HttpOnly; Secure");
    let body = Response::json(201, &session.replace(r#""secret":"""#, r#""secret":"secret-from-body""#));
    let (client, recorded) = client(vec![Ok(fallback), Ok(cookie), Ok(body), Ok(Response::json(201, &session))]);
    let first = client.sign_in("a@example.com", "password-1").unwrap();
    assert_eq!(first.secret, "secret-from-fallback");
    assert_eq!(first.user_id, "6b0b82f0c7768b8c66bf");
    assert_eq!(first.expire, "2027-11-29T01:42:09.597+00:00");
    assert_eq!(client.sign_in("a@example.com", "password-1").unwrap().secret, "secret-from-cookie");
    assert_eq!(client.sign_in("a@example.com", "password-1").unwrap().secret, "secret-from-body");
    assert_eq!(client.sign_in("a@example.com", "password-1"), Err(Error::NoSessionSecret));
    let sent = recorded.requests();
    assert_eq!(sent[0].path, "/account/sessions/email");
    assert_eq!(sent[0].body.clone().unwrap()["password"], "password-1");
}

#[test]
fn the_account_calls_carry_the_session() {
    let user = fixture("user.json");
    let (client, recorded) = client(vec![
        Ok(Response::json(200, &user)),
        Ok(Response::json(200, &user.replace(r#""name":"Probe""#, r#""name":"Probe 2""#))),
        Ok(Response::json(200, &user)),
        Ok(Response::json(200, &user)),
        Ok(Response::json(204, "")),
    ]);
    assert_eq!(client.account("s").unwrap().name, "Probe");
    assert_eq!(client.update_name("s", "Probe 2").unwrap().name, "Probe 2");
    client.update_email("s", "new@example.com", "old-password").unwrap();
    client.update_password("s", "new-password-1", "old-password").unwrap();
    client.sign_out("s").unwrap();
    let sent = recorded.requests();
    let calls: Vec<(Method, &str)> = sent.iter().map(|r| (r.method, r.path.as_str())).collect();
    assert_eq!(calls, vec![(Method::Get, "/account"), (Method::Patch, "/account/name"), (Method::Patch, "/account/email"), (Method::Patch, "/account/password"), (Method::Delete, "/account/sessions/current")]);
    assert!(sent.iter().all(|r| r.session.as_deref() == Some("s")));
    assert_eq!(sent[2].body.clone().unwrap()["password"], "old-password");
    assert_eq!(sent[3].body.clone().unwrap()["oldPassword"], "old-password");
}

#[test]
fn appwrite_errors_become_their_kind() {
    let cases = [
        ("error_password.json", 400, Error::PasswordWeak),
        ("error_email_taken.json", 409, Error::EmailTaken),
        ("error_credentials.json", 401, Error::InvalidCredentials),
        ("error_recovery_url.json", 400, Error::RecoveryUrlRefused),
        ("error_project.json", 404, Error::ProjectNotFound),
        ("error_guest.json", 401, Error::SessionExpired),
        ("error_smtp.json", 503, Error::RecoveryUnavailable),
        ("error_rate.json", 429, Error::RateLimited),
    ];
    for (file, status, kind) in cases {
        assert_eq!(Error::from_response(status, &fixture(file)), kind, "{file}");
    }
    assert_eq!(Error::from_response(502, "<html>Bad gateway</html>"), Error::Server { code: 502, message: String::new() });
    let (client, _) = client(vec![Ok(Response::json(409, &fixture("error_email_taken.json"))), Err(Error::Unreachable)]);
    assert_eq!(client.sign_up("A", "a@example.com", "password-1"), Err(Error::EmailTaken));
    assert_eq!(client.account("s"), Err(Error::Unreachable));
}

#[test]
fn what_the_studio_can_check_is_never_sent() {
    let (client, recorded) = client(vec![]);
    assert_eq!(client.sign_up("A", "a@example.com", "short"), Err(Error::PasswordTooShort));
    assert_eq!(client.sign_up("", "a@example.com", "password-1"), Err(Error::NameMissing));
    assert_eq!(client.sign_up("A", "not an email", "password-1"), Err(Error::EmailInvalid));
    assert_eq!(client.sign_in("a@example", "password-1"), Err(Error::EmailInvalid));
    assert_eq!(client.sign_in("a@example.com", ""), Err(Error::PasswordMissing));
    assert_eq!(client.update_password("s", "short", "old-password"), Err(Error::PasswordTooShort));
    assert_eq!(client.finish_recovery("https://example.test/recovery", "password-1"), Err(Error::RecoveryLinkInvalid));
    assert!(recorded.requests().is_empty());
}

#[test]
fn recovery_sends_the_link_address_and_reads_the_link_back() {
    let (client, recorded) = client(vec![Ok(Response::json(201, &fixture("recovery.json"))), Ok(Response::json(200, &fixture("recovery.json"))), Ok(Response::json(400, &fixture("error_recovery_url.json")))]);
    client.recover("a@example.com").unwrap();
    let link = "https://example.test/recovery?userId=6b0b830169780930926a&secret=ab%2Fcd+e&expire=2026-11-29T02%3A42%3A26.582%2B00%3A00";
    assert_eq!(recovery_link(link), Some(("6b0b830169780930926a".into(), "ab/cd e".into())));
    client.finish_recovery(link, "password-1").unwrap();
    assert_eq!(client.recover("a@example.com"), Err(Error::RecoveryUrlRefused));
    let sent = recorded.requests();
    assert_eq!(sent[0].body.clone().unwrap()["url"], "https://example.test/recovery");
    assert_eq!(sent[1].method, Method::Put);
    assert_eq!(sent[1].body.clone().unwrap()["secret"], "ab/cd e");
    assert_eq!(recovery_link("userId=&secret=x"), None);
    assert_eq!(recovery_link("%ZZ"), None);
}

#[test]
fn the_environment_wins_over_the_preferences_which_win_over_the_defaults() {
    let none = |_: &str| None;
    assert_eq!(Config::resolve(&Saved::default(), none), Config::default());
    let saved = Saved { endpoint: Some("https://own.example/v1/".into()), project: Some(" own ".into()), local: false };
    let mine = Config::resolve(&saved, none);
    assert_eq!((mine.endpoint.as_str(), mine.project.as_str()), ("https://own.example/v1", "own"));
    assert_eq!(mine.host(), "own.example");
    let env = |name: &str| match name {
        ENDPOINT_VAR => Some("http://localhost:8080/v1".to_string()),
        PROJECT_VAR => Some(" ".to_string()),
        RECOVERY_VAR => Some("http://localhost/recovery".to_string()),
        _ => None,
    };
    let forced = Config::resolve(&saved, env);
    assert_eq!((forced.endpoint.as_str(), forced.project.as_str(), forced.recovery_url.as_str()), ("http://localhost:8080/v1", "own", "http://localhost/recovery"));
    assert_eq!(Config::default().host(), "api.fullapp.dev");
    let text = serde_json::to_string(&Saved { local: true, ..Saved::default() }).unwrap();
    assert_eq!(serde_json::from_str::<Saved>(&text).unwrap().local, true);
    assert_eq!(serde_json::from_str::<Saved>("{}").unwrap(), Saved::default());
}

#[test]
fn without_a_keychain_the_secret_is_a_private_file() {
    let dir = tempfile::tempdir().unwrap();
    let vault = Vault::file_only(&config(), dir.path());
    let other = Vault::file_only(&Config::default(), dir.path());
    assert_eq!(vault.load(), None);
    assert_eq!(vault.store("first").unwrap(), Place::File);
    assert_eq!(vault.store("second").unwrap(), Place::File);
    other.store("other").unwrap();
    assert_eq!(vault.load().as_deref(), Some("second"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(vault.path()).unwrap().permissions().mode() & 0o777, 0o600);
    }
    vault.clear();
    assert_eq!(vault.load(), None);
    assert_eq!(other.load().as_deref(), Some("other"));
    other.clear();
    assert!(!vault.path().exists());
}

#[test]
fn every_message_exists_in_both_languages() {
    assert_eq!(fullapp_i18n::check::problems(&LOCALE), Vec::<String>::new());
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    assert_eq!(fullapp_i18n::check::unknown_keys(&LOCALE, &src), Vec::<String>::new());
    assert_eq!(fullapp_i18n::check::hardcoded_labels(&src), Vec::<String>::new());
    let french = |key: &str| fullapp_i18n::tr_in(&LOCALE, fullapp_i18n::Language::French, key, Vec::new());
    assert_eq!(french("account-error-invalid-credentials"), "E-mail ou mot de passe incorrect.");
    assert_eq!(french("account-error-email-taken"), "Un compte utilise déjà cet e-mail.");
    assert_eq!(Error::PasswordTooShort.message(), "The password is too short: use at least 8 characters.");
    assert_eq!(Error::Server { code: 500, message: "Boom".into() }.to_string(), "The account server answered with an error (500): Boom");
    assert_eq!(User { email: "ada@example.com".into(), ..User::default() }.display_name(), "ada");
}

#[test]
fn a_cloud_file_reads_its_folder_key_permissions_and_dates() {
    let file: CloudFile = serde_json::from_str(CLOUD_FILE).unwrap();
    assert_eq!(file.id, "p1");
    assert_eq!(file.name, "project.json");
    assert_eq!(file.size, 7);
    assert_eq!(file.folder, "u/projets/p1");
    assert_eq!(file.key, "p1");
    assert_eq!(file.permissions, vec!["read(\"user:u\")".to_string(), "update(\"user:u\")".to_string(), "delete(\"user:u\")".to_string()]);
    assert_eq!(file.created, "2026-12-01T10:00:00.000+00:00");
    assert_eq!(file.updated, "2026-12-02T11:00:00.000+00:00");
}

#[test]
fn a_cloud_file_belongs_to_the_user_named_in_its_permissions() {
    let file = CloudFile { permissions: vec![r#"read("user:ada")"#.into(), r#"update("user:ada")"#.into()], ..CloudFile::default() };
    assert!(file.owned_by("ada"));
    assert!(!file.owned_by("bob"));
    assert!(!CloudFile::default().owned_by("ada"));
}

#[test]
fn the_storage_queries_are_appwrite_json() {
    let value = |query: &str| serde_json::from_str::<serde_json::Value>(query).unwrap();
    assert_eq!(
        value(&query_equal("folder", &["u/projets/p1", "u/informations/a"])),
        serde_json::json!({ "method": "equal", "attribute": "folder", "values": ["u/projets/p1", "u/informations/a"] })
    );
    assert_eq!(
        value(&query_starts_with("folder", "u/projets/")),
        serde_json::json!({ "method": "startsWith", "attribute": "folder", "values": ["u/projets/"] })
    );
    assert_eq!(value(&query_limit(100)), serde_json::json!({ "method": "limit", "values": [100] }));
    assert_eq!(value(&query_cursor_after("p1")), serde_json::json!({ "method": "cursorAfter", "values": ["p1"] }));
}

#[test]
fn the_file_list_sends_encoded_queries_and_reads_the_page() {
    let page = format!(r#"{{"total": 1, "files": [{}]}}"#, CLOUD_FILE);
    let (client, fake) = fake_client(vec![Ok(Response::json(200, &page)), Ok(Response::json(200, &page)), Ok(Response::json(200, "<html>"))]);
    let queries = vec![query_limit(100), query_cursor_after("p1")];
    let listed = client.files("s", "projects", &queries).unwrap();
    assert_eq!(listed.total, 1);
    assert_eq!(listed.files.len(), 1);
    assert_eq!(listed.files[0].id, "p1");
    assert_eq!(listed.files[0].folder, "u/projets/p1");
    assert_eq!(listed.files[0].key, "p1");
    assert!(listed.files[0].owned_by("u"));
    client.files("s", "projects", &[]).unwrap();
    assert!(matches!(client.files("s", "projects", &[]), Err(Error::Server { code: 200, .. })));
    let sent = fake.requests();
    assert_eq!(sent[0].method, Method::Get);
    assert_eq!(sent[0].session.as_deref(), Some("s"));
    assert_eq!(
        sent[0].path,
        "/storage/buckets/projects/files?queries[]=%7B%22method%22%3A%22limit%22%2C%22values%22%3A%5B100%5D%7D&queries[]=%7B%22method%22%3A%22cursorAfter%22%2C%22values%22%3A%5B%22p1%22%5D%7D"
    );
    assert_eq!(sent[1].path, "/storage/buckets/projects/files");
}

#[test]
fn a_backup_over_the_limit_is_refused_before_any_call() {
    let (client, fake) = fake_client(vec![]);
    let bytes = vec![0u8; crate::admin::MAX_FILE as usize + 1];
    assert_eq!(client.upload_file("s", "projects", "p1", "project.json", None, "u", &bytes), Err(Error::FileTooLarge));
    assert!(fake.requests().is_empty());
    assert!(fake.uploads().is_empty());
}

#[test]
fn uploading_a_backup_sends_its_folder_and_owner_permissions() {
    let (client, fake) = fake_client(vec![Ok(Response::json(201, CLOUD_FILE))]);
    let bytes = b"{\"a\":1}";
    let file = client.upload_file("s", "projects", "p1", "project.json", Some("u/projets/p1/"), "u", bytes).unwrap();
    assert_eq!(file.folder, "u/projets/p1");
    assert!(file.owned_by("u"));
    let uploads = fake.uploads();
    assert_eq!(uploads.len(), 1);
    assert!(fake.requests().is_empty());
    let upload = &uploads[0];
    assert_eq!(upload.path, "/storage/buckets/projects/files");
    assert_eq!(upload.session.as_deref(), Some("s"));
    assert_eq!(upload.field, "file");
    assert_eq!(upload.name, "project.json");
    assert_eq!(upload.bytes.as_slice(), bytes.as_slice());
    assert_eq!(
        upload.fields,
        vec![
            ("fileId".to_string(), "p1".to_string()),
            ("permissions[]".to_string(), "read(\"user:u\")".to_string()),
            ("permissions[]".to_string(), "update(\"user:u\")".to_string()),
            ("permissions[]".to_string(), "delete(\"user:u\")".to_string()),
            ("folder".to_string(), "u/projets/p1".to_string()),
        ]
    );
}

#[test]
fn a_server_without_folders_is_reported() {
    let body = r#"{"$id":"p1","name":"project.json","sizeOriginal":7,"folder":"","key":"p1","$permissions":["read(\"user:u\")"],"$createdAt":"c","$updatedAt":"u"}"#;
    let (client, _) = fake_client(vec![Ok(Response::json(201, body))]);
    assert_eq!(client.upload_file("s", "projects", "p1", "project.json", Some("u/projets/p1"), "u", b"{\"a\":1}"), Err(Error::FolderUnsupported));
}

#[test]
fn deleting_an_absent_file_is_not_an_error() {
    let (client, fake) = fake_client(vec![
        Ok(Response::json(404, r#"{"message":"File not found","type":"storage_file_not_found"}"#)),
        Ok(Response::json(500, r#"{"message":"Boom","type":"general_server_error"}"#)),
    ]);
    assert_eq!(client.delete_file("s", "projects", "p1"), Ok(()));
    assert!(matches!(client.delete_file("s", "projects", "p1"), Err(Error::Server { code: 500, .. })));
    let sent = fake.requests();
    assert_eq!(sent.len(), 2);
    assert_eq!((sent[0].method, sent[0].path.as_str()), (Method::Delete, "/storage/buckets/projects/files/p1"));
}
