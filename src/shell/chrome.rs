use super::Modules;
use crate::app::{ACCENT, ACCENT_HI, BG, PANEL2, TEXT};
use egui::{
    pos2, vec2, Align, Align2, Button, Color32, Context, CursorIcon, DragAndDrop, FontId, Key,
    KeyboardShortcut, Layout, Modifiers, Rect, RichText, Sense, Stroke, Ui, UiBuilder,
};
use fullapp_kit::chrome::{CONTROL_RADIUS, TITLE_TEXT_SIZE};
use fullapp_kit::{ModuleId, ModuleInfo, Request, Shell};

pub(super) const OVERFLOW_ICON: &str = "\u{f1ea}";
const STUDIO_TRANSITION: f32 = 0.18;
const MENU_WIDTH: f32 = 240.0;
const MENU_ROW_HEIGHT: f32 = 38.0;
pub(super) const MENU_TEXT_SIZE: f32 = 12.0;
const MENU_ICON_SIZE: f32 = 15.0;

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
                ui.visuals_mut().selection.bg_fill = ACCENT;
            }
            for style in [egui::TextStyle::Body, egui::TextStyle::Button] {
                ui.style_mut()
                    .text_styles
                    .insert(style, FontId::proportional(TITLE_TEXT_SIZE));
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

/// Menus, tooltips and windows take the context's visuals, not a panel's: while a light studio is
/// open the context takes the kit's light visuals, and gets Build's back afterwards.
pub(crate) fn sync_studio_visuals(ctx: &Context, light: bool) {
    let key = egui::Id::new("fullapp_build_visuals");
    let current = ctx.style_of(egui::Theme::Dark).visuals.clone();
    if current.dark_mode != light {
        return;
    }
    if light {
        ctx.data_mut(|d| d.insert_temp(key, current));
        ctx.set_visuals_of(egui::Theme::Dark, fullapp_kit::ui::visuals(true));
    } else if let Some(build) = ctx.data(|d| d.get_temp::<egui::Visuals>(key)) {
        ctx.set_visuals_of(egui::Theme::Dark, build);
    }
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
        let light = shell.light() && self.active != ModuleId::Build;
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.add_space(4.0);
        if with_pills {
            ui.push_id("studio_tabs", |ui| {
                let visible = self.slots.each_ref().map(|slot| slot.visible);
                let indicator_id = ui.id().with(("studio_indicator", with_labels, visible));
                let backdrop = ui.painter().add(egui::Shape::Noop);
                let indicator = ui.painter().add(egui::Shape::Noop);
                let mut bounds = egui::Rect::NOTHING;
                for slot in self.slots.iter().filter(|slot| slot.visible) {
                    let info = slot.registration.info;
                    let selected = self.active == info.id;
                    let emphasis = ui.ctx().animate_bool_with_time(
                        indicator_id.with(info.label),
                        selected,
                        STUDIO_TRANSITION,
                    );
                    let foreground = crate::render::lerp_color(
                        chrome_color(TEXT, light),
                        Color32::WHITE,
                        emphasis,
                    );
                    let icon = studio_icon(info, 16.0, foreground);
                    let button = if with_labels {
                        Button::new((icon, RichText::new(info.label).color(foreground).size(TITLE_TEXT_SIZE)))
                    } else {
                        Button::new(icon)
                    };
                    let response = ui.add(
                        button
                            .min_size(vec2(if with_labels { 82.0 } else { 30.0 }, 26.0))
                            .corner_radius(CONTROL_RADIUS)
                            .frame_when_inactive(false)
                            .fill(Color32::TRANSPARENT)
                            .selected(selected),
                    );
                    bounds = bounds.union(response.rect);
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
                        ui.painter().set(
                            indicator,
                            egui::Shape::rect_filled(rect, CONTROL_RADIUS, ACCENT),
                        );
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
                ui.painter().set(
                    backdrop,
                    egui::Shape::rect_filled(
                        bounds.expand2(vec2(3.0, 1.0)),
                        CONTROL_RADIUS + 2,
                        chrome_color(PANEL2, light),
                    ),
                );
            });
        }

        let active = self
            .slots
            .iter()
            .find(|slot| slot.registration.info.id == self.active);
        let overflow_color = active
            .filter(|slot| !with_pills || !slot.visible)
            .map_or(chrome_color(TEXT, light), |_| ACCENT);
        let overflow_icon = RichText::new(OVERFLOW_ICON)
            .font(crate::nav_icons::font(19.0))
            .color(overflow_color);
        let overflow_button = Button::new(overflow_icon)
            .frame(false)
            .min_size(vec2(30.0, 26.0));
        let mut dropped = None;
        let (menu, _) = egui::containers::menu::MenuButton::from_button(overflow_button)
            .config(
                egui::containers::menu::MenuConfig::new()
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside),
            )
            .ui(ui, |ui| {
                ui.set_min_width(MENU_WIDTH);
                for (index, slot) in self.slots.iter_mut().enumerate() {
                    let info = slot.registration.info;
                    let (rect, row) =
                        ui.allocate_exact_size(vec2(MENU_WIDTH, MENU_ROW_HEIGHT), Sense::hover());
                    let pick_rect =
                        Rect::from_min_max(rect.min, pos2(rect.right() - 52.0, rect.bottom()));
                    let pick = ui.interact(
                        pick_rect,
                        ui.id().with(("studio_pick", info.label)),
                        Sense::click_and_drag(),
                    );
                    let selected = self.active == info.id;
                    let foreground = if selected {
                        Color32::WHITE
                    } else {
                        chrome_color(TEXT, light)
                    };
                    if selected || row.contains_pointer() || pick.has_focus() {
                        let color = if selected {
                            ACCENT
                        } else {
                            chrome_color(PANEL2, light)
                        };
                        ui.painter().rect_filled(rect, CONTROL_RADIUS, color);
                    }
                    ui.painter().text(
                        pos2(rect.left() + 21.0, rect.center().y),
                        Align2::CENTER_CENTER,
                        crate::nav_icons::glyph(info.icon),
                        crate::nav_icons::font(MENU_ICON_SIZE),
                        foreground,
                    );
                    ui.painter().text(
                        pos2(rect.left() + 40.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        info.label,
                        FontId::proportional(MENU_TEXT_SIZE),
                        foreground,
                    );

                    let switch_rect = Rect::from_min_max(
                        pos2(pick_rect.right(), rect.top()),
                        rect.right_bottom() - vec2(10.0, 0.0),
                    );
                    let mut controls = ui.new_child(
                        UiBuilder::new()
                            .id_salt(("studio_visibility", info.label))
                            .max_rect(switch_rect)
                            .layout(Layout::right_to_left(Align::Center)),
                    );
                    let on_color = if selected {
                        Color32::from_rgb(0x85, 0x75, 0xFF)
                    } else {
                        ACCENT
                    };
                    let switch =
                        crate::right::toggle_with_color(&mut controls, &mut slot.visible, on_color);
                    let label = format!("Show {} in title bar", info.label);
                    switch.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::WidgetType::Checkbox,
                            true,
                            slot.visible,
                            &label,
                        )
                    });
                    switch.on_hover_text(label);

                    pick.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::WidgetType::Button,
                            true,
                            selected,
                            info.label,
                        )
                    });
                    if pick.clicked() {
                        shell.request(Request::Activate(info.id));
                        ui.close();
                    }
                    pick.dnd_set_drag_payload(info.id);
                    if DragAndDrop::payload::<ModuleId>(ui.ctx()).is_some() {
                        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
                    } else {
                        pick.on_hover_cursor(CursorIcon::Grab)
                            .on_hover_text("Drag to reorder");
                    }
                    if let Some(dragged) = row
                        .dnd_hover_payload::<ModuleId>()
                        .filter(|id| **id != info.id)
                    {
                        let after = ui
                            .input(|input| input.pointer.interact_pos())
                            .is_some_and(|pos| pos.y > rect.center().y);
                        let y = if after { rect.bottom() } else { rect.top() };
                        ui.painter().hline(
                            rect.left()..=rect.right(),
                            y,
                            Stroke::new(2.0, ACCENT_HI),
                        );
                        if row.dnd_release_payload::<ModuleId>().is_some() {
                            dropped = Some((*dragged, index + usize::from(after)));
                        }
                    }
                }
            });
        if let Some((source, insertion)) = dropped {
            self.reorder(source, insertion);
            ui.ctx().request_repaint();
        }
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

fn studio_icon(info: &ModuleInfo, size: f32, foreground: Color32) -> RichText {
    RichText::new(crate::nav_icons::glyph(info.icon).to_string())
        .font(crate::nav_icons::font(size))
        .color(foreground)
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
