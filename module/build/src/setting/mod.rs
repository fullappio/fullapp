use crate::studio::FlowApp;
use crate::setting::integration::payment::model::Provider;
use crate::core::project_setting::{self as setting, Flag};
use egui::Ui;

pub mod look;

pub struct Section {
    pub group: &'static str,
    pub name: &'static str,
    pub switch: Option<Flag>,
    pub page: fn(&mut FlowApp, &mut Ui),
}

const fn entry(group: &'static str, name: &'static str, switch: Option<Flag>, page: fn(&mut FlowApp, &mut Ui)) -> Section {
    Section { group, name, switch, page }
}

pub const SECTIONS: &[Section] = &[
    entry("GENERAL", "App Details", None, crate::setting::general::app_details::page),
    entry("GENERAL", "App Assets", None, crate::setting::general::app_assets::page),
    entry("GENERAL", "Nav Bar & App Bar", None, crate::setting::general::nav_bar_settings::page),
    entry("GENERAL", "Walkthroughs", Some(setting::walk::ENABLED), crate::setting::general::walkthroughs::page),
    entry("PROJECT SETUP", "Collaboration", None, crate::setting::project_setup::collab::page::page),
    entry("PROJECT SETUP", "Firebase", None, crate::setting::project_setup::firebase::page::page),
    entry("PROJECT SETUP", "Languages", None, crate::localization::page::page),
    entry("PROJECT SETUP", "Platforms", None, crate::setting::project_setup::platforms::page),
    entry("PROJECT SETUP", "Permissions", None, crate::setting::project_setup::permission::page::page),
    entry("PROJECT SETUP", "Project Dependencies", None, crate::setting::project_setup::dependency::page::page),
    entry("PROJECT SETUP", "Dev Environments", None, crate::setting::project_setup::environment::page::page),
    entry("APP SETTINGS", "Authentication", Some(setting::auth::ENABLED), crate::setting::app_setting::auth::page),
    entry("APP SETTINGS", "Push Notifications", Some(setting::push::ENABLED), crate::setting::app_setting::push::page),
    entry("APP SETTINGS", "Mobile Deployment", None, crate::setting::app_setting::mobile_deployment::page),
    entry("APP SETTINGS", "Publish as Library", None, crate::setting::app_setting::library::page),
    entry("DYNAMIC LINKS", "Setup", Some(setting::dl::ENABLED), crate::setting::project_setup::dynamic_links::setup_page),
    entry("DYNAMIC LINKS", "Links", None, crate::setting::project_setup::dynamic_links::links_section),
    entry("DYNAMIC LINKS", "Analytics", None, crate::setting::project_setup::dynamic_links::analytics_section),
    entry("APP SETTINGS", "In App Purchases", None, crate::setting::app_setting::in_app_purchase::page),
    entry("IN APP PURCHASE", "Stripe", Some(setting::stripe::ENABLED), |app, ui| crate::setting::integration::payment::page::page(app, ui, Provider::Stripe)),
    entry("INTEGRATIONS", "SQLite", Some(setting::sqlite::ENABLED), crate::setting::integration::sqlite::page),
    entry("INTEGRATIONS", "GitHub", None, crate::setting::integration::github::page),
    entry("INTEGRATIONS", "Google Analytics", Some(setting::ga::ENABLED), crate::setting::integration::analytics::page),
    entry("INTEGRATIONS", "Google Maps", None, crate::setting::integration::maps::page),
    entry("INTEGRATIONS", "AdMob", Some(setting::admob::ENABLED), crate::setting::integration::admob::page),
    entry("PROJECT SETUP", "Supabase", Some(setting::supabase::ENABLED), crate::setting::integration::supabase::page::page),
    entry("INTEGRATIONS", "Appwrite", Some(setting::appwrite::ENABLED), crate::setting::integration::appwrite::page),
    entry("IN APP PURCHASE", "Braintree", Some(setting::braintree::ENABLED), |app, ui| crate::setting::integration::payment::page::page(app, ui, Provider::Braintree)),
    entry("IN APP PURCHASE", "RevenueCat", Some(setting::revenuecat::ENABLED), |app, ui| crate::setting::integration::payment::page::page(app, ui, Provider::RevenueCat)),
    entry("IN APP PURCHASE", "FullRevenue", Some(setting::fullrevenue::ENABLED), |app, ui| crate::setting::integration::payment::page::page(app, ui, Provider::FullRevenue)),
    entry("IN APP PURCHASE", "Razorpay", Some(setting::razorpay::ENABLED), |app, ui| crate::setting::integration::payment::page::page(app, ui, Provider::Razorpay)),
    entry("INTEGRATIONS", "Algolia", Some(setting::algolia::ENABLED), crate::setting::integration::algolia::page),
    entry("INTEGRATIONS", "OneSignal", Some(setting::onesignal::ENABLED), crate::setting::integration::onesignal::page),
    entry("PROJECT SETUP", "AI Skills", None, |app, ui| crate::ai::skills::page(&mut app.schema, &mut app.editor, ui)),
    entry("PROJECT SETUP", "Best practices", None, crate::setting::project_setup::best_practice::page::page),
    entry("APP SETTINGS", "Live Activities", None, crate::setting::app_setting::live_activity::page),
    entry("APP SETTINGS", "Backend", None, crate::setting::app_setting::backend::page),
    entry("PROJECT SETUP", "Dynamic Links", Some(setting::dl::ENABLED), crate::setting::project_setup::dynamic_links::unified_page),
    entry("PROJECT SETUP", "Integrations", None, crate::setting::app_setting::integrations::page),
    entry("AGENTS", "Providers", None, crate::setting::app_setting::agents_providers::page),
];

