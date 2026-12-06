use fullapp_theme::{color as hue, Role};
use fullapp_i18n::t;
use crate::{ai::builder as ai_builder, studio::*, core::model::*};
use egui::{vec2, RichText, Ui};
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

pub const DEFAULT_HOME_APP_PROMPT: &str = "Build the requested application directly in the builder using the initial blank HomePage first. Keep the scope focused on what the person asked for (add extra pages or reusable components only when requested or clearly needed), prefer direct fullapp MCP tools when available, and finish promptly once applied and clean.";
pub const DEFAULT_HOME_PAGE_PROMPT: &str = "Create a new page with complete layout, useful content and working interactions. Preserve existing pages and components; connect the new page where appropriate.";
pub const DEFAULT_HOME_COMPONENT_PROMPT: &str = "Create a reusable component in the project's components collection with a complete widget tree and meaningful content. Place an instance on the initial page so the person can preview it. Preserve existing content.";
pub const DEFAULT_HOME_CONTENT_PROMPT: &str = "Generate and apply the requested copy, sample data or visual theme in the builder project. Preserve its existing structure and interactions. Use the language requested by the person; do not only return suggestions in chat.";

impl Generation {
    const ALL: [Self; 4] = [Self::App, Self::Page, Self::Component, Self::Content];
    fn label(self) -> String {
        match self {
            Self::App => t!("build-ai-kind-app"),
            Self::Page => t!("build-ai-kind-page"),
            Self::Component => t!("build-ai-kind-component"),
            Self::Content => t!("build-ai-kind-content"),
        }
    }
    fn hint(self) -> String {
        match self {
            Self::App => t!("build-ai-hint-app"),
            Self::Page => t!("build-ai-hint-page"),
            Self::Component => t!("build-ai-hint-component"),
            Self::Content => t!("build-ai-hint-content"),
        }
    }
    pub(crate) fn examples(self) -> [String; 3] {
        let keys = match self {
            Self::App => ["build-ai-example-app-fitness", "build-ai-example-app-shop", "build-ai-example-app-travel"],
            Self::Page => ["build-ai-example-page-onboarding", "build-ai-example-page-profile", "build-ai-example-page-dashboard"],
            Self::Component => ["build-ai-example-component-card", "build-ai-example-component-form", "build-ai-example-component-navigation"],
            Self::Content => ["build-ai-example-content-text", "build-ai-example-content-products", "build-ai-example-content-theme"],
        };
        keys.map(|key| fullapp_i18n::tr(&crate::LOCALE, key))
    }
    fn instruction<'a>(self, prompts: &'a fullapp_agent::provider::PromptsConfig) -> &'a str {
        use fullapp_agent::provider::PromptsConfig;
        match self {
            Self::App => PromptsConfig::resolve(&prompts.home_app_prompt, DEFAULT_HOME_APP_PROMPT),
            Self::Page => PromptsConfig::resolve(&prompts.home_page_prompt, DEFAULT_HOME_PAGE_PROMPT),
            Self::Component => PromptsConfig::resolve(&prompts.home_component_prompt, DEFAULT_HOME_COMPONENT_PROMPT),
            Self::Content => PromptsConfig::resolve(&prompts.home_content_prompt, DEFAULT_HOME_CONTENT_PROMPT),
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
    crate::studio::look::zone(ui, |ui| composer_now(app, ui));
}

