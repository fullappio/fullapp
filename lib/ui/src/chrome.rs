use egui::{vec2, Color32, Rect, Stroke, StrokeKind, Ui};
use fullapp_theme::Role;

pub const CONTROL_RADIUS: u8 = 6;
pub const PANEL_RADIUS: u8 = 12;
pub const TITLE_TEXT_SIZE: f32 = 12.0;

pub fn side_card(ui: &Ui, light: bool) -> Rect {
    let theme = fullapp_theme::of(!light);
    let area = ui.max_rect();
    let card = Rect::from_min_max(area.min + vec2(8.0, 1.0), area.max - vec2(8.0, 6.0));
    ui.painter().rect(
        card,
        PANEL_RADIUS,
        theme.get(Role::SurfacePanel),
        Stroke::new(1.0, theme.get(Role::Line)),
        StrokeKind::Inside,
    );
    card.shrink(1.0)
}

pub fn title_bar(ctx: &egui::Context, fill: Color32, light: bool, show: impl FnOnce(&mut Ui)) {
    egui::TopBottomPanel::top("top")
        .exact_height(38.0)
        .show_separator_line(false)
        .frame(egui::Frame::new().fill(fill).inner_margin(egui::Margin::ZERO))
        .show(ctx, |ui| {
            if light {
                ui.style_mut().visuals = egui::Visuals::light();
                ui.visuals_mut().selection.bg_fill = fullapp_theme::light().get(Role::Accent);
            }
            for style in [egui::TextStyle::Body, egui::TextStyle::Button] {
                ui.style_mut()
                    .text_styles
                    .insert(style, egui::FontId::proportional(TITLE_TEXT_SIZE));
            }
            let rect = ui.max_rect();
            let title = ui.interact(
                rect,
                ui.id().with("title_bar_drag"),
                egui::Sense::click_and_drag(),
            );
            if title.double_clicked() {
                fullapp_platform::native_window::title_double_click(ui.ctx());
            } else if title.drag_started() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            show(ui);
            let line = fullapp_theme::of(!light).get(Role::Line);
            ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, line));
        });
}

fn studio_visuals_key() -> egui::Id {
    egui::Id::new("fullapp_build_visuals")
}

pub fn studio_dark_visuals(ctx: &egui::Context) -> egui::Visuals {
    let current = ctx.style_of(egui::Theme::Dark).visuals.clone();
    if current.dark_mode {
        return current;
    }
    ctx.data(|d| d.get_temp::<egui::Visuals>(studio_visuals_key())).unwrap_or_else(|| crate::visuals(false))
}

pub fn studio_light_visuals(_: &egui::Visuals) -> egui::Visuals {
    crate::visuals(true)
}

pub fn sync_studio_visuals(ctx: &egui::Context, light: Option<fn(&egui::Visuals) -> egui::Visuals>) {
    let current = ctx.style_of(egui::Theme::Dark).visuals.clone();
    match light {
        Some(lighten) => {
            if current.dark_mode {
                ctx.data_mut(|d| d.insert_temp(studio_visuals_key(), current.clone()));
            }
            let next = lighten(&studio_dark_visuals(ctx));
            if next != current {
                ctx.set_visuals_of(egui::Theme::Dark, next);
            }
        }
        None if !current.dark_mode => {
            if let Some(build) = ctx.data(|d| d.get_temp::<egui::Visuals>(studio_visuals_key())) {
                ctx.set_visuals_of(egui::Theme::Dark, build);
            }
        }
        None => {}
    }
}

pub fn toolbar_row(ui: &mut Ui, rect: Rect, right: bool, id: &'static str) -> Ui {
    let layout = if right {
        egui::Layout::right_to_left(egui::Align::Center)
    } else {
        egui::Layout::left_to_right(egui::Align::Center)
    };
    let mut row = ui.new_child(
        egui::UiBuilder::new()
            .id(("fullapp_title_bar", id))
            .max_rect(rect)
            .layout(layout),
    );
    row.set_clip_rect(rect.intersect(ui.clip_rect()));
    row
}
