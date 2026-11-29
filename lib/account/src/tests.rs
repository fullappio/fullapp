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
