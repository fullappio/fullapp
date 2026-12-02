use fullapp_i18n::t;
use egui::{vec2, Context, Key, KeyboardShortcut, Modifiers, RichText, Sense};
use fullapp_theme::{color, Role};

use crate::app::{Action, App};
use fullapp_ui as kit;

impl App {
    pub fn home_ui(&mut self, ctx: &Context) {
        let dark_ui = self.settings.dark_ui;
        let mut generate = false;
        let mut blank = false;
        let mut import = false;
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(color(&dark_ui, Role::BgWindow)))
            .show(ctx, |ui| {
                ui.set_style(self.ui_style());
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    let w = (ui.available_width() - 64.0).clamp(300.0, 560.0);
                    ui.add_space(((ui.available_height() - 520.0) / 2.0).max(24.0));
                    ui.vertical_centered(|ui| {
                        ui.set_width(w);
                        ui.spacing_mut().item_spacing.y = 10.0;
                        let (r, _) = ui.allocate_exact_size(vec2(w, 36.0), Sense::hover());
                        crate::icons::lucide(ui.painter(), r.center(), 28.0, "sparkles", color(&dark_ui, Role::Accent));
                        kit::heading(ui, &t!("design-create-a-design"));
                        ui.label(RichText::new(t!("design-create-a-design-help")).size(kit::BODY_SIZE).color(color(&dark_ui, Role::TextMuted)));
                        ui.add_space(6.0);
                        let te = egui::TextEdit::multiline(&mut self.generation_prompt)
                            .desired_width(f32::INFINITY)
                            .desired_rows(3)
                            .hint_text(t!("design-describe-the-app-and-the-screens"))
                            .return_key(Some(KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter)));
                        let r = ui.add(te);
                        if r.has_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && !self.generation_prompt.trim().is_empty() {
                            generate = true;
                        }
                        let device = kit::segmented(ui, "design_home_device", &[(None, &t!("design-mobile")), (None, &t!("design-desktop"))], self.generation_desktop as usize);
                        self.generation_desktop = device == 1;
                        let enabled = self.ai_enabled();
                        ui.add_enabled_ui(enabled, |ui| {
                            let mode = self.generation_mode.min(1);
                            let picked = kit::segmented(ui, "design_home_mode", &[(None, &t!("design-explore-styles")), (None, &t!("design-instant-generation"))], mode);
                            if picked != mode {
                                self.generation_mode = picked;
                            }
                        });
                        let presets = crate::theme::presets();
                        kit::field_label(ui, &t!("design-starting-theme"));
                        kit::dropdown(ui, &presets[self.generation_theme].name, |ui| {
                            for (index, preset) in presets.iter().enumerate() {
                                ui.selectable_value(&mut self.generation_theme, index, &preset.name);
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            let paths = self.generation_attachments.clone();
                            for relative in paths {
                                if let Some(thumb) = self.thumb(ctx, &relative) {
                                    ui.image((thumb.id(), vec2(36.0, 36.0)));
                                }
                                let name = relative
                                    .file_name()
                                    .and_then(|name| name.to_str())
                                    .unwrap_or("image");
                                let x = crate::icons::lucide_char("x");
                                if kit::icon_button(ui, x, crate::ui_left::glyph_font(14.0), &t!("design-remove-name", name = name)).clicked() {
                                    self.generation_attachments.retain(|path| path != &relative);
                                }
                            }
                        });
                        ui.horizontal(|ui| {
                            let attach = ui
                                .add_enabled_ui(self.attach_rx.is_none(), |ui| {
                                    ui.allocate_ui(vec2(140.0, 34.0), |ui| kit::outline_button(ui, None, &t!("design-attach-image"))).inner
                                })
                                .inner;
                            if attach.clicked() {
                                self.choose_attachments();
                            }
                            self.agent_chip(ui);
                        });
                        ui.add_space(4.0);
                        generate |= ui
                            .add_enabled_ui(!self.generation_prompt.trim().is_empty(), |ui| kit::accent_button(ui, None, &t!("design-generate")))
                            .inner
                            .clicked();
                        ui.horizontal(|ui| {
                            let half = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
                            blank = ui.allocate_ui(vec2(half, 34.0), |ui| kit::outline_button(ui, None, &t!("design-start-with-a-blank-screen"))).inner.clicked();
                            import = ui.allocate_ui(vec2(half, 34.0), |ui| kit::outline_button(ui, None, &t!("design-import-design-ellipsis"))).inner.clicked();
                        });
                    });
                });
            });
        if generate {
            self.generate_app(ctx);
        }
        if blank {
            self.want.push(Action::NewBlankFrame);
        }
        if import {
            self.choose_legacy();
        }
    }
}
