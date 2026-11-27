pub(crate) use crate::widget::options::*;
use crate::studio::{LUCIDE_X, MUTED};
use crate::core::model::VarType;
use egui::{Align2, Color32, FontId, RichText, Sense, Stroke, Ui, vec2};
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
pub(crate) fn option_field(ui: &mut Ui, ctx: &mut PanelCtx, i: usize) -> bool {
    let (id, bindings, choices) = (ctx.id, &mut *ctx.bindings, ctx.choices);
    let option = &mut ctx.props.options_mut()[i];
    let key: &'static str = ["option_0", "option_1", "option_2", "option_3", "option_4", "option_5", "option_6", "option_7", "option_8", "option_9"].get(i).copied().unwrap_or("option_n");
    let top = ui.cursor().min;
    let width = ui.available_width();
    let mut remove = false;
    crate::core::bindings::row_keyed(ui, &format!("Option {}", i + 1), id, key, VarType::String, bindings, choices, |ui| {
        egui::Frame::new().stroke(Stroke::new(1.0, fullapp_ui::control::EDITOR_FIELD_BORDER)).corner_radius(8).inner_margin(egui::Margin { left: 8, right: 4, top: 0, bottom: 0 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.add_sized([ui.available_width() - 26.0, 30.0], egui::TextEdit::singleline(option).frame(false).vertical_align(egui::Align::Center).id_salt(("dd-option", id, i)));
                remove = ui.add(egui::Button::new(crate::editor::property::lucide_text(LUCIDE_X, 13.0).color(MUTED)).frame(false)).on_hover_text("Remove option").clicked();
            });
        });
    });
    translate_mark(ui, top, width, ("translate-option", id, i));
    remove
}
fn translate_mark(ui: &mut Ui, top: egui::Pos2, width: f32, salt: impl std::hash::Hash) {
    let r = egui::Rect::from_min_size(egui::pos2(top.x + width - 22.0, top.y), vec2(22.0, 21.0));
    ui.painter().text(r.center(), Align2::CENTER_CENTER, '\u{e67b}'.to_string(), FontId::new(15.0, egui::FontFamily::Name("material".into())), MUTED);
    ui.interact(r, ui.make_persistent_id(salt), Sense::hover()).on_hover_text("Translate");
}
pub(crate) fn add_option_clicked(ui: &mut Ui) -> bool {
    ui.add(egui::Label::new(RichText::new("Add Option").font(FontId::new(13.5, crate::render::bold_family())).color(Color32::from_rgb(0xF0, 0x9A, 0x6A))).sense(Sense::click())).clicked()
}
pub(crate) fn define_options(ui: &mut Ui, ctx: &mut PanelCtx) {
    if !options_from_variable(ui, ctx) {
        let mut remove = None;
        for i in 0..ctx.props.options().len() {
            if option_field(ui, ctx, i) { remove = Some(i); }
        }
        if let Some(i) = remove { ctx.props.options_mut().remove(i); }
        if add_option_clicked(ui) { add_option(ctx.props); }
    }
}
pub(crate) fn text_with_translate_labeled(ui: &mut Ui, id: u64, label: &str, key: &'static str, bindings: &mut crate::core::bindings::Bindings, choices: &[crate::core::bindings::Choice], text: &mut String) {
    let top = ui.cursor().min;
    let width = ui.available_width();
    crate::core::bindings::row_keyed(ui, label, id, key, VarType::String, bindings, choices, |ui| {
        ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(text).hint_text(if key == "hint" { "Select..." } else { "" }).vertical_align(egui::Align::Center).id_salt(("ttl", id, key)));
    });
    translate_mark(ui, top, width, ("translate", id, key));
}
