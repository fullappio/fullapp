//! PROJECT SETUP › Permissions as FlutterFlow Studio 7.2.44 draws it, measured on its captures
//! (evidence/settings-parite-20261121/flutterflow/02-project-setup/05-permissions, 1600×1000): the two guideline
//! links, the table of the nine permissions (a switch, the name bold when on, a message field that grows with its
//! text), the inline « Custom » form of « + Add Permission » and the custom permissions under the table.
//!
//! The settings are the project's, under the keys the earlier pages and the FlutterFlow import already use:
//! `perm.<Name>` ("true"/"false"), `perm.<Name>.message`, and `perm.custom` (rows `[name, iOS key, Android name,
//! message, max SDK]`). Their effect on the export is `project_settings::permissions` (AndroidManifest.xml,
//! Info.plist, the Podfile's permission_handler macros, InfoPlist.strings); the missing messages are listed in the
//! Issues panel by `issues` (crate::diagnostics).
//!
//! Where FullApp does better than the original (same look): Add refuses a custom permission without a name or a
//! message, a message can be emptied (the field stays red with its warning, Issues lists the permission), a custom
//! permission opens in the same form when clicked, and the bin's deletion is undone by Undo like any change.
use crate::app::FlowApp;
use crate::setup_kit::flow::*;
use crate::settings::{get, rows, set_rows};
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui};

/// The table's rows: the key in the project's settings and the name shown (« Biometrics » is Face ID's).
pub const ROWS: &[(&str, &str)] = &[
    ("Bluetooth", "Bluetooth"), ("Face ID", "Biometrics"), ("Calendar", "Calendar"),
    ("Camera", "Camera"), ("Contacts", "Contacts"), ("Location", "Location"),
    ("Microphone", "Microphone"), ("Notifications", "Notifications"), ("Photo Library", "Photo Library"),
];

// The original's PermissionGuidelineButton links (dart-integrations objs: off_10 of each button).
pub const IOS_GUIDELINES: &str = "https://developer.apple.com/design/human-interface-guidelines/patterns/accessing-private-data/#requesting-permission";
pub const PLAY_GUIDELINES: &str = "https://developer.android.com/guide/topics/permissions/overview";

pub const SUBTITLE_TEXT: &str = "Edit the permissions requested by your app.";
pub const HINT: &str = "Enter a permission message";
pub const TIP_MESSAGE: &str = "Add translations for these messages in the Languages tab.";
pub const TIP_CUSTOM: &str = "Add custom permission types for iOS and/or Android. At least one of the permission names must be provided, along with a message.";
pub const TIP_IOS_KEY: &str = "The iOS permission usage description key.\n\nExamples: NSCameraUsageDescription, NSContactsUsageDescription.";
pub const TIP_ANDROID_NAME: &str = "The permission name that will appear in your AndroidManifest.xml.\n\nExamples: CAMERA, READ_CONTACTS.";
pub const TIP_REQUIRED: &str = "A feature of this project asks for this permission: it stays on while the feature is used.";
pub const ANDROID_PREFIX: &str = "android.permission.";

// Messages: the original's, and FullApp's where the original had none (it added an empty permission instead).
pub const EMPTY_MESSAGE: &str = "Permissions message cannot be empty";
pub const IOS_MESSAGE_REQUIRED: &str = "A message is required for iOS permissions";
pub const ANDROID_MESSAGE_REQUIRED: &str = "A message is required for Android permissions";
pub const MESSAGE_REQUIRED: &str = "A permission message is required";
pub const NAME_REQUIRED: &str = "Enter an iOS permission key or an Android permission name";
pub const ANDROID_INVALID: &str = "Enter a permission name after the last dot";
pub const ADDED: &str = "Added custom permission!";

// Geometry measured on the captures (from the content's left edge x = 409 and the table card's edges).
const NAME_X: f32 = 58.0; // the permission's name (467)
const SWITCH_X: f32 = 16.0; // the switch (425)
const MESSAGE_X: f32 = 283.0; // the message column (692)
const MESSAGE_W: f32 = 650.0;
const HEAD: f32 = 37.0; // the header band
const PAD: f32 = 8.5; // between the header band and the first row, the last row and the card's bottom
const LINE: f32 = 16.0; // a message's lines
/// The toast's edge (sampled: a green tint), the chip's hover fill.
const TOAST_BORDER: Color32 = Color32::from_rgb(0x31, 0x4B, 0x4E);
const CHIP_HOVER: Color32 = Color32::from_rgb(0x1C, 0x1F, 0x24);
const LUCIDE_INFO: char = '\u{e0f9}';
const LUCIDE_PLUS: char = '\u{e13d}';

// ------------------------------------------------------------------------------------------------ the settings

pub fn on_key(key: &str) -> String { format!("perm.{key}") }
pub fn message_key(key: &str) -> String { format!("perm.{key}.message") }

/// The custom permissions, each row `[name, iOS key, Android name, message, max SDK]` (shorter rows of older
/// projects padded).
pub fn customs(p: &crate::model::Project) -> Vec<Vec<String>> {
    rows(p, "perm.custom").into_iter().map(|mut r| { r.resize(r.len().max(5), String::new()); r }).collect()
}

