use crate::setting::project_setup::firebase::export as fx;
use crate::setting::project_setup::firebase::connect as gc;
use crate::setting::app_setting::admin_access::{self, Slot};
use crate::core::model::{Project, VarType, Variable};
use crate::core::project_setting::{firebase, Key};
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

#[derive(Clone, Default)]
struct View {
    open: [bool; 5],
    list: Option<&'static str>,
    list_query: String,
    rc_query: String,
    add: Option<AddParameter>,
    delete: Option<String>,
    disconnect: bool,
    disconnect_off: bool,
    manual: bool,
    web_config: String,
    message: String,
    login: Option<gc::Job<gc::Session>>,
    session: Option<gc::Session>,
    projects: Option<gc::Job<Vec<gc::FirebaseProject>>>,
    project_list: Vec<gc::FirebaseProject>,
    project_query: String,
    choosing: bool,
    creating: bool,
    new_name: String,
    create: Option<gc::Job<gc::FirebaseProject>>,
    configuring: Option<gc::Job<(gc::Fetched, gc::Session)>>,
    busy: String,
    google_notice: String,
    google_error: bool,
}

#[derive(Clone, Default)]
struct AddParameter { name: String, ty: Option<usize>, value: String, tried: bool, type_menu: bool }

pub fn firestore_collection_issues(p: &Project) -> Vec<(u8, String)> {
    p.collections.iter().filter(|c| c.fields.is_empty()).map(|c| {
        let mut name = c.name.chars();
        let name: String = name.next().map(|f| f.to_uppercase().chain(name).collect()).unwrap_or_default();
        (2, format!("Firestore Setup — Collection \"{name}\" currently has no fields."))
    }).collect()
}

