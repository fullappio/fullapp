use egui::{RichText, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use serde_json::Value;
use std::sync::{Arc, Mutex};

pub(crate) fn message(ui: &mut Ui, message: impl Into<String>) {
    ui.ctx()
        .data_mut(|d| d.insert_temp(egui::Id::new("project-setup-message"), message.into()));
}

#[derive(Default)]
struct Job {
    running: bool,
    result: Option<Result<Value, String>>,
}
pub(crate) fn remote(
    ui: &mut Ui,
    id: &str,
    label: &str,
    work: impl FnOnce() -> Result<Value, String> + Send + 'static,
) -> Option<Value> {
    let id = ui.id().with(id);
    let state = ui.ctx().data_mut(|d| {
        d.get_temp::<Arc<Mutex<Job>>>(id).unwrap_or_else(|| {
            let state = Arc::new(Mutex::new(Job::default()));
            d.insert_temp(id, state.clone());
            state
        })
    });
    let mut job = state.lock().unwrap();
    if ui
        .add_enabled(!job.running, egui::Button::new(label))
        .clicked()
    {
        job.running = true;
        job.result = None;
        let state = state.clone();
        let ctx = ui.ctx().clone();
        std::thread::spawn(move || {
            let result = work();
            let mut job = state.lock().unwrap();
            job.result = Some(result);
            job.running = false;
            ctx.request_repaint();
        });
    }
    if job.running {
        ui.spinner();
        let muted = color(ui, Role::TextMuted);
        ui.add(egui::Label::new(RichText::new(t!("build-setting-request-in-progress")).color(muted).size(12.0)).wrap());
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(100));
    }
    if let Some(result) = job.result.take() {
        match result {
            Ok(value) => return Some(value),
            Err(error) => message(ui, t!("build-setting-request-failed", error = error)),
        }
    }
    None
}

pub fn request(
    url: &str,
    headers: &[(String, String)],
    body: Option<Value>,
) -> Result<Value, String> {
    use fullapp_platform::http::{Url, client_without_redirects, read_limited};
    use std::time::Duration;

    const MAX_RESPONSE_BYTES: usize = 32 * 1024 * 1024;

    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err(t!("build-setting-request-enter-an-http-url"));
    }
    let connection_error = || t!("build-setting-request-could-not-reach-the-server");
    let url = Url::parse(url).map_err(|_| connection_error())?;
    let client = client_without_redirects().map_err(|_| connection_error())?;
    let mut request = match &body {
        Some(body) => client.post(url.clone()).json(body),
        None => client.get(url.clone()),
    }
    .timeout(Duration::from_secs(30));
    for (name, value) in headers {
        request = request.header(name.as_str(), value.as_str());
    }
    let response = request.send().map_err(|_| connection_error())?;
    let status = response.status().as_u16();
    let bytes = read_limited(response, MAX_RESPONSE_BYTES).map_err(|error| {
        if error.kind() == std::io::ErrorKind::InvalidData {
            t!("build-setting-request-response-exceeds-limit", status = status.to_string())
        } else {
            connection_error()
        }
    })?;
    let value: Value = serde_json::from_str(&String::from_utf8_lossy(&bytes))
        .map_err(|_| t!("build-setting-request-not-json", status = status.to_string()))?;
    if !(200..300).contains(&status) {
        let rejected = t!("build-setting-request-rejected");
        let detail = value
            .pointer("/error/message")
            .or_else(|| value.get("message"))
            .and_then(Value::as_str)
            .filter(|detail| !mentions_credentials(detail, &url, headers, body.as_ref()))
            .unwrap_or(&rejected);
        return Err(format!(
            "HTTP {status}: {}",
            detail.chars().take(240).collect::<String>()
        ));
    }
    Ok(value)
}

fn mentions_credentials(
    detail: &str,
    url: &fullapp_platform::http::Url,
    headers: &[(String, String)],
    body: Option<&Value>,
) -> bool {
    let contains = |value: &str| !value.is_empty() && detail.contains(value);
    headers.iter().any(|(name, value)| {
        contains(value)
            || (name.eq_ignore_ascii_case("authorization")
                && value.split_whitespace().nth(1).is_some_and(contains))
    }) || contains(url.username())
        || url.password().is_some_and(contains)
        || url.query_pairs().any(|(_, value)| contains(&value))
        || url.query().is_some_and(|query| {
            query.split('&').any(|pair| {
                pair.split_once('=').is_some_and(|(_, value)| contains(value))
            })
        })
        || body
            .and_then(|body| body.get("key"))
            .and_then(Value::as_str)
            .is_some_and(contains)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn http_worker_handles_post_headers_success_and_server_errors() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let worker = std::thread::spawn(move || {
            for index in 0..4 {
                let (mut connection, _) = listener.accept().unwrap();
                let mut request = vec![];
                let mut buffer = [0; 4096];
                loop {
                    let count = connection.read(&mut buffer).unwrap();
                    request.extend_from_slice(&buffer[..count]);
                    if count == 0 {
                        break;
                    }
                    if let Some(end) = request.windows(4).position(|b| b == b"\r\n\r\n") {
                        let header = String::from_utf8_lossy(&request[..end]).to_lowercase();
                        let length = header
                            .lines()
                            .find_map(|l| l.strip_prefix("content-length: "))
                            .and_then(|s| s.parse::<usize>().ok())
                            .unwrap_or(0);
                        if request.len() >= end + 4 + length {
                            break;
                        }
                    }
                }
                let request = String::from_utf8_lossy(&request);
                assert!(request.contains("apikey: fixture-key"));
                assert!(request.contains("hello"));
                let (status, body) = match index {
                    0 => (
                        "200 OK",
                        "{\"data\":{\"translations\":[{\"translatedText\":\"bonjour\"}]}} ",
                    ),
                    1 => ("401 Unauthorized", "{\"message\":\"Invalid key\"}"),
                    2 => ("401 Unauthorized", "{\"error\":{\"message\":\"Invalid fixture-key\"}}"),
                    _ => ("302 Found", "redirect"),
                };
                write!(connection,"HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nLocation: /redirect\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
            }
        });
        let headers = vec![("apikey".into(), "fixture-key".into())];
        let url = format!("http://{address}/translate");
        let response = request(&url, &headers, Some(json!({"q":["hello"]}))).unwrap();
        assert_eq!(
            response["data"]["translations"][0]["translatedText"],
            "bonjour"
        );
        for expected in [
            "HTTP 401: Invalid key",
            "HTTP 401: Request rejected",
            "HTTP 302: the server did not return JSON.",
        ] {
            assert_eq!(request(&url, &headers, Some(json!({"q":"hello"}))).unwrap_err(), expected);
        }
        worker.join().unwrap();
    }
}
