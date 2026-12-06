use std::path::{Path, PathBuf};

const ZONE: [&str; 4] = ["action", "ai", "run", "studio"];

fn src() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

fn table_keys(dir: &Path) -> Vec<String> {
    fullapp_theme::guard::sources(dir)
        .into_iter()
        .flat_map(|(_, code)| {
            let mut keys = Vec::new();
            let mut rest = code.as_str();
            while let Some(at) = rest.find("\"build-") {
                let tail = &rest[at + 1..];
                let end = tail.find('"').unwrap_or(0);
                let key = &tail[..end];
                if key.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
                    keys.push(key.to_string());
                }
                rest = &tail[end..];
            }
            keys
        })
        .collect()
}

#[test]
fn every_text_of_the_studio_zone_exists_in_both_languages() {
    assert_eq!(fullapp_i18n::check::problems(&crate::LOCALE), Vec::<String>::new());
    for dir in ZONE.iter().map(|dir| src().join(dir)).chain([src().join("render")]) {
        assert_eq!(fullapp_i18n::check::unknown_keys(&crate::LOCALE, &dir), Vec::<String>::new());
        for key in table_keys(&dir) {
            for language in fullapp_i18n::Language::ALL {
                assert!(crate::LOCALE.has(language, &key), "{key} ({})", language.code());
            }
        }
    }
}

#[test]
fn no_hardcoded_label_and_no_interface_colour_literal_in_the_studio_zone() {
    let media = |line: &String| line.contains("/render/media.rs:");
    for dir in ZONE {
        assert_eq!(fullapp_i18n::check::hardcoded_labels(&src().join(dir)), Vec::<String>::new(), "{dir}");
        assert_eq!(fullapp_theme::guard::literal_colours(&src().join(dir)), Vec::<String>::new(), "{dir}");
    }
    let render = src().join("render");
    assert_eq!(fullapp_i18n::check::hardcoded_labels(&render).into_iter().filter(media).collect::<Vec<_>>(), Vec::<String>::new());
    assert_eq!(fullapp_theme::guard::literal_colours(&render).into_iter().filter(media).collect::<Vec<_>>(), Vec::<String>::new());
}

#[test]
fn the_run_bar_opens_a_single_unified_window_with_all_settings() {
    use crate::gate::audit::ui_test::{click, click_at, frame};
    let ctx = egui::Context::default();
    let mut app = crate::studio::FlowApp::for_test_sample(&ctx);
    app.local.demo_run();
    for _ in 0..4 { frame(&ctx, &mut app, [1600.0, 1000.0], vec![]); }
    let button = ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new("run-menu-button"))).expect("the run button");
    click_at(&ctx, &mut app, [1600.0, 1000.0], button.center());
    let output = frame(&ctx, &mut app, [1600.0, 1000.0], vec![]);
    fn collect(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(text) => out.push(text.galley.job.text.clone()),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, out)),
            _ => {}
        }
    }
    let mut texts = vec![];
    for shape in &output.shapes { collect(&shape.shape, &mut texts); }
    assert!(app.local.panel && app.local.embed && !app.local.logs_popped, "a single embedded Run window");
    for label in ["Run & Devices", "Settings & Setup", "Run settings", "Project & Build Actions", "Build APK"] {
        assert!(texts.iter().any(|text| text.contains(label)), "missing {label}: {texts:?}");
    }
    click(&ctx, &mut app, [1600.0, 1000.0], "Settings & Setup");
    assert!(app.local.panel && app.local.tab == 1, "switches to settings inside the same single window");
    let settings_output = frame(&ctx, &mut app, [1600.0, 1000.0], vec![]);
    let mut settings_texts = vec![];
    for shape in &settings_output.shapes { collect(&shape.shape, &mut settings_texts); }
    for label in ["Flutter SDK & Prerequisites", "Flutter Doctor", "Export & Build Folder", "IDE Configuration", "Test Mode & Local Backend"] {
        assert!(settings_texts.iter().any(|text| text.contains(label)), "missing {label} in settings tab: {settings_texts:?}");
    }
    click(&ctx, &mut app, [1600.0, 1000.0], "Logs (2)");
    assert!(app.local.panel && app.local.tab == 2 && !app.local.logs_popped, "logs stay inside the same single window");
}

