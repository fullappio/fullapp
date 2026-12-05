use crate::{ai::{builder as ai_builder, dsl}, gate::{audit, audit_browser, conformity, marketplace_bench, marketplace_compile, marketplace_pages_bench, settings_parity}, editor::{code::{check as code_check, custom}, canvas::screen}, export::{codegen, project_yaml}, run::{dart_preview, local_backend}, import::flutterflow::{self as ff_import, data as ff_import_data}, render::layout, marketplace::{self, import as marketplace_import}, core::model};
pub use fullapp_module::cli::Args;
use fullapp_module::cli::{Command, Trigger};
use std::path::{Path, PathBuf};

pub fn prepare(args: &Args) -> Result<(), i32> {
    if args.has("--code-style") {
        eprintln!("--code-style is gone: the export has one code style (standard Flutter)");
        return Err(2);
    }
    for flag in ["--project", "--base", "--layout-dump"] {
        if let Some(f) = args.value(flag) {
            crate::render::media::set_project_file(Some(Path::new(f)));
        }
    }
    crate::marketplace::test_live::configure(args).map(|_| ()).map_err(|error| {
        eprintln!("{error}");
        2
    })
}

const fn flag(name: &'static str, usage: &'static str, help: &'static str, run: fn(&Args) -> i32) -> Command {
    Command { name, trigger: Trigger::Flag, usage, help, run }
}

const fn with_value(name: &'static str, usage: &'static str, help: &'static str, run: fn(&Args) -> i32) -> Command {
    Command { name, trigger: Trigger::FlagWithValue, usage, help, run }
}

const SCREENS: Command = Command {
    name: "screens",
    trigger: Trigger::Word,
    usage: "export <project.json> <output.zip> [language|all]",
    help: "The project's App Store screenshots exported as a ZIP (every language without one).",
    run: crate::screen::screens_command,
};

