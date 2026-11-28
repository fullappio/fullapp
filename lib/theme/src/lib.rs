mod appearance;
mod exempt;
pub mod guard;
pub mod legacy;
mod paint;
mod recolour;
mod role;
mod theme;

pub use appearance::Appearance;
pub use exempt::{exempt, exempt_of_last_pass, plain, themed, themed_on, Exempt, Span};
pub use paint::Paint;
pub use recolour::recolour;
pub use role::Role;
pub use theme::{dark, light, of, Theme};

use egui::Color32;

pub trait Surface {
    fn dark_mode(&self) -> bool;
}

impl Surface for egui::Ui {
    fn dark_mode(&self) -> bool {
        self.visuals().dark_mode
    }
}

impl Surface for egui::Context {
    fn dark_mode(&self) -> bool {
        self.style().visuals.dark_mode
    }
}

impl Surface for egui::Style {
    fn dark_mode(&self) -> bool {
        self.visuals.dark_mode
    }
}

impl Surface for egui::Visuals {
    fn dark_mode(&self) -> bool {
        self.dark_mode
    }
}

impl Surface for bool {
    fn dark_mode(&self) -> bool {
        *self
    }
}

pub fn color(on: &(impl Surface + ?Sized), role: Role) -> Color32 {
    of(on.dark_mode()).get(role)
}

pub fn colors<const N: usize>(on: &(impl Surface + ?Sized), roles: [Role; N]) -> [Color32; N] {
    let theme = of(on.dark_mode());
    roles.map(|role| theme.get(role))
}

#[cfg(test)]
mod tests;
