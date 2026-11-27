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
//! (fullapp_ui::backdrop) is drawn and given back on the next frame, as the window does.
//! `"project"` may also add pages (`"pages": ["SecondPage"]`), their nav bar items (`"nav_items": true`) and test
//! images (`"assets": ["test-asset.png"]`, cited by a setting as `"@asset:test-asset.png"`); `"projects"` lists other
//! local projects (files under the states folder).
//! A text may be bounded like panel_parity's: `"x>380,y<500:Docs"` (the first match whose centre fits).
//!
//! `"panel": "explorer"` opens the editor on a page with the File Explorer & Widget Tree panel instead of a settings
//! page. The project is then prepared as the original's: `"project": {"pages": ["SecondPage"], "page_title":
//! "Page Title", "folders": [{"name": "pages", "pages": ["HomePage"], "open": false}], "open": "SecondPage",
//! "children": {"Column": ["Text"]}}` (see OUTIL-EXPLORER.md next to the section's evidence).
//! With it, `"select"` picks what the panel on the right shows, as a click on its Widget Tree row does: `"page"` (the
//! open page, its Scaffold) or a row's label (`"Column"`, `"AppBar"`, `"Text"`; `"Text#1"` for the second row of that
//! label); `"tab"` opens a tab of that panel by its tooltip (`"Actions"`, `"Backend Query"`, `"Generate Dynamic
//! Children"`, `"Animations"`, `"State Management"`, `"Documentation & Accessibility"`).
//! `"project": {"add": "Container"}` adds a widget to the open page's Column and selects it (see `add_widgets`).
//! `"panel": "datatypes" | "appvalues" | "api"` opens the left rail's Data Types, App Values or API Calls section on
//! the original test project: `Appointment` and `Todo` data types, the persisted `appointments` list, no API call.
//! `"panel": "firestore"`, `"cloud-functions"` or `"app-events"` opens the editor's left panel of that name (the
//! Firestore collections, the Cloud Functions list, the App Events list), its project emptied as the original's test
//! project is (see `panel_parity`).
use crate::studio::{FlowApp, LeftTab, View};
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
    /// The states file it comes from, without `.json` (`explorer-01-pages`): `--only` matches it too.
    pub file: String,
    pub section: String,
    /// The editor's left panel the state opens instead of a settings page: `"explorer"` (File Explorer & Widget Tree),
    /// `"theme"`, `"datatypes"`, `"appvalues"`, `"api"`, `"firestore"`, `"cloud-functions"` or `"app-events"`.
    pub panel: Option<String>,
    pub settings: Vec<(String, String)>,
    pub project: serde_json::Map<String, Value>,
    pub steps: Vec<Step>,
    pub size: [u32; 2],
    /// What the editor's panel on the right shows (`"panel": "explorer"`): `"page"` or a Widget Tree row's label.
    pub select: Option<String>,
    /// The tab of that panel, by its tooltip (`"Actions"`…); none: Properties.
    pub tab: Option<String>,
    /// The device the canvas shows (`"iPhone 17e"`), as the original's device menu had it.
    pub device: Option<String>,
    /// The canvas zoom (`0.8` = 80 %), as the original's toolbar showed it.
    pub zoom: Option<f32>,
    /// Other local projects (files under the states folder, `"projects": ["project/x.json"]`), listed as the
    /// dashboard lists this computer's projects (the library projects of Project Dependencies).
    pub projects: Vec<String>,
    /// The dashboard/account state: `"page"`, `"profile_name"`, `"profile_email"`, `"sign_in"`, `"appearance"`,
    /// `"interface_size"`, `"new_ui"`, `"user_menu"`, `"account_dialog"`.
    pub dashboard: serde_json::Map<String, Value>,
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
    /// `{"hover": "text", "frames": 20}`: the pointer rests `frames` frames, before egui shows a tooltip (half a second).
    HoverFor(Target, u32),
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
        if let Some(target) = target(o, key) {
            return Ok(match o.get("frames").and_then(Value::as_u64) {
                Some(frames) => Step::HoverFor(target, frames.min(600) as u32),
                None => Step::Hover(target),
            });
        }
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
        panel: o.get("panel").and_then(Value::as_str).map(String::from),
        select: o.get("select").and_then(Value::as_str).map(String::from),
        tab: o.get("tab").and_then(Value::as_str).map(String::from),
        device: o.get("device").and_then(Value::as_str).map(String::from),
        zoom: o.get("zoom").and_then(Value::as_f64).map(|v| v as f32),
        file: String::new(),
        project: o.get("project").and_then(Value::as_object).cloned().unwrap_or_default(),
        projects: o.get("projects").and_then(Value::as_array).map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default(),
        dashboard: o.get("dashboard").and_then(Value::as_object).cloned().unwrap_or_default(),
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
        let stem = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        for s in v.as_array().ok_or_else(|| format!("{}: a list of states", file.display()))? {
            let mut state = parse_state(s).map_err(|e| format!("{}: {e}", file.display()))?;
            state.file = stem.clone();
            if let Some(panel) = &state.panel {
                if !matches!(panel.as_str(), "explorer" | "theme" | "dashboard" | "test-mode" | "versions" | "datatypes" | "appvalues" | "api" | "firestore" | "cloud-functions" | "app-events") {
                    return Err(format!("{}: {}: unknown panel {panel:?}", file.display(), state.capture));
                }
            }
            if let Some(tab) = &state.tab {
                if right_tab(tab).is_none() { return Err(format!("{}: {}: unknown tab {tab:?}", file.display(), state.capture)); }
            }
            if (state.select.is_some() || state.tab.is_some()) && state.panel.is_none() {
                return Err(format!("{}: {}: \"select\" and \"tab\" need \"panel\"", file.display(), state.capture));
            }
            if (state.select.is_some() || state.tab.is_some()) && state.panel.as_deref() != Some("explorer") {
                return Err(format!("{}: {}: \"select\" and \"tab\" need the explorer", file.display(), state.capture));
            }
            out.push(state);
        }
    }
    Ok(out)
}

/// A tab of the panel on the right by its tooltip.
pub fn right_tab(name: &str) -> Option<crate::studio::RightTab> {
    use crate::studio::RightTab::*;
    Some(match name {
        "Properties" => Properties,
        "Actions" => Actions,
        "Backend Query" => BackendQuery,
        "Generate Dynamic Children" => DynamicChildren,
        "Animations" => Animations,
        "State Management" => LocalState,
        "Documentation & Accessibility" | "Documentation" => Documentation,
        _ => return None,
    })
}

/// The settings section a state names: "App Details", or "GROUP > Name" when two share a name.
pub fn section_index(name: &str) -> Option<usize> {
    let (group, name) = match name.split_once('>') { Some((g, n)) => (Some(g.trim()), n.trim()), None => (None, name.trim()) };
    crate::setting::SECTIONS.iter().position(|s| s.name.eq_ignore_ascii_case(name) && group.is_none_or(|g| s.group.eq_ignore_ascii_case(g)))
}

/// The project the original's captures were made on: a new blank project named « mytesta », as « Create Blank » makes it.
pub fn start_project(name: &str) -> crate::core::model::Project {
    crate::core::model::project_from_template("Blank", name)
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
    app: Box<dyn crate::studio::window::Window>,
    size: [f32; 2],
    frame: u32,
    textures: HashMap<TextureId, ColorImage>,
    last: Option<egui::FullOutput>,
    pointer: Option<Pos2>,
    capture: &'a str,
    opened: Vec<String>,
    /// The keys held: egui's shortcuts read them from the input's state (`i.modifiers`), not from the key's event.
    modifiers: Modifiers,
    /// A screenshot the app asked for (fullapp_ui::backdrop), given back on the next frame as the window would.
    screenshot: Option<egui::Event>,
}

