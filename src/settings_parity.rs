//! `fullapp --audit <dir> --settings-parity [--only <motif>]`: the Settings & Integrations states of
//! `golden/settings_parity/*.json` replayed without a window and drawn with the audit's CPU rasterizer, one
//! `<dir>/<capture>.png` (and the texts drawn, `<capture>.txt`) per state, to lay over the original's capture of the
//! same name (evidence/settings-parite-20261121/flutterflow/<capture>.png).
//!
//! A state: `{"capture": "01-general/01-app-details/04-override-transition-on", "section": "App Details",
//! "settings": {"routing.override_transition": "true"}, "project": {"name": "mytesta"}, "steps": [...],
//! "size": [1600, 1000]}`. The project is a new blank one named « mytesta » (what the original's captures show).
//! Steps, played in order on the frames drawn (each reads the previous frame's texts):
//! `{"scroll": -400}` (right panel; negative = down), `{"scroll_left": -300}` (the settings column),
//! `{"click": "text", "dx": 0, "dy": 0, "nth": 0}`, `{"double_click": "text"}`, `{"right_click": "text"}`,
//! `{"click_at": [x, y]}`, `{"hover": "text", "dx": 0, "dy": 0}`, `{"hover_at": [x, y]}`, `{"type": "abc"}`,
//! `{"key": "Escape" | "Enter" | "Backspace" | "Tab" | "Cmd+A" | "End" …, "times": 1}`, `{"wait": 10}` (frames),
//! `{"blur": true}` (the focused field loses the focus, as a click in an empty area), `{"wheel": -120, "at": [x, y]}`
//! (= `{"scroll": -120, "at": [x, y]}`, the wheel over a point). The keys' modifiers are held in the input's state
//! while the key is pressed, so `{"key": "Cmd+Z"}` reaches the app's shortcuts. A screenshot the app asks for
//! (crate::backdrop) is drawn and given back on the next frame, as the window does.
//! `"project"` may also add pages (`"pages": ["SecondPage"]`), their nav bar items (`"nav_items": true`) and test
//! images (`"assets": ["test-asset.png"]`, cited by a setting as `"@asset:test-asset.png"`); `"projects"` lists other
//! local projects (files under the states folder).
//! A text may be bounded like panel_parity's: `"x>380,y<500:Docs"` (the first match whose centre fits).
use crate::app::{FlowApp, LeftTab, View};
use egui::{pos2, ColorImage, Context, Event, Modifiers, Pos2, TextureId};
use serde_json::Value;
use std::{collections::HashMap, path::{Path, PathBuf}};

/// Where the macOS window buttons sit (the original's window: 12-point circles centred 24 points down, 23 apart).
pub const WINDOW_BUTTONS: [(f32, [u8; 3]); 3] = [(24.0, [0xFF, 0x5F, 0x57]), (47.0, [0xFE, 0xBC, 0x2E]), (70.0, [0x28, 0xC8, 0x40])];
/// The editor's top bar starts after the window buttons, as on a Mac (`native_window::update`, integrated title bar).
pub const TITLE_BAR_INSET: f32 = 94.0;

/// Set while the states are rendered: what would read the network or this computer's projects (Project
/// Dependencies' pub.dev, its library projects) answers from the embedded data and the state's own projects.
static RENDERING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn rendering() -> bool { RENDERING.load(std::sync::atomic::Ordering::Relaxed) }

#[derive(Debug, Clone)]
pub struct State {
    pub capture: String,
    pub section: String,
    pub settings: Vec<(String, String)>,
    pub project: serde_json::Map<String, Value>,
    pub steps: Vec<Step>,
    pub size: [u32; 2],
    /// Other local projects (files under the states folder, `"projects": ["projects/x.json"]`), listed as the
    /// dashboard lists this computer's projects (the library projects of Project Dependencies).
    pub projects: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    Text { text: String, dx: f32, dy: f32, nth: usize },
    At(Pos2),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    Scroll { dy: f32, left: bool },
    /// `{"scroll": -400, "at": [x, y]}`: the wheel over a given point (an open list, a horizontal row of cards).
    ScrollAt { dy: f32, at: Pos2 },
    Click { target: Target, count: u8, secondary: bool },
    Hover(Target),
    Type(String),
    Key { key: egui::Key, modifiers: Modifiers, times: u32 },
    Wait(u32),
    Blur,
}