/// An iOS key: letters and digits (the original drops spaces and punctuation as they are typed).
pub fn ios_char(c: char) -> bool { c.is_ascii_alphanumeric() }
/// An Android name: letters, digits, the dots of its package and the underscores of « READ_CONTACTS ».
pub fn android_char(c: char) -> bool { c.is_ascii_alphanumeric() || c == '.' || c == '_' }

/// The Android name a custom permission asks for: empty when the field holds only « android.permission. ».
pub fn android_name(s: &str) -> &str {
    let s = s.trim();
    if s == ANDROID_PREFIX || s == ANDROID_PREFIX.trim_end_matches('.') { "" } else { s }
}

/// The custom permission being added (`editing` None) or changed (`editing` its row).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Form {
    pub editing: Option<usize>,
    pub ios: String,
    pub android: String,
    pub message: String,
    pub name_error: Option<&'static str>,
    pub android_error: Option<&'static str>,
    pub message_error: Option<&'static str>,
}

impl Form {
    /// A new one: the Android name starts with its prefix, as in the original.
    pub fn new() -> Self { Form { android: ANDROID_PREFIX.into(), ..Default::default() } }
    /// Row `index` of the custom permissions, to change it.
    pub fn of(row: &[String], index: usize) -> Self {
        let cell = |i: usize| row.get(i).cloned().unwrap_or_default();
        let android = cell(2);
        Form {
            editing: Some(index), ios: cell(1),
            android: if android.trim().is_empty() { ANDROID_PREFIX.into() } else { android },
            message: cell(3), ..Default::default()
        }
    }
    /// What stops it being added: at least one name (the iOS key, or an Android name past its prefix that doesn't
    /// end with a dot) and a message, each said under its field.
    pub fn validate(&mut self) -> bool {
        let ios = self.ios.trim();
        let android = android_name(&self.android);
        let android_bad = !android.is_empty() && (android.ends_with('.') || android.starts_with('.') || android.contains(".."));
        self.android_error = android_bad.then_some(ANDROID_INVALID);
        self.name_error = (ios.is_empty() && android.is_empty()).then_some(NAME_REQUIRED);
        self.message_error = self.message.trim().is_empty().then_some(if !ios.is_empty() {
            IOS_MESSAGE_REQUIRED
        } else if !android.is_empty() { ANDROID_MESSAGE_REQUIRED } else { MESSAGE_REQUIRED });
        self.name_error.is_none() && self.android_error.is_none() && self.message_error.is_none()
    }
}

/// Adds the form's permission (or changes the row it edits) when it is valid; whether it did.
pub fn commit(p: &mut crate::model::Project, form: &mut Form) -> bool {
    if !form.validate() { return false; }
    let mut all = customs(p);
    let android = android_name(&form.android).to_string();
    let mut row = vec!["Custom".to_string(), form.ios.trim().to_string(), android, form.message.clone(), String::new()];
    match form.editing.filter(|i| *i < all.len()) {
        Some(i) => {
            // The name and max SDK an import gave it stay.
            row[0] = all[i][0].clone();
            row[4] = all[i][4].clone();
            all[i] = row;
        }
        None => all.push(row),
    }
    set_rows(p, "perm.custom", &all);
    true
}

/// Removes custom permission `index` (Undo puts it back, as any change of the project).
pub fn delete(p: &mut crate::model::Project, index: usize) {
    let mut all = customs(p);
    if index < all.len() {
        all.remove(index);
        set_rows(p, "perm.custom", &all);
    }
}

/// Whether permission `key` is on: turned on, or asked for by a feature of the project (`required_permissions`).
pub fn is_on(p: &crate::model::Project, key: &str, required: &[&str]) -> bool {
    required.contains(&key) || get(p, &on_key(key), "false") == "true"
}

/// The table's rows: the nine of the original, then a permission of the earlier pages (`PERMISSION_NAMES`) a project
/// still has on, by its name.
pub fn table(p: &crate::model::Project) -> Vec<(&'static str, &'static str)> {
    let mut all: Vec<(&str, &str)> = ROWS.to_vec();
    for key in crate::project_settings::PERMISSION_NAMES {
        if !ROWS.iter().any(|(k, _)| k == key) && get(p, &on_key(key), "false") == "true" { all.push((key, key)); }
    }
    all
}

/// The Issues panel's errors of this page (FlutterFlow's « Permissions — Permission message is missing for …. Tap
/// to add a message. »), with the table's names (the original said « Biometric » there), and a custom permission
/// without its message (the export leaves it out).
pub fn issues(p: &crate::model::Project) -> Vec<String> {
    let mut v = vec![];
    for (key, label) in table(p) {
        if get(p, &on_key(key), "false") == "true" && get(p, &message_key(key), "").trim().is_empty() {
            v.push(format!("Permission message is missing for {label}. Tap to add a message."));
        }
    }
    for row in customs(p) {
        // The message is iOS's usage description: an Android-only permission has none to give.
        if row[1].trim().is_empty() { continue; }
        let name = row[1].trim();
        if row[3].trim().is_empty() {
            v.push(format!("Permission message is missing for {name}. Tap to add a message."));
        }
    }
    v
}

// ------------------------------------------------------------------------------------------------ the pieces

