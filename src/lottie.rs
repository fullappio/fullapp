//! Draws a Lottie file's own frames on the canvas instead of a stand-in: shape layers (ellipses,
//! rectangles, bezier paths, fills, strokes with their caps, trim paths, group and layer
//! transforms, parenting, in/out points) with their keyframes and easing curves. Masks, mattes,
//! gradients, precompositions and images aren't drawn: what is drawn comes from the file.

use egui::{pos2, Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

/// A parsed file, cached by path.
pub struct Anim {
    pub w: f32,
    pub h: f32,
    pub fr: f32,
    pub ip: f32,
    pub op: f32,
    layers: Vec<Value>,
    /// Embedded pictures (data: URLs) by asset id: width, height, RGBA pixels.
    /// Embedded pictures (straight RGBA), registered with the textures made of them (`media::register_pixels`).
    images: HashMap<String, Arc<crate::media::TexPixels>>,
}

type Textures = Arc<Mutex<HashMap<String, egui::TextureHandle>>>;

fn parse(text: &str) -> Option<Arc<Anim>> {
    let d = serde_json::from_str::<Value>(text).ok()?;
    let n = |k: &str| d.get(k).and_then(Value::as_f64).map(|v| v as f32);
    let mut images = HashMap::new();
    for asset in d.get("assets").and_then(Value::as_array).into_iter().flatten() {
        let (Some(id), Some(data)) = (asset.get("id").and_then(Value::as_str), asset.get("p").and_then(Value::as_str)) else { continue };
        let Some(b64) = data.split_once("base64,").map(|(_, b)| b) else { continue };
        let Some(bytes) = base64(b64) else { continue };
        if let Ok(img) = image::load_from_memory(&bytes) {
            let rgba = img.to_rgba8();
            images.insert(id.to_string(), Arc::new(crate::media::TexPixels { size: [rgba.width() as usize, rgba.height() as usize], premultiplied: false, rgba: rgba.into_raw() }));
        }
    }
    Some(Arc::new(Anim { w: n("w")?, h: n("h")?, fr: n("fr").unwrap_or(30.0), ip: n("ip").unwrap_or(0.0), op: n("op")?, layers: d.get("layers")?.as_array()?.clone(), images }))
}

fn base64(text: &str) -> Option<Vec<u8>> {
    let val = |c: u8| -> Option<u32> { Some(match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'+' | b'-' => 62, b'/' | b'_' => 63, _ => return None } as u32) };
    let clean: Vec<u8> = text.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=').collect();
    let mut out = Vec::with_capacity(clean.len() * 3 / 4);
    for chunk in clean.chunks(4) {
        let mut acc = 0u32;
        for (i, c) in chunk.iter().enumerate() { acc |= val(*c)? << (18 - 6 * i); }
        out.push((acc >> 16) as u8);
        if chunk.len() > 2 { out.push((acc >> 8) as u8); }
        if chunk.len() > 3 { out.push(acc as u8); }
    }
    Some(out)
}

fn read(source: &str) -> Option<Arc<Anim>> {
    if let Some(file) = crate::media::test_network_file(source) {
        return parse(&std::fs::read_to_string(file).ok()?);
    }
    if source.starts_with("http://") || source.starts_with("https://") {
        let o = std::process::Command::new("curl")
            .args(["--fail", "--silent", "--location", "--proto", "=http,https", "--proto-redir", "=http,https",
                "--max-redirs", "5", "--max-time", "20", "--max-filesize", "33554432", "--", source])
            .output().ok()?;
        return o.status.success().then(|| parse(&String::from_utf8_lossy(&o.stdout))).flatten();
    }
    parse(&std::fs::read_to_string(crate::media::local_path(source)).ok()?)
}

/// The sources that couldn't be read (as opposed to a download still running).
fn failures() -> &'static Mutex<std::collections::HashSet<String>> {
    static FAILED: OnceLock<Mutex<std::collections::HashSet<String>>> = OnceLock::new();
    FAILED.get_or_init(Default::default)
}

/// Whether `source` was read and isn't a Lottie file (or couldn't be downloaded): the app's `LottieBuilder` shows its
/// error then.
pub fn failed(source: &str) -> bool {
    failures().lock().is_ok_and(|f| f.contains(source.trim()))
}