fn text(v: &Value) -> String {
    match v { Value::String(s) => s.clone(), Value::Null => String::new(), other => other.to_string() }
}

fn target(step: &serde_json::Map<String, Value>, key: &str) -> Option<Target> {
    let value = step.get(key)?;
    let num = |k: &str| step.get(k).and_then(Value::as_f64).unwrap_or(0.0) as f32;
    Some(match value {
        Value::Array(a) if a.len() == 2 => Target::At(pos2(a[0].as_f64()? as f32, a[1].as_f64()? as f32)),
        Value::String(s) => Target::Text { text: s.clone(), dx: num("dx"), dy: num("dy"), nth: step.get("nth").and_then(Value::as_u64).unwrap_or(0) as usize },
        _ => return None,
    })
}

/// "Cmd+A", "Shift+Tab", "Escape" → the key and its modifiers.
pub fn parse_key(spec: &str) -> Result<(egui::Key, Modifiers), String> {
    let mut modifiers = Modifiers::NONE;
    let mut parts: Vec<&str> = spec.split('+').collect();
    let name = parts.pop().unwrap_or_default();
    for m in parts {
        match m.to_ascii_lowercase().as_str() {
            "cmd" | "command" => modifiers = modifiers | Modifiers::COMMAND,
            "ctrl" | "control" => modifiers = modifiers | Modifiers::CTRL,
            "shift" => modifiers = modifiers | Modifiers::SHIFT,
            "alt" | "option" => modifiers = modifiers | Modifiers::ALT,
            other => return Err(format!("unknown modifier {other} in {spec}")),
        }
    }
    let key = match name {
        "Return" => egui::Key::Enter,
        "Delete" if modifiers.is_none() => egui::Key::Delete,
        "Down" => egui::Key::ArrowDown,
        "Up" => egui::Key::ArrowUp,
        "Left" => egui::Key::ArrowLeft,
        "Right" => egui::Key::ArrowRight,
        other => egui::Key::from_name(other).ok_or_else(|| format!("unknown key {other}"))?,
    };
    Ok((key, modifiers))
}

pub fn parse_step(v: &Value) -> Result<Step, String> {
    let o = v.as_object().ok_or_else(|| format!("a step is an object: {v}"))?;
    if let Some(dy) = o.get("scroll").and_then(Value::as_f64) {
        if let Some(Target::At(at)) = target(o, "at") { return Ok(Step::ScrollAt { dy: dy as f32, at }); }
        return Ok(Step::Scroll { dy: dy as f32, left: false });
    }
    if let Some(dy) = o.get("scroll_left").and_then(Value::as_f64) { return Ok(Step::Scroll { dy: dy as f32, left: true }); }
    if let (Some(dy), Some(Target::At(at))) = (o.get("wheel").and_then(Value::as_f64), target(o, "at")) { return Ok(Step::ScrollAt { dy: dy as f32, at }); }
    for (key, count, secondary) in [("click", 1, false), ("click_at", 1, false), ("double_click", 2, false), ("right_click", 1, true)] {
        if let Some(target) = target(o, key) { return Ok(Step::Click { target, count, secondary }); }
    }
    for key in ["hover", "hover_at"] {
        if let Some(target) = target(o, key) { return Ok(Step::Hover(target)); }
    }
    if let Some(s) = o.get("type") { return Ok(Step::Type(text(s))); }
    if let Some(k) = o.get("key").and_then(Value::as_str) {
        let (key, modifiers) = parse_key(k)?;
        return Ok(Step::Key { key, modifiers, times: o.get("times").and_then(Value::as_u64).unwrap_or(1) as u32 });
    }
    if let Some(n) = o.get("wait").and_then(Value::as_u64) { return Ok(Step::Wait(n as u32)); }
    if o.get("blur").is_some_and(|b| b.as_bool() != Some(false)) { return Ok(Step::Blur); }
    Err(format!("unknown step {v}"))
}