pub const COMMANDS: &[Command] = &[
    SCREENS,
    flag("--marketplace-schema", "learn|check <marketplace-local> [--out <folder>] [--schema <file>]",
        "The proto schema the templates are read with, learned from their JSON, or checked against it.", marketplace_schema),
    flag("--marketplace-assets", "<marketplace-local> [--workers N] [--refresh] [--retry-dead]",
        "The media every template uses, fetched into the cache clones read them from.", marketplace_assets),
    flag("--marketplace-update", "[<marketplace-local>] [--workers N] [--rate R] [--refresh] [--no-media] [--json <report>]",
        "The marketplace folder brought up to date from the marketplace, without an account; status 1 when a check fails.", marketplace_update),
    flag("--marketplace-parity", "<marketplace-local> <folder of archives> [--only <id>,…]",
        "The Rust import against archives made otherwise.", marketplace_parity),
    flag("--marketplace-bench", "<marketplace-local | folder of zips> [--only <id>,…] [--json <report>] [--export <folder>] [--verbose]",
        "Every template imported as « Clone for Free » does, with the problems panel's errors.", marketplace_bench),
    flag("--marketplace-compile", "<marketplace-local> --work <folder> [--jobs N] [--only <id>,…] [--build-web all|N|<id>,…] [--flutter-sdk <folder>] [--keep] [--json <report>]",
        "Every template exported and analysed by Dart (some built for the web); status 1 when any doesn't compile.", marketplace_compile),
    flag("--conformity", "<marketplace-local> [--jobs N] [--only <id>,…] [--limit N] [--markdown <file>] [--json <file>] [--no-ui]",
        "Every widget type, property, trigger, action and value source of the templates: read, drawn, shown and exported?", conformity),
    with_value("--audit-browser", "<folder> [--test-live <id> --marketplace-root <folder>]",
        "The editor in a local browser harness (captures, POST /action).", audit_browser),
    with_value("--build-dart-preview", "<folder> [--project <file.json>] [--flutter-sdk <folder>]",
        "The web preview of a project (the custom code sample without --project) compiled into a folder.", build_dart_preview),
    with_value("--serve-dart-preview", "<folder>", "Serve a compiled preview; prints its address.", serve_dart_preview),
    with_value("--export-yamls", "<zip> [--project <file.json>]", "The archive « Download Project YAMLs » writes.", export_yamls),
    flag("--cloud-setup", "", "Le bucket des sauvegardes de projets dans Appwrite (cle serveur FULLAPP_APPWRITE_KEY).", cloud_setup),
    flag("--cloud-migrate", "", "Migre les anciennes sauvegardes racine dans les dossiers par utilisateur (session du compte).", cloud_migrate),
    flag("--local-backend", "status|install|start|stop|export <template> <folder>",
        "The local Firebase's tools and emulators.", local_backend),
    flag("--backend", "list | <project-dir|project.json> <action> [json-args]",
        "Manage the project's Firebase, Supabase, Appwrite and SQLite backends (tables, SQL, rows, functions, storage, users, secrets, rules, push, settings).", backend),
    with_value("--marketplace-pages-bench", "<marketplace-local> [--assets <cache>] [--json <report>] [--only <id>]",
        "Every template's pages imported, and what they gave or missed.", marketplace_pages_bench),
    flag("--dump-flutterflow", "<archive> <page or component>", "Its imported widget tree, one widget a line.", dump_flutterflow),
    flag("--flutterflow-to-project", "<archive> <project.json>",
        "A FlutterFlow archive imported as an editor project file, its media beside it.", flutterflow_to_project),
    flag("--read-flutterflow", "<archive>…", "What FlutterFlow « Download Project YAMLs » archives hold.", read_flutterflow),
    flag("--import-flutterflow", "<archive>…", "Each archive added to the local template marketplace.", import_flutterflow),
    with_value("--vignettes", "<width>", "Stdin lines « source.png<TAB>vignette.jpg » made small JPEGs.", vignettes),
    with_value("--audit", "<folder> [--settings-parity [--only <pattern>]] [--…-only] [--audit-filter <text>] [--audit-size WxH]",
        "The visual audit's captures (or the Settings states of golden/settings_parity/).", audit),
    with_value("--check-project", "<project.json>", "The AI agent's check of the builder project it edited; status 1 on an error.", check_project),
    flag("--check-custom-code", "<project.json|--custom-sample> <work folder> [--force]",
        "The custom code checked by Dart's analyzer, with the time it took.", check_custom_code),
    with_value("--check-dart", "<file or folder>", "The agent's Dart pages read against the project.json beside them; nothing written.", check_dart),
    with_value("--apply-dart", "<file or folder>", "The same checks, then the pages written into project.json.", apply_dart),
    flag("--layout-dump", "<project.json> <page> --device <name> [--out <file>]",
        "Every widget's boxes as the canvas lays the page out, in dp (gate T6).", layout_dump),
    with_value("--prepare-agent", "<folder> --project <file.json> [--request <text>]",
        "A new folder prepared as an AI Builder turn prepares it (bench T7); prints JSON.", prepare_agent),
    with_value("--collect-agent", "<folder> --base <file.json> [--out <file.json>]",
        "The project an agent left there, read and merged as after a turn, with its check and changes; prints JSON.", collect_agent),
    with_value("--export", "<folder> [--project <file.json> | --flutterflow <archive> | --custom-sample | --all]",
        "A project's Flutter code (the Travel App sample's without one), with the export's checks.", export),
    with_value("--generate", "<folder> [same projects as --export]",
        "Only what the code generator writes, without the export's checks (gate T5).", export),
];

