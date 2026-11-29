use crate::setting::project_setup::firebase::export as fx;
use crate::core::model::{Project, VarType, Variable};
use crate::core::project_setting::{self as setting, firebase, Key};
use crate::setting::control::flag_switch;
use fullapp_ui::control::{self as k, icon};
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

const TYPES: [(&str, VarType); 4] = [("String", VarType::String), ("Boolean", VarType::Boolean), ("Integer", VarType::Integer), ("Double", VarType::Double)];
const HEAD: Role = Role::BuildSettingFirebaseHead;
const DOCS: &str = "https://docs.flutterflow.io/integrations/firebase/connect-to-firebase/";
const TUTORIAL: &str = "https://www.youtube.com/watch?v=FcMSWDK9hdA";
const WEB_CONFIG_HINT: &str = "const firebaseConfig = {\n  apiKey: \"…\",\n  appId: \"…\",\n  …\n};";

pub fn wizard_step(ctx: &egui::Context) -> Option<u8> { k::get::<View>(ctx, "firebase-view").wizard.map(|w| w.step) }

#[derive(Clone, Default)]
struct View {
    open: [bool; 5],
    list: Option<&'static str>,
    list_query: String,
    rc_query: String,
    add: Option<AddParameter>,
    delete: Option<String>,
    wizard: Option<Wizard>,
    disconnect: bool,
}

#[derive(Clone, Default)]
struct AddParameter { name: String, ty: Option<usize>, value: String, tried: bool, type_menu: bool }

#[derive(Clone, Default)]
struct Wizard { step: u8, name: String, package: String, theme: usize, dark: bool, web: bool, firebase: bool, project_id: String, web_config: String, message: String }

pub fn firestore_collection_issues(p: &Project) -> Vec<(u8, String)> {
    p.collections.iter().filter(|c| c.fields.is_empty()).map(|c| {
        let mut name = c.name.chars();
        let name: String = name.next().map(|f| f.to_uppercase().chain(name).collect()).unwrap_or_default();
        (2, format!("Firestore Setup — Collection \"{name}\" currently has no fields."))
    }).collect()
}

pub fn firestore_project_issues(p: &Project) -> Vec<(u8, String)> {
    let mut v = vec![];
    if p.collections.is_empty() { return v; }
    if !fx::connected(p) { v.push((2, "Firebase Setup — Project uses Firestore but Firebase config files are not uploaded.".to_string())); }
    if !crate::run::local_backend::firebase(p) { v.push((1, "Firestore Rules Setup — Firestore rules not deployed.".to_string())); }
    v
}

pub fn page(app: &mut crate::studio::FlowApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let mut v: View = k::get(&ctx, "firebase-view");
    let (tutorial, docs) = (t!("build-setting-firebase-tutorial"), t!("build-setting-firebase-docs"));
    k::titled_page(ui, "firebase", "Firebase", &t!("build-setting-firebase-subtitle"), &[(icon::PLAY, tutorial.as_str(), TUTORIAL), (icon::BOOK_OPEN, docs.as_str(), DOCS)], |ui, card, x| {
        content(app, ui, &mut v, card, x);
    });
    k::set(&ctx, "firebase-view", v);
    overlays(app, &ctx);
    k::toasts(&ctx);
}

pub fn section(app: &mut crate::studio::FlowApp, ui: &mut Ui, card: Rect, x: f32) {
    let ctx = ui.ctx().clone();
    let mut v: View = k::get(&ctx, "firebase-view");
    let origin = ui.cursor().top();
    let (tutorial, docs) = (t!("build-setting-firebase-tutorial"), t!("build-setting-firebase-docs"));
    k::titled_header(ui, "firebase-section", card.width(), x, "Firebase", &t!("build-setting-firebase-subtitle"), &[(icon::PLAY, tutorial.as_str(), TUTORIAL), (icon::BOOK_OPEN, docs.as_str(), DOCS)]);
    let on = fx::connected(&app.project);
    if let (_, Some(nv)) = k::switch_label(ui, x, origin + 101.5, Id::new("firebase-enable"), &t!("build-setting-firebase-enable"), on, 42.0) {
        if nv { v.wizard = Some(new_wizard(&app.project, 1)); } else { v.disconnect = true; }
    }
    k::goto(ui, origin + 130.0);
    if on { content(app, ui, &mut v, card, x); }
    k::set(&ctx, "firebase-view", v);
}

pub fn overlays(app: &mut crate::studio::FlowApp, ctx: &egui::Context) {
    let mut v: View = k::get(ctx, "firebase-view");
    if v.add.is_some() { add_parameter_dialog(app.project.scope(), ctx, &mut v); }
    if v.delete.is_some() { delete_dialog(app.project.scope(), ctx, &mut v); }
    if v.disconnect { disconnect_dialog(app.project.scope(), ctx, &mut v); }
    if v.wizard.is_some() { wizard(app, ctx, &mut v); }
    k::set(ctx, "firebase-view", v);
}

fn disconnect_dialog(p: &mut Project, ctx: &egui::Context, v: &mut View) {
    k::dim_alpha(ctx, "firebase-disconnect-dim", 115);
    let screen = ctx.content_rect();
    let rect = Rect::from_center_size(pos2(screen.center().x, 482.0), vec2(420.0, 150.0));
    egui::Area::new(Id::new("firebase-disconnect")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.allocate_rect(rect, Sense::click());
        ui.painter().rect(rect, 12, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormChipEdge)), StrokeKind::Inside);
        let bright = color(ui, Role::BuildSettingBright);
        let mut job = egui::text::LayoutJob::single_section(t!("build-setting-firebase-disconnect-question"), egui::TextFormat { font_id: k::semibold(14.0), color: bright, line_height: Some(21.0), ..Default::default() });
        job.wrap.max_width = 372.0;
        let galley = ui.painter().layout_job(job);
        let below = rect.top() + 24.0 + galley.size().y + 6.0;
        ui.painter().galley(pos2(rect.left() + 24.0, rect.top() + 24.0), galley, bright);
        k::paragraph(ui, pos2(rect.left() + 24.0, below), &t!("build-setting-firebase-disconnect-detail"), k::regular(k::BODY), color(ui, Role::FormTextMuted), 372.0, 18.0);
        let confirm = Rect::from_min_size(pos2(rect.right() - 120.0, rect.bottom() - 46.0), vec2(96.0, 32.0));
        let cancel = Rect::from_min_size(pos2(confirm.left() - 84.0, confirm.top()), vec2(76.0, 32.0));
        if k::secondary(ui, cancel, &t!("cancel"), "disconnect-cancel").clicked() { v.disconnect = false; }
        let response = ui.interact(confirm, ui.id().with("disconnect-confirm"), Sense::click());
        ui.painter().rect_filled(confirm, 6, color(ui, if response.hovered() { Role::BuildSettingFirebaseDeleteHover } else { Role::BuildSettingFirebaseDelete }));
        ui.painter().text(confirm.center(), Align2::CENTER_CENTER, t!("build-setting-firebase-disconnect"), k::regular(k::BODY), color(ui, Role::AccentText));
        if response.clicked() { fx::disconnect(p); v.disconnect = false; }
    });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { v.disconnect = false; }
}

fn warning(ui: &Ui, x: f32, cy: f32, s: &str) {
    k::glyph(ui, pos2(x + 7.0, cy), icon::CIRCLE_ALERT, 13.0, color(ui, Role::Warning));
    k::text_at(ui, x + 20.0, cy, s, k::regular(k::BODY), color(ui, Role::FormText));
}

fn field(ui: &mut Ui, rect: Rect, id: Id, value: &mut String, hint: &str, error: Option<&str>) -> egui::Response {
    let focused = ui.memory(|m| m.has_focus(id));
    k::field_frame(ui, rect, focused, error.is_some());
    let response = k::line_edit(ui, rect, id, value, Some(hint), (10, 10), false);
    if let Some(e) = error { k::field_message(ui, rect, 12.0, e); }
    response
}