/// The original's tooltip under its target, centred on it (16 between lines, `pad` inside the edge left and right).
fn tip_below(ui: &Ui, id: Id, target: Rect, tip_text: &str, pad: f32, gap: f32) {
    let hovered = ui.rect_contains_pointer(target) && ui.ctx().dragged_id().is_none();
    let since_id = id.with("tip-since");
    let now = ui.input(|i| i.time);
    if !hovered { ui.ctx().data_mut(|d| d.remove::<f64>(since_id)); return; }
    let since = ui.ctx().data_mut(|d| *d.get_temp_mut_or_insert_with(since_id, || now));
    if now - since < 0.5 { ui.ctx().request_repaint(); return; }
    let mut job = egui::text::LayoutJob::simple(tip_text.to_string(), body(TIP), TEXT, 279.0);
    for s in &mut job.sections { s.format.line_height = Some(LINE); }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let size = vec2(galley.size().x + 2.0 * pad, galley.size().y + 10.5);
    let screen = ui.ctx().content_rect();
    let x = (target.center().x - size.x / 2.0).clamp(screen.left() + 4.0, screen.right() - size.x - 4.0);
    let rect = Rect::from_min_size(pos2(x.round(), (target.bottom() + gap).round()), size);
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, id.with("tip")));
    painter.add(egui::epaint::Shadow { offset: [0, 2], blur: 8, spread: 0, color: Color32::from_black_alpha(90) }.as_shape(rect, 4));
    painter.rect(rect, 4, PANEL, Stroke::new(1.0, TIP_BORDER), StrokeKind::Inside);
    painter.galley(rect.min + vec2(pad, 5.0), galley, TEXT);
}

/// An « ⓘ » centred at `center` (lit when hovered), its tooltip under it; its rect.
fn info_below(ui: &Ui, center: egui::Pos2, id: Id, tooltip: &str) -> Rect {
    let hovered = ui.rect_contains_pointer(Rect::from_center_size(center, vec2(16.0, 16.0)));
    let r = text(ui, center, Align2::CENTER_CENTER, &LUCIDE_INFO.to_string(), lucide(13.0), if hovered { TEXT } else { MUTED });
    tip_below(ui, id, r.expand(2.0), tooltip, 8.0, 6.0);
    r
}

/// A guideline link: setup_kit::flow's chip, the original's fainter hover; clicked.
fn guideline(ui: &mut Ui, x: f32, cy: f32, label_text: &str, id: Id) -> (Rect, bool) {
    let galley = ui.painter().layout_no_wrap(label_text.to_string(), bold(11.6), TEXT);
    let rect = Rect::from_min_size(pos2(x, cy - 12.0), vec2(galley.size().x + 34.0, 24.0));
    let resp = ui.interact(rect, id, Sense::click());
    let p = ui.painter();
    p.rect(rect, 12, if resp.hovered() { CHIP_HOVER } else { Color32::TRANSPARENT }, Stroke::new(1.0, CHIP_BORDER), StrokeKind::Inside);
    p.text(pos2(rect.left() + 14.0, cy), Align2::CENTER_CENTER, LUCIDE_BOOK_OPEN.to_string(), lucide(11.5), TEXT);
    p.galley(pos2(rect.left() + 24.0, cy - galley.size().y / 2.0), galley, TEXT);
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    (rect, resp.clicked())
}

/// The header: « Permissions », its two guideline links, the subtitle (setup_kit::flow::header's measures).
fn header(ui: &mut Ui, x: f32) {
    space(ui, 28.5);
    let r = row(ui, 25.0);
    let t = text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, "Permissions", bold(TITLE), TEXT);
    let (ios, clicked) = guideline(ui, t.right() + 10.5, r.center().y, "iOS Guidelines", Id::new("perm-ios-guidelines"));
    if clicked { ui.ctx().open_url(egui::OpenUrl::new_tab(IOS_GUIDELINES)); }
    let (_, clicked) = guideline(ui, ios.right() + 8.5, r.center().y, "Play Store Guidelines", Id::new("perm-play-guidelines"));
    if clicked { ui.ctx().open_url(egui::OpenUrl::new_tab(PLAY_GUIDELINES)); }
    space(ui, 4.0);
    let r = row(ui, 17.0);
    text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, SUBTITLE_TEXT, body(SUBTITLE), MUTED);
}

/// The height of a message's text wrapped in a field `width` wide.
fn lines_height(ui: &Ui, s: &str, width: f32) -> f32 {
    paragraph_height(ui, if s.is_empty() { " " } else { s }, body(BODY), width - 20.0, LINE).max(LINE)
}
/// A message field's height: 32, or its lines and 4 above and under.
fn message_height(ui: &Ui, s: &str, width: f32) -> f32 { (lines_height(ui, s, width) + 8.0).max(FIELD) }

