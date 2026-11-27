use super::{field_frame, frame, glyph, icon, lucide, lucide_light, regular, semibold, text, text_at, Border, BODY};
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Key, Rect, Response, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Paint, Role};

fn paint_select_box(ui: &Ui, rect: Rect, shown: &str, tint: Color32) {
    ui.painter().with_clip_rect(rect.shrink(1.0)).text(pos2(rect.left() + 11.0, rect.center().y), Align2::LEFT_CENTER, shown, regular(BODY), tint);
    glyph(ui, pos2(rect.right() - 16.5, rect.center().y + 0.5), icon::CHEVRON_DOWN, 13.0, color(ui, Role::FormTextMuted));
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SelectStyle { pub empty: Option<&'static str>, pub pointer: bool, pub muted_placeholder: bool, pub hover_fill: Option<Paint>, pub menu_radius: u8 }

impl SelectStyle {
    pub const APP_DETAILS: Self = Self { empty: None, pointer: false, muted_placeholder: false, hover_fill: None, menu_radius: 6 };
    pub const APP_SETTINGS: Self = Self { empty: Some("select-no-matches"), pointer: true, muted_placeholder: false, hover_fill: None, menu_radius: 6 };
    pub const AUTHENTICATION: Self = Self { muted_placeholder: true, ..Self::APP_SETTINGS };
    pub const MOBILE_DEPLOYMENT: Self = Self { empty: None, pointer: true, muted_placeholder: true, hover_fill: Some(Paint::Role(Role::FormSelectHover)), menu_radius: 8 };
}

pub fn select(ui: &mut Ui, rect: Rect, id: Id, current: usize, options: &[&str]) -> Option<usize> {
    select_with(ui, rect, id, Some(current), options, "", SelectStyle::APP_DETAILS)
}

pub fn select_hint(ui: &mut Ui, rect: Rect, id: Id, current: Option<usize>, options: &[&str], placeholder: &str) -> Option<usize> {
    select_with(ui, rect, id, current, options, placeholder, SelectStyle::APP_SETTINGS)
}

pub fn select_with(ui: &mut Ui, rect: Rect, id: Id, current: Option<usize>, options: &[&str], placeholder: &str, style: SelectStyle) -> Option<usize> {
    let open_id = id.with("open");
    let mut open = ui.ctx().data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    let resp = ui.interact(rect, id, Sense::click());
    let (ink, muted, panel, edge, highlight) = (color(ui, Role::FormText), color(ui, Role::FormTextMuted), color(ui, Role::FormSurface), color(ui, Role::FormFieldEdge), color(ui, Role::FormHover));
    let shadow = color(ui, Role::Shadow);
    match style.hover_fill {
        Some(hover) => { ui.painter().rect(rect, 6, if resp.hovered() { hover.on(ui) } else { panel }, Stroke::new(1.0, edge), StrokeKind::Inside); }
        None => field_frame(ui, rect, false, Border::Normal),
    }
    let (shown, tint) = match current.and_then(|i| options.get(i)) { Some(o) => (*o, ink), None => (placeholder, if style.muted_placeholder { muted } else { ink }) };
    paint_select_box(ui, rect, shown, tint);
    if style.pointer && resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { open = !open; }
    let mut picked = None;
    if open {
        let rows = if style.empty.is_some() { options.len().max(1) } else { options.len() };
        let menu = Rect::from_min_size(pos2(rect.left(), rect.bottom() + 4.0), vec2(rect.width(), rows as f32 * 32.0 + 10.0));
        let area = egui::Area::new(id.with("menu")).order(egui::Order::Foreground).fixed_pos(menu.min).show(ui.ctx(), |ui| {
            let (m, _) = ui.allocate_exact_size(menu.size(), Sense::click());
            let p = ui.painter();
            p.add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: shadow }.as_shape(m, 6));
            p.rect(m, style.menu_radius, panel, Stroke::new(1.0, edge), StrokeKind::Inside);
            if let Some(empty) = style.empty.filter(|_| options.is_empty()) {
                p.text(pos2(m.left() + 13.0, m.top() + 21.0), Align2::LEFT_CENTER, fullapp_i18n::tr(&crate::LOCALE, empty), regular(BODY), muted);
            }
            let item_at = |i: usize| Rect::from_min_size(pos2(m.left() + 5.0, m.top() + 5.0 + i as f32 * 32.0), vec2(m.width() - 10.0, 32.0));
            let hovered_any = (0..options.len()).any(|i| ui.rect_contains_pointer(item_at(i)));
            for (i, o) in options.iter().enumerate() {
                let item = item_at(i);
                let r = ui.interact(item, id.with(("item", i)), Sense::click());
                let lit = if hovered_any { r.hovered() } else { Some(i) == current };
                if lit { ui.painter().rect_filled(item.shrink2(vec2(0.0, 1.0)), 4, highlight); }
                ui.painter().text(pos2(item.left() + 8.0, item.center().y), Align2::LEFT_CENTER, *o, regular(BODY), ink);
                if Some(i) == current {
                    ui.painter().text(pos2(item.right() - 14.5, item.center().y), Align2::CENTER_CENTER, icon::CHECK.to_string(), lucide(13.0), ink);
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

pub fn select_box(ui: &mut Ui, rect: Rect, id: impl std::hash::Hash, shown: &str) -> Response {
    let response = ui.interact(rect, ui.id().with(("select", id)), Sense::click());
    field_frame(ui, rect, false, Border::Normal);
    paint_select_box(ui, rect, shown, color(ui, Role::FormText));
    if response.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    response
}

pub enum ListResult { Open, Picked(usize), Closed }

pub fn list_popup(ctx: &egui::Context, id: Id, anchor: Rect, options: &[String], current: usize, query: Option<&mut String>) -> ListResult {
    list_popup_with(ctx, id, anchor, options, Some(current), query, &t!("select-no-matches"))
}

pub fn list_popup_plain(ctx: &egui::Context, id: Id, anchor: Rect, options: &[String], current: Option<usize>, empty: &str) -> ListResult {
    list_popup_with(ctx, id, anchor, options, current, None, empty)
}

pub fn list_popup_search(ctx: &egui::Context, id: Id, anchor: Rect, options: &[String], query: &str, empty: &str) -> ListResult {
    ctx.data_mut(|d| d.insert_temp(id.with("highlight"), query.trim().to_lowercase()));
    if !query.trim().is_empty() && !options.is_empty() && ctx.input(|i| i.key_pressed(Key::Enter)) { return ListResult::Picked(0); }
    list_popup_with(ctx, id, anchor, options, if query.trim().is_empty() { None } else { Some(0) }, None, empty)
}

fn list_popup_with(ctx: &egui::Context, id: Id, anchor: Rect, options: &[String], current: Option<usize>, query: Option<&mut String>, empty: &str) -> ListResult {
    let searching = query.is_some();
    let q = query.as_ref().map(|q| q.trim().to_lowercase()).unwrap_or_default();
    let shown: Vec<usize> = (0..options.len()).filter(|i| q.is_empty() || options[*i].to_lowercase().contains(&q)).collect();
    let rows = shown.len().clamp(1, 10) as f32;
    let head = if searching { 40.0 } else { 0.0 };
    let rect = Rect::from_min_size(pos2(anchor.left(), anchor.bottom() + 4.0), vec2(anchor.width(), head + rows * 32.0 + 10.0));
    let mut result = ListResult::Open;
    let mut query = query;
    egui::Area::new(id).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        let (ink, muted, highlight) = (color(ui, Role::FormText), color(ui, Role::FormTextMuted), color(ui, Role::FormHover));
        ui.allocate_rect(rect, Sense::click());
        let p = ui.painter();
        p.add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: color(ui, Role::Shadow) }.as_shape(rect, 6));
        p.rect(rect, 6, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormFieldEdge)), StrokeKind::Inside);
        if let Some(q) = query.as_deref_mut() {
            let f = Rect::from_min_size(pos2(rect.left() + 5.0, rect.top() + 5.0), vec2(rect.width() - 10.0, 32.0));
            field_frame(ui, f, true, Border::Normal);
            glyph(ui, pos2(f.left() + 15.0, f.center().y), icon::SEARCH, 13.0, muted);
            let fid = id.with("search");
            ui.put(Rect::from_min_max(pos2(f.left() + 31.0, f.top() + 1.0), pos2(f.right() - 6.0, f.bottom() - 1.0)), egui::TextEdit::singleline(q).id(fid).frame(false)
                .vertical_align(egui::Align::Center).font(regular(BODY)).text_color(ink).hint_text(egui::RichText::new(t!("search")).color(muted).font(regular(BODY))));
            ui.memory_mut(|m| m.request_focus(fid));
        }
        let list = Rect::from_min_max(pos2(rect.left() + 5.0, rect.top() + 5.0 + head), pos2(rect.right() - 5.0, rect.bottom() - 5.0));
        if shown.is_empty() {
            text_at(ui, list.left() + 8.0, list.top() + 16.0, empty, regular(BODY), muted);
            return;
        }
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(list).layout(egui::Layout::top_down(egui::Align::Min)));
        egui::ScrollArea::vertical().id_salt(id.with("scroll")).max_height(list.height()).auto_shrink([false, false]).show(&mut child, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let hovered_any = ui.rect_contains_pointer(list);
            for i in &shown {
                let (item, r) = ui.allocate_exact_size(vec2(list.width(), 32.0), Sense::click());
                let lit = if hovered_any { r.hovered() } else { Some(*i) == current };
                if lit { ui.painter().rect_filled(item.shrink2(vec2(0.0, 1.0)), 4, highlight); }
                let found = ui.ctx().data(|d| d.get_temp::<String>(id.with("highlight"))).filter(|q| !q.is_empty());
                match found.as_ref().and_then(|q| options[*i].to_lowercase().find(q.as_str()).map(|at| (at, q.len()))) {
                    Some((at, len)) if options[*i].is_char_boundary(at) && options[*i].is_char_boundary(at + len) => {
                        let o = &options[*i];
                        let mut job = egui::text::LayoutJob::default();
                        let fmt = |f: FontId, c: Color32| egui::TextFormat { font_id: f, color: c, ..Default::default() };
                        job.append(&o[..at], 0.0, fmt(regular(BODY), muted));
                        job.append(&o[at..at + len], 0.0, fmt(semibold(BODY), ink));
                        job.append(&o[at + len..], 0.0, fmt(regular(BODY), muted));
                        let g = ui.painter().layout_job(job);
                        ui.painter().galley(pos2(item.left() + 8.0, item.center().y - g.size().y / 2.0), g, ink);
                    }
                    _ => { ui.painter().text(pos2(item.left() + 8.0, item.center().y), Align2::LEFT_CENTER, &options[*i], regular(BODY), ink); }
                }
                if found.is_none() && Some(*i) == current { ui.painter().text(pos2(item.right() - 14.5, item.center().y), Align2::CENTER_CENTER, icon::CHECK.to_string(), lucide(13.0), ink); }
                if r.clicked() { result = ListResult::Picked(*i); }
            }
        });
    });
    if !matches!(result, ListResult::Picked(_)) {
        let pointer = ctx.input(|i| i.pointer.interact_pos());
        let outside = ctx.input(|i| i.pointer.any_pressed()) && !pointer.is_some_and(|p| rect.contains(p) || anchor.contains(p));
        if outside || ctx.input(|i| i.key_pressed(Key::Escape)) { result = ListResult::Closed; }
    }
    result
}