fn setting_field<'a>(p: &mut Project, ui: &mut Ui, rect: Rect, key: &Key, error: impl Fn(&str) -> Option<&'a str>) {
    let mut value = key.get(p);
    let e = error(&value);
    let response = field(ui, rect, Id::new(("firebase-field", key.name())), &mut value, "", e);
    if response.changed() { key.set(p, value.clone()); }
    if !value.is_empty() {
        let x = Rect::from_center_size(pos2(rect.right() - 17.0, rect.center().y), vec2(20.0, 20.0));
        k::glyph(ui, x.center(), icon::X, 13.0, color(ui, Role::FormText));
        if ui.interact(x, ui.id().with(("clear", key.name())), Sense::click()).clicked() { key.set(p, ""); }
    }
}

fn section_header(ui: &mut Ui, card: Rect, x: f32, rule_y: f32, g: char, key: &str, open: &mut bool, docs: Option<&str>) -> f32 {
    let title = fullapp_i18n::tr(&crate::LOCALE, key);
    let title = title.as_str();
    k::rule_at(ui, card, rule_y);
    let chip = *open && docs.is_some();
    let cy = rule_y + if chip { 24.0 } else { 21.0 };
    ui.painter().text(pos2(x + 8.0, cy), Align2::CENTER_CENTER, g.to_string(), k::lucide_light(14.0), color(ui, Role::FormText));
    let t = k::text_at(ui, x + 24.0, cy, title, k::semibold(15.0), color(ui, Role::FormText));
    let chevron = k::glyph(ui, pos2(t.right() + 14.0, cy + 0.5), if *open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT }, 13.0, color(ui, Role::FormTextMuted));
    let hit = Rect::from_min_max(pos2(x, cy - 12.0), pos2(chevron.right() + 4.0, cy + 12.0));
    if ui.interact(hit, ui.id().with(("section", title)), Sense::click()).clicked() { *open = !*open; }
    if let (true, Some(url)) = (chip, docs) {
        let (_, clicked) = k::chip(ui, chevron.right() + 11.0, cy, icon::BOOK_OPEN, &t!("build-setting-firebase-docs"), ui.id().with(("chip", ("section-docs", title))));
        if clicked { ui.ctx().open_url(egui::OpenUrl::new_tab(url)); }
    }
    cy
}