pub fn firestore_project_issues(p: &Project) -> Vec<(u8, String)> {
    let mut v = vec![];
    if firebase::ENABLED.on(p) && !fx::connected(p) {
        v.push((2, "Firebase Setup — Firebase is on but no Firebase project is connected: sign in with Google in Settings › Backend › Firebase.".to_string()));
    }
    let queries = crate::editor::property::inspector_export::uses_firestore(p);
    if p.collections.is_empty() && !queries { return v; }
    if !fx::ready(p) && fx::connected(p) { v.push((2, "Firebase Setup — Project uses Firestore but Firebase is turned off in Settings › Backend › Firebase.".to_string())); }
    if !fx::connected(p) && !firebase::ENABLED.on(p) { v.push((2, "Firebase Setup — Project uses Firestore but Firebase config files are not uploaded.".to_string())); }
    if p.collections.is_empty() { return v; }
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

pub fn body(app: &mut crate::studio::FlowApp, ui: &mut Ui, _card: Rect, x: f32) {
    let ctx = ui.ctx().clone();
    let mut v: View = k::get(&ctx, "firebase-view");
    let top = ui.cursor().min.y;
    let width = ui.available_width().min(1040.0);
    let right = x + (width - 8.0).min(760.0);
    let y = connection_only(app, ui, &mut v, x, right, top);
    let link = k::text_at(ui, x, y + 10.0, &t!("build-setting-firebase-open-backend"), k::regular(k::BODY), color(ui, Role::FormLink));
    let hit = ui.interact(link.expand(3.0), Id::new("firebase-open-backend"), Sense::click());
    if hit.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    k::goto(ui, link.bottom() + 20.0);
    k::set(&ctx, "firebase-view", v);
    if hit.clicked() {
        crate::editor::data::backend::open(app, &ctx, crate::setting::integration::admin::Kind::Firebase, crate::setting::integration::admin::Section::Settings);
    }
}

pub fn advanced_sections(app: &mut crate::studio::FlowApp, ui: &mut Ui, card: Rect, x: f32) {
    let ctx = ui.ctx().clone();
    let mut v: View = k::get(&ctx, "firebase-view");
    let y = ui.cursor().min.y;
    advanced_sections_in(app, ui, &mut v, card, x, y);
    k::set(&ctx, "firebase-view", v);
}

pub fn switch_to(app: &mut crate::studio::FlowApp, ctx: &egui::Context, on: bool) {
    let p = app.project.scope();
    if on || !fx::connected(p) {
        firebase::ENABLED.set(p, on);
        if !on {
            crate::core::project_setting::local::FIREBASE.clear(p);
            crate::core::project_setting::local::FIREBASE_REFS.clear(p);
        }
        return;
    }
    let mut v: View = k::get(ctx, "firebase-view");
    v.disconnect = true;
    v.disconnect_off = true;
    k::set(ctx, "firebase-view", v);
}

pub fn overlays(app: &mut crate::studio::FlowApp, ctx: &egui::Context) {
    let mut v: View = k::get(ctx, "firebase-view");
    poll_google(app, ctx, &mut v);
    if v.add.is_some() { add_parameter_dialog(app.project.scope(), ctx, &mut v); }
    if v.delete.is_some() { delete_dialog(app.project.scope(), ctx, &mut v); }
    if v.disconnect { disconnect_dialog(app.project.scope(), ctx, &mut v); }
    if v.choosing { choose_project_dialog(app, ctx, &mut v); }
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
        if response.clicked() {
            admin_access::clear(p, Slot::FirebaseGoogle);
            fx::disconnect(p);
            if v.disconnect_off { firebase::ENABLED.set(p, false); }
            v.disconnect = false;
            v.google_notice.clear();
            v.google_error = false;
        }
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

/// Le texte traduit d'une erreur de la connexion.
fn said(e: &gc::Failure) -> String { admin_access::failure_text(e) }

fn waiting(v: &View) -> bool {
    v.login.is_some() || v.projects.is_some() || v.configuring.is_some() || v.create.is_some()
}

fn poll_google(app: &mut crate::studio::FlowApp, ctx: &egui::Context, v: &mut View) {
    if let Some(job) = v.login.clone() {
        if let Some(result) = job.poll() {
            v.login = None;
            v.busy.clear();
            match result {
                Ok(session) => {
                    v.session = Some(session.clone());
                    v.project_query.clear();
                    v.project_list.clear();
                    v.creating = false;
                    v.new_name.clear();
                    v.busy = t!("build-setting-firebase-connect-busy");
                    v.projects = Some(gc::Job::spawn(move || session.projects()));
                    v.choosing = true;
                }
                Err(error) => fail(ctx, v, said(&error)),
            }
        }
    }
    if let Some(job) = v.projects.clone() {
        if let Some(result) = job.poll() {
            v.projects = None;
            v.busy.clear();
            match result {
                Ok(projects) => v.project_list = projects,
                Err(error) => { v.choosing = false; fail(ctx, v, said(&error)); }
            }
        }
    }
    if let Some(job) = v.create.clone() {
        if let Some(result) = job.poll() {
            v.create = None;
            v.busy.clear();
            match result {
                Ok(project) => {
                    v.creating = false;
                    v.new_name.clear();
                    v.project_list.push(project.clone());
                    start_configuration(app, ctx, v, &project.id);
                }
                Err(error) => fail(ctx, v, said(&error)),
            }
        }
    }
    if let Some(job) = v.configuring.clone() {
        if let Some(result) = job.poll() {
            v.configuring = None;
            v.busy.clear();
            match result {
                Ok((fetched, session)) => {
                    let p = app.project.scope();
                    admin_access::clear(p, Slot::FirebaseGoogle);
                    gc::apply(p, &fetched);
                    if let Some(keep) = session.keep() {
                        if let Err(error) = admin_access::store(p, Slot::FirebaseGoogle, &keep) { v.message = error; }
                    }
                    v.session = None;
                    v.google_error = false;
                    v.google_notice = if fetched.missing.is_empty() { String::new() } else {
                        let missing: Vec<String> = fetched.missing.iter().map(|(platform, e)| t!("build-setting-firebase-connect-partial-item", platform = platform.as_str(), error = said(e))).collect();
                        t!("build-setting-firebase-connect-partial", platforms = missing.join(" · "))
                    };
                    k::show_toast(ctx, &t!("build-setting-firebase-connected-toast"));
                }
                Err(error) => fail(ctx, v, t!("build-setting-firebase-connect-failed", error = said(&error))),
            }
        }
    }
    if waiting(v) {
        ctx.request_repaint_after(std::time::Duration::from_millis(120));
    }
}

fn fail(ctx: &egui::Context, v: &mut View, message: String) {
    v.google_error = true;
    v.google_notice = message.clone();
    k::show_toast_kind(ctx, &message, true);
}

fn begin(v: &mut View) {
    v.google_notice.clear();
    v.google_error = false;
    v.message.clear();
}

/// « Se connecter avec Google » : le navigateur s'ouvre sur la page de Google.
fn start_google_connect(ctx: &egui::Context, v: &mut View) {
    begin(v);
    let Some(client) = gc::Client::configured() else {
        fail(ctx, v, t!("build-setting-firebase-connect-missing"));
        return;
    };
    match gc::start_oauth(&client, &t!("build-setting-firebase-oauth-done"), &t!("build-setting-firebase-oauth-failed")) {
        Ok((job, url)) => {
            v.login = Some(job);
            v.busy = t!("build-setting-firebase-connect-browser");
            ctx.open_url(egui::OpenUrl::new_tab(url));
            ctx.request_repaint();
        }
        Err(error) => fail(ctx, v, said(&error)),
    }
}

/// « Changer de projet » : la connexion Google gardée liste les projets sans
/// repasser par le navigateur ; sinon le compte de service, sinon Google.
fn change_project(app: &crate::studio::FlowApp, ctx: &egui::Context, v: &mut View) {
    begin(v);
    let client = gc::Client::configured();
    if let (Some((refresh, email)), Some(client)) = (admin_access::google(&app.project), client.clone()) {
        v.busy = t!("build-setting-firebase-connect-busy");
        v.login = Some(gc::Job::spawn(move || client.refresh(&refresh).map(|s| s.with_email(&email))));
        ctx.request_repaint();
        return;
    }
    if client.is_none() {
        if let Some(text) = admin_access::load(&app.project, Slot::FirebaseServiceAccount) {
            v.busy = t!("build-setting-firebase-connect-busy");
            v.login = Some(gc::Job::spawn(move || gc::Session::from_service_account(&text)));
            ctx.request_repaint();
            return;
        }
    }
    start_google_connect(ctx, v);
}

/// Sans client OAuth : un compte de service (JSON) donne l'ID du projet et
/// les mêmes appels ; la liste des projets s'ouvre ensuite.
fn use_service_account(app: &mut crate::studio::FlowApp, ctx: &egui::Context, v: &mut View) {
    begin(v);
    let Some(path) = crate::studio::file_dialog::FileDialog::new().add_filter("JSON", &["json"]).pick_file() else { return };
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) => { fail(ctx, v, e.to_string()); return; }
    };
    if let Err(error) = admin_access::store_service_account(app.project.scope(), &text) {
        fail(ctx, v, error);
        return;
    }
    v.busy = t!("build-setting-firebase-connect-busy");
    v.login = Some(gc::Job::spawn(move || gc::Session::from_service_account(&text)));
    ctx.request_repaint();
}

