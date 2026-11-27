//! APP SETTINGS › Live Activities as FlutterFlow Studio 7.2.44 draws it
//! (evidence/settings-parite-20261121/flutterflow/03-app-settings/03-live-activities, 1600×1000): « Enable Live
//! Activities », the « What you need » banner, one folding card per activity (its template among four drawn
//! previews, Name, Android Channel Name, Description, Accent Color with its picker, Icon), the confirmation before a
//! delete, and the duplicate name warning (also an error of the issues panel, `issues`).
//!
//! The activities are the project's (`project.settings`: « live_activities.enabled » and the list
//! « live_activities.list », JSON); turning the switch off puts the defaults back, as the original's « Live
//! Activity Settings: reset to default ». Their effect on the exported code is in `export` (live_activities_export.rs):
//! the Dart service that starts, updates and ends a card, the iOS widget extension (ActivityKit) and Android's
//! ongoing notification. The accent colour picker is in `picker` (live_activities_picker.rs).
use crate::app::FlowApp;
use crate::project_setting as setting;
use crate::setup_kit::app::{self as kit, body, bold, icon, lucide, semibold, CARD_EDGE, MENU_HIGHLIGHT, MUTED, PANEL, TEXT};
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use serde::{Deserialize, Serialize};

#[path = "live_activities_export.rs"]
pub mod export;
#[path = "live_activities_picker.rs"]
mod picker;

/// The name of an added activity, and the one a name emptied goes back to.
pub const DEFAULT_NAME: &str = "Live Activity";

pub const SUBTITLE: &str = "Show a live card for something in progress, such as an order or a match. Covers iOS Live Activities and Android Live Updates.";
pub const NEED_TITLE: &str = "What you need";
pub const NEED_TEXT: &str = "iOS 16.2 or later. Android shows the card as an ongoing notification, which Android 16 can also show as a Live Update. Cards are updated with the Start, Update and End Live Activity actions.";
pub const EMPTY_TITLE: &str = "No live activities yet";
pub const EMPTY_TEXT: &str = "Add one for each kind of card your app shows, then pick its template.";
pub const DUPLICATE_WARNING: &str = "Another live activity has this name. Give each one its own name so actions can tell them apart.";

// Colours sampled on the captures (04-add-live-activity-dialogue, 17-accent-ff0000-entree, 29-hover-corbeille).
const BANNER_FILL: Color32 = Color32::from_rgb(0x1B, 0x1D, 0x27);
const BANNER_EDGE: Color32 = Color32::from_rgb(0x28, 0x27, 0x40);
const LAVENDER: Color32 = Color32::from_rgb(0xAD, 0xA5, 0xFA);
const PREVIEW_FILL: Color32 = Color32::from_rgb(0x1A, 0x1A, 0x1C);
const PREVIEW_EDGE: Color32 = Color32::from_rgb(0x2C, 0x2C, 0x2F);
const TRACK: Color32 = Color32::from_rgb(0x33, 0x33, 0x36);
const BADGE: Color32 = Color32::from_rgb(0x23, 0x28, 0x2E);
const HOVER: Color32 = Color32::from_rgb(0x24, 0x28, 0x2E);
const TIP_FILL: Color32 = Color32::from_rgb(0x22, 0x26, 0x2B);
const TIP_EDGE: Color32 = Color32::from_rgb(0x2D, 0x33, 0x3A);
const DANGER_BUTTON: Color32 = Color32::from_rgb(0xD0, 0x4A, 0x38);
/// The previews' colour while Accent Color is unset.
pub const DEFAULT_ACCENT: [u8; 4] = [0x53, 0x8F, 0xFA, 0xFF];

// ------------------------------------------------------------------------------------------------ the settings

/// A card's template: the four the original offers, with their description (the card's help while it has none).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Template { #[default] Progress, Countdown, Score, Queue }

impl Template {
    pub const ALL: [Template; 4] = [Template::Progress, Template::Countdown, Template::Score, Template::Queue];
    pub fn name(self) -> &'static str {
        match self { Template::Progress => "Progress", Template::Countdown => "Countdown", Template::Score => "Score", Template::Queue => "Queue" }
    }
    pub fn description(self) -> &'static str {
        match self {
            Template::Progress => "A title, a status line and a progress bar.",
            Template::Countdown => "A title and a countdown to an end time.",
            Template::Score => "Two sides with a score each, and a status line.",
            Template::Queue => "A place in a queue with an estimated wait.",
        }
    }
}

/// One live activity of the list.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LiveActivity {
    pub name: String,
    #[serde(default)]
    pub template: Template,
    /// Android's notification channel name; empty: the activity's name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub channel: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// "" unset, `#RRGGBB` (or `#AARRGGBB`), or the name of a theme colour (« Error »).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub accent: String,
    /// The icon's media source (an imported image), "" without one.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub icon: String,
}

impl Default for LiveActivity {
    fn default() -> Self {
        LiveActivity { name: DEFAULT_NAME.into(), template: Template::Progress, channel: String::new(), description: String::new(), accent: String::new(), icon: String::new() }
    }
}

impl LiveActivity {
    /// The channel Android shows: the one given, else the name.
    pub fn channel_name(&self) -> &str { if self.channel.trim().is_empty() { &self.name } else { &self.channel } }
    /// The text under the card's title: the description, else the template's.
    pub fn help(&self) -> &str { if self.description.trim().is_empty() { self.template.description() } else { &self.description } }
}

pub fn enabled(p: &crate::model::Project) -> bool { setting::live_activities::ENABLED.on(p) }

