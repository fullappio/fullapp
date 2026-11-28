use crate::studio::FlowApp;
use fullapp_ui::control::*;
use crate::core::project_setting as setting;
use egui::{pos2, vec2, Align2, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

pub const ROWS: &[(&str, &str)] = &[
    ("Bluetooth", "Bluetooth"), ("Face ID", "Biometrics"), ("Calendar", "Calendar"),
    ("Camera", "Camera"), ("Contacts", "Contacts"), ("Location", "Location"),
    ("Microphone", "Microphone"), ("Notifications", "Notifications"), ("Photo Library", "Photo Library"),
];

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

pub const EMPTY_MESSAGE: &str = "Permissions message cannot be empty";
pub const IOS_MESSAGE_REQUIRED: &str = "A message is required for iOS permissions";
pub const ANDROID_MESSAGE_REQUIRED: &str = "A message is required for Android permissions";
pub const MESSAGE_REQUIRED: &str = "A permission message is required";
pub const NAME_REQUIRED: &str = "Enter an iOS permission key or an Android permission name";
pub const ANDROID_INVALID: &str = "Enter a permission name after the last dot";
pub const ADDED: &str = "Added custom permission!";

const NAME_X: f32 = 58.0;
const SWITCH_X: f32 = 16.0;
const MESSAGE_X: f32 = 283.0;
const MESSAGE_W: f32 = 650.0;
const HEAD: f32 = 37.0;
const PAD: f32 = 8.5;
const LINE: f32 = 16.0;
const LUCIDE_INFO: char = '\u{e0f9}';
const LUCIDE_PLUS: char = '\u{e13d}';

pub fn named(s: &str) -> String {
    match s {
        "Bluetooth" => t!("build-setting-permission-bluetooth"),
        "Biometrics" => t!("build-setting-permission-biometrics"),
        "Calendar" => t!("build-setting-permission-calendar"),
        "Camera" => t!("build-setting-permission-camera"),
        "Contacts" => t!("build-setting-permission-contacts"),
        "Location" => t!("build-setting-permission-location"),
        "Microphone" => t!("build-setting-permission-microphone"),
        "Notifications" => t!("build-setting-permission-notifications"),
        "Photo Library" => t!("build-setting-permission-photo-library"),
        SUBTITLE_TEXT => t!("build-setting-permission-edit-the-permissions-requested-by-your-app"),
        HINT => t!("build-setting-permission-enter-a-permission-message"),
        TIP_MESSAGE => t!("build-setting-permission-add-translations-for-these-messages"),
        TIP_CUSTOM => t!("build-setting-permission-add-custom-permission-types"),
        TIP_IOS_KEY => format!("{}\n\n{}", t!("build-setting-permission-the-ios-permission-usage-description-key"), t!("build-setting-permission-ios-key-examples")),
        TIP_ANDROID_NAME => format!("{}\n\n{}", t!("build-setting-permission-the-permission-name-in-your-android-manifest"), t!("build-setting-permission-android-name-examples")),
        TIP_REQUIRED => t!("build-setting-permission-a-feature-asks-for-this-permission"),
        EMPTY_MESSAGE => t!("build-setting-permission-permissions-message-cannot-be-empty"),
        IOS_MESSAGE_REQUIRED => t!("build-setting-permission-a-message-is-required-for-ios"),
        ANDROID_MESSAGE_REQUIRED => t!("build-setting-permission-a-message-is-required-for-android"),
        MESSAGE_REQUIRED => t!("build-setting-permission-a-permission-message-is-required"),
        NAME_REQUIRED => t!("build-setting-permission-enter-an-ios-key-or-an-android-name"),
        ANDROID_INVALID => t!("build-setting-permission-enter-a-name-after-the-last-dot"),
        ADDED => t!("build-setting-permission-added-custom-permission"),
        _ => s.to_string(),
    }
}

pub fn customs(p: &crate::core::model::Project) -> Vec<Vec<String>> {
    setting::perm::CUSTOM.rows(p).into_iter().map(|mut r| { r.resize(r.len().max(5), String::new()); r }).collect()
}

pub fn ios_char(c: char) -> bool { c.is_ascii_alphanumeric() }
pub fn android_char(c: char) -> bool { c.is_ascii_alphanumeric() || c == '.' || c == '_' }

pub fn android_name(s: &str) -> &str {
    let s = s.trim();
    if s == ANDROID_PREFIX || s == ANDROID_PREFIX.trim_end_matches('.') { "" } else { s }
}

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
    pub fn new() -> Self { Form { android: ANDROID_PREFIX.into(), ..Default::default() } }
    pub fn of(row: &[String], index: usize) -> Self {
        let cell = |i: usize| row.get(i).cloned().unwrap_or_default();
        let android = cell(2);
        Form {
            editing: Some(index), ios: cell(1),
            android: if android.trim().is_empty() { ANDROID_PREFIX.into() } else { android },
            message: cell(3), ..Default::default()
        }
    }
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

pub fn commit(p: &mut crate::core::model::Project, form: &mut Form) -> bool {
    if !form.validate() { return false; }
    let mut all = customs(p);
    let android = android_name(&form.android).to_string();
    let mut row = vec!["Custom".to_string(), form.ios.trim().to_string(), android, form.message.clone(), String::new()];
    match form.editing.filter(|i| *i < all.len()) {
        Some(i) => {
            row[0] = all[i][0].clone();
            row[4] = all[i][4].clone();
            all[i] = row;
        }
        None => all.push(row),
    }
    setting::perm::CUSTOM.set_rows(p, &all);
    true
}

pub fn delete(p: &mut crate::core::model::Project, index: usize) {
    let mut all = customs(p);
    if index < all.len() {
        all.remove(index);
        setting::perm::CUSTOM.set_rows(p, &all);
    }
}

pub fn is_on(p: &crate::core::model::Project, key: &str, required: &[&str]) -> bool {
    required.contains(&key) || setting::perm::on(key).on(p)
}

pub fn table(p: &crate::core::model::Project) -> Vec<(&'static str, &'static str)> {
    let mut all: Vec<(&str, &str)> = ROWS.to_vec();
    for key in crate::setting::project_setup::permission::model::PERMISSION_NAMES {
        if !ROWS.iter().any(|(k, _)| k == key) && setting::perm::on(key).on(p) { all.push((key, key)); }
    }
    all
}

pub fn issues(p: &crate::core::model::Project) -> Vec<String> {
    let mut v = vec![];
    for (key, label) in table(p) {
        if setting::perm::on(key).on(p) && setting::perm::message(key).is_blank(p) {
            v.push(format!("Permission message is missing for {label}. Tap to add a message."));
        }
    }
    for row in customs(p) {
        if row[1].trim().is_empty() { continue; }
        let name = row[1].trim();
        if row[3].trim().is_empty() {
            v.push(format!("Permission message is missing for {name}. Tap to add a message."));
        }
    }
    v
}

fn tip_below(ui: &Ui, id: Id, target: Rect, tip_text: &str, pad: f32, gap: f32) {
    tip_with(ui, id, target, tip_text, TipStyle { pad_x: pad, pad_y: 10.5, place: TipPlace::Below { gap, flip: false }, ..TipStyle::ABOVE });
}

fn info_below(ui: &Ui, center: egui::Pos2, id: Id, tooltip: &str) -> Rect {
    let hovered = ui.rect_contains_pointer(Rect::from_center_size(center, vec2(16.0, 16.0)));
    let r = text(ui, center, Align2::CENTER_CENTER, &LUCIDE_INFO.to_string(), lucide(13.0), color(ui, if hovered { Role::FormText } else { Role::FormTextMuted }));
    tip_below(ui, id, r.expand(2.0), tooltip, 8.0, 6.0);
    r
}

fn header(ui: &mut Ui, x: f32) {
    space(ui, 28.5);
    let r = row(ui, 25.0);
    let t = text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, &t!("build-setting-permission-permissions"), bold(TITLE), color(ui, Role::FormText));
    let hover = color(ui, Role::FormSegmentEdge);
    let (ios, clicked) = chip_with(ui, t.right() + 10.5, r.center().y, icon::BOOK_OPEN, &t!("build-setting-permission-ios-guidelines"), Id::new("perm-ios-guidelines"), hover);
    if clicked { ui.ctx().open_url(egui::OpenUrl::new_tab(IOS_GUIDELINES)); }
    let (_, clicked) = chip_with(ui, ios.right() + 8.5, r.center().y, icon::BOOK_OPEN, &t!("build-setting-permission-play-store-guidelines"), Id::new("perm-play-guidelines"), hover);
    if clicked { ui.ctx().open_url(egui::OpenUrl::new_tab(PLAY_GUIDELINES)); }
    space(ui, 4.0);
    let r = row(ui, 17.0);
    text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, &named(SUBTITLE_TEXT), regular(SUBTITLE), color(ui, Role::FormTextMuted));
}

