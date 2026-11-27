//! Generation from the dashboard, using the same agent and project import as the editor.
use crate::{ai::builder as ai_builder, studio::*, core::model::*};
use egui::{vec2, Color32, RichText, Ui};
use std::path::PathBuf;
use crate::ai::builder::AiBuilder;
use crate::editor::Editor;
use crate::run::localrun::LocalRun;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Generation {
    #[default]
    App,
    Page,
    Component,
    Content,
}

impl Generation {
    const ALL: [Self; 4] = [Self::App, Self::Page, Self::Component, Self::Content];
    fn label(self) -> &'static str {
        match self {
            Self::App => "Application",
            Self::Page => "Page",
            Self::Component => "Component",
            Self::Content => "Content",
        }
    }
    fn hint(self) -> &'static str {
        match self {
            Self::App => "Describe your app, its audience, pages and style…",
            Self::Page => "Describe a page, its layout and what people should be able to do…",
            Self::Component => "Describe a reusable card, navigation bar, form or other component…",
            Self::Content => "Describe the text, sample data or theme you want to generate…",
        }
    }
    pub(crate) fn examples(self) -> [&'static str; 3] {
        match self {
            Self::App => ["A fitness app with workouts and progress tracking", "A shop for handmade products with a cart", "A travel app with destinations and saved trips"],
            Self::Page => ["A welcoming onboarding page with three steps", "A profile page with editable account details", "A dashboard with a weekly activity summary"],
            Self::Component => ["A product card with an image, price and save button", "A reusable sign-up form with validation", "A bottom navigation bar with four destinations"],
            Self::Content => ["Write friendly French onboarding text and button labels", "Add realistic sample products and descriptions", "Create a calm blue theme with readable typography"],
        }
    }
    fn instruction(self) -> &'static str {
        match self {
            Self::App => "Build a complete application with coherent pages, navigation, reusable components and useful content. Use the initial blank HomePage as the app's home page.",
            Self::Page => "Create a new page with complete layout, useful content and working interactions. Preserve existing pages and components; connect the new page where appropriate.",
            Self::Component => "Create a reusable component in the project's components collection with a complete widget tree and meaningful content. Place an instance on the initial page so the person can preview it. Preserve existing content.",
            Self::Content => "Generate and apply the requested copy, sample data or visual theme in the builder project. Preserve its existing structure and interactions. Use the language requested by the person; do not only return suggestions in chat.",
        }
    }
}

pub struct HomeAi {
    pub kind: Generation,
    pub prompt: String,
    pub images: Vec<PathBuf>,
    pub name: String,
    pub target: Option<PathBuf>,
    pub setup: bool,
    pub error: Option<String>,
    pub settings: std::collections::BTreeMap<String, String>,
    pub creation: Option<crate::ai::home::progress::Creation>,
}

impl Default for HomeAi {
    fn default() -> Self {
        Self { kind: Generation::App, prompt: String::new(), images: Vec::new(), name: "My AI App".into(), target: None, setup: false, error: None, settings: Default::default(), creation: None }
    }
}

