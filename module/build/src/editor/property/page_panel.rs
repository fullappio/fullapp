pub use fullapp_build_core::editor::property::page_panel::*;
use crate::studio::FlowApp;
use crate::editor::tone::ff;
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use fullapp_ui::control::{glyph, regular, text};
use crate::core::model::*;
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Rect, Response, Sense, Stroke, StrokeKind, Ui};
use crate::editor::Editor;

fn bold(size: f32) -> FontId { FontId::new(size, crate::render::bold_family()) }
const LUCIDE: &str = "lucide-light";
const FLUTTERFLOW_ICONS: &str = "flutterflow-icons";
const VISIBILITY: (&str, &str) = ("Visibility", "opacity add animated opacity");
const SCAFFOLD_TITLE: &str = "Page (Scaffold) Properties";
const NAV_TITLE: &str = "Nav Bar Item Properties";
const ADDITIONAL_TITLE: &str = "Additional Flutter Properties";
const SCAFFOLD_CODE: &str = "Scaffold(";

fn light(size: f32) -> FontId { FontId::new(size, egui::FontFamily::Name(LUCIDE.into())) }
fn ff_icon(size: f32) -> FontId { FontId::new(size, egui::FontFamily::Name(FLUTTERFLOW_ICONS.into())) }
fn mono(size: f32) -> FontId { FontId::monospace(size) }

fn tip_box(ctx: &egui::Context, at: egui::Pos2, align: Align2, id: impl std::hash::Hash, s: &str) {
    let bright = color(ctx, Role::FormText);
    let mut job = egui::text::LayoutJob::simple(ff(s), regular(13.0), bright, 280.0);
    for sec in &mut job.sections { sec.format.line_height = Some(16.0); }
    let galley = ctx.fonts_mut(|f| f.layout_job(job));
    let size = vec2(galley.size().x + 16.0, galley.size().y + 8.0);
    let rect = align.anchor_size(at, size);
    let screen = ctx.content_rect();
    let rect = rect.translate(vec2((screen.right() - 11.0 - rect.right()).min(0.0) + (screen.left() + 4.0 - rect.left()).max(0.0), 0.0));
    let rect = Rect::from_min_size(rect.min.round(), rect.size());
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::new(("page_tip", id))));
    painter.rect(rect, 6, color(ctx, Role::FormSurface), Stroke::new(1.0, color(ctx, Role::BuildPropsTipEdge)), StrokeKind::Inside);
    painter.galley(rect.min + vec2(8.0, 4.0), galley, bright);
}

fn tip_under_at(ui: &Ui, anchor: Rect, center_x: f32, id: impl std::hash::Hash, s: &str) {
    tip_box(ui.ctx(), pos2(center_x, anchor.bottom() + 6.0), Align2::CENTER_TOP, id, s);
}

fn tip_under(ui: &Ui, anchor: Rect, id: impl std::hash::Hash, s: &str) { tip_under_at(ui, anchor, anchor.center().x, id, s); }

fn tip_above(ui: &Ui, anchor: Rect, id: impl std::hash::Hash, s: &str) {
    tip_box(ui.ctx(), pos2(anchor.center().x, anchor.top() - 9.0), Align2::CENTER_BOTTOM, id, s);
}

fn rested(ui: &Ui, response: &Response) -> bool {
    if !response.hovered() { return false; }
    let still = ui.input(|i| i.pointer.time_since_last_movement());
    if still < 0.35 { ui.ctx().request_repaint_after(std::time::Duration::from_millis(60)); return false; }
    true
}

fn label_text(ui: &Ui, pos: egui::Pos2, align: Align2, s: &str, q: &str, size: f32, tone: Color32) -> Rect {
    let found = (!q.is_empty()).then(|| s.to_lowercase().find(&q.to_lowercase())).flatten();
    let Some(start) = found else { return text(ui, pos, align, s, regular(size), tone) };
    let end = start + q.len();
    let mut job = egui::text::LayoutJob::default();
    let hit = color(ui, Role::BuildPropsSearchHit);
    for (part, font, c) in [(&s[..start], regular(size), tone), (&s[start..end], bold(size), hit), (&s[end..], regular(size), tone)] {
        if !part.is_empty() { job.append(part, 0.0, egui::TextFormat { font_id: font, color: c, ..Default::default() }); }
    }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let rect = align.anchor_size(pos, galley.size());
    ui.painter().galley(rect.min, galley, tone);
    rect
}

#[allow(clippy::too_many_arguments)]
fn field(ui: &mut Ui, rect: Rect, id: Id, value: &mut String, hint: &str, error: bool, font: FontId, pad: f32) -> Response {
    let focused = ui.memory(|m| m.has_focus(id));
    let edge = if error { color(ui, Role::BuildPropsDanger) } else if focused { color(ui, Role::BuildPropsFocusEdge) } else { color(ui, Role::FormFieldEdge) };
    ui.painter().rect(rect, 8, color(ui, Role::BuildPropsCardFill), Stroke::new(1.0, edge), StrokeKind::Inside);
    let inner = Rect::from_min_max(pos2(rect.left() + pad, rect.top() + 1.0), pos2(rect.right() - pad, rect.bottom() - 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.add_sized(inner.size(), egui::TextEdit::singleline(value).id(id).frame(false).font(font.clone()).text_color(color(ui, Role::FormText))
        .hint_text(egui::RichText::new(hint).font(font).color(color(ui, Role::FormTextMuted))).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center))
}

fn switch(ui: &mut Ui, right: f32, cy: f32, on: bool, id: Id) -> Response {
    let rect = Rect::from_min_size(pos2(right - 30.0, cy - 9.0), vec2(30.0, 18.0));
    let response = ui.interact(rect, id, Sense::click());
    fullapp_ui::control::switch_fit(ui, rect, on);
    response
}

fn switch_row(ui: &mut Ui, label: &str, on: &mut bool, tip_text: &str, q: &str) -> bool {
    let key = label;
    let shown = ff(label);
    let label = shown.as_str();
    let width = ui.available_width();
    let (row, _) = ui.allocate_exact_size(vec2(width, 40.0), Sense::hover());
    let room = width - 46.0;
    let galley = ui.fonts_mut(|f| f.layout(label.to_string(), regular(LABEL), color(ui, Role::FormTextMuted), room));
    let label_rect = if galley.rows.len() > 1 || q.is_empty() {
        let r = Rect::from_min_size(pos2(row.left(), row.center().y - galley.size().y / 2.0), galley.size());
        if q.is_empty() { ui.painter().galley(r.min, galley, color(ui, Role::FormTextMuted)); r }
        else { label_text(ui, pos2(row.left(), row.center().y), Align2::LEFT_CENTER, label, q, LABEL, color(ui, Role::FormTextMuted)) }
    } else { label_text(ui, pos2(row.left(), row.center().y), Align2::LEFT_CENTER, label, q, LABEL, color(ui, Role::FormTextMuted)) };
    let lr = ui.interact(label_rect, ui.id().with(("switch-label", key)), Sense::click());
    if !tip_text.is_empty() && rested(ui, &lr) { tip_above(ui, label_rect, ("switch-tip", key), tip_text); }
    let sw = switch(ui, row.right(), row.center().y, *on, ui.id().with(("switch", key)));
    sw.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, *on, label));
    if sw.clicked() || lr.clicked() { *on = !*on; return true; }
    false
}

fn label_row(ui: &mut Ui, label: &str, q: &str) -> Rect {
    let label = ff(label);
    let label = label.as_str();
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::hover());
    label_text(ui, pos2(row.left(), row.center().y), Align2::LEFT_CENTER, label, q, LABEL, color(ui, Role::FormTextMuted))
}

fn add_button(ui: &mut Ui, rect: Rect, label: &str, id: Id, strong: bool) -> Response {
    let label = ff(label);
    let label = label.as_str();
    let response = ui.interact(rect, id, Sense::click());
    ui.painter().rect_filled(rect, 8, color(ui, if response.hovered() { Role::BuildPropsAddHover } else { Role::BuildPropsCardFill }));
    let font = if strong { bold(13.0) } else { regular(13.0) };
    let w = fullapp_ui::control::width(ui, label, font.clone()) + 22.0;
    let x = rect.center().x - w / 2.0;
    glyph(ui, pos2(x + 6.0, rect.center().y), PLUS, 14.0, color(ui, Role::FormText));
    text(ui, pos2(x + 22.0, rect.center().y), Align2::LEFT_CENTER, label, font, color(ui, Role::FormText));
    response
}

fn discard_save(ui: &mut Ui, right: f32, top: f32, id: Id, strong: bool) -> (bool, bool) {
    let font = if strong { bold(13.0) } else { regular(13.0) };
    let save = Rect::from_min_size(pos2(right - 70.0, top), vec2(70.0, 30.0));
    let discard = Rect::from_min_size(pos2(save.left() - 95.0, top), vec2(86.0, 30.0));
    let d = ui.interact(discard, id.with("discard"), Sense::click());
    let s = ui.interact(save, id.with("save"), Sense::click());
    ui.painter().rect_filled(discard, 8, color(ui, if d.hovered() { Role::BuildPropsAddHover } else { Role::BuildPropsCardFill }));
    text(ui, discard.center(), Align2::CENTER_CENTER, &t!("build-props-discard"), font.clone(), color(ui, Role::FormText));
    ui.painter().rect_filled(save, 8, color(ui, if s.hovered() { Role::BuildPropsSaveHover } else { Role::Accent }));
    text(ui, save.center(), Align2::CENTER_CENTER, &t!("save"), font, color(ui, Role::AccentText));
    (d.clicked(), s.clicked())
}

