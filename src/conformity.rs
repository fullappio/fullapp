//! The conformity inventory of the local marketplace: every widget type, widget property, trigger, action and value
//! source the templates' archives hold, how many templates and occurrences use it, and for each whether FullApp
//! (a) reads it at the import, (b) draws it on the canvas and in the preview, (c) shows it in the properties panel
//! (or the Actions panel), and (d) exports it in the Flutter code.
//!
//! The states are measured, not declared: one occurrence of each property (each trigger, action and source) is
//! changed in its archive — its value perturbed (a number moved, a flag flipped, a colour or a text changed), else
//! the value removed — and the template imported again as « Clone for Free » does. The property is read when the
//! project differs; drawn when the canvas (the preview) of its page draws differently; shown when the panel of its
//! widget does; exported when the code of its page or component does. Each comparison is first made between two
//! imports of the unchanged archive: what differs between them (an animation, a time) can't be told and says so.
//!
//! A property is measured where its value isn't the one most templates give it (often FlutterFlow's default, which
//! changes nothing), changed to another value the templates give it, then perturbed, then removed; one that isn't read
//! there is measured again in up to two other templates. A source is measured in up to three of the places it is used
//! (a padding, a text, an action's value). The canvas and the preview are compared with the pictures they draw (the
//! texts and layers FullApp rasterizes into textures), not only their shapes.
//!
//! `fullapp --conformity <marketplace-local | folder of zips> [--only <id>,…] [--jobs <n>] [--json <report.json>]
//!  [--markdown <file.md>] [--no-ui] [--limit <n>]`
//!
//! `--no-ui` leaves out (b) and (c) (no frames drawn); `--limit <n>` measures the first n properties only.

use crate::model::{Kind, Node, Project};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use crate::marketplace_bench::Source;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// What a measure found for one state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum State {
    /// The change shows.
    Yes,
    /// It doesn't.
    No,
    /// The unchanged archive itself gives two different results (an animation, a time): nothing can be told.
    Unstable,
    /// Not measured (the property isn't read, a component's widget has no preview, `--no-ui`).
    Na,
}

impl State {
    fn mark(self) -> &'static str {
        match self { State::Yes => "✓", State::No => "✗", State::Unstable => "~", State::Na => "·" }
    }
}

/// One line of the inventory.
#[derive(Clone, Debug, serde::Serialize)]
pub struct Row {
    /// "widget", "property", "trigger", "action" or "source".
    pub family: &'static str,
    pub name: String,
    pub templates: usize,
    pub occurrences: usize,
    pub read: State,
    pub canvas: State,
    pub preview: State,
    pub panel: State,
    pub export: State,
    /// How it was measured, or why not (the mutation, the template).
    pub note: String,
}

/// An occurrence of something of the archives: the file it is in, the path to it there, the widget's key.
#[derive(Clone, Debug)]
struct Site {
    template: Source,
    /// Files in the template (the smallest template is measured).
    size: usize,
    file: String,
    /// Where the thing to change is in the file's JSON ("props.text.textValue"; "" for the whole file).
    path: Vec<String>,
    /// The widget the file is (or holds the action of), by its key.
    key: String,
}

#[derive(Default)]
struct Tally {
    templates: BTreeSet<String>,
    occurrences: usize,
    site: Option<Site>,
    /// The values it is given (a property's) or the places it is used in (a source's), with how many times.
    values: BTreeMap<String, usize>,
    /// The smallest template's site for each of those values.
    by_value: BTreeMap<String, Site>,
}

/// The distinct values kept for a row (the others are counted with the first ones).
const VALUES_KEPT: usize = 24;

impl Tally {
    fn add(&mut self, template: &str, site: Site, value: Option<String>) {
        self.templates.insert(template.to_string());
        self.occurrences += 1;
        if let Some(value) = value {
            if self.values.len() < 4 * VALUES_KEPT || self.values.contains_key(&value) { *self.values.entry(value.clone()).or_default() += 1; }
            match self.by_value.get(&value) {
                Some(s) if s.size <= site.size => {}
                _ if self.by_value.len() >= VALUES_KEPT && !self.by_value.contains_key(&value) => {}
                _ => { self.by_value.insert(value, site.clone()); }
            }
        }
        if self.site.as_ref().is_none_or(|s| site.size < s.size) { self.site = Some(site); }
    }

    /// The value most occurrences have (for a property, mostly FlutterFlow's default).
    fn mode(&self) -> Option<&String> {
        self.values.iter().max_by_key(|(_, n)| **n).map(|(v, _)| v)
    }

    /// Where to measure it: up to three sites of templates whose value isn't the most common one (the smallest
    /// templates first), else the smallest template's.
    fn sites(&self) -> Vec<Site> {
        let mode = self.mode();
        let mut others: Vec<&Site> = self.by_value.iter().filter(|(v, _)| Some(*v) != mode).map(|(_, s)| s).collect();
        others.sort_by_key(|s| (s.size, s.template.id()));
        let mut out: Vec<Site> = vec![];
        for s in others {
            if out.len() >= 3 { break }
            if !out.iter().any(|o| o.template.id() == s.template.id()) { out.push(s.clone()) }
        }
        if out.is_empty() { out.extend(self.site.clone()); }
        out
    }

    /// The values the templates give it, the most common first: what a measure changes a value to.
    fn observed(&self) -> Vec<Value> {
        let mut v: Vec<(&String, &usize)> = self.values.iter().collect();
        v.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        v.into_iter().take(6).filter_map(|(k, _)| serde_json::from_str(k).ok()).collect()
    }
}

/// What a measure compares of a value: its typed value (`inputValue`), else the value itself, as JSON.
fn value_key(v: &Value) -> String {
    let v = v.as_object().filter(|o| is_value(o)).and_then(|o| o.get("inputValue")).unwrap_or(v);
    let text = v.to_string();
    if text.len() <= 300 { return text }
    let end = (0..=300).rev().find(|i| text.is_char_boundary(*i)).unwrap_or(0);
    format!("{}…", &text[..end])
}

/// The value at `path` in `v`.
fn value_at<'a>(v: &'a Value, path: &[String]) -> Option<&'a Value> {
    path.iter().try_fold(v, |x, p| match x { Value::Array(a) => a.get(p.parse::<usize>().ok()?), Value::Object(o) => o.get(p), _ => None })
}

#[derive(Default)]
struct Inventory {
    widgets: BTreeMap<String, Tally>,
    props: BTreeMap<(String, String), Tally>,
    triggers: BTreeMap<String, Tally>,
    actions: BTreeMap<String, Tally>,
    sources: BTreeMap<String, Tally>,
}

/// A value FlutterFlow keeps as a value (typed or bound), where a property's path ends.
fn is_value(o: &Map<String, Value>) -> bool {
    ["inputValue", "variable", "mostRecentInputValue"].iter().any(|k| o.contains_key(*k))
}

/// The paths to a widget's properties (`props`): each down to a value or a plain setting, lists by their first entry.
fn property_paths(v: &Value, prefix: &mut Vec<String>, out: &mut Vec<Vec<String>>) {
    match v {
        Value::Object(o) if o.is_empty() => {}
        Value::Object(o) if is_value(o) && !prefix.is_empty() => out.push(prefix.clone()),
        Value::Object(o) => for (k, x) in o {
            prefix.push(k.clone());
            property_paths(x, prefix, out);
            prefix.pop();
        },
        Value::Array(a) => if let Some(x) = a.first() {
            prefix.push("0".into());
            property_paths(x, prefix, out);
            prefix.pop();
        },
        _ => if !prefix.is_empty() { out.push(prefix.clone()) },
    }
}

/// The property's name in the inventory: its path, list entries as `[]`.
fn path_name(path: &[String]) -> String {
    path.iter().map(|p| if p.parse::<usize>().is_ok() { "[]".to_string() } else { p.clone() }).collect::<Vec<_>>().join(".").replace(".[]", "[]")
}