/// The message field: setup_kit::flow::edit_with's, its lines 16 apart, a single line centred (the original's
/// TextFormField growing with its text).
fn message_field(ui: &mut Ui, rect: Rect, id: Id, saved: &str, border: Border) -> Edit {
    let draft_id = id.with("draft");
    let mut text = ui.ctx().data(|d| d.get_temp::<String>(draft_id)).unwrap_or_else(|| saved.to_string());
    let focused_before = ui.memory(|m| m.has_focus(id));
    field_frame(ui, rect, focused_before, border);
    // A single line centred (8 above it), several 6 under the top (the original's glyphs, measured).
    let lines = lines_height(ui, &text, rect.width());
    let top = (rect.height() - lines) / 2.0 + if lines > LINE { 2.0 } else { 0.0 };
    let mut layouter = |ui: &Ui, buf: &dyn egui::TextBuffer, wrap: f32| {
        let mut job = egui::text::LayoutJob::simple(buf.as_str().to_string(), body(BODY), TEXT, wrap);
        for s in &mut job.sections { s.format.line_height = Some(LINE); }
        ui.fonts_mut(|f| f.layout_job(job))
    };
    let te = egui::TextEdit::multiline(&mut text).id(id).frame(false).desired_rows(1)
        .margin(egui::Margin { left: 10, right: 10, top: top.round() as i8, bottom: 0 })
        .font(body(BODY)).text_color(TEXT).hint_text(egui::RichText::new(HINT).color(MUTED).font(body(BODY)))
        .layouter(&mut layouter);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Min)));
    let resp = child.add_sized(rect.size(), te);
    let focused = resp.has_focus();
    let left = resp.lost_focus();
    // Every change is saved: the draft lives only while the field has the focus, so a value Undo gives back shows.
    if focused {
        ui.ctx().data_mut(|d| d.insert_temp(draft_id, text.clone()));
    } else {
        ui.ctx().data_mut(|d| d.remove::<String>(draft_id));
    }
    Edit { text, changed: resp.changed(), left, enter: false, focused }
}

/// The toast of « Added custom permission! » (the original's: 360 wide at least, its edge green, 16 from the
/// window's right, 44 from its bottom), 3 seconds.
fn draw_toast(ctx: &egui::Context) {
    let id = Id::new("perm-toast");
    let Some((message, since)) = ctx.data(|d| d.get_temp::<(String, f64)>(id)) else { return };
    let now = ctx.input(|i| i.time);
    if now - since > 3.0 { ctx.data_mut(|d| d.remove::<(String, f64)>(id)); return; }
    ctx.request_repaint();
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, id.with("layer")));
    let galley = painter.layout_no_wrap(message, body(BODY), TEXT);
    let screen = ctx.content_rect();
    let size = vec2((galley.size().x + 52.0).max(360.0), 44.0);
    let rect = Rect::from_min_size(pos2(screen.right() - size.x - 16.0, screen.bottom() - size.y - 44.0), size);
    painter.add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(90) }.as_shape(rect, 8));
    painter.rect(rect, 8, PANEL, Stroke::new(1.0, TOAST_BORDER), StrokeKind::Inside);
    painter.text(pos2(rect.left() + 20.0, rect.center().y), Align2::CENTER_CENTER, crate::app::LUCIDE_CIRCLE_CHECK.to_string(), lucide(14.0), crate::app::GREEN);
    painter.galley(pos2(rect.left() + 37.5, rect.center().y - galley.size().y / 2.0), galley, TEXT);
}
fn toast(ctx: &egui::Context, message: &str) {
    let now = ctx.input(|i| i.time);
    ctx.data_mut(|d| d.insert_temp(Id::new("perm-toast"), (message.to_string(), now)));
}

// ------------------------------------------------------------------------------------------------ the page

fn form_id() -> Id { Id::new("perm-custom-form") }
const FORM_FIELDS: [&str; 3] = ["perm-form-ios", "perm-form-android", "perm-form-message"];
/// The form's fields forget what they were typing (a new form opens with its own values).
fn clear_drafts(ctx: &egui::Context) {
    for name in FORM_FIELDS { ctx.data_mut(|d| d.remove::<String>(Id::new(name).with("draft"))); }
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    crate::setup_kit::flow::page(ui, "permissions-scroll", |ui, card, x| content(app, ui, card, x));
    draw_toast(ui.ctx());
}

fn content(app: &mut FlowApp, ui: &mut Ui, card: Rect, x: f32) {
    header(ui, x);
    space(ui, 17.0);
    let right = card.right() - INSET;
    let top = ui.cursor().min.y;
    // The header band: « Permission », « Permission Message ⓘ » (its tooltip under it).
    let band = Rect::from_min_max(pos2(x, top), pos2(right, top + HEAD));
    row(ui, HEAD);
    ui.painter().rect_filled(band, egui::CornerRadius { nw: 10, ne: 10, sw: 0, se: 0 }, MENU_HIGHLIGHT);
    let cy = band.center().y + 1.5;
    text(ui, pos2(x + NAME_X, cy), Align2::LEFT_CENTER, "Permission", body(NOTE), MUTED);
    let m = text(ui, pos2(x + MESSAGE_X, cy), Align2::LEFT_CENTER, "Permission Message", body(NOTE), MUTED);
    info_below(ui, pos2(m.right() + 15.0, cy), Id::new("perm-tip-message"), TIP_MESSAGE);
    space(ui, PAD);
    let required = crate::project_settings::required_permissions(&app.project);
    for (key, label) in table(&app.project) {
        permission_row(app, ui, x, key, label, &required);
    }
    let mut form: Option<Form> = ui.ctx().data(|d| d.get_temp::<Option<Form>>(form_id())).flatten();
    let all = customs(&app.project);
    let mut remove = None;
    for (index, r) in all.iter().enumerate() {
        if form.as_ref().is_some_and(|f| f.editing == Some(index)) {
            custom_form(app, ui, x, right, &mut form);
        } else if let Some(action) = custom_row(ui, x, right, index, r) {
            match action {
                RowAction::Edit => form = Some(Form::of(r, index)),
                RowAction::Delete => remove = Some(index),
            }
        }
    }
    if form.as_ref().is_some_and(|f| f.editing.is_none_or(|i| i >= all.len())) {
        custom_form(app, ui, x, right, &mut form);
    }
    space(ui, PAD);
    let bottom = ui.cursor().min.y;
    card_frame(ui, Rect::from_min_max(pos2(x, top), pos2(right, bottom)));
    if let Some(index) = remove {
        delete(app.project.scope(), index);
        form = None;
    }
    let before = ui.ctx().data(|d| d.get_temp::<Option<Form>>(form_id())).flatten();
    if form.as_ref().map(|f| f.editing) != before.as_ref().map(|f| f.editing) { clear_drafts(ui.ctx()); }
    space(ui, 16.5);
    let r = row(ui, FIELD);
    if button(ui, Rect::from_min_size(pos2(x, r.top()), vec2(150.0, FIELD)), LUCIDE_PLUS, "Add Permission", Id::new("perm-add")) {
        form = Some(Form::new());
        clear_drafts(ui.ctx());
    }
    space(ui, 3.0);
    ui.ctx().data_mut(|d| d.insert_temp(form_id(), form));
}