pub static WINDOW_OPTIONS: &[(&str, &str)] = &[
    ("--screenshot <file.png>", "Draw about 120 frames offline (the sample project), save the window and quit"),
    ("--preview", "Start in Preview"),
    ("--window-size WxH", "The window's inner size"),
    ("--interface-scale <factor>", "The interface's zoom"),
    ("--test-live <id> [--marketplace-root <folder>] [--flutter-sdk <folder>]", "A marketplace template in a window of its own, built for the web"),
    ("--agent-window", "The AI Agent panel open in its own window"),
    ("--open-dart-preview <web folder>", "A compiled web preview opened"),
    ("--marketplace", "The dashboard's Templates page"),
    ("--project <file.json> | --custom-sample", "With --screenshot: the project shown"),
    ("--page <name>, --canvas-device <name>, --landscape, --canvas-dark, --no-frame, --no-safe-area", "With --screenshot: the canvas"),
    ("--canvas-folded, --canvas-fold <0..1>, --canvas-turn <0..1>", "With --screenshot: a foldable closed, a fold or the orientation turn frozen part way"),
    ("--dashboard [--dashboard-page templates|resources|list]", "With --screenshot: the dashboard"),
    ("--left <tab>, --settings-section <n> [--settings-backend <Firebase|Supabase|…>], --select-kind <Kind> [--spec <name>], --select-button, --gallery <n>", "With --screenshot: panels and selection"),
    ("--schema-sample [--api-open] [--agent-open], --prop-query <text>, --icon-picker <tab>", "With --screenshot: review scenes"),
    ("--nav-component, --flow, --flow-pick, --flow-widget <texte> [--flow-index <n>], --custom-tab <n>, --custom-flow, --builder-light", "With --screenshot: review scenes"),
    ("--localrun, --localrun-panel, --localrun-devices, --localrun-logs, --localrun-window", "With --screenshot: Local Run"),
];

fn fail(code: i32, message: impl std::fmt::Display) -> i32 {
    eprintln!("{message}");
    code
}

fn read_project(f: &str) -> Result<model::Project, String> {
    std::fs::read_to_string(f).map_err(|e| e.to_string()).and_then(|t| model::project_from_json(&t))
}

fn after(args: &Args, flag: &str) -> Args {
    args.after(flag).unwrap_or_default()
}

fn cloud_setup(_args: &Args) -> i32 {
    let variable = fullapp_account::admin::ADMIN_KEY_VAR;
    let Some(key) = std::env::var(variable).ok().filter(|key| !key.trim().is_empty()) else {
        eprintln!("{variable} introuvable : posez la cle serveur Appwrite avant de lancer --cloud-setup");
        return 2;
    };
    match fullapp_account::admin::ensure_projects_bucket(&fullapp_account::Config::load(), &key) {
        Ok(fullapp_account::admin::BucketState::Created) => {
            println!("Bucket \"projects\" cree dans Appwrite.");
            0
        }
        Ok(fullapp_account::admin::BucketState::Updated) => {
            println!("Bucket \"projects\" mis a jour (permissions par fichier, dossiers).");
            0
        }
        Ok(fullapp_account::admin::BucketState::Unchanged) => {
            println!("Bucket \"projects\" deja conforme.");
            0
        }
        Err(error) => {
            eprintln!("{error}");
            1
        }
    }
}

fn cloud_migrate(_args: &Args) -> i32 {
    let config = fullapp_account::Config::load();
    let vault = fullapp_account::Vault::new(&config, &crate::brand::data_dir());
    let Some(secret) = vault.load() else {
        eprintln!("Aucune session : connectez-vous a FullApp avant de lancer --cloud-migrate.");
        return 2;
    };
    let client = fullapp_account::Client::new(config);
    let user = match client.account(&secret) {
        Ok(user) => user,
        Err(error) => {
            eprintln!("{}", error.message());
            return 2;
        }
    };
    let legacy = match crate::cloud::legacy_files(&client, &secret, &user.id) {
        Ok(files) => files,
        Err(error) => return fail(1, error),
    };
    if legacy.is_empty() {
        println!("Aucune ancienne sauvegarde a la racine.");
        return 0;
    }
    match crate::cloud::migrate_legacy(&client, &secret, &user.id, &legacy, Some(&crate::studio::projects_dir())) {
        Ok(report) => {
            println!(
                "{} sauvegarde(s) migree(s), {} ignoree(s), {} liee(s) localement, {} en echec.",
                report.migrated,
                report.skipped,
                report.linked,
                report.failed.len()
            );
            for error in &report.failed {
                eprintln!("- {error}");
            }
            if report.failed.is_empty() { 0 } else { 1 }
        }
        Err(error) => fail(1, error),
    }
}