#[test]
fn the_android_emulator_choice_stays_inside_the_run_window() {
    use crate::gate::audit::ui_test::{click, click_at, frame};
    let ctx = egui::Context::default();
    let mut app = crate::studio::FlowApp::for_test_sample(&ctx);
    for _ in 0..4 { frame(&ctx, &mut app, [1600.0, 1000.0], vec![]); }
    let button = ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new("run-menu-button"))).expect("the run button");
    click_at(&ctx, &mut app, [1600.0, 1000.0], button.center());
    let _ = frame(&ctx, &mut app, [1600.0, 1000.0], vec![]);
    click(&ctx, &mut app, [1600.0, 1000.0], "Start Android Emulator ⏵");
    let output = frame(&ctx, &mut app, [1600.0, 1000.0], vec![]);
    fn collect(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(text) => out.push(text.galley.job.text.clone()),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, out)),
            _ => {}
        }
    }
    let mut texts = vec![];
    for shape in &output.shapes { collect(&shape.shape, &mut texts); }
    assert!(app.local.panel && app.local.android_emulators_open, "emulator list expands inline inside the single Run window");
    assert!(texts.iter().any(|text| text.contains("Run & Devices")), "the single Run window must stay open: {texts:?}");
}

#[test]
fn the_studio_zone_reads_french() {
    let french = |key: &str| fullapp_i18n::tr_in(&crate::LOCALE, fullapp_i18n::Language::French, key, Vec::new());
    assert_eq!(french("build-studio-preferences"), "Préférences…");
    assert_eq!(french("build-studio-test-run-publish"), "Tester, lancer et publier");
    assert_eq!(french("cancel"), "Annuler");
    let running = fullapp_i18n::tr_in(&crate::LOCALE, fullapp_i18n::Language::French, "build-run-status-running", vec![("count", fullapp_i18n::Value::from(2))]);
    assert_eq!(running, "Lancée sur 2 appareils");
    let english = fullapp_i18n::tr_in(&crate::LOCALE, fullapp_i18n::Language::English, "build-ai-kept-files", vec![("count", fullapp_i18n::Value::from(1))]);
    assert_eq!(english, "1 edited file no longer follow the builder");
    let tag = fullapp_i18n::tr_in(&crate::LOCALE, fullapp_i18n::Language::English, "build-ai-tag-not-installed", Vec::new());
    assert_eq!(tag, " · not installed");
}

#[test]
fn a_zone_paints_with_the_light_theme_only_when_build_is_light() {
    let ctx = egui::Context::default();
    for light in [false, true] {
        let mut seen = None;
        let _ = ctx.run(Default::default(), |ctx| {
            crate::studio::look::set_light(ctx, light);
            egui::CentralPanel::default().show(ctx, |ui| {
                crate::studio::look::zone(ui, |ui| {
                    let inner = fullapp_theme::color(ui, fullapp_theme::Role::Text);
                    seen = Some((inner, ui.ctx().style().visuals.dark_mode));
                });
                assert!(ui.visuals().dark_mode && ctx.style().visuals.dark_mode);
            });
        });
        let (text, ctx_dark) = seen.unwrap();
        assert_eq!(text, fullapp_theme::of(!light).get(fullapp_theme::Role::Text));
        assert_eq!(ctx_dark, !light);
    }
}

#[test]
fn the_build_roles_keep_the_dark_colours_and_the_light_recolouring() {
    assert_eq!(fullapp_theme::dark().get(fullapp_theme::Role::BuildStudioRed), egui::Color32::from_rgb(0xF0, 0x5A, 0x63));
    assert_eq!(fullapp_theme::dark().get(fullapp_theme::Role::BuildStudioYellow), egui::Color32::from_rgb(0xF2, 0xC5, 0x4B));
    assert_eq!(fullapp_theme::light().get(fullapp_theme::Role::BuildStudioMenuFill), fullapp_theme::recolour(fullapp_theme::dark().get(fullapp_theme::Role::BuildStudioMenuFill)));
}

