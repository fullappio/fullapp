use crate::studio::FlowApp;
use crate::setting::integration::{appwrite, sqlite, supabase};
use crate::setting::project_setup::firebase;
use egui::{pos2, vec2, Align, Rect, Ui};
use fullapp_i18n::t;
use fullapp_ui::control as kit;

pub const NAME: &str = "Backend";
pub const BACKENDS: [&str; 4] = ["Firebase", "Supabase", "Appwrite", "SQLite"];

pub fn shown_in(name: &str) -> &str {
    if BACKENDS.iter().any(|b| b.eq_ignore_ascii_case(name.trim())) { NAME } else { name }
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let focus = app.schema.settings_focus.take();
    let mut open_auth = false;
    kit::page(ui, "backend-scroll", |ui, card, x| {
        kit::header(ui, x, &t!("build-setting-backend-title"), None, &t!("build-setting-backend-subtitle"));
        for name in BACKENDS {
            kit::space(ui, 24.0);
            let top = ui.cursor().top();
            kit::rule_at(ui, card, top);
            match name {
                "Firebase" => firebase::page::section(app, ui, card, x),
                "Supabase" => supabase::page::section(app, ui, card, x),
                "Appwrite" => open_auth |= appwrite::section(app, ui, x),
                _ => sqlite::section(app, ui, card, x),
            }
            if focus.as_deref().is_some_and(|f| f.eq_ignore_ascii_case(name)) {
                ui.scroll_to_rect(Rect::from_min_size(pos2(x, top), vec2(1.0, 1.0)), Some(Align::TOP));
            }
        }
        kit::space(ui, 30.0);
    });
    let ctx = ui.ctx().clone();
    firebase::page::overlays(app, &ctx);
    supabase::page::overlays(app, &ctx);
    sqlite::overlays(app, &ctx);
    kit::toasts(&ctx);
    if open_auth { crate::setting::control::open_section(app, "Authentication"); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::project_setting as setting;
    use crate::gate::audit::ui_test::click;
    use crate::studio::*;

    fn backend_app(ctx: &egui::Context) -> FlowApp {
        let mut app = FlowApp::for_test_sample(ctx);
        app.left = LeftTab::Settings;
        app.schema.settings_sel = crate::setting::index_of(NAME).unwrap();
        app
    }

    #[test]
    fn the_column_lists_backend_once_instead_of_the_four_pages() {
        let names: Vec<&str> = crate::setting::nav::listed("").iter().map(|(i, _)| crate::setting::SECTIONS[*i].name).collect();
        assert!(names.contains(&NAME));
        for b in BACKENDS { assert!(!names.contains(&b), "{b} is no longer its own page"); }
        let app_settings: Vec<&str> = crate::setting::nav::listed("").iter().filter(|(_, g)| *g == "APP SETTINGS").map(|(i, _)| crate::setting::SECTIONS[*i].name).collect();
        assert_eq!(app_settings.first(), Some(&NAME));
        for q in ["supabase", "fire", "appwrite", "sqlite"] {
            assert!(crate::setting::nav::listed(q).iter().any(|(i, _)| crate::setting::SECTIONS[*i].name == NAME), "{q}");
        }
        for b in BACKENDS { assert!(crate::setting::index_of(b).is_some(), "{b} keeps its section for the parity states"); }
    }

    #[test]
    fn links_to_a_backend_open_the_backend_page_on_it() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        for b in BACKENDS {
            crate::setting::control::open_section(&mut app, b);
            assert_eq!(crate::setting::SECTIONS[app.schema.settings_sel].name, NAME);
            assert_eq!(app.schema.settings_focus.as_deref(), Some(b));
        }
        crate::setting::control::open_section(&mut app, "Authentication");
        assert_eq!(crate::setting::SECTIONS[app.schema.settings_sel].name, "Authentication");
        assert_eq!(app.schema.settings_focus, None);
    }

    #[test]
    fn the_switches_turn_each_backend_on_and_off() {
        let ctx = egui::Context::default();
        let mut app = backend_app(&ctx);
        for label in ["Enable Supabase", "Enable Appwrite", "Enable SQLite"] {
            click(&ctx, &mut app, [1600.0, 2400.0], label);
        }
        assert!(setting::supabase::ENABLED.on(&app.project) && setting::appwrite::ENABLED.on(&app.project) && setting::sqlite::ENABLED.on(&app.project));
        click(&ctx, &mut app, [1600.0, 2400.0], "Enable Appwrite");
        assert!(!setting::appwrite::ENABLED.on(&app.project) && setting::supabase::ENABLED.on(&app.project));
        click(&ctx, &mut app, [1600.0, 2400.0], "Enable Supabase");
        assert!(!setting::supabase::ENABLED.on(&app.project));
    }

    #[test]
    fn the_firebase_switch_follows_the_connection() {
        let ctx = egui::Context::default();
        let mut app = backend_app(&ctx);
        click(&ctx, &mut app, [1600.0, 2400.0], "Enable Firebase");
        assert_eq!(firebase::page::wizard_step(&ctx), Some(1), "switching Firebase on opens the connection");
        click(&ctx, &mut app, [1600.0, 2400.0], "Skip");
        crate::run::local_backend::enable_firebase(app.project.setup(), "demo-mytesta");
        assert!(firebase::export::connected(&app.project));
        click(&ctx, &mut app, [1600.0, 2400.0], "Enable Firebase");
        assert!(firebase::export::connected(&app.project), "switching off asks first");
        click(&ctx, &mut app, [1600.0, 2400.0], "Cancel");
        assert!(firebase::export::connected(&app.project));
        click(&ctx, &mut app, [1600.0, 2400.0], "Enable Firebase");
        click(&ctx, &mut app, [1600.0, 2400.0], "Disconnect");
        assert!(!firebase::export::connected(&app.project));
    }
}
