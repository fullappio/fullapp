use super::{accent_button, bold, chip, fold_section, goto, icon, lucide, paragraph, paragraph_height, regular, row, show_toast_kind, space, status_pill, text,
    text_at, BODY, SECTION, SUBTITLE, TITLE};
use egui::{pos2, vec2, Align2, Id, Rect, Sense, Stroke, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

pub const INSET: f32 = 28.0;
pub const WIDE: f32 = 1040.0;

fn card_scroll(ui: &mut Ui, salt: impl std::hash::Hash, content: impl FnOnce(&mut Ui, Rect, f32)) {
    let card = ui.ctx().data(|d| d.get_temp::<Rect>(Id::new("settings_card_rect"))).unwrap_or_else(|| ui.max_rect());
    let inner = card.shrink(1.0);
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        egui::ScrollArea::vertical().id_salt(salt).auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            ui.set_width(inner.width());
            let x = inner.left() + INSET;
            content(ui, inner, x);
        });
    });
}

pub fn page(ui: &mut Ui, salt: &str, content: impl FnOnce(&mut Ui, Rect, f32)) {
    card_scroll(ui, salt, content);
}

pub fn titled_page(ui: &mut Ui, id: &str, title: &str, subtitle: &str, chips: &[(char, &str, &str)], content: impl FnOnce(&mut Ui, Rect, f32)) {
    card_scroll(ui, (id, "scroll"), |ui, inner, x| {
        titled_header(ui, id, inner.width(), x, title, subtitle, chips);
        ui.set_width(inner.right() - 20.0 - x);
        content(ui, inner, x);
    });
}

pub fn titled_header(ui: &mut Ui, id: &str, width: f32, x: f32, title: &str, subtitle: &str, chips: &[(char, &str, &str)]) {
    ui.add_space(28.5);
    let (r, _) = ui.allocate_exact_size(vec2(width, 25.0), Sense::hover());
    let t = text_at(ui, x, r.center().y, title, bold(TITLE), color(ui, Role::FormText));
    let mut cx = t.right() + 10.5;
    for (i, (g, label, url)) in chips.iter().enumerate() {
        let chip_id = ui.id().with(("chip", (id, i)));
        let (rect, clicked) = chip(ui, cx, r.center().y, *g, label, chip_id);
        if clicked { ui.ctx().open_url(egui::OpenUrl::new_tab(*url)); }
        cx = rect.right() + 10.0;
    }
    ui.add_space(4.0);
    let (r, _) = ui.allocate_exact_size(vec2(width, 17.0), Sense::hover());
    text_at(ui, x, r.center().y, subtitle, regular(SUBTITLE), color(ui, Role::FormTextMuted));
}

pub fn header(ui: &mut Ui, x: f32, title: &str, docs: Option<&str>, subtitle: &str) {
    space(ui, 28.5);
    let r = row(ui, 25.0);
    let t = text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, title, bold(TITLE), color(ui, Role::FormText));
    if let Some(url) = docs {
        let (_, clicked) = chip(ui, t.right() + 10.5, r.center().y, icon::BOOK_OPEN, &t!("page-docs"), Id::new(("page-docs", title)));
        if clicked { ui.ctx().open_url(egui::OpenUrl::new_tab(url)); }
    }
    space(ui, 4.0);
    let h = paragraph_height(ui, subtitle, regular(SUBTITLE), WIDE, 20.0).max(17.0);
    let r = row(ui, h);
    if h > 17.0 {
        paragraph(ui, pos2(x, r.top() - 1.5), subtitle, regular(SUBTITLE), color(ui, Role::FormTextMuted), WIDE, 20.0);
    } else {
        text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, subtitle, regular(SUBTITLE), color(ui, Role::FormTextMuted));
    }
}

fn title_with_chips(ui: &mut Ui, x: f32, title: &str, chips: &[(char, &str, &str)], salt: &str, gap: f32, skip_empty: bool) {
    space(ui, 28.5);
    let r = row(ui, 25.0);
    let t = text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, title, bold(TITLE), color(ui, Role::FormText));
    let mut cx = t.right() + 10.5;
    for (g, label_text, url) in chips {
        let (rect, clicked) = chip(ui, cx, r.center().y, *g, label_text, Id::new((salt, title, *label_text)));
        if clicked && !(skip_empty && url.is_empty()) { ui.ctx().open_url(egui::OpenUrl::new_tab(*url)); }
        cx = rect.right() + gap;
    }
    space(ui, 4.0);
}