fn content(app: &mut crate::studio::FlowApp, ui: &mut Ui, v: &mut View, card: Rect, x: f32) {
    let top = ui.cursor().min.y;
    let ctx = ui.ctx().clone();
    let width = (ui.available_width()).min(1040.0);
    let connected = fx::connected(&app.project);
    let cy = top + 35.5;
    let t = k::text_at(ui, x, cy, &t!("build-setting-firebase-create-or-connect"), k::semibold(k::BODY), color(ui, Role::FormText));
    {
        let rect = Rect::from_center_size(pos2(t.right() + 13.0, cy), vec2(16.0, 16.0));
        let response = ui.interact(rect, ui.id().with("firebase-create-info"), Sense::hover());
        k::glyph(ui, rect.center(), icon::INFO, 13.0, color(ui, Role::FormTextMuted));
        let link = color(ui, Role::Accent);
        let ink = color(ui, Role::FormText);
        let first = format!("{}\n\n{} ", t!("build-setting-firebase-create-tip-policy"), t!("build-setting-firebase-create-tip-admin"));
        let see = format!(" {} ", t!("build-setting-firebase-create-tip-see"));
        let last = format!(").\n\n{}", t!("build-setting-firebase-create-tip-legacy"));
        k::hover_tip_rich(ui, &response, &[(first.as_str(), ink), (t!("build-setting-firebase-create-tip-console").as_str(), link), (see.as_str(), ink), (t!("build-setting-firebase-create-tip-google-docs").as_str(), link), (last.as_str(), ink)], 305.0);
    }
    k::text_at(ui, x, cy + 24.0, &t!("build-setting-firebase-sign-in-help"), k::regular(k::BODY), color(ui, Role::FormTextMuted));
    let sign_in = Rect::from_min_size(pos2(x, cy + 45.0), vec2(176.0, 32.0));
    let response = ui.interact(sign_in, ui.id().with("sign-in"), Sense::click());
    k::outlined(ui, sign_in, response.hovered(), color(ui, Role::FormFieldEdge));
    google_logo(ui, pos2(sign_in.left() + 25.0, sign_in.center().y));
    k::text_at(ui, sign_in.left() + 41.0, sign_in.center().y, &t!("build-setting-firebase-sign-in"), k::regular(k::BODY), color(ui, Role::FormText));
    if response.clicked() { v.wizard = Some(new_wizard(&app.project, 2)); }
    let wy = cy + 101.0;
    let w = k::text_at(ui, x, wy, &t!("build-setting-firebase-or-wizard"), k::regular(k::BODY), color(ui, Role::FormTextMuted));
    let wand = Rect::from_center_size(pos2(w.right() + 24.5, wy), vec2(32.0, 32.0));
    let response = ui.interact(wand, ui.id().with("wizard"), Sense::click());
    k::outlined(ui, wand, response.hovered(), color(ui, Role::FormFieldEdge));
    k::glyph(ui, wand.center(), icon::WAND_SPARKLES, 14.0, color(ui, Role::FormText));
    k::hover_tip(ui, &response, &t!("build-setting-firebase-wizard-tip"));
    if response.clicked() { v.wizard = Some(new_wizard(&app.project, 1)); }
    let mut y = cy + 130.0;
    if crate::run::local_backend::firebase(&app.project) {
        let area = Rect::from_min_size(pos2(x, y - 6.0), vec2(width - 8.0, 600.0));
        let used = ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| crate::run::local_backend::settings_block(ui, app.project.scope(), false)).response.rect.height();
        y += used + 6.0;
    } else if connected {
        let id = firebase::PROJECT_ID.get(&app.project);
        let platforms: Vec<&str> = fx::options(&app.project).keys().map(|p| match p.as_str() { "android" => "Android", "ios" => "iOS", _ => "Web" }).collect();
        let platforms = platforms.join(", ");
        k::glyph(ui, pos2(x + 7.0, y + 4.0), icon::CIRCLE_CHECK, 13.0, color(ui, Role::SuccessMuted));
        let t = k::text_at(ui, x + 20.0, y + 4.0, &t!("build-setting-firebase-connected", id = id.as_str(), platforms = platforms.as_str()), k::regular(k::BODY), color(ui, Role::FormText));
        let edit = k::text_at(ui, t.right() + 12.0, y + 4.0, &t!("build-setting-firebase-configure"), k::regular(k::BODY), color(ui, Role::FormLink));
        if ui.interact(edit, ui.id().with("configure"), Sense::click()).clicked() { v.wizard = Some(new_wizard(&app.project, 2)); }
        y += 28.0;
    }

    let p = app.project.scope();
    let mut open = v.open[0];
    let hc = section_header(ui, card, x, y, icon::SETTINGS, "build-setting-firebase-advanced-settings", &mut open, None);
    v.open[0] = open;
    y = hc + 21.0;
    if open {
        k::label(ui, x, hc + 28.0, &t!("build-setting-firebase-region"), false);
        let select = Rect::from_min_size(pos2(x, hc + 42.0), vec2(280.0, 32.0));
        let region = firebase::REGION.get(p);
        let default = t!("build-setting-firebase-region-default");
        let shown = if region.is_empty() { default.clone() } else { region.clone() };
        if k::select_box(ui, select, "region", &shown).clicked() { v.list = if v.list == Some("region") { None } else { Some("region") }; v.list_query.clear(); }
        if v.list == Some("region") {
            let options: Vec<String> = std::iter::once(default.clone()).chain(fx::REGIONS.iter().map(|r| r.to_string())).collect();
            let current = options.iter().position(|o| *o == shown).unwrap_or(0);
            match k::list_popup(&ctx, Id::new("firebase-region-list"), select, &options, current, Some(&mut v.list_query)) {
                k::ListResult::Picked(i) => { firebase::REGION.set(p, if i == 0 { String::new() } else { options[i].clone() }); v.list = None; }
                k::ListResult::Closed => v.list = None,
                k::ListResult::Open => {}
            }
        }
        k::label(ui, x, select.bottom() + 24.0, &t!("build-setting-firebase-database-id"), false);
        let rect = Rect::from_min_size(pos2(x, select.bottom() + 38.0), vec2(280.0, 32.0));
        let message = t!("build-setting-firebase-database-id-error");
        setting_field(p, ui, rect, &firebase::DATABASE_ID, |s| (!fx::database_id_valid(s)).then_some(message.as_str()));
        y = rect.bottom() + if fx::database_id_valid(firebase::DATABASE_ID.str(p)) { 12.0 } else { 28.0 };
    }

    let mut open = v.open[1];
    let hc = section_header(ui, card, x, y, icon::SLIDERS, "build-setting-firebase-remote-config", &mut open, Some("https://docs.flutterflow.io/integrations/firebase/remote-config/"));
    v.open[1] = open;
    y = hc + 21.0;
    if open {
        k::text_at(ui, x, hc + 30.0, &t!("build-setting-firebase-remote-config-help"), k::regular(k::BODY), color(ui, Role::FormTextMuted));
        let sy = hc + 61.0;
        let enabled = flag_switch(p, ui, x, sy, &firebase::REMOTE_CONFIG, &t!("build-setting-firebase-enable-remote-config")).0;
        y = sy + 22.0;
        if enabled {
            let mut wy = sy;
            if !connected { wy += 27.0; warning(ui, x, wy, &t!("build-setting-firebase-connect-for-remote-config")); }
            let ny = wy + 25.0;
            k::text_at(ui, x, ny, &t!("build-setting-firebase-parameters-note"), k::regular(11.8), color(ui, Role::FormText));
            let search = Rect::from_min_size(pos2(x, ny + 22.0), vec2(width - 180.0, 46.0));
            let id = Id::new("firebase-rc-search");
            let focused = ui.memory(|m| m.has_focus(id));
            ui.painter().rect(search, 6, Color32::TRANSPARENT, Stroke::new(1.0, color(ui, if focused { Role::FormAccent } else { Role::FormFieldEdge })), StrokeKind::Inside);
            k::glyph(ui, pos2(search.left() + 19.0, search.center().y), icon::SEARCH, 18.0, color(ui, Role::FormText));
            let mut q = v.rc_query.clone();
            let ink = color(ui, Role::FormText);
            ui.put(Rect::from_min_max(pos2(search.left() + 36.0, search.top() + 2.0), pos2(search.right() - 8.0, search.bottom() - 2.0)),
                egui::TextEdit::singleline(&mut q).id(id).frame(false).vertical_align(egui::Align::Center).font(k::regular(k::BODY)).text_color(ink)
                    .hint_text(egui::RichText::new(t!("build-setting-firebase-search-parameters")).color(ink).font(k::regular(k::BODY))));
            v.rc_query = q;
            let add = Rect::from_min_size(pos2(search.right() + 25.0, search.center().y - 17.5), vec2(155.0, 35.0));
            if k::primary(ui, add, Some(icon::PLUS), &t!("build-setting-firebase-add-parameter"), true, "add-parameter").clicked() { v.add = Some(AddParameter::default()); }
            let inner_rule = search.bottom() + 14.0;
            k::rule_at(ui, card, inner_rule);
            let query = v.rc_query.trim().to_lowercase();
            if p.remote_config.is_empty() && query.is_empty() {
                let bx = Rect::from_center_size(pos2(x + width / 2.0, inner_rule + 43.0 + 109.5), vec2(370.0, 219.0));
                illustration(ui, bx);
                ui.painter().text(pos2(bx.center().x, bx.bottom() + 45.0), Align2::CENTER_CENTER, t!("build-setting-firebase-no-remote-configs"), k::semibold(24.0), color(ui, Role::FormText));
                ui.painter().text(pos2(bx.center().x, bx.bottom() + 78.0), Align2::CENTER_CENTER, t!("build-setting-firebase-create-config-above"), k::regular(k::BODY), color(ui, Role::FormText));
                y = bx.bottom() + 100.0;
            } else {
                y = parameters(p, ui, v, x, inner_rule, query.as_str());
            }
        } else if !connected {
        }
    }

    let mut open = v.open[2];
    let hc = section_header(ui, card, x, y, icon::BUG, "build-setting-firebase-crashlytics", &mut open, Some("https://docs.flutterflow.io/integrations/firebase/crashlytics/"));
    v.open[2] = open;
    y = hc + 21.0;
    if open {
        k::text_at(ui, x, hc + 30.0, &t!("build-setting-firebase-crashlytics-help"), k::regular(k::BODY), color(ui, Role::FormTextMuted));
        let sy = hc + 61.0;
        let enabled = flag_switch(p, ui, x, sy, &firebase::CRASHLYTICS, &t!("build-setting-firebase-enable-crashlytics")).0;
        y = sy + 22.0;
        if enabled && !connected { warning(ui, x, sy + 28.0, &t!("build-setting-firebase-connect-for-crashlytics")); y = sy + 49.0; }
    }

    let mut open = v.open[3];
    let hc = section_header(ui, card, x, y, icon::SHIELD_CHECK, "build-setting-firebase-app-check", &mut open, Some("https://docs.flutterflow.io/integrations/firebase/app-check/"));
    v.open[3] = open;
    y = hc + 21.0;
    if open {
        k::text_at(ui, x, hc + 30.0, &t!("build-setting-firebase-app-check-help"), k::regular(k::BODY), color(ui, Role::FormTextMuted));
        let sy = hc + 60.0;
        let enabled = flag_switch(p, ui, x, sy, &firebase::APP_CHECK, &t!("build-setting-firebase-enable-app-check")).0;
        y = sy + 22.0;
        if enabled {
            let mut fy = sy;
            if !connected { fy += 28.0; warning(ui, x, fy, &t!("build-setting-firebase-connect-for-app-check")); }
            fy += 28.0;
            let a = k::text_at(ui, x, fy, &format!("{} ", t!("build-setting-firebase-follow")), k::regular(k::BODY), color(ui, Role::FormText));
            let g = k::text_at(ui, a.right(), fy, &t!("build-setting-firebase-this-guide"), k::regular(k::BODY), color(ui, Role::BuildSettingFirebaseLink));
            k::text_at(ui, g.right(), fy, &format!(" {}", t!("build-setting-firebase-guide-rest")), k::regular(k::BODY), color(ui, Role::FormText));
            if ui.interact(g, ui.id().with("app-check-guide"), Sense::click()).clicked() { ui.ctx().open_url(egui::OpenUrl::new_tab("https://firebase.google.com/docs/app-check")); }
            let mut ly = fy + 34.0;
            let site_key_error = t!("build-setting-firebase-site-key-error");
            for (key, name, error) in [(firebase::RECAPTCHA_V3, t!("build-setting-firebase-recaptcha-v3"), true), (firebase::RECAPTCHA_ENTERPRISE, t!("build-setting-firebase-recaptcha-enterprise"), true), (firebase::APP_CHECK_DEBUG_TOKEN, t!("build-setting-firebase-debug-token"), false)] {
                k::label(ui, x, ly, &name, false);
                let rect = Rect::from_min_size(pos2(x, ly + 14.0), vec2(500.0, 32.0));
                setting_field(p, ui, rect, &key, |s| (error && !fx::site_key_valid(s)).then_some(site_key_error.as_str()));
                ly = rect.bottom() + if error && !fx::site_key_valid(key.str(p)) { 35.0 } else { 19.0 };
            }
            for (key, name, options) in [(firebase::ANDROID_PROVIDER, t!("build-setting-firebase-android-provider"), &fx::ANDROID_PROVIDERS[..]), (firebase::IOS_PROVIDER, t!("build-setting-firebase-ios-provider"), &fx::IOS_PROVIDERS[..])] {
                k::label(ui, x, ly, &name, false);
                let select = Rect::from_min_size(pos2(x, ly + 14.0), vec2(500.0, 32.0));
                let value = key.get(p);
                let list = key_name(&key);
                if k::select_box(ui, select, key.name(), &value).clicked() { v.list = if v.list == Some(list) { None } else { Some(list) }; }
                if v.list == Some(list) {
                    let opts: Vec<String> = options.iter().map(|s| s.to_string()).collect();
                    let current = opts.iter().position(|o| *o == value).unwrap_or(0);
                    match k::list_popup(&ctx, Id::new(("firebase-list", key.name())), select, &opts, current, None) {
                        k::ListResult::Picked(i) => { key.set(p, opts[i].clone()); v.list = None; }
                        k::ListResult::Closed => v.list = None,
                        k::ListResult::Open => {}
                    }
                }
                ly = select.bottom() + 19.0;
            }
            y = ly - 7.0;
        }
    }

    let mut open = v.open[4];
    let hc = section_header(ui, card, x, y, icon::GAUGE, "build-setting-firebase-performance", &mut open, Some("https://docs.flutterflow.io/integrations/firebase/performance-monitoring/"));
    v.open[4] = open;
    y = hc + 21.0;
    if open {
        k::text_at(ui, x, hc + 30.0, &t!("build-setting-firebase-performance-help"), k::regular(k::BODY), color(ui, Role::FormTextMuted));
        let sy = hc + 61.0;
        let enabled = flag_switch(p, ui, x, sy, &firebase::PERF, &t!("build-setting-firebase-enable-performance")).0;
        y = sy + 22.0;
        if enabled && !connected { warning(ui, x, sy + 27.0, &t!("build-setting-firebase-connect-for-performance")); y = sy + 48.0; }
    }
    k::rule_at(ui, card, y);
    let used = y + 20.0 - ui.cursor().min.y;
    ui.allocate_space(vec2(1.0, used.max(0.0)));
}