fn read_or_fail(source: &str) -> Option<Arc<Anim>> {
    let anim = read(source);
    if anim.is_none() {
        if let Ok(mut f) = failures().lock() {
            f.insert(source.to_string());
        }
    }
    anim
}

fn cache() -> &'static Mutex<HashMap<String, Option<Arc<Anim>>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Option<Arc<Anim>>>>> = OnceLock::new();
    CACHE.get_or_init(Default::default)
}

/// The file at `source` (a path, or a web address downloaded once in the background: None
/// until it arrives, then a repaint). None too when it can't be read as Lottie.
pub fn load(ctx: &egui::Context, source: &str) -> Option<Arc<Anim>> {
    let source = source.trim();
    if source.is_empty() { return None; }
    let mut entries = cache().lock().ok()?;
    if let Some(hit) = entries.get(source) { return hit.clone(); }
    if source.starts_with("http") && std::env::var_os("FLOWCRAFT_SYNC_MEDIA").is_none() && crate::media::test_network_file(source).is_none() {
        entries.insert(source.into(), None);
        let (source, ctx) = (source.to_owned(), ctx.clone());
        std::thread::spawn(move || {
            let anim = read_or_fail(&source);
            if let Ok(mut c) = cache().lock() { c.insert(source, anim); }
            ctx.request_repaint();
        });
        return None;
    }
    let anim = read_or_fail(source);
    entries.insert(source.into(), anim.clone());
    anim
}

/// 2D affine transform [a b c d e f]: x' = a x + c y + e, y' = b x + d y + f.
#[derive(Clone, Copy)]
struct M([f32; 6]);
impl M {
    const ID: M = M([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
    fn mul(self, o: M) -> M {
        let [a, b, c, d, e, f] = self.0;
        let [a2, b2, c2, d2, e2, f2] = o.0;
        M([a * a2 + c * b2, b * a2 + d * b2, a * c2 + c * d2, b * c2 + d * d2, a * e2 + c * f2 + e, b * e2 + d * f2 + f])
    }
    fn apply(self, p: [f32; 2]) -> [f32; 2] { let [a, b, c, d, e, f] = self.0; [a * p[0] + c * p[1] + e, b * p[0] + d * p[1] + f] }
    fn scale_len(self) -> f32 { let [a, b, c, d, ..] = self.0; ((a * d - b * c).abs()).sqrt() }
}

fn first_num(v: Option<&Value>) -> Option<f32> {
    v.and_then(|v| v.as_f64().or_else(|| v.as_array()?.first()?.as_f64())).map(|f| f as f32)
}

/// The eased progress for linear progress `u` along a keyframe's curve (its "o" and "i"
/// handles, as in After Effects' cubic bezier from (0,0) to (1,1)).
fn ease(kf: &Value, u: f32) -> f32 {
    let (Some(o), Some(i)) = (kf.get("o"), kf.get("i")) else { return u };
    let (x1, y1, x2, y2) = match (first_num(o.get("x")), first_num(o.get("y")), first_num(i.get("x")), first_num(i.get("y"))) {
        (Some(a), Some(b), Some(c), Some(d)) => (a, b, c, d),
        _ => return u,
    };
    let bez = |t: f32, p1: f32, p2: f32| { let v = 1.0 - t; 3.0 * v * v * t * p1 + 3.0 * v * t * t * p2 + t * t * t };
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..24 {
        let mid = (lo + hi) / 2.0;
        if bez(mid, x1, x2) < u { lo = mid; } else { hi = mid; }
    }
    bez((lo + hi) / 2.0, y1, y2)
}

/// A property's value at `frame` ({"a":0,"k":v} or keyframes {"t","s","e"/next "s","h","o","i"}).
fn value(prop: Option<&Value>, frame: f32) -> Option<Value> {
    let prop = prop?;
    let k = prop.get("k")?;
    let animated = prop.get("a").and_then(Value::as_i64) == Some(1)
        || k.as_array().and_then(|a| a.first()).is_some_and(|f| f.get("t").is_some());
    if !animated { return Some(k.clone()); }
    let keys = k.as_array()?;
    let t = |kf: &Value| kf.get("t").and_then(Value::as_f64).unwrap_or(0.0) as f32;
    let first = keys.first()?;
    if frame <= t(first) { return first.get("s").cloned(); }
    for w in keys.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        if frame < t(b) {
            let from = a.get("s")?;
            if a.get("h").and_then(Value::as_i64) == Some(1) { return Some(from.clone()); }
            let to = a.get("e").or_else(|| b.get("s")).unwrap_or(from);
            let u = ((frame - t(a)) / (t(b) - t(a)).max(1e-6)).clamp(0.0, 1.0);
            return Some(lerp(from, to, ease(a, u)));
        }
    }
    let last = keys.iter().rev().find(|kf| kf.get("s").is_some())?;
    // Old files end on a keyframe holding only "t"; the one before it carries its "e".
    if last.get("t").is_some() && keys.last().is_some_and(|l| l.get("s").is_none()) {
        return last.get("e").or_else(|| last.get("s")).cloned();
    }
    last.get("s").cloned()
}

fn lerp(a: &Value, b: &Value, u: f32) -> Value {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => serde_json::json!(x.as_f64().unwrap_or(0.0) as f32 * (1.0 - u) + y.as_f64().unwrap_or(0.0) as f32 * u),
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => Value::Array(x.iter().zip(y).map(|(p, q)| lerp(p, q, u)).collect()),
        (Value::Object(x), Value::Object(y)) => Value::Object(x.iter().map(|(k, v)| (k.clone(), y.get(k).map(|w| lerp(v, w, u)).unwrap_or_else(|| v.clone()))).collect()),
        _ => a.clone(),
    }
}

