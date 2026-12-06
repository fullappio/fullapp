use super::AppDesignTokens;
use crate::core::model::{Action, Kind};
use crate::core::project_setting::{fullrevenue, revenuecat};
use crate::gate::audit::ui_test::{click, frame};
use crate::setting::integration::payment::fullrevenue as fr;
use crate::studio::{FlowApp, LeftTab, View};

const SIZE: [f32; 2] = [1600.0, 1000.0];

fn visible_texts(ctx: &egui::Context, app: &mut FlowApp) -> Vec<String> {
    let mut out = frame(ctx, app, SIZE, vec![]);
    for _ in 0..3 {
        out = frame(ctx, app, SIZE, vec![]);
    }
    crate::gate::settings_parity::texts(&out.shapes)
        .into_iter()
        .map(|(_, t)| t)
        .collect()
}

#[test]
fn revenuecat_and_fullrevenue_are_independent_providers() {
    let ctx = egui::Context::default();
    let mut app = FlowApp::for_test_sample(&ctx);
    app.view = View::Editor;
    app.left = LeftTab::Settings;

    // 1. RevenueCat page must be pure RevenueCat (no FullRevenue Dynamic Connect card!)
    app.schema.settings_sel = crate::setting::index_of("RevenueCat").unwrap();
    revenuecat::ENABLED.set(app.project.setup(), true);
    let rc_texts = visible_texts(&ctx, &mut app);
    assert!(rc_texts.iter().any(|t| t == "RevenueCat keys"), "{rc_texts:?}");
    assert!(
        !rc_texts.iter().any(|t| t.contains("FullRevenue (Dynamic Connect)")),
        "RevenueCat must not contain a FullRevenue sub-section: {rc_texts:?}"
    );

    // 2. FullRevenue is its own standalone section & In App Purchases provider
    app.schema.settings_sel = crate::setting::index_of("FullRevenue").unwrap();
    fullrevenue::ENABLED.set(app.project.setup(), true);
    let fr_texts = visible_texts(&ctx, &mut app);
    assert!(fr_texts.iter().any(|t| t == "FullRevenue (Dynamic Connect)"), "{fr_texts:?}");
    assert!(fr_texts.iter().any(|t| t == "FullRevenue SDK keys"), "{fr_texts:?}");
    assert!(fr_texts.iter().any(|t| t == "FullRevenue Paywalls & Deep Links"), "{fr_texts:?}");

    // 3. In App Purchases unified page lists both RevenueCat and FullRevenue side by side
    app.schema.settings_sel = crate::setting::index_of("In App Purchases").unwrap();
    app.schema.settings_focus = Some("FullRevenue".into());
    let iap_texts = visible_texts(&ctx, &mut app);
    assert!(iap_texts.iter().any(|t| t == "RevenueCat"), "{iap_texts:?}");
    assert!(iap_texts.iter().any(|t| t == "FullRevenue"), "{iap_texts:?}");
    assert!(iap_texts.iter().any(|t| t == "FullRevenue (Dynamic Connect)"), "{iap_texts:?}");
}

#[test]
fn onboarding_and_paywall_tabs_sit_directly_below_app_store_screens() {
    assert_eq!(LeftTab::from_key("onboarding"), Some(LeftTab::Onboarding));
    assert_eq!(LeftTab::from_key("paywall"), Some(LeftTab::Paywall));

    let ctx = egui::Context::default();
    let mut app = FlowApp::for_test_sample(&ctx);
    app.view = View::Editor;
    for _ in 0..3 {
        frame(&ctx, &mut app, SIZE, vec![]);
    }
    let rect_of = |tip: &str| {
        ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("rail_control", tip))))
            .unwrap_or_else(|| panic!("missing rail button {tip:?}"))
    };
    let screens = rect_of("App Store Screens");
    let onboarding = rect_of("Onboarding");
    let paywall = rect_of("Paywall");
    assert!(onboarding.min.y > screens.min.y, "Onboarding must be below App Store Screens");
    assert!(paywall.min.y > onboarding.min.y, "Paywall must be below Onboarding");
}

#[test]
fn app_design_tokens_auto_align_with_project_theme() {
    let mut p = crate::core::model::Project::blank("NovaFit");
    p.theme.colors.iter_mut().find(|c| c.name == "Primary").unwrap().light = [255, 87, 51, 255];
    p.theme.colors.iter_mut().find(|c| c.name == "Primary Background").unwrap().light = [250, 249, 246, 255];
    p.theme.heading_font = "Outfit".into();

    let light = AppDesignTokens::from_project(&p, false);
    assert_eq!(light.app_name, "NovaFit");
    assert_eq!(light.primary_hex(), "#FF5733");
    assert_eq!(light.background_hex(), "#FAF9F6");
    assert_eq!(light.heading_font, "Outfit");

    let dark = AppDesignTokens::from_project(&p, true);
    assert!(dark.dark);
    assert_ne!(dark.background_hex(), light.background_hex());
}