/// The name of an action (`{key, navigate: {…}}`): its kind, with its `type` when it has one (`auth:LOGIN`).
fn action_name(a: &Map<String, Value>) -> Option<(String, String)> {
    let (k, v) = a.iter().find(|(k, _)| !matches!(k.as_str(), "key" | "shouldSetState" | "disableAction" | "outputVariableName" | "actionName" | "nonBlocking"))?;
    let ty = v.get("type").and_then(Value::as_str).filter(|t| !t.is_empty());
    Some((ty.map(|t| format!("{k}:{t}")).unwrap_or_else(|| k.clone()), k.clone()))
}

fn scan(path: &Source, inv: &Mutex<Inventory>) {
    let Ok(files) = path.files() else { return };
    let template = path.id();
    let size = files.len();
    let mut local = Inventory::default();
    for name in files.keys().filter(|n| n.ends_with(".yaml")) {
        let Some(v) = crate::ff_import::yaml(&files, name) else { continue };
        let in_tree = name.contains("/node/") && !name.contains("/trigger_actions/");
        let key = name.rsplit("/node/id-").next().and_then(|r| r.split(['/', '.']).next()).unwrap_or_default().to_string();
        let at = |p: Vec<String>| Site { template: path.clone(), size, file: name.clone(), path: p, key: key.clone() };
        if in_tree {
            if let Some(ty) = v.get("type").and_then(Value::as_str) {
                local.widgets.entry(ty.to_string()).or_default().add(&template, at(vec![]), None);
                let mut paths = vec![];
                if let Some(props) = v.get("props") { property_paths(props, &mut vec![], &mut paths); }
                let mut seen = BTreeSet::new();
                for p in paths {
                    let name = path_name(&p);
                    if !seen.insert(name.clone()) { continue }
                    let value = v.get("props").and_then(|props| value_at(props, &p)).map(value_key);
                    let mut full = vec!["props".to_string()];
                    full.extend(p);
                    local.props.entry((ty.to_string(), name)).or_default().add(&template, at(full), value);
                }
            }
        }
        if name.contains("/trigger_actions/") {
            if let Some(t) = v.pointer("/trigger/triggerType").and_then(Value::as_str) {
                local.triggers.entry(t.to_string()).or_default().add(&template, at(vec![]), None);
            }
        }
        // The actions (in the triggers, the action blocks) and the value sources, anywhere.
        let mut stack: Vec<(Vec<String>, &Value)> = vec![(vec![], &v)];
        while let Some((p, x)) = stack.pop() {
            match x {
                Value::Object(o) => {
                    if let Some(Value::Object(a)) = o.get("action").filter(|a| a.get("key").is_some()) {
                        if let Some((n, kind)) = action_name(a) {
                            let mut q = p.clone();
                            q.extend(["action".to_string(), kind]);
                            local.actions.entry(n).or_default().add(&template, at(q), None);
                        }
                    }
                    if let Some(Value::String(s)) = o.get("source") {
                        if s.chars().all(|c| c.is_ascii_uppercase() || c == '_') && o.len() > 1 && p.last().is_some_and(|l| l == "variable") {
                            // Where it is used (« padding/leftValue », « textValue », an action's value): its places.
                            let place = p.iter().rev().skip(1).filter(|x| x.parse::<usize>().is_err()).take(2).cloned().collect::<Vec<_>>().join("/");
                            local.sources.entry(s.clone()).or_default().add(&template, at(p.clone()), Some(json!(place).to_string()));
                        }
                    }
                    for (k, y) in o { let mut q = p.clone(); q.push(k.clone()); stack.push((q, y)); }
                }
                Value::Array(a) => for (i, y) in a.iter().enumerate() { let mut q = p.clone(); q.push(i.to_string()); stack.push((q, y)); },
                _ => {}
            }
        }
    }
    let mut all = inv.lock().unwrap();
    fn merge<K: Ord + Clone>(to: &mut BTreeMap<K, Tally>, from: BTreeMap<K, Tally>) {
        for (k, t) in from {
            let e = to.entry(k).or_default();
            e.templates.extend(t.templates);
            e.occurrences += t.occurrences;
            if let Some(s) = t.site { if e.site.as_ref().is_none_or(|x| s.size < x.size) { e.site = Some(s); } }
            for (v, n) in t.values {
                if e.values.len() < 4 * VALUES_KEPT || e.values.contains_key(&v) { *e.values.entry(v).or_default() += n; }
            }
            for (v, s) in t.by_value {
                match e.by_value.get(&v) {
                    Some(x) if x.size <= s.size => {}
                    _ if e.by_value.len() >= VALUES_KEPT && !e.by_value.contains_key(&v) => {}
                    _ => { e.by_value.insert(v, s); }
                }
            }
        }
    }
    merge(&mut all.widgets, local.widgets);
    merge(&mut all.props, local.props);
    merge(&mut all.triggers, local.triggers);
    merge(&mut all.actions, local.actions);
    merge(&mut all.sources, local.sources);
}

// ---------------------------------------------------------------- measuring

/// Ids made from here are above every number of a project's values: they're told apart (`normal`).
const ID_FLOOR: u64 = 1 << 40;

/// A JSON text with its ids (made by `new_id`, above `ID_FLOOR`) numbered in the order they come, and the long
/// numbers in its texts (ids written in a text) blanked: two imports of the same archive give the same text.
fn normal(v: &Value) -> String {
    fn walk(v: &Value, ids: &mut BTreeMap<u64, usize>) -> Value {
        match v {
            Value::Number(n) if n.as_u64().is_some_and(|x| x >= ID_FLOOR) => {
                let next = ids.len();
                json!(*ids.entry(n.as_u64().unwrap()).or_insert(next))
            }
            Value::String(s) => Value::String(blank_ids(s)),
            Value::Array(a) => Value::Array(a.iter().map(|x| walk(x, ids)).collect()),
            Value::Object(o) => Value::Object(o.iter().map(|(k, x)| (blank_ids(k), walk(x, ids))).collect()),
            x => x.clone(),
        }
    }
    walk(v, &mut BTreeMap::new()).to_string()
}

/// A text's runs of 13 digits or more (ids above `ID_FLOOR`) as `#`.
fn blank_ids(s: &str) -> String {
    if !s.bytes().any(|b| b.is_ascii_digit()) { return s.to_string() }
    let mut out = String::with_capacity(s.len());
    let mut run = String::new();
    for c in s.chars().chain(std::iter::once('\0')) {
        if c.is_ascii_digit() { run.push(c); continue }
        if run.len() >= 13 { out.push('#') } else { out.push_str(&run) }
        run.clear();
        if c != '\0' { out.push(c) }
    }
    out
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Owner {
    Page(u64),
    Component(u64),
}

/// One import of a template's files, and what is compared of it.
struct Snapshot {
    project: Project,
    report: crate::ff_import::Report,
    whole: String,
}

fn import(files: &BTreeMap<String, String>, cache: Option<&Path>) -> Option<Snapshot> {
    let got = std::panic::catch_unwind(|| crate::ff_import::marketplace_project_at(files, cache)).ok()?.ok()?;
    let (mut project, report) = got;
    crate::app::prepare_opened(&mut project);
    let whole = serde_json::to_value(&project).map(|v| normal(&v)).unwrap_or_default();
    Some(Snapshot { project, report, whole })
}

/// The widget (or the page, for a Scaffold) an archive's key went to, and where it is.
fn locate(s: &Snapshot, key: &str) -> Option<(Owner, Option<u64>)> {
    let p = &s.project;
    if let Some(page) = s.report.page_keys.get(key).and_then(|id| p.page(*id)) { return Some((Owner::Page(page.id), None)) }
    let id = *s.report.widget_keys.get(key)?;
    for page in &p.pages {
        let mut found = false;
        for root in std::iter::once(&page.root).chain(page.slots()) { root.walk(&mut |n| found |= n.id == id); }
        if found { return Some((Owner::Page(page.id), Some(id))) }
    }
    for c in &p.components {
        let mut found = false;
        c.root.walk(&mut |n| found |= n.id == id);
        if found { return Some((Owner::Component(c.id), Some(id))) }
    }
    None
}

/// The owner's name (pages and components keep theirs from one import to the next, their ids don't).
fn owner_name(p: &Project, o: Owner) -> String {
    match o {
        Owner::Page(id) => p.page(id).map(|x| format!("page {}", x.name)).unwrap_or_default(),
        Owner::Component(id) => p.components.iter().find(|c| c.id == id).map(|c| format!("component {}", c.name)).unwrap_or_default(),
    }
}

/// The owner found again by its name in another import.
fn same_owner(p: &Project, name: &str) -> Option<Owner> {
    if let Some(n) = name.strip_prefix("page ") { return p.pages.iter().find(|x| x.name == n).map(|x| Owner::Page(x.id)) }
    let n = name.strip_prefix("component ")?;
    p.components.iter().find(|c| c.name == n).map(|c| Owner::Component(c.id))
}

/// The exported code of a page — its file and `lib/main.dart`, where its nav bar item (`navBarItem`), route and title
/// go — or of a component (its file).
fn code(p: &Project, o: Owner) -> String {
    let file = std::panic::catch_unwind(|| match o {
        Owner::Page(id) => p.page(id).map(|page| format!("{}\n{}", crate::codegen::page_file(p, page).text, crate::codegen::main_file(p).text)),
        Owner::Component(id) => p.components.iter().find(|c| c.id == id).map(|c| crate::codegen::component_file(p, c).text),
    });
    blank_ids(&file.ok().flatten().unwrap_or_default())
}

const SCREEN: [f32; 2] = [1500.0, 2600.0];
/// Where the properties panel begins on that screen (`panel_dump`).
const PANEL_X: f32 = 1150.0;

fn frame(ctx: &egui::Context, app: &mut crate::app::FlowApp) -> egui::FullOutput {
    ctx.run(egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(SCREEN[0], SCREEN[1]))),
        time: Some(10.0),
        ..Default::default()
    }, |ctx| app.draw_ui(ctx))
}