fn key_name(key: &Key) -> &'static str { if key.name().contains("android") { "android" } else { "ios" } }

fn google_logo(ui: &Ui, c: egui::Pos2) {
    let r = 6.3;
    let arc = |from: f32, to: f32, color: Color32| {
        let pts: Vec<egui::Pos2> = (0..=12).map(|i| { let a = (from + (to - from) * i as f32 / 12.0).to_radians(); pos2(c.x + r * a.cos(), c.y - r * a.sin()) }).collect();
        ui.painter().add(egui::Shape::line(pts, Stroke::new(2.6, color)));
    };
    arc(40.0, 150.0, color(ui, Role::BuildSettingFirebaseGoogleRed));
    arc(150.0, 210.0, color(ui, Role::BuildSettingFirebaseGoogleYellow));
    arc(210.0, 320.0, color(ui, Role::BuildSettingFirebaseGoogleGreen));
    arc(320.0, 360.0, color(ui, Role::BuildSettingFirebaseGoogleBlue));
    ui.painter().line_segment([pos2(c.x, c.y), pos2(c.x + r + 1.0, c.y)], Stroke::new(2.6, color(ui, Role::BuildSettingFirebaseGoogleBlue)));
}

fn illustration(ui: &Ui, b: Rect) {
    let p = ui.painter().with_clip_rect(b);
    p.rect_filled(b, 4, color(ui, Role::FormTrack));
    let pill = Rect::from_center_size(pos2(b.center().x, b.top() + 29.0), vec2(100.0, 37.0));
    p.rect_filled(pill, 6, color(ui, Role::BuildSettingFirebaseArtPill));
    p.text(pill.center(), Align2::CENTER_CENTER, t!("build-setting-firebase-art-test"), k::semibold(14.0), color(ui, Role::FormText));
    let line = Stroke::new(1.5, color(ui, Role::BuildSettingFirebaseArtLine));
    let split = b.top() + 66.0;
    p.circle_filled(pos2(pill.center().x, pill.bottom() + 1.0), 3.5, color(ui, Role::Accent));
    p.line_segment([pos2(pill.center().x, pill.bottom()), pos2(pill.center().x, split)], line);
    let (lx, rx) = (b.left() + 85.0, b.left() + 285.0);
    p.line_segment([pos2(lx, split), pos2(rx, split)], line);
    for px in [lx, rx] {
        p.line_segment([pos2(px, split), pos2(px, split + 14.0)], line);
        p.add(egui::Shape::convex_polygon(vec![pos2(px - 4.0, split + 12.0), pos2(px + 4.0, split + 12.0), pos2(px, split + 18.0)], color(ui, Role::ToastCheck), Stroke::NONE));
        let phone = Rect::from_min_size(pos2(px - 50.0, b.top() + 93.0), vec2(100.0, 140.0));
        p.rect(phone, 14, color(ui, Role::BuildSettingFirebaseArtPhone), Stroke::new(3.0, color(ui, Role::BuildSettingFirebaseArtPill)), StrokeKind::Inside);
        p.rect_filled(Rect::from_center_size(pos2(px, phone.top() + 6.0), vec2(46.0, 8.0)), 4, color(ui, Role::BuildSettingFirebaseArtPill));
    }
    let white = color(ui, Role::BuildSettingFirebaseArtWhite);
    let grey = color(ui, Role::BuildSettingFirebaseArtGrey);
    let accent = color(ui, Role::Accent);
    let card = color(ui, Role::BuildSettingFirebaseArtCard);
    let lilac = color(ui, Role::BuildSettingFirebaseArtLilac);
    let bar = |r: Rect, c: Color32| p.rect_filled(r, 2, c);
    let l = lx - 37.0;
    p.rect_filled(Rect::from_min_size(pos2(l - 4.0, b.top() + 114.0), vec2(82.0, 26.0)), 3, card);
    bar(Rect::from_min_size(pos2(l, b.top() + 120.0), vec2(16.0, 6.0)), white);
    bar(Rect::from_min_size(pos2(l, b.top() + 129.0), vec2(34.0, 5.0)), grey);
    bar(Rect::from_min_size(pos2(l + 46.0, b.top() + 122.0), vec2(28.0, 11.0)), accent);
    p.rect_filled(Rect::from_min_size(pos2(l - 4.0, b.top() + 144.0), vec2(82.0, 40.0)), 3, card);
    bar(Rect::from_min_size(pos2(l, b.top() + 150.0), vec2(32.0, 6.0)), white);
    bar(Rect::from_min_size(pos2(l, b.top() + 161.0), vec2(68.0, 5.0)), grey);
    bar(Rect::from_min_size(pos2(l, b.top() + 171.0), vec2(56.0, 5.0)), grey);
    let r0 = rx - 41.0;
    p.rect_filled(Rect::from_min_size(pos2(r0, b.top() + 116.0), vec2(82.0, 40.0)), 3, accent);
    bar(Rect::from_min_size(pos2(r0 + 7.0, b.top() + 122.0), vec2(32.0, 6.0)), white);
    bar(Rect::from_min_size(pos2(r0 + 7.0, b.top() + 133.0), vec2(68.0, 4.0)), lilac);
    bar(Rect::from_min_size(pos2(r0 + 7.0, b.top() + 143.0), vec2(56.0, 4.0)), lilac);
    p.rect_filled(Rect::from_min_size(pos2(r0, b.top() + 160.0), vec2(82.0, 26.0)), 3, card);
    bar(Rect::from_min_size(pos2(r0 + 7.0, b.top() + 166.0), vec2(16.0, 6.0)), white);
    bar(Rect::from_min_size(pos2(r0 + 7.0, b.top() + 175.0), vec2(34.0, 5.0)), grey);
    bar(Rect::from_min_size(pos2(r0 + 49.0, b.top() + 168.0), vec2(28.0, 11.0)), color(ui, Role::ToastCheck));
}