fn checkbox(ui: &mut Ui, left: f32, cy: f32, on: bool, label: &str, id: Id) -> (bool, f32) {
    let bx = Rect::from_min_size(pos2(left, cy - 8.0), vec2(16.0, 16.0));
    let label = ff(label);
    let label = label.as_str();
    let label_rect = text(ui, pos2(bx.right() + 8.0, cy), Align2::LEFT_CENTER, label, regular(LABEL), color(ui, Role::FormTextMuted));
    let response = ui.interact(bx.union(label_rect), id, Sense::click());
    if on {
        ui.painter().rect_filled(bx, 4, color(ui, Role::BuildPropsCheckOn));
        glyph(ui, bx.center(), CHECK, 12.0, color(ui, Role::AccentText));
    } else {
        ui.painter().rect(bx, 4, Color32::TRANSPARENT, Stroke::new(1.0, color(ui, Role::BuildPropsCheckOff)), StrokeKind::Inside);
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, label));
    (response.clicked(), label_rect.right())
}

fn cards_id(page: u64) -> Id { Id::new(("page_cards", page)) }

pub fn any_card_open(ctx: &egui::Context, page: u64) -> bool {
    ctx.data(|d| d.get_temp::<Cards>(cards_id(page))).is_some_and(|c| c.open.iter().any(|o| *o))
}

pub fn header_cards(editor: &mut Editor, ui: &mut Ui) {
    let Some(page) = editor.page().cloned() else { return };
    let id = cards_id(page.id);
    let mut cards: Cards = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    if ui.ctx().data_mut(|d| d.remove_temp::<bool>(Id::new("variable_create_page_parameter"))).unwrap_or(false) {
        cards.open[0] = true;
        let mut params = cards.params.clone().unwrap_or_else(|| page.params.clone());
        params.push(new_parameter());
        cards.folded.resize(params.len() - 1, false);
        cards.folded.push(false);
        cards.params = Some(params);
        cards.focus_param = true;
    }
    if ui.ctx().data_mut(|d| d.remove_temp::<bool>(Id::new("variable_create_function"))).unwrap_or(false) {
        editor.left = crate::studio::LeftTab::CustomCode;
    }
    let right = ui.max_rect().right() - 6.0;
    let left = right - 288.0;
    let top = ui.cursor().top() - 1.0;
    let mut y = top;
    let bg = ui.painter().add(egui::Shape::Noop);
    for i in 0..3 {
        let row = Rect::from_min_max(pos2(left, y), pos2(right, y + 41.0));
        let title = ff(["Page Parameters", "Route Settings", "Page Imports"][i]);
        let response = ui.interact(row, id.with(("row", i)), Sense::click());
        if !cards.open[i] && ui.rect_contains_pointer(row) {
            let corners = if i == 0 { egui::CornerRadius { nw: 12, ne: 12, sw: 0, se: 0 } } else { egui::CornerRadius::ZERO };
            ui.painter().rect_filled(row, corners, color(ui, Role::BuildPropsRowHover));
        }
        text(ui, pos2(row.left() + 12.0, row.center().y), Align2::LEFT_CENTER, &title, bold(12.7), color(ui, Role::FormText));
        let icon = Rect::from_center_size(pos2(row.right() - 20.0, row.center().y), vec2(22.0, 22.0));
        let icon_response = ui.interact(icon, id.with(("icon", i)), Sense::click());
        let open = cards.open[i];
        if open {
            glyph(ui, icon.center(), MINUS, 15.0, color(ui, Role::FormText));
            if rested(ui, &icon_response) { tip_under(ui, icon, id.with(("tip", i)), &t!("build-props-minimize")); }
        } else {
            if i == 1 { text(ui, pos2(row.right() - 33.0, row.center().y), Align2::RIGHT_CENTER, &page.route, regular(12.0), color(ui, Role::FormTextMuted)); }
            let lit = response.hovered() || icon_response.hovered();
            ui.painter().text(icon.center(), Align2::CENTER_CENTER, PENCIL.to_string(), light(15.0), if lit { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
            if rested(ui, &icon_response) { tip_under(ui, icon, id.with(("tip", i)), &t!("edit")); }
        }
        if icon_response.clicked() || (!open && response.clicked()) {
            cards.open[i] = !open;
            if cards.open[i] && i == 0 && page.params.is_empty() { cards.params = None; }
        }
        y = row.bottom();
        if cards.open[i] {
            let body_top = y;
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(left + 13.0, body_top), pos2(right - 12.0, body_top + 2000.0)))
                .layout(egui::Layout::top_down(egui::Align::Min)));
            child.spacing_mut().item_spacing = vec2(0.0, 0.0);
            match i {
                0 => parameters_body(editor, &mut child, &page, &mut cards),
                1 => route_body(editor, &mut child, &page),
                _ => imports_body(editor, &mut child, &page, &mut cards),
            }
            y = child.min_rect().bottom().max(body_top);
        }
    }
    let card = Rect::from_min_max(pos2(left, top), pos2(right, y + 1.0));
    ui.painter().set(bg, egui::Shape::rect_filled(card.with_max_y(y + 14.0), egui::CornerRadius { nw: 12, ne: 12, sw: 0, se: 0 }, color(ui, Role::BuildPropsHeadFill)));
    ui.allocate_rect(Rect::from_min_max(pos2(ui.max_rect().left(), top - 6.0), pos2(right, y + 1.0)), Sense::hover());
    ui.data_mut(|d| d.insert_temp(id, cards));
    ui.add_space(-ui.spacing().item_spacing.y);
}