/// What the editor draws with the widget selected: the canvas and the panel (the `tab` of the right side), each as a
/// fingerprint; with `preview`, the preview of the page instead of the canvas.
fn drawn(p: &Project, owner: Owner, id: Option<u64>, tab: crate::app::RightTab, preview: bool) -> Option<(u64, u64)> {
    use std::hash::{Hash, Hasher};
    let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.open_project(p.clone(), None);
        app.left = crate::app::LeftTab::Pages;
        app.editing = match owner { Owner::Page(x) => crate::app::Editing::Page(x), Owner::Component(x) => crate::app::Editing::Component(x) };
        app.selected = id;
        app.right = tab;
        if preview { app.start_preview(); }
        // What each texture holds (the texts and layers FullApp rasterizes, the pictures), from every frame's uploads:
        // a text drawn in another colour is another picture on the same rectangle.
        let mut pictures: std::collections::HashMap<egui::TextureId, u64> = std::collections::HashMap::new();
        let keep = |out: &egui::FullOutput, pictures: &mut std::collections::HashMap<egui::TextureId, u64>| {
            for (id, delta) in &out.textures_delta.set {
                if *id == egui::TextureId::default() { continue }
                let egui::ImageData::Color(image) = &delta.image;
                let mut h = std::collections::hash_map::DefaultHasher::new();
                if delta.pos.is_some() { pictures.get(id).hash(&mut h); }
                (delta.pos, image.size).hash(&mut h);
                for p in image.pixels.iter().step_by(3) { p.to_array().hash(&mut h); }
                pictures.insert(*id, h.finish());
            }
        };
        let mut out = frame(&ctx, &mut app);
        keep(&out, &mut pictures);
        for _ in 0..2 { out = frame(&ctx, &mut app); keep(&out, &mut pictures); }
        let (mut canvas, mut panel) = (std::collections::hash_map::DefaultHasher::new(), std::collections::hash_map::DefaultHasher::new());
        let dump = std::env::var("FULLAPP_CONFORMITY_DUMP").ok();
        let mut lines = vec![];
        for s in &out.shapes {
            let r = s.shape.visual_bounding_rect();
            if !r.is_finite() { continue }
            let text = blank_ids(&fingerprint(&s.shape, &pictures));
            if dump.is_some() { lines.push(format!("{} {text}", r.center().x)); }
            if r.center().x >= PANEL_X && !preview { text.hash(&mut panel) } else if r.center().x > 260.0 || preview { text.hash(&mut canvas) }
        }
        if let Some(d) = dump {
            static N: AtomicUsize = AtomicUsize::new(0);
            let _ = std::fs::write(format!("{d}/{:04}-{preview}.txt", N.fetch_add(1, Ordering::SeqCst)), lines.join("\n"));
        }
        (canvas.finish(), panel.finish())
    }));
    run.ok()
}

/// What a shape draws, without what changes from one drawing to the next: where the font atlas placed its glyphs, the
/// textures' numbers (pictures loaded in another order).
fn fingerprint(shape: &egui::Shape, pictures: &std::collections::HashMap<egui::TextureId, u64>) -> String {
    // A texture by what it holds (the font atlas, laid out anew each time, is left out).
    let picture = |id: &egui::TextureId| if *id == egui::TextureId::default() { String::new() } else { format!(" P{:?}", pictures.get(id)) };
    match shape {
        egui::Shape::Vec(v) => v.iter().map(|s| fingerprint(s, pictures)).collect::<Vec<_>>().join(";"),
        egui::Shape::Text(t) => {
            let formats: Vec<String> = t.galley.job.sections.iter().map(|s| format!("{:?}/{:?}/{:?}", s.format.font_id, s.format.color, s.format.underline)).collect();
            format!("T{:?} {:?} {:?} {:?} {:?} {}", t.pos, t.galley.job.text, t.galley.size(), t.override_text_color, t.angle, formats.join(","))
        }
        egui::Shape::Mesh(m) => {
            let v: Vec<String> = m.vertices.iter().map(|v| format!("{:.1},{:.1},{:?}", v.pos.x, v.pos.y, v.color)).collect();
            format!("M{} {}{}", m.indices.len(), v.join(" "), picture(&m.texture_id))
        }
        egui::Shape::Callback(c) => format!("C{:?}", c.rect),
        other => {
            let d = format!("{other:?}");
            // A rectangle's picture: its texture's number left out, what it holds kept.
            let texture = match other { egui::Shape::Rect(r) => r.brush.as_ref().map(|b| picture(&b.fill_texture_id)).unwrap_or_default(), _ => String::new() };
            match d.find("fill_texture_id") { Some(i) => format!("{}{texture}", &d[..i]), None => d }
        }
    }
}

/// What FlutterFlow keeps for its editor only, which its generated code never reads: the last value typed before a
/// binding (`mostRecentInputValue`), what the builder shows for a variable (`uiBuilderValue`), the template an AppBar
/// was made from (`templateType`), how the padding editor shows its sides (`padding.type`).
const EDITOR_ONLY: &[&str] = &["mostRecentInputValue", "uiBuilderValue", "templateType"];

/// `v` without what only FlutterFlow's editor reads (`EDITOR_ONLY`, a padding's `type`).
fn without_editor_only(v: &Value) -> Value {
    match v {
        Value::Object(o) => Value::Object(o.iter().filter(|(k, x)| !EDITOR_ONLY.contains(&k.as_str())
            && !(k.as_str() == "type" && x.as_str().is_some_and(|t| t.starts_with("FF_PADDING_"))))
            .map(|(k, x)| (k.clone(), without_editor_only(x))).collect()),
        Value::Array(a) => Value::Array(a.iter().map(without_editor_only).collect()),
        x => x.clone(),
    }
}

/// Whether the change made at `site` (`files` → `changed`) touches only what FlutterFlow's editor reads
/// (`EDITOR_ONLY`): its generated code is the same, so the export has nothing to show.
fn editor_only(files: &BTreeMap<String, String>, changed: &BTreeMap<String, String>, site: &Site) -> bool {
    let (Some(a), Some(b)) = (crate::ff_import::yaml(files, &site.file), crate::ff_import::yaml(changed, &site.file)) else { return false };
    a != b && without_editor_only(&a) == without_editor_only(&b)
}

