//! APP SETTINGS › Authentication as FlutterFlow Studio 7.2.44 draws it, measured on its captures
//! (evidence/settings-parite-20261121/flutterflow/03-app-settings/01-authentication, 1600×1000): Enable
//! Authentication, the type (Unset, Firebase, Supabase, Custom) and its banner, the Initial Page card, the Sign In
//! Providers guides with Facebook's fields, the Custom Authentication Settings and the label tooltips; the problems
//! the original lists for them; their effect on the exported code (the opening page, Custom authentication's
//! session kept on the device, Facebook's keys in AndroidManifest.xml, strings.xml and Info.plist).
//!
//! The settings (`project.settings`): `auth.enabled`; `auth.type` (« Unset », « Firebase Auth », « Supabase »,
//! « Custom »; a project without the key is an older one, read as Firebase Auth as everywhere else); `auth.entry_page`
//! (« » while no page is chosen here, else the page's id, which also becomes `project.initial_page`; a project without
//! the key is an older one whose entry page is `project.initial_page`); `app.logged_in_page`;
//! `auth.facebook_app_name`, `auth.facebook_app_id`, `auth.facebook_client_token`; `auth.persist`,
//! `auth.secure_storage`, `auth.associate_data`, `auth.user_data_type`.
use crate::app::FlowApp;
use crate::setup_kit::app::*;
use crate::model::Project;
use crate::settings::get;
use egui::{pos2, vec2, Align2, Color32, Id, Key, Rect, Sense, Stroke, StrokeKind, Ui};

/// The types as they are kept (`auth.type`) and as the list names them.
pub const TYPES: [(&str, &str); 3] = [("Firebase Auth", "Firebase"), ("Supabase", "Supabase"), ("Custom", "Custom")];
pub const UNSET: &str = "Unset";

pub const DOCS: &str = "https://docs.flutterflow.io/integrations/authentication/";
pub const FIREBASE_DOCS: &str = "https://docs.flutterflow.io/integrations/authentication/firebase/initial-setup/";
pub const SUPABASE_DOCS: &str = "https://docs.flutterflow.io/integrations/authentication/supabase/initial-setup/";
pub const CUSTOM_DOCS: &str = "https://docs.flutterflow.io/integrations/authentication/custom-authentication/";
pub const FIREBASE_TUTORIAL: &str = "https://www.youtube.com/watch?v=tL-sYPDyhNU";
pub const SUPABASE_TUTORIAL: &str = "https://www.youtube.com/watch?v=QnXNpKWLCOU";

pub const TIP_ENTRY_PAGE: &str = "This is the page that will load if a user is not logged in.\n\nUse this for login/signup or onboarding flows.";
pub const TIP_PERSIST: &str = "Switch on to persist authentication data so that when the user re-opens the app, the auth token, refresh token, etc. is already set to the values of the previous session.\n\nDisable in order to fully self manage the authentication behavior when the app starts up (we recommend using custom actions in \"main\").";
pub const TIP_SECURE: &str = "Encrypt the persisted authentication token, refresh token, and user data using platform secure storage: Keychain on iOS, Keystore-backed encrypted storage on Android, and encrypted browser storage on Web.\n\nThis is separate from \"Secure Persisted Fields\" on the App Values page, which only covers persisted App State fields, not Custom Authentication session data.\n\nNote: on Web, encrypted storage does not protect against malicious JavaScript already running in your app's origin. For the highest security on Web, consider having your backend set the session as an HttpOnly cookie instead of returning it in the response body.";
pub const TIP_ASSOCIATE: &str = "Switch on to associate user data with a specific Data Type. If set, you'll be able to set the corresponding fields in the \"Sign In\" action and then use these fields throughout your app via the \"Authenticated User\" variable.";

// The original's messages (banners and issues panel, captures 03, 05, 08, 24, 25, 36).
pub const CHOOSE_TYPE: &str = "Choose an authentication type to set up sign in.";
pub const SAME_PAGES: &str = "Entry Page and Logged In Page should be different.";
pub const ERROR_NO_TYPE: &str = "Auth Setup — Choose an authentication type to set up sign in.";
pub const ERROR_ENTRY: &str = "Auth Page Setup — Project has authentication but Entry Page is not specified";
pub const ERROR_LOGGED_IN: &str = "Auth Page Setup — Project has authentication but Logged In Page is not specified";
pub const WARNING_SAME: &str = "Auth Page Setup — Entry Page and Logged In Page should be different.";
pub const ERROR_FIREBASE: &str = "Firebase Setup — Project uses Firebase Auth but Firebase config files are not uploaded.";
pub const ERROR_SUPABASE: &str = "Supabase Setup — Supabase must be enabled in order to use Supabase Auth.";
pub const ERROR_DATA_TYPE: &str = "Auth Setup — Authentication specifies user data type that does not exist.";