fn lines_height(ui: &Ui, s: &str, width: f32) -> f32 {
    paragraph_height(ui, if s.is_empty() { " " } else { s }, regular(BODY), width - 20.0, LINE).max(LINE)
}
fn message_height(ui: &Ui, s: &str, width: f32) -> f32 { (lines_height(ui, s, width) + 8.0).max(FIELD) }

fn message_field(ui: &mut Ui, rect: Rect, id: Id, saved: &str, border: Border) -> Edit {
    let draft_id = id.with("draft");
    let mut text = ui.ctx().data(|d| d.get_temp::<String>(draft_id)).unwrap_or_else(|| saved.to_string());
    let focused_before = ui.memory(|m| m.has_focus(id));
    field_frame(ui, rect, focused_before, border);
    let lines = lines_height(ui, &text, rect.width());
    let top = (rect.height() - lines) / 2.0 + if lines > LINE { 2.0 } else { 0.0 };
    let mut layouter = |ui: &Ui, buf: &dyn egui::TextBuffer, wrap: f32| {
        let mut job = egui::text::LayoutJob::simple(buf.as_str().to_string(), regular(BODY), color(ui, Role::FormText), wrap);
        for s in &mut job.sections { s.format.line_height = Some(LINE); }
        ui.fonts_mut(|f| f.layout_job(job))
    };
    let te = egui::TextEdit::multiline(&mut text).id(id).frame(false).desired_rows(1)
        .margin(egui::Margin { left: 10, right: 10, top: top.round() as i8, bottom: 0 })
        .font(regular(BODY)).text_color(color(ui, Role::FormText)).hint_text(egui::RichText::new(named(HINT)).color(color(ui, Role::FormTextMuted)).font(regular(BODY)))
        .layouter(&mut layouter);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Min)));
    let resp = child.add_sized(rect.size(), te);
    let focused = resp.has_focus();
    let left = resp.lost_focus();
    if focused {
        ui.ctx().data_mut(|d| d.insert_temp(draft_id, text.clone()));
    } else {
        ui.ctx().data_mut(|d| d.remove::<String>(draft_id));
    }
    Edit { text, changed: resp.changed(), left, enter: false, focused }
}