fn parameters(p: &mut Project, ui: &mut Ui, v: &mut View, x: f32, inner_rule: f32, query: &str) -> f32 {
    let hy = inner_rule + 37.0;
    let right = x + 1007.0;
    for (s, dx) in [(t!("build-setting-firebase-parameter-name"), 43.0), (t!("build-setting-firebase-value-type"), 309.0), (t!("build-setting-firebase-default-value"), 483.0)] {
        k::text_at(ui, x + dx, hy, &s, k::semibold(12.5), color(ui, HEAD));
    }
    ui.painter().text(pos2(right - 16.0, hy), Align2::RIGHT_CENTER, t!("build-setting-firebase-actions"), k::semibold(12.5), color(ui, HEAD));
    let mut y = hy + 25.0;
    ui.painter().hline(x + 2.0..=right, y, Stroke::new(1.0, color(ui, Role::FormFieldEdge)));
    let mut delete = None;
    let mut changes = vec![];
    for (i, var) in p.remote_config.iter().enumerate() {
        if !query.is_empty() && !var.name.to_lowercase().contains(query) { continue; }
        let cy = y + 25.5;
        k::glyph(ui, pos2(x + 15.0, cy), icon::GRIP_VERTICAL, 19.0, color(ui, HEAD));
        k::text_at(ui, x + 43.0, cy, &var.name, k::regular(k::BODY), color(ui, Role::FormText));
        let ty = TYPES.iter().find(|t| t.1 == var.ty).map(|t| t.0).unwrap_or("String");
        k::text_at(ui, x + 306.0, cy, ty, k::regular(k::BODY), color(ui, Role::FormText));
        let cell = Rect::from_min_size(pos2(x + 481.0, cy - 16.0), vec2(350.0, 32.0));
        if var.ty == VarType::Boolean {
            let mut value = var.default == "true";
            let b = Rect::from_center_size(pos2(cell.left() + 10.0, cy), vec2(16.0, 16.0));
            if ui.interact(b, ui.id().with(("rc-bool", i)), Sense::click()).clicked() { value = !value; changes.push((i, value.to_string())); }
            k::paint_checkbox(ui, b, value);
        } else {
            let mut value = var.default.clone();
            let response = field(ui, cell, Id::new(("rc-default", i, &var.name)), &mut value, "", None);
            if response.changed() { changes.push((i, fx::typed_value(var.ty, &value))); }
        }
        let bin = Rect::from_center_size(pos2(right - 29.0, cy), vec2(24.0, 24.0));
        k::glyph(ui, bin.center(), icon::TRASH, 20.0, color(ui, Role::BuildSettingFirebaseTrash));
        if ui.interact(bin, ui.id().with(("rc-delete", i)), Sense::click()).clicked() { delete = Some(var.name.clone()); }
        y += 51.0;
        ui.painter().hline(x + 2.0..=right, y, Stroke::new(1.0, color(ui, Role::FormFieldEdge)));
    }
    for (i, value) in changes { if let Some(var) = p.remote_config.get_mut(i) { var.default = value; } }
    if delete.is_some() { v.delete = delete; }
    y + 26.0
}

fn add_parameter_dialog(p: &mut Project, ctx: &egui::Context, v: &mut View) {
    let Some(mut d) = v.add.take() else { return };
    let mut close = false;
    let name_error = if !d.tried { None } else if d.name.is_empty() { Some(t!("build-setting-firebase-name-empty")) }
        else if p.remote_config.iter().any(|v| v.name == d.name) { Some(t!("build-setting-firebase-name-exists")) } else { None };
    let name_error = name_error.as_deref();
    let type_error = d.tried && d.ty.is_none();
    let h = 368.0 + if name_error.is_some() { 22.0 } else { 0.0 };
    let screen = ctx.content_rect();
    let rect = Rect::from_center_size(pos2(screen.center().x, 500.0), vec2(538.0, h));
    k::dim_alpha(ctx, "firebase-add-parameter-dim", 115);
    egui::Area::new(Id::new("firebase-add-parameter")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.allocate_rect(rect, Sense::click());
        ui.painter().rect(rect, 12, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormChipEdge)), StrokeKind::Inside);
        let x = rect.left() + 24.0;
        k::text_at(ui, x, rect.top() + 34.0, &t!("build-setting-firebase-add-parameter"), k::semibold(14.5), color(ui, Role::BuildSettingBright));
        k::text_at(ui, x, rect.top() + 66.0, &t!("build-setting-firebase-add-parameter-help"), k::regular(13.5), color(ui, Role::FormText));
        k::text_at(ui, x, rect.top() + 87.0, &t!("build-setting-firebase-add-parameter-note"), k::regular(13.5), color(ui, Role::FormText));
        let name = Rect::from_min_size(pos2(x, rect.top() + 111.0), vec2(490.0, 32.0));
        let mut n = d.name.clone();
        let response = field(ui, name, Id::new("firebase-parameter-name"), &mut n, &t!("build-setting-firebase-parameter-name"), name_error);
        if response.changed() { d.name = fx::parameter_name(&n); }
        let ty_top = name.bottom() + if name_error.is_some() { 42.0 } else { 20.0 };
        let ty = Rect::from_min_size(pos2(x, ty_top), vec2(490.0, 45.0));
        let response = ui.interact(ty, ui.id().with("data-type"), Sense::click());
        ui.painter().rect(ty, 6, Color32::TRANSPARENT, Stroke::new(1.0, color(ui, Role::FormRule)), StrokeKind::Inside);
        let shown = d.ty.map(|i| TYPES[i].0);
        let data_type = t!("build-setting-firebase-data-type");
        k::text_at(ui, x + 16.0, ty.center().y - if type_error { 5.0 } else { 0.0 }, shown.unwrap_or(data_type.as_str()), if shown.is_some() { k::semibold(13.5) } else { k::regular(13.5) }, color(ui, Role::FormText));
        if type_error { k::text_at(ui, x + 16.0, ty.center().y + 14.0, &t!("build-setting-firebase-data-type-required"), k::regular(11.5), color(ui, Role::ErrorText)); }
        ui.painter().add(egui::Shape::convex_polygon(vec![pos2(ty.right() - 34.0, ty.center().y - 7.0), pos2(ty.right() - 24.0, ty.center().y - 7.0), pos2(ty.right() - 29.0, ty.center().y - 2.0)], color(ui, Role::FormText), Stroke::NONE));
        if response.clicked() { d.type_menu = !d.type_menu; }
        let dv = Rect::from_min_size(pos2(x, ty.bottom() + 21.0), vec2(490.0, 28.0));
        match d.ty.map(|i| TYPES[i].1) {
            None => {
                ui.painter().rect(dv, 4, Color32::TRANSPARENT, Stroke::new(1.0, color(ui, Role::FormRule)), StrokeKind::Inside);
                k::text_at(ui, dv.left() + 32.0, dv.top() + 0.5, &t!("build-setting-firebase-default-value"), k::regular(8.5), color(ui, Role::FormText));
                k::glyph(ui, pos2(dv.left() + 16.0, dv.center().y + 1.0), icon::INFO, 13.0, color(ui, Role::ErrorText));
                k::text_at(ui, dv.left() + 32.0, dv.center().y + 1.0, &t!("build-setting-firebase-no-type-set"), k::regular(13.0), color(ui, Role::ErrorText));
            }
            Some(VarType::Boolean) => {
                let b = Rect::from_center_size(pos2(dv.left() + 8.0, dv.center().y + 12.0), vec2(16.0, 16.0));
                let mut value = d.value == "true";
                let hit = b.union(Rect::from_min_size(b.min, vec2(120.0, 16.0)));
                if ui.interact(hit, ui.id().with("default-bool"), Sense::click()).clicked() { value = !value; d.value = value.to_string(); }
                k::paint_checkbox(ui, b, value);
                k::text_at(ui, b.right() + 8.0, b.center().y, &t!("build-setting-firebase-default-value"), k::semibold(13.0), color(ui, Role::FormTextMuted));
            }
            Some(t) => {
                let r = Rect::from_min_size(dv.min, vec2(490.0, 28.0));
                ui.painter().rect(r, 4, color(ui, Role::BuildSettingFirebaseValueFill), Stroke::new(1.0, color(ui, Role::FormRule)), StrokeKind::Inside);
                if t != VarType::String { k::glyph(ui, pos2(r.left() + 16.0, r.center().y), icon::HASH, 13.0, color(ui, Role::FormText)); }
                let mut value = d.value.clone();
                let ink = color(ui, Role::FormText);
                let field_rect = Rect::from_min_max(pos2(r.left() + if t == VarType::String { 4.0 } else { 26.0 }, r.top()), r.max);
                let response = ui.put(field_rect, egui::TextEdit::singleline(&mut value).frame(false).vertical_align(egui::Align::Center)
                    .font(k::regular(13.5)).text_color(ink).hint_text(egui::RichText::new(t!("build-setting-firebase-default-value")).color(ink).font(k::regular(13.5))));
                if response.changed() { d.value = fx::typed_value(t, &value); }
            }
        }
        let create = Rect::from_min_size(pos2(rect.right() - 174.0, rect.bottom() - 59.0), vec2(150.0, 35.0));
        let cancel = Rect::from_min_size(pos2(create.left() - 95.0, create.top()), vec2(82.0, 35.0));
        if k::secondary(ui, cancel, &t!("cancel"), "rc-cancel").clicked() { close = true; }
        if k::primary(ui, create, None, &t!("build-setting-firebase-create-parameter"), true, "rc-create").clicked() {
            d.tried = true;
            let ok = !d.name.is_empty() && d.ty.is_some() && !p.remote_config.iter().any(|v| v.name == d.name);
            if ok {
                let t = TYPES[d.ty.unwrap_or(0)].1;
                let value = match t { VarType::Boolean => if d.value == "true" { "true".into() } else { "false".into() }, VarType::Integer | VarType::Double if d.value.is_empty() || d.value == "-" => "0".into(), _ => d.value.clone() };
                p.remote_config.push(Variable::new(&d.name, t, &value));
                close = true;
            }
        }
        if d.type_menu {
            let menu = Rect::from_min_size(pos2(ty.left(), ty.top() - 9.0), vec2(498.0, 207.0));
            let mut chosen = None;
            egui::Area::new(Id::new("firebase-type-menu")).order(egui::Order::Tooltip).fixed_pos(menu.min).show(ctx, |ui| {
                ui.allocate_rect(menu, Sense::click());
                ui.painter().rect_filled(menu, 2, color(ui, Role::BuildSettingFirebaseMenu));
                for (i, (name, _)) in TYPES.iter().enumerate() {
                    let row = Rect::from_min_size(pos2(menu.left(), menu.top() + 8.0 + 48.0 * i as f32), vec2(menu.width(), 48.0));
                    let r = ui.interact(row, ui.id().with(("type", i)), Sense::click());
                    let lit = r.hovered() || (!ui.rect_contains_pointer(menu) && d.ty.unwrap_or(0) == i);
                    if lit { ui.painter().rect_filled(row, 0, color(ui, Role::BuildSettingFirebaseMenuHover)); }
                    k::text_at(ui, row.left() + 16.0, row.center().y, name, k::semibold(13.5), color(ui, Role::BuildSettingBright));
                    if r.clicked() { chosen = Some(i); }
                }
            });
            if let Some(i) = chosen { d.ty = Some(i); d.type_menu = false; if TYPES[i].1 != VarType::Boolean { d.value = fx::typed_value(TYPES[i].1, &d.value); } else { d.value = "false".into(); } }
            else if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { d.type_menu = false; }
        }
    });
    if !close { v.add = Some(d); }
}

