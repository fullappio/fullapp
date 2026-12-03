use crate::studio::FlowApp;
use crate::core::project_setting as setting;
use crate::setting::integration::{appwrite, sqlite, supabase};
use crate::setting::project_setup::firebase;
use egui::{pos2, vec2, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use fullapp_ui::control as kit;

pub const NAME: &str = "Backend";
pub const BACKENDS: [&str; 4] = ["Firebase", "Supabase", "Appwrite", "SQLite"];
const LOGO: f32 = 20.0;
const DETAIL_LOGO: f32 = 22.0;
const LIST_WIDTH: f32 = 232.0;
const LIST_ROW: f32 = 58.0;
const COLUMN_GAP: f32 = 22.0;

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

fn status(ui: &Ui, on: bool) -> (String, egui::Color32) {
    if on { (t!("build-setting-backend-enabled"), color(ui, Role::StatusOn)) } else { (t!("build-setting-backend-disabled"), color(ui, Role::FormTextMuted)) }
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

/// The compact list of backends: a small logo, the name with its state under
/// it, and the switch on the right. The selected row opens its configuration
/// in the column beside the list.
fn list(app: &mut FlowApp, ui: &mut Ui, names: &[&'static str], selected: &mut String) {
    let width = ui.available_width();
    let top = ui.cursor().top();
    let full = Rect::from_min_size(pos2(ui.cursor().left(), top), vec2(width, LIST_ROW * names.len() as f32 + 2.0));
    let painter = ui.painter();
    painter.rect(full, 10, color(ui, Role::FormCard), Stroke::new(1.0, color(ui, Role::FormChipEdge)), StrokeKind::Inside);
    for (i, name) in names.iter().enumerate() {
        let rect = Rect::from_min_size(pos2(full.left(), full.top() + i as f32 * LIST_ROW), vec2(width, LIST_ROW));
        let row = ui.interact(rect, ui.id().with(("backend-row", *name)), Sense::click());
        let track = Rect::from_min_size(pos2(rect.right() - 12.0 - 30.0, rect.center().y - 8.5), vec2(30.0, 17.0));
        let switch = ui.interact(track.expand(3.0), Id::new(("backend-enable", *name)), Sense::click());
        let on = enabled(app, name);
        if switch.clicked() {
            turn(app, ui.ctx(), name, !on);
            *selected = (*name).to_string();
        } else if row.clicked() {
            *selected = (*name).to_string();
        }
        if switch.hovered() || row.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if *selected == *name {
            let bg = Rect::from_min_max(pos2(rect.left() + 4.0, rect.top() + 3.0), pos2(rect.right() - 4.0, rect.bottom() - 3.0));
            ui.painter().rect_filled(bg, 7, color(ui, Role::FormHover));
        } else if row.hovered() {
            let bg = Rect::from_min_max(pos2(rect.left() + 4.0, rect.top() + 3.0), pos2(rect.right() - 4.0, rect.bottom() - 3.0));
            ui.painter().rect_filled(bg, 7, color(ui, Role::FormHover).gamma_multiply(0.55));
        }
        if i > 0 {
            ui.painter().with_clip_rect(full.shrink(1.0)).hline(rect.x_range(), rect.top(), Stroke::new(1.0, color(ui, Role::FormRule)));
        }
        let cy = rect.center().y;
        logo(ui, name, Rect::from_center_size(pos2(rect.left() + 12.0 + LOGO / 2.0, cy), vec2(LOGO, LOGO)));
        let tx = rect.left() + 12.0 + LOGO + 10.0;
        kit::text_at(ui, tx, cy - 9.0, name, kit::semibold(13.5), color(ui, Role::FormText));
        let (label, tint) = status(ui, on);
        ui.painter().circle_filled(pos2(tx + 3.0, cy + 9.0), 2.2, tint);
        kit::text_at(ui, tx + 10.0, cy + 9.0, &label, kit::regular(11.5), color(ui, Role::FormTextMuted));
        kit::switch(ui, track, on);
    }
    ui.allocate_rect(full, Sense::hover());
}

fn detail_header(ui: &mut Ui, x: f32, name: &str) {
    let r = kit::row(ui, 25.0);
    logo(ui, name, Rect::from_center_size(pos2(x + DETAIL_LOGO / 2.0, r.center().y), vec2(DETAIL_LOGO, DETAIL_LOGO)));
    kit::text_at(ui, x + DETAIL_LOGO + 11.0, r.center().y, name, kit::semibold(15.0), color(ui, Role::FormText));
    let r = kit::row(ui, 18.0);
    kit::text_at(ui, x + DETAIL_LOGO + 11.0, r.center().y, &subtitle(name), kit::regular(kit::NOTE), color(ui, Role::FormTextMuted));
    kit::space(ui, 14.0);
}

fn detail(app: &mut FlowApp, ui: &mut Ui, card: Rect, x: f32, right: f32, name: &str) -> bool {
    detail_header(ui, x, name);
    let card = Rect::from_min_max(pos2(x, card.top()), pos2(right, card.bottom()));
    match name {
        "Firebase" => {
            firebase::page::body(app, ui, card, x);
            false
        }
        "Supabase" => {
            supabase::page::section_body(app, ui, card, x);
            crate::setting::app_setting::admin_access::block(ui, app.project.scope(), x, (right - x).min(760.0), crate::setting::integration::admin::Kind::Supabase);
            false
        }
        "Appwrite" => {
            let open = appwrite::body(app, ui, x);
            kit::space(ui, 16.0);
            crate::setting::app_setting::admin_access::block(ui, app.project.scope(), x, (right - x).min(760.0), crate::setting::integration::admin::Kind::Appwrite);
            open
        }
        _ => {
            sqlite::body(app, ui, x);
            false
        }
    }
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let focus = app.schema.settings_focus.take();
    let ctx = ui.ctx().clone();
    let mut open_auth = false;
    let order = crate::setting::app_setting::backend_order::settings_order(&app.project, &app.backend_order);
    if let Some(focus) = focus {
        if let Some(name) = order.iter().find(|name| name.eq_ignore_ascii_case(focus.trim())) {
            app.schema.settings_backend = Some((*name).to_string());
        }
    }
    let mut selected = app.schema.settings_backend.clone()
        .filter(|name| order.iter().any(|n| *n == name))
        .unwrap_or_else(|| order[0].to_string());
    let card = ctx.data(|d| d.get_temp::<Rect>(Id::new("settings_card_rect"))).unwrap_or_else(|| ui.max_rect());
    let inner = card.shrink(1.0);
    let x = inner.left() + kit::INSET;
    let right = card.right() - (x - card.left());
    let available = (right - x).max(360.0);
    let list_width = LIST_WIDTH.min((available * 0.32).max(184.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        ui.set_width(inner.width());
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        kit::header(ui, x, &t!("build-setting-backend-title"), None, &t!("build-setting-backend-subtitle"));
        kit::space(ui, 18.0);
        let top = ui.cursor().top();
        let bottom = inner.bottom() - 16.0;
        let list_rect = Rect::from_min_max(pos2(x, top), pos2(x + list_width, bottom));
        let detail_rect = Rect::from_min_max(pos2(list_rect.right() + COLUMN_GAP, top), pos2(right, bottom));
        ui.scope_builder(egui::UiBuilder::new().max_rect(list_rect), |ui| {
            ui.set_clip_rect(list_rect);
            list(app, ui, &order, &mut selected);
        });
        ui.scope_builder(egui::UiBuilder::new().max_rect(detail_rect), |ui| {
            ui.set_clip_rect(detail_rect);
            egui::ScrollArea::vertical().id_salt(("backend-detail", selected.as_str())).auto_shrink([false, false]).show(ui, |ui| {
                ui.set_width(detail_rect.width());
                open_auth |= detail(app, ui, card, detail_rect.left(), right, &selected);
            });
        });
    });
    app.schema.settings_backend = Some(selected);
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
    fn the_compact_list_has_a_small_logo_and_its_switch_at_the_right() {
        let ctx = egui::Context::default();
        let mut app = backend_app(&ctx);
        let (texts, tracks) = shown(&ctx, &mut app);
        assert!(!texts.iter().any(|(_, t)| t.starts_with("Enable ") || t == "Docs" || t == "Tutorial"), "{texts:?}");
        let page = texts.iter().filter(|(_, t)| t == NAME).map(|(r, _)| r.left()).fold(f32::MIN, f32::max);
        assert!(LOGO <= 24.0, "the list logo stays small");
        for name in BACKENDS {
            let title = texts.iter().find(|(_, t)| t == name).unwrap().0;
            assert!(title.left() > page + LOGO, "{name} sits beside its logo");
            let state = texts.iter().find(|(r, t)| r.left() > title.left() && r.left() < title.left() + 16.0 && r.top() > title.top() && r.top() < title.bottom() + 14.0 && t != name);
            assert!(state.is_some(), "{name} shows its state under it");
            let track = tracks.iter().find(|r| r.center().y > title.top() && r.center().y < title.bottom() + 24.0).unwrap_or_else(|| panic!("{name}"));
            assert!(track.right() < page + LIST_WIDTH + 20.0, "{name}: the switch stays in the list {track:?}");
        }
    }

    #[test]
    fn clicking_a_name_opens_its_configuration_beside_the_list() {
        let ctx = egui::Context::default();
        let mut app = backend_app(&ctx);
        switch(&ctx, &mut app, "Supabase");
        let (texts, _) = shown(&ctx, &mut app);
        assert!(texts.iter().any(|(_, t)| t == "Connection"), "Supabase configuration: {texts:?}");
        assert!(texts.iter().any(|(_, t)| t == "Supabase OAuth"), "Supabase configuration: {texts:?}");
        click(&ctx, &mut app, SIZE, "Appwrite");
        let (texts, _) = shown(&ctx, &mut app);
        assert!(texts.iter().any(|(_, t)| t == "API Endpoint"), "Appwrite configuration: {texts:?}");
        assert!(!texts.iter().any(|(_, t)| t == "Supabase OAuth"), "the previous backend is closed");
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
        click(&ctx, &mut app, SIZE, "Supabase");
        let (texts, _) = shown(&ctx, &mut app);
        for s in ["Secret key", "Access token"] { assert!(texts.iter().any(|(_, t)| t == s), "{s}: {texts:?}"); }
        click(&ctx, &mut app, SIZE, "Appwrite");
        let (texts, _) = shown(&ctx, &mut app);
        assert!(texts.iter().any(|(_, t)| t == "API key"), "{texts:?}");
        assert_eq!(texts.iter().filter(|(_, t)| t == "Admin access").count(), 1);
    }
}