impl Player<'_> {
    fn run(&mut self, events: Vec<Event>) -> Result<(), String> {
        self.ctx.data_mut(|d| d.insert_temp(egui::Id::new("title_bar_inset"), TITLE_BAR_INSET));
        // Rendered without a GPU: the canvas draws a shader's stand-in instead of its GL callback (crate::render::shader_canvas).
        self.ctx.data_mut(|d| d.insert_temp(egui::Id::new(crate::render::shader_canvas::SOFTWARE_RASTER), true));
        let app = &mut self.app;
        let mut out = self.ctx.run(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(self.size[0], self.size[1]))),
            time: Some(self.frame as f64 / 60.0),
            predicted_dt: 1.0 / 60.0,
            focused: true,
            modifiers: self.modifiers,
            events: self.screenshot.take().into_iter().chain(events).collect(),
            ..Default::default()
        }, |ctx| app.draw_ui(ctx));
        if self.app.dashboard.light && self.app.view == View::Editor && self.app.studio() == fullapp_module::ModuleId::Build {
            let keep = self.ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new(crate::studio::light_editor::KEEP_RECT)));
            crate::studio::light_editor::apply_to_shapes(&mut out.shapes, keep, &fullapp_ui::theme::exempt_of_last_pass(&self.ctx));
        }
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
            let img = crate::gate::audit::rasterize(&jobs, &self.textures, self.size[0] as u32, self.size[1] as u32).map_err(|e| e.to_string())?;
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
            Step::HoverFor(target, frames) => {
                let pos = self.resolve(target)?;
                self.pointer = Some(pos);
                self.run(vec![Event::PointerMoved(pos)])?;
                self.idle(*frames)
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

/// The original test project's data, as the captures of panels 07 to 09 show it: `Appointment` (six fields) and
/// `Todo` data types, the persisted `appointments` app state list, no enum and no API call.
fn seed_panel(project: &mut crate::core::model::Project, panel: Option<&str>) {
    use crate::core::model::{DataType, VarType, Variable};
    if !matches!(panel, Some("datatypes" | "appvalues")) { return; }
    let fields = [("service", VarType::String), ("date", VarType::DateTime), ("time", VarType::String),
        ("clientName", VarType::String), ("phone", VarType::String), ("notes", VarType::String)]
        .into_iter().map(|(name, ty)| Variable::new(name, ty, "")).collect();
    project.data_types = vec![
        DataType { name: "Appointment".into(), fields, folder: String::new() },
        DataType { name: "Todo".into(), fields: vec![], folder: String::new() },
    ];
    project.enums.clear();
    project.schema_folders.clear();
    crate::core::project_setting::datatype::description("Appointment").set(project, "Struct Appointment");
    let mut appointments = Variable::new("appointments", VarType::DataType, "");
    appointments.is_list = true;
    appointments.persisted = true;
    appointments.data_type = "Appointment".into();
    project.app_state = vec![appointments];
    project.constants.clear();
}

/// The state's project opened on its section, drawn for half a second.
fn start<'a>(state: &'a State, dir: &Path) -> Result<Player<'a>, String> {
    let ctx = Context::default();
    let mut app = FlowApp::for_test_sample(&ctx);
    let mut project = start_project(state.project.get("name").and_then(Value::as_str).unwrap_or("mytesta"));
    let media = test_media(state, dir)?;
    for source in media.values() { project.assets.push(source.clone()); }
    for name in state.project.get("pages").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
        let mut page = crate::core::model::page_from_template("Blank", name);
        crate::setting::visual::apply_app_bar_default(&project, &mut page);
        project.pages.push(page);
    }
    // `"project": {"nav_items": true}`: each page has its nav bar item as the original's pages do (« Home » for
    // HomePage, its label among the texts to translate).
    if state.project.get("nav_items").and_then(Value::as_bool) == Some(true) {
        for page in &mut project.pages {
            let label = page.name.strip_suffix("Page").filter(|l| !l.is_empty()).unwrap_or(&page.name).to_string();
            page.nav_item.get_or_insert(crate::core::model::NavItem { label, icon: "home".into() });
        }
    }
    // `"project": {"collections": ["zz_test_algolia"]}`: Firestore collections without fields, as the original's test
    // collection (INTEGRATIONS › Algolia).
    if let Some(names) = state.project.get("collections").and_then(Value::as_array) {
        for name in names.iter().filter_map(Value::as_str) {
            project.collections.push(crate::core::model::DataType { name: name.to_string(), fields: vec![], folder: String::new() });
        }
    }
    prepare_pages(&mut project, &state.project)?;
    seed_panel(&mut project, state.panel.as_deref());
    for (key, value) in &state.settings {
        // "@asset:test-asset.png": the media file the state's project holds under that name; "@page:SecondPage": the id
        // of the state's page of that name (a page chosen in a list).
        let value = if let Some(name) = value.strip_prefix("@asset:") { media.get(name).cloned().unwrap_or_default() }
            else if let Some(name) = value.strip_prefix("@page:") { project.pages.iter().find(|p| p.name == name).map(|p| p.id.to_string()).unwrap_or_default() }
            else { value.clone() };
        project.settings.insert(key.clone(), value);
    }
    app.open_project(project, None);
    // `"project": {"devices": [...]}`: the run menu's Local run list, as FlutterFlow's own machine showed it
    // (`flutter devices` can't run inside the headless renderer).
    if let Some(devices) = state.project.get("devices").and_then(Value::as_array) {
        app.local.detected = true;
        app.local.devices = devices.iter().filter_map(|d| Some(crate::run::localrun::FDevice {
            id: d.get("id")?.as_str()?.into(),
            name: d.get("name")?.as_str()?.into(),
            platform: d.get("platform").and_then(Value::as_str).unwrap_or("").into(),
            detail: d.get("detail").and_then(Value::as_str).unwrap_or("").into(),
            emulator: d.get("emulator").and_then(Value::as_bool).unwrap_or(false),
            supported: d.get("supported").and_then(Value::as_bool).unwrap_or(true),
        })).collect();
    }
    for file in &state.projects {
        let path = states_folder().join(file);
        let project = std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| crate::core::model::project_from_json(&t))
            .map_err(|e| format!("{}: {}: {e}", state.capture, path.display()))?;
        app.projects.push(crate::studio::ProjectEntry { path, project });
    }
    app.view = View::Editor;
    if let Some(name) = &state.device {
        if let Some(i) = crate::editor::canvas::screen::DEVICES.iter().position(|d| d.name == name) { app.canvas.device = i; }
    }
    if let Some(zoom) = state.zoom { app.canvas.zoom = Some(zoom); }
    // The user space (profile, menu, account page) can be set for any panel: the editor's rail avatar
    // shows the same menu as the dashboard.
    {
        let d = &state.dashboard;
        if let Some(page) = d.get("page").and_then(Value::as_str) {
            app.dashboard.page = match page {
                "templates" => crate::dashboard::Page::Templates,
                "resources" => crate::dashboard::Page::Resources,
                "account" => crate::dashboard::Page::Account,
                "billing" => crate::dashboard::Page::Billing,
                _ => crate::dashboard::Page::Projects,
            };
        }
        if let Some(name) = d.get("profile_name").and_then(Value::as_str) { app.dashboard.profile_name = name.into(); }
        if let Some(email) = d.get("profile_email").and_then(Value::as_str) { app.dashboard.profile_email = email.into(); }
        if let Some(sign) = d.get("sign_in").and_then(Value::as_str) { app.dashboard.sign_in = sign.into(); }
        if let Some(mode) = d.get("appearance").and_then(Value::as_str) {
            app.dashboard.appearance = match mode {
                "light" => crate::dashboard::Appearance::Light,
                "system" => crate::dashboard::Appearance::System,
                _ => crate::dashboard::Appearance::Dark,
            };
            app.dashboard.light = app.dashboard.appearance.light(&ctx);
        }
        if let Some(size) = d.get("interface_size").and_then(Value::as_u64) { app.dashboard.interface_size = size as usize; }
        if let Some(on) = d.get("new_ui").and_then(Value::as_bool) { app.dashboard.new_ui = on; }
        if d.get("user_menu").and_then(Value::as_bool) == Some(true) { app.dashboard.user_menu = true; }
        if let Some(dialog) = d.get("account_dialog").and_then(Value::as_str) {
            app.dashboard.account_dialog = match dialog {
                "email" => crate::dashboard::AccountDialog::Email,
                "password" => crate::dashboard::AccountDialog::Password,
                "signout" => crate::dashboard::AccountDialog::SignOut,
                "billing" => crate::dashboard::AccountDialog::Billing,
                _ => crate::dashboard::AccountDialog::None,
            };
        }
    }
    match state.panel.as_deref() {
        Some("explorer") => {
            // The File Explorer & Widget Tree, on the page the state opens (else the entry page) and its folders folded
            // or not as the original's.
            app.left = LeftTab::Pages;
            if let Some(name) = state.project.get("open").and_then(Value::as_str) {
                let id = app.project.pages.iter().find(|p| p.name == name).map(|p| p.id).ok_or_else(|| format!("{}: no page {name}", state.capture))?;
                app.editing = crate::studio::Editing::Page(id);
            }
            for folder in state.project.get("folders").and_then(Value::as_array).into_iter().flatten() {
                if let (Some(name), Some(open)) = (folder.get("name").and_then(Value::as_str), folder.get("open").and_then(Value::as_bool)) {
                    crate::editor::left::set_folder_open(&ctx, name, open);
                }
            }
            if let Some(add) = state.project.get("add") { add_widgets(&mut app, add).map_err(|e| format!("{}: {e}", state.capture))?; }
        }
Some("theme") => app.left = LeftTab::Theme,
        Some("dashboard") => app.view = View::Dashboard,
        Some("test-mode") => app.left = LeftTab::TestMode,
        Some("versions") => {
            // The versions panel reads the project file: save it here, then open the panel.
            std::fs::create_dir_all(dir).ok();
            app.path = Some(dir.join("versions.fullapp"));
            app.save();
            app.versions.open = true;
        }
        Some("datatypes") => app.left = LeftTab::DataTypes,
        Some("appvalues") => app.left = LeftTab::AppState,
        Some("api") => app.left = LeftTab::ApiCalls,
        Some("firestore") => {
            // The original's test project has no collections.
            app.project.setup().collections.clear();
            app.left = LeftTab::Firestore;
        }
        Some("cloud-functions") => {
            app.project.setup().custom_code.retain(|f| f.category != "Cloud Functions");
            app.schema.cloud_package_open = false;
            app.left = LeftTab::CloudFunctions;
        }
        Some("app-events") => {
            app.project.setup().app_events.clear();
            app.left = LeftTab::AppEvents;
        }
        Some(other) => return Err(format!("{}: unknown panel {other:?}", state.capture)),
        None => {
            app.left = LeftTab::Settings;
            let section = section_index(&state.section).ok_or_else(|| format!("{}: no settings section {:?}", state.capture, state.section))?;
            app.schema.settings_sel = section;
        }
    }
    let size = [state.size[0] as f32, state.size[1] as f32];
    let mut player = Player { ctx, app: crate::studio::window::open(app), size, frame: 0, textures: HashMap::new(), last: None, pointer: None, capture: &state.capture, opened: vec![], modifiers: Modifiers::NONE, screenshot: None };
    player.idle(30)?;
    let explorer = state.panel.as_deref() == Some("explorer");
    if let Some(select) = &state.select {
        if !explorer { return Err(format!("{}: \"select\" needs the explorer", state.capture)); }
        // A click on the Widget Tree row (left of 380, under the tree's head), then the pointer leaves the window as the
        // original's did before each capture.
        let (label, nth) = match select.rsplit_once('#') { Some((l, n)) => (l, n.parse().unwrap_or(0)), None => (select.as_str(), 0) };
        let label = if label == "page" { player.app.page().map(|p| p.name.clone()).unwrap_or_default() } else { label.to_string() };
        player.play(&Step::Click { target: Target::Text { text: format!("x<380,y>600:{label}"), dx: 0.0, dy: 0.0, nth }, count: 1, secondary: false })?;
        player.pointer = None;
        player.run(vec![Event::PointerGone])?;
        player.idle(10)?;
    }
    if let Some(tab) = &state.tab {
        player.app.right = right_tab(tab).ok_or_else(|| format!("{}: unknown tab {tab:?}", state.capture))?;
        player.idle(20)?;
    }
    Ok(player)
}