pub fn composer(app: &mut FlowApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    if !app.ai.checked { ai_builder::check_all(&mut app.ai, &ctx); }
    let running = *app.ai.running.lock().unwrap();
    let mut generate = false;
    egui::Frame::new().fill(Color32::from_rgb(0x20, 0x1D, 0x36))
        .stroke(egui::Stroke::new(1.0, Color32::from_rgb(0x44, 0x3A, 0x73)))
        .corner_radius(14).inner_margin(egui::Margin::same(20)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new("Build anything with AI").size(25.0).strong().color(TEXT));
        ui.label(RichText::new("Turn your idea into an app, a page, a component or ready-to-use content.").color(MUTED));
        ui.add_space(12.0);
        ui.add_enabled_ui(!running, |ui| {
            ui.horizontal_wrapped(|ui| {
                for kind in Generation::ALL {
                    if ui.selectable_label(app.home_ai.kind == kind, kind.label()).clicked() {
                        app.home_ai.kind = kind;
                        app.home_ai.error = None;
                    }
                }
            });
            ui.add_space(8.0);
            let selected = app.home_ai.target.as_ref().and_then(|path| app.projects.iter().find(|p| &p.path == path))
                .map(|p| p.project.name.as_str()).unwrap_or("New project").to_string();
            ui.horizontal_wrapped(|ui| {
                ui.label("Create in");
                egui::ComboBox::from_id_salt("home_ai_target").width(200.0)
                    .selected_text(if app.home_ai.kind == Generation::App { "New project" } else { &selected }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut app.home_ai.target, None, "New project");
                    if app.home_ai.kind != Generation::App {
                        for entry in &app.projects {
                            ui.selectable_value(&mut app.home_ai.target, Some(entry.path.clone()), &entry.project.name);
                        }
                    }
                });
                if app.home_ai.kind == Generation::App || app.home_ai.target.is_none() {
                    ui.add(egui::TextEdit::singleline(&mut app.home_ai.name).hint_text("Project name").desired_width(210.0));
                }
            });
            ui.add_space(10.0);
            let composer_id = egui::Id::new("home_ai_prompt");
            #[cfg(target_os = "macos")]
            {
                let paste = ui.memory(|memory| memory.has_focus(composer_id))
                    && ui.input(|input| app.ai.composer_paste_requested(input, std::time::Instant::now()));
                if paste && paste_image(&mut app.home_ai) {
                    ui.input_mut(|input| input.events.retain(|event| !matches!(event, egui::Event::Paste(_))));
                }
            }
            let response = ui.add(egui::TextEdit::multiline(&mut app.home_ai.prompt)
                .id(composer_id).hint_text(app.home_ai.kind.hint())
                .desired_rows(3).desired_width(f32::INFINITY));
            generate |= response.has_focus() && ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter));
            let mut remove = None;
            for (i, path) in app.home_ai.images.iter().enumerate() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("Reference: {}", path.file_name().unwrap_or_default().to_string_lossy()));
                    if ui.small_button("Remove").clicked() { remove = Some(i); }
                });
            }
            if let Some(i) = remove { app.home_ai.images.remove(i); }
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                #[cfg(target_os = "macos")]
                if ui.small_button("Paste image").on_hover_text("Attach a reference image to your description.").clicked() && !paste_image(&mut app.home_ai) {
                    app.home_ai.error = Some("No supported image on the clipboard".into());
                }
                ui.label(RichText::new("Try:").color(MUTED).size(12.0));
                for example in app.home_ai.kind.examples() {
                    if ui.small_button(example).clicked() { app.home_ai.prompt = example.into(); }
                }
            });
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                let statuses = app.ai.status.lock().unwrap().clone();
                egui::ComboBox::from_id_salt("home_ai_agent").width(140.0)
                    .selected_text(ai_builder::AGENTS[app.ai.sel].name()).show_ui(ui, |ui| {
                    for (i, agent) in ai_builder::AGENTS.iter().enumerate() {
                        ui.selectable_value(&mut app.ai.sel, i, agent.name());
                    }
                });
                let status = &statuses[app.ai.sel];
                let (label, color) = if !status.looked { ("Checking…", MUTED) }
                    else if status.path.is_none() { ("Set up to generate", MUTED) }
                    else if status.signed_in == Some(false) { ("Sign in to generate", YELLOW) }
                    else if status.signed_in == Some(true) { ("Signed in", GREEN) }
                    else { ("Connection not verified", MUTED) };
                ui.label(RichText::new(label).color(color).size(12.0));
                if ui.button("Set up AI").clicked() { app.home_ai.setup = true; }
                let button = egui::Button::new(RichText::new("Generate with AI").strong().color(Color32::WHITE))
                    .fill(ACCENT).corner_radius(8).min_size(vec2(165.0, 36.0));
                generate |= ui.add_enabled(!app.home_ai.prompt.trim().is_empty(), button).clicked();
            });
        });
        ui.add_space(6.0);
        ui.label(RichText::new("Uses your connected AI account. Review the result and keep editing in the builder.").color(MUTED).size(11.5));
        if running {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("An AI generation is in progress.");
                if ui.button("View generation").clicked() {
                    if let Some(creation) = &mut app.home_ai.creation { creation.visible = true; }
                    else { app.view = View::Editor; app.ai.open = true; }
                }
            });
        }
        if let Some(error) = &app.home_ai.error { ui.label(RichText::new(error).color(YELLOW)); }
    });
    if generate && !running { start(app, &ctx); }
}