fn nums(v: &Option<Value>) -> Vec<f32> {
    match v { Some(Value::Array(a)) => a.iter().filter_map(|x| x.as_f64().map(|f| f as f32).or_else(|| x.as_array().and_then(|i| i.first()).and_then(Value::as_f64).map(|f| f as f32))).collect(), Some(Value::Number(n)) => vec![n.as_f64().unwrap_or(0.0) as f32], _ => vec![] }
}

fn scalar(item: &Value, key: &str, frame: f32, default: f32) -> f32 { nums(&value(item.get(key), frame)).first().copied().unwrap_or(default) }

/// A transform block (layer "ks" or group "tr") at `frame`, and its opacity (0..1).
fn transform(t: &Value, frame: f32) -> (M, f32) {
    let get = |k: &str| value(t.get(k), frame);
    let a = nums(&get("a")); let s = nums(&get("s"));
    // Position, or its separated x and y.
    let p = match t.get("p") {
        Some(sep) if sep.get("s").and_then(Value::as_bool) == Some(true) => vec![scalar(sep, "x", frame, 0.0), scalar(sep, "y", frame, 0.0)],
        _ => nums(&get("p")),
    };
    let r = nums(&get("r")).first().copied().unwrap_or(0.0).to_radians();
    let o = nums(&get("o")).first().copied().unwrap_or(100.0) / 100.0;
    let (ax, ay) = (a.first().copied().unwrap_or(0.0), a.get(1).copied().unwrap_or(0.0));
    let (px, py) = (p.first().copied().unwrap_or(0.0), p.get(1).copied().unwrap_or(0.0));
    let (sx, sy) = (s.first().copied().unwrap_or(100.0) / 100.0, s.get(1).copied().unwrap_or(100.0) / 100.0);
    let (cos, sin) = (r.cos(), r.sin());
    let m = M([1.0, 0.0, 0.0, 1.0, px, py]).mul(M([cos, sin, -sin, cos, 0.0, 0.0])).mul(M([sx, 0.0, 0.0, sy, 0.0, 0.0])).mul(M([1.0, 0.0, 0.0, 1.0, -ax, -ay]));
    (m, o)
}

fn color(v: &Option<Value>, opacity: f32) -> Color32 {
    let c = nums(v);
    // Old files write 0..255 channels.
    let scale = if c.iter().take(3).any(|x| *x > 1.0) { 255.0 } else { 1.0 };
    let ch = |i: usize| ((c.get(i).copied().unwrap_or(0.0) / scale).clamp(0.0, 1.0) * 255.0).round() as u8;
    let a = (c.get(3).copied().unwrap_or(scale) / scale).clamp(0.0, 1.0) * opacity.clamp(0.0, 1.0);
    Color32::from_rgba_unmultiplied(ch(0), ch(1), ch(2), (a * 255.0).round() as u8)
}