/// The activities of the project, in the list's order (none while the page is off).
pub fn activities(p: &crate::model::Project) -> Vec<LiveActivity> {
    if !enabled(p) { return vec![]; }
    stored(p)
}
fn stored(p: &crate::model::Project) -> Vec<LiveActivity> {
    setting::live_activities::LIST.parse(p).unwrap_or_default()
}
pub fn store(p: &mut crate::model::Project, list: &[LiveActivity]) {
    if list.is_empty() { setting::live_activities::LIST.clear(p); } else { setting::live_activities::LIST.store(p, list); }
}
/// « Live Activity Settings: reset to default »: the switch off and no activity.
pub fn reset(p: &mut crate::model::Project) {
    setting::live_activities::LIST.clear(p);
    setting::live_activities::ENABLED.clear(p);
}

/// The names given to more than one activity, with how many have each (in the list's order).
pub fn duplicates(list: &[LiveActivity]) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = vec![];
    for a in list {
        let n = list.iter().filter(|b| b.name == a.name).count();
        if n > 1 && !out.iter().any(|(name, _)| *name == a.name) { out.push((a.name.clone(), n)); }
    }
    out
}

/// The problems this page's settings make (severity 2 error, 1 warning; message): the original's « Live Activities
/// Config » error for each name two activities share.
pub fn issues(p: &crate::model::Project) -> Vec<(u8, String)> {
    duplicates(&activities(p)).into_iter()
        .map(|(name, n)| (2, format!("Live Activities Config — {n} live activities are named \"{name}\". Give each one its own name in Settings > Live Activities.")))
        .collect()
}

/// A hex colour as typed: `RGB`, `RRGGBB` or `AARRGGBB`, with or without `#`. Its RGBA.
pub fn parse_hex(s: &str) -> Option<[u8; 4]> {
    let h = s.trim().trim_start_matches('#');
    if !h.chars().all(|c| c.is_ascii_hexdigit()) { return None; }
    let byte = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    match h.len() {
        3 => {
            let d = |i: usize| u8::from_str_radix(&h[i..i + 1], 16).ok().map(|v| v * 17);
            Some([d(0)?, d(1)?, d(2)?, 255])
        }
        6 => Some([byte(0)?, byte(2)?, byte(4)?, 255]),
        8 => Some([byte(2)?, byte(4)?, byte(6)?, byte(0)?]),
        _ => None,
    }
}
/// `#RRGGBB`, or `#AARRGGBB` when not opaque.
pub fn hex_text(c: [u8; 4]) -> String {
    if c[3] == 255 { format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]) } else { format!("#{:02X}{:02X}{:02X}{:02X}", c[3], c[0], c[1], c[2]) }
}
/// The theme colours as the picker lists them (the original's order: its Semantic Colors after the accents), then
/// the project's own.
pub fn theme_colors(p: &crate::model::Project) -> Vec<(String, [u8; 4])> {
    const ORDER: [&str; 16] = ["Primary", "Secondary", "Tertiary", "Alternate", "Primary Text", "Secondary Text", "Primary Background",
        "Secondary Background", "Accent 1", "Accent 2", "Accent 3", "Accent 4", "Success", "Warning", "Error", "Info"];
    let mut out: Vec<(String, [u8; 4])> = vec![];
    for name in ORDER {
        if let Some(c) = p.theme.colors.iter().find(|c| c.name == name) { out.push((c.name.clone(), c.light)); }
    }
    for c in &p.theme.colors {
        if !out.iter().any(|(n, _)| *n == c.name) { out.push((c.name.clone(), c.light)); }
    }
    out
}
/// An activity's accent as RGBA (a theme colour's light value), None when unset or unknown.
pub fn accent_rgba(p: &crate::model::Project, accent: &str) -> Option<[u8; 4]> {
    if accent.trim().is_empty() { return None; }
    if accent.starts_with('#') { return parse_hex(accent); }
    p.theme.colors.iter().find(|c| c.name == accent).map(|c| c.light)
}
fn color(c: [u8; 4]) -> Color32 { Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]) }

// ------------------------------------------------------------------------------------------------ the page

/// What the delete confirmation is open for (the activity's index), kept in the context's memory.
fn delete_id() -> Id { Id::new("live-activities-delete") }

/// Draws the page.
pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    kit::page(ui, "live-activities-scroll", |ui, card, x| content(app, ui, card, x));
    picker::show(app, ui);
    delete_dialog(app, ui);
}

fn content(app: &mut FlowApp, ui: &mut Ui, _card: Rect, x: f32) {
    kit::header(ui, x, "Live Activities", &[], SUBTITLE);
    kit::space(ui, 11.5);
    let on = enabled(&app.project);
    if let Some(v) = switch_row(ui, x, Id::new("live-activities-enable"), "Enable Live Activities", on) {
        if v { setting::live_activities::ENABLED.set(app.project.scope(), true); } else { reset(app.project.scope()); }
    }
    if !enabled(&app.project) { kit::space(ui, 24.0); return; }
    kit::space(ui, 6.0);
    need_banner(ui, x);
    kit::space(ui, 24.0);
    let mut list = stored(&app.project);
    let before = list.clone();
    let width = kit::WIDE;
    if list.is_empty() {
        if empty_card(ui, x, width) { list.push(LiveActivity::default()); }
    } else {
        let dups: Vec<String> = duplicates(&list).into_iter().map(|(n, _)| n).collect();
        let mut icon_pick = None;
        for i in 0..list.len() {
            // 12 between cards, 13 under a folded one (02-…/35-premiere-carte-repliee).
            if i > 0 {
                let folded = !ui.ctx().data(|d| d.get_temp::<bool>(Id::new(("live-activity", i - 1)).with("open")).unwrap_or(true));
                kit::space(ui, if folded { 13.0 } else { 12.0 });
            }
            let dup = dups.contains(&list[i].name);
            let accent = accent_rgba(&app.project, &list[i].accent);
            if activity_card(ui, x, width, i, &mut list[i], dup, accent) { icon_pick = Some(i); }
        }
        kit::space(ui, 12.0);
        let r = kit::row(ui, 32.0);
        let add = Rect::from_min_size(pos2(x, r.top()), vec2(157.0, 32.0));
        if kit::button(ui, add, icon::PLUS, "Add Live Activity", Id::new("live-activities-add")).clicked() { list.push(LiveActivity::default()); }
        if let Some(i) = icon_pick { upload_icon(app, &mut list[i]); }
    }
    kit::space(ui, 24.0);
    if list != before { store(app.project.scope(), &list); }
}