fn marketplace_schema(args: &Args) -> i32 {
    marketplace_import::learn::cli(&after(args, "--marketplace-schema")).map_or_else(|e| fail(1, e), |_| 0)
}

fn marketplace_assets(args: &Args) -> i32 {
    marketplace_import::assets::cli(&after(args, "--marketplace-assets")).map_or_else(|e| fail(1, e), |_| 0)
}

fn marketplace_update(args: &Args) -> i32 {
    match marketplace_import::update::cli(&after(args, "--marketplace-update"), crate::marketplace::template_page::catalog_root()) {
        Ok(true) => 0,
        Ok(false) => 1,
        Err(e) => fail(2, e),
    }
}

fn marketplace_parity(args: &Args) -> i32 {
    marketplace_import::parity::cli(&after(args, "--marketplace-parity")).map_or_else(|e| fail(1, e), |_| 0)
}

fn marketplace_bench(args: &Args) -> i32 {
    marketplace_bench::run(args).map_or_else(|e| fail(2, e), |_| 0)
}

fn marketplace_compile(args: &Args) -> i32 {
    match marketplace_compile::run(args) {
        Ok(true) => 0,
        Ok(false) => 1,
        Err(e) => fail(2, e),
    }
}

fn conformity(args: &Args) -> i32 {
    conformity::run(args).map_or_else(|e| fail(2, e), |_| 0)
}

fn audit_browser(args: &Args) -> i32 {
    let dir = args.value("--audit-browser").unwrap_or_default();
    audit_browser::run(Path::new(dir), args).expect("browser validation adapter failed");
    0
}

fn build_dart_preview(args: &Args) -> i32 {
    let dir = args.value("--build-dart-preview").unwrap_or_default();
    let Some(sdk) = args.path("--flutter-sdk").or_else(|| crate::run::localrun::detect_sdks("").first().map(|s| s.path.clone())) else {
        return fail(1, "Flutter SDK not found: install Flutter or give it with --flutter-sdk <folder>");
    };
    let project = match args.value("--project") {
        Some(f) => match read_project(f) {
            Ok(p) => p,
            Err(e) => return fail(1, format!("can't read {f}: {e}")),
        },
        None => custom::sample_project(),
    };
    if let Err(error) = dart_preview::build(&project, &sdk, Path::new(dir), &std::sync::atomic::AtomicBool::new(false), &mut |line| println!("{line}")) {
        return fail(1, error);
    }
    0
}

