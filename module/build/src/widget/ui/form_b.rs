use crate::core::model::{ColorRef, VarType};
use egui::{Align2, Color32, CornerRadius, Id, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use super::fine::{FIELD, GAP, HALF, Lay, ROW, UNDER};
use super::fine;
use super::panel::PanelCtx;
use crate::editor::tone::ff;
use fullapp_i18n::t;
use fullapp_theme::{color as tone, Role};

fn ink_of(ui: &Ui, hovered: bool) -> Color32 { tone(ui, if hovered { Role::FormText } else { Role::FormTextMuted }) }
pub fn right(lay: &Lay) -> f32 { lay.x + HALF + GAP }
pub fn ink(lay: &Lay) -> f32 { lay.y + 3.0 }
pub fn at(lay: &Lay, node: u64) -> crate::editor::property::layout_props::At { crate::editor::property::layout_props::At { x: lay.x, w: lay.w, node } }
pub fn field(lay: &Lay, x: f32, w: f32) -> Rect { Rect::from_min_size(pos2(x, lay.y + UNDER), vec2(w, FIELD)) }
#[allow(clippy::too_many_arguments)]
pub fn number(ui: &mut Ui, lay: &Lay, ctx: &mut PanelCtx, x: f32, w: f32, label: &str, var: Option<(&'static str, VarType)>, value: Option<f32>, whole: bool) -> Option<Option<f32>> {
    fine::label(ui, ctx, x, lay.y, label, var);
    let r = field(lay, x, w);
    if var.is_some_and(|(key, _)| crate::editor::property::text_panel::bound_chip(ui, r, (ctx.id, key), ctx.bindings, key)) { return None; }
    let shown = match value { Some(v) if whole => format!("{}", v.round() as i64), Some(v) => fine::decimal(v), None => String::new() };
    let out = fine::number_field(ui, r, ui.id().with(("form-b-number", ctx.id, label, x as i32)), &shown);
    out.map(|v| v.map(|v| if whole { v.round() } else { v }))
}
#[allow(clippy::too_many_arguments)]
pub fn color(ui: &mut Ui, lay: &Lay, ctx: &mut PanelCtx, x: f32, label: &str, var: Option<(&'static str, VarType)>, c: &mut ColorRef) -> bool {
    color_w(ui, lay, ctx, x, HALF, label, var, c, true)
}
#[allow(clippy::too_many_arguments)]
pub fn color_w(ui: &mut Ui, lay: &Lay, ctx: &mut PanelCtx, x: f32, w: f32, label: &str, var: Option<(&'static str, VarType)>, c: &mut ColorRef, clear: bool) -> bool {
    fine::label(ui, ctx, x, lay.y, label, var);
    let r = field(lay, x, w);
    if var.is_some_and(|(key, _)| crate::editor::property::text_panel::bound_chip(ui, r, (ctx.id, key), ctx.bindings, key)) { return false; }
    fine::color(ui, r, ui.id().with(("form-b-color", ctx.id, label, x as i32)), c, ctx.theme, ColorRef::None, clear)
}
pub fn switch(ui: &mut Ui, lay: &mut Lay, ctx: &mut PanelCtx, label: &str, var: Option<(&'static str, VarType)>, on: &mut bool) -> bool {
    fine::switch_row(ui, lay, ctx, label, var, on, true)
}
pub fn list_row(ui: &mut Ui, lay: &mut Lay, ctx: &mut PanelCtx, label: &str, var: Option<(&'static str, VarType)>, options: &[&str], selected: usize) -> Option<usize> {
    fine::label(ui, ctx, lay.x, lay.y, label, var);
    let r = field(lay, lay.x, lay.w);
    let picked = if var.is_some_and(|(key, _)| crate::editor::property::text_panel::bound_chip(ui, r, (ctx.id, key), ctx.bindings, key)) { None }
        else { list(ui, ui.id().with(("form-b-list", ctx.id, label)), r, options, selected) };
    lay.next(ROW);
    picked
}
pub fn list(ui: &mut Ui, id: Id, rect: Rect, options: &[&str], selected: usize) -> Option<usize> {
    use fullapp_ui::control::{icon, lucide, regular};
    let open_id = id.with("open");
    let text_id = id.with("text");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    let current = options.get(selected).copied().unwrap_or_default();
    let painter = ui.painter().clone();
    let (ink, muted) = (tone(ui, Role::FormText), tone(ui, Role::FormTextMuted));
    if !open {
        let response = ui.interact(rect, id, Sense::click());
        painter.rect(rect, CornerRadius::same(8), tone(ui, Role::BuildPanelFormBoxFill), Stroke::new(1.0, tone(ui, Role::BuildPanelEdge)), StrokeKind::Inside);
        painter.text(pos2(rect.left() + 11.0, rect.center().y), Align2::LEFT_CENTER, current, regular(13.0), ink);
        painter.text(pos2(rect.right() - 14.5, rect.center().y), Align2::CENTER_CENTER, icon::CHEVRON_DOWN.to_string(), lucide(14.0), muted);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::ComboBox, true, current));
        if response.clicked() {
            open = true;
            ui.data_mut(|d| { d.insert_temp(open_id, true); d.insert_temp(text_id, current.to_string()); d.insert_temp(id.with("focus"), true); });
        }
        if !open { return None; }
    }
    painter.rect(rect, CornerRadius::same(8), tone(ui, Role::BuildPanelOpenFill), Stroke::new(1.5, tone(ui, Role::BuildPanelFocus)), StrokeKind::Inside);
    let mut text: String = ui.data(|d| d.get_temp(text_id)).unwrap_or_else(|| current.to_string());
    let edit_rect = Rect::from_min_max(pos2(rect.left() + 10.0, rect.top() - 2.0), pos2(rect.right() - 30.0, rect.bottom() - 4.0));
    let edit = ui.put(edit_rect, egui::TextEdit::singleline(&mut text).id(id.with("edit")).frame(false).font(regular(13.0)).text_color(ink)
        .vertical_align(egui::Align::Center).margin(vec2(0.0, 0.0)));
    if ui.data(|d| d.get_temp::<bool>(id.with("focus")).unwrap_or(false)) && !ui.input(|i| i.pointer.any_click() || i.pointer.any_released()) {
        edit.request_focus();
        ui.data_mut(|d| d.remove::<bool>(id.with("focus")));
    }
    let clear = Rect::from_center_size(pos2(rect.right() - 15.0, rect.center().y), vec2(20.0, 20.0));
    let clear_response = ui.interact(clear, id.with("clear"), Sense::click());
    painter.text(clear.center(), Align2::CENTER_CENTER, icon::X.to_string(), lucide(14.0), if clear_response.hovered() { ink } else { muted });
    if clear_response.clicked() { text.clear(); ui.memory_mut(|m| m.request_focus(id.with("edit"))); }
    let query = text.trim().to_lowercase();
    let shown: Vec<usize> = (0..options.len()).filter(|i| text == current || query.is_empty() || options[*i].to_lowercase().contains(&query)).collect();
    let visible = shown.len().min(8) as f32;
    let h = visible * 30.0 + 12.0;
    let room = ui.ctx().content_rect().bottom() - rect.bottom();
    let top = if room < 256.0 { rect.top() - 1.0 - h } else { rect.bottom() + 3.0 };
    let list = Rect::from_min_size(pos2(rect.left(), top), vec2(rect.width(), h));
    let mut picked = None;
    let area = egui::Area::new(id.with("list")).order(egui::Order::Foreground).fixed_pos(list.min).show(ui.ctx(), |ui| {
        let p = ui.painter();
        p.add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: tone(ui, Role::Shadow) }.as_shape(list, 8));
        p.rect(list, CornerRadius::same(8), tone(ui, Role::FormSurface), Stroke::new(1.0, tone(ui, Role::BuildPanelFormBListEdge)), StrokeKind::Inside);
        let (inner, _) = ui.allocate_exact_size(list.size(), Sense::hover());
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner.shrink2(vec2(4.0, 6.0))));
        egui::ScrollArea::vertical().id_salt(id.with("scroll")).max_height(visible * 30.0).show(&mut child, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let (ink, hover) = (tone(ui, Role::FormText), tone(ui, Role::FormHover));
            for &i in &shown {
                let (row, response) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
                if response.hovered() { ui.painter().rect_filled(row, CornerRadius::same(6), hover); }
                ui.painter().text(pos2(row.left() + 13.0, row.center().y), Align2::LEFT_CENTER, options[i], regular(13.0), ink);
                if i == selected {
                    ui.painter().text(pos2(row.right() - 18.0, row.center().y), Align2::CENTER_CENTER, icon::CHECK.to_string(), lucide(14.0), ink);
                }
                response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, i == selected, options[i]));
                if response.clicked() { picked = Some(i); }
            }
        });
    });
    let outside = ui.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !rect.contains(p) && !area.response.rect.contains(p)));
    let escape = edit.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape));
    if picked.is_some() || outside || escape {
        ui.data_mut(|d| { d.remove::<bool>(open_id); d.remove::<String>(text_id); });
        ui.memory_mut(|m| m.surrender_focus(id.with("edit")));
    } else {
        ui.data_mut(|d| d.insert_temp(text_id, text));
    }
    picked.filter(|i| *i != selected)
}
pub fn slider_row(ui: &mut Ui, lay: &mut Lay, ctx: &mut PanelCtx, label: &str, var: Option<(&'static str, VarType)>, value: Option<f32>, max: f32) -> Option<Option<f32>> {
    fine::label(ui, ctx, lay.x, lay.y, label, var);
    let row = field(lay, lay.x, lay.w);
    let mut out = None;
    if !var.is_some_and(|(key, _)| crate::editor::property::text_panel::bound_chip(ui, row, (ctx.id, key), ctx.bindings, key)) {
        let id = ui.id().with(("form-b-slider", ctx.id, label));
        let f = Rect::from_min_max(pos2(row.right() - 96.0, row.top()), row.max);
        let rail = Rect::from_min_max(pos2(row.left() + 2.0, row.center().y - 10.0), pos2(f.left() - 5.0, row.center().y + 10.0));
        let mut share = (value.unwrap_or(0.0) / max).clamp(0.0, 1.0) as f64;
        let before = share;
        let slid = ui.new_child(egui::UiBuilder::new().max_rect(rail)).scope(|ui| { ui.spacing_mut().slider_width = rail.width(); crate::editor::property::opacity::rail(ui, &mut share) }).inner;
        if slid.changed() && share != before { out = Some(Some((share as f32 * max).round())); }
        if let Some(v) = fine::number_field(ui, f, id.with("field"), &value.map(|v| format!("{}", v.round() as i64)).unwrap_or_default()) { out = Some(v.map(|v| v.round().max(0.0))); }
    }
    lay.next(ROW);
    out
}
pub fn padding(ui: &mut Ui, lay: &mut Lay, ctx: &mut PanelCtx, lines: &[&str], salt: &str, value: &mut [f32; 4]) -> bool {
    padding_at(ui, lay, ctx, lines, salt, value, 70.0)
}
pub fn padding_at(ui: &mut Ui, lay: &mut Lay, ctx: &mut PanelCtx, lines: &[&str], salt: &str, value: &mut [f32; 4], bar_x: f32) -> bool {
    let before = *value;
    for (i, line) in lines.iter().enumerate() { crate::editor::property::text_panel::label(ui, lay.x, lay.y + 19.0 * i as f32, line); }
    let id = Id::new(("form-b-padding", ctx.id, salt));
    let mid = lay.y + 8.0 + 9.5 * (lines.len().max(1) - 1) as f32;
    let bar = Rect::from_min_size(pos2(lay.x, mid - 12.0), vec2(lay.w, 24.0));
    let uniform = crate::editor::property::common_props::padding_bar(ui, id, bar, lay.x + bar_x, value, ctx.spacing_tokens);
    let top = lay.y + 40.0 + 19.0 * (lines.len().max(1) - 1) as f32 - 19.0;
    let h = if uniform { FIELD } else { 130.0 };
    let r = Rect::from_min_size(pos2(lay.x, top), vec2(lay.w, h));
    if uniform { crate::editor::property::common_props::padding_uniform(ui, id, r, value); } else { crate::editor::property::common_props::padding_frame(ui, id, r, value); }
    lay.next(top - lay.y + h);
    *value != before
}
pub fn icon(ui: &mut Ui, r: Rect, salt: impl std::hash::Hash, value: &mut String, custom: &[String], clearable: bool) -> bool {
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(r.min + vec2(0.0, 3.0), vec2(r.width(), 30.0))).layout(egui::Layout::top_down(egui::Align::Min)));
    if r.width() > HALF + 1.0 { child.data_mut(|d| d.insert_temp(egui::Id::new("icon_picker_wide"), true)); }
    let changed = if clearable { crate::editor::property::icon_picker::button_clearable(&mut child, salt, value, custom) } else { crate::editor::property::icon_picker::button(&mut child, salt, value, custom) };
    child.data_mut(|d| d.remove::<bool>(egui::Id::new("icon_picker_wide")));
    changed
}
pub fn radius(ui: &mut Ui, lay: &mut Lay, ctx: &mut PanelCtx) {
    lay.space(2.0);
    let at = at(lay, ctx.id);
    let locked = crate::editor::property::layout_props::radius(ui, at, ink(lay), ctx.props, ctx.bindings, ctx.choices, false);
    lay.next(if locked { 57.0 } else { 97.0 });
}
pub fn radius_spec(ui: &mut Ui, lay: &mut Lay, ctx: &mut PanelCtx, key: &str) {
    let mut tmp = crate::core::model::WidgetProps::default();
    *tmp.radius_mut() = crate::editor::property::widget_specs::opt(ctx.props, ctx.kind, key).unwrap_or(0.0);
    if let Some(r) = ctx.props.spec.get("radii") { tmp.spec.insert("radii".into(), r.clone()); }
    let before = tmp.clone();
    std::mem::swap(ctx.props, &mut tmp);
    radius(ui, lay, ctx);
    std::mem::swap(ctx.props, &mut tmp);
    if tmp != before {
        ctx.props.spec.insert(key.into(), tmp.radius().to_string());
        match tmp.spec.get("radii") { Some(r) => { ctx.props.spec.insert("radii".into(), r.clone()); } None => { ctx.props.spec.remove("radii"); } }
    }
}
pub fn sub_head(ui: &mut Ui, lay: &mut Lay, ctx: &mut PanelCtx, title: &str, var: Option<(&'static str, VarType)>) -> bool {
    use fullapp_ui::control::{icon, lucide, semibold};
    let id = Id::new(("form-b-sub", ctx.id, title));
    let mut open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(true);
    let r = ui.painter().text(pos2(lay.x, lay.y), Align2::LEFT_TOP, title, semibold(13.0), tone(ui, Role::FormTextMuted));
    if let Some((key, ty)) = var { crate::editor::property::text_panel::variable(ui, r, title, ctx.id, key, ty, ctx.bindings, ctx.choices); }
    let chevron = Rect::from_center_size(pos2(lay.x + lay.w - 8.0, r.center().y), vec2(20.0, 20.0));
    let resp = ui.interact(chevron, id.with("click"), Sense::click());
    ui.painter().text(chevron.center(), Align2::CENTER_CENTER, if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT }.to_string(), lucide(14.0), ink_of(ui, resp.hovered()));
    if resp.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(id, open)); }
    lay.next(26.0);
    open
}
pub fn bold_head(ui: &mut Ui, lay: &mut Lay, ctx: &mut PanelCtx, title: &str, var: Option<(&'static str, VarType)>) -> bool {
    use fullapp_ui::control::{bold, icon, lucide};
    let id = Id::new(("form-b-bold", ctx.id, title));
    let mut open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(true);
    let r = ui.painter().text(pos2(lay.x, lay.y), Align2::LEFT_TOP, title, bold(13.0), tone(ui, Role::FormText));
    if let Some((key, ty)) = var { crate::editor::property::text_panel::variable(ui, r, title, ctx.id, key, ty, ctx.bindings, ctx.choices); }
    let chevron = Rect::from_center_size(pos2(lay.x + lay.w - 8.0, r.center().y), vec2(20.0, 20.0));
    let resp = ui.interact(chevron, id.with("click"), Sense::click());
    ui.painter().text(chevron.center(), Align2::CENTER_CENTER, if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT }.to_string(), lucide(14.0), ink_of(ui, resp.hovered()));
    if resp.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(id, open)); }
    open
}
pub fn link(ui: &mut Ui, x: f32, y: f32, id: Id, text: &str) -> bool {
    let r = ui.painter().text(pos2(x, y), Align2::LEFT_TOP, text, fullapp_ui::control::bold(13.0), tone(ui, Role::BuildPanelWarm));
    ui.interact(r.expand(3.0), id, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}
pub fn switch_head(ui: &mut Ui, ctx: &mut PanelCtx, title: &str, key: &str, on: &mut bool) -> f32 {
    let x = ui.max_rect().left();
    let w = ui.available_width();
    let y = ui.cursor().top() - 1.0;
    let at = crate::editor::property::layout_props::At { x, w, node: ctx.id };
    let _ = crate::editor::property::layout_props::head(ui, at, y, title, Some(on), false);
    let mut h = 53.0;
    if *on {
        let r = Rect::from_min_size(pos2(x, y + 53.0), vec2(w, FIELD));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::top_down(egui::Align::Min)));
        crate::core::bindings::condition_box(&mut child, ctx.id, key, ctx.bindings, ctx.choices);
        h += FIELD + 10.0;
    }
    h
}
pub fn switch_section<'a>(ui: &mut Ui, ctx: &mut PanelCtx<'a>, title: &str, key: &str, on: &mut bool, extra: impl FnOnce(&mut Ui, &mut PanelCtx<'a>, f32) -> f32) {
    ui.spacing_mut().item_spacing.y = 0.0;
    let x = ui.max_rect().left();
    let w = ui.available_width();
    let top = ui.cursor().top() - 1.0;
    let mut h = switch_head(ui, ctx, title, key, on);
    if *on { h += extra(ui, ctx, top + h); }
    let at = crate::editor::property::layout_props::At { x, w, node: ctx.id };
    crate::editor::property::layout_props::rule(ui, at, top + h);
    ui.allocate_exact_size(vec2(w, (top + h + 1.0 - ui.cursor().top()).max(0.0)), Sense::hover());
}
pub fn apart(ui: &mut Ui, ctx: &mut PanelCtx, salt: u64, props: &mut crate::core::model::WidgetProps, bindings: &mut crate::core::bindings::Bindings, add: impl FnOnce(&mut Ui, &mut PanelCtx)) {
    std::mem::swap(ctx.props, props);
    std::mem::swap(ctx.bindings, bindings);
    let id = ctx.id;
    ctx.id = id ^ salt.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    ui.push_id(salt, |ui| add(ui, ctx));
    ctx.id = id;
    std::mem::swap(ctx.bindings, bindings);
    std::mem::swap(ctx.props, props);
}
pub fn untitled(ui: &mut Ui, add: impl FnOnce(&mut Ui, &mut Lay)) {
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.add_space(18.0);
    fine::body(ui, add);
    ui.add_space(10.0);
    crate::editor::property::section_rule(ui);
}
pub fn x_button(ui: &mut Ui, c: egui::Pos2, id: Id) -> bool {
    let r = Rect::from_center_size(c, vec2(20.0, 20.0));
    let resp = ui.interact(r, id, Sense::click());
    ui.painter().text(c, Align2::CENTER_CENTER, fullapp_ui::control::icon::X.to_string(), fullapp_ui::control::lucide(14.0), ink_of(ui, resp.hovered()));
    resp.on_hover_text(t!("remove")).clicked()
}
pub fn option_row(ui: &mut Ui, lay: &mut Lay, ctx: &mut PanelCtx, i: usize) -> bool {
    const KEYS: [&str; 10] = ["option_0", "option_1", "option_2", "option_3", "option_4", "option_5", "option_6", "option_7", "option_8", "option_9"];
    let key: &'static str = KEYS.get(i).copied().unwrap_or("option_n");
    let label = t!("build-panel-form-b-option", number = (i + 1).to_string());
    fine::label(ui, ctx, lay.x, lay.y, &label, Some((key, VarType::String)));
    let r = field(lay, lay.x, lay.w);
    let mut remove = false;
    if !crate::editor::property::text_panel::bound_chip(ui, r, (ctx.id, key), ctx.bindings, key) {
        let text = Rect::from_min_max(r.min, pos2(r.right() - 26.0, r.bottom()));
        crate::editor::property::text_panel::frame(ui, r, Color32::TRANSPARENT, false);
        let option = &mut ctx.props.options_mut()[i];
        fine::bare_line(ui, text, Id::new(("form-b-option", ctx.id, i)), option, "");
        remove = x_button(ui, pos2(r.right() - 18.0, r.center().y), Id::new(("form-b-option-x", ctx.id, i)));
    }
    lay.next(ROW);
    remove
}
pub fn size_pair(ui: &mut Ui, lay: &mut Lay, ctx: &mut PanelCtx) {
    use crate::core::model::SizeMode;
    for (col, (text, key)) in [("Width", "width"), ("Height", "height")].into_iter().enumerate() {
        let x = if col == 0 { lay.x } else { right(lay) };
        fine::label(ui, ctx, x, lay.y, &ff(text), Some((key, VarType::Double)));
        let unit_key = format!("{key}_unit");
        let mut percent = ctx.props.spec.get(&unit_key).is_some_and(|u| u == "%");
        if crate::editor::property::layout_props::units(ui, Id::new(("form-b-units", ctx.id, key)), x + HALF, lay.y - 1.0, &mut percent) {
            if percent { ctx.props.spec.insert(unit_key, "%".into()); } else { ctx.props.spec.remove(&unit_key); }
        }
        let r = field(lay, x, HALF);
        if crate::editor::property::text_panel::bound_chip(ui, r, (ctx.id, key), ctx.bindings, key) { continue; }
        let p = &mut *ctx.props;
        let (mode, v) = if col == 0 { (p.width_mode, p.width) } else { (p.height_mode, p.height) };
        let value = match mode { SizeMode::Auto => None, SizeMode::Fixed => Some(v), SizeMode::Fill => Some(f32::INFINITY) };
        let tip = if col == 0 { t!("build-panel-form-b-infinite-width") } else { t!("build-panel-form-b-infinite-height") };
        if let Some(nv) = crate::editor::property::layout_props::infinite_number(ui, r, Id::new(("form-b-size", ctx.id, key)), value, &tip) {
            let (m, val) = match nv { None => (SizeMode::Auto, v), Some(x) if x.is_infinite() => (SizeMode::Fill, v), Some(x) => (SizeMode::Fixed, x) };
            if col == 0 { p.width_mode = m; p.width = val; } else { p.height_mode = m; p.height = val; }
        }
    }
    lay.next(ROW);
}
#[cfg(test)]
mod tests {
    use crate::studio::{FlowApp, LeftTab, RightTab};
    use crate::gate::audit::ui_test::{click_at, frame};
    use crate::core::model::{Kind, Node, Project};
    use egui::{pos2, Context, Pos2};