fn draw_toast(ctx: &egui::Context) {
    let id = Id::new("perm-toast");
    let Some((message, since)) = ctx.data(|d| d.get_temp::<(String, f64)>(id)) else { return };
    let now = ctx.input(|i| i.time);
    if now - since > 3.0 { ctx.data_mut(|d| d.remove::<(String, f64)>(id)); return; }
    ctx.request_repaint();
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, id.with("layer")));
    let galley = painter.layout_no_wrap(message, regular(BODY), color(ctx, Role::FormText));
    let screen = ctx.content_rect();
    let size = vec2((galley.size().x + 52.0).max(360.0), 44.0);
    let rect = Rect::from_min_size(pos2(screen.right() - size.x - 16.0, screen.bottom() - size.y - 44.0), size);
    painter.add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: color(ctx, Role::BuildSettingPermissionToastShadow) }.as_shape(rect, 8));
    painter.rect(rect, 8, color(ctx, Role::FormSurface), Stroke::new(1.0, color(ctx, Role::BuildSettingPermissionToastEdge)), StrokeKind::Inside);
    painter.text(pos2(rect.left() + 20.0, rect.center().y), Align2::CENTER_CENTER, crate::studio::LUCIDE_CIRCLE_CHECK.to_string(), lucide(14.0), color(ctx, Role::Success));
    painter.galley(pos2(rect.left() + 37.5, rect.center().y - galley.size().y / 2.0), galley, color(ctx, Role::FormText));
}
fn toast(ctx: &egui::Context, message: &str) {
    let now = ctx.input(|i| i.time);
    ctx.data_mut(|d| d.insert_temp(Id::new("perm-toast"), (message.to_string(), now)));
}

