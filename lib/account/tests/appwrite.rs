use fullapp_account::{Client, Config, Error};
use std::collections::HashMap;

fn settings() -> HashMap<String, String> {
    let home = std::env::var("HOME").expect("HOME");
    let text = std::fs::read_to_string(format!("{home}/.config/fullapp/appwrite-test.env")).expect("~/.config/fullapp/appwrite-test.env");
    text.lines()
        .filter_map(|line| line.trim().split_once('='))
        .map(|(key, value)| (key.trim().to_string(), value.trim().trim_matches('"').to_string()))
        .collect()
}

struct Cleanup {
    endpoint: String,
    project: String,
    key: String,
    user: Option<String>,
}

impl Drop for Cleanup {
    fn drop(&mut self) {
        let Some(user) = self.user.take() else { return };
        let status = reqwest::blocking::Client::new()
            .delete(format!("{}/users/{user}", self.endpoint))
            .header("X-Appwrite-Project", &self.project)
            .header("X-Appwrite-Key", &self.key)
            .send()
            .map(|response| response.status().as_u16());
        eprintln!("test account deleted: {status:?}");
        assert_eq!(status.ok(), Some(204));
    }
}

#[test]
#[ignore = "signs up on the real Appwrite server of ~/.config/fullapp/appwrite-test.env, then deletes the account"]
fn a_real_account_signs_up_signs_in_renames_and_signs_out() {
    let settings = settings();
    let config = Config { endpoint: settings["APPWRITE_ENDPOINT"].trim_end_matches('/').to_string(), project: settings["APPWRITE_PROJECT_ID"].clone(), ..Config::default() };
    let mut cleanup = Cleanup { endpoint: config.endpoint.clone(), project: config.project.clone(), key: settings["APPWRITE_API_KEY"].clone(), user: None };
    let client = Client::new(config);
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
    let email = format!("fullapp-test-{stamp}@example.com");
    let password = format!("pass-{stamp}");

    let created = client.sign_up("FullApp Test", &email, &password).expect("sign up");
    cleanup.user = Some(created.id.clone());
    assert_eq!(created.email, email);
    assert_eq!(client.sign_up("FullApp Test", &email, &password), Err(Error::EmailTaken));
    assert_eq!(client.sign_in(&email, "wrong-password"), Err(Error::InvalidCredentials));

    let session = client.sign_in(&email, &password).expect("sign in");
    assert_eq!(session.user_id, created.id);
    assert!(!session.secret.is_empty());
    let user = client.account(&session.secret).expect("account");
    assert_eq!((user.id.as_str(), user.name.as_str(), user.email.as_str()), (created.id.as_str(), "FullApp Test", email.as_str()));
    assert_eq!(client.update_name(&session.secret, "FullApp Renamed").expect("rename").name, "FullApp Renamed");
    assert_eq!(client.account(&session.secret).expect("account").name, "FullApp Renamed");
    assert_eq!(client.update_password(&session.secret, "another-password-1", "wrong-password"), Err(Error::InvalidCredentials));

    eprintln!("password recovery: {:?}", client.recover(&email));

    client.sign_out(&session.secret).expect("sign out");
    assert_eq!(client.account(&session.secret), Err(Error::SessionExpired));
}
