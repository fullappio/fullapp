use crate::studio::FlowApp;
use crate::setting::integration::payment::model::Provider;
use crate::core::project_setting::{self as setting, Flag};
use egui::Ui;

pub struct Section {
    pub group: &'static str,
    pub name: &'static str,
    pub switch: Option<Flag>,
    pub page: fn(&mut FlowApp, &mut Ui),
}

const fn section(group: &'static str, name: &'static str, switch: Option<Flag>, page: fn(&mut FlowApp, &mut Ui)) -> Section {
    Section { group, name, switch, page }
}

pub const SECTIONS: &[Section] = &[
    section("GENERAL", "App Details", None, crate::setting::general::app_details::page),
    section("GENERAL", "App Assets", None, crate::setting::general::app_assets::page),
    section("GENERAL", "Nav Bar & App Bar", None, crate::setting::general::nav_bar_settings::page),
    section("GENERAL", "Walkthroughs", Some(setting::walk::ENABLED), crate::setting::general::walkthroughs::page),
    section("PROJECT SETUP", "Collaboration", None, crate::setting::project_setup::collab::page::page),
    section("PROJECT SETUP", "Firebase", None, crate::setting::project_setup::firebase::page::page),
    section("PROJECT SETUP", "Languages", None, crate::localization::page::page),
    section("PROJECT SETUP", "Platforms", None, crate::setting::project_setup::platforms::page),
    section("PROJECT SETUP", "Permissions", None, crate::setting::project_setup::permission::page::page),
    section("PROJECT SETUP", "Project Dependencies", None, crate::setting::project_setup::dependency::page::page),
    section("PROJECT SETUP", "Dev Environments", None, crate::setting::project_setup::environment::page::page),
    section("APP SETTINGS", "Authentication", Some(setting::auth::ENABLED), crate::setting::app_setting::auth::page),
    section("APP SETTINGS", "Push Notifications", Some(setting::push::ENABLED), crate::setting::app_setting::push::page),
    section("APP SETTINGS", "Mobile Deployment", None, crate::setting::app_setting::mobile_deployment::page),
    section("APP SETTINGS", "Web Deployment", None, crate::setting::app_setting::web_deployment::page),
    section("APP SETTINGS", "Publish as Library", None, crate::setting::app_setting::library::page),
    section("DYNAMIC LINKS", "Setup", Some(setting::dl::ENABLED), crate::setting::project_setup::dynamic_links::setup_page),
    section("DYNAMIC LINKS", "Links", None, crate::setting::project_setup::dynamic_links::links_section),
    section("DYNAMIC LINKS", "Analytics", None, crate::setting::project_setup::dynamic_links::analytics_section),
    section("IN APP PURCHASE", "Stripe", Some(setting::stripe::ENABLED), |app, ui| crate::setting::integration::payment::page::page(app, ui, Provider::Stripe)),
    section("INTEGRATIONS", "SQLite", Some(setting::sqlite::ENABLED), crate::setting::integration::sqlite::page),
    section("INTEGRATIONS", "GitHub", None, crate::setting::integration::github::page),
    section("INTEGRATIONS", "Google Analytics", Some(setting::ga::ENABLED), crate::setting::integration::analytics::page),
    section("INTEGRATIONS", "Google Maps", None, crate::setting::integration::maps::page),
    section("INTEGRATIONS", "AdMob", Some(setting::admob::ENABLED), crate::setting::integration::admob::page),
    section("PROJECT SETUP", "Supabase", Some(setting::supabase::ENABLED), crate::setting::integration::supabase::page::page),
    section("IN APP PURCHASE", "Braintree", Some(setting::braintree::ENABLED), |app, ui| crate::setting::integration::payment::page::page(app, ui, Provider::Braintree)),
    section("IN APP PURCHASE", "RevenueCat", Some(setting::revenuecat::ENABLED), |app, ui| crate::setting::integration::payment::page::page(app, ui, Provider::RevenueCat)),
    section("IN APP PURCHASE", "Razorpay", Some(setting::razorpay::ENABLED), |app, ui| crate::setting::integration::payment::page::page(app, ui, Provider::Razorpay)),
    section("INTEGRATIONS", "Algolia", Some(setting::algolia::ENABLED), crate::setting::integration::algolia::page),
    section("INTEGRATIONS", "Mux Livestream", Some(setting::mux::ENABLED), crate::setting::integration::mux::page),
    section("INTEGRATIONS", "OneSignal", Some(setting::onesignal::ENABLED), crate::setting::integration::onesignal::page),
    section("PROJECT SETUP", "AI Skills", None, |app, ui| crate::ai::skills::page(&mut app.schema, &mut app.editor, ui)),
    section("PROJECT SETUP", "Best practices", None, crate::setting::project_setup::best_practice::page::page),
    section("APP SETTINGS", "Live Activities", None, crate::setting::app_setting::live_activity::page),
];

pub fn index_of(name: &str) -> Option<usize> {
    SECTIONS.iter().position(|s| s.name == name)
}

pub fn content(app: &mut FlowApp, ui: &mut Ui) {
    let s = &SECTIONS[app.schema.settings_sel.min(SECTIONS.len() - 1)];
    (s.page)(app, ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::studio::*;

    #[test]
    fn sections_are_the_originals_with_their_switches() {
        let names: Vec<&str> = SECTIONS.iter().map(|s| s.name).collect();
        assert_eq!(names.len(), 35);
        assert_eq!(SECTIONS[index_of("AI Skills").unwrap()].group, "PROJECT SETUP");
        for want in ["Braintree", "RevenueCat", "Razorpay", "Algolia", "Mux Livestream", "OneSignal", "SQLite", "App Details", "Walkthroughs", "Dev Environments", "Publish as Library", "Analytics", "Stripe", "AdMob"] {
            assert!(names.contains(&want), "{want}");
        }
        assert!(!names.contains(&"Gemini"));
        for s in SECTIONS {
            if let Some(switch) = &s.switch {
                assert!(switch.name().ends_with(".enabled"), "{}", s.name);
            }
        }
    }

    #[test]
    fn setup_controls_toggle_real_saved_settings() {
        use crate::gate::audit::ui_test::click;
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        app.left = LeftTab::Settings;
        app.schema.settings_sel = crate::setting::SECTIONS
            .iter()
            .position(|s| s.name == "Permissions")
            .unwrap();
        click(&ctx, &mut app, [1600.0, 1400.0], "Camera");
        assert!(crate::core::project_setting::perm::on("Camera").on(&app.project));
        app.schema.settings_sel = crate::setting::SECTIONS
            .iter()
            .position(|s| s.name == "Supabase")
            .unwrap();
        click(&ctx, &mut app, [1600.0, 1400.0], "Self-hosted");
        click(&ctx, &mut app, [1600.0, 1400.0], "Enable self-hosted Supabase connection");
        assert!(crate::core::project_setting::supabase::ENABLED.on(&app.project));
    }
}

pub mod app_setting;
pub mod control;
pub mod general;
pub mod integration;
pub mod nav;
pub mod platform_settings;
pub mod project_setup;
pub mod visual;
