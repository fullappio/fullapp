use egui::{FontFamily, FontId};

pub const BODY: f32 = 12.0;
pub const NOTE: f32 = 11.0;
pub const SUBTITLE: f32 = 12.0;
pub const SECTION: f32 = 12.5;
pub const TITLE: f32 = 15.0;
pub const TIP: f32 = 11.0;

pub fn regular(size: f32) -> FontId { FontId::proportional(size) }
pub fn semibold(size: f32) -> FontId { FontId::new(size, FontFamily::Name("storyboard-bold".into())) }
pub fn bold(size: f32) -> FontId { FontId::new(size, crate::bold_family()) }
pub fn lucide(size: f32) -> FontId { FontId::new(size, FontFamily::Name("widget-lucide".into())) }
pub fn lucide_light(size: f32) -> FontId { FontId::new(size, FontFamily::Name("lucide-light".into())) }
