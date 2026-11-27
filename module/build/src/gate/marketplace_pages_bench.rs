//! The local marketplace's pages import bench (`fullapp --marketplace-pages-bench <marketplace-local | folder of zips>
//! [--assets <cache>] [--json <report.json>]`): every template of the marketplace folder (its source decoded and
//! migrated by FullApp, `marketplace_import`), or every archive of a folder, imported as « Clone for Free » does
//! (`ff_import::marketplace_project_at`), and what the import gave or missed, by template:
//!
//! - pages, components, widgets, actions (and those left out);
//! - widget types kept as a labelled box (`unknown`);
//! - property groups of a widget no reader reads (« blur », « transform »…): its settings are lost on the canvas;
//! - fields left in an old form (`legacy*`) outside the actions, and the values the migration couldn't place
//!   (`fullapp-migration.json`, written by `marketplace_import::migrate`);
//! - texts left at a new widget's default (« Hello World », « Button ») that the archive doesn't say: data lost;
//! - pictures, animations and fonts that aren't a file on this computer (cloning works without network), apart from
//!   those whose address is dead (`<assets>/errors.json`, `marketplace_import::assets`).
use crate::import::flutterflow as ff_import;
use crate::gate::marketplace_bench::Source;
use crate::core::model::{Kind, Node, Project};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The property groups (`props.<group>`) some reader reads (ff_import::Reader::apply and common).
const READ: &[&str] = &[
    "padding", "visibility", "expanded", "alignment", "opacity", "text", "button", "container", "column", "row", "stack", "icon",
    "iconButton", "image", "textField", "listView", "gridView", "divider", "card", "richTextSpan", "richText", "spacer", "wrap",
    "switchWidget", "progressBar", "dropDown", "choiceChips", "listTile", "expandable", "pageView", "webView", "lottieAnimation",
    "scaffold", "appBar", "responsiveVisibility",
    // ff_import_widgets
    "hero", "tab", "tabBar", "verticalDivider", "checkbox", "checkboxListTile", "switchListTile", "markdown", "ratingBar",
    "slider", "badge", "blur", "transform", "toggleIcon", "carousel", "staggeredView", "countController", "videoPlayer",
    "mediaDisplay", "timer", "pinCode", "tooltip", "radioButton", "checkboxGroup", "barcode", "calendar", "signature",
    "aspectRatio", "floatingActionButton", "drawer", "htmlView", "placePicker", "youtubePlayer", "flippableCard", "swipeableStack",
    "languageSelector", "audioPlayer", "pdfViewer", "staticMap", "stickyHeader", "googleMap", "chart", "shaderFill",
    "shaderWrapper", "riveAnimation", "creditCardForm", "draggable", "dragTarget", "slidableActionWidget",
];
/// Groups that hold nothing the canvas shows (where it's visible on which screen size, a placeholder's slot…).
const NEUTRAL: &[&str] = &["placeholderWidget", "platformType", "queryLoadingWidget", "emptyListWidget", "themeOverrides", "conditionalBuilder", "mouseRegion", "form", "flex", "animatedAlignment"];

#[derive(Default)]
struct Bench {
    name: String,
    pages: usize,
    components: usize,
    widgets: usize,
    actions: usize,
    actions_left_out: usize,
    unknown: BTreeMap<String, usize>,
    unread: BTreeMap<String, usize>,
    legacy_left: BTreeMap<String, usize>,
    lost: BTreeMap<String, usize>,
    default_texts: Vec<String>,
    bound_labels: usize,
    images: usize,
    missing: BTreeSet<String>,
    streamed: usize,
    dead: BTreeSet<String>,
    error: Option<String>,
    /// The archive's widgets the import left out of the project, by type (`ff_import::Report::unplaced`).
    unplaced: BTreeMap<String, usize>,
}

fn walk_json(v: &Value, parent: &str, f: &mut dyn FnMut(&str, &str, &Value)) {
    match v {
        // The actions are marketplace_import::logic's and ff_import_actions' (their own bench).
        Value::Object(o) => for (k, x) in o { if k == "legacyActions" { continue; } f(parent, k, x); walk_json(x, k, f) },
        Value::Array(a) => for x in a { walk_json(x, parent, f) },
        _ => {}
    }
}

/// Whether `path` is a picture the canvas can draw without network.
fn local(path: &str) -> bool {
    !path.is_empty() && !path.starts_with("http") && Path::new(path).is_file()
}

fn nodes(project: &Project) -> Vec<&Node> {
    let mut out = vec![];
    // The pages' bodies and slots (AppBar, FAB, drawers: `Page::slots`), the components.
    for root in project.roots() { root.walk(&mut |n| out.push(n as *const Node)); }
    // SAFETY: the pointers are into `project`, borrowed for the result's lifetime and not changed meanwhile.
    out.into_iter().map(|n| unsafe { &*n }).collect()
}

