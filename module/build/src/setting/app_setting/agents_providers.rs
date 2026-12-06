use crate::studio::FlowApp;
use egui::{vec2, Id, Rect, Ui};
use fullapp_ui::control as kit;

pub const NAME: &str = "Providers";

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let card = ctx
        .data(|d| d.get_temp::<Rect>(Id::new("settings_card_rect")))
        .unwrap_or_else(|| ui.max_rect());
    let inner = card.shrink(1.0);
    let x = inner.left() + kit::INSET;
    let right = card.right() - (x - card.left());

    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        ui.set_width(inner.width());
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        crate::ai::providers_ui::settings_page(
            &mut app.local,
            &mut app.ai,
            &mut app.editor,
            ui,
            inner,
            x,
            right,
        );
    });
}