fn delete_dialog(p: &mut Project, ctx: &egui::Context, v: &mut View) {
    let Some(name) = v.delete.clone() else { return };
    k::dim_alpha(ctx, "firebase-delete-dim", 115);
    let screen = ctx.content_rect();
    let rect = Rect::from_center_size(pos2(screen.center().x, 482.0), vec2(400.0, 130.0));
    egui::Area::new(Id::new("firebase-delete-parameter")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.allocate_rect(rect, Sense::click());
        ui.painter().rect(rect, 12, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormChipEdge)), StrokeKind::Inside);
        let bright = color(ui, Role::BuildSettingBright);
        let mut job = egui::text::LayoutJob::single_section(t!("build-setting-firebase-delete-question", name = name.as_str()), egui::TextFormat { font_id: k::semibold(14.0), color: bright, line_height: Some(21.0), ..Default::default() });
        job.wrap.max_width = 340.0;
        let galley = ui.painter().layout_job(job);
        ui.painter().galley(pos2(rect.left() + 24.0, rect.top() + 24.0), galley, bright);
        let delete = Rect::from_min_size(pos2(rect.right() - 96.0, rect.bottom() - 46.0), vec2(72.0, 32.0));
        let cancel = Rect::from_min_size(pos2(delete.left() - 84.0, delete.top()), vec2(76.0, 32.0));
        if k::secondary(ui, cancel, &t!("cancel"), "delete-cancel").clicked() { v.delete = None; }
        let response = ui.interact(delete, ui.id().with("delete-confirm"), Sense::click());
        ui.painter().rect_filled(delete, 6, color(ui, if response.hovered() { Role::BuildSettingFirebaseDeleteHover } else { Role::BuildSettingFirebaseDelete }));
        ui.painter().text(delete.center(), Align2::CENTER_CENTER, t!("delete"), k::regular(k::BODY), color(ui, Role::AccentText));
        if response.clicked() { p.remote_config.retain(|v| v.name != name); v.delete = None; }
    });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { v.delete = None; }
}

struct ThemeCard { name: &'static str, heading: &'static str, body: &'static str, light: [u32; 4], dark: [u32; 4] }

fn themes() -> Vec<ThemeCard> {
    let mut v = vec![ThemeCard { name: "Default", heading: "Inter Tight", body: "Inter", light: [0x4B39EF, 0x39D2C0, 0xEE8B60, 0xE0E3E7], dark: [0x4B39EF, 0x39D2C0, 0xEE8B60, 0x262D34] }];
    for p in crate::editor::theme::presets::PRESETS {
        v.push(ThemeCard { name: p.name, heading: p.heading, body: p.body, light: [p.colors[0], p.colors[1], p.colors[2], p.colors[3]], dark: [p.dark[0], p.dark[1], p.dark[2], p.dark[3]] });
    }
    v
}

fn new_wizard(p: &Project, step: u8) -> Wizard {
    Wizard { step, name: p.name.clone(), package: crate::core::model::bundle_id(p), theme: 0, dark: false, web: crate::setting::platform_settings::enabled(p).contains(&"web"), firebase: true,
        project_id: firebase::PROJECT_ID.get(p), web_config: String::new(), message: String::new() }
}

fn rgb(c: u32) -> Color32 { Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8) }

