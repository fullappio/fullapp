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
const LOGO: f32 = 18.0;
const LIST_WIDTH: f32 = 276.0;
const LIST_ROW: f32 = 68.0;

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
        "Appwrite" => appwrite::turn_on(app.project.scope(), on),
        _ => sqlite::turn_on(app.project.scope(), on),
    }
}

/// The left side of the panel: a small logo, the backend name with its short
/// subtitle, and the switch on the right. The selected row opens the
/// configuration in the right side of the same panel.
fn list(app: &mut FlowApp, ui: &mut Ui, names: &[&'static str], selected: &mut String) {
    let width = ui.available_width();
    let top = ui.cursor().top() + 8.0;
    let drag_id = Id::new("settings-backend-drag");
    let mut dragging: Option<&'static str> = ui.ctx().data(|d| d.get_temp::<String>(drag_id)).and_then(|name| names.iter().copied().find(|n| *n == name));
    let mut hovered: Option<&'static str> = None;
    let pointer = ui.input(|i| i.pointer.interact_pos());
    for (i, name) in names.iter().enumerate() {
        let rect = Rect::from_min_size(pos2(ui.cursor().left() + 8.0, top + i as f32 * LIST_ROW), vec2(width - 16.0, LIST_ROW));
        let track = Rect::from_min_size(pos2(rect.right() - 12.0 - 30.0, rect.center().y - 8.5), vec2(30.0, 17.0));
        let grip = Rect::from_center_size(pos2(rect.left() + 14.0, rect.top() + 19.0), vec2(16.0, 22.0));
        // Strictly disjoint hit rects so row clicks never steal switch toggles or drag grips.
        let row_hit = Rect::from_min_max(
            pos2(grip.right() + 2.0, rect.top()),
            pos2((track.left() - 6.0).max(grip.right() + 40.0), rect.bottom()),
        );
        let row = ui.interact(row_hit, ui.id().with(("backend-row", *name)), Sense::click());
        let switch = ui.interact(track.expand(3.0), Id::new(("backend-enable", *name)), Sense::click());
        let drag = ui.interact(grip, Id::new(("backend-drag", *name)), Sense::click_and_drag());
        let on = enabled(app, name);
        if switch.clicked() {
            turn(app, ui.ctx(), name, !on);
            *selected = (*name).to_string();
        } else if row.clicked() {
            *selected = (*name).to_string();
        }
        if drag.drag_started() {
            dragging = Some(name);
            *selected = (*name).to_string();
            ui.ctx().data_mut(|d| d.insert_temp(drag_id, (*name).to_string()));
        }
        if dragging.is_some() && pointer.is_some_and(|p| rect.contains(p)) { hovered = Some(name); }
        if drag.hovered() && dragging.is_none() { ui.ctx().set_cursor_icon(egui::CursorIcon::Grab); }
        if switch.hovered() || (row.hovered() && !drag.hovered()) { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if *selected == *name || row.hovered() {
            let bg = Rect::from_min_max(pos2(rect.left(), rect.top() + 2.0), pos2(rect.right(), rect.bottom() - 2.0));
            let tint = if *selected == *name { color(ui, Role::FormHover) } else { color(ui, Role::FormHover).gamma_multiply(0.55) };
            ui.painter().rect_filled(bg, 7, tint);
        }
        if i > 0 {
            ui.painter().hline((rect.left() + 8.0)..=(rect.right() - 8.0), rect.top(), Stroke::new(1.0, color(ui, Role::FormRule)));
        }
        kit::glyph(ui, grip.center(), kit::icon::GRIP_VERTICAL, 13.0, color(ui, if drag.hovered() || dragging == Some(*name) { Role::FormText } else { Role::FormTextMuted }));
        let tx = rect.left() + 26.0 + LOGO + 10.0;
        let text_width = (track.left() - 8.0 - tx).max(80.0);
        logo(ui, name, Rect::from_center_size(pos2(rect.left() + 26.0 + LOGO / 2.0, rect.top() + 19.0), vec2(LOGO, LOGO)));
        kit::text_at(ui, tx, rect.top() + 19.0, name, kit::semibold(12.5), color(ui, Role::FormText));
        let sub = kit::wrapped(ui, &subtitle(name), kit::regular(11.0), color(ui, Role::FormTextMuted), text_width);
        ui.painter().with_clip_rect(rect).galley(pos2(tx, rect.top() + 31.0), sub, color(ui, Role::FormTextMuted));
        kit::switch(ui, track, on);
        if dragging.is_some() && hovered == Some(*name) && dragging != Some(*name) {
            ui.painter().hline((rect.left() + 8.0)..=(rect.right() - 8.0), rect.top() + 1.0, Stroke::new(2.0, color(ui, Role::FormAccent)));
        }
    }
    if dragging.is_some() { ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing); }
    if let Some(from) = dragging {
        if ui.input(|i| i.pointer.any_released()) {
            if let Some(to) = hovered.filter(|to| *to != from) {
                let project = app.project.clone();
                app.backend_order.move_name(&project, from, to);
            }
            ui.ctx().data_mut(|d| d.remove::<String>(drag_id));
        }
    }
}

fn detail(app: &mut FlowApp, ui: &mut Ui, card: Rect, x: f32, right: f32, name: &str) -> bool {
    kit::space(ui, 18.0);
    let card = Rect::from_min_max(pos2(x, card.top()), pos2(right, card.bottom()));
    match name {
        "Firebase" => {
            firebase::page::body(app, ui, card, x);
            false
        }
        "Supabase" => {
            supabase::page::section_body(app, ui, card, x);
            false
        }
        "Appwrite" => appwrite::body(app, ui, x),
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
    let list_width = LIST_WIDTH.min((available * 0.38).max(210.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        ui.set_width(inner.width());
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        kit::header(ui, x, &t!("build-setting-backend-title"), None, &t!("build-setting-backend-subtitle"));
        kit::space(ui, 18.0);
        let top = ui.cursor().top();
        let bottom = inner.bottom() - 16.0;
        let block = Rect::from_min_max(pos2(x, top), pos2(right, bottom));
        let divider = x + list_width;
        ui.painter().rect(block, 10, color(ui, Role::FormCard), Stroke::new(1.0, color(ui, Role::FormChipEdge)), StrokeKind::Inside);
        ui.painter().vline(divider, block.y_range(), Stroke::new(1.0, color(ui, Role::FormCardEdge)));
        let list_rect = Rect::from_min_max(pos2(x, top), pos2(divider, bottom));
        ui.scope_builder(egui::UiBuilder::new().max_rect(list_rect), |ui| {
            ui.set_clip_rect(list_rect);
            list(app, ui, &order, &mut selected);
        });
        if enabled(app, &selected) {
            let detail_x = divider + 24.0;
            let detail_right = right - 24.0;
            let detail_rect = Rect::from_min_max(pos2(detail_x, top), pos2(detail_right, bottom));
            ui.scope_builder(egui::UiBuilder::new().max_rect(detail_rect), |ui| {
                ui.set_clip_rect(detail_rect);
                egui::ScrollArea::vertical().id_salt(("backend-detail", selected.as_str())).auto_shrink([false, false]).show(ui, |ui| {
                    ui.set_width(detail_rect.width());
                    open_auth |= detail(app, ui, card, detail_x, detail_right, &selected);
                });
            });
        }
    });
    app.schema.settings_backend = Some(selected);
    let scope = app.path.as_ref().map_or_else(|| app.project.name.clone(), |p| p.display().to_string());
    crate::setting::app_setting::admin_access::track(&scope, &app.project);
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
        let project_setup: Vec<&str> = crate::setting::nav::listed("").iter().filter(|(_, g)| *g == "PROJECT SETUP").map(|(i, _)| crate::setting::SECTIONS[*i].name).collect();
        assert!(project_setup.contains(&NAME));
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
        let grip = kit::icon::GRIP_VERTICAL.to_string();
        assert_eq!(texts.iter().filter(|(_, t)| *t == grip).count(), BACKENDS.len(), "every backend shows its grip");
        for name in BACKENDS {
            let title = texts.iter().find(|(_, t)| t == name).unwrap().0;
            assert!(title.left() > page + LOGO, "{name} sits beside its logo");
            let subtitle = texts.iter().find(|(r, t)| (r.left() - title.left()).abs() < 1.0 && r.top() > title.top() && r.top() < title.bottom() + 34.0 && t != name);
            assert!(subtitle.is_some(), "{name} shows its subtitle under it");
            let track = tracks.iter().find(|r| r.center().y > title.top() && r.center().y < title.bottom() + 24.0).unwrap_or_else(|| panic!("{name}"));
            assert!(track.right() < page + LIST_WIDTH + 20.0, "{name}: the switch stays in the list {track:?}");
        }
    }

    #[test]
    fn dragging_a_grip_moves_the_backend() {
        let ctx = egui::Context::default();
        let mut app = backend_app(&ctx);
        let (texts, _) = shown(&ctx, &mut app);
        let grip = kit::icon::GRIP_VERTICAL.to_string();
        let grips: Vec<Rect> = texts.iter().filter(|(_, t)| *t == grip).map(|(r, _)| *r).collect();
        assert_eq!(grips.len(), BACKENDS.len());
        let start = grips[2].center();
        let target = egui::pos2(start.x, grips[0].center().y);
        let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        frame(&ctx, &mut app, SIZE, vec![egui::Event::PointerMoved(start)]);
        frame(&ctx, &mut app, SIZE, vec![button(start, true)]);
        frame(&ctx, &mut app, SIZE, vec![egui::Event::PointerMoved(target)]);
        frame(&ctx, &mut app, SIZE, vec![button(target, false)]);
        for _ in 0..2 { frame(&ctx, &mut app, SIZE, vec![]); }
        assert_eq!(crate::setting::app_setting::backend_order::settings_order(&app.project, &app.backend_order), ["Appwrite", "Firebase", "Supabase", "SQLite"]);
    }

    #[test]
    fn clicking_a_name_opens_its_configuration_beside_the_list() {
        let ctx = egui::Context::default();
        let mut app = backend_app(&ctx);
        switch(&ctx, &mut app, "Supabase");
        let (texts, _) = shown(&ctx, &mut app);
        assert!(texts.iter().any(|(_, t)| t == "Connection"), "Supabase configuration: {texts:?}");
        assert!(texts.iter().any(|(_, t)| t == "Sign in with Supabase"), "Supabase configuration: {texts:?}");
        assert!(texts.iter().any(|(_, t)| t == "Self-hosted server"), "the manual entry stays one link away: {texts:?}");
        assert!(!texts.iter().any(|(_, t)| t == "Supabase OAuth" || t.starts_with("Enable self-hosted")), "no tabs and a single switch: {texts:?}");
        click(&ctx, &mut app, SIZE, "Appwrite");
        let (texts, _) = shown(&ctx, &mut app);
        assert!(!texts.iter().any(|(_, t)| t == "API Endpoint"), "a disabled backend shows no configuration: {texts:?}");
        assert!(!texts.iter().any(|(_, t)| t == "Sign in with Supabase"), "the previous backend is closed");
        switch(&ctx, &mut app, "Appwrite");
        let (texts, _) = shown(&ctx, &mut app);
        assert!(texts.iter().any(|(_, t)| t == "API Endpoint"), "Appwrite configuration: {texts:?}");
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
        for s in ["Connect a Firebase project", "Manual configuration"] { assert!(texts.iter().any(|(_, t)| t == s), "{s}: {texts:?}"); }
        assert!(!texts.iter().any(|(_, t)| t == "Admin access"), "admin access stays under Manual configuration: {texts:?}");
        let way = if crate::setting::project_setup::firebase::connect::client_configured() { "Sign in with Google" } else { "Use a service account key (JSON)" };
        assert!(texts.iter().any(|(_, t)| t == way), "{texts:?}");
        assert!(!texts.iter().any(|(_, t)| t.contains("wizard")), "{texts:?}");
        click(&ctx, &mut app, SIZE, "Manual configuration");
        let (texts, _) = shown(&ctx, &mut app);
        assert!(texts.iter().any(|(_, t)| t == "Admin access"), "admin access opens under Manual configuration: {texts:?}");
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
        assert!(!texts.iter().any(|(_, t)| t == "Admin access"), "OAuth screen stays uncluttered: {texts:?}");
        click(&ctx, &mut app, SIZE, "Self-hosted server");
        let (texts, _) = shown(&ctx, &mut app);
        for s in ["Secret key", "Access token"] { assert!(texts.iter().any(|(_, t)| t == s), "{s}: {texts:?}"); }
        click(&ctx, &mut app, SIZE, "Appwrite");
        let (texts, _) = shown(&ctx, &mut app);
        assert!(texts.iter().any(|(_, t)| t == "API key"), "{texts:?}");
        // Appwrite asks for its key inside the connection card, not under a separate « Admin access » block.
        assert_eq!(texts.iter().filter(|(_, t)| t == "Admin access").count(), 0);
    }

    #[test]
    fn advanced_settings_stay_out_of_settings_backend() {
        let ctx = egui::Context::default();
        let mut app = backend_app(&ctx);

        switch(&ctx, &mut app, "Firebase");
        let (texts, _) = shown(&ctx, &mut app);
        for s in ["Advanced Settings", "Remote Config", "Crashlytics", "App Check", "Performance Monitoring"] {
            assert!(!texts.iter().any(|(_, t)| t == s), "Firebase should not show {s} in Settings › Backend: {texts:?}");
        }

        switch(&ctx, &mut app, "Supabase");
        click(&ctx, &mut app, SIZE, "Self-hosted server");
        setting::supabase::URL.set(app.project.scope(), "https://demo.supabase.co");
        let (texts, _) = shown(&ctx, &mut app);
        for s in ["Auth redirect URL", "Postgres schema", "Advanced options"] {
            assert!(!texts.iter().any(|(_, t)| t == s), "Supabase should not show {s} in Settings › Backend: {texts:?}");
        }

        switch(&ctx, &mut app, "Appwrite");
        let (texts, _) = shown(&ctx, &mut app);
        for s in ["Redirect URL", "Collections", "Advanced options"] {
            assert!(!texts.iter().any(|(_, t)| t == s), "Appwrite should not show {s} in Settings › Backend: {texts:?}");
        }

        switch(&ctx, &mut app, "SQLite");
        let (texts, _) = shown(&ctx, &mut app);
        assert!(texts.iter().any(|(_, t)| t == "Database Name"), "SQLite keeps its database setup: {texts:?}");
        for s in ["Read Queries", "Update Queries"] {
            assert!(!texts.iter().any(|(_, t)| t == s), "SQLite should not show {s} in Settings › Backend: {texts:?}");
        }
    }
}