pub fn dropdown(ui: &mut Ui, id: Id, rect: Rect, value: &str, hint: &str, choices: &[String], lead: Option<(char, Color32)>) -> Option<String> {
    let response = ui.interact(rect, id, Sense::click());
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    frame(ui, rect, false, response.hovered() || open);
    let (ink, muted, highlight, panel, edge) = (color(ui, Role::FormText), color(ui, Role::FormTextMuted), color(ui, Role::FormHover), color(ui, Role::FormSurface), color(ui, Role::FormPopupEdge));
    let mut x = rect.left() + 12.0;
    if let Some((ch, lead_color)) = lead { glyph(ui, pos2(rect.left() + 18.0, rect.center().y), ch, 14.0, lead_color); x = rect.left() + 33.0; }
    let shown = if value.is_empty() { hint } else { value };
    let clip = ui.painter().with_clip_rect(Rect::from_min_max(rect.min, pos2(rect.right() - 30.0, rect.bottom())));
    clip.text(pos2(x, rect.center().y), Align2::LEFT_CENTER, shown, regular(13.0), if value.is_empty() { muted } else { ink });
    glyph(ui, pos2(rect.right() - 16.0, rect.center().y), icon::CHEVRON_DOWN, 13.0, muted);
    if response.clicked() { open = !open; }
    let mut picked = None;
    if open {
        let list_w = ui.data(|d| d.get_temp::<f32>(Id::new("dropdown_list_width"))).unwrap_or(rect.width()).max(rect.width());
        let list = Rect::from_min_size(pos2(rect.left(), rect.bottom() + 4.0), vec2(list_w, 8.0 + 32.0 * choices.len() as f32));
        let area = egui::Area::new(id.with("list")).order(egui::Order::Foreground).fixed_pos(list.min).show(ui.ctx(), |ui| {
            let (r, _) = ui.allocate_exact_size(list.size(), Sense::hover());
            ui.painter().rect(r, 6.0, panel, Stroke::new(1.0, edge), StrokeKind::Inside);
            let hovered_any = (0..choices.len()).any(|i| ui.rect_contains_pointer(Rect::from_min_size(pos2(r.left() + 4.0, r.top() + 4.0 + 32.0 * i as f32), vec2(r.width() - 8.0, 32.0))));
            for (i, c) in choices.iter().enumerate() {
                let row = Rect::from_min_size(pos2(r.left() + 4.0, r.top() + 4.0 + 32.0 * i as f32), vec2(r.width() - 8.0, 32.0));
                let rr = ui.interact(row, id.with(("item", i)), Sense::click());
                let lit = if hovered_any { rr.hovered() } else { c == value };
                if lit { ui.painter().rect_filled(row.shrink2(vec2(0.0, 1.0)), 4.0, highlight); }
                text(ui, pos2(row.left() + 8.0, row.center().y), Align2::LEFT_CENTER, c, regular(13.0), ink);
                if c == value { glyph(ui, pos2(row.right() - 14.0, row.center().y), icon::CHECK, 13.0, ink); }
                if rr.clicked() { picked = Some(c.clone()); }
            }
        });
        let outside = ui.input(|i| i.pointer.any_pressed()) && !response.hovered() && !area.response.rect.contains(ui.input(|i| i.pointer.interact_pos().unwrap_or_default()));
        if picked.is_some() || outside || ui.input(|i| i.key_pressed(Key::Escape)) { open = false; }
    }
    ui.data_mut(|d| d.insert_temp(open_id, open));
    picked
}