#[test]
fn paywall_studio_renders_real_phone_10_templates_interactive_plans_and_inserts_widget() {
    let ctx = egui::Context::default();
    let mut app = FlowApp::for_test_sample(&ctx);
    app.view = View::Editor;
    app.left = LeftTab::Paywall;
    fullrevenue::ENABLED.set(app.project.setup(), true);
    fullrevenue::INSTANCE_URL.set(app.project.setup(), "https://up.mabza.dev");
    fullrevenue::PROJECT_ID.set(app.project.setup(), "projrvzp42od");
    fullrevenue::PROJECT_NAME.set(app.project.setup(), "FullApp UI E2E");

    let texts = visible_texts(&ctx, &mut app);
    assert!(texts.iter().any(|t| t.contains("Paywall Studio")), "{texts:?}");
    // Real FullApp phone chrome renders status bar clock 9:41 and device selector iPhone 18 Pro
    assert!(texts.iter().any(|t| t == "9:41"), "expected real phone status bar 9:41: {texts:?}");
    assert!(texts.iter().any(|t| t == "iPhone 18 Pro"), "expected FullApp device picker: {texts:?}");
    assert!(texts.iter().any(|t| t == "Templates (10)"), "{texts:?}");
    assert!(texts.iter().any(|t| t == "Trial Timeline"), "{texts:?}");
    assert!(texts.iter().any(|t| t == "Start 7-Day Free Trial"), "{texts:?}");

    // Clicking Monthly Plan card inside the real phone switches the active plan & updates CTA live!
    click(&ctx, &mut app, SIZE, "Monthly Plan");
    let after_monthly = visible_texts(&ctx, &mut app);
    assert!(
        after_monthly.iter().any(|t| t == "Continue with Monthly"),
        "expected CTA to switch to Monthly plan: {after_monthly:?}"
    );

    // Switching to Sections tab exposes drag-and-drop sections
    click(&ctx, &mut app, SIZE, "Sections");
    let sec_texts = visible_texts(&ctx, &mut app);
    assert!(sec_texts.iter().any(|t| t == "Trial Timeline"), "{sec_texts:?}");
    assert!(sec_texts.iter().any(|t| t == "Package Cards"), "{sec_texts:?}");

    // Insert NativePaywall widget onto current page
    let page_idx = super::current_page_index(&app);
    let before = app.project.pages[page_idx]
        .root
        .children
        .iter()
        .filter(|n| n.kind == Kind::NativePaywall)
        .count();
    click(&ctx, &mut app, SIZE, "Add NativePaywall to current page");
    frame(&ctx, &mut app, SIZE, vec![]);
    let after = app.project.pages[page_idx]
        .root
        .children
        .iter()
        .filter(|n| n.kind == Kind::NativePaywall)
        .count();
    assert_eq!(after, before + 1);
}