fn composer_now(app: &mut FlowApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    if !app.ai.checked { ai_builder::check_all(&mut app.ai, &ctx); }
    let running = *app.ai.running.lock().unwrap();
    let mut generate = false;
    egui::Frame::new().fill(hue(ui, Role::BuildAiHomeFill))
        .stroke(egui::Stroke::new(1.0, hue(ui, Role::BuildAiHomeEdge)))
        .corner_radius(14).inner_margin(egui::Margin::same(20)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(t!("build-ai-build-anything-with-ai")).size(18.0).strong().color(hue(ui, Role::Text)));
        ui.label(RichText::new(t!("build-ai-turn-your-idea-into-an")).color(hue(ui, Role::TextMuted)));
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
                .map(|p| p.project.name.clone()).unwrap_or_else(|| t!("build-ai-new-project"));
            ui.horizontal_wrapped(|ui| {
                ui.label(t!("build-ai-create-in"));
                egui::ComboBox::from_id_salt("home_ai_target").width(200.0)
                    .selected_text(if app.home_ai.kind == Generation::App { t!("build-ai-new-project") } else { selected.clone() }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut app.home_ai.target, None, t!("build-ai-new-project"));
                    if app.home_ai.kind != Generation::App {
                        for entry in &app.projects {
                            ui.selectable_value(&mut app.home_ai.target, Some(entry.path.clone()), &entry.project.name);
                        }
                    }
                });
                if app.home_ai.kind == Generation::App || app.home_ai.target.is_none() {
                    ui.add(egui::TextEdit::singleline(&mut app.home_ai.name).hint_text(t!("build-ai-project-name")).desired_width(210.0));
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
                    ui.label(t!("build-ai-reference", file = path.file_name().unwrap_or_default().to_string_lossy().to_string()));
                    if ui.small_button(t!("remove")).clicked() { remove = Some(i); }
                });
            }
            if let Some(i) = remove { app.home_ai.images.remove(i); }
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                #[cfg(target_os = "macos")]
                if ui.small_button(t!("build-ai-paste-image")).on_hover_text(t!("build-ai-attach-a-reference-image-to")).clicked() && !paste_image(&mut app.home_ai) {
                    app.home_ai.error = Some(t!("build-ai-no-supported-image-on-the"));
                }
                ui.label(RichText::new(t!("build-ai-try")).color(hue(ui, Role::TextMuted)).size(12.0));
                for example in app.home_ai.kind.examples() {
                    if ui.small_button(example.as_str()).clicked() { app.home_ai.prompt = example.clone(); }
                }
            });
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                let statuses = app.ai.status.lock().unwrap().clone();
                let mut active = fullapp_agent::provider::ProviderId::from_index(app.ai.sel);
                egui::ComboBox::from_id_salt("home_ai_agent").width(150.0)
                    .selected_text(active.label()).show_ui(ui, |ui| {
                    for provider in fullapp_agent::provider::ALL_PROVIDERS {
                        ui.selectable_value(&mut active, provider, provider.label());
                    }
                });
                if active.index() != app.ai.sel {
                    app.ai.select_provider(active);
                }
                let status = &statuses[app.ai.sel];
                let (label, color) = if !status.looked { (t!("build-ai-checking"), hue(ui, Role::TextMuted)) }
                    else if status.path.is_none() { (t!("build-ai-set-up-to-generate"), hue(ui, Role::TextMuted)) }
                    else if status.signed_in == Some(false) { (t!("build-ai-sign-in-to-generate"), hue(ui, Role::BuildStudioYellow)) }
                    else if status.signed_in == Some(true) { (t!("build-ai-signed-in"), hue(ui, Role::Success)) }
                    else { (t!("build-ai-connection-not-verified"), hue(ui, Role::TextMuted)) };
                ui.label(RichText::new(label).color(color).size(12.0));
                if ui.button(t!("build-ai-set-up-ai")).clicked() { app.home_ai.setup = true; }
                let button = egui::Button::new(RichText::new(t!("build-ai-generate-with-ai")).strong().color(hue(ui, Role::AccentText)))
                    .fill(hue(ui, Role::Accent)).corner_radius(8).min_size(vec2(165.0, 36.0));
                generate |= ui.add_enabled(!app.home_ai.prompt.trim().is_empty(), button).clicked();
            });
        });
        ui.add_space(6.0);
        ui.label(RichText::new(t!("build-ai-uses-your-connected-ai-account")).color(hue(ui, Role::TextMuted)).size(11.5));
        if running {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(t!("build-ai-an-ai-generation-is-in"));
                if ui.button(t!("build-ai-view-generation")).clicked() {
                    if let Some(creation) = &mut app.home_ai.creation { creation.visible = true; }
                    else { app.view = View::Editor; app.ai.open = true; }
                }
            });
        }
        if let Some(error) = &app.home_ai.error { ui.label(RichText::new(error).color(hue(ui, Role::BuildStudioYellow))); }
    });
    if generate && !running { start(app, &ctx); }
}

#[cfg(target_os = "macos")]
fn paste_image(home_ai: &mut HomeAi) -> bool {
    let Some(image) = fullapp_platform::clipboard::read_clipboard_image() else { return false };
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
        Err(error) => home_ai.error = Some(t!("build-ai-attach-failed", error = error.to_string())),
    }
}

pub fn setup_window(local: &mut LocalRun, ai: &mut AiBuilder, home_ai: &mut HomeAi, editor: &mut Editor, ctx: &egui::Context) {
    crate::studio::look::over(ctx, || setup_window_now(local, ai, home_ai, editor, ctx));
}

fn setup_window_now(local: &mut LocalRun, ai: &mut AiBuilder, home_ai: &mut HomeAi, editor: &mut Editor, ctx: &egui::Context) {
    if !home_ai.setup { return; }
    let mut open = true;
    egui::Window::new(t!("build-ai-set-up-ai-generation")).id(egui::Id::new("home_ai_setup")).open(&mut open)
        .default_size(vec2(620.0, 540.0)).max_height((ctx.content_rect().height() - 100.0).max(350.0))
        .vscroll(true).show(ctx, |ui| {
        let mut settings = std::mem::take(&mut home_ai.settings);
        editor.project.swap_settings(&mut settings);
        ai_builder::home_agents_panel(local, ai, editor, ui);
        editor.project.swap_settings(&mut settings);
        home_ai.settings = settings;
        ui.add_space(12.0);
        ui.label(t!("build-ai-your-description-is-kept-on"));
    });
    home_ai.setup &= open;
}