#[test]
fn workspace_retraction_hides_top_brand_and_arrows_and_keeps_panel_order() {
    use crate::gate::audit::ui_test::frame;
    use crate::studio::layout::{Pane, WorkspaceLayout};
    // Desktop defaults open all 4 panels (Workspace, Provider, Left, Properties)
    let default_layout = WorkspaceLayout::default();
    let default_ai = crate::ai::builder::AiBuilder::default();
    assert!(default_layout.workspace_open && default_ai.open && default_layout.left_open && default_layout.properties_open);

    let ctx = egui::Context::default();
    let mut app = crate::studio::FlowApp::for_test_sample(&ctx);
    let size = [1440.0, 900.0];
    app.layout.set_open(Pane::Workspace, &mut app.ai.open, true, size[0]);
    app.layout.set_open(Pane::Provider, &mut app.ai.open, true, size[0]);
    for _ in 0..3 { frame(&ctx, &mut app, size, vec![]); }

    let brand_rect = ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new("brand_f_rect")));
    let undo_rect = ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new("undo_arrow_rect")));
    let redo_rect = ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new("redo_arrow_rect")));
    let brand_rect = brand_rect.expect("Brand F logo must be visible when Workspace is open");
    let undo_rect = undo_rect.expect("Undo arrow must be visible when Workspace is open");
    let redo_rect = redo_rect.expect("Redo arrow must be visible when Workspace is open");
    assert!(brand_rect.right() < undo_rect.left() && undo_rect.right() <= redo_rect.left() && redo_rect.right() <= app.layout.workspace_width);

    let left_rect = ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new("left_panel_rect"))).expect("left panel rect");
    let canvas_rect = ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new("canvas_body"))).expect("canvas rect");
    assert!(left_rect.left() > app.layout.workspace_width + app.layout.provider_width, "Left panel sits after Workspace, Provider, and Rail");
    assert!(canvas_rect.left() >= left_rect.right() - 2.0, "Canvas sits to the right of Left panel");

    // Retract Workspace -> brand F mark and undo/redo arrows disappear with Workspace
    app.layout.set_open(Pane::Workspace, &mut app.ai.open, false, size[0]);
    for _ in 0..2 { frame(&ctx, &mut app, size, vec![]); }
    assert!(ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new("brand_f_rect"))).is_none(), "Brand F logo must disappear when Workspace is retracted");
    assert!(ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new("undo_arrow_rect"))).is_none(), "Undo arrow must disappear when Workspace is retracted");
    assert!(ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new("redo_arrow_rect"))).is_none(), "Redo arrow must disappear when Workspace is retracted");

    // Reopen Workspace -> brand F mark and arrows return
    app.layout.set_open(Pane::Workspace, &mut app.ai.open, true, size[0]);
    for _ in 0..2 { frame(&ctx, &mut app, size, vec![]); }
    assert!(ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new("brand_f_rect"))).is_some(), "Brand F logo must return when Workspace is reopened");
    assert!(ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new("undo_arrow_rect"))).is_some(), "Undo arrow must return when Workspace is reopened");
    assert!(ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new("redo_arrow_rect"))).is_some(), "Redo arrow must return when Workspace is reopened");
}

#[test]
fn provider_threads_switch_create_and_delete_cleanly() {
    let mut ai = crate::ai::builder::AiBuilder::default();
    ai.chat.lock().unwrap().push(crate::ai::builder::line(crate::ai::builder::Role::User, "First task"));
    ai.sync_active_thread();
    assert_eq!(ai.threads[0].title, "First task");

    ai.new_thread();
    assert_eq!(ai.threads.len(), 2);
    assert_eq!(ai.active_thread, 1);
    assert!(ai.chat.lock().unwrap().is_empty());

    ai.chat.lock().unwrap().push(crate::ai::builder::line(crate::ai::builder::Role::User, "Second task"));
    ai.sync_active_thread();
    assert_eq!(ai.threads[1].title, "Second task");

    ai.select_thread(0);
    assert_eq!(ai.active_thread, 0);
    assert_eq!(ai.chat.lock().unwrap().len(), 1);
    assert_eq!(ai.chat.lock().unwrap()[0].text, "First task");

    ai.delete_thread(0);
    assert_eq!(ai.threads.len(), 1);
    assert_eq!(ai.threads[0].title, "Second task");
}