fn serve_dart_preview(args: &Args) -> i32 {
    let dir = args.value("--serve-dart-preview").unwrap_or_default();
    let server = match dart_preview::PreviewServer::start(Path::new(dir)) {
        Ok(server) => server,
        Err(e) => return fail(1, format!("Cannot serve the preview from {dir}: {e}")),
    };
    println!("{}", server.url);
    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

fn export_yamls(args: &Args) -> i32 {
    let out = args.value("--export-yamls").unwrap_or_default();
    let project = match args.value("--project") {
        Some(f) => match read_project(f) {
            Ok(p) => p,
            Err(e) => return fail(1, format!("can't read {f}: {e}")),
        },
        None => model::project_from_template("Travel App", "My App"),
    };
    if let Err(e) = std::fs::write(out, project_yaml::zip(&project_yaml::files(&project))) {
        return fail(1, format!("can't write {out}: {e}"));
    }
    0
}

fn local_backend(args: &Args) -> i32 {
    local_backend::cli(&after(args, "--local-backend")).map_or_else(|e| fail(1, e), |_| 0)
}

fn backend(args: &Args) -> i32 {
    crate::ai::backend_mcp::cli(after(args, "--backend").words())
}

fn marketplace_pages_bench(args: &Args) -> i32 {
    let dir = args.value("--marketplace-pages-bench").unwrap_or_default();
    marketplace_pages_bench::run(Path::new(dir), args.path("--assets").as_deref(), args.path("--json").as_deref(), args.value("--only")).map_or_else(|e| fail(1, e), |_| 0)
}

fn dump_flutterflow(args: &Args) -> i32 {
    let Some([path, name]) = args.values("--dump-flutterflow", 2) else { return fail(2, "--dump-flutterflow <archive> <name>") };
    let path = Path::new(path);
    let project = match ff_import::read_archive(path).and_then(|f| ff_import::project_from_at(&f, Some(path))) {
        Ok((project, _)) => project,
        Err(e) => return fail(1, e),
    };
    fn dump(n: &model::Node, depth: usize) {
        let p = &n.props;
        println!("{}{:?} {:?} w={:?}:{} h={:?}:{} pad={:?} flex={} cross={:?} main={:?} align={:?} self={:?} fill={:?} text={:?} img={:?} icon={:?}/{} color={:?} visible={} bindings={:?}",
            "  ".repeat(depth), n.kind, n.name, p.width_mode, p.width, p.height_mode, p.height, p.padding, p.flex, p.cross_axis(), p.main_axis(), (p.align().x, p.align().y), p.spec.get("align_self"), p.fill(), p.text(), p.image_path(),
            p.icon(), p.icon_size(), p.color(), p.visible, p.bindings.keys().collect::<Vec<_>>());
        for c in &n.children { dump(c, depth + 1); }
    }
    for page in project.pages.iter().filter(|p| p.name == *name) { println!("page {} bar={:?}", page.name, page.app_bar.as_ref().map(|b| (&b.title, b.toolbar_height))); dump(&page.root, 1); }
    for c in project.components.iter().filter(|c| c.name == *name) { println!("component {}", c.name); dump(&c.root, 1); }
    for (k, v) in project.settings.iter().filter(|(k, _)| k.starts_with(crate::core::project_setting::theme::PREFIX) || k.starts_with(crate::core::project_setting::navbar::PREFIX)) { println!("setting {k} = {v}"); }
    0
}

fn flutterflow_to_project(args: &Args) -> i32 {
    let Some([archive, out]) = args.values("--flutterflow-to-project", 2) else { return fail(2, "--flutterflow-to-project <archive> <project.json>") };
    let archive = Path::new(archive);
    match ff_import::read_archive(archive).and_then(|f| ff_import::project_from_at(&f, Some(archive))) {
        Ok((mut project, r)) => {
            let out_path = Path::new(out);
            let base = out_path.parent().filter(|p| !p.as_os_str().is_empty()).map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from("."));
            let base = base.canonicalize().unwrap_or(base);
            let media = base.join(out_path.with_extension("media").file_name().unwrap_or_default());
            match ff_import_data::own_media(&mut project, &media, Some(&base)) {
                Ok(n) if n > 0 => println!("  {n} media files copied into {}", media.display()),
                Ok(_) => {}
                Err(e) => eprintln!("  media: {e}"),
            }
            if let Err(e) = std::fs::write(out, model::project_to_json(&project)) {
                return fail(1, format!("{out}: {e}"));
            }
            println!("{out}: {} — {} pages, {} components, {} widgets, {} actions ({} left out, {} values unread)", r.app_name, r.pages, r.components, r.widgets, r.actions, r.actions_skipped, r.action_values_unread);
            print_action_audit(&r);
            for note in &r.action_notes { println!("  actions: {note}"); }
            for line in &r.data { println!("  {line}"); }
            if !r.unknown.is_empty() { println!("  kept as labelled boxes: {:?}", r.unknown); }
            for (name, changes) in &r.code_rewrites { println!("  custom code {name}: {}", changes.join(", ")); }
            0
        }
        Err(e) => fail(1, format!("{}: {e}", archive.display())),
    }
}