/// Rows whose measured change can't show in FlutterFlow's code either, where the inventory measures them, and why
/// (each checked in its template: the setting is read under a switch that is off there, or isn't one FlutterFlow
/// writes).
const NOT_IN_FLUTTERFLOW_CODE: &[(&str, &str)] = &[
    ("ProgressBar.progressBar.text.themeStyle", "the bar's text is empty: FlutterFlow writes no centre Text to style"),
    ("PageView.pageView.indicatorOptions.alignment.xValue", "the page view has no indicator (hasIndicator off): its alignment isn't written"),
    ("Column.column.listSpacing.startSpacingValue", "Apply to Start & End is on: the spacing itself is put at both ends, Start Spacing isn't written"),
    ("Spacer.padding.allValue", "FlutterFlow puts no Padding around a Spacer"),
    ("Tab.opacity.opacityValue", "a tab of a TabBar has no opacity of its own in FlutterFlow's code"),
    ("SlidableActionWidget.opacity.opacityValue", "an action of a Slidable's pane has no opacity of its own in FlutterFlow's code"),
    ("ToggleIcon.toggleIcon.valueValue", "the value's variable (IsFavoutiteOn) is declared nowhere in the template: renamed, it is as unknown"),
    ("Chart.chart.data[].legendName.textValue", "the chart's legend is off: a series' legend name is written in the legend only"),
    ("Chart.chart.data[].firestoreDocuments.documents.nodeKeyRef.key", "the measure points the series at a widget of another template, which isn't in this one"),
    ("TRIGGER_UNDEFINED", "a trigger of no kind and no callback: FlutterFlow's code has nothing to run it"),
    ("CircleImage.image.dimensions.height.pixelsValue", "a CircleImage is a circle of one diameter (its width): 703 of its heights are 200, FlutterFlow's default kept from before, whatever the width"),
    ("CircleImage.image.borderRadius.allValue", "a circle has no corners: FlutterFlow's CircleImage writes none"),
    ("Image.image.format", "Auto and Image give the same code for a picture that isn't an SVG (the measured one is a .jpg asset)"),
    ("Image.image.hasDarkModeAsset", "the measured pictures have no dark mode picture (darkModePath): nothing to switch to"),
    ("TextField.textField.passwordIconAllowKeyboardTraversal", "the measured field isn't a password field: it has no eye icon to traverse"),
    ("RichTextSpan.opacity.opacityValue", "a span is a TextSpan of its RichText: FlutterFlow writes no Opacity around it"),
    ("RichTextSpan.padding.allValue", "a span is a TextSpan of its RichText: FlutterFlow writes no Padding around it"),
    ("DropDown.dropDown.searchHintText.textValue", "the measured dropdowns aren't searchable: their search hint isn't written"),
    ("Button.button.hasHoverStyle", "the measured buttons have no hover colour, text colour, border or elevation: a hover style of nothing"),
    ("Button.button.iconPosition", "the measured buttons have no icon to place"),
    ("Text.text.gradient.radius", "the measured gradients are linear: a radius is a radial gradient's"),
    ("CheckboxListTile.checkboxListTile.subtitle.themeStyle", "the measured tile's subtitle is empty: FlutterFlow writes no subtitle Text to style"),
    ("SwitchListTile.switchListTile.subtitle.colorValue", "the measured tile's subtitle is empty: FlutterFlow writes no subtitle Text to colour"),
    ("MediaDisplay.mediaDisplay.displayingImage", "which of the picture and the video FlutterFlow's builder shows: its code chooses at run time, by the file"),
    ("MediaDisplay.mediaDisplay.image.pathValue", "the picture FlutterFlow's builder shows while the media comes from a variable: not in its code"),
];

/// Why a measured change can't show in FlutterFlow's code either, for the widget `id`: an Expanded / Flexible
/// (`expanded.expandedType`) under a parent that isn't a Row, a Column or a Flex, where FlutterFlow doesn't offer it
/// and its code doesn't write it.
fn inapplicable(p: &Project, id: Option<u64>, row: &str) -> Option<&'static str> {
    // An authentication action in a template without authentication: FlutterFlow generates no sign-in either.
    if row.starts_with("auth:") && crate::settings::get(p, "auth.enabled", "false") != "true" {
        return Some("the template has no authentication set up: FlutterFlow writes no authentication call either");
    }
    // A nav bar item of an app without a nav bar (navBar show off): FlutterFlow writes no nav bar to put it in.
    if row.starts_with("Scaffold.scaffold.navBarItem.") && !p.show_nav_bar {
        return Some("the app has no nav bar (navBar show off): FlutterFlow writes none of its pages' items");
    }
    let id = id?;
    if after_first_generated(p, id) {
        return Some("a child after the first of children generated from a list: FlutterFlow's code builds every item from the first one only");
    }
    if let Some(n) = crate::app::find_node(p, id) {
        if let Some(why) = not_written_here(n, row) { return Some(why) }
    }
    if !row.ends_with(".expanded.expandedType") { return None }
    for root in p.roots() {
        if let Some((parent, _)) = root.parent_of(id) {
            let flex = root.find(parent).is_some_and(|x| matches!(x.kind, Kind::Row | Kind::Column | Kind::Flex));
            return (!flex).then_some("Expanded outside a Row, a Column or a Flex: FlutterFlow doesn't write it either");
        }
    }
    None
}

/// Whether the widget `id` is under a child after the first of a widget whose children are generated from a list
/// (Generate Dynamic Children): only the first child is the items' template, the others aren't in the code.
fn after_first_generated(p: &Project, id: u64) -> bool {
    for root in p.roots() {
        if root.find(id).is_none() { continue }
        let mut at = id;
        while let Some((parent, index)) = root.parent_of(at) {
            let generated = root.find(parent).is_some_and(|x| x.inspector.dynamic.is_some() && crate::inspector::dynamic_supported(x.kind));
            if generated && index > 0 { return true }
            at = parent;
        }
        return false;
    }
    false
}

/// Why the setting `row` of the widget `n` can't show in FlutterFlow's code, by what the widget is: a setting read
/// under a switch that is off there, or that another of its settings takes the place of.
fn not_written_here(n: &Node, row: &str) -> Option<&'static str> {
    let p = &n.props;
    let tail = row.split_once('.').map(|(_, t)| t).unwrap_or(row);
    match n.kind {
        // No border (inputBorderType none): every border is InputBorder.none, with no colour, width or corners.
        Kind::TextField if p.text_field().border_type == "None" && ["textField.inputDecoration.border", "textField.inputDecoration.focusBorder",
            "textField.inputDecoration.errorBorder", "textField.inputDecoration.focusedErrorBorder"].iter().any(|k| tail.starts_with(k)) =>
            Some("the field has no border (inputBorderType none): FlutterFlow writes InputBorder.none, without colour, width or corners"),
        // A password field's suffix is its eye icon: the clear icon and the trailing icon aren't written.
        Kind::TextField if p.obscure() && p.password_toggle() && (tail.starts_with("textField.trailingIcon") || tail.starts_with("textField.showClearButton")) =>
            Some("a password field: its suffix is the eye icon, FlutterFlow writes no clear or trailing icon"),
        // The dots' settings of a page view without its indicator (hasIndicator off).
        Kind::PageView if !p.page_view().show_indicator && tail.starts_with("pageView.indicatorOptions.") && tail != "pageView.indicatorOptions.hasIndicator" =>
            Some("the page view has no indicator (hasIndicator off): its dots' settings aren't written"),
        // A chart's settings of another chart type (a bar chart's line options).
        Kind::Chart => {
            let kind = p.spec.get("type").map(String::as_str).unwrap_or("Line");
            let other = [("chart.lineChart.", "Line"), ("chart.barChart.", "Bar"), ("chart.pieChart.", "Pie")].iter()
                .any(|(prefix, k)| tail.starts_with(prefix) && *k != kind);
            other.then_some("the chart is of another type (chartType): this type's options aren't written")
        }
        // The fade of a cached network picture, for a picture that isn't one (an asset, cached off).
        Kind::Image | Kind::CircleImage if tail == "image.cacheFadeDuration"
            && (!p.form().cached || (p.spec.get("image_type").is_some_and(|t| t == "Asset") && !p.bindings.contains_key("image_path"))) =>
            Some("the picture isn't a cached network picture (an asset, or cached off): FlutterFlow writes no fade"),
        // A picture typed Network whose path is one of the project's assets: no address to load.
        Kind::Image | Kind::CircleImage if tail == "image.type" && !p.bindings.contains_key("image_path") && !crate::media::is_remote(p.image_path().trim()) =>
            Some("the measured picture's path is one of the project's assets, not an address: as Network it has nothing to load"),
        // Primary is a scroll view's: a Column or a Row that doesn't scroll writes none.
        Kind::Column | Kind::Row if tail.ends_with(".primary") && !p.scroll().scrollable =>
            Some("the measured Column or Row doesn't scroll: primary is a scroll view's, FlutterFlow writes none"),
        // A text bound to a variable: the typed text isn't written.
        _ if (tail.ends_with(".title.textValue") || tail.ends_with(".text.textValue")) && p.bindings.contains_key("text") =>
            Some("the text is bound to a variable: the typed one isn't written"),
        _ => None,
    }
}