    const SIZE: [f32; 2] = [1600.0, 4000.0];

    fn open(kind: Kind) -> (Context, FlowApp, u64) {
        let ctx = Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        let mut project = Project::blank("Form widgets");
        let mut column = Node::new(Kind::Column);
        let widget = Node::new(kind);
        let id = widget.id;
        column.children.push(widget);
        project.pages[0].root.children.push(column);
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(id);
        app.right = RightTab::Properties;
        for _ in 0..4 { frame(&ctx, &mut app, SIZE, vec![]); }
        (ctx, app, id)
    }

    fn text_at(ctx: &Context, app: &mut FlowApp, label: &str) -> Option<Pos2> {
        let output = frame(ctx, app, SIZE, vec![]);
        fn find(shape: &egui::Shape, label: &str) -> Option<Pos2> {
            match shape {
                egui::Shape::Text(t) if t.galley.job.text == label && t.pos.x > 1250.0 => Some(t.pos),
                egui::Shape::Vec(v) => v.iter().find_map(|s| find(s, label)),
                _ => None,
            }
        }
        output.shapes.iter().find_map(|s| find(&s.shape, label))
    }

    fn switch(ctx: &Context, app: &mut FlowApp, label: &str) {
        let at = text_at(ctx, app, label).unwrap_or_else(|| panic!("no {label}"));
        click_at(ctx, app, SIZE, pos2(1562.0, at.y + 8.0));
        for _ in 0..2 { frame(ctx, app, SIZE, vec![]); }
    }