pub fn parse_state(v: &Value) -> Result<State, String> {
    let o = v.as_object().ok_or("a state is an object")?;
    let capture = o.get("capture").and_then(Value::as_str).ok_or("a state needs its capture")?.to_string();
    let settings = o.get("settings").and_then(Value::as_object).map(|m| m.iter().map(|(k, v)| (k.clone(), text(v))).collect()).unwrap_or_default();
    let steps = o.get("steps").and_then(Value::as_array).map(|a| a.iter().map(parse_step).collect::<Result<Vec<_>, _>>()).transpose()
        .map_err(|e| format!("{capture}: {e}"))?.unwrap_or_default();
    let size = o.get("size").and_then(Value::as_array).and_then(|a| Some([a.first()?.as_u64()? as u32, a.get(1)?.as_u64()? as u32])).unwrap_or([1600, 1000]);
    Ok(State {
        section: o.get("section").and_then(Value::as_str).unwrap_or("App Details").to_string(),
        project: o.get("project").and_then(Value::as_object).cloned().unwrap_or_default(),
        projects: o.get("projects").and_then(Value::as_array).map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default(),
        capture, settings, steps, size,
    })
}

/// Every state of the folder's files, in file then list order.
pub fn load(folder: &Path) -> Result<Vec<State>, String> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))?
        .filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    files.sort();
    let mut out = vec![];
    for file in files {
        let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let v: Value = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", file.display()))?;
        for s in v.as_array().ok_or_else(|| format!("{}: a list of states", file.display()))? {
            out.push(parse_state(s).map_err(|e| format!("{}: {e}", file.display()))?);
        }
    }
    Ok(out)
}

/// The settings section a state names: "App Details", or "GROUP > Name" when two share a name.
pub fn section_index(name: &str) -> Option<usize> {
    let (group, name) = match name.split_once('>') { Some((g, n)) => (Some(g.trim()), n.trim()), None => (None, name.trim()) };
    crate::settings::SECTIONS.iter().position(|s| s.name.eq_ignore_ascii_case(name) && group.is_none_or(|g| s.group.eq_ignore_ascii_case(g)))
}

/// The project the original's captures were made on: a new blank project named « mytesta », as « Create Blank » makes it.
pub fn start_project(name: &str) -> crate::model::Project {
    crate::model::project_from_template("Blank", name)
}

/// Every text drawn and visible, with its box: (rect, text), in paint order.
pub fn texts(shapes: &[egui::epaint::ClippedShape]) -> Vec<(egui::Rect, String)> {
    fn walk(shape: &egui::Shape, clip: egui::Rect, out: &mut Vec<(egui::Rect, String)>) {
        match shape {
            egui::Shape::Text(t) => {
                let rect = egui::Rect::from_min_size(t.pos, t.galley.size());
                if clip.contains(rect.center()) && !t.galley.job.text.trim().is_empty() { out.push((rect, t.galley.job.text.clone())); }
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, out)),
            _ => {}
        }
    }
    let mut out = vec![];
    for s in shapes { walk(&s.shape, s.clip_rect, &mut out); }
    out
}

/// The centre of the `nth` visible text equal to `label` (with panel_parity's optional bounds), topmost layer first.
pub fn locate(shapes: &[egui::epaint::ClippedShape], label: &str, nth: usize) -> Option<Pos2> {
    let (bounds, name) = match label.split_once(':') {
        Some((b, n)) if !b.is_empty() && b.split(',').all(|c| (c.starts_with('x') || c.starts_with('y')) && (c.contains('<') || c.contains('>'))) => (b, n),
        _ => ("", label),
    };
    let fits = |p: Pos2| bounds.split(',').filter(|c| !c.is_empty()).all(|c| {
        let value = if c.starts_with('x') { p.x } else { p.y };
        let limit: f32 = c[2..].parse().unwrap_or(0.0);
        if c.as_bytes()[1] == b'<' { value < limit } else { value > limit }
    });
    // Several matches: counted top to bottom, then left to right.
    let mut found: Vec<Pos2> = texts(shapes).into_iter().filter(|(_, t)| t == name).map(|(r, _)| r.center()).filter(|p| fits(*p)).collect();
    found.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    found.get(nth).copied()
}

