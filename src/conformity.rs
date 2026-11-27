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
//! `fullapp --conformity <folder of zips> [--only <id>,…] [--jobs <n>] [--json <report.json>] [--markdown <file.md>]
//!  [--no-ui] [--limit <n>]`
//!
//! `--no-ui` leaves out (b) and (c) (no frames drawn); `--limit <n>` measures the first n properties only.

use crate::model::{Kind, Node, Project};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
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
    template: PathBuf,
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
}

impl Tally {
    fn add(&mut self, template: &str, site: Site) {
        self.templates.insert(template.to_string());
        self.occurrences += 1;
        if self.site.as_ref().is_none_or(|s| site.size < s.size) { self.site = Some(site); }
    }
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

fn scan(path: &Path, inv: &Mutex<Inventory>) {
    let Ok(files) = crate::ff_import::read_archive(path) else { return };
    let template = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let size = files.len();
    let mut local = Inventory::default();
    for name in files.keys().filter(|n| n.ends_with(".yaml")) {
        let Some(v) = crate::ff_import::yaml(&files, name) else { continue };
        let in_tree = name.contains("/node/") && !name.contains("/trigger_actions/");
        let key = name.rsplit("/node/id-").next().and_then(|r| r.split(['/', '.']).next()).unwrap_or_default().to_string();
        let at = |p: Vec<String>| Site { template: path.to_path_buf(), size, file: name.clone(), path: p, key: key.clone() };
        if in_tree {
            if let Some(ty) = v.get("type").and_then(Value::as_str) {
                local.widgets.entry(ty.to_string()).or_default().add(&template, at(vec![]));
                let mut paths = vec![];
                if let Some(props) = v.get("props") { property_paths(props, &mut vec![], &mut paths); }
                let mut seen = BTreeSet::new();
                for p in paths {
                    let name = path_name(&p);
                    if !seen.insert(name.clone()) { continue }
                    let mut full = vec!["props".to_string()];
                    full.extend(p);
                    local.props.entry((ty.to_string(), name)).or_default().add(&template, at(full));
                }
            }
        }
        if name.contains("/trigger_actions/") {
            if let Some(t) = v.pointer("/trigger/triggerType").and_then(Value::as_str) {
                local.triggers.entry(t.to_string()).or_default().add(&template, at(vec![]));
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
                            local.actions.entry(n).or_default().add(&template, at(q));
                        }
                    }
                    if let Some(Value::String(s)) = o.get("source") {
                        if s.chars().all(|c| c.is_ascii_uppercase() || c == '_') && o.len() > 1 && p.last().is_some_and(|l| l == "variable") {
                            local.sources.entry(s.clone()).or_default().add(&template, at(p.clone()));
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

/// The exported code of a page or a component (its file).
fn code(p: &Project, o: Owner) -> String {
    let file = std::panic::catch_unwind(|| match o {
        Owner::Page(id) => p.page(id).map(|page| crate::codegen::page_file(p, page).text),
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
        let mut out = frame(&ctx, &mut app);
        for _ in 0..2 { out = frame(&ctx, &mut app); }
        let (mut canvas, mut panel) = (std::collections::hash_map::DefaultHasher::new(), std::collections::hash_map::DefaultHasher::new());
        let dump = std::env::var("FULLAPP_CONFORMITY_DUMP").ok();
        let mut lines = vec![];
        for s in &out.shapes {
            let r = s.shape.visual_bounding_rect();
            if !r.is_finite() { continue }
            let text = blank_ids(&fingerprint(&s.shape));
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
fn fingerprint(shape: &egui::Shape) -> String {
    match shape {
        egui::Shape::Vec(v) => v.iter().map(fingerprint).collect::<Vec<_>>().join(";"),
        egui::Shape::Text(t) => {
            let formats: Vec<String> = t.galley.job.sections.iter().map(|s| format!("{:?}/{:?}/{:?}", s.format.font_id, s.format.color, s.format.underline)).collect();
            format!("T{:?} {:?} {:?} {:?} {:?} {}", t.pos, t.galley.job.text, t.galley.size(), t.override_text_color, t.angle, formats.join(","))
        }
        egui::Shape::Mesh(m) => {
            let v: Vec<String> = m.vertices.iter().map(|v| format!("{:.1},{:.1},{:?}", v.pos.x, v.pos.y, v.color)).collect();
            format!("M{} {}", m.indices.len(), v.join(" "))
        }
        egui::Shape::Callback(c) => format!("C{:?}", c.rect),
        other => {
            let d = format!("{other:?}");
            // A rectangle's picture: its texture's number left out.
            match d.find("fill_texture_id") { Some(i) => d[..i].to_string(), None => d }
        }
    }
}

/// How one occurrence is changed.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Change {
    /// Its value moved (a number, a flag, a colour, a text).
    Perturb,
    /// Its value removed.
    Remove,
}

/// A JSON value perturbed in place: false when it has nothing to perturb.
fn perturb(v: &mut Value) -> bool {
    match v {
        Value::Bool(b) => { *b = !*b; true }
        Value::Number(n) => {
            // An opacity, a fraction (0 … 1): halved; a size, a count: moved by 7.
            *v = match (n.as_i64(), n.as_f64().unwrap_or(0.0)) {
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
        Value::String(s) => { s.push_str(" ✱"); true }
        Value::Object(o) => {
            // The typed value first, then the colour, then any setting.
            for k in ["inputValue", "mostRecentInputValue", "value", "themeColor", "textValue", "translatableText"] {
                if let Some(x) = o.get_mut(k) { if perturb(x) { return true } }
            }
            o.values_mut().any(perturb)
        }
        Value::Array(a) => a.first_mut().is_some_and(perturb),
        Value::Null => false,
    }
}

/// `files` with the occurrence at `site` changed: None when it can't be.
fn mutate(files: &BTreeMap<String, String>, site: &Site, change: Change) -> Option<BTreeMap<String, String>> {
    let mut out = files.clone();
    if site.path.is_empty() {
        // The whole file (a trigger): removed.
        if change == Change::Perturb { return None }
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
        (Change::Perturb, Value::Object(o)) => { if !perturb(o.get_mut(last)?) { return None } }
        (Change::Perturb, Value::Array(a)) => { if !perturb(a.get_mut(last.parse::<usize>().ok()?)?) { return None } }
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
    site: Site,
    /// The changes to try, in order, until one is read.
    changes: &'static [Change],
    /// Drawn on the canvas (widgets' properties, sources), shown in the panel's `tab`.
    canvas: bool,
    tab: crate::app::RightTab,
}

/// The states of each job of one template.
fn measure(template: &Path, jobs: &[&Job], ui: bool, results: &Mutex<Vec<(usize, [State; 5], String)>>) {
    let Ok(files) = crate::ff_import::read_archive(template) else { return };
    let cache = template.parent().and_then(Path::parent).map(|root| root.join("template-assets")).filter(|c| c.join("index.json").is_file());
    let cache = cache.as_deref();
    let (Some(base), Some(again)) = (import(&files, cache), import(&files, cache)) else {
        for j in jobs { results.lock().unwrap().push((j.row, [State::Na; 5], "the template doesn't import".into())) }
        return;
    };
    let whole_stable = base.whole == again.whole;
    for job in jobs {
        let mut states = [State::Na; 5];
        let mut note = String::new();
        let Some((owner, id)) = locate(&base, &job.site.key) else {
            // Outside the widgets (the app state, an action block, the authentication): the project and all its code.
            results.lock().unwrap().push((job.row, app_level(&files, cache, &base, &again, whole_stable, job), format!("{}: {} (the app's)", stem(template), job.site.file)));
            continue;
        };
        let name = owner_name(&base.project, owner);
        let node_of = |s: &Snapshot| -> String {
            let Some((_, Some(id))) = locate(s, &job.site.key) else { return String::new() };
            crate::app::find_node(&s.project, id).and_then(|n| { let mut v = serde_json::to_value(n).ok()?; v.as_object_mut()?.remove("children"); Some(normal(&v)) }).unwrap_or_default()
        };
        let base_code = code(&base.project, owner);
        let code_stable = same_owner(&again.project, &name).is_some_and(|o| code(&again.project, o) == base_code);
        let mut read = None;
        for change in job.changes {
            let Some(files2) = mutate(&files, &job.site, *change) else { continue };
            let Some(m) = import(&files2, cache) else { note = format!("{}: {change:?} makes the import fail", stem(template)); continue };
            let differs = if whole_stable { m.whole != base.whole } else { node_of(&m) != node_of(&base) };
            if differs { read = Some((*change, m)); break }
            note = format!("{}: {:?} changes nothing", stem(template), job.changes);
        }
        let Some((change, m)) = read else {
            states[0] = if whole_stable || id.is_some() { State::No } else { State::Unstable };
            results.lock().unwrap().push((job.row, states, note));
            continue;
        };
        states[0] = State::Yes;
        note = format!("{}: {change:?} at {} ({name})", stem(template), job.site.key);
        let m_owner = same_owner(&m.project, &name);
        states[4] = match m_owner {
            None => State::Yes,
            Some(o) if !code_stable => { let _ = o; State::Unstable }
            Some(o) => if code(&m.project, o) != base_code { State::Yes } else { State::No },
        };
        if ui {
            let m_id = locate(&m, &job.site.key).and_then(|(_, i)| i);
            let pair = |s: &Snapshot, o: Owner, i: Option<u64>, preview: bool| drawn(&s.project, o, i, job.tab, preview);
            let again_owner = same_owner(&again.project, &name).unwrap_or(owner);
            let again_id = locate(&again, &job.site.key).and_then(|(_, i)| i);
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
fn app_level(files: &BTreeMap<String, String>, cache: Option<&Path>, base: &Snapshot, again: &Snapshot, whole_stable: bool, job: &Job) -> [State; 5] {
    let all = |p: &Project| blank_ids(&std::panic::catch_unwind(|| crate::codegen::all_files(p).into_iter().map(|f| f.text).collect::<Vec<_>>().join("\n")).unwrap_or_default());
    for change in job.changes {
        let Some(files2) = mutate(files, &job.site, *change) else { continue };
        let Some(m) = import(&files2, cache) else { continue };
        if m.whole == base.whole { continue }
        let code = all(&base.project);
        let export = if all(&again.project) != code { State::Unstable } else if all(&m.project) != code { State::Yes } else { State::No };
        return [State::Yes, State::Na, State::Na, State::Na, export];
    }
    [if whole_stable { State::No } else { State::Unstable }, State::Na, State::Na, State::Na, State::Na]
}

fn stem(p: &Path) -> String {
    p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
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
    let dir = value("--conformity").ok_or("--conformity <folder of zips>")?;
    let only: Vec<String> = value("--only").map(|s| s.split(',').map(str::to_string).collect()).unwrap_or_default();
    let ui = !args.iter().any(|a| a == "--no-ui");
    let limit: usize = value("--limit").and_then(|l| l.parse().ok()).unwrap_or(usize::MAX);
    // The editor drawn for each measure holds a template's pictures: a few at a time (12 ran this machine out of memory).
    let jobs_n: usize = value("--jobs").and_then(|j| j.parse().ok())
        .unwrap_or_else(|| (std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4) / 3).clamp(1, 6));
    let mut paths: Vec<_> = std::fs::read_dir(&dir).map_err(|e| format!("{dir}: {e}"))?.flatten().map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "zip"))
        .filter(|p| only.is_empty() || p.file_stem().is_some_and(|s| only.iter().any(|o| o == &*s.to_string_lossy())))
        .collect();
    paths.sort();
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
    const PROPERTY: &[Change] = &[Change::Perturb, Change::Remove];
    const REMOVE: &[Change] = &[Change::Remove];
    for ((ty, name), t) in &inv.props {
        if jobs.len() >= limit { break }
        jobs.push(Job { row: rows.len(), site: t.site.clone().unwrap(), changes: PROPERTY, canvas: true, tab: crate::app::RightTab::Properties });
        rows.push(row("property", format!("{ty}.{name}"), t));
    }
    for (name, t) in &inv.triggers {
        jobs.push(Job { row: rows.len(), site: t.site.clone().unwrap(), changes: REMOVE, canvas: false, tab: crate::app::RightTab::Actions });
        rows.push(row("trigger", name.clone(), t));
    }
    for (name, t) in &inv.actions {
        jobs.push(Job { row: rows.len(), site: t.site.clone().unwrap(), changes: REMOVE, canvas: false, tab: crate::app::RightTab::Actions });
        rows.push(row("action", name.clone(), t));
    }
    for (name, t) in &inv.sources {
        // The bound value removed: what it gave is gone.
        let mut site = t.site.clone().unwrap();
        let canvas = site.file.contains("/node/") && !site.file.contains("/trigger_actions/");
        let _ = &mut site;
        jobs.push(Job { row: rows.len(), site, changes: REMOVE, canvas, tab: if canvas { crate::app::RightTab::Properties } else { crate::app::RightTab::Actions } });
        rows.push(row("source", name.clone(), t));
    }
    // 3. Measured, by template (its imports made once).
    let mut by_template: BTreeMap<PathBuf, Vec<&Job>> = BTreeMap::new();
    for j in &jobs { by_template.entry(j.site.template.clone()).or_default().push(j); }
    let groups: Vec<_> = by_template.into_iter().collect();
    let results = Mutex::new(vec![]);
    let next = AtomicUsize::new(0);
    let done = AtomicUsize::new(0);
    std::thread::scope(|s| for _ in 0..jobs_n {
        s.spawn(|| while let Some((t, js)) = groups.get(next.fetch_add(1, Ordering::SeqCst)) {
            // A template that panics is that template's rows left unmeasured, not the inventory's end.
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| measure(t, js, ui, &results))).is_err() {
                for j in js { results.lock().unwrap().push((j.row, [State::Na; 5], format!("{}: the measure panicked", stem(t)))); }
            }
            let n = done.fetch_add(js.len(), Ordering::SeqCst) + js.len();
            if n * 20 / jobs.len().max(1) != (n - js.len()) * 20 / jobs.len().max(1) { println!("  {n}/{} measured ({:.0} s)", jobs.len(), began.elapsed().as_secs_f32()); }
        });
    });
    for (i, [a, b, p, c, d], note) in results.into_inner().unwrap() {
        let r = &mut rows[i];
        (r.read, r.canvas, r.preview, r.panel, r.export, r.note) = (a, b, p, c, d, note);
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
    fn an_action_is_named_by_its_kind_and_type() {
        let a = json!({"key": "x", "auth": {"type": "LOGIN"}});
        assert_eq!(action_name(a.as_object().unwrap()).unwrap().0, "auth:LOGIN");
        let n = json!({"key": "x", "navigate": {"isNavigateBack": true}});
        assert_eq!(action_name(n.as_object().unwrap()).unwrap().0, "navigate");
    }
}
