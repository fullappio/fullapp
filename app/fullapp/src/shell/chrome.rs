use super::Modules;
use egui::{
    pos2, vec2, Align, Align2, Button, Color32, Context, CursorIcon, DragAndDrop, FontId, Key,
    KeyboardShortcut, Layout, Modifiers, Rect, RichText, Sense, Stroke, Ui, UiBuilder,
};
use fullapp_i18n::t;
use fullapp_module::{ModuleId, ModuleInfo, Request, Shell};
use fullapp_theme::{color, Role};
use fullapp_ui::chrome::{CONTROL_RADIUS, TITLE_TEXT_SIZE};

pub(super) const OVERFLOW_ICON: &str = "\u{f1ea}";
const STUDIO_TRANSITION: f32 = 0.18;
const MENU_WIDTH: f32 = 240.0;
const MENU_ROW_HEIGHT: f32 = 38.0;
pub(super) const MENU_TEXT_SIZE: f32 = 12.0;
const MENU_ICON_SIZE: f32 = 15.0;

pub(crate) fn studio_name(id: ModuleId) -> String {
    match id {
        ModuleId::Build => t!("studio-build"),
        ModuleId::Design => t!("studio-design"),
        ModuleId::Screen => t!("studio-screen"),
    }
}

fn studio_role(id: ModuleId) -> Role {
    match id {
        ModuleId::Build => Role::StudioBuild,
        ModuleId::Design => Role::StudioDesign,
        ModuleId::Screen => Role::StudioScreen,
    }
}

pub(crate) fn preferences_shortcut() -> KeyboardShortcut {
    KeyboardShortcut::new(Modifiers::COMMAND, Key::Comma)
}

fn menu_style(light: bool) -> egui::style::StyleModifier {
    egui::style::StyleModifier::new(move |style| {
        if light {
            style.visuals = fullapp_ui::visuals(true);
        }
        egui::containers::menu::menu_style(style);
    })
}