fn bench(source: &Source, assets: Option<&Path>, dead: &BTreeSet<String>) -> Bench {
    let mut b = Bench { name: source.id(), ..Default::default() };
    let files = match source.files() { Ok(f) => f, Err(e) => { b.error = Some(e); return b } };
    // What the archive holds: property groups unread, old fields left, what the migration couldn't place.
    for (name, text) in &files {
        if name == "fullapp-migration.json" {
            if let Ok(v) = serde_json::from_str::<Value>(text) {
                if let Some(Value::Object(lost)) = v.get("lost") { for (k, n) in lost { *b.lost.entry(k.clone()).or_default() += n.as_u64().unwrap_or(1) as usize; } }
            }
            continue;
        }
        if !name.ends_with(".yaml") || name.contains("/trigger_actions/") || !(name.starts_with("page/") || name.starts_with("component/") || name.starts_with("theme") || name.starts_with("nav-bar") || name.starts_with("app-bar")) { continue; }
        let Ok(v) = crate::editor::data::yaml_edit::to_json(text) else { continue };
        walk_json(&v, "", &mut |parent, key, _| {
            if key.starts_with("legacy") && !key.ends_with("Value") && key != "legacyPageKeyOrder" { *b.legacy_left.entry(format!("{parent}.{key}")).or_default() += 1; }
        });
        if let (Some(Value::Object(props)), true) = (v.get("props"), name.contains("/node/")) {
            let ty = v.get("type").and_then(Value::as_str).unwrap_or("?");
            for group in props.keys() {
                if !READ.contains(&group.as_str()) && !NEUTRAL.contains(&group.as_str()) { *b.unread.entry(format!("{ty}.{group}")).or_default() += 1; }
            }
        }
    }
    let (project, report) = match ff_import::marketplace_project_at(&files, assets) { Ok(r) => r, Err(e) => { b.error = Some(e); return b } };
    b.pages = report.pages;
    b.components = report.components;
    b.widgets = report.widgets;
    b.actions = report.actions;
    b.actions_left_out = report.actions_skipped;
    b.unknown = report.unknown.clone();
    b.bound_labels = report.placeholders;
    b.unplaced = report.unplaced.clone();
    let all_text: String = files.values().map(String::as_str).collect();
    let check = |b: &mut Bench, path: &str| {
        if path.is_empty() { return; }
        b.images += 1;
        if local(path) { return; }
        // Sounds and videos are played from their address, not cached (marketplace_import::assets).
        let lower = path.split(['?', '#']).next().unwrap_or("").to_lowercase();
        if [".mp4", ".mov", ".webm", ".m4v", ".mp3", ".wav", ".m4a", ".aac", ".ogg", ".pdf"].iter().any(|e| lower.ends_with(e)) { b.streamed += 1; return; }
        // Not an address at all (« 500x500?pattern »: broken in the template itself) counts with the dead ones.
        let address = ["http://", "https://", "projects/", "teams/", "data:", "/"].iter().any(|p| path.starts_with(p));
        if !address || dead.contains(&ff_import::asset_reference(path)) { b.dead.insert(path.to_string()); } else { b.missing.insert(path.to_string()); }
    };
    for n in nodes(&project) {
        let p = &n.props;
        // A text at a new widget's default that the archive doesn't hold: its value was lost on the way.
        let default = Node::new(n.kind);
        let shown = p.text();
        if !shown.is_empty() && shown == default.props.text() && !all_text.contains(&format!("\"{shown}\"")) && !all_text.contains(&format!(": {shown}\n")) {
            b.default_texts.push(format!("{:?} « {shown} »", n.kind));
        }
        match n.kind {
            Kind::Image | Kind::CircleImage => {
                if !p.bindings.contains_key("image_path") && !p.spec.contains_key("image_unset") { check(&mut b, p.image_path()); }
                if let Some(shown) = p.spec.get("builder_image") { check(&mut b, shown); }
            }
            Kind::LottieAnimation => if let Some(path) = p.spec.get("path") { check(&mut b, path); },
            _ => {}
        }
        if n.kind == Kind::Container {
            let bg = p.container().background_image.clone();
            check(&mut b, &bg);
        }
    }
    for asset in &project.assets { check(&mut b, asset); }
    if let Some(fonts) = crate::core::project_setting::theme::TEXT_FONTS.parse::<BTreeMap<String, Vec<String>>>(&project) {
        for files in fonts.values() { for f in files { check(&mut b, f); } }
    }
    b
}

