use crate::studio::FlowApp;
use egui::{pos2, vec2, Id, Rect, Ui};
use fullapp_i18n::t;
use fullapp_ui::control as kit;

pub const NAME: &str = "Agents Providers";

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let card = ctx
        .data(|d| d.get_temp::<Rect>(Id::new("settings_card_rect")))
        .unwrap_or_else(|| ui.max_rect());
    let inner = card.shrink(1.0);
    let x = inner.left() + kit::INSET;
    let right = card.right() - (x - card.left());
    let content_w = (right - x).max(320.0);

    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        ui.set_width(inner.width());
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        kit::header(
            ui,
            x,
            &t!("build-setting-page-agents-providers"),
            None,
            &t!("build-ai-providers-subtitle"),
        );
        kit::space(ui, 12.0);
        let top = ui.cursor().top();
        let area = Rect::from_min_max(pos2(x, top), pos2(right, inner.bottom() - 12.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
            ui.set_clip_rect(area);
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            egui::ScrollArea::vertical()
                .id_salt("settings_agents_providers_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width((content_w - 8.0).max(300.0));
                    crate::ai::providers_ui::panel(
                        &mut app.local,
                        &mut app.ai,
                        &mut app.editor,
                        ui,
                        true,
                    );
                    ui.add_space(16.0);
                });
        });
    });
}