impl Modules {
    pub(crate) fn shortcuts(&self, ctx: &Context, shell: &mut Shell) {
        ctx.input_mut(|input| {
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

    pub(crate) fn selector(&mut self, ui: &mut Ui, shell: &mut Shell) -> bool {
        let ctx = ui.ctx().clone();
        fullapp_theme::themed(&ctx, || self.paint_selector(ui, shell))
    }

    fn paint_selector(&mut self, ui: &mut Ui, shell: &mut Shell) -> bool {
        let ctx = ui.ctx().clone();
        let light = shell.light();
        if light && self.active == ModuleId::Build {
            ui.style_mut().visuals = fullapp_ui::visuals(true);
        }
        ui.add_space(8.0 + fullapp_platform::native_window::title_bar_inset(ui.ctx()));
        home(ui, shell);

        let width = ui.available_width();
        let with_labels = width >= 570.0;
        let with_pills = width >= 260.0 && self.slots.iter().any(|slot| slot.visible);
        let (text, raised, accent_text) = (color(ui, Role::Text), color(ui, Role::SurfaceRaised), color(ui, Role::AccentText));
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
                    let name = studio_name(info.id);
                    let selected = self.active == info.id;
                    let emphasis = ui.ctx().animate_bool_with_time(
                        indicator_id.with(info.label),
                        selected,
                        STUDIO_TRANSITION,
                    );
                    let foreground = fullapp_build::render::lerp_color(text, accent_text, emphasis);
                    let icon = studio_icon(info, 16.0, foreground);
                    let button = if with_labels {
                        Button::new((icon, RichText::new(name.as_str()).color(foreground).size(TITLE_TEXT_SIZE)))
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
                            egui::Shape::rect_filled(rect, CONTROL_RADIUS, color(ui, studio_role(info.id))),
                        );
                    }
                    let tip = format!("{} ({})", name, ui.ctx().format_shortcut(&shortcut(info)));
                    response.widget_info(|| {
                        egui::WidgetInfo::selected(egui::WidgetType::Button, true, selected, name.as_str())
                    });
                    if fullapp_theme::plain(&ctx, || response.on_hover_text(tip)).clicked() {
                        shell.request(Request::Activate(info.id));
                    }
                }
                ui.painter().set(
                    backdrop,
                    egui::Shape::rect_filled(bounds.expand2(vec2(3.0, 1.0)), CONTROL_RADIUS + 2, raised),
                );
            });
        }

        let active = self
            .slots
            .iter()
            .find(|slot| slot.registration.info.id == self.active);
        let overflow_color = active
            .filter(|slot| !with_pills || !slot.visible)
            .map_or(text, |slot| color(ui, studio_role(slot.registration.info.id)));
        let overflow_icon = RichText::new(OVERFLOW_ICON)
            .font(fullapp_build::render::nav_icons::font(19.0))
            .color(overflow_color);
        let overflow_button = Button::new(overflow_icon)
            .frame(false)
            .min_size(vec2(30.0, 26.0));
        let mut dropped = None;
        let mut preferences = false;
        let (menu, _) = egui::containers::menu::MenuButton::from_button(overflow_button)
            .config(
                egui::containers::menu::MenuConfig::new()
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                    .style(menu_style(light && self.active == ModuleId::Build)),
            )
            .ui(ui, |ui| {
                ui.set_min_width(MENU_WIDTH);
                let (text, raised, accent, accent_hover, accent_text, muted) = (
                    color(ui, Role::Text),
                    color(ui, Role::SurfaceRaised),
                    color(ui, Role::Accent),
                    color(ui, Role::AccentHover),
                    color(ui, Role::AccentText),
                    color(ui, Role::TextMuted),
                );
                for (index, slot) in self.slots.iter_mut().enumerate() {
                    let info = slot.registration.info;
                    let name = studio_name(info.id);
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
                    let foreground = if selected { accent_text } else { text };
                    if selected || row.contains_pointer() || pick.has_focus() {
                        let fill = if selected { color(ui, studio_role(info.id)) } else { raised };
                        ui.painter().rect_filled(rect, CONTROL_RADIUS, fill);
                    }
                    ui.painter().text(
                        pos2(rect.left() + 21.0, rect.center().y),
                        Align2::CENTER_CENTER,
                        fullapp_build::render::nav_icons::glyph(info.icon),
                        fullapp_build::render::nav_icons::font(MENU_ICON_SIZE),
                        foreground,
                    );
                    ui.painter().text(
                        pos2(rect.left() + 40.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        name.as_str(),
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
                    let on_color = if selected { color(ui, Role::StudioSwitchOn) } else { accent };
                    let switch = fullapp_ui::toggle_with_color(&mut controls, &mut slot.visible, on_color);
                    let label = t!("shell-show-in-title-bar", studio = name.as_str());
                    switch.widget_info(|| {
                        egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, slot.visible, &label)
                    });
                    let _ = fullapp_theme::plain(&ctx, || switch.on_hover_text(label));

                    pick.widget_info(|| {
                        egui::WidgetInfo::selected(egui::WidgetType::Button, true, selected, name.as_str())
                    });
                    if pick.clicked() {
                        shell.request(Request::Activate(info.id));
                        ui.close();
                    }
                    pick.dnd_set_drag_payload(info.id);
                    if DragAndDrop::payload::<ModuleId>(ui.ctx()).is_some() {
                        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
                    } else {
                        let drag = t!("shell-drag-to-reorder");
                        let _ = fullapp_theme::plain(&ctx, || pick.on_hover_cursor(CursorIcon::Grab).on_hover_text(drag));
                    }
                    if let Some(dragged) = row
                        .dnd_hover_payload::<ModuleId>()
                        .filter(|id| **id != info.id)
                    {
                        let after = ui
                            .input(|input| input.pointer.interact_pos())
                            .is_some_and(|pos| pos.y > rect.center().y);
                        let y = if after { rect.bottom() } else { rect.top() };
                        ui.painter().hline(rect.left()..=rect.right(), y, Stroke::new(2.0, accent_hover));
                        if row.dnd_release_payload::<ModuleId>().is_some() {
                            dropped = Some((*dragged, index + usize::from(after)));
                        }
                    }
                }
                let (rect, row) = ui.allocate_exact_size(vec2(MENU_WIDTH, MENU_ROW_HEIGHT), Sense::click());
                if row.hovered() {
                    ui.painter().rect_filled(rect, CONTROL_RADIUS, raised);
                }
                let label = t!("shell-preferences");
                ui.painter().text(
                    pos2(rect.left() + 21.0, rect.center().y),
                    Align2::CENTER_CENTER,
                    fullapp_ui::control::icon::SETTINGS.to_string(),
                    fullapp_ui::lucide(MENU_ICON_SIZE),
                    text,
                );
                ui.painter().text(pos2(rect.left() + 40.0, rect.center().y), Align2::LEFT_CENTER, label.as_str(), FontId::proportional(MENU_TEXT_SIZE), text);
                ui.painter().text(
                    pos2(rect.right() - 12.0, rect.center().y),
                    Align2::RIGHT_CENTER,
                    ui.ctx().format_shortcut(&preferences_shortcut()),
                    FontId::proportional(MENU_TEXT_SIZE),
                    muted,
                );
                row.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &label));
                if row.clicked() {
                    preferences = true;
                    ui.close();
                }
            });
        if let Some((source, insertion)) = dropped {
            self.reorder(source, insertion);
            ui.ctx().request_repaint();
        }
        let modules = t!("shell-modules");
        menu.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &modules));
        let _ = fullapp_theme::plain(&ctx, || menu.on_hover_text(modules));
        ui.add_space(8.0);
        preferences
    }
}

fn home(ui: &mut Ui, shell: &mut Shell) {
    let (rect, response) = ui.allocate_exact_size(vec2(23.0, 23.0), Sense::click());
    let back = t!("shell-back-to-dashboard");
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &back));
    let (mark, dot) = if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        (color(ui, Role::BrandMarkHover), color(ui, Role::BrandMarkHover))
    } else {
        (color(ui, Role::AccentHover), color(ui, Role::BrandMarkDot))
    };
    fullapp_build::brand::paint_mark(ui.painter(), rect.shrink(2.0), mark, dot);
    let ctx = ui.ctx().clone();
    if fullapp_theme::plain(&ctx, || response.on_hover_text(back)).clicked() {
        shell.request(Request::Dashboard);
    }
}

fn studio_icon(info: &ModuleInfo, size: f32, foreground: Color32) -> RichText {
    RichText::new(fullapp_build::render::nav_icons::glyph(info.icon).to_string())
        .font(fullapp_build::render::nav_icons::font(size))
        .color(foreground)
}

fn shortcut(info: &ModuleInfo) -> KeyboardShortcut {
    KeyboardShortcut::new(Modifiers::COMMAND, info.shortcut)
}
