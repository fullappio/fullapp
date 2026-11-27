//! PROJECT SETUP › Best practices as FlutterFlow Studio 7.2.44 draws it, measured on its captures
//! (evidence/settings-parite-20261121/flutterflow/02-project-setup/08-best-practices, 1600×1000): the practices
//! written for this project and for the person, then FullApp's three practices (Typed data, Error states,
//! Environments), each at Off, Guide, Warn or Block, with « Just for me: Guide » while the project says Off.
//! What the levels do is in crate::setting::project_setup::best_practice::rules.
use crate::studio::FlowApp;
use crate::setting::project_setup::best_practice::rules::{self as rules, Custom, Level, Personal};
use fullapp_ui::control::{self as kit, regular, bold, ACCENT, FIELD_BORDER, MENU_HIGHLIGHT, MUTED, NOTE, PANEL, TEXT, WIDE};
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui};

pub const SUBTITLE: &str = "Pick how closely agents follow each practice in this project. Practices apply to edits made by agents: the FullApp agent panel, the home screen agent, and coding agents using FullApp's tools. Edits you make by hand in the editor are never checked. A team requirement holds for agents that use those tools; an agent that edits the project file directly can skip it, so treat it as strong guidance rather than a lock.";
pub const PROJECT_NONE: &str = "None yet. Ask your agent to write a practice for this project; it adds it to fullapp/project.json.";
pub const PERSONAL_NONE: &str = "None yet. Ask your agent to write a practice just for you; it follows you into every project you open.";
pub const TIP_JUST_FOR_ME: &str = "Turns on Guide for you in every project, without changing it for anyone else.";

const BADGE_FILL: Color32 = Color32::from_rgb(0x23, 0x27, 0x2D);

/// The person's practices, read once from their preferences and kept in the context while the page is drawn.
fn personal(ctx: &egui::Context) -> Personal {
    let id = Id::new("best-practices-personal");
    if let Some(p) = ctx.data(|d| d.get_temp::<Personal>(id)) { return p; }
    let p = rules::personal();
    ctx.data_mut(|d| d.insert_temp(id, p.clone()));
    p
}
fn save_personal(ctx: &egui::Context, p: &Personal) {
    ctx.data_mut(|d| d.insert_temp(Id::new("best-practices-personal"), p.clone()));
    rules::save_personal(p);
}

fn tip_below(ui: &Ui, id: Id, target: Rect, text: &str, gap: f32) {
    fullapp_ui::control::tip_with(ui, id, target, text, fullapp_ui::control::TipStyle::ENVIRONMENTS.wrap(345.0).below(gap));
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    kit::page(ui, "best-practices", |ui, _card, x| content(app, ui, x));
}

fn content(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    kit::header(ui, x, "Best practices", None, SUBTITLE);
    let mut mine = personal(ui.ctx());
    // This project's practices, then the person's.
    let mut custom = rules::project_custom(&app.project);
    section(ui, x, "This project", PROJECT_NONE, custom.is_empty());
    let mut changed = false;
    for (i, c) in custom.iter_mut().enumerate() {
        changed |= custom_card(ui, x, c, Id::new(("best-practices-project", i)));
    }
    if changed { rules::set_project_custom(app.project.scope(), &custom); }
    section(ui, x, "Just for you", PERSONAL_NONE, mine.custom.is_empty());
    let mut changed = false;
    for (i, c) in mine.custom.iter_mut().enumerate() {
        changed |= custom_card(ui, x, c, Id::new(("best-practices-personal", i)));
    }
    if changed { save_personal(ui.ctx(), &mine); }
    // FullApp's practices.
    kit::space(ui, 10.0);
    for (i, practice) in rules::PRACTICES.iter().enumerate() {
        if i > 0 { kit::space(ui, 8.0); }
        let level = rules::level(&app.project, practice.id);
        let just = mine.guides(practice.id);
        let (picked, toggled) = practice_card(ui, x, practice.name, Some("FullApp"), practice.description, level, (level == Level::Off).then_some(just), Id::new(("best-practices", practice.id)));
        if let Some(l) = picked { rules::set_level(app.project.scope(), practice.id, l); }
        if let Some(on) = toggled {
            mine.set_guide(practice.id, on);
            save_personal(ui.ctx(), &mine);
        }
    }
    kit::space(ui, 24.0);
}

