use super::*;

fn ctx_with(system: Option<egui::Theme>) -> egui::Context {
    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput { system_theme: system, ..Default::default() }, |_| {});
    ctx
}

#[test]
fn the_first_frame_keeps_the_look_build_already_has() {
    let ctx = ctx_with(None);
    let mut dashboard = Dashboard::default();
    dashboard.light = true;
    let mut preferences = Preferences::transient();
    preferences.sync(&ctx, &mut dashboard);
    assert_eq!(preferences.appearance(), Appearance::Light);
    assert!(dashboard.light);
    assert_eq!(dashboard.appearance, DashboardAppearance::Light);
}

#[test]
fn a_toggle_inside_build_becomes_the_preference() {
    let ctx = ctx_with(None);
    let mut dashboard = Dashboard::default();
    let mut preferences = Preferences::transient();
    preferences.set_appearance(Appearance::System);
    preferences.sync(&ctx, &mut dashboard);
    assert!(!dashboard.light);
    dashboard.light = true;
    preferences.sync(&ctx, &mut dashboard);
    assert_eq!(preferences.appearance(), Appearance::Light);
    dashboard.appearance = DashboardAppearance::Dark;
    preferences.sync(&ctx, &mut dashboard);
    assert_eq!(preferences.appearance(), Appearance::Dark);
    assert!(!dashboard.light);
}

#[test]
fn language_keys_and_the_saved_form() {
    for choice in LanguageChoice::ALL {
        assert_eq!(LanguageChoice::from_key(choice.key()), Some(choice));
    }
    assert_eq!(LanguageChoice::from_key("fr-FR"), Some(LanguageChoice::French));
    let saved = Saved { appearance: Some("light".into()), language: Some("fr".into()) };
    let text = serde_json::to_string(&saved).unwrap();
    assert_eq!(serde_json::from_str::<Saved>(&text).unwrap(), saved);
    assert_eq!(serde_json::from_str::<Saved>("{}").unwrap(), Saved::default());
}