fn form_id() -> Id { Id::new("perm-custom-form") }
const FORM_FIELDS: [&str; 3] = ["perm-form-ios", "perm-form-android", "perm-form-message"];
fn clear_drafts(ctx: &egui::Context) {
    for name in FORM_FIELDS { ctx.data_mut(|d| d.remove::<String>(Id::new(name).with("draft"))); }
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    fullapp_ui::control::page(ui, "permissions-scroll", |ui, card, x| content(app, ui, card, x));
    draw_toast(ui.ctx());
}

fn content(app: &mut FlowApp, ui: &mut Ui, card: Rect, x: f32) {
    header(ui, x);
    space(ui, 17.0);
    let right = card.right() - INSET;
    let top = ui.cursor().min.y;
    let band = Rect::from_min_max(pos2(x, top), pos2(right, top + HEAD));
    row(ui, HEAD);
    ui.painter().rect_filled(band, egui::CornerRadius { nw: 10, ne: 10, sw: 0, se: 0 }, color(ui, Role::FormHover));
    let cy = band.center().y + 1.5;
    text(ui, pos2(x + NAME_X, cy), Align2::LEFT_CENTER, &t!("build-setting-permission-permission"), regular(NOTE), color(ui, Role::FormTextMuted));
    let m = text(ui, pos2(x + MESSAGE_X, cy), Align2::LEFT_CENTER, &t!("build-setting-permission-permission-message"), regular(NOTE), color(ui, Role::FormTextMuted));
    info_below(ui, pos2(m.right() + 15.0, cy), Id::new("perm-tip-message"), &named(TIP_MESSAGE));
    space(ui, PAD);
    let required = crate::setting::project_setup::permission::model::required_permissions(&app.project);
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
    if button(ui, Rect::from_min_size(pos2(x, r.top()), vec2(150.0, FIELD)), LUCIDE_PLUS, &t!("build-setting-permission-add-permission"), Id::new("perm-add")) {
        form = Some(Form::new());
        clear_drafts(ui.ctx());
    }
    space(ui, 3.0);
    ui.ctx().data_mut(|d| d.insert_temp(form_id(), form));
}

