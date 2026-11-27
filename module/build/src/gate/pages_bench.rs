//! The page bench (golden/pages/): every page of the real projects (golden/projects/*.json and the built-in
//! sample, kitchen sink and custom sample) drawn by the canvas and by the exported Flutter app, on an iPhone and an
//! Android phone, box by box and pixel by pixel. T6 (src/canvas_t6.rs) checks widgets one by one; this bench checks
//! them together, as projects use them.
//!
//! `cargo test pages_export -- --ignored` writes each project's app into `$PAGES_OUT/<project>/` (target/pages by
//! default): the generated code (`codegen::all_files`) of the project with every node's id as its Testing Key, its
//! pictures, `lib/pages_bench.dart` (the pages, the devices) and the test `golden/pages/test/pages_test.dart`;
//! `flutter test` there draws each page into golden/pages/refs/<project>/<device>/<page>.png and writes each node's
//! box with the app's errors into <page>.json; `cargo test pages_bench -- --ignored --nocapture` draws the same pages
//! with the canvas and scores them. golden/pages/run.sh does all of it, golden/pages/README.md tells how to read it.

#[cfg(test)]
pub(crate) mod tests {
    use crate::gate::canvas_t6::tests::{compare, compare_boxes, heatmap, offenders_text, parse_boxes, render_on, BoxScore, DumpBox, Score};
    use crate::core::model::{Kind, Node, Project};
    use std::collections::{BTreeMap, HashMap};
    use std::path::{Path, PathBuf};

    /// The devices every page is drawn on: an iPhone (Flutter on iOS) and an Android phone with the original's safe
    /// area preset (`screen::safe_insets`).
    pub const DEVICES: [&str; 2] = ["iPhone 18 Pro", "Pixel 9"];
    /// The pixel ratio of both images (1: the references stay small; the bench judges the boxes first).
    pub const DPR: f32 = 1.0;
    /// The package name every exported app gets, so that the one test file imports the bench's list.
    const PACKAGE: &str = "pages_bench";

    pub fn golden_dir() -> PathBuf {
        crate::repo::root().join("golden/pages")
    }

    fn out_dir() -> PathBuf {
        std::env::var_os("PAGES_OUT").map(PathBuf::from).unwrap_or_else(|| crate::repo::root().join("target/pages"))
    }