/// `"project": {"add": "Container"}` (section « Widgets »): the widget added to the open page's first Column as the
/// Widget Tree's « add a child » adds it (the palette's defaults, `FlowApp::add_kind`), then selected as the original's
/// is once added. `["Row", "VerticalDivider"]`: each widget added inside the one before (a widget only a Row, a
/// scrolling parent… accepts). A page element (`"FloatingActionButton"` or `"FAB"`, `"Drawer"`, `"End Drawer"` or
/// `"EndDrawer"`) is turned on for the page as the palette's tile does. A name is the palette tile's (`"DataTable"`,
/// `"Form Validation"`, `"GenUI Chat"`) or the widget's own.
pub fn add_widgets(app: &mut FlowApp, spec: &Value) -> Result<(), String> {
    let labels: Vec<&str> = match spec {
        Value::String(s) => vec![s.as_str()],
        Value::Array(a) => a.iter().filter_map(Value::as_str).collect(),
        _ => return Err("\"add\" is a widget's name or a list of them".into()),
    };
    let root = app.root().ok_or("no page open")?;
    let mut parent = { let mut found = None; root.walk(&mut |n| if found.is_none() && n.kind == crate::core::model::Kind::Column { found = Some(n.id) }); found.unwrap_or(root.id) };
    for label in labels {
        let element = match label { "FAB" => Some("FloatingActionButton"), "EndDrawer" => Some("End Drawer"), l if crate::core::model::PAGE_ELEMENTS.contains(&l) => Some(l), _ => None };
        if let Some(key) = element {
            crate::editor::left::add_page_element(app, key);
            continue;
        }
        let squeeze = |s: &str| s.replace(' ', "").to_lowercase();
        let kind = crate::core::model::PALETTE.iter().flat_map(|c| c.kinds.iter().copied())
            .find(|k| crate::core::model::palette_label(*k) == label || k.label() == label || squeeze(k.label()) == squeeze(label)
                || (label == "Form Validation" && *k == crate::core::model::Kind::Form))
            .ok_or_else(|| format!("no widget {label:?} in the palette"))?;
        let at = app.root().and_then(|r| r.find(parent)).map(|n| n.children.len()).unwrap_or(0);
        let before = app.selected;
        app.selected = None;
        app.add_kind(kind, Some((parent, at)));
        match app.selected {
            Some(id) => parent = id,
            None => { app.selected = before; return Err(format!("{label} refused where it was added")); }
        }
    }
    Ok(())
}

/// `"project"`'s pages as the original's project holds them: `"page_title"` (every app bar's title, « Page Title » for a
/// page made blank), `"folders"` (`[{"name": "pages", "pages": ["HomePage"]}]`, the explorer's folders and the pages
/// they hold) and `"children"` (`{"Column": ["Text"]}`: widgets added, as the palette adds them, to the first widget
/// of that kind on every page).
pub fn prepare_pages(project: &mut crate::core::model::Project, spec: &serde_json::Map<String, Value>) -> Result<(), String> {
    if let Some(title) = spec.get("page_title").and_then(Value::as_str) {
        for page in &mut project.pages { if let Some(bar) = page.app_bar.as_mut() { crate::editor::property::app_bar_title::set_text(bar, title); } }
    }
    // `"page_title_color": "Primary Text"`: the titles' colour, a theme colour by name (mytesta's App Bar › Text Color
    // after the Settings exploration, which every page made since has: 05-text).
    if let Some(color) = spec.get("page_title_color").and_then(Value::as_str) {
        for page in &mut project.pages { if let Some(bar) = page.app_bar.as_mut() { bar.text_color = crate::core::model::ColorRef::theme(color); } }
    }
    if let Some(folders) = spec.get("folders").and_then(Value::as_array) {
        let mut config = crate::editor::code::file_editor::configuration(project);
        for folder in folders {
            let name = folder.get("name").and_then(Value::as_str).ok_or("a folder needs its name")?;
            let mut pages = vec![];
            for page in folder.get("pages").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
                pages.push(project.pages.iter().find(|p| p.name == page).map(|p| p.id).ok_or_else(|| format!("no page {page}"))?);
            }
            config.folders.push(crate::editor::code::file_editor::Folder { name: name.to_string(), pages, ..Default::default() });
        }
        crate::editor::code::file_editor::store(project, &config);
    }
    if let Some(children) = spec.get("children").and_then(Value::as_object) {
        let kinds: Vec<crate::core::model::Kind> = crate::core::model::PALETTE.iter().flat_map(|c| c.kinds.iter().copied()).collect();
        let kind = |label: &str| kinds.iter().copied().find(|k| k.label() == label).ok_or_else(|| format!("no widget {label}"));
        for (parent, added) in children {
            let parent = kind(parent)?;
            for page in &mut project.pages {
                let mut found = None;
                page.root.walk(&mut |n| if found.is_none() && n.kind == parent { found = Some(n.id) });
                let Some(id) = found else { continue };
                for child in added.as_array().into_iter().flatten().filter_map(Value::as_str) {
                    let node = crate::core::model::Node::new(kind(child)?);
                    if let Some(n) = page.root.find_mut(id) { n.children.push(node); }
                }
            }
        }
    }
    Ok(())
}

