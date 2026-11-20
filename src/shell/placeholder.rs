use crate::app::{BG, MUTED, TEXT};
use egui::{Align, Layout, RichText};
use fullapp_kit::{Module, ModuleId, ModuleInfo, Shell};

pub(super) struct Empty {
    info: &'static ModuleInfo,
}

impl Empty {
    pub(super) fn new(info: &'static ModuleInfo) -> Self {
        Self { info }
    }
}

impl Module for Empty {
    fn ui(&mut self, ctx: &egui::Context, _shell: &mut Shell) {
        let message = match self.info.id {
            ModuleId::Design => "No designs in this project yet.",
            ModuleId::Screen => "No screens in this project yet.",
            ModuleId::Build => unreachable!("Build uses the existing editor"),
        };
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG))
            .show(ctx, |ui| {
                ui.with_layout(Layout::top_down(Align::Center), |ui| {
                    ui.add_space((ui.available_height() * 0.4 - 28.0).max(0.0));
                    ui.label(crate::app::lucide(self.info.icon, 28.0).color(self.info.accent));
                    ui.label(
                        RichText::new(self.info.label)
                            .size(21.0)
                            .strong()
                            .color(TEXT),
                    );
                    ui.label(RichText::new(message).color(MUTED));
                });
            });
    }
}