pub fn index_of(name: &str) -> Option<usize> {
    SECTIONS.iter().position(|s| s.name == name)
}

pub fn go_to(schema: &mut crate::editor::data::schema::SchemaUi, name: &str) -> bool {
    let target = if name.eq_ignore_ascii_case("App Stores")
        || name.eq_ignore_ascii_case("Mobile Deployment App Store")
    {
        "Mobile Deployment"
    } else {
        name
    };
    let shown = crate::setting::app_setting::backend::shown_in(target);
    let shown = crate::setting::app_setting::in_app_purchase::shown_in(shown);
    let shown = crate::setting::app_setting::integrations::shown_in(shown);
    let shown = crate::setting::project_setup::dynamic_links::shown_in(shown);
    let Some(i) = crate::gate::settings_parity::section_index(shown) else { return false };
    schema.settings_sel = i;
    schema.settings_focus = (shown != target).then(|| target.trim().to_string());
    true
}

pub fn content(app: &mut FlowApp, ui: &mut Ui) {
    let s = &SECTIONS[app.schema.settings_sel.min(SECTIONS.len() - 1)];
    if s.name == "AI Skills" {
        (s.page)(app, ui);
    } else {
        look::zone(ui, app.dashboard.light, |ui| (s.page)(app, ui));
    }
}

#[cfg(test)]
mod zone_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::studio::*;

    #[test]
    fn sections_are_the_originals_with_their_switches() {
        let names: Vec<&str> = SECTIONS.iter().map(|s| s.name).collect();
        assert_eq!(names.len(), 40);
        assert_eq!(SECTIONS[index_of("AI Skills").unwrap()].group, "PROJECT SETUP");
        assert_eq!(SECTIONS[index_of("Providers").unwrap()].group, "AGENTS");
        assert_eq!(SECTIONS[index_of("In App Purchases").unwrap()].group, "APP SETTINGS");
        assert_eq!(SECTIONS[index_of("Dynamic Links").unwrap()].group, "PROJECT SETUP");
        assert_eq!(SECTIONS[index_of("Integrations").unwrap()].group, "PROJECT SETUP");
        for want in ["Braintree", "RevenueCat", "FullRevenue", "Razorpay", "Algolia", "OneSignal", "SQLite", "App Details", "Walkthroughs", "Dev Environments", "Publish as Library", "Analytics", "Stripe", "AdMob"] {
            assert!(names.contains(&want), "{want}");
        }
        assert!(!names.contains(&"Gemini") && !names.contains(&"Web Deployment") && !names.contains(&"Mux Livestream"));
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
        app.project.edit(|p| crate::core::project_setting::supabase::ENABLED.set(p, true));
        click(&ctx, &mut app, [1600.0, 1400.0], "Self-hosted server");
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