#[cfg(target_os = "macos")]
fn paste_image(home_ai: &mut HomeAi) -> bool {
    let Some(image) = fullapp_platform::clipboard::read_clipboard_image() else { return false };
    // Home drafts have no project yet. Keep their PNG bytes separate from the
    // last open project's export; the absolute attachment path survives creation.
    attach_image(home_ai, image, &projects_dir().join(".draft-attachments"));
    true
}

#[cfg(target_os = "macos")]
fn attach_image(home_ai: &mut HomeAi, image: fullapp_platform::clipboard::ClipboardImage, directory: &std::path::Path) {
    match fullapp_platform::clipboard::attachment(image, directory) {
        Ok(path) => {
            home_ai.images.push(path);
            home_ai.error = None;
        }
        Err(error) => home_ai.error = Some(format!("Couldn't attach clipboard image: {error}")),
    }
}

pub fn setup_window(local: &mut LocalRun, ai: &mut AiBuilder, home_ai: &mut HomeAi, editor: &mut Editor, ctx: &egui::Context) {
    if !home_ai.setup { return; }
    let mut open = true;
    egui::Window::new("Set up AI generation").id(egui::Id::new("home_ai_setup")).open(&mut open)
        .default_size(vec2(620.0, 540.0)).max_height((ctx.content_rect().height() - 100.0).max(350.0))
        .vscroll(true).show(ctx, |ui| {
        // Configure the home draft without changing or autosaving the last open project.
        let mut settings = std::mem::take(&mut home_ai.settings);
        editor.project.swap_settings(&mut settings);
        ai_builder::home_agents_panel(local, ai, editor, ui);
        editor.project.swap_settings(&mut settings);
        home_ai.settings = settings;
        ui.add_space(12.0);
        ui.label("Your description is kept on the home page. Close this window when you are ready to generate.");
    });
    home_ai.setup &= open;
}

fn request(kind: Generation, prompt: &str, images: &[PathBuf]) -> String {
    let images = images.iter().map(|path| format!("\n[Attached image at {}]", serde_json::json!(path.to_string_lossy()))).collect::<String>();
    format!("{}\n\nPerson's request:\n{}{images}\n\nApply the result to the editable builder project using the fullapp tools or fullapp/project.json. Check the project before finishing and summarize what you created.", kind.instruction(), prompt.trim())
}