struct Player<'a> {
    ctx: Context,
    app: FlowApp,
    size: [f32; 2],
    frame: u32,
    textures: HashMap<TextureId, ColorImage>,
    last: Option<egui::FullOutput>,
    pointer: Option<Pos2>,
    capture: &'a str,
    opened: Vec<String>,
    /// The keys held: egui's shortcuts read them from the input's state (`i.modifiers`), not from the key's event.
    modifiers: Modifiers,
    /// A screenshot the app asked for (crate::backdrop), given back on the next frame as the window would.
    screenshot: Option<egui::Event>,
}

impl Player<'_> {
    fn run(&mut self, events: Vec<Event>) -> Result<(), String> {
        self.ctx.data_mut(|d| d.insert_temp(egui::Id::new("title_bar_inset"), TITLE_BAR_INSET));
        let app = &mut self.app;
        let out = self.ctx.run(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(self.size[0], self.size[1]))),
            time: Some(self.frame as f64 / 60.0),
            predicted_dt: 1.0 / 60.0,
            focused: true,
            modifiers: self.modifiers,
            events: self.screenshot.take().into_iter().chain(events).collect(),
            ..Default::default()
        }, |ctx| app.draw_ui(ctx));
        self.frame += 1;
        for cmd in &out.platform_output.commands {
            if let egui::OutputCommand::OpenUrl(u) = cmd { self.opened.push(u.url.clone()); }
        }
        for (id, delta) in &out.textures_delta.set {
            let egui::ImageData::Color(src) = &delta.image;
            if let Some([x, y]) = delta.pos {
                let dst = self.textures.get_mut(id).ok_or("missing texture")?;
                for row in 0..src.size[1] {
                    let start = (y + row) * dst.size[0] + x;
                    dst.pixels[start..start + src.size[0]].copy_from_slice(&src.pixels[row * src.size[0]..(row + 1) * src.size[0]]);
                }
            } else { self.textures.insert(*id, (**src).clone()); }
        }
        let asked = out.viewport_output.get(&egui::ViewportId::ROOT).into_iter().flat_map(|v| v.commands.iter())
            .find_map(|c| match c { egui::ViewportCommand::Screenshot(data) => Some(data.clone()), _ => None });
        if let Some(user_data) = asked {
            let jobs = self.ctx.tessellate(out.shapes.clone(), out.pixels_per_point);
            let img = crate::audit::rasterize(&jobs, &self.textures, self.size[0] as u32, self.size[1] as u32).map_err(|e| e.to_string())?;
            let image = ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
            self.screenshot = Some(Event::Screenshot { viewport_id: egui::ViewportId::ROOT, user_data, image: std::sync::Arc::new(image) });
        }
        self.last = Some(out);
        Ok(())
    }
    fn idle(&mut self, frames: u32) -> Result<(), String> {
        for _ in 0..frames { self.run(vec![])?; }
        Ok(())
    }
    fn shapes(&self) -> &[egui::epaint::ClippedShape] {
        self.last.as_ref().map(|o| o.shapes.as_slice()).unwrap_or(&[])
    }
    fn resolve(&self, target: &Target) -> Result<Pos2, String> {
        match target {
            Target::At(p) => Ok(*p),
            Target::Text { text, dx, dy, nth } => locate(self.shapes(), text, *nth).map(|p| p + egui::vec2(*dx, *dy)).ok_or_else(|| {
                let mut seen: Vec<String> = texts(self.shapes()).into_iter().map(|(_, t)| t).collect();
                seen.dedup();
                format!("{}: no visible text {text:?} (nth {nth}); visible: {:?}", self.capture, seen.iter().take(120).collect::<Vec<_>>())
            }),
        }
    }
    fn play(&mut self, step: &Step) -> Result<(), String> {
        let press = |pos, button, pressed| Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE };
        match step {
            Step::Scroll { .. } | Step::ScrollAt { .. } => {
                let (dy, at) = match step { Step::ScrollAt { dy, at } => (dy, *at), Step::Scroll { dy, left: true } => (dy, pos2(210.0, 600.0)), Step::Scroll { dy, .. } => (dy, pos2(980.0, 600.0)), _ => unreachable!() };
                self.pointer = Some(at);
                self.run(vec![Event::PointerMoved(at), Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, *dy), modifiers: Modifiers::NONE }])?;
                self.idle(40)
            }
            Step::Click { target, count, secondary } => {
                let pos = self.resolve(target)?;
                let button = if *secondary { egui::PointerButton::Secondary } else { egui::PointerButton::Primary };
                self.pointer = Some(pos);
                self.run(vec![Event::PointerMoved(pos)])?;
                for _ in 0..*count {
                    self.run(vec![press(pos, button, true)])?;
                    self.run(vec![press(pos, button, false)])?;
                }
                self.idle(12)
            }
            Step::Hover(target) => {
                let pos = self.resolve(target)?;
                self.pointer = Some(pos);
                self.run(vec![Event::PointerMoved(pos)])?;
                // Tooltips wait for a still pointer (egui: half a second); the original's stayed until it moved.
                self.idle(70)
            }
            Step::Type(s) => {
                for c in s.chars() { self.run(vec![Event::Text(c.to_string())])?; }
                self.idle(6)
            }
            Step::Key { key, modifiers, times } => {
                self.modifiers = *modifiers;
                for _ in 0..*times {
                    let ev = |pressed| Event::Key { key: *key, physical_key: None, pressed, repeat: false, modifiers: *modifiers };
                    self.run(vec![ev(true)])?;
                    self.run(vec![ev(false)])?;
                }
                self.modifiers = Modifiers::NONE;
                self.idle(8)
            }
            Step::Wait(n) => self.idle(*n),
            Step::Blur => {
                self.ctx.memory_mut(|m| if let Some(id) = m.focused() { m.surrender_focus(id) });
                self.idle(8)
            }
        }
    }
}