fn parameter_card(ui: &mut Ui, v: &mut Variable, n: usize, folded: &mut bool, focus: bool, id: Id, types: &[(String, VarType, &'static str)]) -> bool {
    let left = ui.max_rect().left();
    let width = ui.available_width();
    let top = ui.cursor().top();
    let head = Rect::from_min_size(pos2(left, top), vec2(width, 42.0));
    let mut remove = false;
    let bg = ui.painter().add(egui::Shape::Noop);
    let title = if v.name.trim().is_empty() { t!("build-props-parameter-n", number = n.to_string()) } else { v.name.clone() };
    text(ui, pos2(head.left() + 13.0, head.center().y), Align2::LEFT_CENTER, &title, fullapp_ui::control::semibold(13.0), color(ui, Role::FormText));
    let trash = Rect::from_center_size(pos2(head.right() - 46.0, head.center().y), vec2(24.0, 24.0));
    let tr = ui.interact(trash, id.with("trash"), Sense::click());
    if tr.hovered() { ui.painter().rect_filled(trash, 5, color(ui, Role::BuildPropsTrashHover)); }
    glyph(ui, trash.center(), TRASH, 14.0, if tr.hovered() { color(ui, Role::BuildPropsDanger) } else { color(ui, Role::FormTextMuted) });
    if rested(ui, &tr) { tip_under(ui, trash, id.with("trash-tip"), &t!("remove")); }
    if tr.clicked() { remove = true; }
    let chevron = Rect::from_center_size(pos2(head.right() - 20.0, head.center().y), vec2(22.0, 22.0));
    let cr = ui.interact(chevron, id.with("fold"), Sense::click());
    glyph(ui, chevron.center(), if *folded { CHEVRON_UP } else { CHEVRON_DOWN }, 14.0, if cr.hovered() { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
    if cr.clicked() { *folded = !*folded; }
    let mut bottom = head.bottom();
    if !*folded {
        ui.painter().hline(head.x_range(), head.bottom(), Stroke::new(1.0, color(ui, Role::BuildPropsCardRule)));
        let x = left + 12.0;
        let w = width - 24.0;
        let mut y = head.bottom();
        text(ui, pos2(x, y + 21.0), Align2::LEFT_CENTER, &t!("build-props-parameter-name"), regular(LABEL), color(ui, Role::FormTextMuted));
        let name_id = id.with("name");
        let r = field(ui, Rect::from_min_size(pos2(x, y + 34.0), vec2(w, 31.0)), name_id, &mut v.name, "", false, regular(LABEL), 10.0);
        if focus { r.request_focus(); }
        y += 65.0;
        text(ui, pos2(x, y + 21.0), Align2::LEFT_CENTER, &t!("build-props-description"), regular(LABEL), color(ui, Role::FormTextMuted));
        field(ui, Rect::from_min_size(pos2(x, y + 34.0), vec2(w, 34.0)), id.with("description"), &mut v.description, "", false, regular(LABEL), 10.0);
        y += 68.0;
        text(ui, pos2(x, y + 21.0), Align2::LEFT_CENTER, &t!("build-props-type"), regular(LABEL), color(ui, Role::FormTextMuted));
        let select = Rect::from_min_size(pos2(x, y + 34.0), vec2(w, 31.0));
        type_select(ui, select, v, id.with("type"), types);
        y += 65.0;
        let (list_clicked, list_right) = checkbox(ui, x, y + 21.0, v.is_list, "Is List", id.with("list"));
        if list_clicked { v.is_list = !v.is_list; }
        let (req_clicked, _) = checkbox(ui, list_right + 14.0, y + 21.0, v.required, "Required", id.with("required"));
        if req_clicked { v.required = !v.required; }
        bottom = y + 57.0;
    }
    let card = Rect::from_min_max(pos2(left, top), pos2(left + width, bottom));
    ui.painter().set(bg, egui::Shape::Rect(egui::epaint::RectShape::new(card, 8, color(ui, Role::BuildPropsCardFill), Stroke::new(1.0, color(ui, Role::BuildPropsCardEdgeStrong)), StrokeKind::Inside)));
    ui.allocate_rect(card, Sense::hover());
    remove
}

fn type_select(ui: &mut Ui, rect: Rect, v: &mut Variable, id: Id, types: &[(String, VarType, &'static str)]) {
    let response = ui.interact(rect, id, Sense::click());
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    if response.clicked() { open = !open; }
    let chosen = v.data_type != "__unset";
    ui.painter().rect(rect, 8, color(ui, Role::BuildPropsCardFill), Stroke::new(1.0, if open { color(ui, Role::BuildPropsFocusEdge) } else { color(ui, Role::FormFieldEdge) }), StrokeKind::Inside);
    let shown = if chosen { ff(&type_label(v, types).unwrap_or_else(|| v.ty.label().to_string())) } else { t!("build-props-select") };
    text(ui, pos2(rect.left() + 10.0, rect.center().y), Align2::LEFT_CENTER, &shown, regular(LABEL), if chosen { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
    glyph(ui, pos2(rect.right() - 14.0, rect.center().y), CHEVRON_DOWN, 13.0, color(ui, Role::FormTextMuted));
    if open {
        let list = Rect::from_min_size(pos2(rect.left(), rect.bottom() + 6.0), vec2(rect.width(), 12.0 + 30.0 * types.len() as f32));
        let area = egui::Area::new(id.with("list")).order(egui::Order::Foreground).fixed_pos(list.min).show(ui.ctx(), |ui| {
            let (r, _) = ui.allocate_exact_size(list.size(), Sense::hover());
            ui.painter().rect(r, 8, color(ui, Role::BuildPropsCardFill), Stroke::new(1.0, color(ui, Role::BuildPropsCardEdgeStrong)), StrokeKind::Inside);
            for (i, (name, ty, g)) in types.iter().enumerate() {
                let row = Rect::from_min_size(pos2(r.left() + 4.0, r.top() + 6.0 + 30.0 * i as f32), vec2(r.width() - 8.0, 30.0));
                let rr = ui.interact(row, id.with(("item", i)), Sense::click());
                if rr.hovered() { ui.painter().rect_filled(row, 5, color(ui, Role::FormHover)); }
                let gc = pos2(row.left() + 20.0, row.center().y);
                if g.chars().count() == 1 && (*g as &str).chars().next().is_some_and(|c| c as u32 >= 0xe000) {
                    glyph(ui, gc, g.chars().next().unwrap_or(' '), 14.0, color(ui, Role::FormTextMuted));
                } else {
                    text(ui, gc, Align2::CENTER_CENTER, g, regular(13.0), color(ui, Role::FormTextMuted));
                }
                text(ui, pos2(row.left() + 38.0, row.center().y), Align2::LEFT_CENTER, &ff(name), regular(LABEL), color(ui, Role::FormText));
                if rr.clicked() { v.ty = *ty; v.data_type.clear(); open = false; }
            }
        });
        let outside = ui.input(|i| i.pointer.any_pressed()) && !response.hovered()
            && !area.response.rect.contains(ui.input(|i| i.pointer.interact_pos().unwrap_or_default()));
        if outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) { open = false; }
    }
    ui.data_mut(|d| d.insert_temp(open_id, open));
}

fn parameters_body(editor: &mut Editor, ui: &mut Ui, page: &Page, cards: &mut Cards) {
    let types = parameter_types(&editor.project);
    let id = cards_id(page.id).with("params");
    let mut params = cards.params.clone().unwrap_or_else(|| page.params.clone());
    cards.folded.resize(params.len(), false);
    if !params.is_empty() { ui.add_space(1.0); }
    let mut remove = None;
    for (i, v) in params.iter_mut().enumerate() {
        let focus = cards.focus_param && i + 1 == cards.folded.len();
        let mut folded = cards.folded[i];
        if parameter_card(ui, v, i + 1, &mut folded, focus, id.with(i), &types) { remove = Some(i); }
        cards.folded[i] = folded;
        ui.add_space(13.0);
    }
    cards.focus_param = false;
    if let Some(i) = remove { params.remove(i); cards.folded.remove(i); }
    let (button, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
    if add_button(ui, button, &t!("build-props-add-parameter"), id.with("add"), true).clicked() {
        params.push(new_parameter());
        cards.folded.push(false);
        cards.focus_param = true;
    }
    let changed = params != page.params;
    if changed {
        ui.add_space(14.0);
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
        let (discard, save) = discard_save(ui, row.right() + 1.0, row.top(), id, true);
        if discard { params = page.params.clone(); cards.folded = vec![false; params.len()]; }
        if save {
            if parameters_valid(&params) {
                let saved: Vec<Variable> = params.iter().cloned().map(|mut v| { v.name = v.name.trim().to_string(); v }).collect();
                if let Some(pg) = editor.page_mut() { pg.params = saved.clone(); }
                params = saved;
            } else {
                fullapp_ui::control::show_toast_kind(ui.ctx(), &t!("build-props-parameters-not-properly-set"), true);
            }
        }
    }
    ui.add_space(13.0);
    let current = editor.page().map(|p| p.params.clone()).unwrap_or_default();
    cards.params = (params != current).then_some(params);
}

fn route_body(editor: &mut Editor, ui: &mut Ui, page: &Page) {
    let left = ui.max_rect().left();
    let right = ui.max_rect().right();
    ui.add_space(1.0);
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 31.0), Sense::hover());
    text(ui, pos2(left - 1.0, row.center().y), Align2::LEFT_CENTER, &t!("build-props-route"), regular(LABEL), color(ui, Role::FormTextMuted));
    text(ui, pos2(left + 45.0, row.center().y), Align2::LEFT_CENTER, "/", bold(14.0), color(ui, Role::FormTextMuted));
    let id = Id::new(("page_route_field", page.id));
    let draft_id = id.with("draft");
    let current = page.route.trim_start_matches('/').to_string();
    let mut draft = ui.data(|d| d.get_temp::<(String, String)>(draft_id)).filter(|(s, _)| *s == current).map(|(_, d)| d).unwrap_or_else(|| current.clone());
    let rect = Rect::from_min_max(pos2(left + 61.0, row.top()), pos2(right + 1.0, row.bottom()));
    let focused = ui.memory(|m| m.has_focus(id));
    ui.painter().rect(rect, 8, color(ui, Role::BuildPropsCardFill), Stroke::new(1.0, if focused { color(ui, Role::BuildPropsFocusEdge) } else { color(ui, Role::BuildPropsCardFill) }), StrokeKind::Inside);
    let inner = rect.shrink2(vec2(10.0, 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let out = egui::TextEdit::singleline(&mut draft).id(id).frame(false).font(regular(LABEL)).text_color(color(ui, Role::FormText))
        .margin(egui::Margin::ZERO).vertical_align(egui::Align::Center).desired_width(inner.width()).show(&mut child);
    if out.response.gained_focus() {
        let mut state = out.state.clone();
        state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(draft.chars().count()))));
        state.store(ui.ctx(), id);
    }
    if out.response.changed() { draft = clean_route(&draft).trim_start_matches('/').to_string(); }
    let commit = out.response.lost_focus() || (out.response.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
    if commit && !draft.is_empty() && draft != current {
        let route = format!("/{draft}");
        let taken = editor.project.pages.iter().any(|p| p.id != page.id && p.route == route);
        if !taken { if let Some(pg) = editor.page_mut() { pg.route = route; } }
        let saved = editor.page().map(|p| p.route.trim_start_matches('/').to_string()).unwrap_or_default();
        ui.data_mut(|d| d.insert_temp(draft_id, (saved.clone(), saved)));
    } else if commit && draft.is_empty() {
        ui.data_mut(|d| d.remove::<(String, String)>(draft_id));
    } else {
        ui.data_mut(|d| d.insert_temp(draft_id, (current, draft)));
    }
    ui.add_space(12.0);
}

fn imports_body(editor: &mut Editor, ui: &mut Ui, page: &Page, cards: &mut Cards) {
    let left = ui.max_rect().left();
    let width = ui.available_width();
    let id = cards_id(page.id).with("imports");
    let lines: Vec<String> = default_imports().into_iter().chain(page.imports.iter().cloned()).collect();
    ui.add_space(1.0);
    let height = 19.0 * lines.len() as f32 + 25.0;
    let (bx, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    ui.painter().rect(bx, 8, color(ui, Role::BuildPropsImportsFill), Stroke::new(1.0, color(ui, Role::BuildPropsImportsEdge)), StrokeKind::Inside);
    let clip = ui.painter().with_clip_rect(bx.shrink2(vec2(1.0, 1.0)));
    let import_text = color(ui, Role::BuildPropsImportsText);
    for (i, line) in lines.iter().enumerate() {
        clip.text(pos2(bx.left() + 12.0, bx.top() + 22.5 + 19.0 * i as f32), Align2::LEFT_CENTER, line, mono(12.0), import_text);
    }
    let mut imports = cards.imports.clone().unwrap_or_default();
    let mut remove = None;
    let mut any_error = false;
    for (i, line) in imports.iter_mut().enumerate() {
        ui.add_space(12.0);
        let (r, _) = ui.allocate_exact_size(vec2(width, 31.0), Sense::hover());
        let fid = id.with(("field", i));
        let touched_id = fid.with("touched");
        let touched = ui.data(|d| d.get_temp::<bool>(touched_id).unwrap_or(false));
        let error = touched.then(|| import_error(line)).flatten();
        any_error |= import_error(line).is_some();
        let response = field(ui, Rect::from_min_max(r.min, r.max), fid, line, "", error.is_some(), regular(LABEL), 10.0);
        if response.changed() { ui.data_mut(|d| d.insert_temp(touched_id, true)); }
        if !line.is_empty() {
            let x = Rect::from_center_size(pos2(r.right() - 17.0, r.center().y), vec2(20.0, 20.0));
            let xr = ui.interact(x, fid.with("x"), Sense::click());
            glyph(ui, x.center(), X, 13.0, if xr.hovered() { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
            if xr.clicked() { remove = Some(i); }
        }
        if let Some(e) = error {
            let (er, _) = ui.allocate_exact_size(vec2(width, 27.0), Sense::hover());
            text(ui, pos2(left + 10.0, er.top() + 17.0), Align2::LEFT_CENTER, e, regular(12.0), color(ui, Role::BuildPropsDanger));
        }
    }
    cards.focus_import = false;
    if let Some(i) = remove { imports.remove(i); }
    ui.add_space(12.0);
    let (button, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
    if add_button(ui, button, &t!("build-props-add-import"), id.with("add"), false).clicked() {
        imports.push(String::new());
        cards.focus_import = true;
    }
    if !imports.is_empty() {
        ui.add_space(14.0);
        let (row, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
        let (discard, save) = discard_save(ui, row.right() + 1.0, row.top(), id, false);
        if discard { imports.clear(); }
        if save {
            if any_error {
                for i in 0..imports.len() { ui.data_mut(|d| d.insert_temp(id.with(("field", i)).with("touched"), true)); }
                fullapp_ui::control::show_toast_kind(ui.ctx(), &t!("build-props-fix-invalid-imports"), true);
            } else {
                if let Some(pg) = editor.page_mut() { pg.imports.extend(imports.iter().map(|s| s.trim().to_string())); }
                imports.clear();
            }
        }
    }
    ui.add_space(16.0);
    cards.imports = (!imports.is_empty()).then_some(imports);
}

pub fn head(editor: &mut Editor, ui: &mut Ui) {
    let Some(page) = editor.page().cloned() else { return };
    let ctx = ui.ctx().clone();
    let width = ui.available_width();
    let top = ui.cursor().top();
    let maximize = any_card_open(&ctx, page.id);
    let max_rect = Rect::from_center_size(pos2(ui.max_rect().right() - 7.0, top + 8.5), vec2(22.0, 22.0));
    let max_response = maximize.then(|| ui.interact(max_rect, Id::new(("page_maximize", page.id)), Sense::click()));
    let dim = max_response.as_ref().is_some_and(|r| r.hovered());
    let scope = ui.scope(|ui| {
        if dim { ui.multiply_opacity(0.55); }
        crate::editor::property::head_title(ui, crate::render::widget_icons::SCAFFOLD, "Scaffold", Some(&format!("Scaffold_{}", crate::export::project_yaml::key(page.id))));
    });
    let _ = scope;
    if let Some(r) = max_response {
        glyph(ui, max_rect.center(), MAXIMIZE, 14.0, if r.hovered() { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
        if rested(ui, &r) { tip_under_at(ui, max_rect.translate(vec2(0.0, 4.0)), top.max(0.0) * 0.0 + ui.max_rect().center().x, ("page_maximize_tip", page.id), &t!("build-props-maximize-properties")); }
        if r.clicked() {
            let id = cards_id(page.id);
            let mut cards: Cards = ui.data(|d| d.get_temp(id)).unwrap_or_default();
            cards.open = [false; 3];
            ui.data_mut(|d| d.insert_temp(id, cards));
        }
    }
    ui.add_space(1.0);
    let fid = Id::new(("document_name", true, page.id));
    let draft_id = fid.with("draft");
    let mut draft = ui.data(|d| d.get_temp::<(String, String)>(draft_id)).filter(|(s, _)| *s == page.name).map(|(_, d)| d).unwrap_or_else(|| page.name.clone());
    let mut name_rect = Rect::NOTHING;
    let mut focused = false;
    let mut response = None;
    let pages = editor.project.pages.len();
    let (mut duplicate, mut delete) = (false, false);
    fullapp_ui::control::horizontal(ui, 32.0, |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let w = (ui.available_width() - 2.0 * 38.0).max(80.0);
        let r = crate::editor::property::name_field(ui, w, |ui, w| ui.add(egui::TextEdit::singleline(&mut draft).id(fid).frame(false).desired_width(w)
            .hint_text(egui::RichText::new(t!("build-props-name-your-widget")).color(color(ui, Role::FormTextMuted)))));
        name_rect = Rect::from_min_size(pos2(ui.max_rect().left(), ui.max_rect().top()), vec2(w, 32.0));
        focused = r.has_focus();
        response = Some(r);
        duplicate = crate::editor::property::head_button(ui, COPY_PLUS, "", &t!("build-props-duplicate-this-page")).clicked();
        delete = crate::editor::property::head_button(ui, TRASH, "", &t!("build-props-delete-this-page")).clicked();
    });
    let Some(response) = response else { return };
    if response.changed() { draft = clean_name(&draft); }
    let error = name_error(&editor.project, &draft, page.id).filter(|_| draft != page.name);
    if error.is_some() { ui.painter().rect_stroke(name_rect, 8, Stroke::new(1.0, color(ui, Role::BuildPropsDanger)), StrokeKind::Inside); }
    else if focused { ui.painter().rect_stroke(name_rect, 8, Stroke::new(1.0, color(ui, Role::BuildPropsFocusEdge)), StrokeKind::Inside); }
    let commit = response.lost_focus() || (response.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
    if commit && error.is_none() && draft != page.name {
        if let Some(pg) = editor.page_mut() {
            if pg.route == route_for(&pg.name) { pg.route = route_for(&draft); }
            pg.name = draft.clone();
        }
        ui.data_mut(|d| d.insert_temp(draft_id, (draft.clone(), draft.clone())));
    } else {
        ui.data_mut(|d| d.insert_temp(draft_id, (page.name.clone(), draft.clone())));
    }
    if duplicate { editor.duplicate_page(page.id); }
    let dialog_id = Id::new(("page_delete_dialog", page.id));
    if delete { ui.data_mut(|d| d.insert_temp(dialog_id, true)); }
    if let Some(e) = &error {
        let (er, _) = ui.allocate_exact_size(vec2(width, 23.0 - ui.spacing().item_spacing.y), Sense::hover());
        let mut shown = e.clone();
        let room = name_rect.width() - 20.0;
        let font = regular(12.5);
        if fullapp_ui::control::width(ui, &shown, font.clone()) > room {
            while shown.chars().count() > 1 && fullapp_ui::control::width(ui, &format!("{shown}..."), font.clone()) > room { shown.pop(); }
            shown = format!("{shown}...");
        }
        text(ui, pos2(er.left() + 10.0, name_rect.bottom() + 16.0), Align2::LEFT_CENTER, &shown, font, color(ui, Role::BuildPropsDanger));
    }
    ui.add_space(4.0);
    let (drow, _) = ui.allocate_exact_size(vec2(width, 32.0), Sense::hover());
    let mut description = page.description.clone();
    if field(ui, drow, Id::new(("page_description", page.id)), &mut description, &t!("build-props-describe-your-page"), false, regular(LABEL), 10.0).changed() {
        if let Some(pg) = editor.page_mut() { pg.description = description; }
    }
    if ui.data(|d| d.get_temp::<bool>(dialog_id).unwrap_or(false)) {
        match delete_dialog(&ctx, &page.name, pages > 1) {
            Some(true) => { ui.data_mut(|d| d.remove::<bool>(dialog_id)); editor.delete_page(page.id); }
            Some(false) => ui.data_mut(|d| d.remove::<bool>(dialog_id)),
            None => {}
        }
    }
}

fn delete_dialog(ctx: &egui::Context, name: &str, allowed: bool) -> Option<bool> {
    let screen = ctx.content_rect();
    let mut answer = None;
    egui::Area::new(Id::new("page_delete_dim")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        let (r, response) = ui.allocate_exact_size(screen.size(), Sense::click());
        ui.painter().rect_filled(r, 0, color(ui, Role::BuildPropsDialogVeil));
        if response.clicked() { answer = Some(false); }
    });
    let size = vec2(400.0, 120.0);
    let rect = Rect::from_center_size(screen.center(), size);
    egui::Area::new(Id::new("page_delete_dialog")).order(egui::Order::Tooltip).fixed_pos(rect.min).show(ctx, |ui| {
        let (r, _) = ui.allocate_exact_size(size, Sense::hover());
        ui.painter().rect(r, 12, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::BuildPropsDialogEdge)), StrokeKind::Inside);
        text(ui, pos2(r.left() + 23.0, r.top() + 35.0), Align2::LEFT_CENTER, &t!("build-props-delete-name", name = name), bold(14.0), color(ui, Role::FormText));
        let no = Rect::from_min_size(pos2(r.left() + 262.0, r.top() + 65.0), vec2(55.0, 31.0));
        let yes = Rect::from_min_size(pos2(r.left() + 321.0, r.top() + 65.0), vec2(55.0, 31.0));
        let nr = ui.interact(no, Id::new("page_delete_no"), Sense::click());
        let yr = ui.interact(yes, Id::new("page_delete_yes"), Sense::click());
        ui.painter().rect(no, 6, if nr.hovered() { color(ui, Role::FormHover) } else { color(ui, Role::BuildPropsCardFill) }, Stroke::new(1.0, color(ui, Role::BuildPropsDialogEdge)), StrokeKind::Inside);
        text(ui, no.center(), Align2::CENTER_CENTER, &t!("no"), regular(LABEL), color(ui, Role::FormText));
        ui.painter().rect_filled(yes, 6, color(ui, if yr.hovered() { Role::BuildPropsDestructiveHover } else { Role::BuildPropsDestructive }));
        text(ui, yes.center(), Align2::CENTER_CENTER, &t!("yes"), regular(LABEL), color(ui, Role::AccentText));
        if nr.clicked() { answer = Some(false); }
        if yr.clicked() { answer = Some(allowed); }
    });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { answer = Some(false); }
    answer
}

pub fn props(app: &mut FlowApp, ui: &mut Ui) {
    let q = app.prop_query.trim().to_string();
    let choices = crate::editor::property::inspector::scoped_choices(app);
    if let Some(rq) = section_query(&q, "Visibility", VISIBILITY_ROWS) {
        let _ = rq;
        crate::editor::property::section(ui, &q, VISIBILITY.0, VISIBILITY.1, |ui| visibility(app, ui, &choices));
        visibility_summary(app, ui);
    }
    if let Some(rq) = section_query(&q, SCAFFOLD_TITLE, SCAFFOLD_ROWS) {
        let rows = SCAFFOLD_ROWS.replace('\n', " ");
        crate::editor::property::section(ui, &q, SCAFFOLD_TITLE, &rows, |ui| scaffold(app, ui, &rq, &choices));
    }
    if let Some(rq) = section_query(&q, NAV_TITLE, NAV_ROWS) {
        let rows = NAV_ROWS.replace('\n', " ");
        crate::editor::property::section(ui, &q, NAV_TITLE, &rows, |ui| nav_bar(app, ui, &rq));
    }
    if q.is_empty() || shows(&q, ADDITIONAL_TITLE) {
        crate::editor::property::section(ui, &q, ADDITIONAL_TITLE, "", |ui| additional_flutter(app, ui));
    }
    ui.add_space(300.0);
    fullapp_ui::control::toasts(ui.ctx());
}

fn visibility_summary(editor: &mut Editor, ui: &mut Ui) {
    let open_id = ui.make_persistent_id(("sec", "Visibility"));
    let open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(true);
    if open || !editor.prop_query.is_empty() { return; }
    let Some((head, _)) = ui.data(|d| d.get_temp::<(Rect, f32)>(Id::new("section_head"))) else { return };
    let Some(pg) = editor.page() else { return };
    let chip = Rect::from_min_max(pos2(head.left() + 91.0, head.center().y - 15.5), pos2(head.right() - 22.0, head.center().y + 15.5));
    ui.painter().rect(chip, 8, Color32::TRANSPARENT, Stroke::new(1.0, color(ui, Role::FormFieldEdge)), StrokeKind::Inside);
    let sw = Rect::from_center_size(pos2(chip.left() + 16.0, chip.center().y), vec2(15.0, 15.0));
    ui.painter().rect_filled(sw, 4, color(ui, Role::BuildPropsOpacitySwatch));
    let value = if pg.opacity.value.variable.is_some() { ff("Custom") } else {
        format!("{}%", (pg.opacity.value.value.parse::<f64>().unwrap_or(1.0) * 100.0).round() as i64)
    };
    text(ui, pos2(chip.left() + 32.0, chip.center().y), Align2::LEFT_CENTER, &value, regular(LABEL), color(ui, Role::FormText));
    glyph(ui, pos2(chip.right() - 15.0, chip.center().y), CHEVRON_DOWN, 12.0, color(ui, Role::FormTextMuted));
    if ui.interact(chip, Id::new(("visibility_summary", pg.id)), Sense::click()).clicked() {
        ui.data_mut(|d| d.insert_temp(open_id, true));
    }
}

fn variable_glyph(ui: &mut Ui, center: egui::Pos2, id: Id) -> Response {
    let rect = Rect::from_center_size(center, vec2(18.0, 18.0));
    let response = ui.interact(rect, id, Sense::click());
    ui.painter().text(center, Align2::CENTER_CENTER, "\u{e986}", ff_icon(14.0), color(ui, Role::Variable));
    response
}

pub(crate) fn variable_popup(ui: &mut Ui, opener: &Response, anchor: egui::Pos2, popup: Id, expected: VarType, key: &str,
    bindings: &mut crate::core::bindings::Bindings, choices: &[crate::core::bindings::Choice]) {
    let mut open = ui.data(|d| d.get_temp::<bool>(popup).unwrap_or(false));
    if opener.clicked() {
        open = !open;
        if open { ui.data_mut(|d| d.insert_temp(popup.with("focus"), 3u8)); }
    }
    if !open { return; }
    let frames: u8 = ui.data(|d| d.get_temp(popup.with("focus")).unwrap_or(0));
    if frames > 0 {
        ui.ctx().data_mut(|d| d.insert_temp(Id::new("variable_search_autofocus"), true));
        ui.data_mut(|d| d.insert_temp(popup.with("focus"), frames - 1));
    }
    let panel_left = ui.clip_rect().left() - 12.0;
    let size = vec2(308.0, 478.0);
    let screen = ui.ctx().content_rect();
    let top = (anchor.y - 50.0).min(screen.bottom() - size.y - 8.0).max(screen.top() + 8.0);
    let at = pos2(panel_left + 3.0 - size.x, top);
    let before = bindings.get(key).cloned();
    let area = egui::Area::new(popup.with("area")).order(egui::Order::Foreground).fixed_pos(at).show(ui.ctx(), |ui| {
        egui::Frame::new().fill(color(ui, Role::FormSurface)).stroke(Stroke::new(1.0, color(ui, Role::BuildPropsCardEdgeStrong))).corner_radius(10).inner_margin(egui::Margin { left: 11, right: 11, top: 7, bottom: 8 }).show(ui, |ui| {
            ui.set_width(size.x - 22.0);
            ui.set_height(size.y - 18.0);
            crate::editor::data::variable_sources::picker(ui, expected, key, bindings, choices, &t!("build-props-set-from-variable"));
        });
    });
    let closed = ui.ctx().data(|d| d.get_temp::<bool>(Id::new("variable_popup_closed"))).unwrap_or(false);
    let pressed_outside = ui.input(|i| i.pointer.any_pressed()) && !opener.hovered()
        && !area.response.rect.contains(ui.input(|i| i.pointer.interact_pos().unwrap_or_default()));
    if pressed_outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) || bindings.get(key) != before.as_ref() || closed { open = false; }
    ui.data_mut(|d| d.insert_temp(popup, open));
}

fn visibility(editor: &mut Editor, ui: &mut Ui, choices: &[crate::core::bindings::Choice]) {
    let Some(mut opacity) = editor.page().map(|p| p.opacity.clone()) else { return };
    crate::editor::property::opacity::ui(ui, &mut opacity, choices);
    if let Some(pg) = editor.page_mut() { if pg.opacity != opacity { pg.opacity = opacity; } }
}

pub(crate) fn opacity_variable(ui: &mut Ui, opener: &Response, anchor: egui::Pos2, opacity: &mut crate::editor::property::opacity::Opacity, choices: &[crate::core::bindings::Choice]) {
    let mut bindings = crate::core::bindings::Bindings::new();
    if let Some(b) = &opacity.value.variable { bindings.insert("opacity".into(), (**b).clone()); }
    let popup = ui.make_persistent_id("opacity_variable_popup");
    variable_popup(ui, opener, anchor, popup, VarType::Double, "opacity", &mut bindings, choices);
    let bound = bindings.get("opacity").cloned().map(Box::new);
    if bound != opacity.value.variable { opacity.value.variable = bound; }
}

fn color_value(c: &ColorRef) -> String {
    match c {
        ColorRef::Theme(n) => n.clone(),
        ColorRef::Custom(v) => fullapp_ui::control::hex8(Color32::from_rgba_unmultiplied(v[0], v[1], v[2], v[3])),
        ColorRef::None => String::new(),
    }
}

fn color_ref(project: &Project, value: &str) -> ColorRef {
    let v = value.trim();
    if v.is_empty() { return ColorRef::None; }
    if project.theme.colors.iter().any(|c| c.name == v) { return ColorRef::Theme(v.to_string()); }
    fullapp_ui::control::parse_hex(v).map(|c| ColorRef::Custom(c.to_srgba_unmultiplied())).unwrap_or(ColorRef::None)
}

pub fn color_row(app: &mut FlowApp, ui: &mut Ui, rect: Rect, color: &mut ColorRef, key: &str) {
    let draft = crate::core::project_setting::draft::page_color(key);
    let mut settings = app.project.settings.clone();
    settings.insert(draft.name().to_string(), color_value(color));
    app.project.swap_settings(&mut settings);
    ui.data_mut(|d| d.insert_temp(Id::new("color_field_panel"), true));
    let unset = t!("build-props-unset");
    crate::setting::control::color_field_at(app, ui, &draft, rect, "", &unset, true, ui.clip_rect().left() - 3.0);
    ui.data_mut(|d| d.remove::<bool>(Id::new("color_field_panel")));
    app.project.swap_settings(&mut settings);
    let value = settings.remove(draft.name()).unwrap_or_default();
    *color = color_ref(&app.project, &value);
}

fn scaffold(app: &mut FlowApp, ui: &mut Ui, q: &str, choices: &[crate::core::bindings::Choice]) {
    let Some(mut pg) = app.page().cloned() else { return };
    let before = pg.clone();
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.add_space(2.0);
    let width = ui.available_width();
    if shows(q, "Background Color") {
        let label = label_row(ui, "Background Color", q);
        let vg = variable_glyph(ui, pos2(label.right() + 12.0, label.center().y), Id::new(("page_background_var", pg.id)));
        variable_popup(ui, &vg, vg.rect.center(), Id::new(("page_background_popup", pg.id)), VarType::Color, "background", &mut pg.bindings, choices);
        ui.add_space(4.0);
        let (row, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
        if let Some(binding) = pg.bindings.get("background").cloned() {
            let chip = crate::core::bindings::chip(ui, "background", crate::core::bindings::type_glyph(binding.ty.unwrap_or(VarType::Color), false), &crate::core::bindings::describe(&binding), false);
            if chip.removed { pg.bindings.remove("background"); }
        } else {
            let rect = Rect::from_min_size(row.min, vec2(132.0, 30.0));
            let mut background = pg.background.clone();
            color_row(app, ui, rect, &mut background, "background");
            pg.background = background;
        }
    }
    if shows(q, "Safe Area") {
        ui.add_space(5.0);
        safe_area(ui, &mut pg, q);
    }
    if shows(q, "Hide Keyboard on Tap") { switch_row(ui, "Hide Keyboard on Tap", &mut pg.hide_keyboard_on_tap, TIP_HIDE_KEYBOARD, q); }
    if pg.hide_keyboard_on_tap && shows(q, "Exclude Background Dismiss from Accessibility") {
        switch_row(ui, "Exclude Background Dismiss from Accessibility", &mut pg.exclude_background_dismiss_from_accessibility, TIP_EXCLUDE, q);
    }
    if shows(q, "Disable Android Back Button") { switch_row(ui, "Disable Android Back Button", &mut pg.disable_android_back_button, TIP_ANDROID_BACK, q); }
    if shows(q, "Disable Resize To Avoid Bottom Inset") { switch_row(ui, "Disable Resize To Avoid Bottom Inset", &mut pg.disable_resize_to_avoid_bottom_inset, TIP_RESIZE, q); }
    ui.add_space(6.0);
    if pg != before {
        let background = pg.background.clone();
        if let Some(p) = app.page_mut() {
            p.background = background;
            p.bindings = pg.bindings;
            p.safe_area = pg.safe_area;
            p.safe_area_edges = pg.safe_area_edges;
            p.hide_keyboard_on_tap = pg.hide_keyboard_on_tap;
            p.exclude_background_dismiss_from_accessibility = pg.exclude_background_dismiss_from_accessibility;
            p.disable_android_back_button = pg.disable_android_back_button;
            p.disable_resize_to_avoid_bottom_inset = pg.disable_resize_to_avoid_bottom_inset;
        }
    }
}

fn safe_area(ui: &mut Ui, pg: &mut Page, q: &str) {
    let width = ui.available_width();
    let (row, _) = ui.allocate_exact_size(vec2(width, 40.0), Sense::hover());
    let label = label_text(ui, pos2(row.left(), row.center().y), Align2::LEFT_CENTER, "Safe Area", q, LABEL, color(ui, Role::FormTextMuted));
    let lr = ui.interact(label, Id::new(("page_safe_label", pg.id)), Sense::click());
    if rested(ui, &lr) { tip_above(ui, label, "page-safe-tip", TIP_SAFE_AREA); }
    let mut on = pg.effective_safe_area_edges().any();
    let sw = switch(ui, row.right(), row.center().y, on, Id::new(("page_safe_switch", pg.id)));
    let safe_label = ff("Safe Area");
    sw.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, &safe_label));
    if sw.clicked() || lr.clicked() { on = !on; pg.set_safe_area_enabled(on); }
    let group = Rect::from_min_size(pos2(row.right() - 102.0, row.center().y - 16.0), vec2(64.0, 32.0));
    ui.painter().rect_filled(group, 8, color(ui, Role::BuildPropsHeadFill));
    let independent = pg.safe_area_edges.is_some();
    for (i, (glyph_char, tip_text, mode)) in [(crate::studio::LUCIDE_SCAN, t!("build-props-independent-safe-area"), true), (crate::studio::LUCIDE_SQUARE, t!("build-props-uniform-safe-area"), false)].into_iter().enumerate() {
        let cell = Rect::from_min_size(pos2(group.left() + 2.0 + 30.0 * i as f32, group.top() + 2.0), vec2(30.0, 28.0));
        let r = ui.interact(cell, Id::new(("page_safe_mode", pg.id, i)), Sense::click());
        let selected = independent == mode;
        if selected { ui.painter().rect_filled(cell, 6, color(ui, Role::BuildPropsCardFill)); }
        ui.painter().text(cell.center(), Align2::CENTER_CENTER, glyph_char.to_string(), light(15.0), if selected || r.hovered() { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
        if rested(ui, &r) { tip_under(ui, cell.with_max_y(group.bottom() + 5.0), ("page-safe-mode-tip", i), &tip_text); }
        r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, selected, &tip_text));
        if r.clicked() && !selected { pg.select_safe_area_mode(mode); }
    }
    let Some(edges) = pg.safe_area_edges.as_mut() else { return };
    ui.add_space(1.0);
    let (bx, _) = ui.allocate_exact_size(vec2(width, 106.0), Sense::hover());
    ui.painter().rect_stroke(bx, 8, Stroke::new(1.0, color(ui, Role::FormFieldEdge)), StrokeKind::Inside);
    let cx = bx.center().x;
    let spots = [(0usize, pos2(cx, bx.top() + 22.0)), (1, pos2(bx.left() + 14.0, bx.top() + 53.0)), (2, pos2(bx.right() - 10.0, bx.top() + 53.0)), (3, pos2(cx, bx.top() + 84.0))];
    for (edge, c) in spots {
        let on = match edge { 0 => edges.top, 1 => edges.left, 2 => edges.right, _ => edges.bottom };
        let hit = Rect::from_center_size(c, vec2(22.0, 22.0));
        let r = ui.interact(hit, Id::new(("page_safe_edge", edge)), Sense::click());
        if r.hovered() { ui.painter().rect_filled(hit, 4, color(ui, Role::BuildPropsEdgeHover)); }
        let mark = color(ui, if r.hovered() { Role::BuildPropsEdgeLit } else if on { Role::Accent } else { Role::FormTextMuted });
        edge_mark(ui, c, edge, mark);
        if rested(ui, &r) {
            tip_box(ui.ctx(), pos2(cx, bx.center().y + 10.0), Align2::CENTER_CENTER, ("page-safe-edge-tip", edge),
                &if on { t!("build-props-safe-area-on-for-edge") } else { t!("build-props-safe-area-off-for-edge") });
        }
        if r.clicked() {
            match edge { 0 => edges.top = !on, 1 => edges.left = !on, 2 => edges.right = !on, _ => edges.bottom = !on }
        }
    }
    ui.add_space(5.0);
}

fn edge_mark(ui: &Ui, c: egui::Pos2, edge: usize, color: Color32) {
    let p = ui.painter();
    let s = Stroke::new(1.3, color);
    match edge {
        0 => { p.line_segment([pos2(c.x - 5.5, c.y - 2.0), pos2(c.x + 5.5, c.y - 2.0)], s); p.line_segment([pos2(c.x - 3.5, c.y + 1.0), pos2(c.x + 3.5, c.y + 1.0)], s); }
        3 => { p.line_segment([pos2(c.x - 3.5, c.y - 1.0), pos2(c.x + 3.5, c.y - 1.0)], s); p.line_segment([pos2(c.x - 5.5, c.y + 2.0), pos2(c.x + 5.5, c.y + 2.0)], s); }
        1 => { p.line_segment([pos2(c.x - 2.0, c.y - 5.5), pos2(c.x - 2.0, c.y + 5.5)], s); p.line_segment([pos2(c.x + 1.0, c.y - 3.5), pos2(c.x + 1.0, c.y + 3.5)], s); }
        _ => { p.line_segment([pos2(c.x - 1.0, c.y - 3.5), pos2(c.x - 1.0, c.y + 3.5)], s); p.line_segment([pos2(c.x + 2.0, c.y - 5.5), pos2(c.x + 2.0, c.y + 5.5)], s); }
    }
}

fn sub_head(ui: &mut Ui, title: &str, info: &str, id: Id) -> bool {
    let (row, response) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
    let mut open = ui.data(|d| d.get_temp::<bool>(id).unwrap_or(true));
    let t = text(ui, pos2(row.left(), row.center().y), Align2::LEFT_CENTER, &ff(title), bold(13.0), color(ui, Role::BuildPropsSubTitle));
    glyph(ui, pos2(row.right() - 8.0, row.center().y), if open { CHEVRON_DOWN } else { fullapp_ui::control::icon::CHEVRON_RIGHT }, 13.0, if response.hovered() { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
    if response.hovered() && !info.is_empty() {
        let c = pos2(t.right() + 10.0, row.center().y);
        let r = fullapp_ui::control::info(ui, c, id.with("info"), &ff(info));
        let _ = r;
    }
    if response.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(id, open)); }
    if open { ui.add_space(1.0); }
    open
}

fn size_field(ui: &mut Ui, id: Id, value: &mut Option<f32>, default: f32) {
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 31.0), Sense::hover());
    let rect = Rect::from_min_size(row.min, vec2(132.0, 31.0));
    let shown = format!("{:.1}", value.unwrap_or(default));
    let draft_id = id.with("draft");
    let mut draft = ui.data(|d| d.get_temp::<(String, String)>(draft_id)).filter(|(s, _)| *s == shown).map(|(_, d)| d).unwrap_or_else(|| shown.clone());
    let response = field(ui, rect, id, &mut draft, "", false, regular(LABEL), 10.0);
    if response.changed() { draft = crate::editor::property::number_text(&draft); }
    if response.lost_focus() {
        if let Ok(v) = draft.trim().parse::<f32>() { if v.is_finite() && v > 0.0 { *value = Some(v); } }
        ui.data_mut(|d| d.remove::<(String, String)>(draft_id));
    } else {
        ui.data_mut(|d| d.insert_temp(draft_id, (shown, draft)));
    }
}

fn nav_bar(editor: &mut Editor, ui: &mut Ui, q: &str) {
    let Some(mut pg) = editor.page().cloned() else { return };
    let before = pg.clone();
    let nav_on = editor.project.show_nav_bar;
    let custom = crate::editor::property::icon_picker::custom_icons(&editor.project);
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.add_space(-2.0);
    let width = ui.available_width();
    let mut on = pg.nav_item.is_some();
    if shows(q, "Show on Nav Bar") && switch_row(ui, "Show on Nav Bar", &mut on, "", q) {
        pg.nav_item = on.then(|| NavItem { label: "Home".into(), icon: "home_outlined".into() });
        if on && pg.nav_style.active_icon.is_empty() { pg.nav_style.active_icon = "home".into(); }
    }
    if let Some(item) = pg.nav_item.as_mut() {
        let style = &mut pg.nav_style;
        if !nav_on && q.is_empty() {
            ui.add_space(4.0);
            let (note, response) = ui.allocate_exact_size(vec2(width - 12.0, 48.0), Sense::hover());
            let hovered = response.hovered();
            ui.painter().rect(note, 8, color(ui, if hovered { Role::BuildPropsNoteHover } else { Role::BuildPropsNavOff }),
                Stroke::new(1.0, color(ui, if hovered { Role::BuildPropsCardEdgeStrong } else { Role::BuildPropsNavOffEdge })), StrokeKind::Inside);
            text(ui, note.center(), Align2::CENTER_CENTER, &t!("build-props-nav-bar-off"), fullapp_ui::control::semibold(12.3), color(ui, Role::AccentText));
        }
        if shows(q, "Label") {
            ui.add_space(8.0);
            label_row(ui, "Label", q);
            ui.add_space(4.0);
            let (row, _) = ui.allocate_exact_size(vec2(width, 31.0), Sense::hover());
            field(ui, row, Id::new(("page_nav_label", pg.id)), &mut item.label, "", false, regular(LABEL), 10.0);
        }
        if shows(q, "Nav Bar Icon") || shows(q, "Icon Size") || shows(q, "Different Active Icon") || shows(q, "Active Icon") {
            ui.add_space(5.0);
            if sub_head(ui, "Nav Bar Icon", "The icon shown for this page in the Nav Bar.", Id::new(("page_nav_icon_open", pg.id))) {
                let salt = ("navico", pg.id);
                ui.allocate_ui(vec2(132.0, 31.0), |ui| crate::editor::property::icon_picker::button(ui, salt, &mut item.icon, &custom));
                ui.add_space(8.0);
                label_row(ui, "Icon Size", q);
                ui.add_space(4.0);
                size_field(ui, Id::new(("page_nav_icon_size", pg.id)), &mut style.icon_size, 24.0);
                ui.add_space(5.0);
                switch_row(ui, "Different Active Icon", &mut style.different_active_icon, "", q);
                if style.different_active_icon {
                    if style.active_icon.is_empty() { style.active_icon = "home".into(); }
                    if sub_head(ui, "Active Icon", "The icon shown for this page while it is the page shown.", Id::new(("page_nav_active_open", pg.id))) {
                        let salt = ("navactive", pg.id);
                        ui.allocate_ui(vec2(132.0, 31.0), |ui| crate::editor::property::icon_picker::button(ui, salt, &mut style.active_icon, &custom));
                        ui.add_space(8.0);
                        label_row(ui, "Icon Size", q);
                        ui.add_space(4.0);
                        size_field(ui, Id::new(("page_nav_active_size", pg.id)), &mut style.active_icon_size, 24.0);
                    }
                }
            }
        }
        ui.add_space(6.0);
    } else {
        ui.add_space(6.0);
    }
    if pg != before {
        if let Some(p) = editor.page_mut() { p.nav_item = pg.nav_item; p.nav_style = pg.nav_style; }
    }
}

fn additional_flutter(editor: &mut Editor, ui: &mut Ui) {
    let Some(page_id) = editor.page().map(|p| p.id) else { return };
    let mut extra = editor.page().map(|p| p.extra_properties.clone()).unwrap_or_default();
    ui.spacing_mut().item_spacing.y = 0.0;
    let width = ui.available_width();
    let lines = extra.lines().count().max(1) + usize::from(extra.ends_with('\n'));
    let band_h = 18.0 * lines as f32;
    let (bx, _) = ui.allocate_exact_size(vec2(width, 63.0 + band_h), Sense::hover());
    ui.painter().rect(bx, 8, color(ui, Role::BuildPropsCardFill), Stroke::new(1.0, color(ui, Role::BuildPropsCodeBoxEdge)), StrokeKind::Inside);
    let code = color(ui, Role::BuildPropsCodeGreen);
    let gutter = bx.left() + 40.0;
    let band = Rect::from_min_size(pos2(gutter, bx.top() + 41.0), vec2(bx.right() - 1.0 - gutter, band_h));
    ui.painter().rect_filled(band, 0, color(ui, Role::BuildPropsCodeBand));
    ui.painter().vline(gutter, (bx.top() + 23.0)..=band.bottom(), Stroke::new(1.0, color(ui, Role::BuildPropsCodeGutter)));
    text(ui, pos2(gutter, bx.top() + 14.0), Align2::LEFT_CENTER, SCAFFOLD_CODE, mono(12.0), code);
    text(ui, pos2(gutter + 15.0, bx.top() + 33.0), Align2::LEFT_CENTER, "...", mono(12.0), color(ui, Role::FormTextMuted));
    let line_number = color(ui, Role::BuildPropsCodeLineNumber);
    for i in 0..lines { text(ui, pos2(bx.left() + 31.0, band.top() + 9.0 + 18.0 * i as f32), Align2::RIGHT_CENTER, &format!("{}", i + 1), mono(12.0), line_number); }
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(band.with_min_x(gutter + 6.0).with_min_y(band.top() + 1.0)).layout(egui::Layout::top_down(egui::Align::Min)));
    child.spacing_mut().item_spacing.y = 0.0;
    let mut job_font = mono(12.0);
    job_font.size = 12.0;
    let response = child.add(egui::TextEdit::multiline(&mut extra).id(Id::new(("page_extra_properties", page_id))).frame(false).font(job_font)
        .text_color(color(ui, Role::FormText)).margin(egui::Margin::ZERO).desired_width(band.width() - 10.0).desired_rows(lines));
    text(ui, pos2(gutter + 1.0, band.bottom() + 9.0), Align2::LEFT_CENTER, ")", mono(12.0), color(ui, Role::FormTextMuted));
    let (note, _) = ui.allocate_exact_size(vec2(width, 48.0), Sense::hover());
    let note_color = color(ui, Role::BuildPropsCodeNote);
    text(ui, pos2(note.left() + 1.0, note.top() + 21.0), Align2::LEFT_CENTER, &t!("build-props-dots-stand-for-properties"), regular(11.6), note_color);
    text(ui, pos2(note.left() + 1.0, note.top() + 37.0), Align2::LEFT_CENTER, &t!("build-props-add-extra-properties"), regular(11.6), note_color);
    ui.add_space(14.0);
    if response.changed() { if let Some(pg) = editor.page_mut() { pg.extra_properties = extra; } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_are_checked_as_the_original_checks_them() {
        assert_eq!(import_error(""), Some("Import statement cannot be empty"));
        assert_eq!(import_error("package:foo"), Some("Invalid Dart import syntax"));
        assert_eq!(import_error("import 'package:foo/foo.dart'"), Some("Invalid Dart import syntax"));
        assert_eq!(import_error("import 'package:foo/foo.dart';"), None);
        assert_eq!(import_error("import \"package:foo/foo.dart\" as foo;"), None);
        assert_eq!(default_imports().len(), 7);
    }

    #[test]
    fn routes_and_names_keep_what_the_original_keeps() {
        assert_eq!(clean_route("second page!"), "secondpage");
        assert_eq!(clean_name("1 page"), "1page");
        let mut project = Project::blank("mytesta");
        project.pages.push(Page::new("SecondPage"));
        let id = project.pages[1].id;
        assert_eq!(name_error(&project, "", id).as_deref(), Some("Name cannot be empty"));
        assert_eq!(name_error(&project, "1page", id).as_deref(), Some("First character can't be number"));
        assert_eq!(name_error(&project, "HomePage", id).as_deref(), Some("Name \"HomePage\" already in use"));
        assert_eq!(name_error(&project, "ThirdPage", id), None);
    }

    #[test]
    fn parameters_need_a_name_and_a_type() {
        let v = |name: &str, unset: bool| Variable { name: name.into(), ty: VarType::String, is_list: false, default: String::new(), persisted: false,
            data_type: if unset { "__unset".into() } else { String::new() }, required: true, description: String::new(), action_args: vec![] };
        assert!(!parameters_valid(&[v("", false)]));
        assert!(!parameters_valid(&[v("name", true)]));
        assert!(!parameters_valid(&[v("name", false), v("name", false)]));
        assert!(parameters_valid(&[v("name", false)]));
        assert_eq!(extra_arguments("extendBody: true\n\n  primary: false,"), vec!["extendBody: true,", "primary: false,"]);
    }

    fn play(steps: &str) -> (Box<dyn crate::studio::window::Window>, Vec<String>) {
        let json = format!(r#"{{"capture": "x/page-panel-test", "panel": "explorer", "select": "page", "project": {{"pages": ["SecondPage"], "page_title": "Page Title", "folders": [{{"name": "pages", "pages": ["HomePage"], "open": false}}], "open": "SecondPage"}}, "steps": {steps}}}"#);
        let (app, shown) = crate::gate::settings_parity::play_json(&json);
        (app, shown.into_iter().map(|(_, t)| t).collect())
    }
    fn page(app: &FlowApp) -> &Page { app.project.pages.iter().find(|p| p.name == "SecondPage" || p.name == "ThirdPage").unwrap() }

    #[test]
    fn the_route_keeps_letters_and_is_saved_on_enter() {
        let (app, _) = play(r#"[{"click_at": [1564, 106]}, {"click_at": [1500, 143]}, {"key": "Cmd+A"}, {"type": "second page!"}, {"key": "Enter"}]"#);
        assert_eq!(page(&app).route, "/secondpage");
        let saved: Project = serde_json::from_str(&serde_json::to_string(&app.project).unwrap()).unwrap();
        assert!(saved.pages.iter().any(|p| p.route == "/secondpage"));
        assert!(crate::export::codegen::page_file(&app.project, page(&app)).text.contains("routePath = '/secondpage'"));
    }

    #[test]
    fn a_name_is_checked_and_kept_only_when_valid() {
        let (app, shown) = play(r#"[{"click_at": [1480, 220]}, {"key": "Cmd+A"}, {"type": "1 page"}]"#);
        assert!(shown.iter().any(|t| t.starts_with("First character can't be")), "{shown:?}");
        assert_eq!(page(&app).name, "SecondPage");
        let (_, shown) = play(r#"[{"click_at": [1480, 220]}, {"key": "Cmd+A"}, {"key": "Backspace"}]"#);
        assert!(shown.iter().any(|t| t == "Name cannot be empty"), "{shown:?}");
        let (app, _) = play(r#"[{"click_at": [1480, 220]}, {"key": "Cmd+A"}, {"type": "ThirdPage"}, {"key": "Enter"}]"#);
        assert_eq!(page(&app).name, "ThirdPage");
        assert_eq!(page(&app).route, "/thirdPage");
    }

    #[test]
    fn parameters_are_saved_only_when_set() {
        let (app, _) = play(r#"[{"click_at": [1564, 65]}, {"click": "Add Parameter"}, {"click": "Save"}]"#);
        assert!(page(&app).params.is_empty());
        let (app, _) = play(r#"[{"click_at": [1564, 65]}, {"click": "Add Parameter"}, {"type": "count"}, {"click": "Select"}, {"click": "Integer"}, {"click": "Is List"}, {"click": "Save"}]"#);
        let p = &page(&app).params;
        assert_eq!(p.len(), 1);
        assert_eq!((p[0].name.as_str(), p[0].ty, p[0].is_list, p[0].required), ("count", VarType::Integer, true, true));
        let code = crate::export::codegen::page_file(&app.project, page(&app)).text;
        assert!(code.contains("final List<int>? count;"), "{code}");
    }

    #[test]
    fn imports_are_checked_then_saved_into_the_code() {
        let (app, shown) = play(r#"[{"click_at": [1564, 147]}, {"click": "Add Import"}, {"click": "Add Import", "dy": -43}, {"type": "package:foo"}, {"click": "Save"}]"#);
        assert!(shown.iter().any(|t| t == "Invalid Dart import syntax"), "{shown:?}");
        assert!(page(&app).imports.is_empty());
        let (app, _) = play(r#"[{"click_at": [1564, 147]}, {"click": "Add Import"}, {"click": "Add Import", "dy": -43}, {"type": "import 'package:collection/collection.dart';"}, {"click": "Save"}]"#);
        assert_eq!(page(&app).imports, vec!["import 'package:collection/collection.dart';".to_string()]);
        assert!(crate::export::codegen::page_file(&app.project, page(&app)).text.contains("import 'package:collection/collection.dart';"));
    }

    #[test]
    fn hide_keyboard_off_hides_exclude_and_switches_reach_the_code() {
        let (app, shown) = play(r#"[{"click_at": [1562, 680]}]"#);
        assert!(!page(&app).hide_keyboard_on_tap);
        assert!(!shown.iter().any(|t| t.starts_with("Exclude Background")), "{shown:?}");
        let (app, _) = play(r#"[{"click_at": [1562, 760]}]"#);
        assert!(page(&app).disable_android_back_button);
        assert!(crate::export::codegen::page_file(&app.project, page(&app)).text.contains("canPop: false"));
    }

    #[test]
    fn independent_safe_area_edges_toggle_one_by_one() {
        let (app, shown) = play(r#"[{"click_at": [1491, 640]}, {"click_at": [1440, 683]}]"#);
        assert_eq!(page(&app).safe_area_edges, Some(SafeAreaEdges { left: true, top: false, right: true, bottom: true }));
        let _ = shown;
        let (app, _) = play(r#"[{"click_at": [1491, 640]}, {"click_at": [1440, 683]}, {"click_at": [1522, 640]}]"#);
        assert_eq!(page(&app).safe_area_edges, None);
        assert!(page(&app).safe_area);
    }

    #[test]
    fn show_on_nav_bar_gives_the_originals_item_and_warns_while_the_bar_is_off() {
        let (app, shown) = play(r#"[{"click_at": [1562, 889]}]"#);
        let item = page(&app).nav_item.clone().unwrap();
        assert_eq!((item.label.as_str(), item.icon.as_str()), ("Home", "home_outlined"));
        assert!(shown.iter().any(|t| t == "Nav Bar is currently off in app settings."), "{shown:?}");
    }

    #[test]
    fn the_delete_dialog_deletes_on_yes_only() {
        let (app, shown) = play(r#"[{"click_at": [1561, 220]}]"#);
        assert!(shown.iter().any(|t| t == "Delete SecondPage?"), "{shown:?}");
        assert_eq!(app.project.pages.len(), 2);
        let (app, _) = play(r#"[{"click_at": [1561, 220]}, {"click": "No"}]"#);
        assert_eq!(app.project.pages.len(), 2);
        let (app, _) = play(r#"[{"click_at": [1561, 220]}, {"click": "Yes"}]"#);
        assert_eq!(app.project.pages.len(), 1);
    }

    #[test]
    fn opacity_and_the_scaffolds_own_arguments_reach_the_code() {
        let (mut app, _) = play(r#"[{"click_at": [1528, 448]}, {"key": "Cmd+A"}, {"type": "0.5"}, {"key": "Enter"}]"#);
        assert_eq!(page(&app).opacity.value.value.parse::<f64>().unwrap(), 0.5);
        let id = page(&app).id;
        app.project.setup().pages.iter_mut().find(|p| p.id == id).unwrap().extra_properties = "extendBody: true".into();
        let code = crate::export::codegen::page_file(&app.project, page(&app)).text;
        assert!(code.contains("Opacity(opacity: 0.5"), "{code}");
        assert!(code.contains("        extendBody: true,\n"), "{code}");
        let saved: Project = serde_json::from_str(&serde_json::to_string(&app.project).unwrap()).unwrap();
        assert_eq!(saved.pages.iter().find(|p| p.id == id).unwrap().extra_properties, "extendBody: true");
    }

    #[test]
    fn the_background_is_unset_by_its_cross() {
        let (app, shown) = play(r#"[{"click_at": [1418, 600]}]"#);
        assert_eq!(page(&app).background, ColorRef::None);
        assert!(shown.iter().any(|t| t == "Unset"), "{shown:?}");
    }

    #[test]
    fn the_search_keeps_the_rows_it_finds() {
        let (_, shown) = play(r#"[{"click": "Search properties..."}, {"type": "color"}, {"key": "Escape"}]"#);
        assert!(shown.iter().any(|t| t == "Page (Scaffold) Properties"));
        assert!(!shown.iter().any(|t| t == "Safe Area" || t == "Nav Bar Item Properties"), "{shown:?}");
        let (_, shown) = play(r#"[{"click": "Search properties..."}, {"type": "zzz"}]"#);
        assert!(!shown.iter().any(|t| t == "Visibility" || t.contains("Scaffold) Properties")), "{shown:?}");
    }
}