fn read_flutterflow(args: &Args) -> i32 {
    flutterflow_archives(args, "--read-flutterflow", false)
}

fn import_flutterflow(args: &Args) -> i32 {
    flutterflow_archives(args, "--import-flutterflow", true)
}

fn flutterflow_archives(args: &Args, flag: &str, save: bool) -> i32 {
    for path in after(args, flag).words().iter().take_while(|a| !a.starts_with("--")) {
        let path = Path::new(path);
        let result = if save { marketplace::import_flutterflow(path).map(|i| (i.report, i.added)) }
            else { ff_import::read_archive(path).and_then(|f| ff_import::project_from_at(&f, Some(path))).map(|(_, r)| (r, 0)) };
        match result {
            Ok((r, added)) => {
                println!("{}: {} — {} pages, {} components, {} widgets, {} values shown as [name], {} actions ({} left out){}", path.display(), r.app_name, r.pages, r.components, r.widgets, r.placeholders, r.actions, r.actions_skipped,
                    if save { format!(", {added} templates added") } else { String::new() });
                if !r.unknown.is_empty() { println!("  kept as labelled boxes: {:?}", r.unknown); }
                if r.action_values_unread > 0 { println!("  {} action values unread", r.action_values_unread); }
                print_action_audit(&r);
                for note in &r.action_notes { println!("  actions: {note}"); }
                for line in &r.data { println!("  {line}"); }
                for (name, changes) in &r.code_rewrites { println!("  custom code {name}: {}", changes.join(", ")); }
            }
            Err(e) => return fail(1, format!("{}: {e}", path.display())),
        }
    }
    0
}

fn print_action_audit(r: &ff_import::Report) {
    fn counts(m: &std::collections::BTreeMap<String, usize>) -> String {
        let mut rows: Vec<(&String, usize)> = m.iter().map(|(k, n)| (k, *n)).collect();
        rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        rows.iter().map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", ")
    }
    if !r.action_triggers.is_empty() { println!("  actions by trigger: {}", counts(&r.action_triggers)); }
    if !r.action_kinds.is_empty() { println!("  actions by type: {}", counts(&r.action_kinds)); }
    for (why, n) in &r.action_skips { println!("  actions left out by reason: {n} — {why}"); }
}

fn vignettes(args: &Args) -> i32 {
    let width = args.value("--vignettes").unwrap_or_default();
    settings_parity::vignettes(width.parse().unwrap_or(800)).map_or_else(|e| fail(1, e), |_| 0)
}

fn audit(args: &Args) -> i32 {
    let dir = Path::new(args.value("--audit").unwrap_or_default());
    if args.has("--settings-parity") {
        return settings_parity::run(dir, args.value("--only")).map_or_else(|e| fail(1, e), |_| 0);
    }
    audit::run(dir, args).expect("visual audit failed");
    0
}

fn check_project(args: &Args) -> i32 {
    let (ok, report) = ai_builder::check_report(Path::new(args.value("--check-project").unwrap_or_default()));
    println!("{report}");
    if ok { 0 } else { 1 }
}

