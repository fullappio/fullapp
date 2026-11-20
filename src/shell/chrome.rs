use super::Modules;
use crate::app::{lucide, ACCENT_HI, BG, MUTED, PANEL2, TEXT};
use egui::{
    vec2, Align, Button, Color32, Context, Key, KeyboardShortcut, Modifiers, RichText, Sense, Ui,
};
use fullapp_kit::{ModuleInfo, Request, Shell};

pub(super) const OVERFLOW_ICON: &str = "\u{e5d4}";
const STUDIO_TRANSITION: f32 = 0.18;

pub(crate) fn title_bar(ctx: &Context, light: bool, show: impl FnOnce(&mut Ui)) {
    egui::TopBottomPanel::top("top")
        .exact_height(45.0)
        .show_separator_line(false)
        .frame(
            egui::Frame::new()
                .fill(chrome_color(BG, light))
                .inner_margin(egui::Margin {
                    left: 0,
                    right: 0,
                    top: 2,
                    bottom: 0,
                }),
        )
        .show(ctx, |ui| {
            if light {
                ui.style_mut().visuals = egui::Visuals::light();
            }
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

fn chrome_color(color: Color32, light: bool) -> Color32 {
    if light {
        crate::light_editor::recolour(color)
    } else {
        color
    }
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
        let with_pills = width >= 260.0 && self.slots.iter().any(|slot| slot.visible);
        let light = shell.light() && self.active != fullapp_kit::ModuleId::Build;
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.add_space(6.0);
        if with_pills {
            egui::Frame::new()
                .fill(chrome_color(PANEL2, light))
                .corner_radius(16)
                .inner_margin(egui::Margin::same(2))
                .show(ui, |ui| {
                    let visible = self.slots.each_ref().map(|slot| slot.visible);
                    let indicator_id = ui.id().with(("studio_indicator", with_labels, visible));
                    let indicator = ui.painter().add(egui::Shape::Noop);
                    for slot in self.slots.iter().filter(|slot| slot.visible) {
                        let info = slot.registration.info;
                        let selected = self.active == info.id;
                        let ink = Color32::from_rgb(21, 24, 32);
                        let emphasis = ui.ctx().animate_bool_with_time(
                            indicator_id.with(info.label),
                            selected,
                            STUDIO_TRANSITION,
                        );
                        let blend = |color| crate::render::lerp_color(color, ink, emphasis);
                        let icon = lucide(info.icon, 15.0).color(blend(info.accent));
                        let button = if with_labels {
                            Button::new((
                                icon,
                                RichText::new(info.label)
                                    .color(blend(chrome_color(TEXT, light)))
                                    .size(12.0),
                            ))
                        } else {
                            Button::new(icon)
                        };
                        let response = ui.add(
                            button
                                .min_size(vec2(30.0, 26.0))
                                .corner_radius(13)
                                .frame_when_inactive(false)
                                .fill(Color32::TRANSPARENT)
                                .selected(selected),
                        );
                        if selected {
                            let animate = |key, value| {
                                ui.ctx().animate_value_with_time(
                                    indicator_id.with(key),
                                    value,
                                    STUDIO_TRANSITION,
                                )
                            };
                            let rect = egui::Rect::from_x_y_ranges(
                                animate("left", response.rect.left())
                                    ..=animate("right", response.rect.right()),
                                response.rect.y_range(),
                            );
                            let accent = Color32::from_rgb(
                                animate("red", f32::from(info.accent.r())).round() as u8,
                                animate("green", f32::from(info.accent.g())).round() as u8,
                                animate("blue", f32::from(info.accent.b())).round() as u8,
                            );
                            ui.painter()
                                .set(indicator, egui::Shape::rect_filled(rect, 13, accent));
                        }
                        let tip = format!(
                            "{} ({})",
                            info.label,
                            ui.ctx().format_shortcut(&shortcut(info))
                        );
                        response.widget_info(|| {
                            egui::WidgetInfo::selected(
                                egui::WidgetType::Button,
                                true,
                                selected,
                                info.label,
                            )
                        });
                        if response.on_hover_text(tip).clicked() {
                            shell.request(Request::Activate(info.id));
                        }
                    }
                });
        }

        let active = self
            .slots
            .iter()
            .find(|slot| slot.registration.info.id == self.active);
        let overflow_color = active
            .filter(|slot| !with_pills || !slot.visible)
            .map_or(chrome_color(TEXT, light), |slot| {
                slot.registration.info.accent
            });
        let overflow_icon = RichText::new(OVERFLOW_ICON)
            .font(egui::FontId::new(
                19.0,
                egui::FontFamily::Name("material".into()),
            ))
            .color(overflow_color);
        let (menu, _) = egui::containers::menu::MenuButton::new(overflow_icon)
            .config(
                egui::containers::menu::MenuConfig::new()
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside),
            )
            .ui(ui, |ui| {
                ui.set_min_width(235.0);
                let mut group = "";
                for slot in &mut self.slots {
                    let info = slot.registration.info;
                    if info.group != group {
                        if !group.is_empty() {
                            ui.separator();
                        }
                        group = info.group;
                        ui.label(
                            RichText::new(group)
                                .size(11.0)
                                .color(chrome_color(MUTED, light)),
                        );
                    }
                    let response = ui
                        .allocate_ui_with_layout(
                            vec2(235.0, 26.0),
                            egui::Layout::right_to_left(Align::Center),
                            |ui| {
                                let label = format!("Show {} in title bar", info.label);
                                let switch = ui
                                    .push_id(("studio_visibility", info.label), |ui| {
                                        crate::right::toggle(ui, &mut slot.visible)
                                    })
                                    .inner;
                                switch.widget_info(|| {
                                    egui::WidgetInfo::selected(
                                        egui::WidgetType::Checkbox,
                                        true,
                                        slot.visible,
                                        &label,
                                    )
                                });
                                switch.on_hover_text(label);

                                ui.add_sized(
                                    [ui.available_width(), 26.0],
                                    Button::new((
                                        lucide(info.icon, 14.0).color(info.accent),
                                        info.label,
                                    ))
                                    .selected(self.active == info.id)
                                    .shortcut_text(ui.ctx().format_shortcut(&shortcut(info))),
                                )
                            },
                        )
                        .inner;
                    if response.clicked() {
                        shell.request(Request::Activate(info.id));
                        ui.close();
                    }
                }
                ui.separator();
                if ui.button("Agents and API keys…").clicked() {
                    shell.request(Request::Preferences(self.active));
                    ui.close();
                }
                if ui
                    .button(if shell.light() {
                        "Dark Mode"
                    } else {
                        "Light Mode"
                    })
                    .clicked()
                {
                    shell.request(Request::ToggleAppearance);
                    ui.close();
                }
            });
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
