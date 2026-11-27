use crate::{color, Role, Surface};
use egui::Color32;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Paint {
    Role(Role),
    Faded(Role, f32),
    Fixed(Color32),
}

impl Paint {
    pub const TRANSPARENT: Paint = Paint::Fixed(Color32::TRANSPARENT);

    pub fn on(self, surface: &(impl Surface + ?Sized)) -> Color32 {
        match self {
            Paint::Role(role) => color(surface, role),
            Paint::Faded(role, factor) => color(surface, role).gamma_multiply(factor),
            Paint::Fixed(fixed) => fixed,
        }
    }
}

impl From<Role> for Paint {
    fn from(role: Role) -> Self {
        Paint::Role(role)
    }
}

impl From<Color32> for Paint {
    fn from(fixed: Color32) -> Self {
        Paint::Fixed(fixed)
    }
}