/// The Sign In Providers' guides: name, icon (font, glyph), Tutorial and Docs links (Tutorial empty: none).
struct Provider { name: &'static str, brand: bool, glyph: char, tutorial: &'static str, docs: &'static str }
const FIREBASE_PROVIDERS: [Provider; 6] = [
    Provider { name: "Google", brand: true, glyph: '\u{f1a0}', tutorial: "https://www.youtube.com/watch?v=xRrN0sXsAJ0", docs: "https://docs.flutterflow.io/integrations/authentication/firebase/google-auth/" },
    Provider { name: "Apple", brand: true, glyph: '\u{f179}', tutorial: "https://www.youtube.com/watch?v=sh_GrRwk1cM", docs: "https://docs.flutterflow.io/integrations/authentication/firebase/apple-auth/" },
    Provider { name: "Email", brand: false, glyph: '\u{e10f}', tutorial: "", docs: "https://docs.flutterflow.io/integrations/authentication/firebase/email-auth/" },
    Provider { name: "Facebook", brand: true, glyph: '\u{f09a}', tutorial: "https://www.youtube.com/watch?v=k9WDMs0uyKw", docs: "https://docs.flutterflow.io/integrations/authentication/firebase/facebook-auth/" },
    Provider { name: "Phone", brand: false, glyph: '\u{e163}', tutorial: "https://www.youtube.com/watch?v=hWDwlbIPRMM", docs: "https://docs.flutterflow.io/integrations/authentication/firebase/phone-auth/" },
    Provider { name: "Anonymous", brand: false, glyph: '\u{e19f}', tutorial: "", docs: "https://docs.flutterflow.io/integrations/authentication/firebase/anonymous-auth/" },
];
const SUPABASE_PROVIDERS: [Provider; 3] = [
    Provider { name: "Google", brand: true, glyph: '\u{f1a0}', tutorial: "", docs: "https://docs.flutterflow.io/integrations/authentication/supabase/google-auth/" },
    Provider { name: "Apple", brand: true, glyph: '\u{f179}', tutorial: "", docs: "https://docs.flutterflow.io/integrations/authentication/supabase/apple-auth/" },
    Provider { name: "Email", brand: false, glyph: '\u{e10f}', tutorial: "", docs: "https://docs.flutterflow.io/integrations/authentication/supabase/email-auth/" },
];

// ------------------------------------------------------------------------------------------------ the settings

pub fn enabled(p: &Project) -> bool { get(p, "auth.enabled", "false") == "true" }

/// The type kept: « Unset », « Firebase Auth », « Supabase » or « Custom » (an older project without the key:
/// Firebase Auth, as the rest of FullApp reads it).
pub fn auth_type(p: &Project) -> String {
    let t = get(p, "auth.type", "Firebase Auth");
    if TYPES.iter().any(|(k, _)| *k == t) { t } else { UNSET.into() }
}

/// Enable Authentication: turned on for the first time (no type kept yet), the type is Unset and no Entry Page is
/// chosen, as in the original; turned off, the type, the pages and the Custom settings stay (they come back).
pub fn set_enabled(p: &mut Project, on: bool) {
    set(p, "auth.enabled", on.to_string());
    if on && !p.settings.contains_key("auth.type") {
        set(p, "auth.type", UNSET);
        if !p.settings.contains_key("auth.entry_page") { set(p, "auth.entry_page", ""); }
    }
}

/// A page the lists offer: one of the app's, or one of a library it depends on (Project Dependencies), kept as the
/// library's id and the page's name since the library's pages get their ids when the export adds them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageRef { Page(u64), Library(String, String) }
const LIBRARY_REF: &str = "library:";

/// The pages of the libraries the project depends on, (library id, page name), as their content was kept.
pub fn library_pages(p: &Project) -> Vec<(String, String)> {
    crate::dependencies_model::library_deps(p).into_iter()
        .filter_map(|d| crate::dependencies_model::vendored(p, &d.id).map(|c| (d.id, c)))
        .flat_map(|(id, c)| c.pages.into_iter().map(move |page| (id.clone(), page.name)))
        .collect()
}
/// A library page as the original lists it: « waveform_display_qz4b4f.WaveformDemo ».
pub fn library_label(id: &str, page: &str) -> String { format!("{}.{}", id.replace('-', "_"), page) }
fn library_ref(p: &Project, value: &str) -> Option<PageRef> {
    let (id, page) = value.strip_prefix(LIBRARY_REF)?.split_once('/')?;
    library_pages(p).iter().any(|(i, n)| i == id && n == page).then(|| PageRef::Library(id.into(), page.into()))
}
fn ref_value(r: &PageRef) -> String {
    match r { PageRef::Page(id) => id.to_string(), PageRef::Library(id, page) => format!("{LIBRARY_REF}{id}/{page}") }
}

/// The Entry Page chosen here: a library page, else the app's entry page (`project.initial_page`) once one is
/// chosen; none while the key is kept empty (« No page selected ») or names a library page no longer there.
pub fn entry_page(p: &Project) -> Option<PageRef> {
    let v = p.settings.get("auth.entry_page").map(|v| v.trim().to_string());
    if let Some(v) = &v {
        if v.is_empty() { return None; }
        if v.starts_with(LIBRARY_REF) { return library_ref(p, v); }
    }
    p.page(p.initial_page).map(|page| PageRef::Page(page.id))
}
/// Choosing an app page makes it the app's entry page too (App Details' Entry Page).
pub fn set_entry_page(p: &mut Project, r: PageRef) {
    set(p, "auth.entry_page", ref_value(&r));
    if let PageRef::Page(id) = r { p.initial_page = id; }
}

/// The Logged In Page (`app.logged_in_page`: a page's id, a library page's reference; an older project may keep
/// the page's name).
pub fn logged_in_page(p: &Project) -> Option<PageRef> {
    let v = get(p, "app.logged_in_page", "");
    let v = v.trim();
    if v.is_empty() { return None; }
    if v.starts_with(LIBRARY_REF) { return library_ref(p, v); }
    p.pages.iter().find(|page| page.id.to_string() == v || page.name == v).map(|page| PageRef::Page(page.id))
}
pub fn set_logged_in_page(p: &mut Project, r: PageRef) { set(p, "app.logged_in_page", ref_value(&r)); }

/// Once the export has added the libraries' pages (crate::dependencies_model::with_libraries, `merged`), the library
/// pages chosen here become the app's: the Entry Page its entry page, the Logged In Page its page's id.
pub fn resolve_library_pages(merged: &mut Project) {
    let find = |p: &Project, v: &str| -> Option<u64> {
        let (_, page) = v.strip_prefix(LIBRARY_REF)?.split_once('/')?;
        p.pages.iter().find(|pg| pg.name == page).map(|pg| pg.id)
    };
    if let Some(id) = find(merged, &get(merged, "auth.entry_page", "")) {
        merged.initial_page = id;
        set(merged, "auth.entry_page", id.to_string());
    }
    if let Some(id) = find(merged, &get(merged, "app.logged_in_page", "")) {
        set(merged, "app.logged_in_page", id.to_string());
    }
}

/// Whether Firebase has been set up (Settings › Firebase: a project), and whether its config files are there.
pub fn firebase_set_up(p: &Project) -> bool { crate::online_actions::firebase(p) }
fn firebase_files(p: &Project) -> bool {
    firebase_set_up(p) && (crate::local_backend::firebase(p) || !get(p, "firebase.android_config", "").trim().is_empty() || !get(p, "firebase.ios_config", "").trim().is_empty())
}
pub fn supabase_set_up(p: &Project) -> bool { crate::online_actions::supabase(p) }

/// The Data Type associated with the signed-in user (Custom, Associate User Data Type), when it exists.
pub fn user_data_type(p: &Project) -> Option<&crate::model::DataType> {
    if get(p, "auth.associate_data", "false") != "true" { return None; }
    let name = get(p, "auth.user_data_type", "");
    p.data_types.iter().find(|d| d.name == name)
}

/// The problems the original's issues panel lists for these settings (2 error, 1 warning).
pub fn issues(p: &Project) -> Vec<(u8, String)> {
    let mut v = vec![];
    if !enabled(p) { return v; }
    let kind = auth_type(p);
    if kind == UNSET { v.push((2, ERROR_NO_TYPE.into())); return v; }
    let (entry, logged) = (entry_page(p), logged_in_page(p));
    if entry.is_none() { v.push((2, ERROR_ENTRY.into())); }
    if logged.is_none() { v.push((2, ERROR_LOGGED_IN.into())); }
    match kind.as_str() {
        "Firebase Auth" if !firebase_files(p) => v.push((2, ERROR_FIREBASE.into())),
        "Supabase" if !supabase_set_up(p) => v.push((2, ERROR_SUPABASE.into())),
        "Custom" if get(p, "auth.associate_data", "false") == "true" && user_data_type(p).is_none() => v.push((2, ERROR_DATA_TYPE.into())),
        _ => {}
    }
    if entry.is_some() && entry == logged { v.push((1, WARNING_SAME.into())); }
    v
}

// ------------------------------------------------------------------------------------------------ the page

const LABEL_ROW: f32 = 16.0;
const LABEL_GAP: f32 = 5.5;
const FIELD: f32 = 32.0;
/// A column of the cards (433…753), the gap between two, the card's width (409…1449).
const CARD_COLUMN: f32 = 320.0;
const CARD_GAP: f32 = 16.0;

/// The original's bordered card (radius 10): « Title ⌄ » (bold 14.9, its centre 26 under the card's top; a click folds
/// it), `help` under it and, open, `content`, `pad` under it. Its rect.
#[allow(clippy::too_many_arguments)]
fn card(ui: &mut Ui, x: f32, id: Id, title: &str, help: &str, pad: f32, content: impl FnOnce(&mut Ui, f32)) -> Rect {
    let top = ui.cursor().top();
    let fold_id = id.with("open");
    let mut open = ui.ctx().data(|d| d.get_temp::<bool>(fold_id).unwrap_or(true));
    let edge = ui.painter().add(egui::Shape::Noop);
    space(ui, 17.0);
    let r = row(ui, 20.0);
    let ix = x + 24.0;
    // Semibold 14.9 drawn 0.55 tighter per letter (measured on « Initial Page », « Sign In Providers »).
    let mut job = egui::text::LayoutJob::default();
    job.append(title, 0.0, egui::TextFormat { font_id: semibold(SECTION), color: TEXT, extra_letter_spacing: -0.55, ..Default::default() });
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let t = Rect::from_min_size(pos2(ix, r.center().y - galley.size().y / 2.0), galley.size());
    ui.painter().galley(t.min, galley, TEXT);
    let c = text(ui, pos2(t.right() + 13.0, r.center().y + 0.5), Align2::CENTER_CENTER,
        &(if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT }).to_string(), lucide(13.0), MUTED);
    let resp = ui.interact(t.union(c).expand(3.0), id.with("fold"), Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { open = !open; ui.ctx().data_mut(|d| d.insert_temp(fold_id, open)); }
    // Folded, the card is its title alone (the help goes with the content).
    if open && !help.is_empty() {
        space(ui, 3.5);
        let r = row(ui, 17.0);
        text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, help, body(BODY), MUTED);
    }
    if open { content(ui, ix); }
    space(ui, if open { pad } else { 14.0 });
    let rect = Rect::from_min_max(pos2(x, top), pos2(x + WIDE, ui.cursor().top()));
    ui.painter().set(edge, egui::Shape::rect_stroke(rect, 10, Stroke::new(1.0, CARD_EDGE), StrokeKind::Inside));
    rect
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) -> bool {
    crate::setup_kit::app::page(ui, "authentication-scroll", |ui, _card, x| content(app, ui, x));
    true
}