/// The window's own parts the toolkit does not draw: the macOS buttons left of the top bar.
pub fn window_chrome(img: &mut image::RgbaImage, active: bool) {
    for (cx, rgb) in WINDOW_BUTTONS {
        let rgb = if active { rgb } else { [0x3B, 0x3C, 0x3F] };
        let (cy, r) = (24.0f32, 6.0f32);
        for y in (cy - r - 1.0) as u32..=(cy + r + 1.0) as u32 {
            for x in (cx - r - 1.0) as u32..=(cx + r + 1.0) as u32 {
                let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
                let a = (r + 0.5 - d).clamp(0.0, 1.0);
                if a <= 0.0 || x >= img.width() || y >= img.height() { continue; }
                let p = img.get_pixel_mut(x, y);
                for i in 0..3 { p.0[i] = (p.0[i] as f32 * (1.0 - a) + rgb[i] as f32 * a).round() as u8; }
            }
        }
    }
}

/// One state: its project, its section, its steps; its image and its texts.
pub fn render(state: &State, dir: &Path) -> Result<PathBuf, String> {
    let mut player = start(state, dir)?;
    // A step that cannot be played (a text FullApp does not show) is skipped: the image is still written, and the
    // state is reported failed.
    let mut errors = vec![];
    let mut opened = vec![];
    for step in &state.steps {
        if let Err(e) = player.play(step) { errors.push(e); }
        opened.extend(player.opened.drain(..));
    }
    finish(player, state, dir, errors, opened)
}

