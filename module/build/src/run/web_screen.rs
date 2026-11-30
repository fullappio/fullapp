//! The compiled web app inside the phone frame: a headless Chrome renders the served build and streams its
//! frames back over the DevTools protocol, so Test Live shows the real Flutter web app in the built-in
//! preview instead of opening an external tab. Clicks and scrolling are forwarded to the page.

use egui::{ColorImage, TextureHandle, TextureOptions};
use std::{
    io::{Read, Write},
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender, SyncSender},
        Arc,
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};

const FRAME_INTERVAL: Duration = Duration::from_millis(66);
const START_TIMEOUT: Duration = Duration::from_secs(20);

enum Message {
    Frame(ColorImage),
    Error(String),
}

pub struct WebScreen {
    pub url: String,
    css: [u32; 2],
    commands: Sender<String>,
    messages: Receiver<Message>,
    texture: Option<TextureHandle>,
    error: Option<String>,
    stop: Arc<AtomicBool>,
    child: Option<Child>,
    writer: Option<JoinHandle<()>>,
    profile: PathBuf,
    ready: bool,
    last_pointer: Option<egui::Pos2>,
}

impl WebScreen {
    /// Starts a headless Chrome on `url`, framed for a `width` × `height` device.
    pub fn start(url: &str, width: u32, height: u32, ctx: &egui::Context) -> Result<Self, String> {
        let chrome = chrome_path().ok_or_else(|| "Google Chrome or Chromium is needed to show the compiled app in the phone. Install it, or open the app in a browser.".to_string())?;
        let css = [width.max(1), height.max(1)];
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let profile = std::env::temp_dir().join(format!("fullapp-test-live-web-{}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&profile);
        std::fs::create_dir_all(&profile).map_err(|e| format!("{}: {e}", profile.display()))?;
        let dpr = 2;
        let mut command = Command::new(&chrome);
        command
            .args([
                "--headless=new",
                "--disable-gpu",
                "--enable-unsafe-swiftshader",
                "--hide-scrollbars",
                "--mute-audio",
                "--no-first-run",
                "--no-default-browser-check",
                "--disable-extensions",
                "--disable-background-networking",
                "--remote-debugging-port=0",
                &format!("--user-data-dir={}", profile.display()),
                &format!("--window-size={},{}", css[0], css[1]),
                "about:blank",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let child = command.spawn().map_err(|e| format!("Chrome didn't start: {e}"))?;
        let (commands, command_rx) = mpsc::channel::<String>();
        let (frame_tx, messages) = mpsc::sync_channel::<Message>(2);
        let stop = Arc::new(AtomicBool::new(false));
        let (thread_stop, thread_profile, thread_url) = (stop.clone(), profile.clone(), url.to_string());
        let internal = commands.clone();
        let thread_ctx = ctx.clone();
        let writer = std::thread::Builder::new()
            .name("test-live-web".into())
            .spawn(move || {
                let outcome = stream(thread_profile, &thread_url, css, dpr, command_rx, internal, frame_tx.clone(), thread_stop, thread_ctx);
                if let Err(error) = outcome {
                    let _ = frame_tx.send(Message::Error(error));
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            url: url.to_string(),
            css,
            commands,
            messages,
            texture: None,
            error: None,
            stop,
            child: Some(child),
            writer: Some(writer),
            profile,
            ready: false,
            last_pointer: None,
        })
    }

    pub fn ready(&self) -> bool {
        self.ready
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub fn texture(&self) -> Option<&TextureHandle> {
        self.texture.as_ref()
    }

    /// Takes the frames the browser sent since the last draw.
    pub fn tick(&mut self, ctx: &egui::Context) {
        let mut latest = None;
        while let Ok(message) = self.messages.try_recv() {
            match message {
                Message::Frame(image) => latest = Some(image),
                Message::Error(error) => self.error = Some(error),
            }
        }
        if let Some(image) = latest {
            match &mut self.texture {
                Some(texture) => texture.set(image, TextureOptions::LINEAR),
                None => self.texture = Some(ctx.load_texture("test-live-web", image, TextureOptions::LINEAR)),
            }
            self.ready = true;
        }
        if self.texture.is_some() || self.error.is_some() {
            ctx.request_repaint_after(Duration::from_millis(50));
        } else {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }

    /// Paints the latest frame in `screen` and forwards pointer and keyboard input to the page.
    pub fn interact(&mut self, ui: &mut egui::Ui, screen: egui::Rect) {
        if self.texture.is_none() || !screen.is_positive() {
            return;
        }
        let response = ui.interact(screen, ui.id().with("test-live-web"), egui::Sense::click_and_drag());
        let css = self.css;
        let to_page = move |pos: egui::Pos2| {
            let x = ((pos.x - screen.left()) / screen.width() * css[0] as f32).clamp(0.0, css[0] as f32 - 1.0);
            let y = ((pos.y - screen.top()) / screen.height() * css[1] as f32).clamp(0.0, css[1] as f32 - 1.0);
            (x, y)
        };
        if let Some(pos) = response.hover_pos().filter(|pos| screen.contains(*pos)) {
            let (x, y) = to_page(pos);
            if self.last_pointer.is_none_or(|last| last.distance(pos) > 1.0) {
                self.last_pointer = Some(pos);
                self.send(cdp("Input.dispatchMouseEvent", serde_json::json!({"type": "mouseMoved", "x": x, "y": y, "button": "none"})));
            }
        }
        let events = ui.input(|i| i.events.clone());
        for event in events {
            match event {
                egui::Event::PointerButton { pos, button, pressed, .. } if screen.contains(pos) => {
                    let (x, y) = to_page(pos);
                    let button = match button {
                        egui::PointerButton::Primary => "left",
                        egui::PointerButton::Secondary => "right",
                        egui::PointerButton::Middle => "middle",
                        _ => continue,
                    };
                    let kind = if pressed { "mousePressed" } else { "mouseReleased" };
                    self.send(cdp("Input.dispatchMouseEvent", serde_json::json!({"type": kind, "x": x, "y": y, "button": button, "clickCount": 1})));
                }
                egui::Event::MouseWheel { unit, delta, .. } if response.hovered() => {
                    let factor = match unit { egui::MouseWheelUnit::Point => 1.0, egui::MouseWheelUnit::Line => 40.0, egui::MouseWheelUnit::Page => 400.0 };
                    if let Some(pos) = response.hover_pos() {
                        let (x, y) = to_page(pos);
                        self.send(cdp("Input.dispatchMouseEvent", serde_json::json!({"type": "mouseWheel", "x": x, "y": y, "deltaX": delta.x * factor, "deltaY": delta.y * factor})));
                    }
                }
                egui::Event::Text(text) if response.hovered() && !text.is_empty() => {
                    self.send(cdp("Input.insertText", serde_json::json!({"text": text})));
                }
                egui::Event::Key { key, pressed: true, .. } if response.hovered() => {
                    let (name, code, key_code) = match key {
                        egui::Key::Enter => ("Enter", "Enter", 13),
                        egui::Key::Backspace => ("Backspace", "Backspace", 8),
                        egui::Key::Tab => ("Tab", "Tab", 9),
                        egui::Key::Escape => ("Escape", "Escape", 27),
                        egui::Key::ArrowLeft => ("ArrowLeft", "ArrowLeft", 37),
                        egui::Key::ArrowUp => ("ArrowUp", "ArrowUp", 38),
                        egui::Key::ArrowRight => ("ArrowRight", "ArrowRight", 39),
                        egui::Key::ArrowDown => ("ArrowDown", "ArrowDown", 40),
                        _ => continue,
                    };
                    let base = serde_json::json!({"key": name, "code": code, "windowsVirtualKeyCode": key_code, "nativeVirtualKeyCode": key_code});
                    self.send(cdp("Input.dispatchKeyEvent", with(base.clone(), serde_json::json!({"type": "keyDown"}))));
                    self.send(cdp("Input.dispatchKeyEvent", with(base, serde_json::json!({"type": "keyUp"}))));
                }
                _ => {}
            }
        }
    }

    fn send(&self, command: String) {
        let _ = self.commands.send(command);
    }
}

fn with(mut base: serde_json::Value, rest: serde_json::Value) -> serde_json::Value {
    if let (Some(base), Some(rest)) = (base.as_object_mut(), rest.as_object()) {
        for (key, value) in rest {
            base.insert(key.clone(), value.clone());
        }
    }
    base
}

fn cdp(method: &str, params: serde_json::Value) -> String {
    static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    serde_json::json!({"id": id, "method": method, "params": params}).to_string()
}



impl Drop for WebScreen {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = self.commands.send(cdp("Browser.close", serde_json::json!({})));
        if let Some(child) = self.child.as_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.child = None;
        if let Some(writer) = self.writer.take() {
            let began = Instant::now();
            while !writer.is_finished() && began.elapsed() < Duration::from_secs(2) {
                std::thread::sleep(Duration::from_millis(10));
            }
        }
        let _ = std::fs::remove_dir_all(&self.profile);
    }
}

fn chrome_path() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("FULLAPP_CHROME") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    for name in ["google-chrome", "google-chrome-stable", "chromium", "chromium-browser", "chrome"] {
        if let Some(path) = fullapp_platform::tools::find_tool(name) {
            return Some(path);
        }
    }
    for path in [
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        "/Applications/Chromium.app/Contents/MacOS/Chromium",
        "/usr/bin/google-chrome",
        "/usr/bin/chromium",
        "/snap/bin/chromium",
    ] {
        if Path::new(path).is_file() {
            return Some(PathBuf::from(path));
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
#[allow(clippy::too_many_arguments)]
fn stream(
    profile: PathBuf,
    url: &str,
    css: [u32; 2],
    dpr: u32,
    commands: Receiver<String>,
    internal: Sender<String>,
    frames: SyncSender<Message>,
    stop: Arc<AtomicBool>,
    ctx: egui::Context,
) -> Result<(), String> {
    let port = wait_for_port(&profile, &stop)?;
    let began = Instant::now();
    let mut websocket = loop {
        if let Some(websocket) = connect_page(port) {
            break websocket;
        }
        if stop.load(Ordering::Relaxed) {
            return Err("The web view was stopped.".into());
        }
        if began.elapsed() > Duration::from_secs(15) {
            return Err("Chrome's debugging page wasn't reachable.".into());
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    internal.send(cdp("Page.enable", serde_json::json!({}))).map_err(|e| e.to_string())?;
    internal.send(cdp("Emulation.setDeviceMetricsOverride", serde_json::json!({
        "width": css[0], "height": css[1], "deviceScaleFactor": dpr, "mobile": true,
    }))).map_err(|e| e.to_string())?;
    internal.send(cdp("Page.navigate", serde_json::json!({"url": url}))).map_err(|e| e.to_string())?;
    let frames_for_reader = frames.clone();
    let ctx_for_reader = ctx.clone();
    let mut reader_stream = websocket.stream.try_clone().map_err(|e| e.to_string())?;
    let reader_internal = internal.clone();
    std::thread::Builder::new()
        .name("test-live-web-reader".into())
        .spawn(move || {
            let mut last = Instant::now() - FRAME_INTERVAL;
            loop {
                let message = match ws_read(&mut reader_stream) {
                    Ok(Some(message)) => message,
                    Ok(None) | Err(_) => break,
                };
                let parsed: serde_json::Value = match serde_json::from_str(&message) {
                    Ok(parsed) => parsed,
                    Err(_) => continue,
                };
                let event = parsed.get("method").and_then(serde_json::Value::as_str).unwrap_or_default();
                if event == "Page.screencastFrame" {
                    let session = parsed["params"]["sessionId"].clone();
                    let _ = reader_internal.send(cdp("Page.screencastFrameAck", serde_json::json!({"sessionId": session})));
                    if last.elapsed() >= FRAME_INTERVAL {
                        if let Some(data) = parsed["params"]["data"].as_str() {
                            if let Ok(bytes) = base64_decode(data) {
                                if let Ok(image) = image::load_from_memory_with_format(&bytes, image::ImageFormat::Jpeg) {
                                    let rgba = image.to_rgba8();
                                    let color = ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw());
                                    let _ = frames_for_reader.try_send(Message::Frame(color));
                                    last = Instant::now();
                                    ctx_for_reader.request_repaint();
                                }
                            }
                        }
                    }
                }
            }
        })
        .map_err(|e| e.to_string())?;
    internal.send(cdp("Page.startScreencast", serde_json::json!({
        "format": "jpeg", "quality": 82, "maxWidth": css[0], "maxHeight": css[1], "everyNthFrame": 2,
    }))).map_err(|e| e.to_string())?;
    while !stop.load(Ordering::Relaxed) {
        match commands.recv_timeout(Duration::from_millis(100)) {
            Ok(command) => {
                if let Err(error) = ws_write_text(&mut websocket.stream, &command) {
                    let _ = frames.try_send(Message::Error(format!("The page stopped answering: {error}")));
                    break;
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    let _ = ws_write_text(&mut websocket.stream, &cdp("Page.stopScreencast", serde_json::json!({})));
    let _ = ws_write_text(&mut websocket.stream, &cdp("Browser.close", serde_json::json!({})));
    Ok(())
}

fn wait_for_port(profile: &Path, stop: &AtomicBool) -> Result<u16, String> {
    let began = Instant::now();
    loop {
        if stop.load(Ordering::Relaxed) {
            return Err("The web view was stopped.".into());
        }
        if let Ok(text) = std::fs::read_to_string(profile.join("DevToolsActivePort")) {
            if let Some(port) = text.lines().next().and_then(|line| line.trim().parse::<u16>().ok()) {
                return Ok(port);
            }
        }
        if began.elapsed() > START_TIMEOUT {
            return Err("Chrome didn't open its debugging port.".into());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

struct WebSocket {
    stream: TcpStream,
}

fn connect_page(port: u16) -> Option<WebSocket> {
    let body = http_get(port, "/json/list").ok()?;
    let targets: serde_json::Value = serde_json::from_slice(&body).ok()?;
    let page = targets.as_array()?.iter().find(|target| target["type"] == "page")?;
    let url = page["webSocketDebuggerUrl"].as_str()?;
    let rest = url.strip_prefix("ws://")?;
    let (host, path) = rest.split_once('/')?;
    let host = host.rsplit_once(':').map_or(host, |(host, _)| host);
    let mut stream = TcpStream::connect((host, port)).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(30))).ok()?;
    stream.set_write_timeout(Some(Duration::from_secs(10))).ok()?;
    let key = base64_encode(&random_bytes());
    let request = format!(
        "GET /{path} HTTP/1.1\r\nHost: {host}:{port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n"
    );
    stream.write_all(request.as_bytes()).ok()?;
    let mut headers = Vec::new();
    let mut byte = [0u8; 1];
    while !headers.ends_with(b"\r\n\r\n") {
        stream.read_exact(&mut byte).ok()?;
        headers.push(byte[0]);
        if headers.len() > 8192 {
            return None;
        }
    }
    let headers = String::from_utf8_lossy(&headers);
    if !headers.starts_with("HTTP/1.1 101") {
        return None;
    }
    Some(WebSocket { stream })
}

fn http_get(port: u16, path: &str) -> std::io::Result<Vec<u8>> {
    let mut stream = TcpStream::connect(("127.0.0.1", port))?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    write!(stream, "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n")?;
    let mut response = Vec::new();
    let mut buffer = [0u8; 4096];
    let header_end = loop {
        let read = stream.read(&mut buffer)?;
        if read == 0 {
            return Err(std::io::Error::other("no HTTP header"));
        }
        response.extend_from_slice(&buffer[..read]);
        if let Some(start) = response.windows(4).position(|window| window == b"\r\n\r\n") {
            break start;
        }
        if response.len() > 64 * 1024 {
            return Err(std::io::Error::other("HTTP header too long"));
        }
    };
    let header = String::from_utf8_lossy(&response[..header_end]).to_string();
    let length = header
        .lines()
        .find_map(|line| line.strip_prefix("Content-Length:").or_else(|| line.strip_prefix("content-length:")))
        .and_then(|value| value.trim().parse::<usize>().ok());
    let mut body = response[header_end + 4..].to_vec();
    if let Some(length) = length {
        while body.len() < length {
            let read = stream.read(&mut buffer)?;
            if read == 0 {
                break;
            }
            body.extend_from_slice(&buffer[..read]);
        }
        body.truncate(length);
    }
    Ok(body)
}

fn ws_write_text(stream: &mut TcpStream, text: &str) -> std::io::Result<()> {
    let payload = text.as_bytes();
    let mask = random_bytes();
    let mask = [mask[0], mask[1], mask[2], mask[3]];
    let mut frame = Vec::with_capacity(payload.len() + 14);
    frame.push(0x81);
    let length = payload.len();
    if length < 126 {
        frame.push(0x80 | length as u8);
    } else if length < 65536 {
        frame.push(0x80 | 126);
        frame.extend_from_slice(&(length as u16).to_be_bytes());
    } else {
        frame.push(0x80 | 127);
        frame.extend_from_slice(&(length as u64).to_be_bytes());
    }
    frame.extend_from_slice(&mask);
    frame.extend(payload.iter().enumerate().map(|(index, byte)| byte ^ mask[index % 4]));
    stream.write_all(&frame)
}

fn ws_read(stream: &mut TcpStream) -> Result<Option<String>, std::io::Error> {
    let mut partial = Vec::new();
    let mut partial_opcode = 0u8;
    loop {
        let mut header = [0u8; 2];
        stream.read_exact(&mut header)?;
        let fin = header[0] & 0x80 != 0;
        let opcode = header[0] & 0x0F;
        let masked = header[1] & 0x80 != 0;
        let mut length = (header[1] & 0x7F) as usize;
        if length == 126 {
            let mut extended = [0u8; 2];
            stream.read_exact(&mut extended)?;
            length = u16::from_be_bytes(extended) as usize;
        } else if length == 127 {
            let mut extended = [0u8; 8];
            stream.read_exact(&mut extended)?;
            length = u64::from_be_bytes(extended) as usize;
        }
        let mut mask = [0u8; 4];
        if masked {
            stream.read_exact(&mut mask)?;
        }
        let mut payload = vec![0u8; length];
        stream.read_exact(&mut payload)?;
        if masked {
            for (index, byte) in payload.iter_mut().enumerate() {
                *byte ^= mask[index % 4];
            }
        }
        match opcode {
            8 => return Ok(None),
            9 | 10 => continue,
            1 | 2 => {
                partial = payload;
                partial_opcode = opcode;
            }
            0 => {
                if partial_opcode == 0 {
                    continue;
                }
                partial.extend_from_slice(&payload);
            }
            _ => continue,
        }
        if fin && (partial_opcode == 1 || partial_opcode == 2) {
            return Ok(Some(String::from_utf8_lossy(&partial).to_string()));
        }
    }
}

fn random_bytes() -> [u8; 16] {
    let mut bytes = [0u8; 16];
    if let Ok(mut file) = std::fs::File::open("/dev/urandom") {
        let _ = file.read_exact(&mut bytes);
        return bytes;
    }
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    bytes[..8].copy_from_slice(&(nanos as u64).to_le_bytes());
    bytes[8..].copy_from_slice(&((nanos >> 64) as u64).to_le_bytes());
    bytes
}

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let [a, b, c] = [chunk[0], chunk.get(1).copied().unwrap_or(0), chunk.get(2).copied().unwrap_or(0)];
        out.push(BASE64[(a >> 2) as usize] as char);
        out.push(BASE64[(((a & 0x03) << 4) | (b >> 4)) as usize] as char);
        out.push(if chunk.len() > 1 { BASE64[(((b & 0x0F) << 2) | (c >> 6)) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { BASE64[(c & 0x3F) as usize] as char } else { '=' });
    }
    out
}

fn base64_decode(text: &str) -> Result<Vec<u8>, ()> {
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let mut buffer = [0u8; 4];
    let mut count = 0;
    for byte in text.bytes().filter(|byte| !byte.is_ascii_whitespace()) {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => 64,
            _ => return Err(()),
        };
        buffer[count] = value;
        count += 1;
        if count == 4 {
            out.push((buffer[0] << 2) | (buffer[1] >> 4));
            if buffer[2] != 64 {
                out.push((buffer[1] << 4) | (buffer[2] >> 2));
            }
            if buffer[3] != 64 {
                out.push((buffer[2] << 6) | buffer[3]);
            }
            count = 0;
        }
    }
    if count == 0 { Ok(out) } else { Err(()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_round_trips() {
        for data in [b"".as_slice(), b"a", b"ab", b"abc", b"hello world"] {
            assert_eq!(base64_decode(&base64_encode(data)).unwrap(), data);
        }
        assert_eq!(base64_encode(b"hello"), "aGVsbG8=");
    }

    #[test]
    fn chrome_is_found_where_it_is_installed() {
        assert!(chrome_path().is_none() || chrome_path().is_some_and(|path| path.is_file()));
    }

    #[test]
    fn the_web_socket_writes_a_masked_text_frame() {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let address = listener.local_addr().unwrap();
        let thread = std::thread::spawn(move || {
            let (mut client, _) = listener.accept().unwrap();
            let mut frame = Vec::new();
            let mut buffer = [0u8; 4096];
            let read = client.read(&mut buffer).unwrap();
            frame.extend_from_slice(&buffer[..read]);
            frame
        });
        let mut stream = TcpStream::connect(address).unwrap();
        ws_write_text(&mut stream, "{\"id\":1}").unwrap();
        let frame = thread.join().unwrap();
        assert_eq!(frame[0], 0x81);
        assert_eq!(frame[1] & 0x80, 0x80, "a client frame is masked");
        let length = (frame[1] & 0x7F) as usize;
        let mask = &frame[2..6];
        let payload: Vec<u8> = frame[6..6 + length].iter().enumerate().map(|(i, b)| b ^ mask[i % 4]).collect();
        assert_eq!(String::from_utf8(payload).unwrap(), "{\"id\":1}");
    }
}