fn check_custom_code(args: &Args) -> i32 {
    let Some([what, dir]) = args.values("--check-custom-code", 2) else { return fail(2, "usage: --check-custom-code <project.json|--custom-sample> <work folder> [--force]") };
    let p = if what == "--custom-sample" {
        custom::sample_project()
    } else {
        match read_project(what) {
            Ok(p) => p,
            Err(e) => return fail(1, format!("can't read {what}: {e}")),
        }
    };
    let sdk = code_check::sdk(None);
    let began = std::time::Instant::now();
    let outcome = code_check::check(&p, sdk.as_deref(), Path::new(dir), &std::sync::atomic::AtomicBool::new(false), args.has("--force"));
    let seconds = began.elapsed().as_secs_f32();
    match outcome {
        code_check::Outcome::Checked { errors, skipped } => {
            for e in &errors { println!("{}", e.describe()); }
            println!("{} error(s) in {seconds:.1} s{}", errors.len(), if skipped { " (unchanged since the last check: not run again)" } else { "" });
            if errors.is_empty() { 0 } else { 1 }
        }
        code_check::Outcome::NoSdk => {
            println!("{}", code_check::NO_SDK_NOTE);
            1
        }
        code_check::Outcome::Cancelled => 1,
        code_check::Outcome::Failed(e) => fail(1, format!("the check failed: {e}")),
    }
}

fn check_dart(args: &Args) -> i32 {
    dart_files(args.value("--check-dart").unwrap_or_default(), false)
}

fn apply_dart(args: &Args) -> i32 {
    dart_files(args.value("--apply-dart").unwrap_or_default(), true)
}

fn dart_files(f: &str, apply: bool) -> i32 {
    let (ok, report) = dsl::workspace::check(Path::new(f), apply);
    println!("{report}");
    if ok { 0 } else { 1 }
}

fn required_project(args: &Args, flag: &str) -> Result<model::Project, i32> {
    let Some(f) = args.value(flag) else { return Err(fail(2, format!("{flag} <file.json> is missing"))) };
    read_project(f).map_err(|e| fail(1, format!("can't read {f}: {e}")))
}

fn layout_dump(args: &Args) -> i32 {
    let Some([file, page]) = args.values("--layout-dump", 2) else { return fail(2, "--layout-dump <project.json> <page> --device <name> [--out <file>]") };
    let device = args.value("--device").map(str::to_string).unwrap_or_else(|| screen::DEVICES[0].name.to_string());
    let project = match read_project(file) {
        Ok(p) => p,
        Err(e) => return fail(1, format!("can't read {file}: {e}")),
    };
    match layout::dump::page(&project, page, &device) {
        Ok(rows) => {
            let text = layout::dump::to_json(&rows);
            match args.value("--out") {
                Some(out) => {
                    if let Err(e) = std::fs::write(out, text) {
                        return fail(1, format!("can't write {out}: {e}"));
                    }
                }
                None => println!("{text}"),
            }
            0
        }
        Err(e) => fail(1, e),
    }
}

fn prepare_agent(args: &Args) -> i32 {
    let d = args.value("--prepare-agent").unwrap_or_default();
    let p = match required_project(args, "--project") {
        Ok(p) => p,
        Err(code) => return code,
    };
    let dir = Path::new(d);
    if dir.read_dir().is_ok_and(|mut e| e.next().is_some()) {
        return fail(1, format!("{d} isn't empty: prepare a new folder"));
    }
    let dir = match std::fs::create_dir_all(dir).and_then(|_| std::fs::canonicalize(dir)) {
        Ok(dir) => dir,
        Err(e) => return fail(1, format!("{d}: {e}")),
    };
    let flutter = ai_builder::detected_flutter();
    let prepared = match ai_builder::prepare_turn(&dir, &p, flutter.as_ref().map(|(r, v)| (r.as_path(), v.as_str()))) {
        Ok(prepared) => prepared,
        Err(e) => return fail(1, e),
    };
    ai_builder::note_custom_code_errors(&dir, &p);
    let prompt = match args.value("--request").map(|r| ai_builder::turn_prompt(&p, r, "edit", ai_builder::export_note(&prepared.export).as_deref())).transpose() {
        Ok(prompt) => prompt,
        Err(e) => return fail(1, e),
    };
    let exe = std::env::current_exe().unwrap_or_default();
    println!("{}", serde_json::to_string_pretty(&serde_json::json!({
        "dir": dir.display().to_string(),
        "prompt": prompt,
        "mcp_config": crate::ai::mcp_tools::claude_config(&exe, &dir),
        "exe": exe.display().to_string(),
        "flutter": flutter.as_ref().map(|(r, v)| format!("{} ({v})", r.display())),
        "export": match &prepared.export { Ok(e) => format!("ok: {} files", e.files), Err(e) => format!("failed: {e}") },
        "written": prepared.written,
    })).unwrap_or_default());
    0
}