/// The switch and its label 43 right of its left edge (the original's on this page; App Details' is at 38).
fn switch_row(ui: &mut Ui, x: f32, id: Id, label_text: &str, value: bool) -> Option<bool> {
    let r = kit::row(ui, 30.0);
    let cy = r.center().y;
    let track = Rect::from_min_size(pos2(x, cy - 8.5), vec2(30.0, 17.0));
    kit::switch(ui, track, value, true);
    let l = kit::text(ui, pos2(x + 42.0, cy), Align2::LEFT_CENTER, label_text, body(kit::BODY), MUTED);
    let resp = ui.interact(track.union(l).expand2(vec2(2.0, 4.0)), id, Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp.clicked().then_some(!value)
}

/// « What you need »: ⓘ, the bold title and the text wrapped under it, in the information banner the width of the page.
fn need_banner(ui: &mut Ui, x: f32) {
    let r = kit::row(ui, 82.0);
    let rect = Rect::from_min_size(pos2(x, r.top()), vec2(kit::WIDE, 82.0));
    let p = ui.painter();
    p.rect(rect, 8, BANNER_FILL, Stroke::new(1.0, BANNER_EDGE), StrokeKind::Inside);
    p.text(pos2(x + 21.0, r.top() + 21.0), Align2::CENTER_CENTER, icon::INFO.to_string(), lucide(13.0), LAVENDER);
    kit::text(ui, pos2(x + 39.0, r.top() + 21.0), Align2::LEFT_CENTER, NEED_TITLE, bold(kit::BODY), TEXT);
    kit::paragraph(ui, pos2(x + 39.0, r.top() + 33.5), NEED_TEXT, body(kit::BODY), MUTED, kit::WIDE - 39.0 - 4.0, 19.0);
}

/// The card shown while the list is empty; whether its « Add Live Activity » was clicked.
fn empty_card(ui: &mut Ui, x: f32, width: f32) -> bool {
    let r = kit::row(ui, 90.0);
    let rect = Rect::from_min_size(pos2(x, r.top()), vec2(width, 90.0));
    ui.painter().rect_stroke(rect, 10, Stroke::new(1.0, CARD_EDGE), StrokeKind::Inside);
    kit::text(ui, pos2(x + 24.0, r.top() + 34.0), Align2::LEFT_CENTER, EMPTY_TITLE, semibold(14.0), TEXT);
    kit::text(ui, pos2(x + 24.0, r.top() + 57.0), Align2::LEFT_CENTER, EMPTY_TEXT, body(kit::BODY), MUTED);
    let button = Rect::from_min_size(pos2(rect.right() - 24.0 - 156.0, r.top() + 29.0), vec2(156.0, 32.0));
    kit::primary(ui, button, icon::PLUS, "Add Live Activity", Id::new("live-activities-add-first"), true).clicked()
}

/// A tooltip under its target, centred on it (the original's for the trash can and the upload icon).
fn tip_below(ui: &Ui, id: Id, target: Rect, tip_text: &str) { tip_below_at(ui, id, target, tip_text, 10.0) }
/// [`tip_below`] `gap` under its target.
fn tip_below_at(ui: &Ui, id: Id, target: Rect, tip_text: &str, gap: f32) {
    let hovered = ui.rect_contains_pointer(target);
    let since_id = id.with("tip-since");
    let now = ui.input(|i| i.time);
    if !hovered { ui.ctx().data_mut(|d| d.remove::<f64>(since_id)); return; }
    let since = ui.ctx().data_mut(|d| *d.get_temp_mut_or_insert_with(since_id, || now));
    if now - since < 0.5 { ui.ctx().request_repaint(); return; }
    let galley = ui.painter().layout_no_wrap(tip_text.to_string(), body(12.2), TEXT);
    let size = vec2(galley.size().x + 20.0, 26.0);
    let screen = ui.ctx().content_rect();
    let x = (target.center().x - size.x / 2.0).clamp(screen.left() + 4.0, screen.right() - size.x - 4.0);
    let rect = Rect::from_min_size(pos2(x.round(), (target.bottom() + gap).round()), size);
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, id.with("tip")));
    painter.add(egui::epaint::Shadow { offset: [0, 2], blur: 8, spread: 0, color: Color32::from_black_alpha(90) }.as_shape(rect, 5));
    painter.rect(rect, 5, TIP_FILL, Stroke::new(1.0, TIP_EDGE), StrokeKind::Inside);
    painter.galley(pos2(rect.left() + 10.0, rect.center().y - galley.size().y / 2.0), galley, TEXT);
}

/// A Lucide glyph in a 30-point square lit when hovered (the trash can, the upload icon); its response.
fn square_icon(ui: &mut Ui, center: egui::Pos2, glyph: char, id: Id, tooltip: &str) -> egui::Response {
    let rect = Rect::from_center_size(center, vec2(30.0, 30.0));
    let resp = ui.interact(rect, id, Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, 6, HOVER);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    ui.painter().text(center, Align2::CENTER_CENTER, glyph.to_string(), lucide(13.0), if resp.hovered() { Color32::from_rgb(0xDB, 0xDD, 0xE0) } else { MUTED });
    tip_below(ui, id, rect, tooltip);
    resp
}