pub fn glyph_select_box(ui: &mut Ui, width: f32, glyph_char: Option<char>, text: &str, muted: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 30.0), Sense::click());
    ui.painter().rect(rect, 6, if response.hovered() { color(ui, Role::SurfaceRaised) } else { Color32::TRANSPARENT }, Stroke::new(1.0, color(ui, Role::PanelFieldEdge)), StrokeKind::Inside);
    let mut x = rect.left() + 10.0;
    if let Some(g) = glyph_char {
        ui.painter().text(pos2(x + 6.0, rect.center().y), Align2::CENTER_CENTER, g.to_string(), lucide_light(13.0), color(ui, Role::TextMuted));
        x += 22.0;
    }
    let clip = ui.painter().with_clip_rect(Rect::from_min_max(rect.min, pos2(rect.right() - 26.0, rect.bottom())));
    clip.text(pos2(x, rect.center().y), Align2::LEFT_CENTER, text, FontId::proportional(14.0), color(ui, if muted { Role::TextMuted } else { Role::Text }));
    ui.painter().text(rect.right_center() - vec2(14.0, 0.0), Align2::CENTER_CENTER, icon::CHEVRON_DOWN.to_string(), lucide_light(12.0), color(ui, Role::TextMuted));
    response
}

pub fn font_box(ui: &mut Ui, width: f32, name: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 30.0), Sense::click());
    ui.painter().rect(rect, 6, if response.hovered() { color(ui, Role::SurfaceRaised) } else { Color32::TRANSPARENT }, Stroke::new(1.0, color(ui, Role::FormFieldEdge)), StrokeKind::Inside);
    let variant = if name.eq_ignore_ascii_case("Inter Tight") { crate::inter_tight_family() } else { egui::FontFamily::Proportional };
    ui.painter().text(rect.left_center() + vec2(7.0, 0.0), Align2::LEFT_CENTER, name, FontId::new(13.0, variant), color(ui, Role::Text));
    ui.painter().text(rect.right_center() - vec2(16.0, 0.0), Align2::CENTER_CENTER, icon::CHEVRON_DOWN.to_string(), lucide(14.0), color(ui, Role::TextMuted));
    response
}