pub fn header_chips(ui: &mut Ui, x: f32, title: &str, chips: &[(char, &str, &str)], subtitle: &[(&str, Option<&str>)]) {
    title_with_chips(ui, x, title, chips, "integration-chip", 10.0, false);
    let r = row(ui, 17.0);
    let mut at = x;
    for (part, link) in subtitle {
        let tint = color(ui, if link.is_some() { Role::FormLinkStrong } else { Role::FormTextMuted });
        let rect = text(ui, pos2(at, r.center().y), Align2::LEFT_CENTER, part, regular(SUBTITLE), tint);
        if let Some(url) = link {
            let resp = ui.interact(rect, Id::new(("integration-subtitle-link", *part)), Sense::click());
            if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
            if resp.clicked() { ui.ctx().open_url(egui::OpenUrl::new_tab(*url)); }
        }
        at = rect.right();
    }
}

pub fn app_header(ui: &mut Ui, x: f32, title: &str, chips: &[(char, &str, &str)], subtitle: &str) {
    title_with_chips(ui, x, title, chips, "app-settings-header-chip", 8.0, true);
    let r = row(ui, 17.0);
    text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, subtitle, regular(SUBTITLE), color(ui, Role::FormTextMuted));
}

pub fn rule(ui: &mut Ui, card: Rect) {
    let r = row(ui, 1.0);
    ui.painter().with_clip_rect(card).hline(card.x_range(), r.center().y, Stroke::new(1.0, color(ui, Role::FormRule)));
}

#[allow(clippy::too_many_arguments)]
pub fn section(ui: &mut Ui, card: Rect, x: f32, title: &str, foldable: bool, open_default: bool, chips: &[(char, &str, &str)], content: impl FnOnce(&mut Ui)) {
    let r = row(ui, 1.0);
    ui.painter().with_clip_rect(card).hline(card.x_range(), r.center().y, Stroke::new(1.0, color(ui, Role::FormRule)));
    space(ui, 11.5);
    let id = Id::new(("app-details-section", title));
    let mut open = !foldable || ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(open_default));
    let r = row(ui, if chips.is_empty() { 18.0 } else { 24.0 });
    let t = text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, title, bold(SECTION), color(ui, Role::FormText));
    let mut end = t.right();
    if foldable {
        let c = text(ui, pos2(t.right() + 14.0, r.center().y + 0.5), Align2::CENTER_CENTER,
            &(if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT }).to_string(), lucide(13.0), color(ui, Role::FormTextMuted));
        end = c.right();
        let resp = ui.interact(t.union(c).expand(3.0), id.with("fold"), Sense::click());
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if resp.clicked() { open = !open; ui.ctx().data_mut(|d| d.insert_temp(id, open)); }
    }
    let mut cx = end + if foldable { 14.0 } else { 10.0 };
    for (glyph_char, name, url) in chips {
        let (cr, clicked) = chip(ui, cx, r.center().y, *glyph_char, name, id.with(*name));
        if clicked && !url.is_empty() { ui.ctx().open_url(egui::OpenUrl::new_tab(*url)); }
        cx = cr.right() + 8.0;
    }
    if open {
        space(ui, 13.0);
        content(ui);
        space(ui, 20.0);
    } else {
        space(ui, 12.0);
    }
}

pub fn deployment(ui: &mut Ui, card: Rect, x: f32, right: f32, id: Id, deployed: bool) {
    let (open, top) = fold_section(ui, id, card, x, &t!("page-deployment-status"));
    if !open { goto(ui, top + 45.0); return; }
    let cy = top + 58.5;
    let (label, tint) = if deployed { (t!("page-deployed"), color(ui, Role::StatusOn)) } else { (t!("page-not-deployed"), color(ui, Role::StatusOff)) };
    status_pill(ui, x, cy, &label, tint);
    let b = Rect::from_min_max(pos2(right - 95.0, cy - 15.5), pos2(right, cy + 15.5));
    if accent_button(ui, b, icon::ROCKET, &t!("page-deploy"), id.with("deploy"), true, regular(BODY)).clicked() {
        show_toast_kind(ui.ctx(), &t!("page-deploy-hint"), true);
    }
    goto(ui, top + 90.0);
}