/// Small capitals spaced as the original's « TEMPLATE » and « DETAILS ».
fn caps(ui: &Ui, x: f32, cy: f32, s: &str) {
    let mut job = egui::text::LayoutJob::default();
    job.append(s, 0.0, egui::TextFormat { font_id: semibold(11.5), color: MUTED, extra_letter_spacing: 0.9, ..Default::default() });
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    ui.painter().galley(pos2(x, cy - galley.size().y / 2.0), galley, MUTED);
}

/// `s` cut with « … » to fit `width` in `font`.
fn elide(ui: &Ui, s: &str, font: FontId, width: f32) -> String {
    let w = |t: &str| ui.painter().layout_no_wrap(t.to_string(), font.clone(), TEXT).size().x;
    if w(s) <= width { return s.to_string(); }
    let chars: Vec<char> = s.chars().collect();
    let (mut lo, mut hi) = (0usize, chars.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let t: String = chars[..mid].iter().collect::<String>() + "...";
        if w(&t) <= width { lo = mid; } else { hi = mid - 1; }
    }
    chars[..lo].iter().collect::<String>() + "..."
}

/// One activity's card (folded: its title row only). The activity is changed in place; true when its « Upload
/// image » was clicked.
fn activity_card(ui: &mut Ui, x: f32, width: f32, i: usize, a: &mut LiveActivity, dup: bool, accent: Option<[u8; 4]>) -> bool {
    let id = Id::new(("live-activity", i));
    let top = ui.cursor().top();
    let open_id = id.with("open");
    let mut open = ui.ctx().data(|d| d.get_temp::<bool>(open_id).unwrap_or(true));
    let ix = x + 24.0;
    let right = x + width - 24.0;
    let cy = top + 32.0;
    // The trash can and the template's badge, right of the title row.
    let trash = square_icon(ui, pos2(x + width - 32.0, cy), icon::TRASH, id.with("trash"), "Delete");
    if trash.clicked() { ui.ctx().data_mut(|d| d.insert_temp(delete_id(), i)); }
    let badge_text = ui.painter().layout_no_wrap(a.template.name().to_string(), body(12.0), MUTED);
    let badge = Rect::from_min_max(pos2(x + width - 52.5 - badge_text.size().x - 18.0, cy - 12.0), pos2(x + width - 52.5, cy + 11.0));
    ui.painter().rect_filled(badge, 11.5, BADGE);
    ui.painter().galley(pos2(badge.left() + 9.0, badge.center().y - badge_text.size().y / 2.0), badge_text, MUTED);
    // The title (bold, cut before the badge) and its chevron; a click folds the card.
    let title_room = right - 145.0 - ix;
    // A long name a little too wide is drawn narrower (the original's face runs narrower on lower case: its 120
    // letters fit before the badge), a longer one is cut.
    let full = ui.painter().layout_no_wrap(a.name.clone(), semibold(15.2), TEXT).size().x;
    let size = if full > title_room && full * 0.9 <= title_room { 15.2 * title_room / full } else { 15.2 };
    let title = elide(ui, &a.name, semibold(size), title_room);
    let t = kit::text(ui, pos2(ix, cy + 0.5), Align2::LEFT_CENTER, &title, semibold(size), TEXT);
    let c = kit::text(ui, pos2(t.right() + 13.0, cy + 0.5), Align2::CENTER_CENTER,
        &(if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT }).to_string(), lucide(13.0), MUTED);
    let fold = ui.interact(t.union(c).expand(3.0), id.with("fold"), Sense::click());
    if fold.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if fold.clicked() { open = !open; ui.ctx().data_mut(|d| d.insert_temp(open_id, open)); }
    let mut upload = false;
    let bottom = if !open { top + 63.0 } else {
        let help = elide(ui, a.help(), body(kit::BODY), right - ix);
        kit::text(ui, pos2(ix, top + 61.0), Align2::LEFT_CENTER, &help, body(kit::BODY), MUTED);
        caps(ui, ix, top + 99.0, "TEMPLATE");
        let accent_rgba_raw = accent;
        let accent = color(accent.unwrap_or(DEFAULT_ACCENT));
        for (k, t) in Template::ALL.into_iter().enumerate() {
            let r = Rect::from_min_size(pos2(ix + k as f32 * 252.0, top + 119.0), vec2(236.0, 119.0));
            if template_card(ui, r, id.with(("template", k)), t, a.template == t, accent) { a.template = t; }
        }
        caps(ui, ix, top + 270.0, "DETAILS");
        upload = details(ui, ix, top, i, a, accent_rgba_raw);
        if dup {
            let b = Rect::from_min_size(pos2(ix, top + 500.0), vec2(right - ix, 40.0));
            let p = ui.painter();
            p.rect(b, 6, kit::WARN_FILL, Stroke::new(1.0, kit::WARN_EDGE), StrokeKind::Inside);
            p.text(pos2(b.left() + 20.0, b.center().y), Align2::CENTER_CENTER, icon::TRIANGLE_ALERT.to_string(), lucide(15.0), kit::WARN);
            kit::text(ui, pos2(b.left() + 39.0, b.center().y), Align2::LEFT_CENTER, DUPLICATE_WARNING, body(kit::BODY), TEXT);
            top + 565.0
        } else { top + 512.0 }
    };
    let rect = Rect::from_min_max(pos2(x, top), pos2(x + width, bottom));
    ui.painter().rect_stroke(rect, 10, Stroke::new(1.0, CARD_EDGE), StrokeKind::Inside);
    ui.allocate_exact_size(vec2(ui.available_width(), bottom - top), Sense::hover());
    upload
}