/// One shape's outline points in its group's space, and whether it's closed.
fn outline(item: &Value, frame: f32) -> Option<(Vec<[f32; 2]>, bool)> {
    match item.get("ty")?.as_str()? {
        "el" => {
            let p = nums(&value(item.get("p"), frame)); let s = nums(&value(item.get("s"), frame));
            let (cx, cy, rx, ry) = (p.first().copied()?, p.get(1).copied()?, s.first().copied()? / 2.0, s.get(1).copied()? / 2.0);
            // From the top, clockwise, as After Effects starts an ellipse (trim paths follow it).
            Some(((0..64).map(|i| { let a = i as f32 / 64.0 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2; [cx + rx * a.cos(), cy + ry * a.sin()] }).collect(), true))
        }
        "rc" => {
            let p = nums(&value(item.get("p"), frame)); let s = nums(&value(item.get("s"), frame));
            let (cx, cy, w, h) = (p.first().copied()?, p.get(1).copied()?, s.first().copied()?, s.get(1).copied()?);
            let r = scalar(item, "r", frame, 0.0).min(w / 2.0).min(h / 2.0).max(0.0);
            if r <= 0.0 {
                return Some((vec![[cx + w / 2.0, cy - h / 2.0], [cx + w / 2.0, cy + h / 2.0], [cx - w / 2.0, cy + h / 2.0], [cx - w / 2.0, cy - h / 2.0]], true));
            }
            let mut pts = vec![];
            for (qx, qy, start) in [(cx + w / 2.0 - r, cy + h / 2.0 - r, 0.0f32), (cx - w / 2.0 + r, cy + h / 2.0 - r, 90.0), (cx - w / 2.0 + r, cy - h / 2.0 + r, 180.0), (cx + w / 2.0 - r, cy - h / 2.0 + r, 270.0)] {
                for i in 0..=8 { let a = (start + i as f32 * 90.0 / 8.0).to_radians(); pts.push([qx + r * a.cos(), qy + r * a.sin()]); }
            }
            Some((pts, true))
        }
        "sh" => {
            let k = value(item.get("ks"), frame)?;
            let k = if let Value::Array(a) = &k { a.first()?.clone() } else { k };
            let pts = |key: &str| -> Vec<[f32; 2]> { k.get(key).and_then(Value::as_array).map(|a| a.iter().filter_map(|p| Some([p.get(0)?.as_f64()? as f32, p.get(1)?.as_f64()? as f32])).collect()).unwrap_or_default() };
            let (v, i, o) = (pts("v"), pts("i"), pts("o"));
            let closed = k.get("c").and_then(Value::as_bool).unwrap_or(false);
            let n = v.len();
            if n == 0 { return None; }
            let mut out = vec![v[0]];
            let segs = if closed { n } else { n - 1 };
            for s in 0..segs {
                let (a, b) = (v[s], v[(s + 1) % n]);
                let c1 = [a[0] + o.get(s).map(|p| p[0]).unwrap_or(0.0), a[1] + o.get(s).map(|p| p[1]).unwrap_or(0.0)];
                let c2 = [b[0] + i.get((s + 1) % n).map(|p| p[0]).unwrap_or(0.0), b[1] + i.get((s + 1) % n).map(|p| p[1]).unwrap_or(0.0)];
                let straight = c1 == a && c2 == b;
                let steps = if straight { 1 } else { 16 };
                for step in 1..=steps {
                    let t = step as f32 / steps as f32; let u = 1.0 - t;
                    out.push([u * u * u * a[0] + 3.0 * u * u * t * c1[0] + 3.0 * u * t * t * c2[0] + t * t * t * b[0],
                              u * u * u * a[1] + 3.0 * u * u * t * c1[1] + 3.0 * u * t * t * c2[1] + t * t * t * b[1]]);
                }
            }
            if closed && out.len() > 1 && out.first() == out.last() { out.pop(); }
            Some((out, closed))
        }
        _ => None,
    }
}