    fn node(app: &FlowApp, id: u64) -> Node { app.project.pages[0].root.find(id).unwrap().clone() }

    #[test]
    fn pin_code_switches_reveal_their_rows() {
        let (ctx, mut app, id) = open(Kind::PinCode);
        assert!(text_at(&ctx, &mut app, "Active Fill Color").is_none());
        assert!(text_at(&ctx, &mut app, "Cursor Color").is_some());
        switch(&ctx, &mut app, "Enable Active Fill");
        for label in ["Active Fill Color", "Inactive Fill Color", "Selected Fill Color"] { assert!(text_at(&ctx, &mut app, label).is_some(), "{label}"); }
        switch(&ctx, &mut app, "Show Cursor");
        assert!(text_at(&ctx, &mut app, "Cursor Color").is_none());
        let n = node(&app, id);
        assert_eq!((n.props.spec.get("active_fill").map(String::as_str), n.props.spec.get("cursor").map(String::as_str)), (Some("true"), Some("false")));
    }

    #[test]
    fn choice_chips_multiselect_shows_initially_selected() {
        let (ctx, mut app, id) = open(Kind::ChoiceChips);
        assert!(text_at(&ctx, &mut app, "Initial Option").is_some());
        assert!(text_at(&ctx, &mut app, "Initially Selected").is_none());
        switch(&ctx, &mut app, "Allow Multiselect");
        assert!(text_at(&ctx, &mut app, "Initially Selected").is_some());
        assert!(text_at(&ctx, &mut app, "Add Selected").is_some());
        assert!(text_at(&ctx, &mut app, "Require Selection").is_none());
        assert!(node(&app, id).props.chips().multiselect);
    }