fn collect_agent(args: &Args) -> i32 {
    let d = args.value("--collect-agent").unwrap_or_default();
    let base = match required_project(args, "--base") {
        Ok(p) => p,
        Err(code) => return code,
    };
    let file = Path::new(d).join(ai_builder::PROJECT_FILE);
    let text = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(e) => return fail(1, format!("{}: {e}", file.display())),
    };
    let (incoming, unknown) = match ai_builder::load_agent_project_checked(&text, &base) {
        Ok(loaded) => loaded,
        Err(e) => {
            println!("{}", serde_json::json!({ "loaded": false, "error": e }));
            return 1;
        }
    };
    let (p, _) = ai_builder::merge_agent(Some(&base), &base, &incoming).unwrap_or((incoming, false));
    let (ok, report) = ai_builder::check_report(&file);
    if let Some(out) = args.value("--out") {
        if let Err(e) = std::fs::write(out, model::project_to_json(&p)) {
            return fail(1, format!("{out}: {e}"));
        }
    }
    println!("{}", serde_json::to_string_pretty(&serde_json::json!({
        "loaded": true,
        "changed": p != base,
        "diff": if p == base { String::new() } else { ai_builder::project_diff(&base, &p) },
        "unknown_fields": unknown,
        "check_ok": ok,
        "check": report,
    })).unwrap_or_default());
    0
}

fn export(args: &Args) -> i32 {
    let generate = args.value("--generate");
    let Some(dir) = args.value("--export").or(generate) else { return 2 };
    let saved = match args.value("--project") {
        Some(f) => match read_project(f) {
            Ok(p) => Some(p),
            Err(e) => return fail(1, format!("can't read {f}: {e}")),
        },
        None => None,
    };
    let imported = args.value("--flutterflow").and_then(|f| {
        let path = Path::new(f);
        let template = path.parent().and_then(|p| p.parent()).is_some_and(|root| root.join("catalog.json").is_file());
        let imported = if template {
            let root = path.parent().and_then(|p| p.parent()).unwrap_or(path);
            let id = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            crate::marketplace::template_page::import(root, &id)
        } else {
            ff_import::read_archive(path).and_then(|files| ff_import::project_from_at(&files, Some(path)))
        };
        imported.map(|(p, _)| p).map_err(|e| eprintln!("{e}")).ok()
    });
    let saved = saved.or(imported);
    let p = if let Some(p) = saved { p } else if args.has("--custom-sample") { custom::sample_project() } else if args.has("--all") { codegen::kitchen_sink() } else { model::project_from_template("Travel App", "My App") };
    if generate.is_some() {
        let files = codegen::all_files(&p);
        for f in &files {
            let path = Path::new(dir).join(&f.path);
            let written = path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::write(&path, &f.text));
            if let Err(e) = written {
                return fail(1, format!("can't write {}: {e}", path.display()));
            }
        }
        println!("generated {} files in {dir}", files.len());
        return 0;
    }
    match codegen::export_report(&p, Path::new(dir)) {
        Ok((n, kept)) => {
            println!("wrote {n} files to {dir}");
            let errors = codegen::hand_edit_errors(&kept);
            for file in kept.iter().filter(|f| !codegen::is_generated_code(f)) { eprintln!("kept your changes in {file}"); }
            if !errors.is_empty() {
                for e in &errors { eprintln!("error: {e}"); }
                return 1;
            }
            0
        }
        Err(e) => fail(1, format!("export failed: {e}")),
    }
}