fn start(app: &mut FlowApp, ctx: &egui::Context) {
    app.home_ai.error = None;
    if app.home_ai.prompt.trim().is_empty() || *app.ai.running.lock().unwrap() { return; }
    let status = app.ai.status.lock().unwrap()[app.ai.sel].clone();
    if status.path.is_none() || status.signed_in == Some(false) {
        app.home_ai.error = Some("Connect your AI agent, then select Generate with AI. Your description has been kept.".into());
        app.home_ai.setup = true;
        return;
    }
    if app.dirty_at.is_some() && !app.save() {
        app.home_ai.error = Some("Save the current project before starting another generation.".into());
        return;
    }
    let target = if app.home_ai.kind == Generation::App { None } else { app.home_ai.target.clone() };
    let (mut project, path) = if let Some(path) = target {
        // Reload the saved project so generation never starts from a stale dashboard thumbnail.
        match std::fs::read_to_string(&path).map_err(|e| e.to_string())
            .and_then(|s| crate::core::model::project_from_json(&s)) {
            Ok(project) => (project, path),
            Err(error) => { app.home_ai.error = Some(format!("Could not open the selected project: {error}")); return; }
        }
    } else {
        let name = if app.home_ai.name.trim().is_empty() { "My AI App" } else { app.home_ai.name.trim() };
        let project = Project::blank(name);
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
        let path = projects_dir().join(format!("{}-ai-{stamp}-{}.json", package_for(name), new_id()));
        (project, path)
    };
    for (key, value) in &app.home_ai.settings {
        project.settings.insert(key.clone(), value.clone());
    }
    // Generation must apply edits even if a previous conversation was in planning mode.
    if crate::core::project_setting::ai::MODE.str(&project) == "plan" { crate::core::project_setting::ai::MODE.set(&mut project, "edit"); }
    project.updated = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
    if !app.no_save {
        if let Err(error) = save_project(&path, &project) {
            app.home_ai.error = Some(format!("Could not save the project: {error}"));
            return;
        }
    }
    let creation = crate::ai::home::progress::Creation::new(app.home_ai.kind, project.name.clone(), app.home_ai.prompt.clone(), app.home_ai.images.clone());
    let prompt = request(app.home_ai.kind, &app.home_ai.prompt, &app.home_ai.images);
    app.open_project(project, Some(path.clone()));
    // Isolate this request from another project's agent conversation and export directory.
    crate::run::localrun::ensure_folder(&mut app.local, &mut app.editor);
    app.ai.for_project = path.display().to_string();
    app.ai.chat.lock().unwrap().clear();
    app.ai.turns = 0;
    app.ai.kept.clear();
    *app.ai.pending_project.lock().unwrap() = None;
    app.ai.open = true;
    app.ai.window = false;
    app.ai.setup = false;
    app.ai.prompt = prompt;
    ai_builder::send_generation(&mut app.local, &mut app.ai, &mut app.editor, ctx);
    if *app.ai.running.lock().unwrap() || app.ai.prompt.is_empty() {
        app.home_ai.creation = Some(creation);
        app.dashboard.ai_open = false;
        ctx.request_repaint();
    }
    // Retain the dashboard draft on a synchronous export failure, so retrying is possible.
    if app.ai.prompt.is_empty() { app.home_ai.prompt.clear(); app.home_ai.images.clear(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::audit::ui_test;

    fn dashboard() -> (egui::Context, FlowApp) {
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        app.view = View::Dashboard;
        app.dashboard.ai_open = true;
        app.ai.checked = true;
        for status in app.ai.status.lock().unwrap().iter_mut() { status.looked = true; }
        (ctx, app)
    }

    #[test]
    fn dashboard_modes_examples_and_disconnected_generation_keep_the_draft() {
        for size in [[1100.0, 700.0], [1600.0, 1000.0]] {
            let (ctx, mut app) = dashboard();
            let before = app.project.clone();
            for kind in Generation::ALL {
                ui_test::click(&ctx, &mut app, size, kind.label());
                assert!(app.home_ai.kind == kind);
                ui_test::click(&ctx, &mut app, size, kind.examples()[0]);
                assert_eq!(app.home_ai.prompt, kind.examples()[0]);
            }
            ui_test::click(&ctx, &mut app, size, "Generate with AI");
            assert!(app.view == View::Dashboard);
            assert!(app.home_ai.setup);
            assert_eq!(app.home_ai.prompt, Generation::Content.examples()[0]);
            assert_eq!(app.project, before);
            assert_eq!(app.ai.turns, 0);
        }
    }

    #[test]
    fn invalid_destination_and_signed_out_agent_do_not_modify_a_project() {
        let (ctx, mut app) = dashboard();
        app.home_ai.kind = Generation::Page;
        app.home_ai.prompt = "Create my profile".into();
        app.home_ai.target = Some(PathBuf::from("/no-such-fullapp-project.json"));
        let before = app.project.clone();
        app.ai.status.lock().unwrap()[0].path = Some(PathBuf::from("/not-executed"));
        app.ai.status.lock().unwrap()[0].signed_in = Some(false);
        start(&mut app, &ctx);
        assert!(app.home_ai.setup);
        app.ai.status.lock().unwrap()[0].signed_in = Some(true);
        start(&mut app, &ctx);
        assert!(app.home_ai.error.as_deref().unwrap().contains("Could not open"));
        assert_eq!(app.project, before);
        assert!(app.view == View::Dashboard);
        assert_eq!(app.home_ai.prompt, "Create my profile");
    }

    #[test]
    fn home_setup_keeps_settings_separate_from_the_last_open_project() {
        let (ctx, mut app) = dashboard();
        crate::core::project_setting::ai::MODE.set(app.project.setup(), "plan");
        let before = app.project.clone();
        app.home_ai.setup = true;
        app.home_ai.settings.insert(crate::core::project_setting::ai::MODE.name().into(), "edit".into());
        app.home_ai.settings.insert(crate::core::project_setting::ai::model("claude").name().into(), "home-model".into());
        app.home_ai.settings.insert(crate::core::project_setting::ai::CHIME.name().into(), "true".into());
        app.home_ai.settings.insert(crate::core::project_setting::ai::CHIME_NAME.name().into(), "Ping".into());
        ui_test::frame(&ctx, &mut app, [1100.0, 700.0], vec![]);
        assert_eq!(app.project, before);
        assert_eq!(app.home_ai.settings[crate::core::project_setting::ai::model("claude").name()], "home-model");
        assert_eq!(app.home_ai.settings[crate::core::project_setting::ai::MODE.name()], "edit");
        assert_eq!(app.home_ai.settings[crate::core::project_setting::ai::CHIME_NAME.name()], "Ping");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn home_image_draft_keeps_bytes_and_survives_disconnected_generation() {
        use fullapp_platform::clipboard::ClipboardImage;
        let (ctx, mut app) = dashboard();
        let before = app.project.clone();
        let root = std::env::temp_dir().join(format!("fullapp-home-image-{}-{}", std::process::id(), new_id()));
        let bytes = vec![137, 80, 78, 71, 13, 10, 26, 10];
        app.home_ai.prompt = "Build an app using this reference".into();
        attach_image(&mut app.home_ai, ClipboardImage::Png(bytes.clone()), &root);
        let file = std::fs::read_dir(&root).unwrap().next().unwrap().unwrap().path();
        assert_eq!(std::fs::read(&file).unwrap(), bytes);
        assert_eq!(app.home_ai.images, vec![file.clone()]);
        // A path is passed through, even when it needs quoting, without creating another file.
        let source = root.join("reference \"screen\"\n.HEIC");
        attach_image(&mut app.home_ai, ClipboardImage::Path(source.clone()), &root);
        assert_eq!(app.home_ai.images, vec![file.clone(), source.clone()]);
        assert!(request(app.home_ai.kind, &app.home_ai.prompt, &app.home_ai.images).contains(&serde_json::json!(source.to_string_lossy()).to_string()));
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 1);
        let draft = app.home_ai.prompt.clone();
        start(&mut app, &ctx);
        assert_eq!(app.home_ai.prompt, draft);
        assert_eq!(app.home_ai.images, vec![file.clone(), source.clone()]);
        assert_eq!(app.project, before);
        assert!(!app.ai.open);
        assert!(app.home_ai.setup);
        // A storage failure preserves the entire draft and exposes an error.
        attach_image(&mut app.home_ai, ClipboardImage::Png(vec![1]), &file);
        assert_eq!(app.home_ai.prompt, draft);
        assert_eq!(app.home_ai.images, vec![file.clone(), source]);
        assert!(app.home_ai.error.as_deref().unwrap().contains("Couldn't attach"));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn generation_without_builder_edits_reports_a_retryable_error() {
        use std::{os::unix::fs::PermissionsExt, time::{Duration, Instant}};
        let (ctx, mut app) = dashboard();
        let root = std::env::temp_dir().join(format!("fullapp-no-edit-ai-{}", new_id()));
        std::fs::create_dir_all(&root).unwrap();
        let agent = root.join("fixture-agent");
        std::fs::write(&agent, "#!/bin/sh\nexit 0\n").unwrap();
        std::fs::set_permissions(&agent, std::fs::Permissions::from_mode(0o755)).unwrap();
        app.local.export_dir = root.join("export").display().to_string();
        app.ai.status.lock().unwrap()[0].path = Some(agent);
        app.ai.prompt = "Create my app in the builder".into();
        ai_builder::send_generation(&mut app.local, &mut app.ai, &mut app.editor, &ctx);
        let deadline = Instant::now() + Duration::from_secs(2);
        while *app.ai.running.lock().unwrap() && Instant::now() < deadline { std::thread::sleep(Duration::from_millis(20)); }
        assert!(!*app.ai.running.lock().unwrap());
        assert!(app.ai.chat.lock().unwrap().iter().any(|l| l.role == ai_builder::Role::Error && l.text.contains("without applying changes")));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn generation_updates_builder_before_exit_and_stop_releases_child_pipes() {
        use std::{os::unix::fs::PermissionsExt, time::{Duration, Instant}};
        let (ctx, mut app) = dashboard();
        let root = std::env::temp_dir().join(format!("fullapp-live-ai-{}-{}", std::process::id(), new_id()));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("project.json");
        let project = Project::blank("Live generation");
        std::fs::write(&path, serde_json::to_string(&project).unwrap()).unwrap();
        let mut generated = project.clone();
        generated.pages[0].root.children.push(Node::new(Kind::Text).with(|p| *p.text_mut() = "Visible during generation".into()));
        std::fs::write(root.join("generated.json"), serde_json::to_string(&generated).unwrap()).unwrap();
        let agent = root.join("fixture-agent");
        // A child inheriting both pipes reproduces an agent waiting on a long-running command.
        std::fs::write(&agent, "#!/bin/sh\ncp ../generated.json fullapp/project.json\nsleep 60 &\nprintf '%s' $! > descendant.pid\nwait\n").unwrap();
        std::fs::set_permissions(&agent, std::fs::Permissions::from_mode(0o755)).unwrap();
        app.home_ai.kind = Generation::Content;
        app.home_ai.prompt = "Add visible content".into();
        app.home_ai.target = Some(path.clone());
        app.local.export_dir = root.join("export").display().to_string();
        app.local.export_for = path.display().to_string();
        app.ai.status.lock().unwrap()[0].path = Some(agent);
        app.ai.status.lock().unwrap()[0].signed_in = Some(true);
        start(&mut app, &ctx);
        // Each wait ends as soon as its condition holds; 30 s, not 2 or 3, for a full test run on a loaded machine
        // (the test failed now and then there).
        let deadline = Instant::now() + Duration::from_secs(30);
        while app.project.pages != generated.pages && Instant::now() < deadline {
            ui_test::frame(&ctx, &mut app, [1600.0, 1000.0], vec![]);
            std::thread::sleep(Duration::from_millis(20));
        }
        let live_import = app.project.pages == generated.pages && *app.ai.running.lock().unwrap();
        let export_updated = crate::export::codegen::all_files(&app.project).iter().any(|file| {
            file.text.contains("Visible during generation") && std::fs::read_to_string(root.join("export").join(&file.path)).is_ok_and(|text| text.contains("Visible during generation"))
        });
        app.ai.stop();
        let deadline = Instant::now() + Duration::from_secs(30);
        while *app.ai.running.lock().unwrap() && Instant::now() < deadline { std::thread::sleep(Duration::from_millis(20)); }
        let stopped = !*app.ai.running.lock().unwrap();
        let instructions = std::fs::read_to_string(root.join("export/AGENTS.md")).unwrap();
        assert!(!instructions.contains("- Run the app with `flutter run`."));
        // Exercise the real watchdog without waiting three minutes in the test.
        if live_import && stopped {
            std::fs::remove_file(root.join("export/descendant.pid")).unwrap();
            app.ai.prompt = "Refine the current builder page".into();
            ai_builder::send(&mut app.local, &mut app.ai, &mut app.editor, &ctx);
            let deadline = Instant::now() + Duration::from_secs(30);
            while !root.join("export/descendant.pid").exists() && Instant::now() < deadline { std::thread::sleep(Duration::from_millis(20)); }
            // The agent stays silent for three minutes: the last activity is kept 181 s back on every turn, since
            // the import of its project file may land after the first write on a loaded machine and count as activity.
            let deadline = Instant::now() + Duration::from_secs(30);
            while *app.ai.running.lock().unwrap() && Instant::now() < deadline {
                *app.ai.activity.lock().unwrap() = Some(Instant::now() - Duration::from_secs(181));
                std::thread::sleep(Duration::from_millis(20));
            }
            assert!(!*app.ai.running.lock().unwrap(), "A silent agent must time out");
            assert!(app.ai.chat.lock().unwrap().iter().any(|l| l.role == ai_builder::Role::Error && l.text.contains("timed out")));
            assert_eq!(app.project.pages, generated.pages, "Timeout must retain generated widgets");
        }
        // Clean up the fixture even when testing the unfixed implementation.
        if let Ok(pid) = std::fs::read_to_string(root.join("export/descendant.pid")) {
            let _ = std::process::Command::new("/bin/kill").args(["-KILL", pid.trim()]).stderr(std::process::Stdio::null()).status();
        }
        let deadline = Instant::now() + Duration::from_secs(30);
        while *app.ai.running.lock().unwrap() && Instant::now() < deadline { std::thread::sleep(Duration::from_millis(20)); }
        std::fs::remove_dir_all(root).unwrap();
        assert!(live_import, "Generated widgets must appear in the builder while the agent is still running");
        assert!(export_updated, "The Flutter export must follow the live builder update");
        assert!(stopped, "Stop must finish even when descendants inherited the output pipes");
    }

    #[test]
    fn home_generation_runs_agent_imports_changes_and_supports_undo() {
        use std::{os::unix::fs::PermissionsExt, time::{Duration, Instant}};
        let (ctx, mut app) = dashboard();
        let root = std::env::temp_dir().join(format!("fullapp-home-ai-{}-{}", std::process::id(), new_id()));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("project.json");
        let project = project_from_template("Travel App", "Existing travel app");
        std::fs::write(&path, serde_json::to_string(&project).unwrap()).unwrap();
        let mut generated = project.clone();
        generated.pages[0].root.children.push(Node::new(Kind::Text).with(|p| *p.text_mut() = "Bienvenue dans votre prochaine aventure".into()));
        std::fs::write(root.join("generated.json"), serde_json::to_string(&generated).unwrap()).unwrap();
        // A local transport fixture, not a real AI call. It records the request and edits the builder project.
        let agent = root.join("fixture-agent");
        std::fs::write(&agent, "#!/bin/sh\nprintf '%s\\n' \"$@\" > received-args.txt\nwhile [ ! -f release-agent ]; do sleep 0.01; done\ncp ../generated.json fullapp/project.json\nprintf '%s\\n' '{\"type\":\"assistant\",\"message\":{\"content\":[{\"type\":\"text\",\"text\":\"Applied French copy\"}]}}'\n").unwrap();
        std::fs::set_permissions(&agent, std::fs::Permissions::from_mode(0o755)).unwrap();
        app.home_ai.kind = Generation::Content;
        app.home_ai.prompt = "Write French travel copy".into();
        #[cfg(target_os = "macos")]
        attach_image(&mut app.home_ai, fullapp_platform::clipboard::ClipboardImage::Path(root.join("reference image.png")), &root);
        app.home_ai.target = Some(path.clone());
        app.local.export_dir = root.join("export").display().to_string();
        app.local.export_for = path.display().to_string();
        app.ai.for_project = "another-project".into();
        app.ai.turns = 9;
        app.home_ai.settings.insert(crate::core::project_setting::ai::MODE.name().into(), "plan".into());
        app.ai.status.lock().unwrap()[0].path = Some(agent);
        app.ai.status.lock().unwrap()[0].signed_in = Some(true);
        start(&mut app, &ctx);
        assert!(app.view == View::Editor);
        assert!(app.ai.open);
        assert_eq!(app.ai.turns, 1);
        assert!(app.home_ai.prompt.is_empty());
        assert_eq!(app.project.pages, project.pages);
        for _ in 0..4 { ui_test::frame(&ctx, &mut app, [1600.0, 1000.0], vec![]); }
        let output = ui_test::frame(&ctx, &mut app, [1600.0, 1000.0], vec![]);
        fn contains_text(shape: &egui::Shape, text: &str) -> bool {
            match shape {
                egui::Shape::Text(t) => t.galley.job.text == text,
                egui::Shape::Vec(shapes) => shapes.iter().any(|shape| contains_text(shape, text)),
                _ => false,
            }
        }
        let animation_visible = output.shapes.iter().any(|shape| contains_text(&shape.shape, "Creating your content"));
        std::fs::write(root.join("export/release-agent"), "continue").unwrap();
        let deadline = Instant::now() + Duration::from_secs(15);
        while *app.ai.running.lock().unwrap() && Instant::now() < deadline { std::thread::sleep(Duration::from_millis(10)); }
        assert!(!*app.ai.running.lock().unwrap());
        let args = std::fs::read_to_string(root.join("export/received-args.txt")).unwrap();
        assert!(args.contains("Write French travel copy"));
        #[cfg(target_os = "macos")]
        assert!(args.contains("reference image.png"));
        assert!(args.contains("Generate and apply"));
        assert!(!args.contains("--continue"));
        assert!(args.contains("acceptEdits"));
        // Returning home while the agent works must not strand or discard its result.
        app.view = View::Dashboard;
        ui_test::frame(&ctx, &mut app, [1600.0, 1000.0], vec![]);
        assert_eq!(app.project.pages, generated.pages);
        assert!(app.ai.chat.lock().unwrap().iter().any(|l| l.text.contains("Applied to the builder")));
        app.do_undo();
        assert_eq!(app.project.pages, project.pages);
        std::fs::remove_dir_all(root).unwrap();
        assert!(animation_visible, "Home generation must show its animated creation screen while the agent works");
    }
}

pub mod progress;