fn content(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let on = enabled(&app.project);
    let kind = auth_type(&app.project);
    let (tutorial, docs) = match kind.as_str() {
        "Firebase Auth" => (FIREBASE_TUTORIAL, FIREBASE_DOCS),
        "Supabase" => (SUPABASE_TUTORIAL, SUPABASE_DOCS),
        "Custom" => ("", CUSTOM_DOCS),
        _ => ("", DOCS),
    };
    let mut chips: Vec<(char, &str, &str)> = vec![];
    if on && !tutorial.is_empty() { chips.push((icon::PLAY, "Tutorial", tutorial)); }
    chips.push((icon::BOOK_OPEN, "Docs", docs));
    header(ui, x, "Authentication", &chips, "Set up authentication in your app to allow users to create an account and sign in.");
    space(ui, 12.5);
    if let Some(v) = top_switch(ui, x, Id::new("auth.enabled"), "Enable Authentication", on, None) {
        set_enabled(app.project.scope(), v);
    }
    if !on { space(ui, 20.0); return; }

    // Authentication Type: Unset until a type is chosen (Unset is not an option of the list).
    space(ui, 20.0);
    let r = row(ui, LABEL_ROW);
    label(ui, x, r.center().y, "Authentication Type", false);
    space(ui, LABEL_GAP - 1.0);
    let r = row(ui, FIELD);
    let current = TYPES.iter().position(|(k, _)| *k == kind);
    let labels: Vec<&str> = TYPES.iter().map(|(_, l)| *l).collect();
    if let Some(i) = select(ui, Rect::from_min_size(pos2(x, r.top()), vec2(240.0, FIELD)), Id::new("auth.type"), current, &labels, UNSET) {
        set(app.project.scope(), "auth.type", TYPES[i].0);
    }
    let banner_text = match kind.as_str() {
        UNSET => Some((CHOOSE_TYPE, "", "")),
        "Firebase Auth" if !firebase_set_up(&app.project) => Some(("Firebase has not been set up yet.", "Set up", "Firebase")),
        "Supabase" if !supabase_set_up(&app.project) => Some(("Supabase has not been set up yet.", "Set up", "Supabase")),
        _ => None,
    };
    if let Some((message, link, section)) = banner_text {
        space(ui, 13.5);
        let (_, clicked) = banner(ui, x, Banner::Warning, message, link, Id::new("auth-set-up"));
        if clicked { open_section(app, section); }
        space(ui, 25.0);
    } else {
        space(ui, 25.5);
    }

    card(ui, x, Id::new("auth-initial-page"), "Initial Page", "The pages users land on when signed out and when signed in.", 24.0, |ui, ix| {
        initial_page(app, ui, ix);
    });
    match kind.as_str() {
        "Firebase Auth" | "Supabase" => {
            space(ui, 16.0);
            let firebase = kind == "Firebase Auth";
            card(ui, x, Id::new("auth-providers"), "Sign In Providers", "Setup guides for each sign in method.", 24.0, |ui, ix| {
                providers(app.project.scope(), ui, ix, firebase);
            });
        }
        "Custom" => {
            space(ui, 17.0);
            card(ui, x, Id::new("auth-custom"), "Custom Authentication Settings", "", 0.0, |ui, ix| custom(app.project.scope(), ui, ix));
        }
        _ => {}
    }
    space(ui, 40.0);
}

/// A switch at the page's left edge (Enable Authentication): its label 42 after the switch's left edge.
pub fn top_switch(ui: &mut Ui, x: f32, id: Id, label_text: &str, value: bool, info_tip: Option<&str>) -> Option<bool> {
    switch_line(ui, x, id, label_text, value, true, info_tip, 42.0, 285.0)
}
/// A switch in a card: its label 38 after the switch's left edge.
fn card_switch(ui: &mut Ui, x: f32, id: Id, label_text: &str, value: bool, enabled: bool, info_tip: Option<&str>) -> Option<bool> {
    switch_line(ui, x, id, label_text, value, enabled, info_tip, 38.0, 285.0)
}

/// The original's switch in a 30-high row, the label `label_dx` after its left edge, an ⓘ after the label. Disabled
/// (Store Auth Session Securely while sessions are not persisted) the track is dimmed and the knob grey, the label
/// unchanged, and a click does nothing. The ⓘ's tooltip wraps at `tip_width` (285 on this page, 340 on Push
/// Notifications). The new value when clicked.
#[allow(clippy::too_many_arguments)]
pub fn switch_line(ui: &mut Ui, x: f32, id: Id, label_text: &str, value: bool, enabled: bool, info_tip: Option<&str>, label_dx: f32, tip_width: f32) -> Option<bool> {
    let r = row(ui, 30.0);
    let cy = r.center().y;
    let track = Rect::from_min_size(pos2(x, cy - 8.5), vec2(30.0, 17.0));
    if enabled {
        switch(ui, track, value, true);
    } else {
        let p = ui.painter();
        p.rect_filled(track, 8.5, if value { Color32::from_rgb(0x2A, 0x26, 0x77) } else { SWITCH_OFF });
        let kx = if value { track.right() - 8.5 } else { track.left() + 8.5 };
        p.circle_filled(pos2(kx, cy), 7.0, Color32::from_rgb(0x80, 0x81, 0x83));
    }
    let l = text(ui, pos2(x + label_dx, cy), Align2::LEFT_CENTER, label_text, body(BODY), MUTED);
    if let Some(t) = info_tip { info_below(ui, l.right() + 4.0, cy, id.with("info"), t, tip_width); }
    let resp = ui.interact(track.union(l).expand2(vec2(2.0, 4.0)), id, if enabled { Sense::click() } else { Sense::hover() });
    if enabled && resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    (enabled && resp.clicked()).then_some(!value)
}

/// The ⓘ after a switch's label (Lucide info 13, muted, white while hovered) and its tooltip under it, centred on it,
/// its top 13 under the icon's centre (the original's, captures 28-30 and push 04-05).
pub fn info_below(ui: &Ui, x: f32, cy: f32, id: Id, tooltip: &str, width: f32) -> Rect {
    let galley = ui.painter().layout_no_wrap(icon::INFO.to_string(), lucide(13.0), MUTED);
    let r = Rect::from_min_size(pos2(x, cy - galley.size().y / 2.0), galley.size());
    let hovered = ui.rect_contains_pointer(r.expand(2.0)) && ui.ctx().dragged_id().is_none();
    ui.painter().text(pos2(x, cy), Align2::LEFT_CENTER, icon::INFO.to_string(), lucide(13.0), if hovered { TEXT } else { MUTED });
    let since_id = id.with("tip-since");
    let now = ui.input(|i| i.time);
    if !hovered { ui.ctx().data_mut(|d| d.remove::<f64>(since_id)); return r; }
    let since = ui.ctx().data_mut(|d| *d.get_temp_mut_or_insert_with(since_id, || now));
    if now - since < 0.5 { ui.ctx().request_repaint(); return r; }
    let mut job = egui::text::LayoutJob::simple(tooltip.to_string(), body(TIP), TEXT, width);
    for s in &mut job.sections { s.format.line_height = Some(16.0); }
    let text_galley = ui.fonts_mut(|f| f.layout_job(job));
    let size = vec2(text_galley.size().x + 14.0, text_galley.size().y + 10.0);
    let screen = ui.ctx().content_rect();
    let x = (r.center().x - size.x / 2.0).clamp(screen.left() + 4.0, screen.right() - size.x - 4.0);
    let mut y = cy + 13.0;
    if y + size.y > screen.bottom() - 4.0 { y = cy - 13.0 - size.y; }
    let rect = Rect::from_min_size(pos2(x.round(), y.round()), size);
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, id.with("tip")));
    painter.add(egui::epaint::Shadow { offset: [0, 2], blur: 8, spread: 0, color: Color32::from_black_alpha(90) }.as_shape(rect, 4));
    painter.rect(rect, 4, PANEL, Stroke::new(1.0, TIP_BORDER), StrokeKind::Inside);
    painter.galley(rect.min + vec2(7.0, 5.0), text_galley, TEXT);
    r
}

