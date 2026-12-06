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
fn paywall_workspace_renders_and_inserts_native_paywall_widget() {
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
    assert!(texts.iter().any(|t| t.contains("Auto-Create Paywall")), "{texts:?}");
    assert!(texts.iter().any(|t| t == "Add NativePaywall to current page"), "{texts:?}");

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
fn onboarding_workspace_renders_navigates_screens_and_wires_action() {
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
    assert!(texts.iter().any(|t| t.contains("Auto-Create Onboarding")), "{texts:?}");
    assert!(texts.iter().any(|t| t == "Screen 1 of 5"), "{texts:?}");

    click(&ctx, &mut app, SIZE, "Next");
    let after_next = visible_texts(&ctx, &mut app);
    assert!(after_next.iter().any(|t| t == "Screen 2 of 5"), "{after_next:?}");

    click(&ctx, &mut app, SIZE, "Analytics");
    let an_texts = visible_texts(&ctx, &mut app);
    assert!(an_texts.iter().any(|t| t == "Live Funnel Analytics"), "{an_texts:?}");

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

    // 1. Live sync + auto-create paywall via Paywall workspace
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

    // 2. Live auto-create onboarding via Onboarding workspace
    app.left = LeftTab::Onboarding;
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