/// The part of a path between `start` and `end` (0..1 of its length, end may pass 1 on a
/// closed path), as an open path.
fn trim(pts: &[[f32; 2]], closed: bool, start: f32, end: f32) -> Vec<[f32; 2]> {
    let mut ring = pts.to_vec();
    if closed { if let Some(f) = pts.first() { ring.push(*f); } }
    let mut acc = vec![0.0f32];
    for w in ring.windows(2) { acc.push(acc.last().unwrap() + ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt()); }
    let total = *acc.last().unwrap_or(&0.0);
    if total <= 0.0 || end <= start { return vec![]; }
    let at = |d: f32| -> [f32; 2] {
        let d = d.clamp(0.0, total);
        let i = acc.partition_point(|x| *x < d).clamp(1, ring.len() - 1);
        let (a, b) = (ring[i - 1], ring[i]);
        let seg = (acc[i] - acc[i - 1]).max(1e-6);
        let u = (d - acc[i - 1]) / seg;
        [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]
    };
    let piece = |from: f32, to: f32| -> Vec<[f32; 2]> {
        let mut out = vec![at(from)];
        for (i, d) in acc.iter().enumerate() { if *d > from && *d < to { out.push(ring[i]); } }
        out.push(at(to));
        out
    };
    let (a, b) = (start * total, end * total);
    if b <= total { return piece(a, b); }
    let mut first = piece(a, total);
    first.extend(piece(0.0, b - total).into_iter().skip(1));
    first
}

fn is_convex(pts: &[Pos2]) -> bool {
    let n = pts.len();
    let mut sign = 0.0f32;
    for i in 0..n {
        let (a, b, c) = (pts[i], pts[(i + 1) % n], pts[(i + 2) % n]);
        let cross = (b - a).x * (c - b).y - (b - a).y * (c - b).x;
        if cross.abs() < 1e-4 { continue; }
        if sign == 0.0 { sign = cross.signum(); } else if cross.signum() != sign { return false; }
    }
    true
}

/// A filled polygon of any shape (ear clipping); convex ones go straight to egui.
fn fill_polygon(painter: &Painter, pts: Vec<Pos2>, color: Color32) {
    if pts.len() < 3 || color.a() == 0 { return; }
    if is_convex(&pts) { painter.add(Shape::convex_polygon(pts, color, Stroke::NONE)); return; }
    let area: f32 = (0..pts.len()).map(|i| { let (a, b) = (pts[i], pts[(i + 1) % pts.len()]); a.x * b.y - b.x * a.y }).sum();
    let mut idx: Vec<usize> = (0..pts.len()).collect();
    if area < 0.0 { idx.reverse(); }
    let mut mesh = Mesh::default();
    for p in &pts { mesh.colored_vertex(*p, color); }
    let cross = |a: Pos2, b: Pos2, c: Pos2| (b - a).x * (c - a).y - (b - a).y * (c - a).x;
    let mut guard = 0;
    while idx.len() > 3 && guard < 10_000 {
        guard += 1;
        let n = idx.len();
        let mut clipped = false;
        for i in 0..n {
            let (ia, ib, ic) = (idx[(i + n - 1) % n], idx[i], idx[(i + 1) % n]);
            let (a, b, c) = (pts[ia], pts[ib], pts[ic]);
            if cross(a, b, c) <= 0.0 { continue; }
            let inside = idx.iter().any(|&j| j != ia && j != ib && j != ic && cross(a, b, pts[j]) >= 0.0 && cross(b, c, pts[j]) >= 0.0 && cross(c, a, pts[j]) >= 0.0);
            if inside { continue; }
            mesh.add_triangle(ia as u32, ib as u32, ic as u32);
            idx.remove(i);
            clipped = true;
            break;
        }
        if !clipped { break; }
    }
    if idx.len() == 3 { mesh.add_triangle(idx[0] as u32, idx[1] as u32, idx[2] as u32); }
    painter.add(Shape::mesh(mesh));
}

struct Paint {
    fills: Vec<Color32>,
    strokes: Vec<(Color32, f32, bool)>,
    trim: Option<(f32, f32)>,
}