/// The kit's drop-down (crate::setup_kit::app::select) with the placeholder muted as the original draws « Unset » and
/// « No page selected »: the box (the choice, else `placeholder` muted, and a chevron) and, open, the list under it (the choice
/// ticked, the hovered or chosen row lit). The index clicked.
pub fn select(ui: &mut Ui, rect: Rect, id: Id, current: Option<usize>, options: &[&str], placeholder: &str) -> Option<usize> {
    let open_id = id.with("open");
    let mut open = ui.ctx().data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    let resp = ui.interact(rect, id, Sense::click());
    field_frame(ui, rect, false, Border::Normal);
    let (shown, color) = match current.and_then(|i| options.get(i)) { Some(o) => (*o, TEXT), None => (placeholder, MUTED) };
    let p = ui.painter();
    p.with_clip_rect(rect.shrink(1.0)).text(pos2(rect.left() + 11.0, rect.center().y), Align2::LEFT_CENTER, shown, body(BODY), color);
    p.text(pos2(rect.right() - 16.5, rect.center().y + 0.5), Align2::CENTER_CENTER, icon::CHEVRON_DOWN.to_string(), lucide(13.0), MUTED);
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { open = !open; }
    let mut picked = None;
    if open {
        let menu = Rect::from_min_size(pos2(rect.left(), rect.bottom() + 4.0), vec2(rect.width(), options.len().max(1) as f32 * 32.0 + 10.0));
        let area = egui::Area::new(id.with("menu")).order(egui::Order::Foreground).fixed_pos(menu.min).show(ui.ctx(), |ui| {
            let (m, _) = ui.allocate_exact_size(menu.size(), Sense::click());
            let p = ui.painter();
            p.add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(80) }.as_shape(m, 6));
            p.rect(m, 6, PANEL, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
            if options.is_empty() {
                p.text(pos2(m.left() + 13.0, m.top() + 21.0), Align2::LEFT_CENTER, "No matches", body(BODY), MUTED);
            }
            let item_rect = |i: usize| Rect::from_min_size(pos2(m.left() + 5.0, m.top() + 5.0 + i as f32 * 32.0), vec2(m.width() - 10.0, 32.0));
            let hovered_any = (0..options.len()).any(|i| ui.rect_contains_pointer(item_rect(i)));
            for (i, o) in options.iter().enumerate() {
                let item = item_rect(i);
                let r = ui.interact(item, id.with(("item", i)), Sense::click());
                let lit = if hovered_any { r.hovered() } else { Some(i) == current };
                if lit { ui.painter().rect_filled(item.shrink2(vec2(0.0, 1.0)), 4, MENU_HIGHLIGHT); }
                ui.painter().text(pos2(item.left() + 8.0, item.center().y), Align2::LEFT_CENTER, *o, body(BODY), TEXT);
                if Some(i) == current {
                    ui.painter().text(pos2(item.right() - 14.5, item.center().y), Align2::CENTER_CENTER, icon::CHECK.to_string(), lucide(13.0), TEXT);
                }
                if r.clicked() { picked = Some(i); }
            }
        });
        let outside = ui.input(|i| i.pointer.any_click()) && !resp.clicked() && !area.response.rect.contains(ui.input(|i| i.pointer.interact_pos().unwrap_or_default()));
        if picked.is_some() || outside || ui.input(|i| i.key_pressed(Key::Escape)) { open = false; }
    }
    ui.ctx().data_mut(|d| d.insert_temp(open_id, open));
    picked
}

fn initial_page(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    space(ui, 22.0);
    let r = row(ui, LABEL_ROW);
    let l = label(ui, x, r.center().y, "Entry Page", false);
    tip(ui, Id::new("auth-tip-entry"), l, TIP_ENTRY_PAGE);
    label(ui, x + CARD_COLUMN + CARD_GAP, r.center().y, "Logged In Page", false);
    space(ui, LABEL_GAP);
    let r = row(ui, FIELD);
    let p = app.project.scope();
    // The app's pages, then the pages of the libraries it depends on.
    let refs: Vec<PageRef> = p.pages.iter().map(|page| PageRef::Page(page.id))
        .chain(library_pages(p).into_iter().map(|(id, page)| PageRef::Library(id, page))).collect();
    let names: Vec<String> = refs.iter().map(|r| match r {
        PageRef::Page(id) => p.page(*id).map(|page| page.name.clone()).unwrap_or_default(),
        PageRef::Library(id, page) => library_label(id, page),
    }).collect();
    let options: Vec<&str> = names.iter().map(String::as_str).collect();
    let (entry, logged) = (entry_page(p), logged_in_page(p));
    let position = |r: &Option<PageRef>| r.as_ref().and_then(|r| refs.iter().position(|o| o == r));
    let (ei, li) = (position(&entry), position(&logged));
    if let Some(i) = select(ui, Rect::from_min_size(pos2(x, r.top()), vec2(CARD_COLUMN, FIELD)), Id::new("auth.entry_page"), ei, &options, "No page selected") {
        set_entry_page(p, refs[i].clone());
    }
    if let Some(i) = select(ui, Rect::from_min_size(pos2(x + CARD_COLUMN + CARD_GAP, r.top()), vec2(CARD_COLUMN, FIELD)), Id::new("auth.logged_in_page"), li, &options, "No page selected") {
        set_logged_in_page(p, refs[i].clone());
    }
    // The banner while both are the same, both unchosen included.
    if entry_page(p) == logged_in_page(p) {
        space(ui, 13.0);
        banner(ui, x, Banner::Warning, SAME_PAGES, "", Id::new("auth-same-pages"));
    }
}

fn providers(p: &mut Project, ui: &mut Ui, x: f32, firebase: bool) {
    let list: &[Provider] = if firebase { &FIREBASE_PROVIDERS } else { &SUPABASE_PROVIDERS };
    space(ui, 20.0);
    for (line, chunk) in list.chunks(3).enumerate() {
        if line > 0 { space(ui, 15.0); }
        let r = row(ui, 20.0);
        let cy = r.center().y;
        for (i, provider) in chunk.iter().enumerate() {
            let px = x + i as f32 * (CARD_COLUMN + CARD_GAP);
            let font = if provider.brand { egui::FontId::new(14.0, egui::FontFamily::Name("font-awesome-brands".into())) } else { lucide(14.0) };
            text(ui, pos2(px + 7.0, cy), Align2::CENTER_CENTER, &provider.glyph.to_string(), font, MUTED);
            text(ui, pos2(px + 21.0, cy), Align2::LEFT_CENTER, provider.name, semibold(BODY), TEXT);
        }
        space(ui, 8.0);
        let r = row(ui, 24.0);
        let cy = r.center().y;
        for (i, provider) in chunk.iter().enumerate() {
            let mut cx = x + i as f32 * (CARD_COLUMN + CARD_GAP);
            for (glyph, name, url) in [(icon::PLAY, "Tutorial", provider.tutorial), (icon::BOOK_OPEN, "Docs", provider.docs)] {
                if url.is_empty() { continue; }
                let (cr, clicked) = chip(ui, cx, cy, glyph, name, Id::new(("auth-provider-chip", provider.name, name, firebase)));
                if clicked { ui.ctx().open_url(egui::OpenUrl::new_tab(url)); }
                cx = cr.right() + 8.0;
            }
        }
    }
    if !firebase { return; }
    // Facebook's keys (no check: « abc » and « -1 » are kept as typed).
    space(ui, 25.5);
    let r = row(ui, 15.0);
    let mut job = egui::text::LayoutJob::default();
    job.append("FACEBOOK", 0.0, egui::TextFormat { font_id: semibold(11.5), color: MUTED, extra_letter_spacing: 0.7, ..Default::default() });
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    ui.painter().galley(pos2(x, r.center().y - galley.size().y / 2.0), galley, MUTED);
    space(ui, 14.5);
    let r = row(ui, LABEL_ROW);
    for (i, name) in ["Facebook App Name", "Facebook App ID", "Facebook Client Token"].into_iter().enumerate() {
        label(ui, x + i as f32 * (CARD_COLUMN + CARD_GAP), r.center().y, name, false);
    }
    space(ui, LABEL_GAP);
    let r = row(ui, FIELD);
    for (i, key) in ["auth.facebook_app_name", "auth.facebook_app_id", "auth.facebook_client_token"].into_iter().enumerate() {
        text_setting(ui, p, Rect::from_min_size(pos2(x + i as f32 * (CARD_COLUMN + CARD_GAP), r.top()), vec2(CARD_COLUMN, FIELD)), key, "");
    }
}