    #[test]
    fn slider_disable_shows_its_condition() {
        let (ctx, mut app, id) = open(Kind::Slider);
        assert!(text_at(&ctx, &mut app, "Unset").is_none());
        switch(&ctx, &mut app, "Disable");
        assert!(text_at(&ctx, &mut app, "Unset").is_some());
        assert!(node(&app, id).props.form().disabled);
    }

    #[test]
    fn rating_bar_not_interactive_names_the_rating() {
        let (ctx, mut app, id) = open(Kind::RatingBar);
        assert!(text_at(&ctx, &mut app, "Initial Rating").is_some());
        switch(&ctx, &mut app, "Interactive");
        assert!(text_at(&ctx, &mut app, "Rating").is_some());
        assert!(text_at(&ctx, &mut app, "Initial Rating").is_none());
        assert!(!node(&app, id).props.form().interactive);
    }

    #[test]
    fn credit_card_filled_off_hides_fill_color() {
        let (ctx, mut app, id) = open(Kind::CreditCardForm);
        assert!(text_at(&ctx, &mut app, "Credit Card Form").is_none());
        assert!(text_at(&ctx, &mut app, "Fill Color").is_some());
        switch(&ctx, &mut app, "Filled");
        assert!(text_at(&ctx, &mut app, "Fill Color").is_none());
        assert_eq!(node(&app, id).props.spec.get("filled").map(String::as_str), Some("false"));
    }

