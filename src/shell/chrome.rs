use super::Modules;
use crate::app::{lucide, ACCENT_HI, BG, BORDER, MUTED, PANEL2, TEXT};
use egui::{
    vec2, Align, Button, Color32, Context, Key, KeyboardShortcut, Modifiers, RichText, Sense,
    Stroke, Ui,
};
use fullapp_kit::{ModuleInfo, Request, Shell};

pub(super) const OVERFLOW_ICON: &str = "\u{e5d4}";

pub(crate) fn title_bar(ctx: &Context, show: impl FnOnce(&mut Ui)) {
    egui::TopBottomPanel::top("top")
        .exact_height(45.0)
        .show_separator_line(false)
        .frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin {
            left: 0,
            right: 0,
            top: 2,
            bottom: 0,
        }))
        .show(ctx, |ui| {
            let title = ui.interact(
                ui.max_rect(),
                ui.id().with("title_bar_drag"),
                Sense::click_and_drag(),
            );
            if title.double_clicked() {
                crate::native_window::title_double_click(ui.ctx());
            } else if title.drag_started() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            show(ui);
        });
}

impl Modules {
    pub(crate) fn shortcuts(&self, ctx: &Context, shell: &mut Shell) {
        ctx.input_mut(|input| {
            // Build reserves Tab+1/2/3 for its own rail.
            if input.key_down(Key::Tab) {
                return;
            }
            for slot in &self.slots {
                let info = slot.registration.info;
                if input.consume_shortcut(&shortcut(info)) {
                    shell.request(Request::Activate(info.id));
                }
            }
        });
    }

    pub(crate) fn selector(&mut self, ui: &mut Ui, shell: &mut Shell) {
        ui.add_space(8.0 + crate::native_window::title_bar_inset(ui.ctx()));
        home(ui, shell);

        let width = ui.available_width();
        let with_labels = width >= 570.0;
        let with_pills = width >= 260.0;
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.add_space(6.0);
        for slot in &self.slots {
            if !slot.visible || !with_pills {
                continue;
            }
            let info = slot.registration.info;
            let selected = self.active == info.id;
            let icon = lucide(info.icon, 15.0).color(info.accent);
            let button = if with_labels {
                Button::new((
                    icon,
                    RichText::new(info.label)
                        .color(if selected { TEXT } else { MUTED })
                        .size(12.0),
                ))
            } else {
                Button::new(icon)
            };
            let response = ui.add(
                button
                    .min_size(vec2(30.0, 28.0))
                    .corner_radius(14)
                    .fill(if selected { PANEL2 } else { BG })
                    .stroke(Stroke::new(
                        1.0,
                        if selected {
                            info.accent.gamma_multiply(0.65)
                        } else {
                            BORDER
                        },
                    ))
                    .selected(selected),
            );
            let tip = format!(
                "{} ({})",
                info.label,
                ui.ctx().format_shortcut(&shortcut(info))
            );
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::WidgetType::Button, true, selected, info.label)
            });
            if response.on_hover_text(tip).clicked() {
                shell.request(Request::Activate(info.id));
            }
        }

        let active = self
            .slots
            .iter()
            .find(|slot| slot.registration.info.id == self.active);
        let overflow_color = active
            .filter(|slot| !with_pills || !slot.visible)
            .map_or(TEXT, |slot| slot.registration.info.accent);
        let overflow_icon = RichText::new(OVERFLOW_ICON)
            .font(egui::FontId::new(
                19.0,
                egui::FontFamily::Name("material".into()),
            ))
            .color(overflow_color);
        let menu = ui
            .menu_button(overflow_icon, |ui| {
                ui.set_min_width(180.0);
                let mut group = "";
                for slot in &self.slots {
                    let info = slot.registration.info;
                    if info.group != group {
                        if !group.is_empty() {
                            ui.separator();
                        }
                        group = info.group;
                        ui.label(RichText::new(group).size(11.0).color(MUTED));
                    }
                    let response = ui.add(
                        Button::new((lucide(info.icon, 14.0).color(info.accent), info.label))
                            .selected(self.active == info.id)
                            .shortcut_text(ui.ctx().format_shortcut(&shortcut(info))),
                    );
                    if response.clicked() {
                        shell.request(Request::Activate(info.id));
                        ui.close();
                    }
                }
                ui.separator();
                ui.label(RichText::new("Show in title bar").size(11.0).color(MUTED));
                for slot in &mut self.slots {
                    ui.checkbox(&mut slot.visible, slot.registration.info.label);
                }
            })
            .response;
        menu.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Modules"));
        menu.on_hover_text("Modules");
        ui.add_space(8.0);
    }
}

fn home(ui: &mut Ui, shell: &mut Shell) {
    let (rect, response) = ui.allocate_exact_size(vec2(23.0, 23.0), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Back to Dashboard")
    });
    let (color, accent) = if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        (Color32::WHITE, Color32::WHITE)
    } else {
        (ACCENT_HI, Color32::from_rgb(0x67, 0xe8, 0xf9))
    };
    crate::brand::paint_mark(ui.painter(), rect.shrink(2.0), color, accent);
    if response.on_hover_text("Back to Dashboard").clicked() {
        shell.request(Request::Dashboard);
    }
}

fn shortcut(info: &ModuleInfo) -> KeyboardShortcut {
    KeyboardShortcut::new(Modifiers::COMMAND, info.shortcut)
}

/// A bounded row lets the right-aligned Build tools claim their space first.
pub(crate) fn toolbar_row(ui: &mut Ui, rect: egui::Rect, right: bool, id: &'static str) -> Ui {
    let layout = if right {
        egui::Layout::right_to_left(Align::Center)
    } else {
        egui::Layout::left_to_right(Align::Center)
    };
    let mut row = ui.new_child(
        egui::UiBuilder::new()
            // The navigation keeps its widget IDs when Build adds or removes the right row.
            .id(("fullapp_title_bar", id))
            .max_rect(rect)
            .layout(layout),
    );
    row.set_clip_rect(rect.intersect(ui.clip_rect()));
    row
}