fn start_configuration(app: &crate::studio::FlowApp, ctx: &egui::Context, v: &mut View, project: &str) {
    let Some(session) = v.session.clone() else {
        fail(ctx, v, t!("build-setting-firebase-connect-missing"));
        return;
    };
    let project_data = app.project.clone();
    let project_id = project.to_string();
    v.configuring = Some(gc::Job::spawn(move || session.fetch(&project_data, &project_id).map(|f| (f, session))));
    v.choosing = false;
    v.google_error = false;
    v.busy = t!("build-setting-firebase-connect-configuring", project = project);
    ctx.request_repaint();
}

fn start_create(ctx: &egui::Context, v: &mut View) {
    let Some(session) = v.session.clone() else { return };
    let name = v.new_name.trim().to_string();
    if name.is_empty() { return; }
    v.busy = t!("build-setting-firebase-creating", name = name.as_str());
    v.create = Some(gc::Job::spawn(move || session.create_project(&name)));
    ctx.request_repaint();
}

/// Un projet relié par l'utilisateur (pas le backend local de FullApp).
fn own_project(p: &Project) -> bool { fx::connected(p) && !crate::run::local_backend::firebase(p) }

fn google_connect(app: &mut crate::studio::FlowApp, ui: &mut Ui, v: &mut View, x: f32, right: f32, top: f32) -> f32 {
    let width = (right - x).min(760.0);
    let ctx = ui.ctx().clone();
    let mut y = top + 8.0;
    if own_project(&app.project) {
        let p = &app.project;
        let id = firebase::PROJECT_ID.or(p, "");
        let name = firebase::PROJECT_NAME.or(p, "");
        let name = if name.trim().is_empty() { id.clone() } else { name };
        k::glyph(ui, pos2(x + 7.0, y), icon::CIRCLE_CHECK, 14.0, color(ui, Role::SuccessMuted));
        k::text_at(ui, x + 22.0, y, &t!("build-setting-firebase-connected-to", name = name.as_str()), k::semibold(15.0), color(ui, Role::FormText));
        y += 24.0;
        let platforms: Vec<String> = fx::options(p).keys().map(|p| match p.as_str() { "android" => "Android".into(), "ios" => "iOS".into(), "web" => "Web".into(), other => other.to_string() }).collect();
        k::text_at(ui, x, y, &t!("build-setting-firebase-connected-detail", id = id.as_str(), platforms = platforms.join(", ")), k::regular(k::NOTE), color(ui, Role::FormTextMuted));
        y += 20.0;
        let bucket = fx::storage_bucket(p);
        if !bucket.is_empty() {
            k::text_at(ui, x, y, &t!("build-setting-firebase-connected-storage", bucket = bucket.as_str()), k::regular(k::NOTE), color(ui, Role::FormTextMuted));
            y += 20.0;
        }
        if let Some((_, email)) = admin_access::google(p).filter(|(_, e)| !e.is_empty()) {
            k::text_at(ui, x, y, &t!("build-setting-firebase-connected-account", email = email.as_str()), k::regular(k::NOTE), color(ui, Role::FormTextMuted));
            y += 20.0;
        }
        y += 8.0;
        let change = Rect::from_min_size(pos2(x, y), vec2(150.0, 32.0));
        if k::secondary(ui, change, &t!("build-setting-firebase-change-project"), "firebase-change-project").clicked() && !waiting(v) {
            change_project(app, &ctx, v);
        }
        let off = Rect::from_min_size(pos2(change.right() + 10.0, y), vec2(120.0, 32.0));
        if k::secondary(ui, off, &t!("build-setting-firebase-disconnect"), "firebase-disconnect-button").clicked() {
            v.disconnect = true;
            v.disconnect_off = false;
        }
        y += 44.0;
    } else {
        k::text_at(ui, x, y, &t!("build-setting-firebase-connect-title"), k::semibold(15.0), color(ui, Role::FormText));
        y += 14.0;
        let help = if crate::run::local_backend::firebase(&app.project) { t!("build-setting-firebase-connect-local") } else { t!("build-setting-firebase-sign-in-help") };
        let h = k::paragraph_height(ui, &help, k::regular(k::BODY), width, 18.0);
        k::paragraph(ui, pos2(x, y), &help, k::regular(k::BODY), color(ui, Role::FormTextMuted), width, 18.0);
        y += h + 12.0;
        if gc::client_configured() {
            let button = Rect::from_min_size(pos2(x, y), vec2(232.0, 36.0));
            if k::primary(ui, button, Some(icon::LINK), &t!("build-setting-firebase-sign-in"), !waiting(v), "firebase-google-connect").clicked() {
                start_google_connect(&ctx, v);
            }
            y += 48.0;
        } else {
            y += warning_block(ui, x, y, width, &t!("build-setting-firebase-connect-missing"));
            let button = Rect::from_min_size(pos2(x, y), vec2(260.0, 32.0));
            if k::secondary(ui, button, &t!("build-setting-firebase-use-service-account"), "firebase-service-account").clicked() && !waiting(v) {
                use_service_account(app, &ctx, v);
            }
            y += 44.0;
        }
    }
    if !v.busy.is_empty() {
        k::text_at(ui, x, y, &v.busy, k::regular(k::NOTE), color(ui, Role::FormTextMuted));
        y += 22.0;
    }
    if !v.google_notice.is_empty() {
        let notice = v.google_notice.clone();
        let height = k::paragraph_height(ui, &notice, k::regular(k::NOTE), width, 17.0);
        k::paragraph(ui, pos2(x, y), &notice, k::regular(k::NOTE), color(ui, if v.google_error { Role::ErrorText } else { Role::FormTextMuted }), width, 17.0);
        y += height + 6.0;
    }
    let link = k::text_at(ui, x, y + 6.0, &t!("build-setting-firebase-manual"), k::regular(k::NOTE), color(ui, Role::FormLink));
    let chevron = k::glyph(ui, pos2(link.right() + 9.0, link.center().y + 0.5), if v.manual { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT }, 11.0, color(ui, Role::FormLink));
    let hit = ui.interact(link.union(chevron).expand(3.0), Id::new("firebase-manual-toggle"), Sense::click());
    if hit.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if hit.clicked() { v.manual = !v.manual; }
    y + 28.0
}

