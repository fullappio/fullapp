use crate::studio::FlowApp;
use crate::setting::project_setup::best_practice::rules::{self as rules, Custom, Level, Personal};
use fullapp_ui::control::{self as kit, regular, bold, NOTE, WIDE};
use egui::{pos2, vec2, Align2, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

pub const SUBTITLE: &str = "Pick how closely agents follow each practice in this project. Practices apply to edits made by agents: the FullApp agent panel, the home screen agent, and coding agents using FullApp's tools. Edits you make by hand in the editor are never checked. A team requirement holds for agents that use those tools; an agent that edits the project file directly can skip it, so treat it as strong guidance rather than a lock.";
pub const PROJECT_NONE: &str = "None yet. Ask your agent to write a practice for this project; it adds it to fullapp/project.json.";
pub const PERSONAL_NONE: &str = "None yet. Ask your agent to write a practice just for you; it follows you into every project you open.";
pub const TIP_JUST_FOR_ME: &str = "Turns on Guide for you in every project, without changing it for anyone else.";

fn level_name(level: Level) -> String {
    match level {
        Level::Off => t!("build-setting-best-practice-off"),
        Level::Guide => t!("build-setting-best-practice-guide"),
        Level::Warn => t!("build-setting-best-practice-warn"),
        Level::Block => t!("build-setting-best-practice-block"),
    }
}

fn level_tip(level: Level) -> String {
    match level {
        Level::Off => t!("build-setting-best-practice-off-tip"),
        Level::Guide => t!("build-setting-best-practice-guide-tip"),
        Level::Warn => t!("build-setting-best-practice-warn-tip"),
        Level::Block => t!("build-setting-best-practice-block-tip"),
    }
}

fn practice_text(practice: &rules::Practice) -> (String, String) {
    match practice.id {
        "typed_data" => (t!("build-setting-best-practice-typed-data"), t!("build-setting-best-practice-typed-data-description")),
        "error_states" => (t!("build-setting-best-practice-error-states"), t!("build-setting-best-practice-error-states-description")),
        "environments" => (t!("build-setting-best-practice-environments"), t!("build-setting-best-practice-environments-description")),
        _ => (practice.name.to_string(), practice.description.to_string()),
    }
}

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
    kit::header(ui, x, &t!("build-setting-best-practice-best-practices"), None, &t!("build-setting-best-practice-subtitle"));
    let mut mine = personal(ui.ctx());
    let mut custom = rules::project_custom(&app.project);
    section(ui, x, true, &t!("build-setting-best-practice-this-project"), &t!("build-setting-best-practice-project-none"), custom.is_empty());
    let mut changed = false;
    for (i, c) in custom.iter_mut().enumerate() {
        changed |= custom_card(ui, x, c, Id::new(("best-practices-project", i)));
    }
    if changed { rules::set_project_custom(app.project.scope(), &custom); }
    section(ui, x, false, &t!("build-setting-best-practice-just-for-you"), &t!("build-setting-best-practice-personal-none"), mine.custom.is_empty());
    let mut changed = false;
    for (i, c) in mine.custom.iter_mut().enumerate() {
        changed |= custom_card(ui, x, c, Id::new(("best-practices-personal", i)));
    }
    if changed { save_personal(ui.ctx(), &mine); }
    kit::space(ui, 10.0);
    for (i, practice) in rules::PRACTICES.iter().enumerate() {
        if i > 0 { kit::space(ui, 8.0); }
        let level = rules::level(&app.project, practice.id);
        let just = mine.guides(practice.id);
        let (name, description) = practice_text(practice);
        let (picked, toggled) = practice_card(ui, x, &name, Some("FullApp"), &description, level, (level == Level::Off).then_some(just), Id::new(("best-practices", practice.id)));
        if let Some(l) = picked { rules::set_level(app.project.scope(), practice.id, l); }
        if let Some(on) = toggled {
            mine.set_guide(practice.id, on);
            save_personal(ui.ctx(), &mine);
        }
    }
    kit::space(ui, 24.0);
}