/// How one occurrence is changed.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Change {
    /// Its value changed to another one the templates give it (`Job::observed`).
    Observed,
    /// Its value moved (a number, a flag, a colour, a text).
    Perturb,
    /// Its value removed.
    Remove,
}

/// A JSON value perturbed in place: false when it has nothing to perturb.
fn perturb(v: &mut Value) -> bool {
    perturb_as(v, false)
}

/// Whether the setting at `path` is a whole number (a step, a count, an index, lines): its 0 or 1 is moved by 7, not
/// halved as an opacity or a fraction (a count controller's step of 0.5 means nothing).
fn whole_number(path: &[String]) -> bool {
    path.last().is_some_and(|k| ["step", "count", "index", "lines", "length", "decimal", "places", "months", "items"].iter().any(|w| k.to_lowercase().contains(w)))
}

/// What names another part of the project in a value (a state variable, a parameter, a field, an enum, a widget, a
/// function): left as it is by `perturb_as`.
const REFERENCES: &[&str] = &["fieldIdentifier", "paramIdentifier", "enumIdentifier", "enumElementIdentifier", "nodeKeyRef", "widgetClassNodeKeyRef",
    "customFunction", "customActionIdentifier", "collectionIdentifier", "dataStructIdentifier"];

/// `perturb`, a whole number (`whole_number`) moved by 7.
fn perturb_as(v: &mut Value, whole: bool) -> bool {
    match v {
        Value::Bool(b) => { *b = !*b; true }
        Value::Number(n) => {
            // An opacity, a fraction (0 … 1): halved; a size, a count: moved by 7.
            *v = match (n.as_i64(), n.as_f64().unwrap_or(0.0)) {
                (Some(i), _) if whole => json!(i + 7),
                (Some(0), _) => json!(0.5),
                (Some(1), _) => json!(0.5),
                (Some(i), _) => json!(i + 7),
                (None, x) if x > 0.0 && x < 1.0 => json!(x / 2.0),
                (None, x) => json!(x * 1.5 + 3.0),
            };
            true
        }
        // A colour (`{value: "4285887861"}`) or a number written as text.
        Value::String(s) if !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()) => {
            *s = if s == "4294198070" { "4278255360".into() } else { "4294198070".into() };
            true
        }
        // A theme colour or style, an enum: another one.
        Value::String(s) if !s.is_empty() && s.chars().all(|c| c.is_ascii_uppercase() || c == '_' || c.is_ascii_digit()) => {
            *s = match s.as_str() { "PRIMARY" => "ERROR", "ERROR" => "PRIMARY", "SECONDARY" => "TERTIARY", "BODY_MEDIUM" => "HEADLINE_LARGE",
                "TITLE_MEDIUM" | "TITLE_LARGE" | "TITLE_SMALL" => "BODY_SMALL", "CENTER" => "END", "START" => "END", "END" => "START",
                _ => return false }.into();
            true
        }
        // A decimal written as text (a gradient's transition point « 0.0 », a serializedValue): another number, a
        // fraction kept between 0 and 1.
        Value::String(s) if s.contains('.') && s.trim().parse::<f64>().is_ok_and(f64::is_finite) => {
            let x: f64 = s.trim().parse().unwrap_or(0.0);
            *s = if (0.0..=1.0).contains(&x) { format!("{}", (x + 1.0) / 2.0) } else { format!("{}", x * 1.5 + 3.0) };
            true
        }
        // An endless size isn't a text: nothing to perturb (it is removed instead).
        Value::String(s) if s == "Infinity" || s == "-Infinity" => false,
        Value::String(s) => { s.push_str(" ✱"); true }
        // A colour of the old palette (`paletteColorName`): a theme colour instead (a name with « ✱ » names no colour).
        Value::Object(o) if o.contains_key("paletteColorName") => {
            o.remove("paletteColorName");
            o.insert("themeColor".into(), json!("ERROR"));
            true
        }
        Value::Object(o) => {
            // The typed value first, then the colour, then any setting.
            for k in ["inputValue", "mostRecentInputValue", "value", "themeColor", "textValue", "translatableText"] {
                if let Some(x) = o.get_mut(k) { if perturb_as(x, whole) { return true } }
            }
            // Not the names a value refers to (a variable, a field, a function renamed: unknown to the project, as
            // FlutterFlow's code can't write it either), the value itself.
            o.iter_mut().filter(|(k, _)| !REFERENCES.contains(&k.as_str())).any(|(_, x)| perturb_as(x, whole))
        }
        // The first item that has something to perturb.
        Value::Array(a) => a.iter_mut().any(|x| perturb_as(x, whole)),
        Value::Null => false,
    }
}

/// `files` with the occurrence at `site` changed: None when it can't be.
fn mutate(files: &BTreeMap<String, String>, site: &Site, change: Change, observed: &[Value]) -> Option<BTreeMap<String, String>> {
    let mut out = files.clone();
    if site.path.is_empty() {
        // The whole file (a trigger): removed.
        if change != Change::Remove { return None }
        out.remove(&site.file);
        return Some(out);
    }
    let mut v = crate::ff_import::yaml(files, &site.file)?;
    let (last, parents) = site.path.split_last()?;
    let mut parent = &mut v;
    for p in parents {
        parent = match parent { Value::Array(a) => a.get_mut(p.parse::<usize>().ok()?)?, Value::Object(o) => o.get_mut(p)?, _ => return None };
    }
    match (change, parent) {
        (Change::Observed, parent) => {
            let target = match parent { Value::Array(a) => a.get_mut(last.parse::<usize>().ok()?)?, Value::Object(o) => o.get_mut(last)?, _ => return None };
            let now = value_key(target);
            // Another value, not the same number written otherwise (85 and 85.0).
            let number = |t: &str| t.trim_matches('"').parse::<f64>().ok();
            let other = observed.iter().find(|x| x.to_string() != now && (number(&x.to_string()).is_none() || number(&x.to_string()) != number(&now)))?.clone();
            match target {
                // A typed value: the other one typed (a binding left as it is).
                Value::Object(o) if is_value(o) => {
                    if o.contains_key("mostRecentInputValue") { o.insert("mostRecentInputValue".into(), other.clone()); }
                    o.insert("inputValue".into(), other);
                }
                t => *t = other,
            }
        }
        (Change::Perturb, Value::Object(o)) => { if !perturb_as(o.get_mut(last)?, whole_number(&site.path)) { return None } }
        (Change::Perturb, Value::Array(a)) => { if !perturb_as(a.get_mut(last.parse::<usize>().ok()?)?, whole_number(&site.path)) { return None } }
        (Change::Remove, Value::Object(o)) => { o.remove(last)?; }
        (Change::Remove, Value::Array(a)) => { let i = last.parse::<usize>().ok()?; if i >= a.len() { return None } a.remove(i); }
        _ => return None,
    }
    out.insert(site.file.clone(), v.to_string());
    Some(out)
}

/// What to measure of one row.
struct Job {
    row: usize,
    /// The row's name (`Image.expanded.expandedType`).
    name: String,
    /// Where to measure it, in order: the next one when the first isn't read (`Tally::sites`).
    sites: Vec<Site>,
    /// The values the templates give it, the most common first (`Change::Observed`).
    observed: Vec<Value>,
    /// The changes to try, in order, until one is read.
    changes: &'static [Change],
    /// Drawn on the canvas (widgets' properties, sources), shown in the panel's `tab`.
    canvas: bool,
    tab: crate::app::RightTab,
}