/// A template to choose: its name (ticked when chosen) and its preview in the activity's accent. Whether clicked.
fn template_card(ui: &mut Ui, r: Rect, id: Id, t: Template, chosen: bool, accent: Color32) -> bool {
    let resp = ui.interact(r, id, Sense::click());
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(r, 8, MENU_HIGHLIGHT);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if chosen {
        p.rect_stroke(r, 8, Stroke::new(1.0, LAVENDER), StrokeKind::Inside);
        p.rect_stroke(r.shrink(1.0), 7, Stroke::new(1.0, LAVENDER.gamma_multiply(0.45)), StrokeKind::Inside);
        p.text(pos2(r.right() - 18.0, r.top() + 18.0), Align2::CENTER_CENTER, icon::CHECK.to_string(), lucide(13.0), LAVENDER);
    } else {
        p.rect_stroke(r, 8, Stroke::new(1.0, CARD_EDGE), StrokeKind::Inside);
    }
    kit::text(ui, pos2(r.left() + 11.0, r.top() + 18.5), Align2::LEFT_CENTER, t.name(), body(12.0), if chosen { TEXT } else { MUTED });
    let pv = Rect::from_min_max(pos2(r.left() + 11.0, r.top() + 32.0), pos2(r.right() - 11.0, r.top() + 107.0));
    preview(ui, pv, t, accent);
    resp.clicked()
}

/// The template's preview as the original draws it (Order #1042, Pizza order 12:45, Lions 2 – Hawks 1, place 4).
pub fn preview(ui: &Ui, pv: Rect, t: Template, accent: Color32) {
    let p = ui.painter();
    p.rect(pv, 14, PREVIEW_FILL, Stroke::new(1.0, PREVIEW_EDGE), StrokeKind::Inside);
    let tint = |a: f32| Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), (a * 255.0) as u8);
    match t {
        Template::Progress => {
            p.rect_filled(Rect::from_min_size(pos2(pv.left() + 14.0, pv.top() + 21.0), vec2(20.0, 20.0)), 5, accent);
            kit::text(ui, pos2(pv.left() + 41.0, pv.top() + 25.5), Align2::LEFT_CENTER, "Order #1042", bold(11.6), TEXT);
            kit::text(ui, pos2(pv.left() + 40.0, pv.top() + 38.5), Align2::LEFT_CENTER, "Out for delivery", body(10.0), MUTED);
            let track = Rect::from_min_max(pos2(pv.left() + 14.0, pv.top() + 53.0), pos2(pv.right() - 14.0, pv.top() + 59.0));
            p.rect_filled(track, 3, TRACK);
            p.rect_filled(Rect::from_min_max(track.min, pos2(track.left() + track.width() * 0.645, track.bottom())), 3, accent);
        }
        Template::Countdown => {
            p.rect_filled(Rect::from_center_size(pos2(pv.left() + 23.5, pv.center().y), vec2(20.0, 20.0)), 5, accent);
            kit::text(ui, pos2(pv.left() + 41.0, pv.center().y - 6.0), Align2::LEFT_CENTER, "Pizza order", bold(11.6), TEXT);
            kit::text(ui, pos2(pv.left() + 40.0, pv.center().y + 7.0), Align2::LEFT_CENTER, "In the oven", body(10.0), MUTED);
            kit::text(ui, pos2(pv.right() - 14.0, pv.center().y), Align2::RIGHT_CENTER, "12:45", bold(22.0), accent);
        }
        Template::Score => {
            kit::text(ui, pos2(pv.left() + 13.0, pv.center().y - 11.5), Align2::LEFT_CENTER, "Lions", body(9.5), MUTED);
            kit::text(ui, pos2(pv.left() + 13.0, pv.center().y + 6.0), Align2::LEFT_CENTER, "2", bold(20.0), TEXT);
            kit::text(ui, pos2(pv.right() - 15.0, pv.center().y - 11.5), Align2::RIGHT_CENTER, "Hawks", body(9.5), MUTED);
            kit::text(ui, pos2(pv.right() - 15.5, pv.center().y + 6.0), Align2::RIGHT_CENTER, "1", bold(20.0), TEXT);
            let g = p.layout_no_wrap("2nd half".into(), bold(10.0), accent);
            let pill = Rect::from_center_size(pv.center() - vec2(3.0, 0.0), vec2(g.size().x + 16.0, 16.0));
            p.rect_filled(pill, 8, tint(0.25));
            p.galley(pos2(pill.center().x - g.size().x / 2.0, pill.center().y - g.size().y / 2.0), g, accent);
        }
        Template::Queue => {
            let sq = Rect::from_min_size(pos2(pv.left() + 13.0, pv.center().y - 21.0), vec2(42.0, 42.0));
            p.rect_filled(sq, 9, tint(0.2));
            kit::text(ui, sq.center(), Align2::CENTER_CENTER, "4", bold(20.0), accent);
            kit::text(ui, pos2(pv.left() + 65.0, pv.center().y - 6.0), Align2::LEFT_CENTER, "Your place in line", bold(11.6), TEXT);
            kit::text(ui, pos2(pv.left() + 65.0, pv.center().y + 7.0), Align2::LEFT_CENTER, "About 8 min wait", body(10.0), MUTED);
        }
    }
}

/// The × that empties a field, inside its right edge; whether clicked.
fn clear_button(ui: &mut Ui, field: Rect, id: Id) -> bool {
    let c = pos2(field.right() - 18.0, field.center().y);
    let r = Rect::from_center_size(c, vec2(18.0, 18.0));
    let resp = ui.interact(r, id, Sense::click());
    ui.painter().text(c, Align2::CENTER_CENTER, icon::X.to_string(), lucide(13.0), if resp.hovered() { TEXT } else { MUTED });
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp.clicked()
}

