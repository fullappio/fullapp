//! The Video Player's real picture: the video's first frame and its length (read once per source
//! with ffmpeg / ffprobe), shown on the canvas as the original's builder shows it, and in a preview
//! the video itself, decoded at its own pace (ffmpeg -re) so the latest frame is always on screen.
//! Without ffmpeg on this computer the player stays dark with its controls (nothing made up).

use egui::{Context, TextureHandle};
use std::collections::HashMap;
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

/// The first frame, the video's size and its length in seconds.
pub struct Poster {
    pub texture: TextureHandle,
    /// Its pixels, registered with the texture (`media::register_pixels`).
    _pixels: Arc<crate::media::TexPixels>,
    pub size: [usize; 2],
    pub duration: f32,
}

#[derive(Clone)]
pub enum State {
    Loading,
    Ready(Arc<Poster>),
    Error(String),
}

/// ffmpeg or ffprobe: Homebrew's, /usr/local's, or on PATH.
fn tool(name: &str) -> Option<std::path::PathBuf> {
    for dir in ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"] {
        let p = std::path::Path::new(dir).join(name);
        if p.exists() { return Some(p); }
    }
    std::env::var_os("PATH").and_then(|paths| std::env::split_paths(&paths).map(|d| d.join(name)).find(|p| p.exists()))
}

fn ok_source(source: &str) -> bool {
    let s = source.trim();
    !s.is_empty() && !s.starts_with('-') && (s.starts_with("http://") || s.starts_with("https://") || crate::media::local_path(s).exists())
}

/// Width and height of the first video stream, and the length.
fn probe(source: &str) -> Result<([usize; 2], f32), String> {
    let ffprobe = tool("ffprobe").ok_or("ffprobe isn't installed")?;
    let o = Command::new(ffprobe)
        .args(["-v", "error", "-select_streams", "v:0", "-show_entries", "stream=width,height:format=duration", "-of", "default=noprint_wrappers=1", "--", source])
        .output().map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&o.stdout);
    let get = |k: &str| text.lines().find_map(|l| l.strip_prefix(&format!("{k}="))).and_then(|v| v.trim().parse::<f32>().ok());
    match (get("width"), get("height")) {
        (Some(w), Some(h)) if w > 0.0 && h > 0.0 => Ok(([w as usize, h as usize], get("duration").unwrap_or(0.0))),
        _ => Err("Not a video this computer can read.".into()),
    }
}

/// The frame size decoded for the canvas: at most 960 across, even sides.
fn scaled(size: [usize; 2]) -> [usize; 2] {
    let w = size[0].min(960).max(2) & !1;
    let h = ((size[1] as f32 * w as f32 / size[0].max(1) as f32).round() as usize).max(2) & !1;
    [w, h]
}

fn load_poster(ctx: &Context, source: &str) -> State {
    let (size, duration) = match probe(source) { Ok(v) => v, Err(e) => return State::Error(e) };
    let Some(ffmpeg) = tool("ffmpeg") else { return State::Error("ffmpeg isn't installed".into()) };
    let [w, h] = scaled(size);
    let o = Command::new(ffmpeg)
        .args(["-v", "error", "-i", source, "-frames:v", "1", "-vf", &format!("scale={w}:{h}"), "-f", "rawvideo", "-pix_fmt", "rgba", "-"])
        .output();
    match o {
        Ok(o) if o.stdout.len() >= w * h * 4 => {
            let image = egui::ColorImage::from_rgba_unmultiplied([w, h], &o.stdout[..w * h * 4]);
            let texture = ctx.load_texture(format!("video-poster-{source}"), image, egui::TextureOptions::LINEAR);
            let mut rgba = o.stdout;
            rgba.truncate(w * h * 4);
            let pixels = Arc::new(crate::media::TexPixels { size: [w, h], premultiplied: false, rgba });
            crate::media::register_pixels(texture.id(), &pixels);
            State::Ready(Arc::new(Poster { texture, _pixels: pixels, size, duration }))
        }
        _ => State::Error("Could not read the video.".into()),
    }
}

type Posters = Arc<Mutex<HashMap<String, State>>>;

/// Each egui context keeps its own posters: a texture belongs to the context that made it.
fn posters_of(ctx: &Context) -> Posters {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Posters>(egui::Id::new("video-posters")).clone())
}

/// The video's first frame and length, read once in the background (Loading meanwhile; at once
/// with FLOWCRAFT_SYNC_MEDIA, for one-pass captures).
pub fn poster(ctx: &Context, source: &str) -> State {
    let source = source.trim().to_string();
    if !ok_source(&source) { return State::Error("No video.".into()); }
    let posters = posters_of(ctx);
    if let Some(s) = posters.lock().ok().and_then(|c| c.get(&source).cloned()) { return s; }
    if std::env::var_os("FLOWCRAFT_SYNC_MEDIA").is_some() {
        let state = load_poster(ctx, &source);
        if let Ok(mut c) = posters.lock() { c.insert(source, state.clone()); }
        return state;
    }
    if let Ok(mut c) = posters.lock() { c.insert(source.clone(), State::Loading); }
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let state = load_poster(&ctx, &source);
        if let Ok(mut c) = posters.lock() { c.insert(source, state); }
        ctx.request_repaint();
    });
    State::Loading
}

