use crate::studio::FlowApp;
use crate::core::project_setting as setting;
use crate::setting::integration::{appwrite, sqlite, supabase};
use crate::setting::project_setup::firebase;
use egui::{pos2, vec2, Align, Align2, Id, Rect, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use fullapp_ui::control as kit;

pub const NAME: &str = "Backend";
pub const BACKENDS: [&str; 4] = ["Firebase", "Supabase", "Appwrite", "SQLite"];
const LOGO: f32 = 36.0;

pub fn shown_in(name: &str) -> &str {
    if BACKENDS.iter().any(|b| b.eq_ignore_ascii_case(name.trim())) { NAME } else { name }
}

fn logo_svg(name: &str) -> &'static [u8] {
    match name {
        "Firebase" => include_bytes!("../../../../../asset/backend/firebase.svg"),
        "Firestore" => include_bytes!("../../../../../asset/backend/firestore.svg"),
        "Supabase" => include_bytes!("../../../../../asset/backend/supabase.svg"),
        "Appwrite" => include_bytes!("../../../../../asset/backend/appwrite.svg"),
        _ => include_bytes!("../../../../../asset/backend/sqlite.svg"),
    }
}

pub fn logo(ui: &Ui, name: &str, rect: Rect) {
    let id = Id::new(("backend-logo", name));
    let texture = ui.ctx().data_mut(|d| d.get_temp::<egui::TextureHandle>(id)).unwrap_or_else(|| {
        let size = 96;
        let tree = resvg::usvg::Tree::from_data(logo_svg(name), &resvg::usvg::Options::default()).unwrap();
        let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size).unwrap();
        resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(size as f32 / tree.size().width(), size as f32 / tree.size().height()), &mut pixmap.as_mut());
        let image = egui::ColorImage::from_rgba_premultiplied([size as usize, size as usize], pixmap.data());
        let texture = ui.ctx().load_texture(format!("backend-logo-{name}"), image, egui::TextureOptions::LINEAR);
        ui.ctx().data_mut(|d| d.insert_temp(id, texture.clone()));
        texture
    });
    ui.painter().image(texture.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), egui::Color32::WHITE);
}

fn subtitle(name: &str) -> String {
    match name {
        "Firebase" => t!("build-setting-backend-firebase"),
        "Supabase" => t!("build-setting-backend-supabase"),
        "Appwrite" => t!("build-setting-backend-appwrite"),
        _ => t!("build-setting-backend-sqlite"),
    }
}

fn header(ui: &mut Ui, x: f32, right: f32, name: &str, on: bool) -> Option<bool> {
    let r = kit::row(ui, LOGO);
    logo(ui, name, Rect::from_min_size(pos2(x, r.top()), vec2(LOGO, LOGO)));
    let tx = x + LOGO + 14.0;
    kit::text(ui, pos2(tx, r.top() + 9.0), Align2::LEFT_CENTER, name, kit::semibold(17.0), color(ui, Role::FormText));
    kit::text(ui, pos2(tx, r.top() + 28.5), Align2::LEFT_CENTER, &subtitle(name), kit::regular(kit::BODY), color(ui, Role::FormTextMuted));
    kit::switch_at(ui, right - 30.0, r.center().y, Id::new(("backend-enable", name)), on)
}

fn enabled(app: &FlowApp, name: &str) -> bool {
    let p = &app.project;
    match name {
        "Firebase" => crate::setting::integration::admin::enabled(p, crate::setting::integration::admin::Kind::Firebase),
        "Supabase" => setting::supabase::ENABLED.on(p),
        "Appwrite" => setting::appwrite::ENABLED.on(p),
        _ => setting::sqlite::ENABLED.on(p),
    }
}