/// A field left with its caret at the end of a text too long for it keeps showing that end, as the original's
/// (egui's TextEdit goes back to the start once it loses the focus): the text is painted over it, right-aligned.
fn keep_end(ui: &Ui, rect: Rect, id: Id, e: &kit::Edit, saved: &str) {
    let flag = id.with("keep-end");
    if e.left {
        let at_end = egui::text_edit::TextEditState::load(ui.ctx(), id).and_then(|s| s.cursor.char_range())
            .is_some_and(|r| r.primary.index >= e.text.chars().count());
        ui.ctx().data_mut(|d| if at_end { d.insert_temp(flag, saved.to_string()) } else { d.remove::<String>(flag) });
    }
    if e.focused { return; }
    // Only for the text it was left with.
    if ui.ctx().data(|d| d.get_temp::<String>(flag)).as_deref() != Some(saved) { return; }
    let galley = ui.painter().layout_no_wrap(saved.to_string(), body(kit::BODY), TEXT);
    let inner = rect.shrink2(vec2(10.0, 0.0));
    if galley.size().x <= inner.width() { return; }
    kit::field_frame(ui, rect, false, kit::Border::Normal);
    ui.painter().with_clip_rect(inner).galley(pos2(inner.right() - galley.size().x, rect.center().y - galley.size().y / 2.0), galley, TEXT);
}

/// DETAILS: Name, Android Channel Name, Description, Accent Color and Icon. True when « Upload image » was clicked.
fn details(ui: &mut Ui, ix: f32, top: f32, i: usize, a: &mut LiveActivity, rgba: Option<[u8; 4]>) -> bool {
    let col = 480.0;
    let ix2 = ix + col + 16.0;
    kit::label(ui, ix, top + 300.0, "Name", true);
    kit::label(ui, ix2, top + 300.0, "Android Channel Name", false);
    // Name: saved as typed; emptied, the default name until something is typed (left empty, it shows that name).
    let name_rect = Rect::from_min_size(pos2(ix, top + 314.0), vec2(col, 32.0));
    let name_id = Id::new(("live-activity-name", i));
    let e = kit::edit(ui, name_rect, name_id, &a.name, "", kit::any, kit::Border::Normal);
    keep_end(ui, name_rect, name_id, &e, &a.name);
    if e.changed { a.name = if e.text.trim().is_empty() { DEFAULT_NAME.into() } else { e.text.clone() }; }
    let channel_rect = Rect::from_min_size(pos2(ix2, top + 314.0), vec2(col, 32.0));
    let hint = elide(ui, &a.name, body(kit::BODY), col - 20.0);
    let channel_id = Id::new(("live-activity-channel", i));
    let e = kit::edit(ui, channel_rect, channel_id, &a.channel, &hint, kit::any, kit::Border::Normal);
    if e.changed { a.channel = e.text.clone(); }
    if !kit::draft(ui, channel_id, &a.channel).is_empty() && clear_button(ui, channel_rect, channel_id.with("clear")) {
        a.channel.clear();
        ui.ctx().data_mut(|d| d.remove::<String>(channel_id.with("draft")));
    }
    kit::label(ui, ix, top + 371.0, "Description", false);
    let desc_rect = Rect::from_min_size(pos2(ix, top + 385.0), vec2(col * 2.0 + 16.0, 32.0));
    let desc_id = Id::new(("live-activity-description", i));
    let e = kit::edit(ui, desc_rect, desc_id, &a.description, "What this card is for", kit::any, kit::Border::Normal);
    if e.changed { a.description = e.text.clone(); }
    if !kit::draft(ui, desc_id, &a.description).is_empty() && clear_button(ui, desc_rect, desc_id.with("clear")) {
        a.description.clear();
        ui.ctx().data_mut(|d| d.remove::<String>(desc_id.with("draft")));
    }
    kit::label(ui, ix, top + 442.0, "Accent Color", false);
    kit::label(ui, ix2, top + 442.0, "Icon", false);
    let accent_rect = Rect::from_min_size(pos2(ix, top + 456.0), vec2(col, 32.0));
    picker::field(ui, accent_rect, i, a, rgba);
    // Icon: « Upload image » (the system's file dialog) and the upload icon, the image's name once there is one.
    let up = Rect::from_min_size(pos2(ix2, top + 456.0), vec2(139.0, 32.0));
    let mut upload = kit::button(ui, up, icon::UPLOAD, "Upload image", Id::new(("live-activity-upload", i))).clicked();
    if !a.icon.is_empty() {
        let name = elide(ui, &crate::media::name(&a.icon), body(kit::BODY), col - 139.0 - 80.0);
        kit::text(ui, pos2(up.right() + 12.0, up.center().y), Align2::LEFT_CENTER, &name, body(kit::BODY), MUTED);
        if clear_button(ui, Rect::from_min_max(pos2(ix2, up.top()), pos2(ix2 + col - 30.0, up.bottom())), Id::new(("live-activity-icon-clear", i))) { a.icon.clear(); }
    }
    let center = pos2(ix2 + col - 16.0, up.center().y);
    if square_icon(ui, center, icon::UPLOAD, Id::new(("live-activity-upload-icon", i)), "Upload asset").clicked() { upload = true; }
    upload
}

/// « Upload image »: the system's file dialog; the image chosen is copied with the project's media and becomes the
/// activity's icon (cancelled: nothing changes, as the original).
fn upload_icon(app: &mut FlowApp, a: &mut LiveActivity) {
    let Some(path) = crate::file_dialog::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg"]).pick_file() else { return };
    match crate::media::import_file(&path, &crate::media::storage_dir(app.path.as_deref())) {
        Ok(source) => {
            if !app.project.assets.contains(&source) { app.project.scope().assets.push(source.clone()); }
            a.icon = source;
        }
        Err(error) => app.toast(error),
    }
}