#[test]
fn chat_provider_never_hijacks_dock_and_redirects_setup_to_settings_providers() {
    use crate::gate::audit::ui_test::{click, click_at, frame};
    use crate::studio::layout::Pane;
    use crate::studio::LeftTab;

    let ctx = egui::Context::default();
    let mut app = crate::studio::FlowApp::for_test_sample(&ctx);
    let size = [1440.0, 900.0];
    app.layout.set_open(Pane::Provider, &mut app.ai.open, true, size[0]);
    // Simulate Gemini (index 2) enabled but unconfigured with empty chat.
    app.ai.select_provider(fullapp_agent::provider::ProviderId::Gemini);
    app.ai.checked = true;
    {
        let mut st = app.ai.status.lock().unwrap();
        st[2].looked = true;
        st[2].path = None;
        st[2].signed_in = Some(false);
        st[2].api_key = None;
    }
    app.ai.api_key_stored[2] = false;
    app.ai.chat.lock().unwrap().clear();

    for _ in 0..3 {
        let _ = frame(&ctx, &mut app, size, vec![]);
    }
    let output = frame(&ctx, &mut app, size, vec![]);
    fn collect(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(text) => out.push(text.galley.job.text.clone()),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, out)),
            _ => {}
        }
    }
    let mut texts = vec![];
    for shape in &output.shapes {
        collect(&shape.shape, &mut texts);
    }
    assert!(
        texts.iter().any(|t| t.contains("Configure in Settings")),
        "chat dock should show non-blocking Configure in Settings banner instead of hijacking the pane: {texts:?}"
    );
    assert!(
        !texts.iter().any(|t| t.contains("Start chatting")),
        "chat dock must never be replaced by the blocking full-page agents_panel setup view"
    );

    // Crucial geometry check: the warning banner must NOT push the composer or model picker off-screen!
    let composer_rect = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("ai_composer_rect")))
        .expect("composer rect must be recorded");
    let pill_rect = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("ai_model_pill_rect")))
        .expect("model picker pill rect must be recorded");
    assert!(
        composer_rect.bottom() <= size[1] && composer_rect.top() >= 0.0,
        "composer must stay completely visible inside viewport: {composer_rect:?} vs height {}",
        size[1]
    );
    assert!(
        pill_rect.bottom() <= size[1] && pill_rect.height() >= 20.0,
        "model picker pill must stay visible & clickable inside viewport: {pill_rect:?}"
    );

    // Clicking the model picker pill opens the floating popover cleanly inside the viewport.
    click_at(&ctx, &mut app, size, pill_rect.center());
    let pop_out = frame(&ctx, &mut app, size, vec![]);
    let mut pop_texts = vec![];
    for shape in &pop_out.shapes {
        collect(&shape.shape, &mut pop_texts);
    }
    assert!(
        pop_texts.iter().any(|t| t.contains("Thinking")),
        "model picker popover must open when clicking pill: {pop_texts:?}"
    );
    // Close popover by clicking outside, then click "Configure in Settings".
    click_at(&ctx, &mut app, size, egui::pos2(size[0] - 40.0, 120.0));
    let _ = frame(&ctx, &mut app, size, vec![]);
    click(&ctx, &mut app, size, "Configure in Settings");
    let _ = frame(&ctx, &mut app, size, vec![]);
    assert_eq!(app.editor.left, LeftTab::Settings, "Settings lateral panel must open");
    assert_eq!(
        crate::setting::SECTIONS[app.schema.settings_sel].name,
        crate::setting::app_setting::agents_providers::NAME
    );
    assert_eq!(app.ai.inspect_provider, 2);

    // Render every tab of Settings › AGENTS › Providers (both wide and narrow) cleanly without panics.
    for tab in 0..=4 {
        app.ai.settings_tab = tab;
        let _ = frame(&ctx, &mut app, [1600.0, 960.0], vec![]);
        let _ = frame(&ctx, &mut app, [1100.0, 720.0], vec![]);
    }

    // Disabled providers must NEVER stay selected in the chat dock or show up in the chat model picker!
    use fullapp_agent::provider::ProviderId;
    app.ai.config.set_enabled(ProviderId::Claude, true);
    app.ai.config.set_enabled(ProviderId::Codex, false);
    app.ai.config.set_enabled(ProviderId::Gemini, false);
    app.ai.config.set_enabled(ProviderId::Antigravity, false);
    app.ai.sel = ProviderId::Gemini.index();
    let _ = frame(&ctx, &mut app, size, vec![]);
    assert_eq!(
        app.ai.sel,
        ProviderId::Claude.index(),
        "disabled active provider must automatically fall back to an enabled provider"
    );
    let pill = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("ai_model_pill_rect")))
        .expect("model pill rect");
    click_at(&ctx, &mut app, size, pill.center());
    let pop_out = frame(&ctx, &mut app, size, vec![]);
    let mut pop_texts = vec![];
    for shape in &pop_out.shapes {
        collect(&shape.shape, &mut pop_texts);
    }
    assert!(
        !pop_texts.iter().any(|t| t.contains("gemini")),
        "disabled Gemini models must NOT appear in chat model picker: {pop_texts:?}"
    );

    // Removing a provider hides it from Settings › Providers & chat picker, switches active provider,
    // and re-enabling/adding restores it cleanly.
    app.ai.config.remove_provider(ProviderId::Gemini);
    assert!(app.ai.config.is_removed(ProviderId::Gemini));
    assert!(!app.ai.config.visible_providers().contains(&ProviderId::Gemini));
    assert!(!app.ai.config.enabled_providers().contains(&ProviderId::Gemini));
    app.ai.config.set_enabled(ProviderId::Gemini, true);
    assert!(!app.ai.config.is_removed(ProviderId::Gemini));
    assert!(app.ai.config.visible_providers().contains(&ProviderId::Gemini));

    // Chat panel width must not be capped at 480px: dragging its right border widens it freely past 800px.
    assert!(
        crate::studio::layout::provider_max_width(1440.0) >= 1200.0,
        "provider_max_width should allow widening freely"
    );
    app.ai.chat.lock().unwrap().extend([
        crate::ai::builder::line(crate::ai::builder::Role::User, "Explain the layout"),
        crate::ai::builder::line(
            crate::ai::builder::Role::Agent,
            "## Summary\n\n- Supports **bold**, *italic*, `code`, and tables.\n\n| Col | Val |\n|---|---|\n| A | 1 |\n\n> Quoted note",
        ),
    ]);
    let _ = frame(&ctx, &mut app, [1440.0, 900.0], vec![]);
    let dock_rect = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("ai_agent_dock_rect")))
        .expect("ai_agent_dock_rect must be recorded");
    let border_x = dock_rect.right();
    let drag_y = dock_rect.center().y;
    let target_x = border_x + 560.0;
    let _ = frame(
        &ctx,
        &mut app,
        [1440.0, 900.0],
        vec![
            egui::Event::PointerMoved(egui::pos2(border_x, drag_y)),
            egui::Event::PointerButton {
                pos: egui::pos2(border_x, drag_y),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    let _ = frame(
        &ctx,
        &mut app,
        [1440.0, 900.0],
        vec![egui::Event::PointerMoved(egui::pos2(target_x, drag_y))],
    );
    let _ = frame(
        &ctx,
        &mut app,
        [1440.0, 900.0],
        vec![egui::Event::PointerButton {
            pos: egui::pos2(target_x, drag_y),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    let _ = frame(&ctx, &mut app, [1440.0, 900.0], vec![]);
    assert!(
        app.layout.provider_width >= 800.0,
        "dragging chat panel right border must widen it past 480px (got {})",
        app.layout.provider_width
    );
}

#[test]
fn settings_toggle_activation_and_deactivation_have_no_leaks_or_conflicts() {
    use fullapp_agent::provider::ProviderId;
    use fullapp_build_core::core::project_setting::{self as ps, admob, appwrite, firebase, fullrevenue, ga, local, push, supabase};
    use fullapp_build_core::setting::app_setting::{auth, push as push_setting};
    use fullapp_build_core::setting::integration::appwrite as appwrite_setting;
    use fullapp_build_core::setting::integration::payment::fullrevenue as fullrevenue_setting;
    use fullapp_build_core::setting::integration::supabase::page as supabase_setting;
    use fullapp_build_core::setting::project_setup::firebase::export as firebase_export;

    let ctx = egui::Context::default();
    let mut app = crate::studio::FlowApp::for_test_sample(&ctx);

    // 1. Firebase with local emulator flag: disabling Firebase must stay OFF and clear local emulator flags.
    firebase::ENABLED.set(app.project.scope(), true);
    local::FIREBASE.set(app.project.scope(), true);
    local::FIREBASE_REFS.set(app.project.scope(), "1");
    assert!(firebase_export::enabled(&app.project));
    crate::setting::project_setup::firebase::page::switch_to(&mut app, &ctx, false);
    assert!(!firebase_export::enabled(&app.project), "Firebase must stay OFF after deactivation even if local emulator was enabled");
    assert!(!local::FIREBASE.on(&app.project), "local.firebase must be cleared on Firebase deactivation");
    assert!(local::FIREBASE_REFS.raw(&app.project).is_none(), "local.firebase_refs must be cleared on Firebase deactivation");

    // 2. Supabase & Appwrite deactivation must clear dependent push & local flags.
    supabase::ENABLED.set(app.project.scope(), true);
    supabase::PUSH.set(app.project.scope(), true);
    local::SUPABASE.set(app.project.scope(), true);
    assert!(push_setting::supabase_push_active(&app.project));
    crate::setting::integration::supabase::page::turn_off(app.project.scope(), &ctx);
    assert!(!supabase::ENABLED.on(&app.project));
    assert!(!supabase::PUSH.on(&app.project));
    assert!(!local::SUPABASE.on(&app.project));
    assert!(!push_setting::supabase_push_active(&app.project));

    supabase::ENABLED.set(app.project.scope(), true);
    supabase::PUSH.set(app.project.scope(), true);
    local::SUPABASE.set(app.project.scope(), true);
    supabase_setting::reset(app.project.scope());
    assert!(!supabase::ENABLED.on(&app.project));
    assert!(!supabase::PUSH.on(&app.project));
    assert!(!local::SUPABASE.on(&app.project));

    appwrite_setting::turn_on(app.project.scope(), true);
    appwrite::PUSH.set(app.project.scope(), true);
    assert!(push_setting::appwrite_push_active(&app.project));
    appwrite_setting::turn_on(app.project.scope(), false);
    assert!(!appwrite::ENABLED.on(&app.project));
    assert!(!appwrite::PUSH.on(&app.project));
    assert!(!push_setting::appwrite_push_active(&app.project));

    // 3. Push Notifications deactivation must clear ALL dependent push sub-flags (FCM, scheduling, auto-prompt, Supabase/Appwrite push).
    firebase_export::connect_for_tests(app.project.scope(), "demo-clean-push");
    supabase::ENABLED.set(app.project.scope(), true);
    appwrite::ENABLED.set(app.project.scope(), true);
    push_setting::set_enabled(app.project.scope(), true);
    push::BACKEND.set(app.project.scope(), "Supabase");
    push::SCHEDULING.set(app.project.scope(), true);
    push::PERMISSION_ON_LAUNCH.set(app.project.scope(), true);
    push::USE_FCM_TRANSPORT.set(app.project.scope(), true);
    supabase::PUSH.set(app.project.scope(), true);
    appwrite::PUSH.set(app.project.scope(), true);
    assert!(push_setting::uses_fcm_transport(&app.project));
    assert!(push_setting::fcm_bridge_active(&app.project));
    assert!(push_setting::ios_push_active(&app.project));
    assert!(push_setting::auto_prompt(&app.project));
    push_setting::set_enabled(app.project.scope(), false);
    assert!(!push_setting::enabled(&app.project));
    assert!(!push_setting::uses_fcm_transport(&app.project));
    assert!(!push_setting::fcm_bridge_active(&app.project));
    assert!(!push_setting::supabase_push_active(&app.project));
    assert!(!push_setting::appwrite_push_active(&app.project));
    assert!(!push_setting::ios_push_active(&app.project));
    assert!(!push_setting::auto_prompt(&app.project));
    assert!(!push_setting::scheduling(&app.project));
    assert!(push_setting::issues(&app.project).is_empty());

    // 4. FullRevenue deactivation must NOT leak NATIVE_PAYWALLS into uses_fork() or exports_service().
    fullrevenue::ENABLED.set(app.project.scope(), true);
    fullrevenue::NATIVE_PAYWALLS.set(app.project.scope(), true);
    assert!(fullrevenue_setting::active(&app.project));
    assert!(fullrevenue_setting::uses_fork(&app.project));
    assert!(fullrevenue_setting::exports_service(&app.project));
    fullrevenue::ENABLED.set(app.project.scope(), false);
    assert!(!fullrevenue_setting::active(&app.project));
    assert!(!fullrevenue_setting::uses_fork(&app.project), "FullRevenue disabled must never leak uses_fork via NATIVE_PAYWALLS");
    assert!(!fullrevenue_setting::exports_service(&app.project), "FullRevenue disabled must never leak exports_service via NATIVE_PAYWALLS");

    // 5. Auth type switch (Firebase Auth -> Appwrite) must clear unsupported providers (no APPWRITE_UNSUPPORTED conflict).
    ps::auth::ENABLED.set(app.project.scope(), true);
    auth::set_type(app.project.scope(), "Firebase Auth");
    for prov in ["Email", "Google", "Facebook", "Phone", "GitHub"] {
        ps::auth::provider(prov).set(app.project.scope(), true);
    }
    auth::set_type(app.project.scope(), "Appwrite");
    assert!(ps::auth::provider("Email").on(&app.project));
    assert!(ps::auth::provider("Google").on(&app.project));
    assert!(!ps::auth::provider("Facebook").on(&app.project), "Facebook must be cleared when switching to Appwrite");
    assert!(!ps::auth::provider("Phone").on(&app.project), "Phone must be cleared when switching to Appwrite");
    assert!(!ps::auth::provider("GitHub").on(&app.project), "GitHub must be cleared when switching to Appwrite");
    assert!(
        !auth::issues(&app.project)
            .iter()
            .any(|(_, msg)| msg.contains("Appwrite authentication does not support")),
        "switching Auth type to Appwrite must leave zero unsupported provider conflicts"
    );

    // 6. Exported project YAML must never emit true sub-flags when parent features are disabled.
    ga::ENABLED.set(app.project.scope(), false);
    ga::PAGE_VIEW.set(app.project.scope(), true);
    admob::ENABLED.set(app.project.scope(), false);
    admob::TEST_ADS.set(app.project.scope(), true);
    push::ENABLED.set(app.project.scope(), false);
    push::PERMISSION_ON_LAUNCH.set(app.project.scope(), true);
    let yaml_files = fullapp_build_core::export::project_yaml::files(&app.project);
    let ga_yaml = &yaml_files.iter().find(|f| f.0 == "firebase-analytics.yaml").unwrap().1;
    assert!(ga_yaml.contains("onPageLoad: false"), "disabled GA must emit onPageLoad: false, got:\n{ga_yaml}");
    let admob_yaml = &yaml_files.iter().find(|f| f.0 == "ad-mob.yaml").unwrap().1;
    assert!(admob_yaml.contains("showTestAds: false"), "disabled AdMob must emit showTestAds: false, got:\n{admob_yaml}");
    let push_yaml = &yaml_files.iter().find(|f| f.0 == "push-notifications.yaml").unwrap().1;
    assert!(
        push_yaml.contains("autoPromptUsersForNotificationsPermission: false"),
        "disabled Push must emit autoPromptUsersForNotificationsPermission: false, got:\n{push_yaml}"
    );

    // 7. AI Providers: hiding/removing the active model clears pcfg.model, and disabling active provider syncs sel & active.
    app.ai.config.set_enabled(ProviderId::Claude, true);
    app.ai.config.set_enabled(ProviderId::Codex, true);
    app.ai.select_provider(ProviderId::Claude);
    app.ai.config.provider_mut(ProviderId::Claude).add_custom_model("claude-custom-test");
    app.ai.config.provider_mut(ProviderId::Claude).model = "claude-custom-test".into();
    app.ai.config.provider_mut(ProviderId::Claude).set_hidden("claude-custom-test", true);
    assert!(
        app.ai.config.provider(ProviderId::Claude).model.is_empty(),
        "hiding the active model must clear pcfg.model"
    );
    app.ai.config.provider_mut(ProviderId::Claude).set_hidden("claude-custom-test", false);
    app.ai.config.provider_mut(ProviderId::Claude).model = "claude-custom-test".into();
    app.ai.config.provider_mut(ProviderId::Claude).remove_custom_model("claude-custom-test");
    assert!(
        app.ai.config.provider(ProviderId::Claude).model.is_empty(),
        "removing the active custom model must clear pcfg.model"
    );
    app.ai.config.set_enabled(ProviderId::Claude, false);
    app.ai.reconcile_active();
    assert_ne!(app.ai.config.active, ProviderId::Claude, "disabling active provider must switch active to an enabled provider");
    assert_eq!(app.ai.sel, app.ai.config.active.index(), "ai.sel must stay synchronized with ai.config.active");
}