fn permission_row(app: &mut FlowApp, ui: &mut Ui, x: f32, key: &str, label: &str, required: &[&str]) {
    let p = app.project.scope();
    let forced = required.contains(&key);
    let value = is_on(p, key, required);
    let id = Id::new(("perm-message", key));
    let saved = setting::perm::message(key).get(p);
    let shown = draft(ui, id, &saved);
    let had_id = id.with("had");
    if !shown.trim().is_empty() { ui.ctx().data_mut(|d| d.insert_temp(had_id, true)); }
    let empty_error = shown.trim().is_empty() && ui.ctx().data(|d| d.get_temp::<bool>(had_id).unwrap_or(false));
    let field_h = message_height(ui, &shown, MESSAGE_W);
    let r = row(ui, field_h + 20.0 + if empty_error { 22.0 } else { 0.0 });
    let cy = r.center().y;
    let track = Rect::from_min_size(pos2(x + SWITCH_X, cy - 8.5), vec2(30.0, 17.0));
    switch(ui, track, value);
    let font = if value { semibold(BODY) } else { regular(BODY) };
    let l = text(ui, pos2(x + NAME_X, cy), Align2::LEFT_CENTER, &named(label), font, color(ui, if value { Role::FormText } else { Role::FormTextMuted }));
    let resp = ui.interact(track.union(l).expand2(vec2(2.0, 4.0)), Id::new(("perm-switch", key)), Sense::click());
    if forced { tip_below(ui, Id::new(("perm-required", key)), l, &named(TIP_REQUIRED), 8.0, 6.0); }
    if resp.hovered() && !forced { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() && !forced { setting::perm::on(key).set(p, !value); }
    let field = Rect::from_min_size(pos2(x + MESSAGE_X, r.top() + 10.0), vec2(MESSAGE_W, field_h));
    let e = message_field(ui, field, id, &saved, if empty_error { Border::Error } else { Border::Normal });
    if e.changed { setting::perm::message(key).set(p, e.text.clone()); }
    if empty_error {
        text(ui, pos2(field.left() + 10.0, field.bottom() + 16.0), Align2::LEFT_CENTER, &named(EMPTY_MESSAGE), regular(NOTE), color(ui, Role::ErrorText));
    }
}

enum RowAction { Edit, Delete }

fn custom_row(ui: &mut Ui, x: f32, right: f32, index: usize, r: &[String]) -> Option<RowAction> {
    let fields: Vec<(String, &str)> = [(t!("build-setting-permission-ios-permission-key"), r[1].trim()), (t!("build-setting-permission-android-permission-name"), r[2].trim()), (t!("build-setting-permission-permission-message"), r[3].as_str())]
        .into_iter().filter(|(_, v)| !v.trim().is_empty()).collect();
    let content = (52.0 + 50.0 * (fields.len().max(1) - 1) as f32).max(64.0);
    space(ui, 8.0);
    let area = row(ui, content);
    space(ui, 6.0);
    let id = Id::new(("perm-custom-row", index));
    let hit = ui.interact(area, id, Sense::click());
    text(ui, pos2(x + NAME_X, area.top() + 16.0), Align2::LEFT_CENTER, &t!("build-setting-permission-custom"), semibold(BODY), color(ui, Role::FormText));
    for (k, (name, value)) in fields.iter().enumerate() {
        let y = area.top() + 15.0 + 50.0 * k as f32;
        text(ui, pos2(x + MESSAGE_X, y), Align2::LEFT_CENTER, name, regular(NOTE), color(ui, Role::FormTextMuted));
        let w = right - 60.0 - (x + MESSAGE_X);
        let mut job = egui::text::LayoutJob::simple_singleline(value.to_string(), regular(BODY), color(ui, Role::FormText));
        job.wrap = egui::text::TextWrapping { max_width: w, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
        let galley = ui.painter().layout_job(job);
        ui.painter().galley(pos2(x + MESSAGE_X, y + 20.0 - galley.size().y / 2.0), galley, color(ui, Role::FormText));
    }
    if hit.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    let bin = icon_button(ui, pos2(right - 38.0, area.center().y), 32.0, crate::studio::LUCIDE_TRASH, 14.0, id.with("bin"), None);
    let bin_rect = Rect::from_center_size(pos2(right - 38.0, area.center().y), vec2(32.0, 32.0));
    tip_below(ui, id.with("bin-tip"), bin_rect, &t!("build-setting-permission-delete-permission"), 10.0, 8.0);
    if bin { return Some(RowAction::Delete); }
    (hit.clicked() && !ui.rect_contains_pointer(bin_rect)).then_some(RowAction::Edit)
}

#[allow(clippy::too_many_arguments)]
fn form_field(ui: &mut Ui, x: f32, right: f32, label_text: &str, tooltip: Option<&str>, id: Id, value: &str, hint: &str,
    allow: fn(char) -> bool, error: Option<&str>) -> Edit {
    let r = row(ui, 0.0);
    let cy = r.top();
    let l = text(ui, pos2(x + MESSAGE_X, cy), Align2::LEFT_CENTER, label_text, regular(BODY), color(ui, Role::FormTextMuted));
    if let Some(tip) = tooltip { info_below(ui, pos2(l.right() + 10.5, cy), id.with("tip"), &named(tip)); }
    space(ui, 13.0);
    let r = row(ui, FIELD);
    let field = Rect::from_min_max(pos2(x + MESSAGE_X, r.top()), pos2(right - 16.0, r.bottom()));
    let e = edit_draft(ui, field, id, value, &named(hint), allow, Border::Normal);
    if let Some(error) = error {
        let r = row(ui, 21.0);
        text(ui, pos2(field.left(), r.top() + 13.0), Align2::LEFT_CENTER, &named(error), regular(NOTE), color(ui, Role::ErrorText));
    }
    e
}

fn custom_form(app: &mut FlowApp, ui: &mut Ui, x: f32, right: f32, form: &mut Option<Form>) {
    let Some(f) = form.as_mut() else { return };
    space(ui, 20.0);
    let r = row(ui, 0.0);
    let c = text(ui, pos2(x + NAME_X, r.top()), Align2::LEFT_CENTER, &t!("build-setting-permission-custom"), semibold(BODY), color(ui, Role::FormText));
    info_below(ui, pos2(c.right() + 9.5, r.top()), Id::new("perm-tip-custom"), &named(TIP_CUSTOM));
    let e = form_field(ui, x, right, &t!("build-setting-permission-ios-permission-key"), Some(TIP_IOS_KEY), Id::new(FORM_FIELDS[0]), &f.ios.clone(),
        &t!("build-setting-permission-e-g-nscamerausagedescription"), ios_char, f.name_error);
    if e.changed { f.ios = e.text; f.name_error = None; }
    space(ui, 22.0);
    let e = form_field(ui, x, right, &t!("build-setting-permission-android-permission-name"), Some(TIP_ANDROID_NAME), Id::new(FORM_FIELDS[1]), &f.android.clone(),
        "", android_char, f.android_error);
    if e.changed { f.android = e.text; f.name_error = None; f.android_error = None; }
    space(ui, 22.0);
    let e = form_field(ui, x, right, &t!("build-setting-permission-permission-message"), None, Id::new(FORM_FIELDS[2]), &f.message.clone(), HINT, any, f.message_error);
    if e.changed { f.message = e.text; f.message_error = None; }
    space(ui, 16.0);
    let r = row(ui, FIELD);
    let primary = if f.editing.is_some() { t!("save") } else { t!("add") };
    let add_w = if f.editing.is_some() { 64.0 } else { 57.0 };
    let add = Rect::from_min_size(pos2(right - 16.0 - add_w, r.top()), vec2(add_w, FIELD));
    let cancel = Rect::from_min_size(pos2(add.left() - 8.0 - 76.0, r.top()), vec2(76.0, FIELD));
    let cancelled = button_styled(ui, cancel, '\0', &t!("cancel"), Id::new("perm-form-cancel"), false, true);
    let added = button_styled(ui, add, '\0', &primary, Id::new("perm-form-add"), true, true);
    space(ui, 5.0);
    if cancelled { *form = None; return; }
    if added {
        let adding = f.editing.is_none();
        if commit(app.project.scope(), f) {
            if adding { toast(ui.ctx(), &named(ADDED)); }
            *form = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::Project;

    fn reopened(p: &Project) -> Project {
        crate::core::model::project_from_json(&crate::core::model::project_to_json(p)).expect("the project opens again")
    }

    #[test]
    fn permissions_page_settings_are_saved_and_read_back() {
        let mut p = Project::blank("mytesta");
        setting::perm::on("Face ID").set(&mut p, true);
        setting::perm::message("Face ID").set(&mut p, "Unlock with your face");
        setting::perm::on("Camera").set(&mut p, true);
        let mut form = Form::new();
        form.ios = "NSSpeechRecognitionUsageDescription".into();
        form.android = "android.permission.RECORD_AUDIO".into();
        form.message = "Turn your voice into text".into();
        assert!(commit(&mut p, &mut form));
        let q = reopened(&p);
        assert_eq!(setting::perm::on("Face ID").get(&q), "true");
        assert_eq!(setting::perm::message("Face ID").get(&q), "Unlock with your face");
        assert!(is_on(&q, "Camera", &[]));
        assert!(!is_on(&q, "Bluetooth", &[]));
        assert!(is_on(&q, "Bluetooth", &["Bluetooth"]));
        assert_eq!(customs(&q), [vec!["Custom".to_string(), "NSSpeechRecognitionUsageDescription".into(), "android.permission.RECORD_AUDIO".into(), "Turn your voice into text".into(), String::new()]]);
        setting::perm::CUSTOM.set_rows(&mut p, &[vec!["Voice".into(), "NSSpeechRecognitionUsageDescription".into(), "".into(), "Old".into(), "32".into()]]);
        let mut edit = Form::of(&customs(&p)[0], 0);
        assert_eq!(edit.android, ANDROID_PREFIX);
        edit.message = "New".into();
        assert!(commit(&mut p, &mut edit));
        assert_eq!(customs(&reopened(&p)), [vec!["Voice".to_string(), "NSSpeechRecognitionUsageDescription".into(), String::new(), "New".into(), "32".into()]]);
        delete(&mut p, 0);
        assert!(customs(&reopened(&p)).is_empty());
        setting::perm::message("Face ID").set(&mut p, String::new());
        assert_eq!(setting::perm::message("Face ID").or(&reopened(&p), "x"), "");
    }

    #[test]
    fn each_permission_on_and_each_custom_one_reach_the_exported_platform_files() {
        let mut p = crate::gate::settings_parity::start_project("mytesta");
        for (key, _) in ROWS { setting::perm::on(key).set(&mut p, true); }
        setting::perm::message("Bluetooth").set(&mut p, "Find your watch");
        setting::perm::message("Face ID").set(&mut p, "Unlock with Face ID");
        setting::perm::message("Calendar").set(&mut p, "Add the <event> & remind you");
        setting::perm::message("Location").set(&mut p, "Show shops near you");
        setting::perm::message("Photo Library").set(&mut p, "Pick a photo");
        let mut form = Form::new();
        form.ios = "NSSpeechRecognitionUsageDescription".into();
        form.android = "android.permission.RECORD_AUDIO".into();
        form.message = "Turn your voice into text".into();
        assert!(commit(&mut p, &mut form));
        let dir = crate::repo::root().join("target/test-scratch/permissions-page-export");
        let _ = std::fs::remove_dir_all(&dir);
        for _ in 0..2 { crate::export::codegen::export_report(&p, &dir).unwrap(); }
        let written = |path: &str| std::fs::read_to_string(dir.join(path)).unwrap();
        let manifest = written("android/app/src/main/AndroidManifest.xml");
        let plist = written("ios/Runner/Info.plist");
        let podfile = written("ios/Podfile");
        for name in ["BLUETOOTH_CONNECT\"", "BLUETOOTH_SCAN\"", "USE_BIOMETRIC\"", "READ_CALENDAR\"", "WRITE_CALENDAR\"", "CAMERA\"",
            "READ_CONTACTS\"", "ACCESS_FINE_LOCATION\"", "ACCESS_COARSE_LOCATION\"", "RECORD_AUDIO\"", "POST_NOTIFICATIONS\"",
            "BLUETOOTH\" android:maxSdkVersion=\"30\"", "BLUETOOTH_ADMIN\" android:maxSdkVersion=\"30\"", "READ_EXTERNAL_STORAGE\" android:maxSdkVersion=\"32\""] {
            assert_eq!(manifest.matches(&format!("<uses-permission android:name=\"android.permission.{name}")).count(), 1, "{name}\n{manifest}");
        }
        assert!(!manifest.contains("READ_MEDIA_IMAGES"), "photos go through the picker unless broad media access is on");
        for (key, message) in [("NSBluetoothAlwaysUsageDescription", "Find your watch"), ("NSFaceIDUsageDescription", "Unlock with Face ID"),
            ("NSCalendarsFullAccessUsageDescription", "Add the &lt;event&gt; &amp; remind you"), ("NSCalendarsUsageDescription", "Add the &lt;event&gt; &amp; remind you"),
            ("NSLocationWhenInUseUsageDescription", "Show shops near you"), ("NSPhotoLibraryUsageDescription", "Pick a photo"),
            ("NSCameraUsageDescription", crate::setting::project_setup::permission::model::permission_info("Camera").2), ("NSSpeechRecognitionUsageDescription", "Turn your voice into text")] {
            assert_eq!(plist.matches(&format!("<key>{key}</key>\n\t<string>{message}</string>")).count(), 1, "{key}\n{plist}");
        }
        for key in ["NSContactsUsageDescription", "NSMicrophoneUsageDescription"] { assert!(plist.contains(key), "{key}"); }
        for m in ["PERMISSION_BLUETOOTH=1", "PERMISSION_CAMERA=1", "PERMISSION_EVENTS_FULL_ACCESS=1", "PERMISSION_LOCATION=1", "PERMISSION_NOTIFICATIONS=1", "PERMISSION_PHOTOS=1"] {
            assert!(podfile.contains(m), "{m}\n{podfile}");
        }
        for (key, _) in ROWS { setting::perm::on(key).set(&mut p, false); }
        delete(&mut p, 0);
        crate::export::codegen::export_report(&p, &dir).unwrap();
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
        assert_eq!("abc def!".chars().filter(|c| ios_char(*c)).collect::<String>(), "abcdef");
        assert_eq!("android.permission.my perm-1!".chars().filter(|c| android_char(*c)).collect::<String>(), "android.permission.myperm1");
        assert_eq!(android_name("android.permission."), "");
        assert_eq!(android_name(" CAMERA "), "CAMERA");
    }

    #[test]
    fn issues_name_each_permission_on_without_its_message() {
        let mut p = Project::blank("mytesta");
        assert!(issues(&p).is_empty());
        for (key, _) in ROWS { setting::perm::on(key).set(&mut p, true); }
        let all = issues(&p);
        assert_eq!(all.len(), 9);
        assert_eq!(all[0], "Permission message is missing for Bluetooth. Tap to add a message.");
        assert_eq!(all[1], "Permission message is missing for Biometrics. Tap to add a message.");
        setting::perm::message("Camera").set(&mut p, "Test camera");
        assert_eq!(issues(&p).len(), 8);
        setting::perm::message("Camera").set(&mut p, "  ");
        assert_eq!(issues(&p).len(), 9);
        setting::perm::CUSTOM.set_rows(&mut p, &[vec!["Custom".into(), "NSFooUsageDescription".into(), String::new(), String::new(), String::new()]]);
        assert!(issues(&p).contains(&"Permission message is missing for NSFooUsageDescription. Tap to add a message.".to_string()));
        let d = crate::core::diagnostics::of_project(&p);
        let ours: Vec<_> = d.iter().filter(|d| d.message.starts_with("Permission message is missing")).collect();
        assert_eq!(ours.len(), 10);
        assert!(ours.iter().all(|d| d.severity == crate::core::diagnostics::Severity::Error && !d.blocks_export));
    }

    #[test]
    fn deleting_a_custom_permission_is_undone() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        let mut p = crate::gate::settings_parity::start_project("mytesta");
        setting::perm::CUSTOM.set_rows(&mut p, &[vec!["Custom".into(), "abcdef".into(), "android.permission.myperm1".into(), "Test permission".into(), String::new()]]);
        app.open_project(p, None);
        app.view = crate::studio::View::Editor;
        app.left = crate::studio::LeftTab::Settings;
        app.schema.settings_sel = crate::gate::settings_parity::section_index("Permissions").unwrap();
        let run = |app: &mut FlowApp, events: Vec<egui::Event>, modifiers: egui::Modifiers| {
            let _ = ctx.run(egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1600.0, 1000.0))), events, modifiers, ..Default::default() }, |ctx| app.draw_ui(ctx));
        };
        for _ in 0..5 { run(&mut app, vec![], egui::Modifiers::NONE); }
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