/// A permission: its switch, its name (bold when on), its message (red, with « Permissions message cannot be
/// empty », once a message it had is emptied).
fn permission_row(app: &mut FlowApp, ui: &mut Ui, x: f32, key: &str, label: &str, required: &[&str]) {
    let p = app.project.scope();
    let forced = required.contains(&key);
    let value = is_on(p, key, required);
    let id = Id::new(("perm-message", key));
    let saved = get(p, &message_key(key), "");
    let shown = draft(ui, id, &saved);
    // A message once there and now empty (emptied, or taken back by Undo) is said empty, as the original does.
    let had_id = id.with("had");
    if !shown.trim().is_empty() { ui.ctx().data_mut(|d| d.insert_temp(had_id, true)); }
    let empty_error = shown.trim().is_empty() && ui.ctx().data(|d| d.get_temp::<bool>(had_id).unwrap_or(false));
    let field_h = message_height(ui, &shown, MESSAGE_W);
    let r = row(ui, field_h + 20.0 + if empty_error { 22.0 } else { 0.0 });
    let cy = r.center().y;
    let track = Rect::from_min_size(pos2(x + SWITCH_X, cy - 8.5), vec2(30.0, 17.0));
    switch(ui, track, value);
    let font = if value { semibold(BODY) } else { body(BODY) };
    let l = text(ui, pos2(x + NAME_X, cy), Align2::LEFT_CENTER, label, font, if value { TEXT } else { MUTED });
    let resp = ui.interact(track.union(l).expand2(vec2(2.0, 4.0)), Id::new(("perm-switch", key)), Sense::click());
    if forced { tip_below(ui, Id::new(("perm-required", key)), l, TIP_REQUIRED, 8.0, 6.0); }
    if resp.hovered() && !forced { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() && !forced { set(p, &on_key(key), (!value).to_string()); }
    let field = Rect::from_min_size(pos2(x + MESSAGE_X, r.top() + 10.0), vec2(MESSAGE_W, field_h));
    let e = message_field(ui, field, id, &saved, if empty_error { Border::Error } else { Border::Normal });
    if e.changed { set(p, &message_key(key), e.text.clone()); }
    if empty_error {
        text(ui, pos2(field.left() + 10.0, field.bottom() + 16.0), Align2::LEFT_CENTER, EMPTY_MESSAGE, body(NOTE), ERROR_TEXT);
    }
}

enum RowAction { Edit, Delete }

/// A custom permission as the original lists it: « Custom », then each name it has and its message (a muted label
/// over the value), the bin at the right; a click elsewhere on it opens it in the form.
fn custom_row(ui: &mut Ui, x: f32, right: f32, index: usize, r: &[String]) -> Option<RowAction> {
    let fields: Vec<(&str, &str)> = [("iOS Permission Key", r[1].trim()), ("Android Permission Name", r[2].trim()), ("Permission Message", r[3].as_str())]
        .into_iter().filter(|(_, v)| !v.trim().is_empty()).collect();
    let content = (52.0 + 50.0 * (fields.len().max(1) - 1) as f32).max(64.0);
    space(ui, 8.0);
    let area = row(ui, content);
    space(ui, 6.0);
    let id = Id::new(("perm-custom-row", index));
    let hit = ui.interact(area, id, Sense::click());
    text(ui, pos2(x + NAME_X, area.top() + 16.0), Align2::LEFT_CENTER, "Custom", semibold(BODY), TEXT);
    for (k, (name, value)) in fields.iter().enumerate() {
        let y = area.top() + 15.0 + 50.0 * k as f32;
        text(ui, pos2(x + MESSAGE_X, y), Align2::LEFT_CENTER, name, body(NOTE), MUTED);
        let w = right - 60.0 - (x + MESSAGE_X);
        let mut job = egui::text::LayoutJob::simple_singleline(value.to_string(), body(BODY), TEXT);
        job.wrap = egui::text::TextWrapping { max_width: w, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
        let galley = ui.painter().layout_job(job);
        ui.painter().galley(pos2(x + MESSAGE_X, y + 20.0 - galley.size().y / 2.0), galley, TEXT);
    }
    if hit.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    let bin = icon_button(ui, pos2(right - 38.0, area.center().y), 32.0, crate::app::LUCIDE_TRASH, 14.0, id.with("bin"), None);
    let bin_rect = Rect::from_center_size(pos2(right - 38.0, area.center().y), vec2(32.0, 32.0));
    tip_below(ui, id.with("bin-tip"), bin_rect, "Delete permission", 10.0, 8.0);
    if bin { return Some(RowAction::Delete); }
    (hit.clicked() && !ui.rect_contains_pointer(bin_rect)).then_some(RowAction::Edit)
}

/// A label (with its ⓘ) over a field the form's width, its error under it; the field's edit.
#[allow(clippy::too_many_arguments)]
fn form_field(ui: &mut Ui, x: f32, right: f32, label_text: &str, tooltip: Option<&str>, id: Id, value: &str, hint: &str,
    allow: fn(char) -> bool, error: Option<&str>) -> Edit {
    let r = row(ui, 0.0);
    let cy = r.top();
    let l = text(ui, pos2(x + MESSAGE_X, cy), Align2::LEFT_CENTER, label_text, body(BODY), MUTED);
    if let Some(t) = tooltip { info_below(ui, pos2(l.right() + 10.5, cy), id.with("tip"), t); }
    space(ui, 13.0);
    let r = row(ui, FIELD);
    let field = Rect::from_min_max(pos2(x + MESSAGE_X, r.top()), pos2(right - 16.0, r.bottom()));
    let e = edit(ui, field, id, value, hint, allow, Border::Normal);
    if let Some(error) = error {
        let r = row(ui, 21.0);
        text(ui, pos2(field.left(), r.top() + 13.0), Align2::LEFT_CENTER, error, body(NOTE), ERROR_TEXT);
    }
    e
}

/// The inline « Custom » form: the iOS key, the Android name (« android.permission. » to start with), the message,
/// Cancel and Add (Save for a permission being changed).
fn custom_form(app: &mut FlowApp, ui: &mut Ui, x: f32, right: f32, form: &mut Option<Form>) {
    let Some(f) = form.as_mut() else { return };
    space(ui, 20.0);
    let r = row(ui, 0.0);
    let c = text(ui, pos2(x + NAME_X, r.top()), Align2::LEFT_CENTER, "Custom", semibold(BODY), TEXT);
    info_below(ui, pos2(c.right() + 9.5, r.top()), Id::new("perm-tip-custom"), TIP_CUSTOM);
    let e = form_field(ui, x, right, "iOS Permission Key", Some(TIP_IOS_KEY), Id::new(FORM_FIELDS[0]), &f.ios.clone(),
        "e.g. NSCameraUsageDescription", ios_char, f.name_error);
    if e.changed { f.ios = e.text; f.name_error = None; }
    space(ui, 22.0);
    let e = form_field(ui, x, right, "Android Permission Name", Some(TIP_ANDROID_NAME), Id::new(FORM_FIELDS[1]), &f.android.clone(),
        "", android_char, f.android_error);
    if e.changed { f.android = e.text; f.name_error = None; f.android_error = None; }
    space(ui, 22.0);
    let e = form_field(ui, x, right, "Permission Message", None, Id::new(FORM_FIELDS[2]), &f.message.clone(), HINT, any, f.message_error);
    if e.changed { f.message = e.text; f.message_error = None; }
    space(ui, 16.0);
    let r = row(ui, FIELD);
    let primary = if f.editing.is_some() { "Save" } else { "Add" };
    let add_w = if f.editing.is_some() { 64.0 } else { 57.0 };
    let add = Rect::from_min_size(pos2(right - 16.0 - add_w, r.top()), vec2(add_w, FIELD));
    let cancel = Rect::from_min_size(pos2(add.left() - 8.0 - 76.0, r.top()), vec2(76.0, FIELD));
    let cancelled = button_styled(ui, cancel, '\0', "Cancel", Id::new("perm-form-cancel"), false, true);
    let added = button_styled(ui, add, '\0', primary, Id::new("perm-form-add"), true, true);
    space(ui, 5.0);
    if cancelled { *form = None; return; }
    if added {
        let adding = f.editing.is_none();
        if commit(app.project.scope(), f) {
            if adding { toast(ui.ctx(), ADDED); }
            *form = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Project;

    fn reopened(p: &Project) -> Project {
        crate::model::project_from_json(&crate::model::project_to_json(p)).expect("the project opens again")
    }

    #[test]
    fn permissions_page_settings_are_saved_and_read_back() {
        let mut p = Project::blank("mytesta");
        p.settings.insert(on_key("Face ID"), "true".into());
        p.settings.insert(message_key("Face ID"), "Unlock with your face".into());
        p.settings.insert(on_key("Camera"), "true".into());
        let mut form = Form::new();
        form.ios = "NSSpeechRecognitionUsageDescription".into();
        form.android = "android.permission.RECORD_AUDIO".into();
        form.message = "Turn your voice into text".into();
        assert!(commit(&mut p, &mut form));
        let q = reopened(&p);
        assert_eq!(get(&q, "perm.Face ID", "false"), "true");
        assert_eq!(get(&q, "perm.Face ID.message", ""), "Unlock with your face");
        assert!(is_on(&q, "Camera", &[]));
        assert!(!is_on(&q, "Bluetooth", &[]));
        assert!(is_on(&q, "Bluetooth", &["Bluetooth"]));
        assert_eq!(customs(&q), [vec!["Custom".to_string(), "NSSpeechRecognitionUsageDescription".into(), "android.permission.RECORD_AUDIO".into(), "Turn your voice into text".into(), String::new()]]);
        // Changed in the same form: the row in place, an import's name and max SDK kept.
        set_rows(&mut p, "perm.custom", &[vec!["Voice".into(), "NSSpeechRecognitionUsageDescription".into(), "".into(), "Old".into(), "32".into()]]);
        let mut edit = Form::of(&customs(&p)[0], 0);
        assert_eq!(edit.android, ANDROID_PREFIX);
        edit.message = "New".into();
        assert!(commit(&mut p, &mut edit));
        assert_eq!(customs(&reopened(&p)), [vec!["Voice".to_string(), "NSSpeechRecognitionUsageDescription".into(), String::new(), "New".into(), "32".into()]]);
        delete(&mut p, 0);
        assert!(customs(&reopened(&p)).is_empty());
        // An emptied message is kept empty.
        p.settings.insert(message_key("Face ID"), String::new());
        assert_eq!(get(&reopened(&p), "perm.Face ID.message", "x"), "");
    }

    #[test]
    fn each_permission_on_and_each_custom_one_reach_the_exported_platform_files() {
        let mut p = crate::settings_parity::start_project("mytesta");
        for (key, _) in ROWS { p.settings.insert(on_key(key), "true".into()); }
        p.settings.insert(message_key("Bluetooth"), "Find your watch".into());
        p.settings.insert(message_key("Face ID"), "Unlock with Face ID".into());
        p.settings.insert(message_key("Calendar"), "Add the <event> & remind you".into());
        p.settings.insert(message_key("Location"), "Show shops near you".into());
        p.settings.insert(message_key("Photo Library"), "Pick a photo".into());
        // Camera without a message: the default one, and an error in Issues.
        let mut form = Form::new();
        form.ios = "NSSpeechRecognitionUsageDescription".into();
        form.android = "android.permission.RECORD_AUDIO".into();
        form.message = "Turn your voice into text".into();
        assert!(commit(&mut p, &mut form));
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/permissions-page-export");
        let _ = std::fs::remove_dir_all(&dir);
        for _ in 0..2 { crate::codegen::export_report(&p, &dir).unwrap(); }
        let written = |path: &str| std::fs::read_to_string(dir.join(path)).unwrap();
        let manifest = written("android/app/src/main/AndroidManifest.xml");
        let plist = written("ios/Runner/Info.plist");
        let podfile = written("ios/Podfile");
        for name in ["BLUETOOTH_CONNECT\"", "BLUETOOTH_SCAN\"", "USE_BIOMETRIC\"", "READ_CALENDAR\"", "WRITE_CALENDAR\"", "CAMERA\"",
            "READ_CONTACTS\"", "ACCESS_FINE_LOCATION\"", "ACCESS_COARSE_LOCATION\"", "RECORD_AUDIO\"", "POST_NOTIFICATIONS\"",
            "BLUETOOTH\" android:maxSdkVersion=\"30\"", "BLUETOOTH_ADMIN\" android:maxSdkVersion=\"30\"", "READ_EXTERNAL_STORAGE\" android:maxSdkVersion=\"32\""] {
            assert_eq!(manifest.matches(&format!("<uses-permission android:name=\"android.permission.{name}")).count(), 1, "{name}\n{manifest}");
        }
        // The custom permission's RECORD_AUDIO and the Microphone's are one declaration.
        assert!(!manifest.contains("READ_MEDIA_IMAGES"), "photos go through the picker unless broad media access is on");
        for (key, message) in [("NSBluetoothAlwaysUsageDescription", "Find your watch"), ("NSFaceIDUsageDescription", "Unlock with Face ID"),
            ("NSCalendarsFullAccessUsageDescription", "Add the &lt;event&gt; &amp; remind you"), ("NSCalendarsUsageDescription", "Add the &lt;event&gt; &amp; remind you"),
            ("NSLocationWhenInUseUsageDescription", "Show shops near you"), ("NSPhotoLibraryUsageDescription", "Pick a photo"),
            ("NSCameraUsageDescription", crate::settings::permission_info("Camera").2), ("NSSpeechRecognitionUsageDescription", "Turn your voice into text")] {
            assert_eq!(plist.matches(&format!("<key>{key}</key>\n\t<string>{message}</string>")).count(), 1, "{key}\n{plist}");
        }
        for key in ["NSContactsUsageDescription", "NSMicrophoneUsageDescription"] { assert!(plist.contains(key), "{key}"); }
        for m in ["PERMISSION_BLUETOOTH=1", "PERMISSION_CAMERA=1", "PERMISSION_EVENTS_FULL_ACCESS=1", "PERMISSION_LOCATION=1", "PERMISSION_NOTIFICATIONS=1", "PERMISSION_PHOTOS=1"] {
            assert!(podfile.contains(m), "{m}\n{podfile}");
        }
        // Turned off, and the custom one deleted: gone from the files.
        for (key, _) in ROWS { p.settings.insert(on_key(key), "false".into()); }
        delete(&mut p, 0);
        crate::codegen::export_report(&p, &dir).unwrap();
        assert!(!written("android/app/src/main/AndroidManifest.xml").contains("uses-permission android:name=\"android.permission.BLUETOOTH"));
        assert!(!written("ios/Runner/Info.plist").contains("UsageDescription"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_custom_form_refuses_a_permission_without_a_name_or_a_message() {
        let mut p = Project::blank("mytesta");
        let mut empty = Form::new();
        assert!(!commit(&mut p, &mut empty));
        assert_eq!((empty.name_error, empty.message_error), (Some(NAME_REQUIRED), Some(MESSAGE_REQUIRED)));
        let mut ios = Form::new();
        ios.ios = "abcdef".into();
        assert!(!commit(&mut p, &mut ios));
        assert_eq!((ios.name_error, ios.message_error), (None, Some(IOS_MESSAGE_REQUIRED)));
        let mut android = Form::new();
        android.android = "android.permission.myperm1".into();
        assert!(!android.validate());
        assert_eq!(android.message_error, Some(ANDROID_MESSAGE_REQUIRED));
        let mut dot = Form { android: "com.example.".into(), message: "m".into(), ..Form::new() };
        assert!(!dot.validate());
        assert_eq!(dot.android_error, Some(ANDROID_INVALID));
        assert!(customs(&p).is_empty(), "nothing added: no « android.permission. » without a name");
        // The characters the fields keep (the original: « abc def! » → abcdef, « my perm-1! » → myperm1).
        assert_eq!("abc def!".chars().filter(|c| ios_char(*c)).collect::<String>(), "abcdef");
        assert_eq!("android.permission.my perm-1!".chars().filter(|c| android_char(*c)).collect::<String>(), "android.permission.myperm1");
        assert_eq!(android_name("android.permission."), "");
        assert_eq!(android_name(" CAMERA "), "CAMERA");
    }

    #[test]
    fn issues_name_each_permission_on_without_its_message() {
        let mut p = Project::blank("mytesta");
        assert!(issues(&p).is_empty());
        for (key, _) in ROWS { p.settings.insert(on_key(key), "true".into()); }
        let all = issues(&p);
        assert_eq!(all.len(), 9);
        assert_eq!(all[0], "Permission message is missing for Bluetooth. Tap to add a message.");
        assert_eq!(all[1], "Permission message is missing for Biometrics. Tap to add a message.");
        p.settings.insert(message_key("Camera"), "Test camera".into());
        assert_eq!(issues(&p).len(), 8);
        p.settings.insert(message_key("Camera"), "  ".into());
        assert_eq!(issues(&p).len(), 9);
        set_rows(&mut p, "perm.custom", &[vec!["Custom".into(), "NSFooUsageDescription".into(), String::new(), String::new(), String::new()]]);
        assert!(issues(&p).contains(&"Permission message is missing for NSFooUsageDescription. Tap to add a message.".to_string()));
        // In the status bar's list (crate::diagnostics), as errors that don't stop the export.
        let d = crate::diagnostics::of_project(&p);
        let ours: Vec<_> = d.iter().filter(|d| d.message.starts_with("Permission message is missing")).collect();
        assert_eq!(ours.len(), 10);
        assert!(ours.iter().all(|d| d.severity == crate::diagnostics::Severity::Error && !d.blocks_export));
    }

    #[test]
    fn deleting_a_custom_permission_is_undone() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, None, false);
        let mut p = crate::settings_parity::start_project("mytesta");
        set_rows(&mut p, "perm.custom", &[vec!["Custom".into(), "abcdef".into(), "android.permission.myperm1".into(), "Test permission".into(), String::new()]]);
        app.open_project(p, None);
        app.view = crate::app::View::Editor;
        app.left = crate::app::LeftTab::Settings;
        app.schema.settings_sel = crate::settings_parity::section_index("Permissions").unwrap();
        let run = |app: &mut FlowApp, events: Vec<egui::Event>, modifiers: egui::Modifiers| {
            let _ = ctx.run(egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1600.0, 1000.0))), events, modifiers, ..Default::default() }, |ctx| app.draw_ui(ctx));
        };
        for _ in 0..5 { run(&mut app, vec![], egui::Modifiers::NONE); }
        // The bin, at the right of the row (1523, the row's middle).
        let at = pos2(1523.0, 737.0);
        let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        run(&mut app, vec![egui::Event::PointerMoved(at)], egui::Modifiers::NONE);
        run(&mut app, vec![press(true)], egui::Modifiers::NONE);
        run(&mut app, vec![press(false)], egui::Modifiers::NONE);
        for _ in 0..3 { run(&mut app, vec![egui::Event::PointerGone], egui::Modifiers::NONE); }
        assert!(customs(&app.project).is_empty(), "the bin deletes the row");
        let z = |pressed| egui::Event::Key { key: egui::Key::Z, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::COMMAND };
        run(&mut app, vec![z(true)], egui::Modifiers::COMMAND);
        run(&mut app, vec![z(false)], egui::Modifiers::COMMAND);
        assert_eq!(customs(&app.project).len(), 1, "Undo puts it back");
    }
}