fn wizard(app: &mut crate::studio::FlowApp, ctx: &egui::Context, v: &mut View) {
    let Some(mut w) = v.wizard.take() else { return };
    let screen = ctx.content_rect();
    if !fullapp_ui::backdrop::show(ctx, Id::new("firebase-wizard")) {
        v.wizard = Some(w);
        return;
    }
    let mut close = false;
    let rect = Rect::from_min_size(pos2(screen.center().x - 299.0, 128.0), vec2(598.0, 744.0));
    egui::Area::new(Id::new("firebase-wizard")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.allocate_rect(rect, Sense::click());
        ui.set_clip_rect(rect);
        ui.painter().rect(rect, 12, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::BuildSettingFirebaseWizardEdge)), StrokeKind::Inside);
        let x = rect.left() + 24.0;
        let right = rect.right() - 24.0;
        k::text_at(ui, x, rect.top() + 33.0, &if w.step == 1 { t!("build-setting-firebase-step-1") } else { t!("build-setting-firebase-step-2") }, k::regular(12.5), color(ui, Role::FormText));
        if w.step == 1 {
            k::text_at(ui, x, rect.top() + 60.0, &t!("build-setting-firebase-create-project"), k::semibold(18.0), color(ui, Role::BuildSettingBright));
            k::text_at(ui, x, rect.top() + 84.0, &t!("build-setting-firebase-create-project-help"), k::regular(k::BODY), color(ui, Role::FormText));
            for (i, (name, value)) in [(t!("build-setting-firebase-project-name"), &mut w.name), (t!("build-setting-firebase-package-name"), &mut w.package)].into_iter().enumerate() {
                let ly = rect.top() + 123.0 + 75.0 * i as f32;
                let l = k::text_at(ui, x, ly, &name, k::regular(k::BODY), color(ui, Role::FormText));
                k::text_at(ui, l.right() + 4.0, ly, "*", k::regular(k::BODY), color(ui, Role::ErrorText));
                let f = Rect::from_min_size(pos2(x, ly + 14.0), vec2(right - x, 32.0));
                let error = if value.trim().is_empty() { Some(t!("build-setting-firebase-required")) } else if i == 1 && !crate::setting::general::app_details::package_valid(value) { Some(t!("build-setting-firebase-invalid-package")) } else { None };
                field(ui, f, Id::new(("wizard-field", i)), value, "", error.as_deref());
            }
            ui.painter().hline(rect.x_range(), rect.top() + 264.0, Stroke::new(1.0, color(ui, Role::FormRule)));
            k::text_at(ui, x, rect.top() + 286.0, &t!("build-setting-firebase-select-theme"), k::semibold(k::BODY), color(ui, Role::BuildSettingBright));
            k::text_at(ui, x, rect.top() + 313.0, &t!("build-setting-firebase-select-theme-help"), k::regular(k::BODY), color(ui, Role::FormText));
            let modes = Rect::from_min_size(pos2(right - 70.0, rect.top() + 290.0), vec2(80.0, 33.0));
            ui.painter().rect(modes, 6, Color32::TRANSPARENT, Stroke::new(1.0, color(ui, Role::FormRule)), StrokeKind::Inside);
            for (i, g) in [icon::SUN, icon::MOON].into_iter().enumerate() {
                let b = Rect::from_min_size(pos2(modes.left() + 40.0 * i as f32, modes.top()), vec2(40.0, 33.0));
                if (i == 1) == w.dark { ui.painter().rect_filled(b.shrink(2.0), 5, color(ui, Role::BuildSettingFirebaseModeChip)); }
                k::glyph(ui, b.center(), g, 16.0, if (i == 1) == w.dark { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
                if ui.interact(b, ui.id().with(("mode", i)), Sense::click()).clicked() { w.dark = i == 1; }
            }
            let strip = Rect::from_min_max(pos2(x + 1.0, rect.top() + 338.0), pos2(rect.right(), rect.top() + 484.0));
            let offset_id = Id::new("wizard-theme-offset");
            let mut offset = ctx.data(|d| d.get_temp::<f32>(offset_id).unwrap_or(0.0));
            let list = themes();
            let total = list.len() as f32 * 262.0 - 13.0;
            if ui.rect_contains_pointer(strip) {
                let delta = ctx.input(|i| i.smooth_scroll_delta);
                offset = (offset - delta.x - delta.y).clamp(0.0, (total - strip.width() + 24.0).max(0.0));
            }
            ctx.data_mut(|d| d.insert_temp(offset_id, offset));
            let clip = ui.painter().with_clip_rect(strip);
            for (i, t) in list.iter().enumerate() {
                let c = Rect::from_min_size(pos2(strip.left() + i as f32 * 262.0 - offset, strip.top() + 1.0), vec2(249.0, 144.0));
                if c.right() < strip.left() || c.left() > strip.right() { continue; }
                let selected = w.theme == i;
                let bright = color(ui, Role::BuildSettingBright);
                let accent = color(ui, Role::Accent);
                let response = ui.interact(c.intersect(strip), ui.id().with(("theme", i)), Sense::click());
                if response.clicked() { w.theme = i; }
                clip.rect(c, 6, if response.hovered() && !selected { color(ui, Role::BuildSettingFirebaseCardHover) } else { Color32::TRANSPARENT },
                    Stroke::new(1.0, if selected { accent } else { color(ui, Role::FormFieldEdge) }), StrokeKind::Inside);
                clip.text(pos2(c.left() + 12.0, c.top() + 21.0), Align2::LEFT_CENTER, t.name, k::semibold(12.5), bright);
                let check = Rect::from_center_size(pos2(c.right() - 17.0, c.top() + 20.0), vec2(15.0, 15.0));
                if selected { clip.rect_filled(check, 3, accent); clip.text(check.center(), Align2::CENTER_CENTER, icon::CHECK.to_string(), k::lucide(11.0), color(ui, Role::AccentText)); }
                else { clip.rect(check, 3, Color32::TRANSPARENT, Stroke::new(1.0, color(ui, Role::FormTextMuted)), StrokeKind::Inside); }
                let heading = crate::setting::control::google_font(ctx, t.heading, 600).map(|f| egui::FontId::new(16.0, f)).unwrap_or(k::semibold(16.0));
                let body = crate::setting::control::google_font(ctx, t.body, 400).map(|f| egui::FontId::new(14.0, f)).unwrap_or(k::regular(14.0));
                clip.text(pos2(c.left() + 12.0, c.top() + 47.0), Align2::LEFT_CENTER, t.heading, heading, bright);
                clip.text(pos2(c.left() + 124.0, c.top() + 45.0), Align2::LEFT_CENTER, t.body, body, bright);
                clip.text(pos2(c.left() + 12.0, c.top() + 68.0), Align2::LEFT_CENTER, t!("build-setting-firebase-headers"), k::regular(11.0), color(ui, Role::FormTextMuted));
                clip.text(pos2(c.left() + 124.0, c.top() + 66.0), Align2::LEFT_CENTER, t!("build-setting-firebase-body-font"), k::regular(11.0), color(ui, Role::FormTextMuted));
                let colors = if w.dark { t.dark } else { t.light };
                for (j, col) in colors.iter().enumerate() {
                    let sw = Rect::from_min_size(pos2(c.left() + 13.0 + 57.0 * j as f32, c.top() + 84.0), vec2(52.0, 24.0));
                    clip.rect_filled(sw, 4, rgb(*col));
                    let accent = if j < 3 { rgb(*col).gamma_multiply(0.3) } else { color(ui, Role::BuildSettingFirebaseSwatchLight) };
                    let sw2 = sw.translate(vec2(0.0, 28.0));
                    clip.rect_filled(sw2, 4, color(ui, Role::BuildSettingFirebaseSwatchBase));
                    clip.rect_filled(sw2, 4, accent);
                }
            }
            ui.painter().hline(rect.x_range(), rect.top() + 496.0, Stroke::new(1.0, color(ui, Role::FormRule)));
            for (i, (title, text, value)) in [(t!("build-setting-firebase-enable-web"), t!("build-setting-firebase-enable-web-help"), &mut w.web),
                (t!("build-setting-firebase-set-up-firebase"), t!("build-setting-firebase-set-up-firebase-help"), &mut w.firebase)].into_iter().enumerate() {
                let ty = rect.top() + 518.0 + 90.0 * i as f32;
                k::text_at(ui, x, ty, &title, k::semibold(k::BODY), color(ui, Role::BuildSettingBright));
                k::text_block(ui, x, ty + 17.0, 490.0, &text, k::BODY, color(ui, Role::FormText), 19.0);
                let sw = Rect::from_min_size(pos2(right - 30.0, ty + 14.0), vec2(30.0, 18.0));
                if k::switch_button(ui, sw, *value, ("wizard-switch", i)).clicked() { *value = !*value; }
                if i == 0 { ui.painter().hline(rect.x_range(), ty + 68.0, Stroke::new(1.0, color(ui, Role::FormRule))); }
            }
            let next = Rect::from_min_size(pos2(right - 91.0, rect.bottom() - 56.0), vec2(91.0, 32.0));
            let skip = Rect::from_min_size(pos2(next.left() - 69.0, next.top()), vec2(60.0, 32.0));
            if k::secondary(ui, skip, &t!("build-setting-firebase-skip"), "wizard-skip").clicked() { close = true; }
            let valid = !w.name.trim().is_empty() && crate::setting::general::app_details::package_valid(&w.package);
            if k::primary(ui, next, None, &t!("build-setting-firebase-next-step"), valid, "wizard-next").clicked() {
                apply_step_one(app, &w);
                if w.firebase { w.step = 2; } else { close = true; }
            }
        } else {
            firebase_step(app, ui, &mut w, rect, x, right, &mut close);
        }
    });
    if close { fullapp_ui::backdrop::close(ctx, Id::new("firebase-wizard")); } else { v.wizard = Some(w); }
}

fn apply_step_one(app: &mut crate::studio::FlowApp, w: &Wizard) {
    let p = app.project.scope();
    p.name = w.name.trim().to_string();
    setting::app::PACKAGE_ID.set(p, w.package.trim().to_string());
    if w.theme > 0 {
        if let Some(preset) = crate::editor::theme::presets::PRESETS.get(w.theme - 1) { p.theme = crate::editor::theme::presets::apply_preset(&p.theme, preset); }
    }
    setting::platform::WEB.set(p, w.web);
}

