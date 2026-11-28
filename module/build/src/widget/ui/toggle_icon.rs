pub(crate) use crate::widget::toggle_icon::*;
use crate::core::model::{ColorRef, Node, VarType};
use egui::{Align2, FontId, Sense, Stroke, StrokeKind, Ui, vec2};
use super::panel::{Editor, PanelCtx, Row};
use crate::editor::tone::ff;
use fullapp_theme::{color, Role};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::ToggleIcon, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(toggle_rows))];
fn toggle_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows::{self as fr, FIELD, HALF};
    ui.spacing_mut().item_spacing.y = 0.0;
    let id = ctx.id;
    let top = ui.cursor().top();
    let (x, w) = (ui.max_rect().left(), ui.available_width());
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(egui::pos2(x, top), vec2(w, 2000.0))));
    let u = &mut child;
    let cap = top + 8.0;
    let muted = color(u, Role::FormTextMuted);
    let l = fr::label(u, x, cap, &ff("Toggle Value"), muted);
    let at = egui::Rect::from_center_size(egui::pos2(l.right() + 13.0, cap + 5.5), vec2(20.0, 20.0));
    let bound = ctx.bindings.contains_key("checked");
    crate::core::bindings::variable_button_at(u, at, "Toggle Value", id, "checked", VarType::Boolean, ctx.bindings, ctx.choices);
    if !bound {
        u.painter().rect_filled(at.shrink(2.0), 0, color(u, Role::FormSurface));
        u.painter().text(at.center(), Align2::CENTER_CENTER, "\u{e986}", FontId::new(15.0, egui::FontFamily::Name("flutterflow-icons".into())), color(u, Role::BuildPanelToggleIconRequired));
    }
    let field = egui::Rect::from_min_size(egui::pos2(x, cap + 19.0), vec2(w, FIELD));
    if !fr::bound_chip(u, field, "checked", VarType::Boolean, ctx.bindings) {
        u.painter().rect_stroke(field, 8, Stroke::new(1.0, color(u, Role::BuildPanelToggleIconEdge)), StrokeKind::Inside);
        u.painter().text(egui::pos2(field.left() + 10.0, field.center().y), Align2::LEFT_CENTER, ff("Unset"), FontId::proportional(13.0), color(u, Role::BuildPanelUnset));
    }
    let cap = field.bottom() + 23.0;
    fr::label(u, x, cap, &ff("Display Value (in UI Builder)"), muted);
    let mut on = ctx.props.checked();
    if fr::switch(u, egui::Id::new(("toggle-display", id)), x + w, cap + 4.5, &mut on).changed() { *ctx.props.checked_mut() = on; }
    let mut y = cap + 39.0;
    for (n, title, key) in [(0, "On Icon Properties", "icon"), (1, "Off Icon Properties", "off_icon")] {
        let hid = egui::Id::new(("toggle-head", id, n));
        let mut open = u.data(|d| d.get_temp::<bool>(hid)).unwrap_or(true);
        let head = egui::Rect::from_min_size(egui::pos2(x, y - 7.0), vec2(w, 24.0));
        let resp = u.interact(head, hid.with("click"), Sense::click());
        let g = u.painter().text(egui::pos2(x, y - 3.0), Align2::LEFT_TOP, ff(title), fullapp_ui::control::semibold(13.0), muted);
        let at = egui::Rect::from_center_size(egui::pos2(g.right() + 13.0, y + 5.0), vec2(20.0, 20.0));
        crate::core::bindings::variable_button_at(u, at, title, id, key, VarType::String, ctx.bindings, ctx.choices);
        let chevron = if open { fullapp_ui::control::icon::CHEVRON_DOWN } else { fullapp_ui::control::icon::CHEVRON_RIGHT };
        u.painter().text(egui::pos2(x + w - 8.0, y + 5.0), Align2::CENTER_CENTER, chevron.to_string(), FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), if resp.hovered() { color(u, Role::Text) } else { muted });
        if resp.clicked() && !at.contains(u.input(|i| i.pointer.interact_pos()).unwrap_or_default()) { open = !open; u.data_mut(|d| d.insert_temp(hid, open)); }
        if !open { y += 40.0; continue; }
        let icap = y + 30.0;
        fr::label(u, x, icap, &ff("Icon"), muted);
        let r = egui::Rect::from_min_size(egui::pos2(x, icap + 23.0), vec2(HALF, FIELD));
        let mut c = u.new_child(egui::UiBuilder::new().max_rect(r));
        let scap = r.bottom() + 12.0;
        let (size_key, color_key) = if n == 0 { ("icon_size", "color") } else { ("off_icon_size", "off_icon_color") };
        fr::label_var(u, x, scap, &ff("Icon Size"), Some((size_key, VarType::Double)), id, ctx.bindings, ctx.choices);
        fr::label_var(u, x + w - HALF, scap, &ff("Icon Color"), Some((color_key, VarType::Color)), id, ctx.bindings, ctx.choices);
        let sr = egui::Rect::from_min_size(egui::pos2(x, scap + 19.0), vec2(HALF, FIELD));
        let cr = egui::Rect::from_min_size(egui::pos2(x + w - HALF, scap + 19.0), vec2(HALF, FIELD));
        let p = &mut *ctx.props;
        if n == 0 {
            crate::editor::property::icon_picker::button(&mut c, ("toggle-on-icon", id), p.icon_mut(), ctx.custom_icons);
            if !fr::bound_chip(u, sr, size_key, VarType::Double, ctx.bindings) {
                let v = p.icon_size();
                if let Some(t) = fr::number_field(u, sr, egui::Id::new(("toggle-on-size", id)), &fr::decimal(if v > 0.0 { v as f64 } else { 24.0 }), 0.0) { *p.icon_size_mut() = t.parse().unwrap_or(0.0); }
            }
            if !fr::bound_chip(u, cr, color_key, VarType::Color, ctx.bindings) {
                let mut col = p.color().clone();
                if super::fine::color(u, cr, egui::Id::new(("toggle-on-color", id)), &mut col, ctx.theme, ColorRef::None, true) { *p.color_mut() = col; }
            }
        } else {
            let (icon, icon_size) = (p.icon().clone(), p.icon_size());
            let f = p.form_mut();
            let mut off = if f.off_icon.is_empty() { toggle_off_icon(&icon) } else { f.off_icon.clone() };
            if crate::editor::property::icon_picker::button(&mut c, ("off-icon", id), &mut off, ctx.custom_icons) { f.off_icon = off; }
            if !fr::bound_chip(u, sr, size_key, VarType::Double, ctx.bindings) {
                let v = f.off_icon_size.unwrap_or(icon_size);
                if let Some(t) = fr::number_field(u, sr, egui::Id::new(("toggle-off-size", id)), &fr::decimal(if v > 0.0 { v as f64 } else { 24.0 }), 0.0) { f.off_icon_size = t.parse().ok(); }
            }
            if !fr::bound_chip(u, cr, color_key, VarType::Color, ctx.bindings) {
                let mut col = f.off_icon_color.clone();
                if super::fine::color(u, cr, egui::Id::new(("toggle-off-color", id)), &mut col, ctx.theme, ColorRef::None, true) { f.off_icon_color = col; }
            }
        }
        y = sr.bottom() + 20.0;
    }
    let bottom = y - 20.0 + 5.0;
    ui.allocate_exact_size(vec2(w, bottom - top), Sense::hover());
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose::{self, MaterialSpec};
    use crate::render::layout::geom::{Alignment, Edges, Size};
    use crate::render::layout::tree::Paint;
    let p = &n.props;
    let f = p.form();
    let on = cx.rt.vals.get(&n.id).and_then(|r| r.on).unwrap_or(p.checked());
    let (icon, color, size) = if on {
        (p.icon().clone(), super::icon::icon_color(cx, p.color()), p.icon_size())
    } else {
        let off = if f.off_icon.is_empty() { toggle_off_icon(p.icon()) } else { f.off_icon.clone() };
        let color = if f.off_icon_color == crate::core::model::ColorRef::None { cx.theme_color("Secondary Text") } else { cx.color(&f.off_icon_color) };
        (off, color, f.off_icon_size.unwrap_or(p.icon_size()))
    };
    let icon = super::icon::icon_box(cx, &icon, size as f64, color);
    let align = compose::align_factors(&mut cx.tree, Alignment::CENTER, Some(1.0), Some(1.0), Some(icon));
    let padding = compose::padding(&mut cx.tree, Edges::all(8.0), Some(align));
    let ink = compose::proxy(&mut cx.tree, Paint::None, Some(padding), "InkWell");
    let material = compose::material(&mut cx.tree, MaterialSpec::default(), Some(ink));
    let constrained = compose::constrained_box(&mut cx.tree, cx.platform.button_constraints(Size::new(40.0, 40.0)), Some(material));
    let b = constrained;
    cx.tree.node_mut(b).origin.flutter = "IconButton";
    b
}
