pub(crate) use crate::widget::options::*;
use crate::core::model::VarType;
use egui::{Ui, vec2};
use super::panel::PanelCtx;

pub(crate) fn options_from_variable(ui: &mut Ui, ctx: &mut PanelCtx) -> bool {
    let (id, bindings, choices) = (ctx.id, &mut *ctx.bindings, ctx.choices);
    if let Some((r, w)) = ui.data(|d| d.get_temp::<(egui::Rect, f32)>(egui::Id::new("define_options_head"))) {
        let at = egui::Rect::from_min_size(egui::pos2(r.left() + w + 4.0, r.top() + 1.0), vec2(22.0, r.height() - 2.0));
        crate::core::bindings::variable_button_at(ui, at, "Define Options", id, "options", VarType::String, bindings, choices);
    }
    if bindings.contains_key("options") {
        crate::core::bindings::row_keyed(ui, "Options", id, "options", VarType::String, bindings, choices, |_| {});
        return true;
    }
    false
}