/// `fullapp --marketplace-pages-bench <marketplace-local | folder of zips> [--assets <folder>] [--json <file>] [--only <id>]`.
pub fn run(dir: &Path, assets: Option<&Path>, json_out: Option<&Path>, only: Option<&str>) -> Result<(), String> {
    let zips: Vec<Source> = Source::all(dir)?.into_iter().filter(|s| only.is_none_or(|o| s.id() == o)).collect();
    // A marketplace folder's own cache when none is given.
    let own = zips.first().filter(|s| matches!(s, Source::Template(..))).and_then(Source::cache);
    let assets = assets.or(own.as_deref());
    let dead: BTreeSet<String> = assets.and_then(|a| std::fs::read_to_string(a.join("errors.json")).ok())
        .and_then(|t| serde_json::from_str::<BTreeMap<String, Value>>(&t).ok()).map(|m| m.into_keys().collect()).unwrap_or_default();
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).min(12);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let results = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(zip) = zips.get(i) else { break };
                let r = bench(zip, assets, &dead);
                results.lock().unwrap().push(r);
            });
        }
    });
    let mut results = results.into_inner().unwrap();
    results.sort_by(|a, b| a.name.cmp(&b.name));
    let sum = |f: &dyn Fn(&Bench) -> usize| results.iter().map(f).sum::<usize>();
    let mut unknown: BTreeMap<String, usize> = BTreeMap::new();
    let mut unread: BTreeMap<String, usize> = BTreeMap::new();
    let mut legacy: BTreeMap<String, usize> = BTreeMap::new();
    let mut unplaced: BTreeMap<String, usize> = BTreeMap::new();
    for r in &results {
        for (k, n) in &r.unplaced { *unplaced.entry(k.clone()).or_default() += n; }
        for (k, n) in &r.unknown { *unknown.entry(k.clone()).or_default() += n; }
        for (k, n) in &r.unread { *unread.entry(k.clone()).or_default() += n; }
        for (k, n) in &r.legacy_left { *legacy.entry(k.clone()).or_default() += n; }
    }
    let top = |m: &BTreeMap<String, usize>| { let mut v: Vec<_> = m.iter().collect(); v.sort_by(|a, b| b.1.cmp(a.1)); v.into_iter().take(25).map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", ") };
    println!("{} templates ({} failed): {} pages, {} components, {} widgets, {} actions ({} left out)", results.len(), results.iter().filter(|r| r.error.is_some()).count(),
        sum(&|r| r.pages), sum(&|r| r.components), sum(&|r| r.widgets), sum(&|r| r.actions), sum(&|r| r.actions_left_out));
    println!("widgets kept as labelled boxes: {} ({})", unknown.values().sum::<usize>(), top(&unknown));
    println!("property groups unread: {} ({})", unread.values().sum::<usize>(), top(&unread));
    println!("widgets left out of the project: {} in {} templates ({})", unplaced.values().sum::<usize>(), results.iter().filter(|r| !r.unplaced.is_empty()).count(), top(&unplaced));
    println!("old fields left outside actions: {} ({})", legacy.values().sum::<usize>(), top(&legacy));
    println!("values the migration couldn't place: {}", sum(&|r| r.lost.values().sum()));
    println!("texts left at a new widget's default: {} in {} templates", sum(&|r| r.default_texts.len()), results.iter().filter(|r| !r.default_texts.is_empty()).count());
    println!("values shown as [name] (bound): {}", sum(&|r| r.bound_labels));
    println!("pictures, animations, fonts: {} — not on this computer: {} in {} templates, dead addresses: {}", sum(&|r| r.images), sum(&|r| r.missing.len()),
        results.iter().filter(|r| !r.missing.is_empty()).count(), sum(&|r| r.dead.len()));
    println!("sounds and videos played from their address (not cached): {}", sum(&|r| r.streamed));
    for r in results.iter().filter(|r| r.error.is_some()) { println!("  {} failed: {}", r.name, r.error.as_deref().unwrap_or("")); }
    if let Some(out) = json_out {
        let rows: Vec<Value> = results.iter().map(|r| json!({
            "id": r.name, "error": r.error, "pages": r.pages, "components": r.components, "widgets": r.widgets, "actions": r.actions,
            "actions_left_out": r.actions_left_out, "unknown": r.unknown, "unread": r.unread, "legacy_left": r.legacy_left, "lost": r.lost,
            "default_texts": r.default_texts, "unplaced": r.unplaced, "bound_labels": r.bound_labels, "images": r.images, "missing": r.missing, "dead": r.dead, "streamed": r.streamed,
        })).collect();
        std::fs::write(out, serde_json::to_string_pretty(&rows).unwrap_or_default()).map_err(|e| format!("{}: {e}", out.display()))?;
    }
    Ok(())
}