/// The image and the texts of the last frame.
fn finish(mut player: Player, state: &State, dir: &Path, mut errors: Vec<String>, mut opened: Vec<String>) -> Result<PathBuf, String> {
    player.idle(4)?;
    // What the state's gestures set is kept: saved and opened again, the same project.
    if let Some(changed) = changed_once_saved(&player.app.project) { errors.push(format!("{}: saved and opened again, {changed}", state.capture)); }
    opened.extend(player.opened.drain(..));
    let out = player.last.take().ok_or("nothing drawn")?;
    let found = texts(&out.shapes);
    let jobs = player.ctx.tessellate(out.shapes, out.pixels_per_point);
    let mut img = crate::gate::audit::rasterize(&jobs, &player.textures, state.size[0], state.size[1]).map_err(|e| e.to_string())?;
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

/// What differs in a project saved then opened again (the first values that changed, by their JSON path), or None.
fn changed_once_saved(project: &crate::core::model::Project) -> Option<String> {
    let back = match crate::core::model::project_from_json(&crate::core::model::project_to_json(project)) {
        Ok(back) if back == *project => return None,
        Ok(back) => back,
        Err(e) => return Some(format!("it no longer opens: {e}")),
    };
    fn walk(a: &Value, b: &Value, at: String, out: &mut Vec<String>) {
        if out.len() >= 4 || a == b { return; }
        match (a, b) {
            (Value::Object(x), Value::Object(y)) => {
                for k in x.keys().chain(y.keys().filter(|k| !x.contains_key(*k))) {
                    walk(x.get(k).unwrap_or(&Value::Null), y.get(k).unwrap_or(&Value::Null), format!("{at}/{k}"), out);
                }
            }
            (Value::Array(x), Value::Array(y)) if x.len() == y.len() => {
                for (i, (p, q)) in x.iter().zip(y).enumerate() { walk(p, q, format!("{at}/{i}"), out); }
            }
            _ => out.push(format!("{at}: {a} → {b}")),
        }
    }
    let mut out = vec![];
    walk(&serde_json::to_value(project).unwrap_or_default(), &serde_json::to_value(&back).unwrap_or_default(), String::new(), &mut out);
    Some(if out.is_empty() { "the project changed".into() } else { out.join("; ") })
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
    let here = crate::repo::root().join("golden/settings_parity");
    if here.is_dir() { here } else { crate::repo::root().join("golden/settings_parity") }
}

pub fn run(dir: &Path, only: Option<&str>) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    RENDERING.store(true, std::sync::atomic::Ordering::Relaxed);
    // A web picture, a Lottie or a Rive file is downloaded before the frame is drawn (one pass per state), as the
    // original's capture shows it once loaded (widgets: 41-lottieanimation, 47-mediadisplay, 48-riveanimation).
    if std::env::var_os("FULLAPP_SYNC_MEDIA").is_none() { std::env::set_var("FULLAPP_SYNC_MEDIA", "1"); }
    let states = load(&states_folder())?;
    // The motif matches the capture's name or the states file's (`--only explorer-` : every state of that section).
    let chosen: Vec<&State> = states.iter().filter(|s| only.is_none_or(|o| s.capture.contains(o) || s.file.contains(o))).collect();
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
/// script/parite_settings.py where Pillow is missing).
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
            assert!(s.panel.is_some() || section_index(&s.section).is_some(), "{}: section {:?}", s.capture, s.section);
            assert!(seen.insert(s.capture.clone()), "{} twice", s.capture);
        }
    }

    #[test]
    fn the_resource_panels_states_load() {
        let states = load(&states_folder()).unwrap();
        for (file, panel, count) in [
            ("firestore-01-collections", "firestore", 5),
            ("cloud-functions-01-functions", "cloud-functions", 7),
            ("app-events-01-events", "app-events", 3),
        ] {
            let chosen: Vec<&State> = states.iter().filter(|s| s.file == file).collect();
            assert_eq!(chosen.len(), count, "{file}");
            assert!(chosen.iter().all(|s| s.panel.as_deref() == Some(panel)), "{file}");
        }
    }

    #[test]
    fn the_start_project_is_the_originals_blank_mytesta() {
        let p = start_project("mytesta");
        assert_eq!(p.name, "mytesta");
        assert_eq!(p.pages.len(), 1);
        assert_eq!(p.pages[0].name, "HomePage");
        assert_eq!(p.initial_page, p.pages[0].id);
        assert_eq!(crate::core::model::bundle_id(&p), "com.mycompany.mytesta");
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
        assert_eq!(crate::core::project_setting::routing::OVERRIDE_TRANSITION.raw(&player.app.project).map(String::as_str), Some("true"));
        player.play(&parse_step(&serde_json::json!({"key": "Cmd+Z"})).unwrap()).unwrap();
        assert_ne!(crate::core::project_setting::routing::OVERRIDE_TRANSITION.raw(&player.app.project).map(String::as_str), Some("true"), "Cmd+Z undoes the switch");
        player.play(&parse_step(&serde_json::json!({"key": "Cmd+Shift+Z"})).unwrap()).unwrap();
        assert_eq!(crate::core::project_setting::routing::OVERRIDE_TRANSITION.raw(&player.app.project).map(String::as_str), Some("true"), "Cmd+Shift+Z redoes it");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_window_behind_the_firebase_wizard_is_blurred() {
        // The tool answers the app's screenshot as the window does: the page behind the wizard is drawn blurred
        // (fullapp_ui::backdrop), not veiled.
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

#[cfg(test)]
mod explorer_tests {
    //! The File Explorer & Widget Tree (section « Pages et arbre des widgets »), driven as the parity states drive it.
    use super::*;
    use crate::core::model::Kind;

    const PROJECT: &str = r#"{"pages":["SecondPage"],"page_title":"Page Title","folders":[{"name":"pages","pages":["HomePage"],"open":true}],"open":"HomePage"}"#;

    fn play(steps: &str) -> (Player<'static>, String) {
        let json = format!(r#"{{"capture": "x/explorer-test", "panel": "explorer", "project": {PROJECT}, "steps": {steps}}}"#);
        let state: &'static State = Box::leak(Box::new(parse_state(&serde_json::from_str(&json).unwrap()).unwrap()));
        let dir = std::env::temp_dir().join("fullapp-explorer-tests");
        let mut player = start(state, &dir).unwrap();
        for step in &state.steps { player.play(step).unwrap(); }
        player.idle(4).unwrap();
        let shown: String = texts(player.shapes()).into_iter().map(|(r, t)| format!("{}:{}:{t}\n", r.center().x as i32, r.center().y as i32)).collect();
        (player, shown)
    }
    /// The texts drawn in the explorer card (x < 380, above the Widget Tree).
    fn explorer(player: &Player) -> Vec<String> {
        texts(player.shapes()).into_iter().filter(|(r, _)| r.center().x < 380.0 && r.center().x > 52.0 && r.center().y > 100.0 && r.center().y < 500.0).map(|(_, t)| t).collect()
    }

    #[test]
    fn the_start_project_is_mytesta_with_its_pages_folder_and_page_title() {
        let (player, _) = play("[]");
        let app = &player.app;
        assert_eq!(app.project.pages.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["HomePage", "SecondPage"]);
        assert!(app.project.pages.iter().all(|p| p.app_bar.as_ref().unwrap().title == "Page Title"));
        let config = crate::editor::code::file_editor::configuration(&app.project);
        assert_eq!(config.folders[0].name, "pages");
        assert_eq!(config.folders[0].pages, vec![app.project.pages[0].id]);
        assert_eq!(app.editing, crate::studio::Editing::Page(app.project.pages[0].id));
        let shown = explorer(&player);
        for row in ["pages", "HomePage", "SecondPage", "Flutter", "Android", "iOS"] { assert!(shown.iter().any(|t| t == row), "{row}: {shown:?}"); }
    }

    #[test]
    fn add_puts_widgets_in_the_open_pages_column_and_selects_the_last() {
        use crate::core::model::Kind;
        let json = r#"{"capture": "x/add-test", "panel": "explorer", "project": {"pages":["SecondPage"],"open":"SecondPage","add":["Row","VerticalDivider"]}}"#;
        let state: &'static State = Box::leak(Box::new(parse_state(&serde_json::from_str(json).unwrap()).unwrap()));
        let player = start(state, &std::env::temp_dir().join("fullapp-add-tests")).unwrap();
        let page = &player.app.project.pages[1];
        // A blank page's root is its Column.
        let column = &page.root;
        assert_eq!(column.kind, Kind::Column);
        assert_eq!(column.children.iter().map(|c| c.kind).collect::<Vec<_>>(), [Kind::Row]);
        assert_eq!(column.children[0].children.iter().map(|c| c.kind).collect::<Vec<_>>(), [Kind::VerticalDivider]);
        assert_eq!(player.app.selected, Some(column.children[0].children[0].id));
        let mut elsewhere = 0;
        player.app.project.pages[0].root.walk(&mut |n| elsewhere += usize::from(matches!(n.kind, Kind::Row | Kind::VerticalDivider)));
        assert_eq!(elsewhere, 0, "only the open page gets the widget");
        // A page element is turned on for the page; a name the palette lacks is an error.
        let mut app = player.app;
        add_widgets(&mut app, &serde_json::json!("FAB")).unwrap();
        assert!(app.page().unwrap().fab.is_some());
        assert!(add_widgets(&mut app, &serde_json::json!("Nope")).is_err());
        assert!(add_widgets(&mut app, &serde_json::json!("Form Validation")).is_ok());
    }

    #[test]
    fn prepare_pages_adds_folders_titles_and_children() {
        let mut project = start_project("mytesta");
        project.pages.push(crate::core::model::page_from_template("Blank", "SecondPage"));
        let spec: serde_json::Map<String, Value> = serde_json::from_str(r#"{"page_title": "T", "folders": [{"name": "f", "pages": ["SecondPage"]}], "children": {"Column": ["Text", "Button"]}}"#).unwrap();
        prepare_pages(&mut project, &spec).unwrap();
        assert!(project.pages.iter().all(|p| p.app_bar.as_ref().unwrap().title == "T"));
        assert_eq!(crate::editor::code::file_editor::configuration(&project).folders[0].pages, vec![project.pages[1].id]);
        assert!(project.pages.iter().all(|p| p.root.children.iter().map(|c| c.kind).collect::<Vec<_>>() == [Kind::Text, Kind::Button]));
        let bad: serde_json::Map<String, Value> = serde_json::from_str(r#"{"folders": [{"name": "f", "pages": ["Nope"]}]}"#).unwrap();
        assert!(prepare_pages(&mut project, &bad).is_err());
    }

    #[test]
    fn the_explorer_search_ignores_case_and_leaves_the_native_folders_folded() {
        let (player, _) = play(r#"[{"click_at": [210, 119]}, {"type": "second"}]"#);
        let shown = explorer(&player);
        assert!(shown.contains(&"SecondPage".to_string()) && !shown.contains(&"HomePage".to_string()), "{shown:?}");
        let (player, _) = play(r#"[{"click_at": [210, 119]}, {"type": "dart"}]"#);
        let shown = explorer(&player);
        assert!(shown.contains(&"Flutter".to_string()) && !shown.contains(&"main.dart".to_string()), "{shown:?}");
        let (player, _) = play(r#"[{"click_at": [210, 119]}, {"type": "zzz"}]"#);
        let shown: Vec<_> = explorer(&player).into_iter().filter(|t| !t.chars().all(|c| c.is_ascii_digit()) && t != "zzz").collect();
        assert!(["Flutter", "Android", "iOS"].iter().all(|g| shown.contains(&g.to_string())));
        assert!(!shown.contains(&"pages".to_string()), "{shown:?}");
    }

    #[test]
    fn escape_clears_the_explorer_search_and_the_cross_keeps_the_focus() {
        let (player, _) = play(r#"[{"click_at": [210, 119]}, {"type": "second"}, {"key": "Escape"}]"#);
        assert!(player.app.left_panel.tree_query.is_empty());
        assert!(!player.ctx.memory(|m| m.has_focus(egui::Id::new("explorer_search"))));
        let (player, _) = play(r#"[{"click_at": [210, 119]}, {"type": "second"}, {"click_at": [338, 119]}]"#);
        assert!(player.app.left_panel.tree_query.is_empty());
        assert!(player.ctx.memory(|m| m.has_focus(egui::Id::new("explorer_search"))));
    }

    #[test]
    fn folders_fold_and_files_open_hiding_the_widget_tree() {
        let (player, _) = play(r#"[{"click": "x<380:pages"}]"#);
        assert!(!explorer(&player).contains(&"HomePage".to_string()));
        let (player, shown) = play(r#"[{"click": "Flutter"}, {"click": "x<380:main.dart"}]"#);
        assert_eq!(player.app.file_editor.path.as_deref(), Some(crate::editor::code::file_editor::MAIN));
        assert!(!shown.contains(":Widget Tree\n"), "the Widget Tree hides while a file is open");
        let (player, shown) = play(r#"[{"click": "Flutter"}, {"click": "x<380:main.dart"}, {"click": "x<380,y>45:HomePage"}]"#);
        assert!(player.app.file_editor.path.is_none());
        assert!(shown.contains(":Widget Tree\n"));
    }

    #[test]
    fn scopes_follow_their_tabs_and_alt_shortcuts() {
        let (player, _) = play(r#"[{"click_at": [205, 75]}]"#);
        let shown = explorer(&player);
        assert!(shown.contains(&"Flutter".to_string()) && !shown.contains(&"pages".to_string()));
        let (player, _) = play(r#"[{"key": "Alt+2"}]"#);
        assert_eq!(player.ctx.data_mut(|d| d.get_temp::<usize>(egui::Id::new("file_explorer_scope"))), Some(1));
        assert!(!explorer(&player).contains(&"Flutter".to_string()));
        let (_, shown) = play(r#"[{"click_at": [165, 75]}, {"hover_at": [307, 75]}]"#);
        assert!(shown.contains(":View All Components\n"), "{shown}");
    }

    #[test]
    fn pins_put_a_page_on_top() {
        let (player, _) = play(r#"[{"hover": "x<380,y>190:SecondPage"}, {"click_at": [355, 208]}]"#);
        let pinned = player.ctx.data_mut(|d| d.get_persisted::<Vec<(String, u64)>>(egui::Id::new("explorer_pinned")).unwrap_or_default());
        assert_eq!(pinned, vec![("page".to_string(), player.app.project.pages[1].id)]);
    }

    #[test]
    fn the_tree_lists_the_body_before_the_app_bar_and_selects_one_row_at_a_time() {
        let (player, shown) = play("[]");
        let y = |name: &str| shown.lines().filter(|l| l.ends_with(&format!(":{name}"))).filter_map(|l| { let mut p = l.split(':'); let x: i32 = p.next()?.parse().ok()?; let y: i32 = p.next()?.parse().ok()?; (x < 380 && y > 600).then_some(y) }).min();
        assert!(y("Column").unwrap() < y("AppBar").unwrap(), "{shown}");
        assert!(player.app.selected.is_none());
        let (player, _) = play(r#"[{"click": "x<380,y>600:Column"}]"#);
        assert_eq!(player.app.selected, Some(player.app.project.pages[0].root.id));
        let (player, _) = play(r#"[{"click": "x<380,y>600:AppBar"}]"#);
        let page = player.app.project.pages[0].id;
        assert_eq!(crate::editor::property::page_element(&player.ctx, page).as_deref(), Some("AppBar"));
        assert_eq!(player.ctx.data_mut(|d| d.get_temp::<bool>(egui::Id::new(("tree_app_bar_title", page)))), Some(false));
        let (player, shown) = play(r#"[{"click": "x<380,y>700:Text"}]"#);
        let page = player.app.project.pages[0].id;
        assert_eq!(player.ctx.data_mut(|d| d.get_temp::<bool>(egui::Id::new(("tree_app_bar_title", page)))), Some(true), "{shown}");
    }

    #[test]
    fn collapsed_view_folds_the_app_bar_and_names_the_view_shown() {
        let (_, shown) = play(r#"[{"hover_at": [343, 539]}]"#);
        assert!(shown.contains(":Expanded View\n"));
        let (player, shown) = play(r#"[{"click_at": [343, 539]}, {"hover_at": [1150, 300]}, {"hover_at": [343, 539]}]"#);
        assert!(shown.contains(":Collapsed View\n"));
        assert!(!shown.lines().any(|l| l.ends_with(":Text") && l.split(':').nth(1).and_then(|y| y.parse::<i32>().ok()).is_some_and(|y| y > 600)), "the AppBar's Text is folded");
        assert!(tree_collapsed_view_of(&player));
        let (player, _) = play(r#"[{"click_at": [343, 539]}, {"click_at": [343, 539]}]"#);
        assert!(!tree_collapsed_view_of(&player));
    }
    fn tree_collapsed_view_of(player: &Player) -> bool { crate::editor::left::tree_collapsed_view(&player.ctx) }

    #[test]
    fn the_tree_search_finds_widgets_and_says_when_none_match() {
        let (_, shown) = play(r#"[{"click_at": [210, 582]}, {"type": "COL"}]"#);
        assert!(shown.contains(":Column\n") && !shown.contains(":AppBar\n"));
        let (_, shown) = play(r#"[{"click_at": [210, 582]}, {"type": "zzz"}]"#);
        assert!(shown.contains(":No Results\n") && shown.contains("No match for this widget name or"));
        let (player, _) = play(r#"[{"click_at": [210, 582]}, {"type": "col"}, {"key": "Escape"}]"#);
        assert_eq!(player.ctx.data_mut(|d| d.get_temp::<String>(egui::Id::new("widget_tree_query"))).as_deref(), Some(""));
    }

    #[test]
    fn add_a_child_opens_the_palette_and_a_click_adds_the_widget() {
        let (player, shown) = play(r#"[{"click_at": [331, 658]}]"#);
        let column = player.app.project.pages[0].root.id;
        // The panel stays on the page; the row it adds to is lit, not selected (31-slidablelisttile/00).
        assert_eq!(player.app.selected, None);
        assert_eq!(player.ctx.data_mut(|d| d.get_temp::<u64>(egui::Id::new("tree_add_popover"))), Some(column));
        assert!(shown.contains(":FREQUENTLY USED ELEMENTS") || shown.contains("Search widget..."), "{shown}");
        let (player, _) = play(r#"[{"click_at": [331, 658]}, {"click": "x>364,y>560,y<700:Text"}]"#);
        let root = &player.app.project.pages[0].root;
        assert_eq!(root.children.iter().map(|c| c.kind).collect::<Vec<_>>(), [Kind::Text]);
        assert_eq!(player.app.selected, Some(root.children[0].id));
        assert!(player.ctx.data_mut(|d| d.get_temp::<u64>(egui::Id::new("tree_add_popover"))).is_none(), "the palette closes");
    }

    #[test]
    fn separate_views_have_their_rail_icons_and_tab_shortcuts() {
        let (player, shown) = play(r#"[{"click_at": [307, 539]}, {"hover_at": [26, 142]}]"#);
        assert!(crate::editor::left::explorer_separated(&player.ctx));
        assert!(shown.contains(":Widget Tree (Tab+3)\n"), "{shown}");
        let (_, shown) = play(r#"[{"click_at": [307, 539]}, {"click_at": [26, 105]}]"#);
        assert!(shown.contains(":Flutter\n") && !shown.contains(":Search for widget...\n"));
        let (player, _) = play(r#"[{"click_at": [307, 539]}, {"click_at": [307, 75]}]"#);
        assert!(!crate::editor::left::explorer_separated(&player.ctx));
    }

    #[test]
    fn view_all_pages_opens_in_the_canvas_place_and_escape_closes_it() {
        let (player, shown) = play(r#"[{"click_at": [125, 75]}, {"click_at": [307, 75]}]"#);
        assert!(player.app.page_overview.open && !player.app.page_overview.components);
        assert!(shown.contains(":New page\n") && shown.contains(":Open\n") && shown.contains(":HomePage\n"));
        assert!(player.ctx.memory(|m| m.has_focus(egui::Id::new(crate::editor::canvas::page_overview::SEARCH_ID))));
        let (_, shown) = play(r#"[{"click_at": [125, 75]}, {"click_at": [307, 75]}, {"type": "zzz"}]"#);
        assert!(shown.contains(":No pages match your search\n"));
        let (player, _) = play(r#"[{"click_at": [125, 75]}, {"click_at": [307, 75]}, {"type": "sec"}, {"key": "Enter"}]"#);
        assert!(!player.app.page_overview.open);
        assert_eq!(player.app.editing, crate::studio::Editing::Page(player.app.project.pages[1].id));
        let (player, _) = play(r#"[{"click_at": [125, 75]}, {"click_at": [307, 75]}, {"key": "Escape"}]"#);
        assert!(!player.app.page_overview.open);
        let (player, shown) = play(r#"[{"click_at": [165, 75]}, {"click_at": [307, 75]}]"#);
        assert!(player.app.page_overview.components && shown.contains(":No components yet\n"));
    }
}

#[cfg(test)]
mod glyph_sheet {
    /// `GLYPHS=family:e900:ea00 OUT=sheet.png cargo test glyph_sheet -- --ignored`: a sheet of a font's glyphs with their
    /// code points, to find the original's icon among them.
    #[test]
    #[ignore]
    fn glyph_sheet() {
        let spec = std::env::var("GLYPHS").unwrap_or_else(|_| "flutterflow-icons:e900:ea00".into());
        let out = std::env::var("OUT").unwrap_or_else(|_| "/tmp/glyphs.png".into());
        let parts: Vec<&str> = spec.split(':').collect();
        let (family, from, to) = (parts[0].to_string(), u32::from_str_radix(parts[1], 16).unwrap(), u32::from_str_radix(parts[2], 16).unwrap());
        let ctx = egui::Context::default();
        let _app = crate::studio::FlowApp::for_test_sample(&ctx);
        let cols = 16u32;
        let rows = (to - from).div_ceil(cols);
        let size = [cols as f32 * 70.0, rows as f32 * 56.0];
        let mut textures = std::collections::HashMap::new();
        let mut last = None;
        for _ in 0..3 {
            let out = ctx.run(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(size[0], size[1]))), ..Default::default() }, |ctx| {
                egui::CentralPanel::default().frame(egui::Frame::new().fill(egui::Color32::from_rgb(0x16, 0x18, 0x1B))).show(ctx, |ui| {
                    for (i, c) in (from..to).enumerate() {
                        let (x, y) = ((i as u32 % cols) as f32 * 70.0, (i as u32 / cols) as f32 * 56.0);
                        let Some(ch) = char::from_u32(c) else { continue };
                        ui.painter().text(egui::pos2(x + 35.0, y + 20.0), egui::Align2::CENTER_CENTER, ch, egui::FontId::new(24.0, egui::FontFamily::Name(family.clone().into())), egui::Color32::WHITE);
                        ui.painter().text(egui::pos2(x + 35.0, y + 46.0), egui::Align2::CENTER_CENTER, format!("{c:x}"), egui::FontId::proportional(11.0), egui::Color32::GRAY);
                    }
                });
            });
            for (id, delta) in &out.textures_delta.set {
                let egui::ImageData::Color(src) = &delta.image;
                if let Some([x, y]) = delta.pos {
                    let dst: &mut egui::ColorImage = textures.get_mut(id).unwrap();
                    for row in 0..src.size[1] { let start = (y + row) * dst.size[0] + x; dst.pixels[start..start + src.size[0]].copy_from_slice(&src.pixels[row * src.size[0]..(row + 1) * src.size[0]]); }
                } else { textures.insert(*id, (**src).clone()); }
            }
            last = Some(out);
        }
        let out_frame = last.unwrap();
        let jobs = ctx.tessellate(out_frame.shapes, out_frame.pixels_per_point);
        crate::gate::audit::rasterize(&jobs, &textures, size[0] as u32, size[1] as u32).unwrap().save(&out).unwrap();
    }
}

#[cfg(test)]
mod app_bar_panel_tests {
    //! The AppBar's panel (section « Propriétés des widgets », 04-appbar), driven as its parity states drive it.
    use super::*;

    const PROJECT: &str = r#"{"pages":["SecondPage"],"page_title":"Page Title","folders":[{"name":"pages","pages":["HomePage"],"open":false}],"open":"SecondPage"}"#;

    fn play(tab: &str, steps: &str) -> (Player<'static>, Vec<String>) {
        let json = format!(r#"{{"capture": "x/app-bar-test", "panel": "explorer", "select": "AppBar", "tab": "{tab}", "project": {PROJECT}, "steps": {steps}}}"#);
        let state: &'static State = Box::leak(Box::new(parse_state(&serde_json::from_str(&json).unwrap()).unwrap()));
        let dir = std::env::temp_dir().join("fullapp-app-bar-tests");
        let mut player = start(state, &dir).unwrap();
        for step in &state.steps { player.play(step).unwrap(); }
        player.idle(4).unwrap();
        let shown = texts(player.shapes()).into_iter().filter(|(r, _)| r.center().x > 1280.0).map(|(_, t)| t).collect();
        (player, shown)
    }

    fn bar(player: &Player) -> crate::core::model::AppBar { player.app.project.pages[1].app_bar.clone().unwrap() }

    #[test]
    fn the_app_bar_has_the_panel_of_a_widget_with_its_sections() {
        let (player, shown) = play("Properties", "[]");
        for text in ["AppBar", "Search properties...", "Visibility", "Conditional", "Background Color", "Primary", "Elevation", "2.0",
            "Show Default Button", "AppBar Behavior", "Collapsible (SliverAppBar)", "Layout Properties", "AppBar Height", "Toolbar Height",
            "Add Bottom Section", "Title Properties", "Center Title", "Use Flexible Space"] {
            assert!(shown.iter().any(|t| t == text), "missing {text:?} in {shown:?}");
        }
        // Title and Text Color are the title Text's (its own panel), not the bar's; Visibility has no Opacity.
        for text in ["Title", "Text Color", "Opacity", "Responsive", "Default Button Color", "Pinned", "Bottom Height"] {
            assert!(!shown.iter().any(|t| t == text), "{text:?} shown: {shown:?}");
        }
        assert!(crate::editor::property::app_bar::selected(&player.app, &player.ctx));
        assert_eq!(crate::editor::property::app_bar::tabs().iter().map(|t| t.2).collect::<Vec<_>>(), ["Properties", "Actions", "Animations"]);
    }

    #[test]
    fn switches_reveal_their_fields_and_are_saved() {
        let (player, shown) = play("Properties", r#"[{"click": "x>1280:Show Default Button", "dx": 197}]"#);
        assert!(bar(&player).back_button);
        assert!(shown.iter().any(|t| t == "Default Button Color") && shown.iter().any(|t| t == "Unset"), "{shown:?}");
        let (player, shown) = play("Properties", r#"[{"click": "x>1280:Collapsible (SliverAppBar)", "dx": 181}]"#);
        assert!(bar(&player).options.collapsible);
        for text in ["Pinned", "Floating", "Expanded Height", "Collapsed Height", "Toolbar Height"] { assert!(shown.iter().any(|t| t == text), "{text}: {shown:?}"); }
        assert!(!shown.iter().any(|t| t == "AppBar Height"));
        let (player, shown) = play("Properties", r#"[{"click": "x>1280:Add Bottom Section", "dx": 199}]"#);
        assert_eq!(bar(&player).options.bottom_height, Some(crate::editor::property::app_bar::BOTTOM_HEIGHT));
        assert!(shown.iter().any(|t| t == "Bottom Height") && shown.iter().any(|t| t == "70.0"), "{shown:?}");
        let (player, _) = play("Properties", r#"[{"click": "x>1280:Center Title", "dx": 224}]"#);
        assert!(bar(&player).center_title);
        let (player, shown) = play("Properties", r#"[{"click": "x>1280:Use Flexible Space", "dx": 202}]"#);
        assert!(bar(&player).options.flexible_space);
        assert!(shown.iter().any(|t| t == "Title\nPadding" || t == "Title Padding" || t == "Title"), "{shown:?}");
        let (player, _) = play("Properties", r#"[{"scroll": -2000, "at": [1440, 600]}, {"click": "x>1280:AppBar Height", "dx": 219}]"#);
        assert!(crate::editor::property::app_bar::in_percent(&bar(&player), "appbar"));
    }

    #[test]
    fn add_background_widget_adds_the_background_and_its_image_and_stays_on() {
        let (player, shown) = play("Properties", r#"[{"scroll": -2000, "at": [1440, 600]}, {"click": "x>1280:Add Background Widget", "dx": 186}]"#);
        let background = bar(&player).options.background.expect("added");
        assert_eq!(background.name, "AppBar Background");
        assert_eq!(background.children[0].kind, crate::core::model::Kind::Image);
        assert!(shown.iter().any(|t| t == "Edit in UI Builder"), "{shown:?}");
        let tree: Vec<String> = texts(player.shapes()).into_iter().filter(|(r, _)| r.center().x < 380.0 && r.center().y > 600.0).map(|(_, t)| t).collect();
        assert!(tree.iter().any(|t| t == "AppBar Background") && tree.iter().any(|t| t == "Image"), "{tree:?}");
        // The switch stays on: a second click leaves the background.
        let (player, _) = play("Properties", r#"[{"scroll": -2000, "at": [1440, 600]}, {"click": "x>1280:Add Background Widget", "dx": 186}, {"click": "x>1280:Add Background Widget", "dx": 186}]"#);
        assert!(bar(&player).options.background.is_some());
    }

    #[test]
    fn the_tabs_show_action_blocks_and_no_animations() {
        let (_, shown) = play("Actions", "[]");
        assert!(shown.iter().any(|t| t == "Action Blocks") && shown.iter().any(|t| t == "No Action Blocks"), "{shown:?}");
        assert!(!shown.iter().any(|t| t == "On Tap" || t == "On Page Load"), "{shown:?}");
        let (_, shown) = play("Animations", "[]");
        assert!(shown.iter().any(|t| t == "Animations not allowed for AppBar"), "{shown:?}");
    }

    #[test]
    fn the_name_field_renames_the_bar_in_the_tree() {
        let (player, _) = play("Properties", r#"[{"click": "x>1280,y>80,y<120:AppBar", "dx": 60}, {"key": "Cmd+A"}, {"type": "TopBar"}, {"key": "Enter"}]"#);
        assert_eq!(crate::editor::property::app_bar::name(&bar(&player)), "TopBar");
        assert!(texts(player.shapes()).iter().any(|(r, t)| r.center().x < 380.0 && t == "TopBar"));
    }
}

/// Plays the state `json` (its gestures included) for the tests of other modules: the app as it is left, the texts
/// drawn.
#[cfg(test)]
pub(crate) fn play_json(json: &str) -> (Box<dyn crate::studio::window::Window>, Vec<(egui::Rect, String)>) {
    let state: &'static State = Box::leak(Box::new(parse_state(&serde_json::from_str(json).unwrap()).unwrap()));
    let dir = std::env::temp_dir().join("fullapp-play-json");
    let mut player = start(state, &dir).unwrap();
    for step in &state.steps { player.play(step).unwrap(); }
    player.idle(4).unwrap();
    let shown = texts(player.shapes());
    (player.app, shown)
}

#[cfg(test)]
mod common_props_tests {
    //! The panel on the right of a widget (section « Propriétés des widgets »): the head, the tabs and the sections every
    //! widget shares (Visibility, Padding, Alignment, Value Key), driven as the parity states drive them.
    use super::*;
    use crate::core::model::Kind;

    const PROJECT: &str = r#"{"pages":["SecondPage"],"page_title":"Page Title","folders":[{"name":"pages","pages":["HomePage"],"open":false}],"open":"SecondPage"}"#;

    fn play(select: &str, steps: &str) -> (Player<'static>, Vec<(egui::Rect, String)>) {
        let json = format!(r#"{{"capture": "x/common-props-test", "panel": "explorer", "select": "{select}", "project": {PROJECT}, "steps": {steps}}}"#);
        let state: &'static State = Box::leak(Box::new(parse_state(&serde_json::from_str(&json).unwrap()).unwrap()));
        let dir = std::env::temp_dir().join("fullapp-common-props-tests");
        let mut player = start(state, &dir).unwrap();
        for step in &state.steps { player.play(step).unwrap(); }
        player.idle(4).unwrap();
        let shown = texts(player.shapes()).into_iter().filter(|(r, _)| r.center().x > 1240.0).collect();
        (player, shown)
    }
    fn column(player: &Player) -> crate::core::model::Node {
        let page = player.app.project.pages.iter().find(|p| p.name == "SecondPage").unwrap();
        let mut found = None;
        page.root.walk(&mut |n| if found.is_none() && n.kind == Kind::Column { found = Some(n.clone()) });
        found.unwrap()
    }
    fn has(shown: &[(egui::Rect, String)], text: &str) -> bool { shown.iter().any(|(_, t)| t == text) }

    #[test]
    fn select_and_tab_need_the_editor_and_name_a_known_tab() {
        let s = parse_state(&serde_json::json!({"capture": "x/y", "panel": "explorer", "select": "Column", "tab": "Documentation & Accessibility"})).unwrap();
        assert_eq!(s.select.as_deref(), Some("Column"));
        assert_eq!(right_tab(s.tab.as_deref().unwrap()), Some(crate::studio::RightTab::Documentation));
        assert_eq!(right_tab("Generate Dynamic Children"), Some(crate::studio::RightTab::DynamicChildren));
        assert!(right_tab("Nope").is_none());
        // Every proprietes state names a tab the panel has.
        for state in load(&states_folder()).unwrap().iter().filter(|s| s.file.starts_with("proprietes-")) {
            if let Some(tab) = &state.tab { assert!(right_tab(tab).is_some(), "{}", state.capture); }
            assert!(state.panel.is_some(), "{}", state.capture);
        }
    }

    #[test]
    fn a_widget_head_shows_its_kind_name_tabs_and_search() {
        let (player, shown) = play("Column", "[]");
        assert!(player.app.selected.is_some());
        for text in ["Column", "Search properties...", "Visibility", "Conditional", "Responsive", "Opacity", "Padding", "Alignment", "Value Key"] {
            assert!(has(&shown, text), "{text}: {shown:?}");
        }
        // The tab bar: Properties, Actions, Backend Query, Generate Dynamic Children, Animations, Documentation & Accessibility.
        let tabs: Vec<_> = crate::editor::property::inspector::tabs(&player.app).into_iter().map(|(_, _, tip)| tip).collect();
        assert_eq!(tabs, ["Properties", "Actions", "Backend Query", "Generate Dynamic Children", "Animations", "Documentation & Accessibility"]);
    }

    #[test]
    fn the_title_tooltip_gives_the_widgets_id() {
        let (player, shown) = play("Column", r#"[{"hover": "x>1290,y<80:Column"}]"#);
        let id = format!("ID: Column_{}", crate::export::project_yaml::key(column(&player).id));
        assert!(has(&shown, &id), "{id}: {shown:?}");
    }

    #[test]
    fn conditional_on_keeps_an_unset_condition_and_the_tree_eye_off_clears_it() {
        let (mut player, shown) = play("Column", r#"[{"click": "x>1290:Conditional"}]"#);
        assert!(has(&shown, "Unset") && has(&shown, "Show in UI Builder"), "{shown:?}");
        let n = column(&player);
        assert!(n.props.spec.contains_key("conditional_visibility") && n.props.show_in_builder);
        player.play(&parse_step(&serde_json::json!({"click": "x>1290:Conditional"})).unwrap()).unwrap();
        player.idle(4).unwrap();
        assert!(!column(&player).props.spec.contains_key("conditional_visibility"));
    }

    #[test]
    fn responsive_buttons_switch_a_size_off_and_their_tooltips_say_the_range() {
        let (player, _) = play("Column", r#"[{"click_at": [1437, 291]}]"#);
        let v = column(&player).props.responsive_visibility;
        assert!(!v.mobile && v.tablet && v.tablet_landscape && v.desktop, "{v:?}");
        let b = crate::export::responsive::Breakpoints::default();
        assert_eq!(crate::export::responsive::tip(0, b), "Visibility on phone\n\n[screen width smaller than 479.0px]");
        assert_eq!(crate::export::responsive::tip(3, b), "Visible on large screens (desktop/laptop)\n\n[screen width greater than 991.0px]");
    }

    #[test]
    fn uniform_padding_sets_every_side_and_reset_clears_them() {
        let (mut player, shown) = play("Column", r#"[{"click_at": [1361, 480]}, {"click_at": [1520, 512]}, {"type": "16"}, {"key": "Enter"}]"#);
        assert_eq!(column(&player).props.padding, [16.0; 4], "{shown:?}");
        // Back to Independent: the four sides show the value.
        player.play(&parse_step(&serde_json::json!({"click_at": [1321, 480]})).unwrap()).unwrap();
        player.idle(4).unwrap();
        let shown: Vec<_> = texts(player.shapes()).into_iter().filter(|(r, t)| r.center().x > 1290.0 && t == "16.0").collect();
        assert_eq!(shown.len(), 4, "{shown:?}");
        player.play(&parse_step(&serde_json::json!({"click_at": [1561, 480]})).unwrap()).unwrap();
        player.idle(4).unwrap();
        assert_eq!(column(&player).props.padding, [0.0; 4]);
    }

    #[test]
    fn an_alignment_point_sets_x_and_y_and_reset_unsets_them() {
        let (mut player, _) = play("Column", r#"[{"click_at": [1500, 764]}]"#);
        assert_eq!(crate::editor::property::common_props::align_self(&column(&player).props), Some((-1.0, -1.0)));
        assert_eq!(crate::render::align_self(&column(&player)), Some((-1.0, -1.0)));
        player.play(&parse_step(&serde_json::json!({"click_at": [1565, 734]})).unwrap()).unwrap();
        player.idle(4).unwrap();
        assert_eq!(crate::editor::property::common_props::align_self(&column(&player).props), None);
        // The centre point is a set alignment of its own (0, 0), not an unset one.
        let mut p = column(&player).props;
        crate::editor::property::common_props::set_align_self(&mut p, Some((0.0, 0.0)));
        assert_eq!(crate::editor::property::common_props::align_self(&p), Some((0.0, 0.0)));
    }

    #[test]
    fn the_value_key_is_kept_with_the_widget() {
        let (mut player, shown) = play("Column", r#"[{"click": "x>1290:Value Key"}]"#);
        assert!(has(&shown, "Unset"), "{shown:?}");
        player.play(&parse_step(&serde_json::json!({"click": "x>1290:Unset"})).unwrap()).unwrap();
        player.play(&parse_step(&serde_json::json!({"type": "myKey"})).unwrap()).unwrap();
        player.idle(4).unwrap();
        assert_eq!(column(&player).inspector.testing_key, "myKey");
    }
}


#[cfg(test)]
mod theme_tests {
    //! The Theme panel (section « Theme »), driven as its parity states drive it (15-theme).
    use super::*;

    fn play(capture: &str) -> (Player<'static>, PathBuf) {
        let states = load(&states_folder()).unwrap();
        let state: &'static State = Box::leak(Box::new(states.into_iter().find(|s| s.capture == capture).expect(capture)));
        let dir = std::env::temp_dir().join("fullapp-theme-tests");
        let mut player = start(state, &dir).unwrap();
        for step in &state.steps { player.play(step).unwrap(); }
        player.idle(4).unwrap();
        (player, dir)
    }

    #[test]
    fn the_start_menu_lists_the_three_sources() {
        let (player, dir) = play("15-theme/01-start-from-b-after");
        let shown: Vec<String> = texts(player.shapes()).into_iter().map(|(_, t)| t).collect();
        for label in ["Explore theme presets", "Import from Coolors", "Extract from image"] {
            assert!(shown.iter().any(|t| t == label), "{label} missing: {shown:?}");
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_plus_adds_the_originals_custom_colour() {
        let (player, dir) = play("15-theme/02-colors-plus-b-after");
        let color = player.app.project.theme.colors.last().unwrap();
        assert_eq!(color.name, "Custom Color 1");
        assert_eq!(color.light, [0x85, 0x2C, 0xB0, 0xFF]);
        assert_eq!(player.app.project.theme.colors.len(), 17);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn undo_removes_the_added_colour_and_its_row() {
        let (player, dir) = play("15-theme/05-history-after-undo");
        assert_eq!(player.app.project.theme.colors.len(), 16);
        assert!(player.app.project.theme.colors.iter().all(|c| c.name != "Custom Color 1"));
        let shown: Vec<String> = texts(player.shapes()).into_iter().map(|(_, t)| t).collect();
        assert!(!shown.iter().any(|t| t == "Custom Color 1"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn every_theme_state_renders() {
        let states = load(&states_folder()).unwrap();
        let dir = std::env::temp_dir().join("fullapp-theme-render-tests");
        for state in states.iter().filter(|s| s.capture.starts_with("15-theme/")) {
            render(state, &dir).unwrap_or_else(|e| panic!("{}: {e}", state.capture));
        }
        let _ = std::fs::remove_dir_all(dir);
    }
}
