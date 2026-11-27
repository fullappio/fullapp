use crate::app::FlowApp;
use crate::payments::Provider;
use crate::project_setting::{self as setting, Flag};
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
    section("GENERAL", "App Details", None, crate::app_details::page),
    section("GENERAL", "App Assets", None, crate::app_assets::page),
    section("GENERAL", "Nav Bar & App Bar", None, crate::nav_bar_settings::page),
    section("GENERAL", "Walkthroughs", Some(setting::walk::ENABLED), crate::walkthroughs::page),
    section("PROJECT SETUP", "Collaboration", None, crate::collab_page::page),
    section("PROJECT SETUP", "Firebase", None, crate::firebase_page::page),
    section("PROJECT SETUP", "Languages", None, crate::languages_page::page),
    section("PROJECT SETUP", "Platforms", None, crate::platforms_page::page),
    section("PROJECT SETUP", "Permissions", None, crate::permissions_page::page),
    section("PROJECT SETUP", "Project Dependencies", None, crate::dependencies_page::page),
    section("PROJECT SETUP", "Dev Environments", None, crate::environments_page::page),
    section("APP SETTINGS", "Authentication", Some(setting::auth::ENABLED), crate::auth_page::page),
    section("APP SETTINGS", "Push Notifications", Some(setting::push::ENABLED), crate::push_page::page),
    section("APP SETTINGS", "Mobile Deployment", None, crate::mobile_deployment::page),
    section("APP SETTINGS", "Web Deployment", None, crate::web_deployment::page),
    section("APP SETTINGS", "Publish as Library", None, crate::library_page::page),
    section("DYNAMIC LINKS", "Setup", Some(setting::dl::ENABLED), crate::dynamic_links_page::setup_page),
    section("DYNAMIC LINKS", "Links", None, crate::dynamic_links_page::links_section),
    section("DYNAMIC LINKS", "Analytics", None, crate::dynamic_links_page::analytics_section),
    section("IN APP PURCHASE", "Stripe", Some(setting::stripe::ENABLED), |app, ui| crate::payments_page::page(app, ui, Provider::Stripe)),
    section("INTEGRATIONS", "SQLite", Some(setting::sqlite::ENABLED), crate::sqlite_page::page),
    section("INTEGRATIONS", "GitHub", None, crate::github_page::page),
    section("INTEGRATIONS", "Google Analytics", Some(setting::ga::ENABLED), crate::analytics_page::page),
    section("INTEGRATIONS", "Google Maps", None, crate::maps_page::page),
    section("INTEGRATIONS", "AdMob", Some(setting::admob::ENABLED), crate::admob_page::page),
    section("PROJECT SETUP", "Supabase", Some(setting::supabase::ENABLED), crate::supabase_page::page),
    section("IN APP PURCHASE", "Braintree", Some(setting::braintree::ENABLED), |app, ui| crate::payments_page::page(app, ui, Provider::Braintree)),
    section("IN APP PURCHASE", "RevenueCat", Some(setting::revenuecat::ENABLED), |app, ui| crate::payments_page::page(app, ui, Provider::RevenueCat)),
    section("IN APP PURCHASE", "Razorpay", Some(setting::razorpay::ENABLED), |app, ui| crate::payments_page::page(app, ui, Provider::Razorpay)),
    section("INTEGRATIONS", "Algolia", Some(setting::algolia::ENABLED), crate::algolia_page::page),
    section("INTEGRATIONS", "Mux Livestream", Some(setting::mux::ENABLED), crate::mux_page::page),
    section("INTEGRATIONS", "OneSignal", Some(setting::onesignal::ENABLED), crate::onesignal_page::page),
    section("PROJECT SETUP", "AI Skills", None, crate::skills::page),
    section("PROJECT SETUP", "Best practices", None, crate::best_practices_page::page),
    section("APP SETTINGS", "Live Activities", None, crate::live_activities::page),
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
    use crate::app::*;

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
        use crate::audit::ui_test::click;
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.left = LeftTab::Settings;
        app.schema.settings_sel = crate::settings::SECTIONS
            .iter()
            .position(|s| s.name == "Permissions")
            .unwrap();
        click(&ctx, &mut app, [1600.0, 1400.0], "Camera");
        assert!(crate::project_setting::perm::on("Camera").on(&app.project));
        app.schema.settings_sel = crate::settings::SECTIONS
            .iter()
            .position(|s| s.name == "Supabase")
            .unwrap();
        click(&ctx, &mut app, [1600.0, 1400.0], "Self-hosted");
        click(&ctx, &mut app, [1600.0, 1400.0], "Enable self-hosted Supabase connection");
        assert!(crate::project_setting::supabase::ENABLED.on(&app.project));
    }
}