fn turn(app: &mut FlowApp, ctx: &egui::Context, name: &str, on: bool) {
    match name {
        "Firebase" => firebase::page::switch_to(app, ctx, on),
        "Supabase" if !on => supabase::page::turn_off(app.project.scope(), ctx),
        "Supabase" => setting::supabase::ENABLED.set(app.project.scope(), true),
        "Appwrite" => setting::appwrite::ENABLED.set(app.project.scope(), on),
        _ => setting::sqlite::ENABLED.set(app.project.scope(), on),
    }
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let focus = app.schema.settings_focus.take();
    let ctx = ui.ctx().clone();
    let mut open_auth = false;
    let order = crate::setting::app_setting::backend_order::settings_order(&app.project, &app.backend_order);
    kit::page(ui, "backend-scroll", |ui, card, x| {
        kit::header(ui, x, &t!("build-setting-backend-title"), None, &t!("build-setting-backend-subtitle"));
        let right = card.right() - (x - card.left());
        for name in order {
            kit::space(ui, 24.0);
            let top = ui.cursor().top();
            kit::rule_at(ui, card, top);
            kit::space(ui, 24.0);
            let on = enabled(app, name);
            if let Some(nv) = header(ui, x, right, name, on) { turn(app, &ctx, name, nv); }
            if on {
                kit::space(ui, 20.0);
                match name {
                    "Firebase" => firebase::page::body(app, ui, card, x),
                    "Supabase" => {
                        supabase::page::section_body(app, ui, card, x);
                        crate::setting::app_setting::admin_access::block(ui, app.project.scope(), x, (right - x).min(760.0), crate::setting::integration::admin::Kind::Supabase);
                    }
                    "Appwrite" => {
                        open_auth |= appwrite::body(app, ui, x);
                        kit::space(ui, 16.0);
                        crate::setting::app_setting::admin_access::block(ui, app.project.scope(), x, (right - x).min(760.0), crate::setting::integration::admin::Kind::Appwrite);
                    }
                    _ => sqlite::body(app, ui, x),
                }
            }
            if focus.as_deref().is_some_and(|f| f.eq_ignore_ascii_case(name)) {
                ui.scroll_to_rect(Rect::from_min_size(pos2(x, top), vec2(1.0, 1.0)), Some(Align::TOP));
            }
        }
        kit::space(ui, 30.0);
    });
    firebase::page::overlays(app, &ctx);
    supabase::page::overlays(app, &ctx);
    sqlite::overlays(app, &ctx);
    kit::toasts(&ctx);
    if open_auth { crate::setting::control::open_section(app, "Authentication"); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::audit::ui_test::{click, click_at, frame};
    use crate::studio::*;

    const SIZE: [f32; 2] = [1600.0, 2400.0];

    fn backend_app(ctx: &egui::Context) -> FlowApp {
        let mut app = FlowApp::for_test_sample(ctx);
        app.left = LeftTab::Settings;
        app.schema.settings_sel = crate::setting::index_of(NAME).unwrap();
        app
    }

    fn shown(ctx: &egui::Context, app: &mut FlowApp) -> (Vec<(Rect, String)>, Vec<Rect>) {
        for _ in 0..3 { frame(ctx, app, SIZE, vec![]); }
        let output = frame(ctx, app, SIZE, vec![]);
        fn tracks(shape: &egui::Shape, out: &mut Vec<Rect>) {
            match shape {
                egui::Shape::Rect(r) if (r.rect.width() - 30.0).abs() < 0.5 && (r.rect.height() - 17.0).abs() < 0.5 => out.push(r.rect),
                egui::Shape::Vec(v) => v.iter().for_each(|s| tracks(s, out)),
                _ => {}
            }
        }
        let mut found = vec![];
        output.shapes.iter().for_each(|s| tracks(&s.shape, &mut found));
        (crate::gate::settings_parity::texts(&output.shapes), found)
    }

    fn switch(ctx: &egui::Context, app: &mut FlowApp, name: &str) {
        let (texts, tracks) = shown(ctx, app);
        let title = texts.iter().find(|(_, t)| t == name).unwrap_or_else(|| panic!("{name}")).0;
        let track = tracks.into_iter().find(|r| r.center().y > title.top() && r.center().y < title.bottom() + 24.0).unwrap_or_else(|| panic!("the switch of {name}"));
        click_at(ctx, app, SIZE, track.center());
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
    fn each_section_has_two_lines_and_its_switch_at_the_right() {
        let ctx = egui::Context::default();
        let mut app = backend_app(&ctx);
        let (texts, tracks) = shown(&ctx, &mut app);
        assert!(!texts.iter().any(|(_, t)| t.starts_with("Enable ") || t == "Docs" || t == "Tutorial"), "{texts:?}");
        let page = texts.iter().filter(|(_, t)| t == NAME).map(|(r, _)| r.left()).fold(f32::MIN, f32::max);
        for name in BACKENDS {
            let title = texts.iter().find(|(_, t)| t == name).unwrap().0;
            assert!(title.left() > page + LOGO, "{name} sits beside its logo");
            let below = texts.iter().find(|(r, t)| t != name && (r.left() - title.left()).abs() < 1.0 && r.top() > title.top() && r.top() < title.bottom() + 12.0);
            assert!(below.is_some(), "{name} has its subtitle under it");
            let track = tracks.iter().find(|r| r.center().y > title.top() && r.center().y < title.bottom() + 24.0).unwrap_or_else(|| panic!("{name}"));
            assert!(track.right() > SIZE[0] - 60.0, "{name}: the switch is at the right edge {track:?}");
        }
    }

    #[test]
    fn the_switches_turn_each_backend_on_and_off() {
        let ctx = egui::Context::default();
        let mut app = backend_app(&ctx);
        for name in ["Supabase", "Appwrite", "SQLite"] { switch(&ctx, &mut app, name); }
        assert!(setting::supabase::ENABLED.on(&app.project) && setting::appwrite::ENABLED.on(&app.project) && setting::sqlite::ENABLED.on(&app.project));
        switch(&ctx, &mut app, "Appwrite");
        assert!(!setting::appwrite::ENABLED.on(&app.project) && setting::supabase::ENABLED.on(&app.project));
        switch(&ctx, &mut app, "Supabase");
        assert!(!setting::supabase::ENABLED.on(&app.project));
    }

    #[test]
    fn the_firebase_switch_shows_its_connection_without_a_wizard() {
        let ctx = egui::Context::default();
        let mut app = backend_app(&ctx);
        assert!(!enabled(&app, "Firebase"), "Firebase is off in a new project");
        switch(&ctx, &mut app, "Firebase");
        assert!(setting::firebase::ENABLED.on(&app.project));
        let (texts, _) = shown(&ctx, &mut app);
        for s in ["Firebase Project ID", "Android", "iOS", "Admin access"] { assert!(texts.iter().any(|(_, t)| t == s), "{s}: {texts:?}"); }
        assert!(texts.iter().any(|(_, t)| t == "Sign in with Google"), "{texts:?}");
        assert!(!texts.iter().any(|(_, t)| t.contains("wizard")), "{texts:?}");
        switch(&ctx, &mut app, "Firebase");
        assert!(!setting::firebase::ENABLED.on(&app.project), "nothing to disconnect: off at once");
        crate::run::local_backend::enable_firebase(app.project.setup(), "demo-mytesta");
        assert!(enabled(&app, "Firebase"));
        switch(&ctx, &mut app, "Firebase");
        click(&ctx, &mut app, SIZE, "Cancel");
        assert!(firebase::export::connected(&app.project));
        switch(&ctx, &mut app, "Firebase");
        click(&ctx, &mut app, SIZE, "Disconnect");
        assert!(!firebase::export::connected(&app.project) && !enabled(&app, "Firebase"));
    }

    #[test]
    fn supabase_and_appwrite_offer_their_admin_access() {
        let ctx = egui::Context::default();
        let mut app = backend_app(&ctx);
        for name in ["Supabase", "Appwrite"] { switch(&ctx, &mut app, name); }
        let (texts, _) = shown(&ctx, &mut app);
        for s in ["Secret key", "Access token", "API key"] { assert!(texts.iter().any(|(_, t)| t == s), "{s}: {texts:?}"); }
        assert_eq!(texts.iter().filter(|(_, t)| t == "Admin access").count(), 2);
    }
}