/// Paint a group's items (Lottie lists the topmost first: drawn from the end). Fills, strokes and
/// trim paths of a group apply to the shapes of that group and the groups inside it.
fn group(painter: &Painter, items: &[Value], frame: f32, m: M, opacity: f32, to_screen: &dyn Fn([f32; 2]) -> Pos2, unit: f32, outer: &Paint) {
    let mut paint = Paint { fills: vec![], strokes: vec![], trim: outer.trim };
    for it in items {
        if it.get("hd").and_then(Value::as_bool) == Some(true) { continue; }
        match it.get("ty").and_then(Value::as_str) {
            Some("fl") => paint.fills.push(color(&value(it.get("c"), frame), scalar(it, "o", frame, 100.0) / 100.0 * opacity)),
            Some("st") => paint.strokes.push((color(&value(it.get("c"), frame), scalar(it, "o", frame, 100.0) / 100.0 * opacity),
                scalar(it, "w", frame, 1.0), it.get("lc").and_then(Value::as_i64) == Some(2))),
            Some("tm") => {
                let (s, e, o) = (scalar(it, "s", frame, 0.0) / 100.0, scalar(it, "e", frame, 100.0) / 100.0, scalar(it, "o", frame, 0.0) / 360.0);
                let (s, e) = (s.min(e), s.max(e));
                let shift = o.rem_euclid(1.0);
                paint.trim = Some((s + shift, e + shift));
            }
            _ => {}
        }
    }
    if paint.fills.is_empty() && paint.strokes.is_empty() { paint.fills = outer.fills.clone(); paint.strokes = outer.strokes.clone(); }
    for it in items.iter().rev() {
        if it.get("hd").and_then(Value::as_bool) == Some(true) { continue; }
        match it.get("ty").and_then(Value::as_str) {
            Some("gr") => {
                let inner = it.get("it").and_then(Value::as_array).cloned().unwrap_or_default();
                let (gm, go) = inner.iter().find(|x| x.get("ty").and_then(Value::as_str) == Some("tr")).map(|t| transform(t, frame)).unwrap_or((M::ID, 1.0));
                group(painter, &inner, frame, m.mul(gm), opacity * go, to_screen, unit, &paint);
            }
            Some(_) => if let Some((pts, closed)) = outline(it, frame) {
                let (pts, closed) = match paint.trim {
                    Some((s, e)) if s > 0.0 || e < 1.0 => (trim(&pts, closed, s, e), false),
                    _ => (pts, closed),
                };
                if pts.len() < 2 { continue; }
                let screen: Vec<Pos2> = pts.iter().map(|p| to_screen(m.apply(*p))).collect();
                for f in &paint.fills { fill_polygon(painter, screen.clone(), *f); }
                for (c, w, round) in &paint.strokes {
                    if c.a() == 0 { continue; }
                    let width = (w * m.scale_len() * unit).max(0.5);
                    let stroke = Stroke::new(width, *c);
                    if closed { painter.add(Shape::closed_line(screen.clone(), stroke)); } else { painter.add(Shape::line(screen.clone(), stroke)); }
                    if *round && !closed {
                        painter.circle_filled(screen[0], width / 2.0, *c);
                        painter.circle_filled(*screen.last().unwrap(), width / 2.0, *c);
                    }
                }
            },
            None => {}
        }
    }
}