fn warning_block(ui: &Ui, x: f32, y: f32, width: f32, text: &str) -> f32 {
    let font = k::regular(k::NOTE);
    let (line, pad, icon_w) = (17.0, 11.0, 28.0);
    let inner = (width - icon_w - pad).max(120.0);
    let height = k::paragraph_height(ui, text, font.clone(), inner, line) + 2.0 * pad;
    let rect = Rect::from_min_size(pos2(x, y), vec2(width, height));
    ui.painter().rect(rect, 6, color(ui, Role::WarningFill), Stroke::new(1.0, color(ui, Role::WarningEdge)), StrokeKind::Inside);
    k::glyph(ui, pos2(x + 15.0, y + pad + 7.0), icon::TRIANGLE_ALERT, 14.0, color(ui, Role::WarningText));
    k::paragraph(ui, pos2(x + icon_w, y + pad), text, font, color(ui, Role::WarningText), inner, line);
    height + 8.0
}

fn choose_project_dialog(app: &mut crate::studio::FlowApp, ctx: &egui::Context, v: &mut View) {
    if !v.choosing { return; }
    k::dim_alpha(ctx, "firebase-google-dim", 115);
    let rect = Rect::from_center_size(ctx.content_rect().center(), vec2(520.0, 470.0));
    let mut close = false;
    let mut chosen: Option<String> = None;
    let mut create = false;
    let busy = waiting(v);
    egui::Area::new(Id::new("firebase-google-projects")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.allocate_rect(rect, Sense::click());
        ui.painter().rect(rect, 12, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormChipEdge)), StrokeKind::Inside);
        let x = rect.left() + 24.0;
        let right = rect.right() - 24.0;
        k::text_at(ui, x, rect.top() + 30.0, &t!("build-setting-firebase-choose-project"), k::semibold(15.0), color(ui, Role::BuildSettingBright));
        if let Some(email) = v.session.as_ref().map(|s| s.email().to_string()).filter(|e| !e.is_empty()) {
            let shown = t!("build-setting-firebase-connected-account", email = email.as_str());
            ui.painter().text(pos2(right, rect.top() + 30.0), Align2::RIGHT_CENTER, shown, k::regular(k::NOTE), color(ui, Role::FormTextMuted));
        }
        let search = Rect::from_min_size(pos2(x, rect.top() + 50.0), vec2(right - x, 34.0));
        k::field_frame(ui, search, ui.memory(|m| m.has_focus(Id::new("firebase-project-search"))), false);
        k::line_edit(ui, search, Id::new("firebase-project-search"), &mut v.project_query, Some(&t!("build-setting-firebase-search-project")), (10, 10), false);
        let bottom = if v.creating { rect.bottom() - 104.0 } else { rect.bottom() - 58.0 };
        let list = Rect::from_min_max(pos2(x, search.bottom() + 12.0), pos2(right, bottom));
        ui.painter().rect(list, 6, Color32::TRANSPARENT, Stroke::new(1.0, color(ui, Role::FormFieldEdge)), StrokeKind::Inside);
        let query = v.project_query.trim().to_lowercase();
        let projects: Vec<gc::FirebaseProject> = v.project_list.iter().filter(|p| query.is_empty() || p.name.to_lowercase().contains(&query) || p.id.to_lowercase().contains(&query)).cloned().collect();
        if v.projects.is_some() || v.create.is_some() {
            k::text_at(ui, list.left() + 14.0, list.top() + 22.0, &v.busy, k::regular(k::BODY), color(ui, Role::FormTextMuted));
        } else if projects.is_empty() {
            k::text_at(ui, list.left() + 14.0, list.top() + 22.0, &t!("build-setting-firebase-connect-no-project"), k::regular(k::BODY), color(ui, Role::FormTextMuted));
        } else {
            let inner = list.shrink2(vec2(4.0, 4.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::top_down(egui::Align::Min)), |ui| {
                ui.set_width(inner.width());
                egui::ScrollArea::vertical().id_salt("firebase-project-list").auto_shrink([false, false]).show(ui, |ui| {
                    for project in &projects {
                        let (row, hit) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
                        if hit.hovered() { ui.painter().rect_filled(row, 5, color(ui, Role::FormHover)); }
                        k::text_at(ui, row.left() + 12.0, row.center().y, &project.name, k::regular(k::BODY), color(ui, Role::FormText));
                        ui.painter().text(pos2(row.right() - 12.0, row.center().y), Align2::RIGHT_CENTER, &project.id, k::regular(k::NOTE), color(ui, Role::FormTextMuted));
                        if hit.clicked() && !busy { chosen = Some(project.id.clone()); }
                    }
                });
            });
        }
        if v.creating {
            let label_y = list.bottom() + 20.0;
            k::label(ui, x, label_y, &t!("build-setting-firebase-new-project-name"), true);
            let field = Rect::from_min_size(pos2(x, label_y + 12.0), vec2(right - x - 110.0, 32.0));
            let id = Id::new("firebase-new-project-name");
            k::field_frame(ui, field, ui.memory(|m| m.has_focus(id)), false);
            let response = k::line_edit(ui, field, id, &mut v.new_name, Some("My App"), (10, 10), false);
            let go = Rect::from_min_size(pos2(field.right() + 10.0, field.top()), vec2(100.0, 32.0));
            let ready = v.new_name.trim().len() >= 4 && !busy;
            if k::primary(ui, go, None, &t!("build-setting-firebase-create"), ready, "firebase-create-project").clicked() && ready { create = true; }
            if ready && response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { create = true; }
        }
        let cancel = Rect::from_min_size(pos2(right - 84.0, rect.bottom() - 46.0), vec2(84.0, 32.0));
        if k::secondary(ui, cancel, &t!("cancel"), "firebase-google-cancel").clicked() { close = true; }
        if !v.creating && v.session.as_ref().is_some_and(|s| s.refresh_token().is_some()) {
            let new = Rect::from_min_size(pos2(x, rect.bottom() - 46.0), vec2(150.0, 32.0));
            if k::secondary(ui, new, &t!("build-setting-firebase-new-project"), "firebase-new-project").clicked() && !busy { v.creating = true; }
        }
    });
    if create { start_create(ctx, v); }
    if let Some(project) = chosen { start_configuration(app, ctx, v, &project); }
    if close || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        v.choosing = false;
        v.creating = false;
        if v.configuring.is_none() && v.create.is_none() { v.session = None; v.busy.clear(); v.projects = None; }
    }
}