/// The states of each job of one template.
fn measure(template: &Source, jobs: &[(&Job, &Site)], ui: bool, results: &Mutex<Vec<(usize, [State; 5], String)>>) {
    let Ok(files) = template.files() else { return };
    let cache = template.cache();
    let cache = cache.as_deref();
    let (Some(base), Some(again)) = (import(&files, cache), import(&files, cache)) else {
        for (j, _) in jobs { results.lock().unwrap().push((j.row, [State::Na; 5], "the template doesn't import".into())) }
        return;
    };
    let whole_stable = base.whole == again.whole;
    for &(job, site) in jobs {
        let mut states = [State::Na; 5];
        let mut note = String::new();
        let Some((owner, id)) = locate(&base, &site.key) else {
            // Outside the widgets (the app state, an action block, the authentication): the project and all its code.
            results.lock().unwrap().push((job.row, app_level(&files, cache, &base, &again, whole_stable, job, site), format!("{}: {} (the app's)", template.id(), site.file)));
            continue;
        };
        let name = owner_name(&base.project, owner);
        let node_of = |s: &Snapshot| -> String {
            let Some((_, Some(id))) = locate(s, &site.key) else { return String::new() };
            crate::app::find_node(&s.project, id).and_then(|n| { let mut v = serde_json::to_value(n).ok()?; v.as_object_mut()?.remove("children"); Some(normal(&v)) }).unwrap_or_default()
        };
        let base_code = code(&base.project, owner);
        let code_stable = same_owner(&again.project, &name).is_some_and(|o| code(&again.project, o) == base_code);
        let mut read = None;
        for change in job.changes {
            let Some(files2) = mutate(&files, site, *change, &job.observed) else { continue };
            let Some(m) = import(&files2, cache) else { note = format!("{}: {change:?} makes the import fail", template.id()); continue };
            let differs = if whole_stable { m.whole != base.whole } else { node_of(&m) != node_of(&base) };
            if differs { read = Some((*change, m, editor_only(&files, &files2, site), files2)); break }
            note = format!("{}: {:?} changes nothing at {}", template.id(), job.changes, site.key);
        }
        let Some((change, m, metadata, files2)) = read else {
            states[0] = if whole_stable || id.is_some() { State::No } else { State::Unstable };
            results.lock().unwrap().push((job.row, states, note));
            continue;
        };
        states[0] = State::Yes;
        note = format!("{}: {change:?} at {} ({name})", template.id(), site.key);
        let m_owner = same_owner(&m.project, &name);
        states[4] = match m_owner {
            None => State::Yes,
            Some(o) if !code_stable => { let _ = o; State::Unstable }
            Some(o) => if code(&m.project, o) != base_code { State::Yes } else { State::No },
        };
        // What FlutterFlow's code doesn't show either: not measured (a metadata of its editor, an Expanded it can't write,
        // the one value every template gives it removed: FlutterFlow's default, the same code).
        if states[4] == State::No {
            let why = if metadata { Some("editor metadata, not in FlutterFlow's code") }
                else if change == Change::Remove && job.observed.len() == 1 { Some("one value in every template, removed: FlutterFlow's default, the same code") }
                else if let Some((_, why)) = NOT_IN_FLUTTERFLOW_CODE.iter().find(|(row, _)| *row == job.name) { Some(*why) }
                else if site.path.iter().any(|x| x == "disableAction") { Some("in a disabled action: FlutterFlow writes no code for it") }
                else { inapplicable(&base.project, id, &job.name) };
            if let Some(why) = why { states[4] = State::Na; note = format!("{note} — {why}"); }
        }
        // What was changed where the export didn't follow, for a look (FULLAPP_CONFORMITY_DUMP=<folder>).
        if states[4] == State::No {
            if let Some(dir) = std::env::var_os("FULLAPP_CONFORMITY_DUMP") {
                let at = |f: &BTreeMap<String, String>| crate::ff_import::yaml(f, &site.file).and_then(|v| value_at(&v, &site.path).cloned());
                let text = format!("{}\n{}\n{} at {}\nbefore: {}\nafter: {}\n", job.name, template.id(), site.file, site.path.join("/"),
                    at(&files).map(|v| v.to_string()).unwrap_or_default(), at(&files2).map(|v| v.to_string()).unwrap_or_else(|| "(removed)".into()));
                let _ = std::fs::create_dir_all(&dir);
                let _ = std::fs::write(Path::new(&dir).join(format!("{}-{}.txt", job.name.replace(['/', '[', ']'], "_"), template.id())), text);
            }
        }
        if ui {
            let m_id = locate(&m, &site.key).and_then(|(_, i)| i);
            let pair = |s: &Snapshot, o: Owner, i: Option<u64>, preview: bool| drawn(&s.project, o, i, job.tab, preview);
            let again_owner = same_owner(&again.project, &name).unwrap_or(owner);
            let again_id = locate(&again, &site.key).and_then(|(_, i)| i);
            if let (Some(b1), Some(b2), Some(mo)) = (pair(&base, owner, id, false), pair(&again, again_owner, again_id, false), m_owner) {
                if let Some(mm) = pair(&m, mo, m_id, false) {
                    if job.canvas { states[1] = if b1.0 != b2.0 { State::Unstable } else if mm.0 != b1.0 { State::Yes } else { State::No }; }
                    states[3] = if b1.1 != b2.1 { State::Unstable } else if mm.1 != b1.1 { State::Yes } else { State::No };
                }
            }
            if job.canvas && matches!(owner, Owner::Page(_)) {
                if let (Some(b1), Some(b2), Some(mo)) = (pair(&base, owner, id, true), pair(&again, again_owner, again_id, true), m_owner) {
                    if let Some(mm) = pair(&m, mo, m_id, true) {
                        states[2] = if b1.0 != b2.0 { State::Unstable } else if mm.0 != b1.0 { State::Yes } else { State::No };
                    }
                }
            }
        }
        results.lock().unwrap().push((job.row, states, note));
    }
}

/// The states of something outside the widgets: read when the project differs, exported when its code does.
fn app_level(files: &BTreeMap<String, String>, cache: Option<&Path>, base: &Snapshot, again: &Snapshot, whole_stable: bool, job: &Job, site: &Site) -> [State; 5] {
    let all = |p: &Project| blank_ids(&std::panic::catch_unwind(|| crate::codegen::all_files(p).into_iter().map(|f| f.text).collect::<Vec<_>>().join("\n")).unwrap_or_default());
    for change in job.changes {
        let Some(files2) = mutate(files, site, *change, &job.observed) else { continue };
        let Some(m) = import(&files2, cache) else { continue };
        if m.whole == base.whole { continue }
        let code = all(&base.project);
        let export = if all(&again.project) != code { State::Unstable } else if all(&m.project) != code { State::Yes } else { State::No };
        // A metadata of FlutterFlow's editor (an AppBar's template): not in its code either.
        let export = if export == State::No && editor_only(files, &files2, site) { State::Na } else { export };
        return [State::Yes, State::Na, State::Na, State::Na, export];
    }
    [if whole_stable { State::No } else { State::Unstable }, State::Na, State::Na, State::Na, State::Na]
}

// ---------------------------------------------------------------- the widget types

/// A widget type's states, from FullApp's registry: the kind it is read as (an unknown type is a labelled box), whether
/// the exact engine lays it out (drawn by its parent: a span, a tab), whether it has panel rows, and its code.
fn widget_states(ty: &str, kinds: &std::collections::HashMap<&'static str, Kind>) -> ([State; 5], String) {
    // The Scaffold, its parts and a placeholder are the page's (its settings, its slots).
    let page_part = matches!(ty, "Scaffold" | "AppBar" | "Drawer" | "EndDrawer" | "FloatingActionButton" | "PlaceholderWidget");
    let Some(kind) = kinds.get(ty).copied() else {
        return if page_part { ([State::Yes, State::Yes, State::Yes, State::Yes, State::Yes], "a part of the page (Page::slots, page settings)".into()) }
            else { ([State::No; 5], "no FullApp kind: a labelled box".into()) };
    };
    let Some(spec) = crate::widgets::spec(kind) else { return ([State::Yes, State::No, State::No, State::No, State::No], format!("{kind:?} has no registry entry")) };
    let by_parent = matches!(kind, Kind::RichTextSpan | Kind::Tab | Kind::DataTableHeader | Kind::SlidableActionWidget);
    let drawn = if spec.build.is_some() || by_parent { State::Yes } else { State::No };
    let panel = if !spec.panel.is_empty() || !spec.props.is_empty() || !spec.rows.is_empty() || !spec.sections.is_empty() { State::Yes } else { State::No };
    ([State::Yes, drawn, drawn, panel, State::Yes], format!("{kind:?}{}", if by_parent { ", drawn and exported by its parent" } else { "" }))
}