/// « Delete <Name>? »: the page veiled behind it (egui doesn't blur), Cancel and the red Delete.
fn delete_dialog(app: &mut FlowApp, ui: &mut Ui) {
    let Some(i) = ui.ctx().data(|d| d.get_temp::<usize>(delete_id())) else { return };
    let mut list = stored(&app.project);
    let Some(a) = list.get(i).cloned() else { ui.ctx().data_mut(|d| d.remove::<usize>(delete_id())); return };
    let ctx = ui.ctx().clone();
    let screen = ctx.content_rect();
    let mut close = ctx.input(|inp| inp.key_pressed(egui::Key::Escape));
    let mut delete = false;
    egui::Area::new(Id::new("live-activities-delete-veil")).order(egui::Order::Foreground).fixed_pos(screen.min).show(&ctx, |ui| {
        let (veil, _) = ui.allocate_exact_size(screen.size(), Sense::click());
        ui.painter().rect_filled(veil, 0, Color32::from_black_alpha(150));
        let width = 438.0;
        let mut job = egui::text::LayoutJob::default();
        job.append(&format!("Delete {}?", a.name), 0.0, egui::TextFormat { font_id: bold(20.0), color: TEXT, line_height: Some(23.0), extra_letter_spacing: -0.45, ..Default::default() });
        job.wrap.max_width = width - 64.0;
        job.wrap.break_anywhere = true;
        let title = ui.fonts_mut(|f| f.layout_job(job));
        let height = 32.0 + title.size().y + 24.0 + 51.0 + 47.0;
        let rect = Rect::from_center_size(screen.center(), vec2(width, height.round()));
        let p = ui.painter();
        p.add(egui::epaint::Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(120) }.as_shape(rect, 12));
        p.rect(rect, 12, PANEL, Stroke::new(1.0, Color32::from_rgb(0x2A, 0x2E, 0x34)), StrokeKind::Inside);
        let title_h = title.size().y;
        p.galley(pos2(rect.left() + 32.0, rect.top() + 32.0), title, TEXT);
        let text_y = rect.top() + 32.0 + title_h + 24.0;
        p.text(pos2(rect.left() + 32.0, text_y), Align2::LEFT_CENTER, "No action uses it.", body(14.0), MUTED);
        let by = text_y + 51.0;
        let del = Rect::from_center_size(pos2(rect.right() - 32.0 - 36.0, by), vec2(72.0, 31.0));
        let cancel = Rect::from_center_size(pos2(del.left() - 13.0 - 32.0, by), vec2(64.0, 31.0));
        let dr = ui.interact(del, Id::new("live-activities-delete-yes"), Sense::click());
        let cr = ui.interact(cancel, Id::new("live-activities-delete-no"), Sense::click());
        let p = ui.painter();
        p.rect_filled(del, 6, if dr.hovered() { DANGER_BUTTON.gamma_multiply(0.85) } else { DANGER_BUTTON });
        p.text(del.center(), Align2::CENTER_CENTER, "Delete", body(14.0), Color32::WHITE);
        if cr.hovered() { p.rect_filled(cancel, 6, MENU_HIGHLIGHT); }
        p.text(cancel.center(), Align2::CENTER_CENTER, "Cancel", body(14.0), TEXT);
        if dr.hovered() || cr.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        delete = dr.clicked();
        close |= cr.clicked();
    });
    if delete {
        list.remove(i);
        store(app.project.scope(), &list);
        // The folding of the cards after it follows them.
        for k in i..list.len() {
            let next = ctx.data(|d| d.get_temp::<bool>(Id::new(("live-activity", k + 1)).with("open")));
            ctx.data_mut(|d| match next { Some(v) => d.insert_temp(Id::new(("live-activity", k)).with("open"), v), None => d.remove::<bool>(Id::new(("live-activity", k)).with("open")) });
        }
    }
    if delete || close { ctx.data_mut(|d| d.remove::<usize>(delete_id())); }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> crate::model::Project { crate::model::project_from_template("Blank", "mytesta") }

    #[test]
    fn hex_colours_are_read_and_written() {
        assert_eq!(parse_hex("FF0000"), Some([255, 0, 0, 255]));
        assert_eq!(parse_hex("#4b39ef"), Some([0x4B, 0x39, 0xEF, 255]));
        assert_eq!(parse_hex("#f00"), Some([255, 0, 0, 255]));
        assert_eq!(parse_hex("80FF0000"), Some([255, 0, 0, 0x80]));
        for bad in ["zzz", "", "#12345", "GG0000"] { assert_eq!(parse_hex(bad), None, "{bad}"); }
        assert_eq!(hex_text([255, 89, 99, 255]), "#FF5963");
        assert_eq!(hex_text([255, 0, 0, 0x80]), "#80FF0000");
    }

    #[test]
    fn the_list_is_saved_read_back_and_reset() {
        let mut p = project();
        assert!(activities(&p).is_empty() && !enabled(&p));
        setting::live_activities::ENABLED.set(&mut p, true);
        let list = vec![
            LiveActivity { name: "Order".into(), template: Template::Countdown, channel: "Orders".into(), description: "Food".into(), accent: "#FF0000".into(), icon: "/tmp/i.png".into() },
            LiveActivity { accent: "Error".into(), template: Template::Queue, ..Default::default() },
        ];
        store(&mut p, &list);
        let back = crate::model::project_from_json(&crate::model::project_to_json(&p)).unwrap();
        assert_eq!(activities(&back), list);
        assert_eq!(accent_rgba(&back, "Error"), Some([0xFF, 0x59, 0x63, 0xFF]));
        assert_eq!(accent_rgba(&back, "#FF0000"), Some([255, 0, 0, 255]));
        assert_eq!(accent_rgba(&back, ""), None);
        assert_eq!(list[1].channel_name(), DEFAULT_NAME);
        assert_eq!(list[1].help(), Template::Queue.description());
        assert_eq!(list[0].help(), "Food");
        reset(&mut p);
        assert!(!setting::live_activities::LIST.is_set(&p) && !setting::live_activities::ENABLED.is_set(&p));
    }

    #[test]
    fn two_activities_of_one_name_are_an_error() {
        let mut p = project();
        setting::live_activities::ENABLED.set(&mut p, true);
        store(&mut p, &[LiveActivity::default(), LiveActivity { name: "Score".into(), ..Default::default() }]);
        assert!(issues(&p).is_empty());
        store(&mut p, &[LiveActivity::default(), LiveActivity::default()]);
        assert_eq!(issues(&p), vec![(2, "Live Activities Config — 2 live activities are named \"Live Activity\". Give each one its own name in Settings > Live Activities.".to_string())]);
        setting::live_activities::ENABLED.set(&mut p, false);
        assert!(issues(&p).is_empty(), "off, the page has no problem");
    }

    #[test]
    fn theme_colours_follow_the_originals_order() {
        let names: Vec<String> = theme_colors(&project()).into_iter().map(|(n, _)| n).collect();
        assert_eq!(&names[12..16], &["Success", "Warning", "Error", "Info"]);
        assert_eq!(names[0], "Primary");
    }
}

