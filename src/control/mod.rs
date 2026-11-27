mod button;
mod card;
mod color;
mod color_picker;
mod field;
mod font;
pub mod icon;
mod page;
mod popup;
mod select;
mod switch;
mod text;
mod toast;
mod tooltip;

pub use button::*;
pub use card::*;
pub use color::*;
pub use color_picker::*;
pub use field::*;
pub use font::*;
pub use page::*;
pub use popup::*;
pub use select::*;
pub use switch::*;
pub use text::*;
pub use toast::*;
pub use tooltip::*;

pub fn get<T: Clone + Default + Send + Sync + 'static>(ctx: &egui::Context, key: &str) -> T {
    ctx.data_mut(|d| d.get_temp::<T>(egui::Id::new(key)).unwrap_or_default())
}

pub fn set<T: Clone + Send + Sync + 'static>(ctx: &egui::Context, key: &str, value: T) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(key), value));
}