// ---------------------------------------------------------------- the report

pub fn run(args: &[String]) -> Result<(), String> {
    let value = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned();
    let dir = value("--conformity").ok_or("--conformity <marketplace-local | folder of zips>")?;
    let only: Vec<String> = value("--only").map(|s| s.split(',').map(str::to_string).collect()).unwrap_or_default();
    let ui = !args.iter().any(|a| a == "--no-ui");
    let limit: usize = value("--limit").and_then(|l| l.parse().ok()).unwrap_or(usize::MAX);
    // The editor drawn for each measure holds a template's pictures: a few at a time (12 ran this machine out of memory).
    let jobs_n: usize = value("--jobs").and_then(|j| j.parse().ok())
        .unwrap_or_else(|| (std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4) / 3).clamp(1, 6));
    let paths: Vec<Source> = Source::all(Path::new(&dir))?.into_iter().filter(|s| only.is_empty() || only.contains(&s.id())).collect();
    crate::model::ids_from(ID_FLOOR);
    let began = std::time::Instant::now();
    // 1. What the archives hold.
    let inv = Mutex::new(Inventory::default());
    let next = AtomicUsize::new(0);
    std::thread::scope(|s| for _ in 0..jobs_n { s.spawn(|| while let Some(p) = paths.get(next.fetch_add(1, Ordering::SeqCst)) { scan(p, &inv) }); });
    let inv = inv.into_inner().unwrap();
    println!("{} templates: {} widget types, {} properties, {} triggers, {} actions, {} value sources ({:.0} s)", paths.len(), inv.widgets.len(),
        inv.props.len(), inv.triggers.len(), inv.actions.len(), inv.sources.len(), began.elapsed().as_secs_f32());
    // 2. The rows, and what to measure of each.
    let kinds = crate::ff_import::kinds();
    let mut rows = vec![];
    let mut jobs = vec![];
    let row = |family: &'static str, name: String, t: &Tally| Row { family, name, templates: t.templates.len(), occurrences: t.occurrences,
        read: State::Na, canvas: State::Na, preview: State::Na, panel: State::Na, export: State::Na, note: String::new() };
    for (ty, t) in &inv.widgets {
        let mut r = row("widget", ty.clone(), t);
        let ([a, b, p, c, d], note) = widget_states(ty, &kinds);
        (r.read, r.canvas, r.preview, r.panel, r.export, r.note) = (a, b, p, c, d, note);
        rows.push(r);
    }
    const PROPERTY: &[Change] = &[Change::Observed, Change::Perturb, Change::Remove];
    const REMOVE: &[Change] = &[Change::Remove];
    for ((ty, name), t) in &inv.props {
        if jobs.len() >= limit { break }
        jobs.push(Job { row: rows.len(), name: format!("{ty}.{name}"), sites: t.sites(), observed: t.observed(), changes: PROPERTY, canvas: true, tab: crate::app::RightTab::Properties });
        rows.push(row("property", format!("{ty}.{name}"), t));
    }
    for (name, t) in &inv.triggers {
        jobs.push(Job { row: rows.len(), name: name.clone(), sites: t.site.clone().into_iter().collect(), observed: vec![], changes: REMOVE, canvas: false, tab: crate::app::RightTab::Actions });
        rows.push(row("trigger", name.clone(), t));
    }
    for (name, t) in &inv.actions {
        jobs.push(Job { row: rows.len(), name: name.clone(), sites: t.site.clone().into_iter().collect(), observed: vec![], changes: REMOVE, canvas: false, tab: crate::app::RightTab::Actions });
        rows.push(row("action", name.clone(), t));
    }
    for (name, t) in &inv.sources {
        // The bound value removed: what it gave is gone. In up to three of the places it is used.
        let sites = t.sites();
        let canvas = sites.first().is_some_and(|site| site.file.contains("/node/") && !site.file.contains("/trigger_actions/"));
        jobs.push(Job { row: rows.len(), name: name.clone(), sites, observed: vec![], changes: REMOVE, canvas, tab: if canvas { crate::app::RightTab::Properties } else { crate::app::RightTab::Actions } });
        rows.push(row("source", name.clone(), t));
    }
    // 3. Measured, by template (its imports made once); what isn't read at its first site, at the next one.
    let mut pending: Vec<&Job> = jobs.iter().collect();
    for attempt in 0..3 {
        let mut by_template: BTreeMap<String, (Source, Vec<(&Job, &Site)>)> = BTreeMap::new();
        for j in &pending {
            let Some(site) = j.sites.get(attempt) else { continue };
            by_template.entry(site.template.id()).or_insert_with(|| (site.template.clone(), vec![])).1.push((*j, site));
        }
        if by_template.is_empty() { break }
        let groups: Vec<_> = by_template.into_values().collect();
        let total: usize = groups.iter().map(|(_, js)| js.len()).sum();
        let results = Mutex::new(vec![]);
        let next = AtomicUsize::new(0);
        let done = AtomicUsize::new(0);
        std::thread::scope(|s| for _ in 0..jobs_n {
            s.spawn(|| while let Some((t, js)) = groups.get(next.fetch_add(1, Ordering::SeqCst)) {
                // A template that panics is that template's rows left unmeasured, not the inventory's end.
                if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| measure(t, js, ui, &results))).is_err() {
                    for (j, _) in js { results.lock().unwrap().push((j.row, [State::Na; 5], format!("{}: the measure panicked", t.id()))); }
                }
                let n = done.fetch_add(js.len(), Ordering::SeqCst) + js.len();
                if n * 20 / total.max(1) != (n - js.len()) * 20 / total.max(1) { println!("  {n}/{total} measured, pass {} ({:.0} s)", attempt + 1, began.elapsed().as_secs_f32()); }
            });
        });
        for (i, [a, b, p, c, d], note) in results.into_inner().unwrap() {
            let r = &mut rows[i];
            // Another site's measure counts once it reads the change where the first didn't, or exports it where the
            // first didn't (a setting measured under a switch that is off there: a hover colour without the hover
            // style); the first one's stays otherwise.
            if attempt == 0 || (a == State::Yes && (r.read != State::Yes || (r.export == State::No && d == State::Yes))) {
                (r.read, r.canvas, r.preview, r.panel, r.export, r.note) = (a, b, p, c, d, note);
            }
        }
        pending.retain(|j| (rows[j.row].read == State::No || rows[j.row].export == State::No) && matches!(rows[j.row].family, "property" | "source"));
    }
    // 4. The table.
    let mut md = String::from("| family | name | templates | occurrences | a read | b canvas | b preview | c panel | d export | note |\n|---|---|---:|---:|:-:|:-:|:-:|:-:|:-:|---|\n");
    for r in &rows {
        md.push_str(&format!("| {} | `{}` | {} | {} | {} | {} | {} | {} | {} | {} |\n", r.family, r.name.replace('|', "\\|"), r.templates, r.occurrences,
            r.read.mark(), r.canvas.mark(), r.preview.mark(), r.panel.mark(), r.export.mark(), r.note.replace('|', "\\|")));
    }
    let mut summary: BTreeMap<&str, [[usize; 4]; 5]> = BTreeMap::new();
    for r in &rows {
        let s = summary.entry(r.family).or_default();
        for (i, st) in [r.read, r.canvas, r.preview, r.panel, r.export].into_iter().enumerate() {
            s[i][match st { State::Yes => 0, State::No => 1, State::Unstable => 2, State::Na => 3 }] += 1;
        }
    }
    println!("\nby family: ✓ / ✗ / ~ (unstable) / · (not measured), for a read, b canvas, b preview, c panel, d export");
    for (f, s) in &summary {
        let cells: Vec<String> = s.iter().map(|c| format!("{}/{}/{}/{}", c[0], c[1], c[2], c[3])).collect();
        println!("  {f:9} {}", cells.join("  "));
    }
    println!("\nnot read (by occurrences):");
    let mut missing: Vec<&Row> = rows.iter().filter(|r| r.read == State::No).collect();
    missing.sort_by(|a, b| b.occurrences.cmp(&a.occurrences));
    for r in missing.iter().take(60) { println!("  {:6} {:4}  {} {} — {}", r.occurrences, r.templates, r.family, r.name, r.note); }
    println!("\nread but not exported (by occurrences):");
    let mut missing: Vec<&Row> = rows.iter().filter(|r| r.read == State::Yes && r.export == State::No).collect();
    missing.sort_by(|a, b| b.occurrences.cmp(&a.occurrences));
    for r in missing.iter().take(60) { println!("  {:6} {:4}  {} {} — {}", r.occurrences, r.templates, r.family, r.name, r.note); }
    if let Some(out) = value("--markdown") { std::fs::write(&out, md).map_err(|e| format!("{out}: {e}"))?; }
    if let Some(out) = value("--json") {
        std::fs::write(&out, serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())?).map_err(|e| format!("{out}: {e}"))?;
    }
    println!("\n{} rows in {:.0} s", rows.len(), began.elapsed().as_secs_f32());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_property_path_stops_at_its_value() {
        let v = json!({"text": {"themeStyle": "BODY_MEDIUM", "fontSizeValue": {"inputValue": 16}, "textValue": {"inputValue": "Hi"}}, "padding": {}, "list": [{"a": 1}]});
        let mut out = vec![];
        property_paths(&v, &mut vec![], &mut out);
        let names: Vec<String> = out.iter().map(|p| path_name(p)).collect();
        assert_eq!(names, ["list[].a", "text.fontSizeValue", "text.textValue", "text.themeStyle"]);
    }

    #[test]
    fn ids_are_numbered_in_order() {
        let a = json!({"id": ID_FLOOR + 5, "refs": [ID_FLOOR + 9, 3], "text": format!("{{{{w{}}}}}", ID_FLOOR + 5)});
        let b = json!({"id": ID_FLOOR + 50, "refs": [ID_FLOOR + 77, 3], "text": format!("{{{{w{}}}}}", ID_FLOOR + 50)});
        assert_eq!(normal(&a), normal(&b));
        assert_ne!(normal(&a), normal(&json!({"id": ID_FLOOR + 5, "refs": [ID_FLOOR + 9, 4]})));
    }

    #[test]
    fn a_value_is_perturbed_where_it_is_typed() {
        let mut v = json!({"inputValue": 16});
        assert!(perturb(&mut v));
        assert_eq!(v, json!({"inputValue": 23}));
        let mut o = json!({"inputValue": 1});
        assert!(perturb(&mut o));
        assert_eq!(o, json!({"inputValue": 0.5}));
        let mut c = json!({"inputValue": {"themeColor": "PRIMARY"}});
        assert!(perturb(&mut c));
        assert_eq!(c, json!({"inputValue": {"themeColor": "ERROR"}}));
        let mut e = json!("SOME_ENUM");
        assert!(!perturb(&mut e));
    }

    #[test]
    fn a_property_is_measured_where_its_value_isnt_the_common_one() {
        let site = |id: &str, size: usize| Site { template: Source::Template(std::path::PathBuf::from("/x"), id.into()), size, file: "f.yaml".into(),
            path: vec!["props".into(), "a".into()], key: "k".into() };
        let mut t = Tally::default();
        t.add("a", site("a", 3), Some("1".into()));
        t.add("b", site("b", 5), Some("1".into()));
        t.add("c", site("c", 9), Some("2".into()));
        let sites = t.sites();
        assert_eq!(sites.len(), 1);
        assert_eq!(sites[0].template.id(), "c");
        assert_eq!(t.observed(), vec![json!(1), json!(2)]);
        let mut files = BTreeMap::new();
        files.insert("f.yaml".to_string(), json!({"props": {"a": {"inputValue": 2}}}).to_string());
        let out = mutate(&files, &sites[0], Change::Observed, &t.observed()).unwrap();
        assert_eq!(crate::ff_import::yaml(&out, "f.yaml").unwrap(), json!({"props": {"a": {"inputValue": 1}}}));
    }

    #[test]
    fn a_picture_is_told_by_what_it_holds() {
        let mut m = egui::Mesh::with_texture(egui::TextureId::Managed(3));
        m.add_rect_with_uv(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(4.0, 4.0)), egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
        let shape = egui::Shape::mesh(m);
        let a: std::collections::HashMap<egui::TextureId, u64> = [(egui::TextureId::Managed(3), 1u64)].into();
        let b: std::collections::HashMap<egui::TextureId, u64> = [(egui::TextureId::Managed(3), 2u64)].into();
        assert_ne!(fingerprint(&shape, &a), fingerprint(&shape, &b));
    }

    #[test]
    fn an_action_is_named_by_its_kind_and_type() {
        let a = json!({"key": "x", "auth": {"type": "LOGIN"}});
        assert_eq!(action_name(a.as_object().unwrap()).unwrap().0, "auth:LOGIN");
        let n = json!({"key": "x", "navigate": {"isNavigateBack": true}});
        assert_eq!(action_name(n.as_object().unwrap()).unwrap().0, "navigate");
    }

    #[test]
    fn a_bound_value_is_perturbed_in_its_values_not_its_names() {
        let mut v = json!({"variable": {"functionCall": {"condition": {"relation": "EQUAL_TO"}, "values": [
            {"variable": {"baseVariable": {"localState": {"fieldIdentifier": {"name": "escolhaTrue"}}}, "source": "LOCAL_STATE"}},
            {"inputValue": {"serializedValue": "true"}}]}, "source": "FUNCTION_CALL"}});
        assert!(perturb(&mut v));
        assert_eq!(v.pointer("/variable/functionCall/values/0/variable/baseVariable/localState/fieldIdentifier/name"), Some(&json!("escolhaTrue")));
        assert_eq!(v.pointer("/variable/functionCall/values/1/inputValue/serializedValue"), Some(&json!("true ✱")));
    }

    #[test]
    fn a_setting_flutterflow_doesnt_write_there_isnt_measured() {
        let mut field = Node::new(Kind::TextField);
        field.props.text_field_mut().border_type = "None".into();
        assert!(not_written_here(&field, "TextField.textField.inputDecoration.borderRadius.allValue").is_some());
        assert!(not_written_here(&field, "TextField.textField.inputDecoration.focusBorderColorValue").is_some());
        field.props.text_field_mut().border_type = "Outline".into();
        assert!(not_written_here(&field, "TextField.textField.inputDecoration.focusBorderColorValue").is_none());
        let mut view = Node::new(Kind::PageView);
        view.props.page_view_mut().show_indicator = false;
        assert!(not_written_here(&view, "PageView.pageView.indicatorOptions.dotWidthValue").is_some());
        assert!(not_written_here(&view, "PageView.pageView.indicatorOptions.hasIndicator").is_none());
        let mut chart = Node::new(Kind::Chart);
        chart.props.spec.insert("type".into(), "Bar".into());
        assert!(not_written_here(&chart, "Chart.chart.lineChart.lines[].curvedValue").is_some());
        assert!(not_written_here(&chart, "Chart.chart.barChart.barBorderRadius.allValue").is_none());
        // Under the second child of a generated Column: not in the code.
        let mut p = Project::blank("t");
        let mut column = Node::new(Kind::Column);
        column.inspector.dynamic = Some(Default::default());
        let (first, second) = (Node::new(Kind::Text), Node::new(Kind::Button));
        let (first_id, second_id) = (first.id, second.id);
        column.children = vec![first, second];
        p.pages[0].root.children.push(column);
        assert!(!after_first_generated(&p, first_id) && after_first_generated(&p, second_id));
    }
}