#[cfg(test)]
mod ui_tests {
    use crate::settings_parity::{parse_state, render};

    fn texts(state: serde_json::Value) -> String {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/live-activities");
        let state = parse_state(&state).unwrap();
        let file = render(&state, &dir).unwrap();
        std::fs::read_to_string(file.with_extension("txt")).unwrap()
    }
    fn has(t: &str, s: &str) -> bool { t.lines().any(|l| l.ends_with(&format!("\t{s}"))) }

    #[test]
    fn the_switch_reveals_the_page_and_add_makes_a_card() {
        let t = texts(serde_json::json!({"capture": "off", "section": "Live Activities"}));
        assert!(has(&t, "Enable Live Activities") && !t.contains(super::NEED_TITLE), "{t}");
        let t = texts(serde_json::json!({"capture": "on", "section": "Live Activities", "steps": [{"click": "Enable Live Activities"}]}));
        assert!(has(&t, super::NEED_TITLE) && has(&t, super::EMPTY_TITLE), "{t}");
        let t = texts(serde_json::json!({"capture": "added", "section": "Live Activities", "settings": {"live_activities.enabled": "true"}, "steps": [{"click": "Add Live Activity"}]}));
        assert!(has(&t, "Live Activity") && has(&t, "TEMPLATE") && has(&t, "Unset") && has(&t, super::Template::Progress.description()), "{t}");
    }

    #[test]
    fn the_hex_field_takes_what_is_typed() {
        let list = serde_json::to_string(&[super::LiveActivity::default()]).unwrap();
        let t = texts(serde_json::json!({"capture": "hex", "section": "Live Activities", "settings": {"live_activities.enabled": "true", "live_activities.list": list},
            "steps": [{"click": "Unset"}, {"type": "FF0000"}, {"blur": true}]}));
        assert!(has(&t, "#FF0000") && !has(&t, "Unset"), "{t}");
        let t = texts(serde_json::json!({"capture": "hex-bad", "section": "Live Activities", "settings": {"live_activities.enabled": "true", "live_activities.list": list},
            "steps": [{"click": "Unset"}, {"type": "zzz"}, {"blur": true}]}));
        assert!(has(&t, "Unset"), "{t}");
    }

    #[test]
    fn a_duplicate_name_warns_on_the_card_and_delete_asks_first() {
        let list = serde_json::to_string(&[super::LiveActivity::default(), super::LiveActivity::default()]).unwrap();
        let t = texts(serde_json::json!({"capture": "dup", "section": "Live Activities", "settings": {"live_activities.enabled": "true", "live_activities.list": list}, "steps": [{"scroll": -2000}]}));
        assert!(has(&t, super::DUPLICATE_WARNING), "{t}");
        let one = serde_json::to_string(&[super::LiveActivity::default()]).unwrap();
        let t = texts(serde_json::json!({"capture": "delete", "section": "Live Activities", "settings": {"live_activities.enabled": "true", "live_activities.list": one},
            "steps": [{"click_at": [1417, 308]}]}));
        assert!(has(&t, "No action uses it.") && has(&t, "Cancel"), "{t}");
        let t = texts(serde_json::json!({"capture": "deleted", "section": "Live Activities", "settings": {"live_activities.enabled": "true", "live_activities.list": one},
            "steps": [{"click_at": [1417, 308]}, {"click": "y>540:Delete"}]}));
        assert!(has(&t, super::EMPTY_TITLE), "{t}");
    }

    #[test]
    fn upload_image_opens_the_file_dialog_and_a_cancel_changes_nothing() {
        let one = serde_json::to_string(&[super::LiveActivity::default()]).unwrap();
        let _ = crate::file_dialog::asked();
        let t = texts(serde_json::json!({"capture": "upload", "section": "Live Activities", "settings": {"live_activities.enabled": "true", "live_activities.list": one},
            "steps": [{"click": "Upload image"}]}));
        assert_eq!(crate::file_dialog::asked().len(), 1, "one dialog opened");
        assert!(has(&t, "Upload image") && has(&t, "Unset"), "{t}");
    }

    #[test]
    fn switching_off_resets_the_page() {
        let one = serde_json::to_string(&[super::LiveActivity::default()]).unwrap();
        let t = texts(serde_json::json!({"capture": "off-again", "section": "Live Activities", "settings": {"live_activities.enabled": "true", "live_activities.list": one},
            "steps": [{"click": "Enable Live Activities"}, {"click": "Enable Live Activities"}]}));
        assert!(has(&t, super::EMPTY_TITLE), "the list was emptied: {t}");
    }
}