#[test]
fn onboarding_studio_renders_adapty_canvas_interactive_branching_and_wires_action() {
    let ctx = egui::Context::default();
    let mut app = FlowApp::for_test_sample(&ctx);
    app.view = View::Editor;
    app.left = LeftTab::Onboarding;
    fullrevenue::ENABLED.set(app.project.setup(), true);
    fullrevenue::INSTANCE_URL.set(app.project.setup(), "https://up.mabza.dev");
    fullrevenue::PROJECT_ID.set(app.project.setup(), "projrvzp42od");
    fullrevenue::PROJECT_NAME.set(app.project.setup(), "FullApp UI E2E");

    let texts = visible_texts(&ctx, &mut app);
    assert!(texts.iter().any(|t| t.contains("Onboarding Studio")), "{texts:?}");
    assert!(texts.iter().any(|t| t == "9:41"), "expected real phone status bar 9:41: {texts:?}");
    assert!(texts.iter().any(|t| t == "iPhone 18 Pro"), "{texts:?}");
    assert!(texts.iter().any(|t| t == "Screen 1 of 5"), "{texts:?}");
    assert!(texts.iter().any(|t| t == "Screens"), "{texts:?}");
    assert!(texts.iter().any(|t| t == "Blocks"), "{texts:?}");

    // Switch to Blocks palette and append a Testimonial block by clicking
    click(&ctx, &mut app, SIZE, "Blocks");
    let blk_texts = visible_texts(&ctx, &mut app);
    assert!(blk_texts.iter().any(|t| t == "Single Choice"), "{blk_texts:?}");
    assert!(blk_texts.iter().any(|t| t == "Testimonial"), "{blk_texts:?}");

    // Switch to Interactive Preview mode and verify live quiz selection + conditional branching!
    click(&ctx, &mut app, SIZE, "▶ Preview");
    // Advance from Screen 1 (Welcome) -> Screen 2 (Fitness Goal Quiz)
    click(&ctx, &mut app, SIZE, "Get Started");
    let on_quiz = visible_texts(&ctx, &mut app);
    assert!(on_quiz.iter().any(|t| t == "Screen 2 of 5"), "{on_quiz:?}");
    assert!(on_quiz.iter().any(|t| t == "Boost stamina & energy"), "{on_quiz:?}");

    // Selecting "Boost stamina & energy" triggers the conditional rule `fitness_goal == stamina -> scr_4` (skips Screen 3!)
    click(&ctx, &mut app, SIZE, "Boost stamina & energy");
    click(&ctx, &mut app, SIZE, "Continue");
    let branched = visible_texts(&ctx, &mut app);
    assert!(
        branched.iter().any(|t| t == "Screen 4 of 5"),
        "expected branching rule to jump from screen 2 directly to screen 4: {branched:?}"
    );

    // Open Analytics inspector tab
    click(&ctx, &mut app, SIZE, "Analytics");
    let an_texts = visible_texts(&ctx, &mut app);
    assert!(an_texts.iter().any(|t| t == "Live Funnel Analytics"), "{an_texts:?}");

    // Wire Present Onboarding action onto current page
    click(&ctx, &mut app, SIZE, "Add Present Onboarding action to current page");
    frame(&ctx, &mut app, SIZE, vec![]);
    let page = &app.project.pages[super::current_page_index(&app)];
    assert!(
        page.on_load
            .iter()
            .any(|a| matches!(a, Action::Do(c) if c.kind == "fullrevenue_present_onboarding" && c.get("placement") == "app_launch")),
        "expected fullrevenue_present_onboarding on page.on_load: {:?}",
        page.on_load
    );
}

#[test]
#[ignore = "live FullRevenue auto-paywall & auto-onboarding workspace E2E against https://up.mabza.dev"]
fn fullrevenue_workspaces_live_auto_create_e2e() {
    use std::time::{Duration, Instant};

    let secret = std::fs::read_to_string("/tmp/fullrevenue-e2e-dev-key.txt")
        .expect("missing /tmp/fullrevenue-e2e-dev-key.txt")
        .trim()
        .to_string();
    assert!(!secret.is_empty());

    let ctx = egui::Context::default();
    let mut app = FlowApp::for_test_sample(&ctx);
    app.view = View::Editor;
    fullrevenue::ENABLED.set(app.project.setup(), true);
    fullrevenue::INSTANCE_URL.set(app.project.setup(), "https://up.mabza.dev");
    fullrevenue::PROJECT_ID.set(app.project.setup(), "projrvzp42od");
    fr::store_secret(&app.project, &secret).unwrap();

    // 1. Live auto-create paywall via Paywall Studio
    app.left = LeftTab::Paywall;
    visible_texts(&ctx, &mut app);
    click(&ctx, &mut app, SIZE, "Auto-create Paywall");
    let deadline = Instant::now() + Duration::from_secs(25);
    loop {
        let txts = visible_texts(&ctx, &mut app);
        if txts.iter().any(|t| t.contains("Auto-created paywall")) {
            println!("LIVE_AUTO_PAYWALL: OK (paywalls={})", fr::stored_paywalls(&app.project).len());
            break;
        }
        if Instant::now() > deadline {
            panic!("Timed out waiting for Auto-create Paywall. Visible: {:?}", &txts[..txts.len().min(60)]);
        }
        std::thread::sleep(Duration::from_millis(100));
    }

    // 2. Live auto-create onboarding via Onboarding Studio (+ New from Template -> Auto-create Onboarding)
    app.left = LeftTab::Onboarding;
    visible_texts(&ctx, &mut app);
    click(&ctx, &mut app, SIZE, "+ New from Template");
    visible_texts(&ctx, &mut app);
    click(&ctx, &mut app, SIZE, "Auto-create Onboarding");
    let deadline = Instant::now() + Duration::from_secs(25);
    loop {
        let txts = visible_texts(&ctx, &mut app);
        if txts.iter().any(|t| t.contains("Auto-created onboarding")) {
            println!("LIVE_AUTO_ONBOARDING: OK (onboardings={})", fr::stored_onboardings(&app.project).len());
            break;
        }
        if Instant::now() > deadline {
            panic!("Timed out waiting for Auto-create Onboarding. Visible: {:?}", &txts[..txts.len().min(60)]);
        }
        std::thread::sleep(Duration::from_millis(100));
    }

    fr::clear_secret(&app.project);
}