/// The state's project opened on its section, drawn for half a second.
fn start<'a>(state: &'a State, dir: &Path) -> Result<Player<'a>, String> {
    let ctx = Context::default();
    let mut app = FlowApp::new_with_context(&ctx, Some(dir.join("unused.png")), false);
    app.screenshot = None;
    let mut project = start_project(state.project.get("name").and_then(Value::as_str).unwrap_or("mytesta"));
    let media = test_media(state, dir)?;
    for source in media.values() { project.assets.push(source.clone()); }
    for name in state.project.get("pages").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
        let mut page = crate::model::page_from_template("Blank", name);
        crate::settings_visual::apply_app_bar_default(&project, &mut page);
        project.pages.push(page);
    }
    // `"project": {"nav_items": true}`: each page has its nav bar item as the original's pages do (« Home » for
    // HomePage, its label among the texts to translate).
    if state.project.get("nav_items").and_then(Value::as_bool) == Some(true) {
        for page in &mut project.pages {
            let label = page.name.strip_suffix("Page").filter(|l| !l.is_empty()).unwrap_or(&page.name).to_string();
            page.nav_item.get_or_insert(crate::model::NavItem { label, icon: "home".into() });
        }
    }
    // `"project": {"collections": ["zz_test_algolia"]}`: Firestore collections without fields, as the original's test
    // collection (INTEGRATIONS › Algolia).
    if let Some(names) = state.project.get("collections").and_then(Value::as_array) {
        for name in names.iter().filter_map(Value::as_str) {
            project.collections.push(crate::model::DataType { name: name.to_string(), fields: vec![], folder: String::new() });
        }
    }
    for (key, value) in &state.settings {
        // "@asset:test-asset.png": the media file the state's project holds under that name; "@page:SecondPage": the id
        // of the state's page of that name (a page chosen in a list).
        let value = if let Some(name) = value.strip_prefix("@asset:") { media.get(name).cloned().unwrap_or_default() }
            else if let Some(name) = value.strip_prefix("@page:") { project.pages.iter().find(|p| p.name == name).map(|p| p.id.to_string()).unwrap_or_default() }
            else { value.clone() };
        project.settings.insert(key.clone(), value);
    }
    app.open_project(project, None);
    for file in &state.projects {
        let path = states_folder().join(file);
        let project = std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| crate::model::project_from_json(&t))
            .map_err(|e| format!("{}: {}: {e}", state.capture, path.display()))?;
        app.projects.push(crate::app::ProjectEntry { path, project });
    }
    app.view = View::Editor;
    app.left = LeftTab::Settings;
    let section = section_index(&state.section).ok_or_else(|| format!("{}: no settings section {:?}", state.capture, state.section))?;
    app.schema.settings_sel = section;
    let size = [state.size[0] as f32, state.size[1] as f32];
    let mut player = Player { ctx, app, size, frame: 0, textures: HashMap::new(), last: None, pointer: None, capture: &state.capture, opened: vec![], modifiers: Modifiers::NONE, screenshot: None };
    player.idle(30)?;
    Ok(player)
}

/// The image and the texts of the last frame.
fn finish(mut player: Player, state: &State, dir: &Path, errors: Vec<String>, mut opened: Vec<String>) -> Result<PathBuf, String> {
    player.idle(4)?;
    opened.extend(player.opened.drain(..));
    let out = player.last.take().ok_or("nothing drawn")?;
    let found = texts(&out.shapes);
    let jobs = player.ctx.tessellate(out.shapes, out.pixels_per_point);
    let mut img = crate::audit::rasterize(&jobs, &player.textures, state.size[0], state.size[1]).map_err(|e| e.to_string())?;
    // A link opened in the browser takes the focus from the window: its buttons turn grey, as in the original.
    window_chrome(&mut img, opened.is_empty());
    let file = dir.join(format!("{}.png", state.capture));
    if let Some(parent) = file.parent() { std::fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
    img.save(&file).map_err(|e| e.to_string())?;
    // The texts drawn, as the original's OCR files: "x y width height<TAB>text", top to bottom.
    let mut rows = found;
    rows.sort_by(|a, b| a.0.min.y.total_cmp(&b.0.min.y).then(a.0.min.x.total_cmp(&b.0.min.x)));
    let txt: String = rows.iter().map(|(r, t)| format!("{} {} {} {}\t{}\n", r.min.x.round(), r.min.y.round(), r.width().round(), r.height().round(), t.replace('\n', " ⏎ "))).collect();
    let txt = txt + &opened.iter().map(|u| format!("open_url\t{u}\n")).collect::<String>() + &errors.iter().map(|e| format!("error\t{e}\n")).collect::<String>();
    std::fs::write(file.with_extension("txt"), txt).map_err(|e| e.to_string())?;
    if errors.is_empty() { Ok(file) } else { Err(errors.join("\n")) }
}

/// The test images a state's project holds (`"project": {"assets": ["test-asset.png"]}`): 512 × 512 PNGs of the blue the
/// original's test image shows (0x366ad2), written under `<dir>/_media`, by name → source.
fn test_media(state: &State, dir: &Path) -> Result<std::collections::BTreeMap<String, String>, String> {
    let mut out = std::collections::BTreeMap::new();
    for name in state.project.get("assets").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
        let folder = dir.join("_media");
        std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        let file = folder.join(name);
        if !file.is_file() { image::RgbaImage::from_pixel(512, 512, image::Rgba([0x36, 0x6A, 0xD2, 0xFF])).save(&file).map_err(|e| e.to_string())?; }
        let source = std::fs::canonicalize(&file).map_err(|e| e.to_string())?.to_string_lossy().into_owned();
        out.insert(name.to_string(), source);
    }
    Ok(out)
}