fn connection(app: &mut crate::studio::FlowApp, ui: &mut Ui, v: &mut View, x: f32, right: f32, top: f32) -> f32 {
    let p = app.project.scope();
    k::label(ui, x, top + 8.0, &t!("build-setting-firebase-project-id"), true);
    let rect = Rect::from_min_size(pos2(x, top + 22.0), vec2(280.0, 32.0));
    let message = t!("build-setting-firebase-project-id-error");
    setting_field(p, ui, rect, &firebase::PROJECT_ID, |s| (!s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')).then_some(message.as_str()));
    let options = fx::options(p);
    let mut y = rect.bottom() + 34.0;
    for (platform, title, file, ext) in [("android", "Android", "google-services.json", "json"), ("ios", "iOS", "GoogleService-Info.plist", "plist")] {
        let done = options.get(platform).is_some();
        k::text_at(ui, x, y, title, k::semibold(k::BODY), color(ui, Role::BuildSettingBright));
        let status = if done { t!("build-setting-firebase-file-read", file = file, app = options[platform].get("appId").cloned().unwrap_or_default()) } else { t!("build-setting-firebase-no-file", file = file) };
        k::text_at(ui, x + 80.0, y, &status, k::regular(k::BODY), if done { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
        let b = Rect::from_min_size(pos2(right - 150.0, y - 16.0), vec2(150.0, 32.0));
        if k::secondary(ui, b, &t!("build-setting-firebase-select-file", ext = ext), ("firebase-file", platform)).clicked() {
            if let Some(path) = crate::studio::file_dialog::FileDialog::new().add_filter(file, &[ext]).pick_file() {
                match std::fs::read_to_string(&path) {
                    Ok(text) => {
                        let parsed = if platform == "android" { fx::parse_google_services(&text, &p.package_name) } else { fx::parse_service_plist(&text) };
                        match parsed {
                            Ok(fields) => {
                                if firebase::PROJECT_ID.is_blank(p) { firebase::PROJECT_ID.set(p, fields.get("projectId").cloned().unwrap_or_default()); }
                                fx::set_options(p, platform, fields);
                                (if platform == "android" { firebase::ANDROID_JSON } else { firebase::IOS_PLIST }).set(p, text);
                                v.message.clear();
                            }
                            Err(e) => v.message = e,
                        }
                    }
                    Err(e) => v.message = e.to_string(),
                }
            }
        }
        y += 48.0;
    }
    k::text_at(ui, x, y, &t!("build-setting-firebase-web"), k::semibold(k::BODY), color(ui, Role::BuildSettingBright));
    let done = options.get("web").is_some();
    k::text_at(ui, x + 80.0, y, &if done { t!("build-setting-firebase-web-config-read") } else { t!("build-setting-firebase-paste-web-config") }, k::regular(k::BODY), if done { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
    let area = Rect::from_min_size(pos2(x, y + 18.0), vec2(right - x, 110.0));
    k::field_frame(ui, area, false, false);
    let (ink, muted) = (color(ui, Role::FormText), color(ui, Role::FormTextMuted));
    ui.put(area.shrink(8.0), egui::TextEdit::multiline(&mut v.web_config).id(Id::new("firebase-web-config")).frame(false).font(egui::FontId::monospace(12.0)).text_color(ink)
        .hint_text(egui::RichText::new(WEB_CONFIG_HINT).color(muted)));
    if !v.web_config.trim().is_empty() && v.web_config.trim_end().ends_with('}') {
        match fx::parse_web_config(&v.web_config) {
            Ok(fields) => {
                if firebase::PROJECT_ID.is_blank(p) { firebase::PROJECT_ID.set(p, fields.get("projectId").cloned().unwrap_or_default()); }
                fx::set_options(p, "web", fields);
                v.web_config.clear();
                v.message.clear();
            }
            Err(e) => v.message = e,
        }
    }
    let mut y = area.bottom() + 16.0;
    if !v.message.is_empty() { k::text_at(ui, x, y, &v.message, k::regular(fullapp_ui::control::NOTE), color(ui, Role::ErrorText)); y += 22.0; }
    y + 8.0
}

fn connection_only(app: &mut crate::studio::FlowApp, ui: &mut Ui, v: &mut View, x: f32, right: f32, top: f32) -> f32 {
    let ctx = ui.ctx().clone();
    poll_google(app, &ctx, v);
    let width = ui.available_width().min(1040.0);
    let mut y = google_connect(app, ui, v, x, right, top);
    if v.manual {
        y = connection(app, ui, v, x, right, y);
        k::goto(ui, y);
        crate::setting::app_setting::admin_access::block(ui, app.project.scope(), x, right - x, crate::setting::integration::admin::Kind::Firebase);
        y = ui.cursor().top() + 18.0;
    }
    if crate::run::local_backend::firebase(&app.project) {
        let area = Rect::from_min_size(pos2(x, y), vec2(width - 8.0, 600.0));
        let used = ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| crate::run::local_backend::settings_block(ui, app.project.scope(), false)).response.rect.height();
        y += used + 12.0;
    }
    k::goto(ui, y);
    y
}

fn content(app: &mut crate::studio::FlowApp, ui: &mut Ui, v: &mut View, card: Rect, x: f32) {
    let top = ui.cursor().min.y;
    let width = ui.available_width().min(1040.0);
    let right = x + (width - 8.0).min(760.0);
    let y = connection_only(app, ui, v, x, right, top);
    advanced_sections_in(app, ui, v, card, x, y);
}

fn advanced_sections_in(app: &mut crate::studio::FlowApp, ui: &mut Ui, v: &mut View, card: Rect, x: f32, mut y: f32) {
    let ctx = ui.ctx().clone();
    let width = ui.available_width().min(1040.0);
    let connected = fx::ready(&app.project);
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
            let search = Rect::from_min_size(pos2(x, ny + 18.0), vec2(width - 180.0, 34.0));
            let id = Id::new("firebase-rc-search");
            let focused = ui.memory(|m| m.has_focus(id));
            ui.painter().rect(search, 6, Color32::TRANSPARENT, Stroke::new(1.0, color(ui, if focused { Role::FormAccent } else { Role::FormFieldEdge })), StrokeKind::Inside);
            k::glyph(ui, pos2(search.left() + 16.0, search.center().y), icon::SEARCH, 14.0, color(ui, Role::FormText));
            let mut q = v.rc_query.clone();
            let ink = color(ui, Role::FormText);
            ui.put(Rect::from_min_max(pos2(search.left() + 32.0, search.top() + 2.0), pos2(search.right() - 8.0, search.bottom() - 2.0)),
                egui::TextEdit::singleline(&mut q).id(id).frame(false).vertical_align(egui::Align::Center).font(k::regular(k::BODY)).text_color(ink)
                    .hint_text(egui::RichText::new(t!("build-setting-firebase-search-parameters")).color(ink).font(k::regular(k::BODY))));
            v.rc_query = q;
            let add = Rect::from_min_size(pos2(search.right() + 25.0, search.center().y - 16.0), vec2(155.0, 32.0));
            if k::primary(ui, add, Some(icon::PLUS), &t!("build-setting-firebase-add-parameter"), true, "add-parameter").clicked() { v.add = Some(AddParameter::default()); }
            let inner_rule = search.bottom() + 14.0;
            k::rule_at(ui, card, inner_rule);
            let query = v.rc_query.trim().to_lowercase();
            if p.remote_config.is_empty() && query.is_empty() {
                let bx = Rect::from_center_size(pos2(x + width / 2.0, inner_rule + 43.0 + 109.5), vec2(370.0, 219.0));
                illustration(ui, bx);
                ui.painter().text(pos2(bx.center().x, bx.bottom() + 36.0), Align2::CENTER_CENTER, t!("build-setting-firebase-no-remote-configs"), k::semibold(15.0), color(ui, Role::FormText));
                ui.painter().text(pos2(bx.center().x, bx.bottom() + 62.0), Align2::CENTER_CENTER, t!("build-setting-firebase-create-config-above"), k::regular(k::BODY), color(ui, Role::FormTextMuted));
                y = bx.bottom() + 86.0;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::audit::ui_test::{click, frame};
    use crate::studio::LeftTab;

    fn backend_app(ctx: &egui::Context) -> crate::studio::FlowApp {
        let mut app = crate::studio::FlowApp::for_test_sample(ctx);
        app.left = LeftTab::Settings;
        app.schema.settings_sel = crate::setting::index_of(crate::setting::app_setting::backend::NAME).unwrap();
        app.schema.settings_backend = Some("Firebase".into());
        firebase::ENABLED.set(app.project.scope(), true);
        app
    }

    fn shown(ctx: &egui::Context, app: &mut crate::studio::FlowApp) -> Vec<String> {
        let size = [1600.0, 2400.0];
        for _ in 0..2 { frame(ctx, app, size, vec![]); }
        let output = frame(ctx, app, size, vec![]);
        crate::gate::settings_parity::texts(&output.shapes).into_iter().map(|(_, t)| t).collect()
    }

    #[test]
    fn the_connection_is_one_google_button_and_the_manual_setup_is_folded() {
        let ctx = egui::Context::default();
        let mut app = backend_app(&ctx);
        let texts = shown(&ctx, &mut app);
        assert!(texts.iter().any(|t| *t == t!("build-setting-firebase-connect-title")), "{texts:?}");
        if gc::client_configured() {
            assert!(texts.iter().any(|t| *t == t!("build-setting-firebase-sign-in")), "{texts:?}");
        } else {
            assert!(!texts.iter().any(|t| *t == t!("build-setting-firebase-sign-in")), "no dead button: {texts:?}");
            assert!(texts.iter().any(|t| *t == t!("build-setting-firebase-use-service-account")), "{texts:?}");
            let missing = t!("build-setting-firebase-connect-missing");
            assert!(texts.iter().any(|t| missing.starts_with(t.as_str()) || t.contains(missing.split(' ').take(3).collect::<Vec<_>>().join(" ").as_str())), "the missing client is said: {texts:?}");
        }
        assert!(!texts.iter().any(|t| *t == t!("build-setting-firebase-project-id")), "manual setup folded: {texts:?}");
        click(&ctx, &mut app, [1600.0, 2400.0], &t!("build-setting-firebase-manual"));
        let texts = shown(&ctx, &mut app);
        for s in [t!("build-setting-firebase-project-id"), "Android".to_string(), "iOS".to_string()] { assert!(texts.contains(&s), "{s}: {texts:?}"); }
    }

    #[test]
    fn a_connected_project_shows_its_name_and_offers_change_and_disconnect() {
        let ctx = egui::Context::default();
        let mut app = backend_app(&ctx);
        fx::connect_for_tests(app.project.scope(), "demo-shop");
        firebase::PROJECT_NAME.set(app.project.scope(), "Demo Shop");
        let texts = shown(&ctx, &mut app);
        for s in [t!("build-setting-firebase-connected-to", name = "Demo Shop"), t!("build-setting-firebase-change-project"), t!("build-setting-firebase-disconnect"),
            t!("build-setting-firebase-connected-storage", bucket = "demo-shop.firebasestorage.app")] {
            assert!(texts.contains(&s), "{s}: {texts:?}");
        }
        click(&ctx, &mut app, [1600.0, 2400.0], &t!("build-setting-firebase-disconnect"));
        let v: View = k::get(&ctx, "firebase-view");
        assert!(v.disconnect && !v.disconnect_off, "Disconnect asks first and keeps Firebase on");
    }

    #[test]
    fn firestore_problems_say_when_firebase_is_off_or_not_connected() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        p.collections.push(crate::core::model::DataType { name: "items".into(), fields: vec![Variable::new("name", VarType::String, "")], folder: String::new() });
        firebase::ENABLED.set(&mut p, true);
        assert!(firestore_project_issues(&p).iter().any(|(_, m)| m.contains("no Firebase project is connected")));
        fx::connect_for_tests(&mut p, "demo-items");
        assert!(!firestore_project_issues(&p).iter().any(|(_, m)| m.starts_with("Firebase Setup")), "{:?}", firestore_project_issues(&p));
        firebase::ENABLED.set(&mut p, false);
        assert!(firestore_project_issues(&p).iter().any(|(_, m)| m.contains("turned off")));
    }

    #[test]
    fn remote_config_parameters_are_saved_with_their_type_and_exported() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        fx::connect_for_tests(&mut p, "mytesta-1");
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