/// Paint the file's frame at `seconds` (looping) into `rect`, sized by the Box Fit `fit`
/// ("Contain", "Cover", "Fill", "Fit Width", "Fit Height", "None", "Scale Down") and centred.
pub fn paint(painter: &Painter, anim: &Anim, rect: Rect, seconds: f64, fit: &str) {
    let span = (anim.op - anim.ip).max(1.0);
    let frame = anim.ip + ((seconds as f32 * anim.fr) % span);
    let (rx, ry) = (rect.width() / anim.w, rect.height() / anim.h);
    let (kx, ky) = match fit {
        "Cover" => (rx.max(ry), rx.max(ry)),
        "Fill" => (rx, ry),
        "Fit Width" => (rx, rx),
        "Fit Height" => (ry, ry),
        "None" => (1.0, 1.0),
        "Scale Down" => (rx.min(ry).min(1.0), rx.min(ry).min(1.0)),
        _ => (rx.min(ry), rx.min(ry)),
    };
    let origin = rect.center() - egui::vec2(anim.w * kx / 2.0, anim.h * ky / 2.0);
    let to_screen = move |p: [f32; 2]| pos2(origin.x + p[0] * kx, origin.y + p[1] * ky);
    let by_ind: HashMap<i64, &Value> = anim.layers.iter().filter_map(|l| Some((l.get("ind")?.as_i64()?, l))).collect();
    let clip = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    let none = Paint { fills: vec![], strokes: vec![], trim: None };
    for layer in anim.layers.iter().rev() {
        let n = |key: &str| layer.get(key).and_then(Value::as_f64).map(|v| v as f32);
        let ty = layer.get("ty").and_then(Value::as_i64);
        if !matches!(ty, Some(4) | Some(2)) || layer.get("hd").and_then(Value::as_bool) == Some(true) { continue; }
        // Track matte sources aren't shown themselves.
        if layer.get("td").and_then(Value::as_i64).unwrap_or(0) != 0 { continue; }
        if frame < n("ip").unwrap_or(f32::MIN) || frame >= n("op").unwrap_or(f32::MAX) { continue; }
        let Some(ks) = layer.get("ks") else { continue };
        let (mut m, o) = transform(ks, frame);
        // Parents' transforms (not their opacity), up the chain.
        let mut parent = layer.get("parent").and_then(Value::as_i64);
        let mut guard = 0;
        while let Some(pi) = parent.filter(|_| guard < 16) {
            let Some(pl) = by_ind.get(&pi) else { break };
            let (pm, _) = pl.get("ks").map(|k| transform(k, frame)).unwrap_or((M::ID, 1.0));
            m = pm.mul(m);
            parent = pl.get("parent").and_then(Value::as_i64);
            guard += 1;
        }
        if ty == Some(2) {
            // An image layer: its picture through the layer's transform (track mattes aren't applied).
            let Some(id) = layer.get("refId").and_then(Value::as_str) else { continue };
            let Some(pixels) = anim.images.get(id) else { continue };
            let ([w, h], px) = (&pixels.size, &pixels.rgba);
            // Kept per egui context (a texture belongs to the context that made it), by picture.
            let textures = clip.ctx().data_mut(|d| d.get_temp_mut_or_default::<Textures>(egui::Id::new("lottie-textures")).clone());
            let key = format!("{:p}-{id}", px.as_ptr());
            let tex = {
                let mut cache = match textures.lock() { Ok(c) => c, Err(_) => continue };
                cache
                    .entry(key)
                    .or_insert_with(|| {
                        let t = clip.ctx().load_texture(format!("lottie-{id}"), egui::ColorImage::from_rgba_unmultiplied([*w, *h], px), egui::TextureOptions::LINEAR);
                        crate::media::register_pixels(t.id(), pixels);
                        t
                    })
                    .clone()
            };
            let (w, h) = (*w as f32, *h as f32);
            let corners = [[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]].map(|c| to_screen(m.apply(c)));
            let tint = Color32::from_white_alpha((o.clamp(0.0, 1.0) * 255.0) as u8);
            let mut mesh = Mesh::with_texture(tex.id());
            for (c, uv) in corners.iter().zip([pos2(0.0, 0.0), pos2(1.0, 0.0), pos2(1.0, 1.0), pos2(0.0, 1.0)]) { mesh.vertices.push(egui::epaint::Vertex { pos: *c, uv, color: tint }); }
            mesh.add_triangle(0, 1, 2);
            mesh.add_triangle(0, 2, 3);
            clip.add(Shape::mesh(mesh));
            continue;
        }
        let shapes = layer.get("shapes").and_then(Value::as_array).cloned().unwrap_or_default();
        group(&clip, &shapes, frame, m, o, &to_screen, (kx * ky).sqrt(), &none);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyframes_ease_and_trim() {
        // Linear handles give linear progress; a hold keeps the start value.
        let kf = serde_json::json!({"o": {"x": 0.0, "y": 0.0}, "i": {"x": 1.0, "y": 1.0}});
        assert!((ease(&kf, 0.3) - 0.3).abs() < 0.01);
        let prop = serde_json::json!({"a": 1, "k": [{"t": 0, "s": [0.0], "h": 1}, {"t": 10, "s": [50.0]}]});
        assert_eq!(nums(&value(Some(&prop), 5.0)), vec![0.0]);
        assert_eq!(nums(&value(Some(&prop), 12.0)), vec![50.0]);
        // Half of a 10-long line.
        let half = trim(&[[0.0, 0.0], [10.0, 0.0]], false, 0.0, 0.5);
        assert_eq!(half.last().copied(), Some([5.0, 0.0]));
        assert!(trim(&[[0.0, 0.0], [10.0, 0.0]], false, 0.0, 0.0).is_empty());
        assert_eq!(base64("aGk=").as_deref(), Some(&b"hi"[..]));
    }
}