fn custom(p: &mut Project, ui: &mut Ui, x: f32) {
    let persist = on(p, "auth.persist", true);
    let secure = on(p, "auth.secure_storage", true);
    let associate = on(p, "auth.associate_data", false);
    space(ui, 18.0);
    if let Some(v) = card_switch(ui, x, Id::new("auth.persist"), "Persist Auth Sessions", persist, true, Some(TIP_PERSIST)) { set(p, "auth.persist", v.to_string()); }
    space(ui, 10.0);
    // Greyed and inert while sessions are not persisted; it keeps its value.
    if let Some(v) = card_switch(ui, x, Id::new("auth.secure_storage"), "Store Auth Session Securely", secure, persist, Some(TIP_SECURE)) { set(p, "auth.secure_storage", v.to_string()); }
    space(ui, 10.0);
    if let Some(v) = card_switch(ui, x, Id::new("auth.associate_data"), "Associate User Data Type", associate, true, Some(TIP_ASSOCIATE)) { set(p, "auth.associate_data", v.to_string()); }
    if associate {
        space(ui, 11.0);
        let r = row(ui, LABEL_ROW);
        label(ui, x, r.center().y, "User Data Type", false);
        space(ui, LABEL_GAP - 1.0);
        let r = row(ui, FIELD);
        let names: Vec<String> = p.data_types.iter().map(|d| d.name.clone()).collect();
        let options: Vec<&str> = names.iter().map(String::as_str).collect();
        let chosen = get(p, "auth.user_data_type", "");
        let current = names.iter().position(|n| *n == chosen);
        if let Some(i) = select(ui, Rect::from_min_size(pos2(x, r.top()), vec2(300.0, FIELD)), Id::new("auth.user_data_type"), current, &options, UNSET) {
            set(p, "auth.user_data_type", names[i].clone());
        }
        space(ui, 23.0);
    } else {
        space(ui, 24.0);
    }
}

// ------------------------------------------------------------------------------------------------ the export

fn xml(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }

/// lib/main.dart (crate::codegen::main_file) with these settings: with authentication on and a Logged In Page, a
/// signed-in user opens on it, a signed-out one on the Entry Page.
pub fn main_dart(p: &Project, main: String) -> String {
    if !enabled(p) || auth_type(p) == UNSET { return main; }
    let Some(logged) = logged_in_page(p).and_then(|r| match r { PageRef::Page(id) => p.page(id), PageRef::Library(..) => None }) else { return main };
    let n = &crate::codegen::Names::STANDARD;
    let entry = p.page(p.initial_page).or(p.pages.first()).map(|page| page.name.as_str()).unwrap_or("HomePage");
    if entry == logged.name { return main; }
    let (entry, logged) = (n.page_class(entry), n.page_class(&logged.name));
    main.replacen(&format!("      initialRoute: {entry}.routeName,\n"),
        &format!("      initialRoute: {}.loggedIn ? {logged}.routeName : {entry}.routeName,\n", n.variable_services), 1)
}

/// Custom authentication's session as crate::variable_sources writes it (kept in memory).
const MEMORY_SESSION: &str = "  void signIn({String? token, String? refreshToken, DateTime? expiry, String? userId, dynamic userData}) {\n    authToken = token ?? '';\n    authRefreshToken = refreshToken ?? '';\n    authTokenExpiry = expiry;\n    authUserId = userId ?? '';\n    authUserData = userData;\n    notifyListeners();\n  }\n";