    fn write(path: &Path, bytes: impl AsRef<[u8]>) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }

    /// A device's folder name: `iPhone 18 Pro` → `iphone_18_pro`.
    pub fn slug(name: &str) -> String {
        let mut out = String::new();
        for c in name.chars() {
            if c.is_ascii_alphanumeric() { out.push(c.to_ascii_lowercase()) } else if !out.ends_with('_') { out.push('_') }
        }
        out.trim_matches('_').to_string()
    }

    fn device(name: &str) -> crate::editor::canvas::screen::Device {
        *crate::editor::canvas::screen::DEVICES.iter().find(|d| d.name == name).unwrap_or_else(|| panic!("no device {name}"))
    }

    /// The projects of the bench, by name: golden/projects/*.json (sorted), then the sample (« My App », the Travel
    /// App template), the kitchen sink (`--all`) and the custom code sample, as golden/export.sh (T5) lists them.
    /// The file a bench project was read from (golden/projects/<name>.json; none for a built-in one): its media
    /// (golden/projects/<name>.media/) are found from it (media::local_path).
    pub fn project_file(name: &str) -> Option<PathBuf> {
        Some(crate::repo::root().join("golden/projects").join(format!("{name}.json"))).filter(|f| f.is_file())
    }

    pub fn projects() -> Vec<(String, Project)> {
        let dir = crate::repo::root().join("golden/projects");
        let mut files: Vec<PathBuf> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
        files.sort();
        // The built-in projects first: their widgets take new ids, from a counter that reading a project file moves
        // past that file's ids. Made after the files, their ids (the reference boxes' keys) changed with any test
        // project (replacing vocostar.json shifted every box of sample and custom_sample).
        let built_in = [
            ("sample".to_string(), crate::core::model::project_from_template("Travel App", "My App")),
            ("kitchen_sink".to_string(), crate::export::codegen::kitchen_sink()),
            ("custom_sample".to_string(), crate::editor::code::custom::sample_project()),
        ];
        let mut out: Vec<(String, Project)> = files.iter().map(|f| {
            let text = std::fs::read_to_string(f).unwrap();
            let project = crate::core::model::project_from_json(&text).unwrap_or_else(|e| panic!("{}: {e}", f.display()));
            (f.file_stem().unwrap().to_string_lossy().to_string(), project)
        }).collect();
        out.extend(built_in);
        // `PAGES_ONLY=medica,travel_app`: those projects only (while working on them).
        if let Some(only) = std::env::var("PAGES_ONLY").ok().filter(|v| !v.trim().is_empty()) {
            let only: Vec<&str> = only.split(',').map(str::trim).collect();
            out.retain(|(name, _)| only.contains(&name.as_str()));
        }
        out
    }

    /// The project as the bench exports it, [`repaired`] (with what was changed): every node of its pages and
    /// components has its id as its Testing Key
    /// (the export wraps it in `KeyedSubtree(key: ValueKey('<id>'))`, without effect on the layout), and the package
    /// is the bench's.
    pub fn keyed(project: &Project) -> (Project, Vec<String>) {
        let mut p = project.clone();
        let repairs = repaired(&mut p);
        p.package_name = PACKAGE.into();
        for page in &mut p.pages {
            page.root.walk_mut(&mut |n| n.inspector.testing_key = n.id.to_string());
        }
        for c in &mut p.components {
            c.root.walk_mut(&mut |n| n.inspector.testing_key = n.id.to_string());
        }
        (p, repairs)
    }

    /// The widgets `flutter test` can't draw as the app does (golden/canvas/README.md, end of the step 7).
    const PLATFORM_VIEWS: [Kind; 9] = [Kind::VideoPlayer, Kind::YoutubePlayer, Kind::WebView, Kind::GoogleMap, Kind::PdfViewer, Kind::RiveAnimation,
        Kind::ShaderFill, Kind::ShaderWrapper, Kind::MuxBroadcast];

    /// The bench's copy of a project its export refuses (golden/code/<project>/EXPORT_RESULT.txt): what blocks the export
    /// taken out the simplest way, so that the app compiles and both sides draw the same project. A backend query, a
    /// widget field or a Generate Dynamic Children that the export rejects is removed (the widget stays, as with no
    /// query); a binding to a variable that doesn't exist is removed (the prop's own value shows); an icon that
    /// doesn't exist is cleared; a custom code line the export can't read is commented out. The pictures not on this
    /// disk stay (the app shows Flutter's error for them, the canvas the same).
    ///
    /// Then what the canvas doesn't draw as the app by design: a platform view (`PLATFORM_VIEWS`) or a custom widget
    /// is a Container of its size, a custom function's value or condition is taken out
    /// ([`without_custom_functions`]). Returns what was changed.
    pub fn repaired(p: &mut Project) -> Vec<String> {
        let mut done = vec![];
        let project = p.clone();
        for page in &mut p.pages {
            without_ungeneratable(&project, &mut page.on_load, &format!("{} › On Page Load", page.name), &mut done);
        }
        let mut fix = |owner: &str, n: &mut Node| {
            let name = format!("{owner} › {} #{}", n.kind.label(), n.id);
            if let Some(query) = &n.inspector.backend {
                let errors = crate::editor::property::inspector::query_errors(&project, query);
                if !errors.is_empty() {
                    done.push(format!("{name}: backend query removed ({})", errors.join(" ")));
                    n.inspector.backend = None;
                }
            }
            let fields: Vec<String> = crate::widget::field::present(n).into_iter().filter(|(key, input)| {
                let mut b = crate::core::bindings::Binding::new(crate::core::bindings::Source::Sample, "Property");
                b.args.insert(key.to_string(), input.clone());
                crate::editor::data::variable_sources::validate(&b).is_some()
            }).map(|(k, _)| k.to_string()).collect();
            for key in fields {
                done.push(format!("{name}: widget field {key} removed"));
                crate::widget::field::remove(&mut n.props, &key);
            }
            if !crate::editor::property::inspector::additional_errors(n.kind, &n.inspector.additional_properties).is_empty() {
                done.push(format!("{name}: additional properties removed"));
                n.inspector.additional_properties.clear();
            }
            if let Some(dynamic) = &n.inspector.dynamic {
                if crate::editor::property::inspector::dynamic_name_error(&dynamic.variable).is_some() || dynamic.value.is_none() || n.children.is_empty() {
                    done.push(format!("{name}: Generate Dynamic Children removed"));
                    n.inspector.dynamic = None;
                }
            }
            let missing: Vec<String> = n.props.bindings.iter().filter(|(_, b)| {
                use crate::core::bindings::Source;
                matches!(b.source, Source::AppState | Source::Constant | Source::PageState | Source::PageParameter | Source::ComponentParameter | Source::ComponentState)
                    && crate::core::bindings::declared(&project, b).is_none()
            }).map(|(k, _)| k.clone()).collect();
            for key in missing {
                done.push(format!("{name}: {key} no longer set from « {} », which doesn't exist", n.props.bindings[&key].name));
                n.props.bindings.remove(&key);
            }
            // A DateTime parameter nobody sets shows the current time in both (`?? DateTime.now()`): a text that changes
            // from run to run, unbound so that the references stay the same.
            let now: Vec<String> = n.props.bindings.iter().filter(|(_, b)| {
                matches!(b.source, crate::core::bindings::Source::ComponentParameter | crate::core::bindings::Source::PageParameter)
                    && b.operation.is_empty() && crate::core::bindings::declared(&project, b).is_some_and(|v| v.ty == crate::core::model::VarType::DateTime && v.default.trim().is_empty())
            }).map(|(k, _)| k.clone()).collect();
            for key in now {
                done.push(format!("{name}: {key} no longer the current time (« {} » unset: it changes from run to run)", n.props.bindings[&key].name));
                n.props.bindings.remove(&key);
            }
            for flow in &mut n.flows {
                without_ungeneratable(&project, &mut flow.actions, &name, &mut done);
            }
            if !crate::editor::property::icon_picker::known(n.props.icon()) {
                done.push(format!("{name}: icon « {} », which doesn't exist, cleared", n.props.icon()));
                n.props.icon_mut().clear();
            }
        };
        for page in &mut p.pages {
            let owner = page.name.clone();
            page.root.walk_mut(&mut |n| fix(&owner, n));
        }
        for c in &mut p.components {
            let owner = c.name.clone();
            c.root.walk_mut(&mut |n| fix(&owner, n));
        }
        // The widgets `flutter test` can't draw (platform views, FFI, shaders: golden/canvas/README.md, « Hors banc »):
        // a Container of their size in their place, under their id (their own boxes are checked by the unit tests of
        // src/layout/reserved.rs).
        let stand_in = |owner: &str, n: &mut Node, done: &mut Vec<String>| {
            // The project's own Dart (custom functions, custom widgets) runs in Dart Preview and the app, never on the
            // canvas (variable_sources: « never faked in egui »): the bench's copy goes without it.
            let custom = n.kind == Kind::CustomWidget;
            if PLATFORM_VIEWS.contains(&n.kind) || custom {
                let why = if custom { "custom code runs in Dart Preview only" } else { "flutter test can't draw it" };
                done.push(format!("{owner} › {} #{}: a Container of its size in its place ({why})", n.kind.label(), n.id));
                let mut c = Node::new(Kind::Container);
                c.id = n.id;
                c.name = n.name.clone();
                let (from, to) = (&n.props, &mut c.props);
                (to.width, to.height, to.width_mode, to.height_mode) = (from.width, from.height, from.width_mode, from.height_mode);
                (to.flex, to.flexible, to.padding) = (from.flex, from.flexible, from.padding);
                to.bindings.extend(from.bindings.iter().filter(|(k, _)| ["width", "height"].contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())));
                c.inspector = n.inspector.clone();
                *n = c;
            }
            without_custom_functions(owner, n, done);
        };
        for page in &mut p.pages {
            let owner = page.name.clone();
            page.root.walk_mut(&mut |n| stand_in(&owner, n, &mut done));
        }
        for c in &mut p.components {
            let owner = c.name.clone();
            c.root.walk_mut(&mut |n| stand_in(&owner, n, &mut done));
        }
        for file in p.custom_code.iter_mut().filter(|f| !f.exclude && f.category != "Cloud Functions") {
            for _ in 0..50 {
                let Some(error) = crate::editor::code::custom::syntax_error(&file.source) else { break };
                let Some(line) = error.split("line ").nth(1).and_then(|r| r.split(|c: char| !c.is_ascii_digit()).next()).and_then(|n| n.parse::<usize>().ok()) else { break };
                let mut lines: Vec<String> = file.source.lines().map(str::to_string).collect();
                let Some(l) = lines.get_mut(line.saturating_sub(1)) else { break };
                done.push(format!("{}: line {line} commented out ({error})", file.name));
                *l = format!("// {l}");
                file.source = lines.join("\n") + "\n";
            }
        }
        // Nothing else may block the export.
        let left: Vec<String> = crate::core::diagnostics::export_groups(p).into_iter().flatten().collect();
        assert!(left.is_empty(), "{}: the bench can't repair {left:?}", p.name);
        done
    }

    /// Actions without what FlutterFlow can't generate (`diagnostics::generation_failures`, which blocks the export): a
    /// Conditional whose check is unset, a Navigate To a page that doesn't exist; taken out of the bench's copy, at any
    /// depth, each noted in `done` (tiny.json, « My App »: HomePage's empty check, Page2's navigation to page 0).
    /// The Google families the bench's app gets in test_fonts/: Inter and Inter Tight, then each one its exported code
    /// asks google_fonts for (`GoogleFonts.rubik(…)`, `GoogleFonts.getFont('Rubik', …)`). The canvas draws the same ones
    /// with their files (`layout::text::app::set_test_families`).
    pub fn bench_families(code: &str) -> Vec<&'static crate::render::text_engine::fonts::GoogleFamily> {
        let mut wanted: Vec<&'static crate::render::text_engine::fonts::GoogleFamily> = ["Inter", "Inter Tight"].iter().filter_map(|f| crate::render::text_engine::fonts::google_family(f)).collect();
        for fam in crate::render::text_engine::fonts::families() {
            let called = code.contains(&format!("GoogleFonts.{}(", fam.method))
                || code.contains(&format!("GoogleFonts.getFont('{}'", fam.family))
                || code.contains(&format!("GoogleFonts.getFont(\"{}\"", fam.family));
            if called && !wanted.iter().any(|w| w.family == fam.family) { wanted.push(fam); }
        }
        wanted
    }

    fn without_ungeneratable(project: &Project, actions: &mut Vec<crate::core::model::Action>, owner: &str, done: &mut Vec<String>) {
        use crate::core::model::Action;
        actions.retain(|a| {
            let why = match a {
                Action::Conditional { condition, else_ifs, .. } if condition.left.is_empty() || condition.extra.iter().any(|x| x.left.is_empty()) || else_ifs.iter().any(|e| e.condition.left.is_empty()) =>
                    Some("Conditional whose check is unset"),
                Action::NavigateTo { page } if project.page(*page).is_none() => Some("Navigate To a page that doesn't exist"),
                Action::Do(c) if c.kind == "navigate_to" && !c.disabled && project.page(c.get("page").parse().unwrap_or(0)).is_none() => Some("Navigate To a page that doesn't exist"),
                _ => None,
            };
            if let Some(why) = why { done.push(format!("{owner}: action removed ({why})")); }
            why.is_none()
        });
        for a in actions.iter_mut() {
            let mut b = 0;
            while let Some(branch) = a.branch_mut(b) {
                without_ungeneratable(project, branch, owner, done);
                b += 1;
            }
        }
    }

    /// A node without the custom functions it calls (see [`repaired`]): a visibility condition from one is taken out
    /// (the node shows), a value from one is the text the canvas shows in its place (`ƒ name · Dart Preview`), a prop
    /// bound to one is unbound.
    fn without_custom_functions(owner: &str, n: &mut Node, done: &mut Vec<String>) {
        fn strings(v: &mut serde_json::Value, key: &str, changed: &mut Vec<String>) {
            match v {
                serde_json::Value::String(s) if key == "visible_if" && s.starts_with("fn:") => {
                    changed.push("visibility condition taken out".into());
                    s.clear();
                }
                serde_json::Value::String(s) if s.contains("{{fn:") => {
                    let mut out = String::new();
                    let mut rest = s.as_str();
                    while let Some(i) = rest.find("{{fn:") {
                        out.push_str(&rest[..i]);
                        let Some(j) = rest[i..].find("}}") else { break };
                        // The JSON of the call holds no "}}" of its own before its end (`custom::decode`).
                        let end = rest[i..].match_indices("}}").map(|(k, _)| i + k + 2).find(|&k| crate::editor::code::custom::decode(&rest[i..k]).is_some()).unwrap_or(i + j + 2);
                        out.push_str(&crate::render::Runtime::default().resolve(&rest[i..end]));
                        rest = &rest[end..];
                    }
                    out.push_str(rest);
                    changed.push(format!("{key}: « {out} »"));
                    *s = out;
                }
                serde_json::Value::Object(o) => for (k, x) in o.iter_mut() { strings(x, k, changed) },
                serde_json::Value::Array(a) => for x in a.iter_mut() { strings(x, key, changed) },
                _ => {}
            }
        }
        let bound: Vec<String> = n.props.bindings.iter().filter(|(_, b)| b.source == crate::core::bindings::Source::CustomFunction).map(|(k, _)| k.clone()).collect();
        let mut changed: Vec<String> = bound.iter().map(|k| format!("{k} unbound")).collect();
        for k in &bound { n.props.bindings.remove(k); }
        let mut props = serde_json::to_value(&n.props).expect("props as JSON");
        strings(&mut props, "", &mut changed);
        if !changed.is_empty() {
            n.props = serde_json::from_value(props).expect("props from JSON");
            done.push(format!("{owner} › {} #{}: custom function out ({})", n.kind.label(), n.id, changed.join(", ")));
        }
    }

    /// The nodes whose box the Flutter test measures on a page, with their kind: the page's own nodes, and those of
    /// a component placed once on the page (with its nested components), whose ids are then the page's only ones.
    /// Nodes built several times (a list's generated children) or not at all (a hidden widget, a tab not shown) are
    /// told apart by the test (it counts the keys it finds).
    pub fn measured_nodes(project: &Project, page: &crate::core::model::Page) -> Vec<(u64, Kind)> {
        fn walk(project: &Project, n: &Node, uses: &mut HashMap<u64, usize>, out: &mut Vec<(u64, Kind)>, depth: usize) {
            out.push((n.id, n.kind));
            if n.kind == Kind::ComponentRef && depth < 8 {
                *uses.entry(n.props.component()).or_default() += 1;
                if let Some(c) = project.components.iter().find(|c| c.id == n.props.component()) {
                    walk(project, &c.root, uses, out, depth + 1);
                }
            }
            for c in &n.children {
                walk(project, c, uses, out, depth);
            }
        }
        let (mut uses, mut nodes) = (HashMap::new(), vec![]);
        walk(project, &page.root, &mut uses, &mut nodes, 0);
        // A component used twice: its nodes' ids come twice; leave them out (the instance's own node stays).
        let mut twice: Vec<u64> = vec![];
        for (component, count) in &uses {
            if *count > 1 {
                if let Some(c) = project.components.iter().find(|c| c.id == *component) {
                    c.root.walk(&mut |n| twice.push(n.id));
                }
            }
        }
        let mut seen = std::collections::HashSet::new();
        nodes.retain(|(id, kind)| *kind != Kind::RichTextSpan && !twice.contains(id) && seen.insert(*id));
        nodes
    }

    /// The pictures of the project that exist, under their exported paths; the others are left out (the app then
    /// shows Flutter's error for them, as an app built without them would) and named.
    fn pictures(project: &Project) -> (Vec<(String, Vec<u8>)>, Vec<String>) {
        let (mut files, mut missing) = (vec![], vec![]);
        for source in crate::render::media::sources(project) {
            let mut one = project.clone();
            // `export_files` reads every source of a project: ask it for one at a time.
            one.pages = vec![];
            one.components = vec![];
            let mut page = crate::core::model::Page::new("one");
            let mut image = Node::new(Kind::Image);
            *image.props.image_path_mut() = source.clone();
            page.root.children.push(image);
            one.pages.push(page);
            one.assets = vec![];
            one.settings.clear();
            // (The project's settings may name other files: its launcher icon…)
            let path = crate::render::media::export_path(&source);
            match crate::render::media::export_files(&one).ok().and_then(|f| f.into_iter().find(|(p, _)| *p == path)) {
                Some(file) => files.push(file),
                None => missing.push(path),
            }
        }
        // The SQLite database the export copies (codegen::export_report).
        if crate::editor::property::inspector_export::uses_sqlite(project) {
            match std::fs::read(crate::render::media::local_path(&crate::core::project_setting::sqlite::DATABASE.get(project))) {
                Ok(bytes) => files.push(("assets/database.db".into(), bytes)),
                Err(_) => missing.push("assets/database.db".into()),
            }
        }
        (files, missing)
    }

    /// `main()`'s body between `WidgetsFlutterBinding.ensureInitialized();` and `runApp(…);`, as a function that
    /// returns the app instead of running it, appended to main.dart (its imports are there).
    fn bench_app(main: &str) -> String {
        let body = main.split_once("void main() async {").map(|(_, b)| b).unwrap_or_else(|| panic!("no main() in main.dart"));
        let body = body.split_once("\n}\n").map(|(b, _)| b).unwrap_or(body);
        // `runApp(…);` may span several lines (the standard style's `MultiProvider(…)`): its argument, brackets matched.
        let run = body.find("runApp(").unwrap_or_else(|| panic!("no runApp in main()"));
        let mut depth = 0usize;
        let mut end = run;
        for (i, c) in body[run..].char_indices() {
            match c {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => { depth -= 1; if depth == 0 { end = run + i; break; } }
                _ => {}
            }
        }
        let app = Some(body[run + "runApp(".len()..end].trim().trim_end_matches(',').to_string());
        let body = format!("{}{}", &body[..run], body[end + 1..].trim_start_matches(';'));
        let mut lines = vec![];
        for line in body.lines() {
            let t = line.trim();
            if t.is_empty() || t == "WidgetsFlutterBinding.ensureInitialized();" { continue; }
            // A service that can't start without its backend or the device (Supabase, RevenueCat, notifications) doesn't
            // keep the app from showing its pages: each step may fail or hang (10 s), as the test has neither.
            if t.starts_with("final ") || t.starts_with("var ") || t.starts_with("late ") || t.starts_with("const ") || !t.ends_with(';') {
                lines.push(format!("  {t}"));
            } else if let Some(call) = t.strip_prefix("await ").and_then(|c| c.strip_suffix(';')) {
                lines.push(format!("  try {{ await Future.value({call}).timeout(const Duration(seconds: 10)); }} catch (e) {{ debugPrint('pages bench: {}: $e'); }}", call.replace('\'', "").replace('$', "")));
            } else {
                lines.push(format!("  try {{ {t} }} catch (e) {{ debugPrint('pages bench: $e'); }}"));
            }
        }
        // The app state is one instance for the whole run (AppState() is a singleton): not disposed with each page's app.
        let app = app.unwrap_or_else(|| panic!("no runApp in main()")).replace("ChangeNotifierProvider(create: (context) => appState,", "ChangeNotifierProvider.value(value: appState,");
        format!("\n/// The page bench (golden/pages/): what main() does before runApp, then the app it runs.\nFuture<Widget> pagesBenchApp() async {{\n{}\n  return {app};\n}}\n", lines.join("\n"))
    }

    /// `GoogleFontsVariant.toApiFilenamePrefix`'s variant: `Regular`, `SemiBold`, `BoldItalic`, `Italic`.
    fn asset_variant(weight: u16, italic: bool) -> String {
        let name = match weight { 100 => "Thin", 200 => "ExtraLight", 300 => "Light", 400 => "Regular", 500 => "Medium", 600 => "SemiBold", 700 => "Bold", 800 => "ExtraBold", _ => "Black" };
        match (weight, italic) {
            (400, true) => "Italic".into(),
            (_, true) => format!("{name}Italic"),
            _ => name.into(),
        }
    }

    fn dart_string(s: &str) -> String {
        format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'").replace('$', "\\$"))
    }

    /// Each project's app into `$PAGES_OUT/<project>/`, ready for `flutter test` (see the module's comment).
    #[test]
    #[ignore]
    fn pages_export() {
        let root = out_dir();
        let golden = golden_dir();
        for (name, project) in projects() {
            crate::render::media::set_project_file(project_file(&name).as_deref());
            let dir = root.join(&name);
            let (p, repairs) = keyed(&project);
            let _ = std::fs::remove_dir_all(dir.join("lib"));
            let _ = std::fs::remove_dir_all(dir.join("assets"));
            let files = crate::export::codegen::all_files(&p);
            let keyed_code: String = files.iter().filter(|f| f.path.ends_with(".dart")).map(|f| f.text.as_str()).collect();
            // lib/ and the standard style's l10n.yaml (gen-l10n makes lib/l10n/app_localizations.dart at `pub get`).
            for f in files.iter().filter(|f| f.path.starts_with("lib/") || f.path == "l10n.yaml") {
                let mut text = f.text.clone();
                if f.path == "lib/main.dart" {
                    text.push_str(&bench_app(&f.text));
                }
                write(&dir.join(&f.path), text);
            }
            let (pictures, missing) = pictures(&p);
            for (path, bytes) in &pictures {
                write(&dir.join(path), bytes);
            }
            let mut pubspec = crate::export::codegen::pubspec(&p).text;
            for path in &missing {
                pubspec = pubspec.replace(&format!("    - {path}\n"), "");
            }
            pubspec = pubspec.replace("\n  assets:\n\nflutter:", "\nflutter:").replace("\n  assets:\n", "\n  assets:\n    - test_fonts/\n");
            if !pubspec.contains("    - test_fonts/\n") {
                pubspec.push_str("  assets:\n    - test_fonts/\n");
            }
            if pubspec.contains("\ndev_dependencies:\n") {
                if !pubspec.contains("\n  flutter_test:\n") {
                    pubspec = pubspec.replace("\ndev_dependencies:\n", "\ndev_dependencies:\n  flutter_test:\n    sdk: flutter\n");
                }
            } else {
                pubspec = pubspec.replace("\nflutter:\n", "\ndev_dependencies:\n  flutter_test:\n    sdk: flutter\n\nflutter:\n");
            }
            write(&dir.join("pubspec.yaml"), &pubspec);
            // The fonts: the emoji font of T6 (golden/canvas/run.sh), then every variant of the theme's families.
            let _ = std::fs::remove_dir_all(dir.join("test_fonts"));
            let store = crate::render::text_engine::fonts::FontStore::default();
            write(&dir.join("test_fonts/TwemojiMozilla.ttf"), store.bytes(&crate::render::text_engine::fonts::TWEMOJI_COLR).expect("Twemoji Mozilla"));
            // Every variant of the theme's families (a style's own weight is `GoogleFonts.getFont(…, fontWeight:)`):
            // google_fonts finds them among the assets by file name (`Inter-Medium.ttf`), the files the canvas uses.
            // Inter and Inter Tight (the default theme's), then every family the exported code asks google_fonts for
            // (`GoogleFonts.rubik(…)`, `GoogleFonts.getFont('Rubik', …)`): without its files, google_fonts (no network
            // in the bench) never ended `pendingFonts()` and every VocoStar page (Rubik) waited until its test's
            // 10 minutes ran out.
            for fam in bench_families(&keyed_code) {
                let family = fam.family;
                for file in fam.files {
                    let bytes = store.bytes(file).unwrap_or_else(|e| panic!("{family} {}: {e}", file.weight));
                    write(&dir.join("test_fonts").join(format!("{}-{}.ttf", fam.api_family, asset_variant(file.weight, file.italic))), bytes);
                }
            }
            write(&dir.join("test/pages_test.dart"), std::fs::read(golden.join("test/pages_test.dart")).unwrap());
            // The list: the pages (their route, the nodes to measure), the devices, where the references go.
            let mut imports = String::new();
            let mut pages = String::new();
            for page in &p.pages {
                let file = crate::export::codegen::page_file(&p, page);
                let class = file.text.lines().find_map(|l| l.strip_prefix("class ")?.split_once(" extends State").filter(|(c, _)| !c.starts_with('_')).map(|(c, _)| c.to_string()))
                    .unwrap_or_else(|| panic!("no page class in {}", file.path));
                imports.push_str(&format!("import '{}' as p{};\n", file.path.trim_start_matches("lib/"), page.id));
                // Only the nodes the app builds under their key (as T6, canvas_t6::tests::unbuilt): not a tab of a
                // TabBar (written without its node's wrappers) nor the content of a page or tab not shown.
                let mut unbuilt = crate::gate::canvas_t6::tests::unbuilt(&page.root);
                for c in &p.components { unbuilt.extend(crate::gate::canvas_t6::tests::unbuilt(&c.root)); }
                let nodes: Vec<String> = measured_nodes(&p, page).iter()
                    .filter(|(id, _)| !unbuilt.contains(id) && keyed_code.contains(&format!("ValueKey('{id}')")))
                    .map(|(id, kind)| format!("{id}: '{kind:?}'")).collect();
                pages.push_str(&format!("  BenchPage({}, p{}.{class}.routeName, {{{}}}),\n", dart_string(&page.name), page.id, nodes.join(", ")));
            }
            let mut devices = String::new();
            for name in DEVICES {
                let d = device(name);
                let (top, bottom) = crate::editor::canvas::screen::system_insets(&d, true);
                let platform = if crate::render::layout::Platform::of_device(name) == crate::render::layout::Platform::Ios { "TargetPlatform.iOS" } else { "TargetPlatform.android" };
                devices.push_str(&format!("  BenchDevice('{}', {}, {:.1}, {:.1}, {top:.1}, {bottom:.1}, {platform}),\n", slug(name), dart_string(name), d.w, d.h));
            }
            // `PAGES_REFS=<dir>`: the references elsewhere than golden/pages/refs (an app compared with another run's).
            let refs = std::env::var_os("PAGES_REFS").map(PathBuf::from).unwrap_or_else(|| golden.join("refs")).join(&name);
            let images = golden.join("images");
            let missing_list = missing.iter().map(|m| dart_string(m)).collect::<Vec<_>>().join(", ");
            // The app's saved values (AppState's persisted fields) start empty.
            let (mocks_import, mocks) = if pubspec.contains("\n  shared_preferences:") {
                ("import 'package:shared_preferences/shared_preferences.dart';\n", "SharedPreferences.setMockInitialValues({});")
            } else {
                ("", "")
            };
            write(&dir.join("lib/pages_bench.dart"), format!(
                "// Written by `cargo test pages_export -- --ignored` (src/pages_bench.rs): the page bench's list.\n\
                 import 'package:flutter/foundation.dart';\n\
                 {mocks_import}{imports}\n\
                 void benchMocks() {{ {mocks} }}\n\n\
                 const String benchProject = {};\n\
                 /// Where the references go: refs/<device>/<page>.png and .json.\n\
                 const String benchRefs = {};\n\
                 /// The bench's network: every address serves images/standin.png (golden/pages/README.md).\n\
                 const String benchImages = {};\n\
                 const double benchDpr = {DPR:.1};\n\
                 /// The project's pictures that aren't on this disk (left out of the app, as in an app built without them).\n\
                 const List<String> benchMissingPictures = [{missing_list}];\n\n\
                 class BenchDevice {{\n  const BenchDevice(this.slug, this.name, this.width, this.height, this.top, this.bottom, this.platform);\n  \
                 final String slug;\n  final String name;\n  final double width;\n  final double height;\n  \
                 /// The system's insets the canvas gives this device (screen::system_insets): MediaQuery.padding.\n  \
                 final double top;\n  final double bottom;\n  final TargetPlatform platform;\n}}\n\n\
                 class BenchPage {{\n  const BenchPage(this.name, this.route, this.nodes);\n  final String name;\n  final String route;\n  \
                 /// The nodes measured (src/pages_bench.rs, measured_nodes): id (its testing key) and kind.\n  final Map<int, String> nodes;\n}}\n\n\
                 const benchDevices = <BenchDevice>[\n{devices}];\n\n\
                 final benchPages = <BenchPage>[\n{pages}];\n",
                dart_string(&name), dart_string(&refs.to_string_lossy()), dart_string(&images.to_string_lossy())));
            println!("{name}: {} pages, {} pictures ({} missing), {} repairs → {}", p.pages.len(), pictures.len(), missing.len(), repairs.len(), dir.display());
            for r in &repairs { println!("  repaired: {r}"); }
        }
    }

    // ------------------------------------------------------------------ comparison

    /// What the Flutter test wrote for a page on a device (`refs/<project>/<device>/<page>.json`).
    struct Reference {
        boxes: Vec<DumpBox>,
        /// Nodes with no box: not built (hidden, a tab not shown…).
        absent: Vec<String>,
        /// The app's errors (Flutter's reports while the page was built and laid out), first lines.
        errors: Vec<String>,
        /// The overflows of the settled page, as Flutter words them.
        overflows: Vec<String>,
    }

    fn reference(path: &Path) -> Option<Reference> {
        let text = std::fs::read_to_string(path).ok()?;
        let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let strings = |k: &str| v.get(k).and_then(|a| a.as_array()).map(|a| a.iter().map(|x| x.as_str().map(str::to_string).unwrap_or_else(|| x.to_string())).collect()).unwrap_or_default();
        let boxes = parse_boxes(&serde_json::to_string(v.get("boxes").unwrap_or(&serde_json::Value::Array(vec![]))).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Some(Reference { boxes, absent: strings("absent"), errors: strings("errors"), overflows: strings("overflows") })
    }

    /// The app's errors split: Flutter's overflow reports, the layout errors (an assertion of a render object's
    /// layout: the page is then only partly laid out, its boxes say nothing), the others (a picture that can't load…).
    /// The layout's aftermath (« RenderBox was not laid out », the semantics' assertions) is left out.
    fn split_errors(errors: &[String]) -> (Vec<String>, Vec<String>, Vec<String>) {
        let (mut overflows, mut layout, mut other) = (vec![], vec![], vec![]);
        for e in errors {
            if e.contains(" overflowed by ") {
                overflows.push(e.clone());
            } else if e.contains("Failed assertion") || e.contains("Null check operator") {
                continue;
            } else if LAYOUT_ERRORS.iter().any(|m| e.contains(m)) {
                layout.push(e.clone());
            } else {
                other.push(e.clone());
            }
        }
        (overflows, layout, other)
    }

    /// The first words of Flutter's layout assertions (`BoxConstraints`, `RenderFlex`, viewports).
    const LAYOUT_ERRORS: [&str; 6] = ["BoxConstraints forces an infinite", "non-zero flex but incoming", "viewport was given unbounded",
        "BoxConstraints has a negative", "constraints are unbounded", "was given an infinite size"];

    struct Row {
        project: String,
        device: String,
        page: String,
        boxes: BoxScore,
        score: Option<Score>,
        /// The app's layout failed (a layout assertion): its boxes aren't scored, the canvas must report the error.
        app_failed: bool,
        /// Nodes absent in the app but drawn by the canvas.
        extra: Vec<String>,
        app_errors: Vec<String>,
        app_overflows: Vec<String>,
        canvas_errors: Vec<String>,
        canvas_overflows: Vec<String>,
        /// What doesn't agree: an error or an overflow only one side has.
        mismatch: Vec<String>,
    }

    /// The baseline (golden/pages/baseline.tsv): per page and device, the boxes the canvas matched, or `app_error`.
    fn baseline() -> BTreeMap<(String, String, String), (String, String)> {
        let text = std::fs::read_to_string(golden_dir().join("baseline.tsv")).unwrap_or_default();
        text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            Some(((f.first()?.to_string(), f.get(1)?.to_string(), f.get(2)?.to_string()), (f.get(3)?.to_string(), f.get(4)?.to_string())))
        }).collect()
    }

    /// Sorted, each once.
    fn set(v: &[String]) -> Vec<String> {
        let mut v = v.to_vec();
        v.sort();
        v.dedup();
        v
    }

    /// Every page of every project on each device: the canvas's image, boxes, errors and overflows against the app's
    /// (golden/pages/refs/), the tables in `$PAGES_OUT/out/pages.md`, the canvas images, the heatmaps and the canvas's
    /// boxes beside them. Fails when a page matches fewer boxes than golden/pages/baseline.tsv says, when the canvas
    /// and the app don't report the same overflows and layout errors, or when a page has no reference;
    /// `PAGES_BASELINE=update` writes the baseline from this run.
    #[test]
    #[ignore]
    fn pages_bench() {
        crate::render::layout::text::app::set_test_fonts(true);
        crate::render::media::set_test_network(Some(golden_dir().join("images")));
        crate::render::media::set_test_network_fallback(Some(golden_dir().join("images/standin.png")));
        crate::render::text_engine::fonts::set_blocking(true);
        let refs = golden_dir().join("refs");
        let out = out_dir().join("out");
        let mut rows: Vec<Row> = vec![];
        let mut missing = vec![];
        let mut repairs: Vec<(String, Vec<String>)> = vec![];
        for (name, project) in projects() {
            crate::render::media::set_project_file(project_file(&name).as_deref());
            let (p, repaired) = keyed(&project);
            repairs.push((name.clone(), repaired));
            let code: String = crate::export::codegen::all_files(&p).iter().filter(|f| f.path.ends_with(".dart")).map(|f| f.text.as_str()).collect();
            crate::render::layout::text::app::set_test_families(bench_families(&code).iter().map(|f| f.family.to_string()).collect());
            let background = p.theme.color("Primary Background", false);
            for device_name in DEVICES {
                let d = device(device_name);
                let dev = slug(device_name);
                for page in &p.pages {
                    let file = format!("{name}/{dev}/{}", page.name);
                    let rows_dump = crate::render::layout::dump::page_on(&p, page, &d).unwrap_or_else(|e| panic!("{file}: {e}"));
                    let canvas_boxes = parse_boxes(&crate::render::layout::dump::to_json(&rows_dump)).unwrap();
                    let dump: Vec<serde_json::Value> = canvas_boxes.iter().map(|b| serde_json::json!({ "id": b.id, "kind": b.kind, "role": b.role, "rect": b.rect })).collect();
                    write(&out.join("boxes").join(format!("{file}.json")), serde_json::to_string_pretty(&dump).unwrap());
                    let image = render_on(&p, page, &d, [d.w, d.h], true, DPR);
                    write(&out.join("canvas").join(format!("{file}.png")), []);
                    image.save(out.join("canvas").join(format!("{file}.png"))).unwrap();
                    let Some(reference) = reference(&refs.join(format!("{file}.json"))) else { missing.push(file); continue };
                    let boxes = compare_boxes(&reference.boxes, &canvas_boxes);
                    let score = image::open(refs.join(format!("{file}.png"))).ok().map(|r| r.to_rgba8()).filter(|r| (r.width(), r.height()) == (image.width(), image.height())).map(|r| {
                        let s = compare(&r, &image, [background[0], background[1], background[2]]);
                        write(&out.join("diff").join(format!("{file}.png")), []);
                        heatmap(&r, &image, &s).save(out.join("diff").join(format!("{file}.png"))).unwrap();
                        s
                    });
                    // What the canvas shows on the screen (a list's item past the screen isn't built by Flutter's lazy
                    // list, nor seen on the canvas).
                    let on_screen = |r: &[f64; 4]| r[2] > 0.0 && r[3] > 0.0 && r[0] < d.w as f64 && r[1] < d.h as f64 && r[0] + r[2] > 0.0 && r[1] + r[3] > 0.0;
                    let drawn: std::collections::HashSet<&str> = canvas_boxes.iter().filter(|b| on_screen(&b.rect)).map(|b| b.id.as_str()).collect();
                    let (_, app_layout, app_other) = split_errors(&reference.errors);
                    let app_overflows = reference.overflows.clone();
                    let app_failed = !app_layout.is_empty();
                    let extra = if app_failed { vec![] } else { reference.absent.iter().filter(|id| drawn.contains(id.as_str())).cloned().collect() };
                    let (canvas_errors, canvas_overflows) = page_errors(&p, page, &d);
                    // An error of a node the app hasn't built yet (a list's item past the screen: Flutter meets it once
                    // scrolled to) isn't the page's as it shows.
                    let canvas_errors: Vec<String> = canvas_errors.into_iter().filter(|(_, node)| {
                        app_failed || node.is_none_or(|id| drawn.contains(id.to_string().as_str()) || !reference.absent.contains(&id.to_string()))
                    }).map(|(e, _)| e).collect();
                    let mut mismatch = vec![];
                    // A failed layout stops Flutter before the rest is painted: its overflows can't be compared.
                    if !app_failed && set(&app_overflows) != set(&canvas_overflows) {
                        mismatch.push(format!("overflows: app {:?}, canvas {:?}", set(&app_overflows), set(&canvas_overflows)));
                    }
                    let app_layout = set(&app_layout);
                    let canvas_layout: Vec<String> = set(&canvas_errors);
                    for e in &app_layout {
                        if !canvas_layout.iter().any(|c| e.starts_with(c.trim_end_matches('.')) || c.starts_with(e.trim_end_matches('.'))) {
                            mismatch.push(format!("the app's layout error « {e} » isn't the canvas's ({canvas_layout:?})"));
                        }
                    }
                    if app_layout.is_empty() && !canvas_layout.is_empty() {
                        mismatch.push(format!("the canvas reports {canvas_layout:?}, the app no layout error"));
                    }
                    rows.push(Row { project: name.clone(), device: dev.clone(), page: page.name.clone(), boxes, score, app_failed, extra,
                        app_errors: [app_layout, app_other].concat(), app_overflows, canvas_errors, canvas_overflows, mismatch });
                }
            }
        }
        // The tables (a page whose layout fails in the app is left out of the boxes).
        let scored = |rs: &[&Row]| -> (usize, usize) { rs.iter().filter(|r| !r.app_failed).fold((0, 0), |(m, t), r| (m + r.boxes.matched, t + r.boxes.total)) };
        let cell = |rs: &[&Row]| {
            let (m, t) = scored(rs);
            format!("{:.1} ({m}/{t})", if t > 0 { 100.0 * m as f64 / t as f64 } else { 100.0 })
        };
        let mean = |rs: &[&Row], f: fn(&Score) -> f64| {
            let v: Vec<f64> = rs.iter().filter_map(|r| r.score.as_ref().map(f)).collect();
            if v.is_empty() { "–".to_string() } else { format!("{:.1}", v.iter().sum::<f64>() / v.len() as f64) }
        };
        let mut summary = String::from("| Project | Device | Pages | App errors | Boxes | Pixels | Content | Layout |\n|---|---|---:|---:|---:|---:|---:|---:|\n");
        let mut names: Vec<(String, String)> = vec![];
        for r in &rows { if !names.contains(&(r.project.clone(), r.device.clone())) { names.push((r.project.clone(), r.device.clone())); } }
        for (project, dev) in &names {
            let rs: Vec<&Row> = rows.iter().filter(|r| &r.project == project && &r.device == dev).collect();
            summary.push_str(&format!("| {project} | {dev} | {} | {} | {} | {} | {} | {} |\n", rs.len(), rs.iter().filter(|r| r.app_failed).count(), cell(&rs),
                mean(&rs, |s| s.pixels), mean(&rs, |s| s.content), mean(&rs, |s| s.layout)));
        }
        let all: Vec<&Row> = rows.iter().collect();
        summary.push_str(&format!("| **all** | | {} | {} | {} | {} | {} | {} |\n", all.len(), all.iter().filter(|r| r.app_failed).count(), cell(&all),
            mean(&all, |s| s.pixels), mean(&all, |s| s.content), mean(&all, |s| s.layout)));
        let mut table = String::from("| Project | Device | Page | Boxes | Pixels | Content | Layout | Overflows (app / canvas) |\n|---|---|---|---:|---:|---:|---:|---:|\n");
        for r in &rows {
            let s = |f: fn(&Score) -> f64| r.score.as_ref().map(|s| format!("{:.1}", f(s))).unwrap_or_else(|| "–".into());
            let boxes = if r.app_failed { "app error".to_string() } else { format!("{:.1} ({}/{})", r.boxes.percent(), r.boxes.matched, r.boxes.total) };
            table.push_str(&format!("| {} | {} | {} | {boxes} | {} | {} | {} | {} / {} |\n", r.project, r.device, r.page,
                s(|s| s.pixels), s(|s| s.content), s(|s| s.layout), r.app_overflows.len(), r.canvas_overflows.len()));
        }
        let mut offenders = String::from("| Project | Device | Page | Worst boxes (id kind: Flutter → canvas, x,y w×h in dp) |\n|---|---|---|---|\n");
        for r in rows.iter().filter(|r| !r.app_failed && !r.boxes.offenders.is_empty()) {
            offenders.push_str(&format!("| {} | {} | {} | {} |\n", r.project, r.device, r.page, offenders_text(&r.boxes, 4)));
        }
        let list = |v: &[String]| set(v).iter().map(|e| e.replace('|', "\\|")).collect::<Vec<_>>().join("<br>");
        let mut errors = String::from("| Project | Device | Page | App (Flutter) | Canvas | Disagreement |\n|---|---|---|---|---|---|\n");
        for r in rows.iter().filter(|r| !r.app_errors.is_empty() || !r.canvas_errors.is_empty() || !r.app_overflows.is_empty() || !r.canvas_overflows.is_empty() || !r.extra.is_empty() || !r.mismatch.is_empty()) {
            let mut disagreement = r.mismatch.clone();
            if !r.extra.is_empty() { disagreement.push(format!("not built in the app, drawn by the canvas: {}", r.extra.join(", "))); }
            errors.push_str(&format!("| {} | {} | {} | {} | {} | {} |\n", r.project, r.device, r.page, list(&[r.app_errors.clone(), r.app_overflows.clone()].concat()),
                list(&[r.canvas_errors.clone(), r.canvas_overflows.clone()].concat()), list(&disagreement)));
        }
        let mut fixes = String::from("| Project | What the bench's copy changes (src/pages_bench.rs, `repaired`) |\n|---|---|\n");
        for (name, r) in repairs.iter().filter(|(_, r)| !r.is_empty()) {
            fixes.push_str(&format!("| {name} | {} |\n", r.iter().map(|e| e.replace('|', "\\|")).collect::<Vec<_>>().join("<br>")));
        }
        let report = format!("{summary}\n{table}\n{offenders}\n{errors}\n{fixes}");
        write(&out.join("pages.md"), &report);
        println!("{report}");
        println!("canvas images: {}\nheatmaps (app | canvas | differences): {}\ncanvas boxes: {}", out.join("canvas").display(), out.join("diff").display(), out.join("boxes").display());
        // The baseline.
        let value = |r: &Row| if r.app_failed { ("app_error".to_string(), "-".to_string()) } else { (r.boxes.matched.to_string(), r.boxes.total.to_string()) };
        let mut current = String::from("# project\tdevice\tpage\tmatched\ttotal (golden/pages/README.md; PAGES_BASELINE=update rewrites it)\n");
        for r in &rows {
            let (m, t) = value(r);
            current.push_str(&format!("{}\t{}\t{}\t{m}\t{t}\n", r.project, r.device, r.page));
        }
        if std::env::var("PAGES_BASELINE").is_ok_and(|v| v == "update") {
            if std::env::var("PAGES_ONLY").is_ok_and(|v| !v.trim().is_empty()) {
                panic!("PAGES_BASELINE=update needs every project (unset PAGES_ONLY)");
            }
            write(&golden_dir().join("baseline.tsv"), &current);
            println!("baseline written: {}", golden_dir().join("baseline.tsv").display());
        }
        let base = baseline();
        let mut worse = vec![];
        for r in &rows {
            let (m, t) = value(r);
            let at = format!("{}/{}/{}", r.project, r.device, r.page);
            match base.get(&(r.project.clone(), r.device.clone(), r.page.clone())) {
                Some((bm, _)) if bm == "app_error" || m == "app_error" => if *bm != m { worse.push(format!("{at}: {m}, baseline {bm}")) },
                Some((bm, bt)) if m.parse::<usize>().unwrap_or(0) < bm.parse::<usize>().unwrap_or(0) || t != *bt => worse.push(format!("{at}: {m}/{t} boxes, baseline {bm}/{bt}")),
                None => worse.push(format!("{at}: not in golden/pages/baseline.tsv")),
                _ => {}
            }
            for m in &r.mismatch { worse.push(format!("{at}: {m}")); }
            if !r.extra.is_empty() { worse.push(format!("{at}: not built in the app, drawn by the canvas: {}", r.extra.join(", "))); }
        }
        assert!(missing.is_empty(), "no reference for {missing:?}: run golden/pages/run.sh");
        assert!(worse.is_empty(), "{} disagreements:\n{}", worse.len(), worse.join("\n"));
    }

    /// The canvas's constraint errors on a page (what the exact engine reports, as Flutter would) and its overflow
    /// reports (`layout::dump::overflows`).
    fn page_errors(project: &Project, page: &crate::core::model::Page, d: &crate::editor::canvas::screen::Device) -> (Vec<(String, Option<u64>)>, Vec<String>) {
        use crate::editor::canvas::screen::{ScreenArgs, ScreenChrome};
        let size = crate::editor::canvas::screen::device_size(d, false);
        let ctx = egui::Context::default();
        crate::setup_style(&ctx);
        let mut rt = crate::editor::canvas::editor_runtime(project);
        rt.text_scale = Some(1.0);
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
        let mut found = (vec![], vec![]);
        for _ in 0..3 {
            let mut input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
            input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(1.0);
            let _ = ctx.run(input, |ctx| {
                let painter = ctx.layer_painter(egui::LayerId::background());
                let out = crate::editor::canvas::screen::draw_screen(&painter, screen, &ScreenArgs {
                    chrome: Some(ScreenChrome { frame: false, status_bar: false, safe_area: true }),
                    project, root: &page.root, page: Some(page), rt: &rt, dark: false, preview: true, time: 0.0, anim_t0: 0.0,
                    s: 1.0, viewport: size, scroll: 0.0, can_go_back: false, device: d,
                });
                found = (out.errors.iter().map(|e| (e.summary(), e.node)).collect(), out.overflows.clone());
            });
        }
        found
    }

    /// What FlutterFlow can't generate (an unset Conditional check, a Navigate To a missing page) blocks the export
    /// since the rules of 18/11; the bench's copy goes without it, noted (tiny.json, « My App »).
    #[test]
    fn the_bench_takes_out_actions_flutterflow_cant_generate() {
        let (_, tiny) = projects().into_iter().find(|(name, _)| name == "tiny").unwrap();
        let mut copy = tiny.clone();
        let done = repaired(&mut copy);
        assert!(done.iter().any(|d| d.contains("Conditional whose check is unset")), "{done:?}");
        assert!(done.iter().any(|d| d.contains("Navigate To a page that doesn't exist")), "{done:?}");
        assert!(crate::core::diagnostics::export_groups(&copy).into_iter().flatten().next().is_none());
    }

    #[test]
    fn device_slugs_and_measured_nodes() {
        assert_eq!(slug("iPhone 18 Pro"), "iphone_18_pro");
        assert_eq!(slug("Pixel 9"), "pixel_9");
        // A component placed twice: its nodes are left out, the instances stay.
        let mut p = Project::blank("t");
        let mut c = crate::core::model::Component { id: 77, name: "C".into(), root: Node::new(Kind::Container) };
        c.root.children.push(Node::new(Kind::Text));
        let inner = c.root.children[0].id;
        p.components.push(c);
        let instance = || { let mut n = Node::new(Kind::ComponentRef); *n.props.component_mut() = 77; n };
        let mut page = crate::core::model::Page::new("P");
        page.root.children = vec![instance(), instance()];
        let nodes = measured_nodes(&p, &page);
        assert_eq!(nodes.iter().filter(|(_, k)| *k == Kind::ComponentRef).count(), 2);
        assert!(!nodes.iter().any(|(id, _)| *id == inner));
        page.root.children.pop();
        assert!(measured_nodes(&p, &page).iter().any(|(id, _)| *id == inner));
    }
}
