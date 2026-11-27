//! Widget icons read from FlutterFlow Studio 7.2.41, with explicit font families.
//! The byte-matched getters, constant objects and font hashes are retained in
//! evidence/widget-icons20261111/reference.json. Private-use code points overlap
//! across fonts, so a glyph's numeric range must never choose its font.

#[cfg(test)]
use crate::core::model::Kind;
pub use crate::core::model::icon::*;
use egui::{Align, Align2, Color32, FontFamily, FontId, Painter, Pos2, TextFormat};

pub trait IconPaint {
    fn font(self, size: f32) -> FontId;
    fn paint(self, painter: &Painter, center: Pos2, size: f32, color: Color32);
    fn text(self, label: &str, size: f32, color: Color32) -> egui::text::LayoutJob;
}

impl IconPaint for WidgetIcon {
    fn font(self, size: f32) -> FontId {
        FontId::new(size, FontFamily::Name(self.family.into()))
    }

    fn paint(self, painter: &Painter, center: Pos2, size: f32, color: Color32) {
        painter.text(center, Align2::CENTER_CENTER, self.glyph, self.font(size), color);
    }

    fn text(self, label: &str, size: f32, color: Color32) -> egui::text::LayoutJob {
        let mut job = egui::text::LayoutJob::default();
        job.append(&self.glyph.to_string(), 0.0, TextFormat {
            font_id: self.font(size), color, valign: Align::Center, ..Default::default()
        });
        // Dedicated icon fonts need not contain a space glyph. Inter owns
        // the spacing as well as the label, so neither can collapse to tofu.
        job.append(&format!("  {label}"), 0.0, TextFormat {
            font_id: FontId::proportional(size), color, valign: Align::Center, ..Default::default()
        });
        job
    }
}

/// Font Awesome's brands (the "font-awesome-brands" family).
pub const BRANDS_FONT: &[u8] = include_bytes!("../../../../assets/FontAwesomeBrands.otf");

/// These three original families were previously absent from the reconstruction.
pub fn register_fonts(fonts: &mut egui::FontDefinitions) {
    for (name, bytes) in [
        ("textfield-icons", include_bytes!("../../../../assets/TextFieldIcon.ttf").as_slice()),
        ("font-awesome-brands", BRANDS_FONT),
        ("widget-lucide", include_bytes!("../../../../assets/WidgetLucide.ttf").as_slice()),
    ] {
        fonts.font_data.insert(name.into(), std::sync::Arc::new(egui::FontData::from_static(bytes)));
        fonts.families.insert(FontFamily::Name(name.into()), vec![name.into()]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_widget_matches_the_original_icon_and_has_a_real_glyph() {
        let reference: serde_json::Value = serde_json::from_str(include_str!("../../../../evidence/widget-icons20261111/reference.json")).unwrap();
        let ctx = egui::Context::default();
        crate::setup_style(&ctx);
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            ctx.fonts_mut(|fonts| {
                for (name, expected) in reference["icons"].as_object().unwrap() {
                    // ListTile's getter is the base class's (Icons.add, "inherited_default"); the live
                    // original draws ▤ in its tree and panel head (right/00-explorer.png).
                    if name == "ListTile" { continue; }
                    let kind: Kind = serde_json::from_value(serde_json::Value::String(name.clone())).unwrap();
                    let icon = kind.icon();
                    assert_eq!(icon.glyph as u64, expected["codepoint"].as_u64().unwrap(), "{name}");
                    assert_eq!(icon.family, expected["family"].as_str().unwrap(), "{name}");
                    assert!(fonts.has_glyph(&icon.font(24.0), icon.glyph), "Missing original glyph: {name}");
                }
                for label in crate::core::model::PAGE_ELEMENTS {
                    let key = if *label == "End Drawer" { "Drawer" } else { label };
                    let expected = &reference["page_elements"][key];
                    let icon = page_element(label).unwrap();
                    assert_eq!(icon.glyph as u64, expected["codepoint"].as_u64().unwrap(), "{label}");
                    assert_eq!(icon.family, expected["family"].as_str().unwrap(), "{label}");
                    assert!(fonts.has_glyph(&icon.font(24.0), icon.glyph), "{label}");
                }
            });
        });
    }
}