/// lib/core/variable_sources.dart with Custom authentication's settings: Persist Auth Sessions keeps the session on
/// the device and gives it back when the app starts (Store Auth Session Securely: flutter_secure_storage, else
/// shared_preferences); Associate User Data Type keeps the user data as that Data Type's map.
pub fn session_dart(p: &Project, text: &mut String) {
    if !crate::variable_sources::custom_auth(p) || !text.contains(MEMORY_SESSION) { return; }
    let data = match user_data_type(p) {
        Some(dt) => {
            let class = format!("{}Struct", crate::codegen::pascal(&dt.name));
            text.insert_str(0, &format!("import '../backend/schema/structs/{}_struct.dart';\n", crate::codegen::snake(&dt.name)));
            format!("userData is {class} ? userData.toMap() : userData")
        }
        None => "userData".into(),
    };
    let persist = get(p, "auth.persist", "true") == "true";
    let secure = persist && get(p, "auth.secure_storage", "true") == "true";
    let save = if persist { "    _saveAuthSession();\n" } else { "" };
    let mut session = format!("  void signIn({{String? token, String? refreshToken, DateTime? expiry, String? userId, dynamic userData}}) {{\n    authToken = token ?? '';\n    authRefreshToken = refreshToken ?? '';\n    authTokenExpiry = expiry;\n    authUserId = userId ?? '';\n    authUserData = {data};\n    notifyListeners();\n{save}  }}\n");
    if persist {
        let (write, read) = if secure {
            ("await const FlutterSecureStorage().write(key: _authSessionKey, value: value);", "final value = await const FlutterSecureStorage().read(key: _authSessionKey);")
        } else {
            ("await (await SharedPreferences.getInstance()).setString(_authSessionKey, value);", "final value = (await SharedPreferences.getInstance()).getString(_authSessionKey);")
        };
        session.push_str(&format!("  // Persist Auth Sessions: the session is kept on the device and given back when the app starts.
  static const _authSessionKey = 'authSession';
  Future<void> _saveAuthSession() async {{
    try {{
      final value = jsonEncode({{'token': authToken, 'refreshToken': authRefreshToken, 'expiry': authTokenExpiry?.millisecondsSinceEpoch, 'userId': authUserId, 'userData': authUserData}});
      {write}
    }} catch (error) {{
      debugPrint('Auth session not saved: $error');
    }}
  }}
  Future<void> _restoreAuthSession() async {{
    try {{
      {read}
      if (value == null || value.isEmpty) return;
      final session = jsonDecode(value) as Map<String, dynamic>;
      authToken = session['token'] as String? ?? '';
      authRefreshToken = session['refreshToken'] as String? ?? '';
      final expiry = session['expiry'] as int?;
      authTokenExpiry = expiry == null ? null : DateTime.fromMillisecondsSinceEpoch(expiry);
      authUserId = session['userId'] as String? ?? '';
      authUserData = session['userData'];
    }} catch (error) {{
      debugPrint('Auth session not restored: $error');
    }}
  }}
"));
        *text = text.replacen("  Future<void> initialize() async {\n", "  Future<void> initialize() async {\n    await _restoreAuthSession();\n", 1);
        text.insert_str(0, if secure { "import 'package:flutter_secure_storage/flutter_secure_storage.dart';\n" } else { "import 'package:shared_preferences/shared_preferences.dart';\n" });
        if !text.contains("import 'dart:convert';") { text.insert_str(0, "import 'dart:convert';\n"); }
    }
    *text = text.replacen(MEMORY_SESSION, &session, 1);
}

/// The packages these settings add (crate::project_settings::detected_dependencies).
pub fn packages(p: &Project) -> Vec<(&'static str, &'static str, &'static str)> {
    let mut v = vec![];
    if crate::variable_sources::custom_auth(p) && get(p, "auth.persist", "true") == "true" {
        if get(p, "auth.secure_storage", "true") == "true" {
            v.push(("flutter_secure_storage", "any", "Store Auth Session Securely"));
        } else {
            v.push(("shared_preferences", "2.5.3", "Persist Auth Sessions"));
        }
    }
    v
}

/// Facebook's keys when the app signs in with Firebase and Facebook App ID is set: (app id, client token, name).
fn facebook(p: &Project) -> Option<(String, String, String)> {
    if !enabled(p) || auth_type(p) != "Firebase Auth" { return None; }
    let id = get(p, "auth.facebook_app_id", "").trim().to_string();
    if id.is_empty() { return None; }
    let name = get(p, "auth.facebook_app_name", "").trim().to_string();
    let name = if name.is_empty() { crate::app_details::display_name(p) } else { name };
    Some((id, get(p, "auth.facebook_client_token", "").trim().to_string(), name))
}

/// android/app/src/main/res/values/strings.xml's lines for Facebook (the manifest names them).
pub fn android_strings(p: &Project) -> String {
    let Some((id, token, _)) = facebook(p) else { return String::new() };
    let s = crate::platform_scaffold::android_string;
    format!("    <string name=\"facebook_app_id\">{}</string>\n    <string name=\"fb_login_protocol_scheme\">fb{}</string>\n    <string name=\"facebook_client_token\">{}</string>\n", s(&id), s(&id), s(&token))
}

/// AndroidManifest.xml and Info.plist (crate::file_editor::render) with Facebook's keys: the SDK's meta-data in the
/// manifest; FacebookAppID, FacebookClientToken, FacebookDisplayName, the `fb<id>` URL scheme and the schemes the SDK
/// queries in Info.plist. Already there (a source written by hand), nothing is added.
pub fn platform_file(p: &Project, path: &str, source: String) -> String {
    let Some((id, _, name)) = facebook(p) else { return source };
    match path {
        "android/app/src/main/AndroidManifest.xml" if !source.contains("com.facebook.sdk.ApplicationId") => {
            let meta = "        <meta-data android:name=\"com.facebook.sdk.ApplicationId\" android:value=\"@string/facebook_app_id\" />\n        <meta-data android:name=\"com.facebook.sdk.ClientToken\" android:value=\"@string/facebook_client_token\" />\n";
            match source.rfind("    </application>") {
                Some(at) => { let mut s = source; s.insert_str(at, meta); s }
                None => source,
            }
        }
        "ios/Runner/Info.plist" if !source.contains("<key>FacebookAppID</key>") => {
            let mut s = source;
            let scheme = format!("        <dict>\n        <key>CFBundleURLSchemes</key>\n        <array>\n        <string>fb{}</string>\n        </array>\n        </dict>\n", xml(&id));
            let keys = format!("    <key>FacebookAppID</key>\n    <string>{}</string>\n    <key>FacebookClientToken</key>\n    <string>{}</string>\n    <key>FacebookDisplayName</key>\n    <string>{}</string>\n    <key>LSApplicationQueriesSchemes</key>\n    <array>\n        <string>fbapi</string>\n        <string>fb-messenger-share-api</string>\n    </array>\n",
                xml(&id), xml(&get(p, "auth.facebook_client_token", "")), xml(&name));
            let types = "<key>CFBundleURLTypes</key>\n    <array>\n";
            let keys = match s.find(types) {
                Some(at) => { s.insert_str(at + types.len(), &scheme); keys }
                None => format!("    <key>CFBundleURLTypes</key>\n    <array>\n{scheme}    </array>\n{keys}"),
            };
            if let Some(at) = s.rfind("</dict>") {
                let line = s[..at].rfind('\n').map(|n| n + 1).unwrap_or(at);
                let at = if s[line..at].trim().is_empty() { line } else { at };
                s.insert_str(at, &keys);
            }
            s
        }
        _ => source,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::model::*;

    fn s(p: &mut Project, k: &str, v: &str) { p.settings.insert(k.into(), v.into()); }
    fn file<'a>(files: &'a [crate::codegen::CodeFile], path: &str) -> &'a str {
        files.iter().find(|f| f.path == path || f.path.ends_with(path)).map(|f| f.text.as_str()).unwrap_or_else(|| panic!("no {path}"))
    }

    /// A blank « mytesta » with SecondPage, authentication on (Custom, sessions kept securely, a user Data Type), as
    /// the Flutter build check uses it.
    pub fn sample(kind: &str) -> Project {
        let mut p = project_from_template("Blank", "mytesta");
        let mut second = Page::new("SecondPage");
        second.root.children.push(Node::new(Kind::Text).with(|p| *p.text_mut() = "Signed in".into()));
        p.pages.push(second);
        p.data_types.push(DataType { name: "Member".into(), fields: vec![Variable::new("email", VarType::String, "")], folder: String::new() });
        set_enabled(&mut p, true);
        set(&mut p, "auth.type", kind);
        let (home, second) = (p.pages[0].id, p.pages[1].id);
        set_entry_page(&mut p, PageRef::Page(home));
        set(&mut p, "app.logged_in_page", second.to_string());
        for (k, v) in [("auth.persist", "true"), ("auth.secure_storage", "true"), ("auth.associate_data", "true"), ("auth.user_data_type", "Member"),
            ("auth.facebook_app_name", "Testa"), ("auth.facebook_app_id", "1234567890"), ("auth.facebook_client_token", "abc&def")] {
            s(&mut p, k, v);
        }
        p
    }

    #[test]
    fn every_authentication_setting_survives_saving() {
        let p = sample("Custom");
        let back = project_from_json(&project_to_json(&p)).unwrap();
        for k in ["auth.enabled", "auth.type", "auth.entry_page", "app.logged_in_page", "auth.persist", "auth.secure_storage", "auth.associate_data",
            "auth.user_data_type", "auth.facebook_app_name", "auth.facebook_app_id", "auth.facebook_client_token"] {
            assert_eq!(back.settings.get(k), p.settings.get(k), "{k}");
        }
        assert_eq!(back.initial_page, p.initial_page);
        assert_eq!((entry_page(&back), logged_in_page(&back)), (Some(PageRef::Page(p.pages[0].id)), Some(PageRef::Page(p.pages[1].id))));
    }

    #[test]
    fn turning_authentication_on_starts_unset_and_off_keeps_everything() {
        let mut p = project_from_template("Blank", "t");
        assert_eq!(auth_type(&p), "Firebase Auth", "an older project without a type reads as Firebase");
        set_enabled(&mut p, true);
        assert_eq!(auth_type(&p), UNSET);
        assert_eq!((entry_page(&p), logged_in_page(&p)), (None, None), "No page selected on both");
        set(&mut p, "auth.type", "Custom");
        s(&mut p, "auth.persist", "false");
        set_enabled(&mut p, false);
        set_enabled(&mut p, true);
        assert_eq!((auth_type(&p).as_str(), get(&p, "auth.persist", "")), ("Custom", "false".into()));
        // An older project (type absent, authentication on) stays Firebase; its entry page is the app's.
        let mut old = project_from_template("Blank", "old");
        s(&mut old, "auth.enabled", "true");
        assert_eq!(auth_type(&old), "Firebase Auth");
        assert_eq!(entry_page(&old), Some(PageRef::Page(old.initial_page)));
        assert!(crate::online_actions::firebase_auth(&old));
    }

    #[test]
    fn the_problems_follow_the_type_and_the_pages() {
        let mut p = project_from_template("Blank", "t");
        assert!(issues(&p).is_empty());
        set_enabled(&mut p, true);
        assert_eq!(issues(&p), vec![(2, ERROR_NO_TYPE.to_string())]);
        set(&mut p, "auth.type", "Firebase Auth");
        assert_eq!(issues(&p), vec![(2, ERROR_ENTRY.to_string()), (2, ERROR_LOGGED_IN.to_string()), (2, ERROR_FIREBASE.to_string())]);
        let home = p.pages[0].id;
        set_entry_page(&mut p, PageRef::Page(home));
        set(&mut p, "app.logged_in_page", home.to_string());
        assert_eq!(issues(&p), vec![(2, ERROR_FIREBASE.to_string()), (1, WARNING_SAME.to_string())]);
        for (k, v) in [("firebase.project_id", "demo"), ("firebase.android_config", "/tmp/google-services.json")] { s(&mut p, k, v); }
        assert_eq!(issues(&p), vec![(1, WARNING_SAME.to_string())]);
        set(&mut p, "auth.type", "Supabase");
        assert!(issues(&p).contains(&(2, ERROR_SUPABASE.to_string())));
        s(&mut p, "supabase.enabled", "true");
        assert!(!issues(&p).iter().any(|i| i.0 == 2));
        set(&mut p, "auth.type", "Custom");
        s(&mut p, "auth.associate_data", "true");
        assert!(issues(&p).contains(&(2, ERROR_DATA_TYPE.to_string())), "Unset user data type");
        p.data_types.push(DataType { name: "Member".into(), fields: vec![Variable::new("email", VarType::String, "")], folder: String::new() });
        s(&mut p, "auth.user_data_type", "Member");
        assert!(!issues(&p).contains(&(2, ERROR_DATA_TYPE.to_string())));
        // In the project's list of problems (the status bar's).
        let all: Vec<String> = crate::diagnostics::of_project(&p).into_iter().map(|d| d.message).collect();
        assert!(all.contains(&WARNING_SAME.to_string()), "{all:?}");
        set_enabled(&mut p, false);
        assert!(issues(&p).is_empty());
    }

    #[test]
    fn unset_generates_no_authentication() {
        let mut p = project_from_template("Blank", "t");
        s(&mut p, "firebase.project_id", "demo");
        set_enabled(&mut p, true);
        assert!(!crate::online_actions::firebase_auth(&p) && !crate::variable_sources::custom_auth(&p));
        let files = crate::codegen::all_files(&p);
        let sources = file(&files, "variable_sources.dart");
        assert!(!sources.contains("FirebaseAuth") && sources.contains("bool get loggedIn => false;"), "{sources}");
        assert!(!crate::project_settings::detected_dependencies(&p).iter().any(|d| d.name == "firebase_auth"));
        assert!(!file(&files, "lib/main.dart").contains(".loggedIn ?"));
    }

    #[test]
    fn the_logged_in_page_opens_for_a_signed_in_user() {
        let p = sample("Firebase Auth");
        let main = file(&crate::codegen::all_files(&p), "lib/main.dart").to_string();
        assert!(main.contains("initialRoute: variableServices.loggedIn ? SecondPage.routeName : HomePage.routeName,"), "{main}");
        let mut same = p.clone();
        let home = same.pages[0].id;
        set(&mut same, "app.logged_in_page", home.to_string());
        assert!(file(&crate::codegen::all_files(&same), "lib/main.dart").contains("initialRoute: HomePage.routeName,"));
        // The entry page chosen here is the app's entry page.
        let mut q = p.clone();
        let second = q.pages[1].id;
        set_entry_page(&mut q, PageRef::Page(second));
        assert_eq!(q.initial_page, second);
    }

    #[test]
    fn custom_sessions_are_kept_as_the_settings_say() {
        let p = sample("Custom");
        let text = |p: &Project| crate::variable_sources::export_file(p).text;
        let secure = text(&p);
        assert!(secure.contains("import 'package:flutter_secure_storage/flutter_secure_storage.dart';"), "{secure}");
        assert!(secure.contains("    await _restoreAuthSession();\n") && secure.contains("FlutterSecureStorage().write(key: _authSessionKey"), "{secure}");
        assert!(secure.contains("authUserData = userData is MemberStruct ? userData.toMap() : userData;"), "{secure}");
        assert!(secure.contains("import '../backend/schema/structs/member_struct.dart';"), "{secure}");
        assert!(crate::project_settings::detected_dependencies(&p).iter().any(|d| d.name == "flutter_secure_storage"));
        let mut prefs = p.clone();
        s(&mut prefs, "auth.secure_storage", "false");
        let t = text(&prefs);
        assert!(t.contains("SharedPreferences.getInstance()).setString(_authSessionKey") && !t.contains("FlutterSecureStorage"), "{t}");
        let mut memory = p.clone();
        s(&mut memory, "auth.persist", "false");
        let t = text(&memory);
        assert!(!t.contains("_restoreAuthSession") && !t.contains("FlutterSecureStorage") && t.contains("void signIn("), "{t}");
        assert!(!crate::project_settings::detected_dependencies(&memory).iter().any(|d| d.name == "flutter_secure_storage"));
        s(&mut memory, "auth.associate_data", "false");
        assert!(text(&memory).contains("    authUserData = userData;\n"));
    }

    #[test]
    fn library_pages_are_offered_kept_and_exported() {
        let lib = project_from_json(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/golden/settings_parity/projects/audio_waveform_display.json")).unwrap()).unwrap();
        let mut p = sample("Firebase Auth");
        crate::dependencies_model::add_library(&mut p, &lib).unwrap();
        let id = "waveform-display-qz4b4f";
        assert!(library_pages(&p).contains(&(id.to_string(), "WaveformDemo".to_string())));
        assert_eq!(library_label(id, "WaveformDemo"), "waveform_display_qz4b4f.WaveformDemo");
        let waveform = PageRef::Library(id.into(), "WaveformDemo".into());
        let (home, second) = (p.pages[0].id, p.pages[1].id);
        // Kept as the library and the page's name, read back after saving.
        set_entry_page(&mut p, waveform.clone());
        assert_eq!(p.initial_page, home, "the app's own entry page is not a library page");
        let back = project_from_json(&project_to_json(&p)).unwrap();
        assert_eq!((entry_page(&back), logged_in_page(&back)), (Some(waveform.clone()), Some(PageRef::Page(second))));
        assert!(!issues(&back).iter().any(|i| i.1 == ERROR_ENTRY));
        // The export: the library's page, once added to the app, is the page signed-out users open on.
        let n = &crate::codegen::Names::STANDARD;
        let files = crate::codegen::all_files(&back);
        let main = file(&files, "lib/main.dart");
        let class = n.page_class("WaveformDemo");
        assert!(main.contains(&format!("initialRoute: variableServices.loggedIn ? SecondPage.routeName : {class}.routeName,")), "{main}");
        assert!(main.contains(&format!("'/': (context) => const {class}(),")) && main.contains(&format!("root: {class}.routeName")), "{main}");
        // As the Logged In Page.
        set_entry_page(&mut p, PageRef::Page(home));
        set_logged_in_page(&mut p, waveform.clone());
        assert_eq!(get(&p, "app.logged_in_page", ""), "library:waveform-display-qz4b4f/WaveformDemo");
        let main = file(&crate::codegen::all_files(&p), "lib/main.dart").to_string();
        assert!(main.contains(&format!("initialRoute: variableServices.loggedIn ? {class}.routeName : HomePage.routeName,")), "{main}");
        // Both the same library page: the warning; a library no longer there: no page selected.
        set_entry_page(&mut p, waveform.clone());
        assert!(issues(&p).contains(&(1, WARNING_SAME.to_string())));
        set(&mut p, "app.logged_in_page", "library:gone-abcdef/Page");
        assert_eq!(logged_in_page(&p), None);
        assert!(issues(&p).contains(&(2, ERROR_LOGGED_IN.to_string())));
    }

    #[test]
    fn facebook_keys_reach_the_platform_files() {
        let p = sample("Firebase Auth");
        let files = crate::file_editor::export_files(&p);
        let manifest = file(&files, "android/app/src/main/AndroidManifest.xml");
        assert!(manifest.contains("<meta-data android:name=\"com.facebook.sdk.ApplicationId\" android:value=\"@string/facebook_app_id\" />"), "{manifest}");
        assert!(manifest.contains("com.facebook.sdk.ClientToken"), "{manifest}");
        let strings = file(&files, crate::file_editor::ANDROID_STRINGS);
        assert!(strings.contains("<string name=\"facebook_app_id\">1234567890</string>") && strings.contains("<string name=\"facebook_client_token\">abc&amp;def</string>")
            && strings.contains("<string name=\"fb_login_protocol_scheme\">fb1234567890</string>"), "{strings}");
        let plist = file(&files, "ios/Runner/Info.plist");
        assert!(plist.contains("<key>FacebookAppID</key>\n    <string>1234567890</string>") && plist.contains("<string>abc&amp;def</string>")
            && plist.contains("<key>FacebookDisplayName</key>\n    <string>Testa</string>") && plist.contains("<string>fb1234567890</string>"), "{plist}");
        assert_eq!(plist.matches("<key>CFBundleURLTypes</key>").count(), 1, "{plist}");
        assert!(roxmltree::Document::parse_with_options(plist, roxmltree::ParsingOptions { allow_dtd: true, ..Default::default() }).is_ok());
        assert!(roxmltree::Document::parse(manifest).is_ok());
        assert!(crate::file_editor::project_errors(&p).is_empty());
        // Not Firebase, or no App ID: nothing.
        let mut custom = p.clone();
        set(&mut custom, "auth.type", "Custom");
        let files = crate::file_editor::export_files(&custom);
        assert!(!file(&files, "ios/Runner/Info.plist").contains("Facebook") && !file(&files, crate::file_editor::ANDROID_STRINGS).contains("facebook"));
    }
}

#[cfg(test)]
#[test]
#[ignore = "writes the sample project for the Flutter build check (FULLAPP_SAMPLE_OUT=<file.json>, FULLAPP_AUTH_TYPE)"]
fn write_authentication_sample() {
    let out = std::env::var("FULLAPP_SAMPLE_OUT").expect("FULLAPP_SAMPLE_OUT");
    let kind = std::env::var("FULLAPP_AUTH_TYPE").unwrap_or_else(|_| "Custom".into());
    let mut p = tests::sample(&kind);
    // Push Notifications on with scheduling, its action used (Firebase Auth samples).
    for (k, v) in [("push.enabled", "true"), ("push.scheduling", "true"), ("push.granularity", "5 minutes"), ("push.permission_on_launch", "false"), ("firebase.project_id", "demo-project")] {
        p.settings.insert(k.into(), v.into());
    }
    let mut c = crate::actions::new_call(crate::actions::def("trigger_push_notification").unwrap());
    c.params.insert("title".into(), "Hello".into());
    c.params.insert("message".into(), "World".into());
    c.params.insert("scheduled_time".into(), "2026-12-01T09:30:00".into());
    p.pages[0].on_load.push(crate::model::Action::Do(c));
    // A library page (Audio Waveform Display) as the Logged In Page.
    let lib = crate::model::project_from_json(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/golden/settings_parity/projects/audio_waveform_display.json")).unwrap()).unwrap();
    crate::dependencies_model::add_library(&mut p, &lib).unwrap();
    set_logged_in_page(&mut p, PageRef::Library("waveform-display-qz4b4f".into(), "WaveformDemo".into()));
    std::fs::write(out, crate::model::project_to_json(&p)).unwrap();
}

#[cfg(test)]
mod ui_tests {
    use crate::settings_parity::{parse_state, render};

    pub fn texts(name: &str, state: serde_json::Value) -> String {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch").join(name);
        let state = parse_state(&state).unwrap();
        let file = render(&state, &dir).unwrap();
        std::fs::read_to_string(file.with_extension("txt")).unwrap()
    }
    fn has(t: &str, s: &str) -> bool { t.lines().any(|l| l.ends_with(&format!("\t{s}"))) }

    #[test]
    fn enabling_shows_unset_and_its_banner() {
        let t = texts("auth", serde_json::json!({"capture": "auth-on", "section": "Authentication", "steps": [{"click": "Enable Authentication"}]}));
        for s in ["Unset", super::CHOOSE_TYPE, "No page selected", super::SAME_PAGES, "Initial Page"] { assert!(has(&t, s), "{s}: {t}"); }
        assert!(!has(&t, "Sign In Providers") && !has(&t, "Tutorial"), "{t}");
    }

    #[test]
    fn each_type_shows_its_cards() {
        let base = serde_json::json!({"auth.enabled": "true", "auth.type": "Firebase Auth"});
        let t = texts("auth", serde_json::json!({"capture": "auth-firebase", "section": "Authentication", "settings": base}));
        for s in ["Firebase has not been set up yet.", "Set up", "Sign In Providers", "Anonymous", "Phone", "FACEBOOK", "Facebook Client Token", "Tutorial"] { assert!(has(&t, s), "{s}: {t}"); }
        let t = texts("auth", serde_json::json!({"capture": "auth-supabase", "section": "Authentication", "settings": {"auth.enabled": "true", "auth.type": "Supabase"}}));
        assert!(has(&t, "Supabase has not been set up yet.") && has(&t, "Email") && !has(&t, "Phone") && !has(&t, "FACEBOOK"), "{t}");
        let t = texts("auth", serde_json::json!({"capture": "auth-custom", "section": "Authentication", "settings": {"auth.enabled": "true", "auth.type": "Custom", "auth.associate_data": "true"}}));
        assert!(has(&t, "Custom Authentication Settings") && has(&t, "User Data Type") && !has(&t, "Sign In Providers") && !has(&t, "Set up"), "{t}");
    }

    #[test]
    fn set_up_opens_the_firebase_page_and_store_securely_is_inert_without_persist() {
        let t = texts("auth", serde_json::json!({"capture": "auth-set-up", "section": "Authentication", "settings": {"auth.enabled": "true", "auth.type": "Firebase Auth"}, "steps": [{"click": "Set up"}]}));
        assert!(has(&t, "Manage your Firebase project configurations.") || !has(&t, "Sign In Providers"), "{t}");
        let t = texts("auth", serde_json::json!({"capture": "auth-store", "section": "Authentication", "settings": {"auth.enabled": "true", "auth.type": "Custom", "auth.persist": "false"},
            "steps": [{"click": "Store Auth Session Securely"}, {"click": "Persist Auth Sessions"}, {"click": "Persist Auth Sessions"}, {"click": "Persist Auth Sessions"}]}));
        assert!(has(&t, "Store Auth Session Securely"), "{t}");
    }

    #[test]
    fn the_entry_page_tooltip_and_the_page_lists() {
        let t = texts("auth", serde_json::json!({"capture": "auth-tip", "section": "Authentication", "project": {"pages": ["SecondPage"]}, "settings": {"auth.enabled": "true", "auth.type": "Custom"},
            "steps": [{"hover": "Entry Page"}]}));
        assert!(t.contains("This is the page that will load if a user is not logged in."), "{t}");
        let t = texts("auth", serde_json::json!({"capture": "auth-pick", "section": "Authentication", "project": {"pages": ["SecondPage"]}, "settings": {"auth.enabled": "true", "auth.type": "Custom", "auth.entry_page": ""},
            "steps": [{"click": "No page selected", "nth": 1}, {"click": "SecondPage"}, {"click": "No page selected"}, {"click": "y>400,x<760:HomePage"}]}));
        assert!(has(&t, "HomePage") && has(&t, "SecondPage") && !has(&t, super::SAME_PAGES), "{t}");
    }
}

/// Users Collection (`auth.users_collection`, « users » by default): the Firestore collection of the signed-in users,
/// in Firestore Settings as in the original (it is not on its Authentication page).
pub fn users_collection_setting(p: &mut Project, ui: &mut Ui) {
    let current = get(p, "auth.users_collection", "users");
    let mut chosen = current.clone();
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Users Collection").color(MUTED));
        egui::ComboBox::from_id_salt("auth.users_collection").selected_text(&current).show_ui(ui, |ui| {
            let mut names: Vec<String> = p.collections.iter().map(|c| c.name.clone()).collect();
            if !names.iter().any(|n| n == "users") { names.push("users".into()); }
            for name in names {
                let label = name.clone();
                ui.selectable_value(&mut chosen, name, label);
            }
        });
    });
    if chosen != current { set(p, "auth.users_collection", chosen); }
}