/// A video playing in a preview: ffmpeg decoding at the video's own pace, the newest frame kept.
struct Stream {
    child: Child,
    frame: Arc<Mutex<Option<Vec<u8>>>>,
    size: [usize; 2],
    texture: Option<TextureHandle>,
    /// The frame shown, registered with the texture.
    pixels: Option<Arc<crate::media::TexPixels>>,
    started: Instant,
    used: Instant,
}

impl Drop for Stream {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn streams() -> &'static Mutex<HashMap<(u64, String), Stream>> {
    static STREAMS: OnceLock<Mutex<HashMap<(u64, String), Stream>>> = OnceLock::new();
    STREAMS.get_or_init(Default::default)
}

/// The newest frame of widget `id` playing `source`, and how far it has played (seconds), starting
/// it if needed; streams not asked for in the last second are stopped.
pub fn playing_frame(ctx: &Context, id: u64, source: &str, looping: bool, poster: &Poster) -> Option<(TextureHandle, f32)> {
    let source = source.trim().to_string();
    if !ok_source(&source) { return None; }
    let mut all = streams().lock().ok()?;
    all.retain(|_, s| s.used.elapsed().as_secs_f32() < 1.0);
    let key = (id, source.clone());
    if !all.contains_key(&key) {
        let ffmpeg = tool("ffmpeg")?;
        let [w, h] = scaled(poster.size);
        let mut args: Vec<String> = vec!["-v".into(), "error".into(), "-re".into()];
        if looping { args.extend(["-stream_loop".into(), "-1".into()]); }
        args.extend(["-i".into(), source.clone(), "-an".into(), "-vf".into(), format!("scale={w}:{h}"), "-f".into(), "rawvideo".into(), "-pix_fmt".into(), "rgba".into(), "-".into()]);
        let mut child = Command::new(ffmpeg).args(&args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
        let mut out = child.stdout.take()?;
        let frame = Arc::new(Mutex::new(None));
        let sink = frame.clone();
        let repaint = ctx.clone();
        std::thread::spawn(move || {
            let mut buf = vec![0u8; w * h * 4];
            while out.read_exact(&mut buf).is_ok() {
                if let Ok(mut f) = sink.lock() { *f = Some(buf.clone()); } else { break; }
                repaint.request_repaint();
            }
        });
        all.insert(key.clone(), Stream { child, frame, size: [w, h], texture: None, pixels: None, started: Instant::now(), used: Instant::now() });
    }
    let s = all.get_mut(&key)?;
    s.used = Instant::now();
    if let Some(px) = s.frame.lock().ok().and_then(|mut f| f.take()) {
        let image = egui::ColorImage::from_rgba_unmultiplied(s.size, &px);
        match &mut s.texture {
            Some(t) => t.set(image, egui::TextureOptions::LINEAR),
            None => s.texture = Some(ctx.load_texture(format!("video-{id}"), image, egui::TextureOptions::LINEAR)),
        }
        let pixels = Arc::new(crate::media::TexPixels { size: s.size, premultiplied: false, rgba: px });
        if let Some(t) = &s.texture {
            crate::media::register_pixels(t.id(), &pixels);
        }
        s.pixels = Some(pixels);
    }
    let played = s.started.elapsed().as_secs_f32();
    let played = if looping && poster.duration > 0.0 { played % poster.duration } else { played.min(poster.duration.max(0.0)) };
    Some((s.texture.clone().unwrap_or_else(|| poster.texture.clone()), played))
}

/// "00:00" for a number of seconds, as the player's time label writes it.
pub fn clock(seconds: f32) -> String {
    let t = seconds.max(0.0) as u32;
    format!("{:02}:{:02}", t / 60, t % 60)
}

#[cfg(test)]
mod tests {
    #[test]
    fn sizes_and_clock() {
        assert_eq!(super::scaled([1280, 720]), [960, 540]);
        assert_eq!(super::scaled([640, 361]), [640, 360]);
        assert_eq!(super::clock(36.4), "00:36");
        assert_eq!(super::clock(125.0), "02:05");
        assert!(!super::ok_source("-i"));
    }
}

#[cfg(test)]
mod playback_probe {
    /// A real video plays: frames keep arriving while it's asked for (needs ffmpeg and a file).
    #[test]
    #[ignore = "needs ffmpeg and a video file in FLOWCRAFT_TEST_VIDEO"]
    fn frames_arrive() {
        let file = std::env::var("FLOWCRAFT_TEST_VIDEO").unwrap_or_default();
        let ctx = egui::Context::default();
        std::env::set_var("FLOWCRAFT_SYNC_MEDIA", "1");
        let super::State::Ready(poster) = super::poster(&ctx, &file) else { panic!("no poster") };
        let mut seen = 0.0;
        for _ in 0..20 {
            let (_, played) = super::playing_frame(&ctx, 1, &file, true, &poster).expect("stream");
            seen = played;
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        assert!(seen > 1.5, "played {seen}");
        eprintln!("duration {} size {:?} played {seen}", poster.duration, poster.size);
    }
}