/// The folder of the states: `golden/settings_parity` from the working folder, else from the source tree.
pub fn states_folder() -> PathBuf {
    let here = PathBuf::from("golden/settings_parity");
    if here.is_dir() { here } else { Path::new(env!("CARGO_MANIFEST_DIR")).join("golden/settings_parity") }
}

pub fn run(dir: &Path, only: Option<&str>) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    RENDERING.store(true, std::sync::atomic::Ordering::Relaxed);
    let states = load(&states_folder())?;
    let chosen: Vec<&State> = states.iter().filter(|s| only.is_none_or(|o| s.capture.contains(o))).collect();
    if chosen.is_empty() { return Err(format!("no state matches {:?}", only.unwrap_or(""))); }
    let mut failed = 0;
    for state in &chosen {
        match render(state, dir) {
            Ok(file) => println!("rendered {}", file.display()),
            Err(e) => { failed += 1; eprintln!("FAILED {e}"); }
        }
    }
    let _ = std::fs::remove_file(dir.join("unused.png"));
    println!("{} states rendered, {failed} failed", chosen.len() - failed);
    if failed > 0 { Err(format!("{failed} states failed")) } else { Ok(()) }
}

/// `fullapp --vignettes <width>`: each stdin line "source.png<TAB>vignette.jpg" made a JPEG that wide (for
/// scripts/parite_settings.py where Pillow is missing).
pub fn vignettes(width: u32) -> Result<(), String> {
    use std::io::BufRead;
    for line in std::io::stdin().lock().lines() {
        let line = line.map_err(|e| e.to_string())?;
        let Some((src, dst)) = line.split_once('\t') else { continue };
        let img = image::open(src).map_err(|e| format!("{src}: {e}"))?;
        let height = (img.height() as f64 * width as f64 / img.width().max(1) as f64).round().max(1.0) as u32;
        let small = img.resize_exact(width, height, image::imageops::FilterType::Triangle).to_rgb8();
        if let Some(parent) = Path::new(dst).parent() { std::fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
        let mut out = std::io::BufWriter::new(std::fs::File::create(dst).map_err(|e| format!("{dst}: {e}"))?);
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 82).encode_image(&small).map_err(|e| format!("{dst}: {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_parse() {
        let s = |j: &str| parse_step(&serde_json::from_str(j).unwrap()).unwrap();
        assert_eq!(s(r#"{"scroll": -400}"#), Step::Scroll { dy: -400.0, left: false });
        assert_eq!(s(r#"{"scroll_left": -300}"#), Step::Scroll { dy: -300.0, left: true });
        assert_eq!(s(r#"{"scroll": -200, "at": [420, 600]}"#), Step::ScrollAt { dy: -200.0, at: pos2(420.0, 600.0) });
        assert_eq!(s(r#"{"click": "Docs", "dx": 4, "nth": 1}"#), Step::Click { target: Target::Text { text: "Docs".into(), dx: 4.0, dy: 0.0, nth: 1 }, count: 1, secondary: false });
        assert_eq!(s(r#"{"hover_at": [10, 20]}"#), Step::Hover(Target::At(pos2(10.0, 20.0))));
        assert_eq!(s(r#"{"key": "Cmd+A"}"#), Step::Key { key: egui::Key::A, modifiers: Modifiers::COMMAND, times: 1 });
        assert_eq!(s(r#"{"key": "Backspace", "times": 3}"#), Step::Key { key: egui::Key::Backspace, modifiers: Modifiers::NONE, times: 3 });
        assert_eq!(s(r#"{"blur": true}"#), Step::Blur);
        assert_eq!(s(r#"{"wheel": -300, "at": [670, 600]}"#), Step::ScrollAt { dy: -300.0, at: pos2(670.0, 600.0) });
        assert_eq!(s(r#"{"key": "Cmd+Shift+Z"}"#), Step::Key { key: egui::Key::Z, modifiers: Modifiers { shift: true, ..Modifiers::COMMAND }, times: 1 });
        assert!(parse_step(&serde_json::json!({"fly": 1})).is_err());
    }

    #[test]
    fn every_golden_state_reads_and_names_a_section() {
        let states = load(&states_folder()).unwrap();
        let mut seen = std::collections::HashSet::new();
        for s in &states {
            assert!(section_index(&s.section).is_some(), "{}: section {:?}", s.capture, s.section);
            assert!(seen.insert(s.capture.clone()), "{} twice", s.capture);
        }
    }

    #[test]
    fn the_start_project_is_the_originals_blank_mytesta() {
        let p = start_project("mytesta");
        assert_eq!(p.name, "mytesta");
        assert_eq!(p.pages.len(), 1);
        assert_eq!(p.pages[0].name, "HomePage");
        assert_eq!(p.initial_page, p.pages[0].id);
        assert_eq!(crate::model::bundle_id(&p), "com.mycompany.mytesta");
    }

    fn state(json: &str) -> State { parse_state(&serde_json::from_str(json).unwrap()).unwrap() }

    #[test]
    fn cmd_z_reaches_the_apps_shortcuts() {
        // The modifiers are held in the input's state while the key is pressed: the app's undo runs.
        let s = state(r#"{"capture": "x/cmd-z", "section": "App Details", "steps": [{"click": "Override Default Transition"}]}"#);
        let dir = std::env::temp_dir().join("fullapp-settings-parity-cmd-z");
        let mut player = start(&s, &dir).unwrap();
        for step in &s.steps { player.play(step).unwrap(); }
        player.idle(60).unwrap();
        assert_eq!(player.app.project.settings.get("routing.override_transition").map(String::as_str), Some("true"));
        player.play(&parse_step(&serde_json::json!({"key": "Cmd+Z"})).unwrap()).unwrap();
        assert_ne!(player.app.project.settings.get("routing.override_transition").map(String::as_str), Some("true"), "Cmd+Z undoes the switch");
        player.play(&parse_step(&serde_json::json!({"key": "Cmd+Shift+Z"})).unwrap()).unwrap();
        assert_eq!(player.app.project.settings.get("routing.override_transition").map(String::as_str), Some("true"), "Cmd+Shift+Z redoes it");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_window_behind_the_firebase_wizard_is_blurred() {
        // The tool answers the app's screenshot as the window does: the page behind the wizard is drawn blurred
        // (crate::backdrop), not veiled.
        let states = load(&states_folder()).unwrap();
        let dir = std::env::temp_dir().join("fullapp-settings-parity-blur");
        let sharp = render(states.iter().find(|s| s.capture.ends_with("02-firebase/01-page-haut")).unwrap(), &dir).unwrap();
        let blurred = render(states.iter().find(|s| s.capture.ends_with("02-firebase/32-assistant-ouvert")).unwrap(), &dir).unwrap();
        let (a, b) = (image::open(&sharp).unwrap().to_rgb8(), image::open(&blurred).unwrap().to_rgb8());
        // The column's texts (x 60–360, y 180–320): sharp edges before, soft after, the same mean colour.
        let edges = |img: &image::RgbImage| (180..320).flat_map(|y| (60..360).map(move |x| (x, y)))
            .map(|(x, y)| (img.get_pixel(x + 1, y).0[1] as i32 - img.get_pixel(x, y).0[1] as i32).abs()).max().unwrap();
        let mean = |img: &image::RgbImage| (180..320).flat_map(|y| (60..360).map(move |x| (x, y))).map(|(x, y)| img.get_pixel(x, y).0[1] as u32).sum::<u32>() / (140 * 300);
        assert!(edges(&a) > 100, "{}", edges(&a));
        assert!(edges(&b) < 25, "{}", edges(&b));
        assert!(mean(&a).abs_diff(mean(&b)) <= 3, "{} {}", mean(&a), mean(&b));
        let _ = std::fs::remove_dir_all(dir);
    }
}