#[allow(dead_code)]
fn request(kind: Generation, prompt: &str, images: &[PathBuf]) -> String {
    request_with(kind, prompt, images, &fullapp_agent::provider::PromptsConfig::default())
}

fn request_with(kind: Generation, prompt: &str, images: &[PathBuf], prompts: &fullapp_agent::provider::PromptsConfig) -> String {
    let images = images.iter().map(|path| format!("\n[Attached image at {}]", serde_json::json!(path.to_string_lossy()))).collect::<String>();
    format!("{}\n\nPerson's request:\n{}{images}\n\nApply the result to the editable builder project using the fullapp tools or fullapp/project.json. Check the project before finishing and summarize what you created.", kind.instruction(prompts), prompt.trim())
}

fn start(app: &mut FlowApp, ctx: &egui::Context) {
    app.home_ai.error = None;
    if app.home_ai.prompt.trim().is_empty() || *app.ai.running.lock().unwrap() { return; }
    let mut status = app.ai.status.lock().unwrap()[app.ai.sel].clone();
    if !status.looked && status.path.is_none() {
        let cli = ai_builder::AGENTS[app.ai.sel];
        if let Some(found) = cli.locate() {
            status.path = Some(found.clone());
            app.ai.status.lock().unwrap()[app.ai.sel].path = Some(found);
        }
    }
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
        match std::fs::read_to_string(&path).map_err(|e| e.to_string())
            .and_then(|s| crate::core::model::project_from_json(&s)) {
            Ok(project) => (project, path),
            Err(error) => { app.home_ai.error = Some(t!("build-ai-open-project-failed", error = error.to_string())); return; }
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
    if crate::core::project_setting::ai::MODE.str(&project) == "plan" { crate::core::project_setting::ai::MODE.set(&mut project, "edit"); }
    project.updated = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
    if !app.no_save {
        if let Err(error) = save_project(&path, &project) {
            app.home_ai.error = Some(t!("build-ai-save-project-failed", error = error.to_string()));
            return;
        }
    }
    let user_summary = app.home_ai.prompt.trim().to_string();
    let creation = crate::ai::home::progress::Creation::new(app.home_ai.kind, project.name.clone(), app.home_ai.prompt.clone(), app.home_ai.images.clone());
    let prompt = request_with(app.home_ai.kind, &app.home_ai.prompt, &app.home_ai.images, &app.ai.config.prompts);
    app.open_project(project, Some(path.clone()));
    crate::run::localrun::ensure_folder(&mut app.local, &mut app.editor);
    app.ai.for_project = path.display().to_string();
    app.ai.reset_threads();
    if let Some(th) = app.ai.threads.get_mut(0) {
        let mut title: String = user_summary.chars().take(38).collect();
        if user_summary.chars().count() > 38 {
            title.push('…');
        }
        th.title = title;
    }
    app.ai.kept.clear();
    *app.ai.pending_project.lock().unwrap() = None;
    app.ai.open = true;
    app.ai.window = false;
    app.ai.setup = false;
    app.ai.prompt = prompt;
    ai_builder::send_generation(&mut app.local, &mut app.ai, &mut app.editor, ctx);
    app.ai.sync_active_thread();
    if *app.ai.running.lock().unwrap() || app.ai.prompt.is_empty() {
        app.home_ai.creation = Some(creation);
        app.dashboard.ai_open = false;
        ctx.request_repaint();
    }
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
                ui_test::click(&ctx, &mut app, size, &kind.label());
                assert!(app.home_ai.kind == kind);
                ui_test::click(&ctx, &mut app, size, &kind.examples()[0]);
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
        if live_import && stopped {
            std::fs::remove_file(root.join("export/descendant.pid")).unwrap();
            app.ai.prompt = "Refine the current builder page".into();
            ai_builder::send(&mut app.local, &mut app.ai, &mut app.editor, &ctx);
            let deadline = Instant::now() + Duration::from_secs(30);
            while !root.join("export/descendant.pid").exists() && Instant::now() < deadline { std::thread::sleep(Duration::from_millis(20)); }
            let deadline = Instant::now() + Duration::from_secs(30);
            while *app.ai.running.lock().unwrap() && Instant::now() < deadline {
                *app.ai.activity.lock().unwrap() = Some(Instant::now() - Duration::from_secs(181));
                std::thread::sleep(Duration::from_millis(20));
            }
            assert!(!*app.ai.running.lock().unwrap(), "A silent agent must time out");
            assert!(app.ai.chat.lock().unwrap().iter().any(|l| l.role == ai_builder::Role::Error && l.text.contains("timed out")));
            assert_eq!(app.project.pages, generated.pages, "Timeout must retain generated widgets");
        }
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