fn section(ui: &mut Ui, x: f32, first: bool, title: &str, none: &str, empty: bool) {
    kit::space(ui, if first { 16.0 } else { 13.0 });
    let r = kit::row(ui, 18.0);
    kit::text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, title, bold(14.0), color(ui, Role::FormText));
    if empty {
        kit::space(ui, 9.0);
        let r = kit::row(ui, 17.0);
        kit::text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, none, regular(NOTE), color(ui, Role::FormTextMuted));
    } else {
        kit::space(ui, 8.0);
    }
}

fn custom_card(ui: &mut Ui, x: f32, c: &mut Custom, id: Id) -> bool {
    kit::space(ui, 8.0);
    let (picked, _) = practice_card(ui, x, &c.name, None, &c.description, c.level, None, id);
    match picked { Some(l) if l != c.level => { c.level = l; true } _ => false }
}

#[allow(clippy::too_many_arguments)]
fn practice_card(ui: &mut Ui, x: f32, name: &str, badge: Option<&str>, description: &str, level: Level, just: Option<bool>, id: Id) -> (Option<Level>, Option<bool>) {
    let left = x + 16.0;
    let width = WIDE - 33.0;
    let desc_h = (kit::paragraph_height(ui, description, regular(14.0), width, 20.0) / 20.0).ceil() * 20.0;
    let h = 45.0 + desc_h + 12.0 + 30.0 + if just.is_some() { 40.0 } else { 15.0 };
    let card = kit::card(ui, x, x + WIDE - 1.0, h);
    let top = card.top();
    let t = kit::text(ui, pos2(left, top + 27.5), Align2::LEFT_CENTER, name, bold(14.0), color(ui, Role::FormText));
    if let Some(b) = badge {
        kit::badge(ui, t.right() + 8.0, top + 27.5, b, regular(12.0), color(ui, Role::BuildSettingBestPracticeBadge), color(ui, Role::FormTextMuted), 18.0, 9.0);
    }
    kit::paragraph(ui, pos2(left, top + 45.0), description, regular(14.0), color(ui, Role::FormText), width, 20.0);
    let by = top + 45.0 + desc_h + 12.0;
    let mut picked = None;
    let mut bx = left;
    for (l, w) in Level::ALL.into_iter().zip([44.0, 61.0, 56.0, 58.0]) {
        let galley = ui.painter().layout_no_wrap(level_name(l), kit::semibold(13.0), color(ui, Role::FormText));
        let rect = Rect::from_min_size(pos2(bx, by), vec2(w, 30.0));
        let bid = id.with(l.name());
        let resp = ui.interact(rect, bid, Sense::click());
        let chosen = l == level;
        let p = ui.painter();
        if chosen {
            p.rect_filled(rect, 6, color(ui, Role::FormAccent));
        } else {
            p.rect(rect, 6, color(ui, if resp.hovered() { Role::FormHover } else { Role::FormSurface }), Stroke::new(1.0, color(ui, Role::FormFieldEdge)), StrokeKind::Inside);
        }
        p.galley(pos2(rect.center().x - galley.size().x / 2.0, rect.center().y - galley.size().y / 2.0), galley, color(ui, if chosen { Role::AccentText } else { Role::FormText }));
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        tip_below(ui, bid, rect, &level_tip(l), 11.0);
        if resp.clicked() && !chosen { picked = Some(l); }
        bx = rect.right() + 4.0;
    }
    let mut toggled = None;
    if let Some(on) = just {
        let cy = by + 30.0 + 15.5;
        let ink = color(ui, Role::FormText);
        let (l, clicked) = kit::checkbox(ui, left + 1.5, cy, id.with("just-for-me"), &t!("build-setting-best-practice-just-for-me-guide"), regular(12.2), ink, on);
        tip_below(ui, id.with("just-for-me-tip"), l.union(Rect::from_center_size(pos2(left + 8.0, cy), vec2(14.0, 14.0))), &t!("build-setting-best-practice-tip-just-for-me"), 19.0);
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