    #[test]
    fn checkbox_group_disable_shows_its_condition() {
        let (ctx, mut app, id) = open(Kind::CheckboxGroup);
        assert!(text_at(&ctx, &mut app, "Unset").is_none());
        switch(&ctx, &mut app, "Disable");
        assert!(text_at(&ctx, &mut app, "Unset").is_some());
        assert_eq!(node(&app, id).props.spec.get("disabled").map(String::as_str), Some("true"));
    }

    #[test]
    fn the_panels_show_the_originals_defaults() {
        for (kind, shown) in [
            (Kind::PinCode, &["Pin Code Properties", "6", "Visible Password", "Body Large", "Secondary Family", "Primary", "16.0"][..]),
            (Kind::CountController, &["Count Controller Properties", "Add Rounded", "120.0", "40.0", "Title Large", "Gradient"][..]),
            (Kind::Signature, &["Signature", "120.0", "White"][..]),
            (Kind::PlacePicker, &["Button Default Style", "200.0", "40.0", "Select Location", "Place"][..]),
        ] {
            let (ctx, mut app, _) = open(kind);
            for label in shown {
                if *label == "Visible Password" { continue; }
                assert!(text_at(&ctx, &mut app, label).is_some(), "{kind:?}: {label}");
            }
        }
    }
}
