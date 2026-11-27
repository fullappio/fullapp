use egui::{Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_theme::{color, Role};

pub fn popup(ctx: &egui::Context, id: Id, rect: Rect, content: impl FnOnce(&mut Ui, Rect)) -> bool {
    let mut inside = false;
    egui::Area::new(id).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.set_min_size(rect.size());
        ui.painter().rect(rect, 8, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormSwitchOff)), StrokeKind::Inside);
        ui.allocate_rect(rect, Sense::click());
        content(ui, rect);
    });
    inside |= ctx.input(|i| i.pointer.interact_pos()).is_some_and(|p| rect.contains(p));
    let clicked_elsewhere = ctx.input(|i| i.pointer.any_pressed()) && !inside;
    let escape = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    !(clicked_elsewhere || escape)
}

pub fn dim(ctx: &egui::Context, id: &str) -> bool { dim_alpha(ctx, id, 140) }

pub fn dim_alpha(ctx: &egui::Context, id: &str, alpha: u8) -> bool {
    let screen = ctx.content_rect();
    let mut clicked = false;
    egui::Area::new(Id::new(id)).order(egui::Order::Foreground).fixed_pos(screen.min).interactable(true).show(ctx, |ui| {
        clicked = ui.allocate_rect(screen, Sense::click()).clicked();
        ui.painter().rect_filled(screen, 0, Color32::from_black_alpha(alpha));
    });
    clicked
}