/// « This project » / « Just for you » and, while it has none, what to do.
fn section(ui: &mut Ui, x: f32, title: &str, none: &str, empty: bool) {
    kit::space(ui, if title == "This project" { 16.0 } else { 13.0 });
    let r = kit::row(ui, 18.0);
    kit::text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, title, bold(14.0), TEXT);
    if empty {
        kit::space(ui, 9.0);
        let r = kit::row(ui, 17.0);
        kit::text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, none, regular(NOTE), MUTED);
    } else {
        kit::space(ui, 8.0);
    }
}

/// A practice written by an agent: its card, without the badge; true when its level changed.
fn custom_card(ui: &mut Ui, x: f32, c: &mut Custom, id: Id) -> bool {
    kit::space(ui, 8.0);
    let (picked, _) = practice_card(ui, x, &c.name, None, &c.description, c.level, None, id);
    match picked { Some(l) if l != c.level => { c.level = l; true } _ => false }
}

/// A practice's card: its name (and badge), its description, the four levels and, when given, « Just for me:
/// Guide ». The level clicked, the box's new value.
#[allow(clippy::too_many_arguments)]
fn practice_card(ui: &mut Ui, x: f32, name: &str, badge: Option<&str>, description: &str, level: Level, just: Option<bool>, id: Id) -> (Option<Level>, Option<bool>) {
    let left = x + 16.0;
    let width = WIDE - 33.0;
    // Its lines 20 apart, the last one 20 high too.
    let desc_h = (kit::paragraph_height(ui, description, regular(14.0), width, 20.0) / 20.0).ceil() * 20.0;
    let h = 45.0 + desc_h + 12.0 + 30.0 + if just.is_some() { 40.0 } else { 15.0 };
    let card = kit::card(ui, x, x + WIDE - 1.0, h);
    let top = card.top();
    let t = kit::text(ui, pos2(left, top + 27.5), Align2::LEFT_CENTER, name, bold(14.0), TEXT);
    if let Some(b) = badge {
        kit::badge(ui, t.right() + 8.0, top + 27.5, b, regular(12.0), BADGE_FILL, MUTED, 18.0, 9.0);
    }
    kit::paragraph(ui, pos2(left, top + 45.0), description, regular(14.0), TEXT, width, 20.0);
    let by = top + 45.0 + desc_h + 12.0;
    let mut picked = None;
    let mut bx = left;
    // The original's buttons: 44, 61, 56 and 58 wide, 4 apart.
    for (l, w) in Level::ALL.into_iter().zip([44.0, 61.0, 56.0, 58.0]) {
        let galley = ui.painter().layout_no_wrap(l.name().to_string(), kit::semibold(13.0), TEXT);
        let rect = Rect::from_min_size(pos2(bx, by), vec2(w, 30.0));
        let bid = id.with(l.name());
        let resp = ui.interact(rect, bid, Sense::click());
        let chosen = l == level;
        let p = ui.painter();
        if chosen {
            p.rect_filled(rect, 6, ACCENT);
        } else {
            p.rect(rect, 6, if resp.hovered() { MENU_HIGHLIGHT } else { PANEL }, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
        }
        p.galley(pos2(rect.center().x - galley.size().x / 2.0, rect.center().y - galley.size().y / 2.0), galley, if chosen { Color32::WHITE } else { TEXT });
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        tip_below(ui, bid, rect, l.tooltip(), 11.0);
        if resp.clicked() && !chosen { picked = Some(l); }
        bx = rect.right() + 4.0;
    }
    let mut toggled = None;
    if let Some(on) = just {
        let cy = by + 30.0 + 15.5;
        let (l, clicked) = kit::checkbox(ui, left + 1.5, cy, id.with("just-for-me"), "Just for me: Guide", regular(12.2), TEXT, on);
        tip_below(ui, id.with("just-for-me-tip"), l.union(Rect::from_center_size(pos2(left + 8.0, cy), vec2(14.0, 14.0))), TIP_JUST_FOR_ME, 19.0);
        toggled = clicked;
    }
    (picked, toggled)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_page_says_fullapp_where_the_original_says_flutterflow() {
        for text in [super::SUBTITLE, super::PROJECT_NONE, super::PERSONAL_NONE] {
            assert!(!text.contains("FlutterFlow") && !text.contains("fft "), "{text}");
        }
    }
}