fn firebase_step(app: &mut crate::studio::FlowApp, ui: &mut Ui, w: &mut Wizard, rect: Rect, x: f32, right: f32, close: &mut bool) {
    let p = app.project.scope();
    k::text_at(ui, x, rect.top() + 60.0, &t!("build-setting-firebase-set-up-firebase"), k::semibold(18.0), color(ui, Role::BuildSettingBright));
    k::text_block(ui, x, rect.top() + 75.0, right - x, &t!("build-setting-firebase-connect-help"), k::BODY, color(ui, Role::FormText), 19.0);
    let l = k::text_at(ui, x, rect.top() + 150.0, &t!("build-setting-firebase-project-id"), k::regular(k::BODY), color(ui, Role::FormText));
    k::text_at(ui, l.right() + 4.0, rect.top() + 150.0, "*", k::regular(k::BODY), color(ui, Role::ErrorText));
    let f = Rect::from_min_size(pos2(x, rect.top() + 164.0), vec2(right - x, 32.0));
    let error = (!w.project_id.is_empty() && !w.project_id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')).then(|| t!("build-setting-firebase-project-id-error"));
    field(ui, f, Id::new("wizard-project-id"), &mut w.project_id, "my-project-1234", error.as_deref());
    let options = fx::options(p);
    let mut y = rect.top() + 236.0;
    for (platform, title, file, ext) in [("android", "Android", "google-services.json", "json"), ("ios", "iOS", "GoogleService-Info.plist", "plist")] {
        let done = options.get(platform).is_some();
        k::text_at(ui, x, y, title, k::semibold(k::BODY), color(ui, Role::BuildSettingBright));
        let status = if done { t!("build-setting-firebase-file-read", file = file, app = options[platform].get("appId").cloned().unwrap_or_default()) } else { t!("build-setting-firebase-no-file", file = file) };
        k::text_at(ui, x + 80.0, y, &status, k::regular(k::BODY), if done { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
        let b = Rect::from_min_size(pos2(right - 150.0, y - 16.0), vec2(150.0, 32.0));
        if k::secondary(ui, b, &t!("build-setting-firebase-select-file", ext = ext), ("wizard-file", platform)).clicked() {
            if let Some(path) = crate::studio::file_dialog::FileDialog::new().add_filter(file, &[ext]).pick_file() {
                match std::fs::read_to_string(&path) {
                    Ok(text) => {
                        let parsed = if platform == "android" { fx::parse_google_services(&text, &p.package_name) } else { fx::parse_service_plist(&text) };
                        match parsed {
                            Ok(fields) => {
                                if w.project_id.is_empty() { w.project_id = fields.get("projectId").cloned().unwrap_or_default(); }
                                fx::set_options(p, platform, fields);
                                (if platform == "android" { firebase::ANDROID_JSON } else { firebase::IOS_PLIST }).set(p, text);
                                w.message.clear();
                            }
                            Err(e) => w.message = e,
                        }
                    }
                    Err(e) => w.message = e.to_string(),
                }
            }
        }
        y += 48.0;
    }
    k::text_at(ui, x, y, &t!("build-setting-firebase-web"), k::semibold(k::BODY), color(ui, Role::BuildSettingBright));
    let done = options.get("web").is_some();
    k::text_at(ui, x + 80.0, y, &if done { t!("build-setting-firebase-web-config-read") } else { t!("build-setting-firebase-paste-web-config") }, k::regular(k::BODY), if done { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
    let area = Rect::from_min_size(pos2(x, y + 18.0), vec2(right - x, 150.0));
    k::field_frame(ui, area, false, false);
    let (ink, muted) = (color(ui, Role::FormText), color(ui, Role::FormTextMuted));
    ui.put(area.shrink(8.0), egui::TextEdit::multiline(&mut w.web_config).frame(false).font(egui::FontId::monospace(12.0)).text_color(ink)
        .hint_text(egui::RichText::new(WEB_CONFIG_HINT).color(muted)));
    if !w.web_config.trim().is_empty() {
        match fx::parse_web_config(&w.web_config) {
            Ok(fields) => { if w.project_id.is_empty() { w.project_id = fields.get("projectId").cloned().unwrap_or_default(); } fx::set_options(p, "web", fields); w.web_config.clear(); w.message.clear(); }
            Err(e) => w.message = e,
        }
    }
    if !w.message.is_empty() { k::text_at(ui, x, area.bottom() + 16.0, &w.message, k::regular(fullapp_ui::control::NOTE), color(ui, Role::ErrorText)); }
    let finish = Rect::from_min_size(pos2(right - 91.0, rect.bottom() - 56.0), vec2(91.0, 32.0));
    let back = Rect::from_min_size(pos2(finish.left() - 69.0, finish.top()), vec2(60.0, 32.0));
    if k::secondary(ui, back, &t!("back"), "wizard-back").clicked() { w.step = 1; }
    let ready = !w.project_id.trim().is_empty() && error.is_none();
    if k::primary(ui, finish, None, &t!("build-setting-firebase-finish"), ready, "wizard-finish").clicked() {
        firebase::PROJECT_ID.set(p, w.project_id.trim().to_string());
        *close = true;
        k::show_toast(ui.ctx(), &t!("build-setting-firebase-connected-toast"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_config_parameters_are_saved_with_their_type_and_exported() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        firebase::REMOTE_CONFIG.set(&mut p, true);
        p.remote_config.push(Variable::new(&fx::parameter_name("mon param!"), VarType::Integer, &fx::typed_value(VarType::Integer, "ab-1.5x")));
        let back = crate::core::model::project_from_json(&crate::core::model::project_to_json(&p)).unwrap();
        assert_eq!((back.remote_config[0].name.as_str(), back.remote_config[0].ty, back.remote_config[0].default.as_str()), ("monparam", VarType::Integer, "-15"));
        let code = crate::editor::data::variable_sources::export_file(&back).text;
        assert!(code.contains("'monparam': -15") && code.contains("config.getInt('monparam')"), "{code}");
    }

    #[test]
    fn section_settings_read_back() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        let settings: &[(&Key, &str)] = &[(&firebase::REGION, "europe-west1"), (&firebase::DATABASE_ID, "my-db"), (&firebase::CRASHLYTICS, "true"), (&firebase::APP_CHECK, "true"),
            (&firebase::ANDROID_PROVIDER, "Debug"), (&firebase::IOS_PROVIDER, "Attestation"), (&firebase::PERF, "true"), (&firebase::RECAPTCHA_V3, "6LcAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA1")];
        for (k, v) in settings {
            k.set(&mut p, *v);
        }
        let back = crate::core::model::project_from_json(&crate::core::model::project_to_json(&p)).unwrap();
        let expected: &[(&Key, &str)] = &[(&firebase::REGION, "europe-west1"), (&firebase::DATABASE_ID, "my-db"), (&firebase::IOS_PROVIDER, "Attestation"), (&firebase::PERF, "true")];
        for (k, v) in expected {
            assert_eq!(k.or(&back, ""), *v);
        }
        assert!(fx::REGIONS.contains(&"europe-west1") && fx::REGIONS.len() == 23);
    }
}

#[cfg(test)]
mod wizard_tests {
    use crate::studio::*;
    use crate::gate::audit::ui_test::click;

    #[test]
    fn firebase_sign_in_opens_the_wizard_and_skip_closes_it() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        app.left = LeftTab::Settings;
        app.schema.settings_sel = crate::setting::index_of("Firebase").unwrap();
        click(&ctx, &mut app, [1600.0, 1000.0], "Sign in with Google");
        assert_eq!(crate::setting::project_setup::firebase::page::wizard_step(&ctx), Some(2));
        click(&ctx, &mut app, [1600.0, 1000.0], "Back");
        assert_eq!(crate::setting::project_setup::firebase::page::wizard_step(&ctx), Some(1));
        click(&ctx, &mut app, [1600.0, 1000.0], "Skip");
        assert_eq!(crate::setting::project_setup::firebase::page::wizard_step(&ctx), None);
    }
}
