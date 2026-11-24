//! Widget icons read from FlutterFlow Studio 7.2.41, with explicit font families.
//! The byte-matched getters, constant objects and font hashes are retained in
//! evidence/widget-icons20261111/reference.json. Private-use code points overlap
//! across fonts, so a glyph's numeric range must never choose its font.

use crate::model::Kind;
use egui::{Align, Align2, Color32, FontFamily, FontId, Painter, Pos2, TextFormat};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WidgetIcon {
    pub family: &'static str,
    pub glyph: char,
}

impl WidgetIcon {
    pub const fn new(family: &'static str, glyph: char) -> Self { Self { family, glyph } }

    pub fn font(self, size: f32) -> FontId {
        FontId::new(size, FontFamily::Name(self.family.into()))
    }

    pub fn paint(self, painter: &Painter, center: Pos2, size: f32, color: Color32) {
        painter.text(center, Align2::CENTER_CENTER, self.glyph, self.font(size), color);
    }

    /// Keep the icon's font separate from the readable Inter label.
    pub fn text(self, label: &str, size: f32, color: Color32) -> egui::text::LayoutJob {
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

pub const COMPONENT: WidgetIcon = WidgetIcon::new("flutterflow-icons", '\u{e915}');
pub const PAGE: WidgetIcon = WidgetIcon::new("flutterflow-icons", '\u{e914}');
pub const CUSTOM: WidgetIcon = WidgetIcon::new("widget-lucide", '\u{e29c}');
pub const SCAFFOLD: WidgetIcon = WidgetIcon::new("material", '\u{e4aa}');

pub fn page_element(label: &str) -> Option<WidgetIcon> {
    match label {
        "AppBar" => Some(WidgetIcon::new("flutterflow-icons", '\u{e907}')),
        "FloatingActionButton" => Some(WidgetIcon::new("flutterflow-icons", '\u{e908}')),
        "Drawer" | "End Drawer" => Some(WidgetIcon::new("material", '\u{f8b5}')),
        _ => None,
    }
}

/// Exhaustive: new widget kinds cannot silently inherit a generic symbol.
pub fn for_kind(kind: Kind) -> WidgetIcon {
    match kind {
        Kind::Container => WidgetIcon::new("flutterflow-icons", '\u{e967}'),
        Kind::Row => WidgetIcon::new("flutterflow-icons", '\u{e90e}'),
        // FFFlexClass.icon 0xc3e744: NewFFIcons 0xe9f2.
        Kind::Flex => WidgetIcon::new("flutterflow-icons", '\u{e9f2}'),
        Kind::Column => WidgetIcon::new("flutterflow-icons", '\u{e90d}'),
        Kind::Stack => WidgetIcon::new("material", '\u{f157}'),
        Kind::Card => WidgetIcon::new("flutterflow-icons", '\u{e964}'),
        Kind::ListView => WidgetIcon::new("material", '\u{f8b6}'),
        Kind::GridView => WidgetIcon::new("flutterflow-icons", '\u{e90b}'),
        Kind::Wrap => WidgetIcon::new("flutterflow-icons", '\u{e939}'),
        Kind::Spacer => WidgetIcon::new("flutterflow-icons", '\u{e9f1}'),
        Kind::PageView => WidgetIcon::new("flutterflow-icons", '\u{e917}'),
        Kind::TabBar => WidgetIcon::new("material", '\u{e638}'),
        // FFTabClass has no icon of its own: FlutterflowWidgetClass.icon (0xc3e990), Material 0xe047.
        Kind::Tab => WidgetIcon::new("material", '\u{e047}'),
        // FFDataTableHeaderClass has no icon of its own either (base class 0xc3e990).
        Kind::DataTableHeader => WidgetIcon::new("material", '\u{e047}'),
        // FFSlidableActionWidgetClass.icon (0xc3e900): Material 0xe385.
        Kind::SlidableActionWidget => WidgetIcon::new("material", '\u{e385}'),
        // The palette shows child slots with Material 0xe1a9 (PaletteElementWidgetFromChildSlot 0x27db888).
        Kind::ChildSlot => WidgetIcon::new("material", '\u{e1a9}'),
        Kind::Expandable => WidgetIcon::new("widget-tree-icons", '\u{e800}'),
        Kind::Text => WidgetIcon::new("flutterflow-icons", '\u{e935}'),
        Kind::Image => WidgetIcon::new("flutterflow-icons", '\u{e968}'),
        Kind::CircleImage => WidgetIcon::new("flutterflow-icons", '\u{e965}'),
        Kind::Icon => WidgetIcon::new("flutterflow-icons", '\u{e903}'),
        Kind::Button => WidgetIcon::new("flutterflow-icons", '\u{e962}'),
        Kind::IconButton => WidgetIcon::new("legacy-widget-icons", '\u{e80a}'),
        Kind::Divider => WidgetIcon::new("flutterflow-icons", '\u{e9a8}'),
        Kind::VerticalDivider => WidgetIcon::new("flutterflow-icons", '\u{e9a9}'),
        Kind::ProgressBar => WidgetIcon::new("flutterflow-icons", '\u{e93b}'),
        Kind::Badge => WidgetIcon::new("flutterflow-icons", '\u{e974}'),
        Kind::TextField => WidgetIcon::new("textfield-icons", '\u{e819}'),
        Kind::Checkbox => WidgetIcon::new("material", '\u{ef46}'),
        Kind::CheckboxListTile => WidgetIcon::new("flutterflow-icons", '\u{e99b}'),
        Kind::Switch => WidgetIcon::new("material", '\u{f44f}'),
        Kind::SwitchListTile => WidgetIcon::new("flutterflow-icons", '\u{e99a}'),
        Kind::Slider => WidgetIcon::new("flutterflow-icons", '\u{e926}'),
        Kind::DropDown => WidgetIcon::new("flutterflow-icons", '\u{e918}'),
        Kind::RadioButton => WidgetIcon::new("flutterflow-icons", '\u{e919}'),
        Kind::ChoiceChips => WidgetIcon::new("flutterflow-icons", '\u{e931}'),
        Kind::RatingBar => WidgetIcon::new("flutterflow-icons", '\u{e927}'),
        Kind::CountController => WidgetIcon::new("flutterflow-icons", '\u{e92b}'),
        Kind::PinCode => WidgetIcon::new("flutterflow-icons", '\u{e98a}'),
        Kind::Tooltip => WidgetIcon::new("material", '\u{e155}'),
        Kind::Timer => WidgetIcon::new("flutterflow-icons", '\u{e988}'),
        Kind::ToggleIcon => WidgetIcon::new("material", '\u{e958}'),
        // ▤ (right/00-explorer, 30-listtile/01: a left column and rows of filled cells): view_list.
        Kind::ListTile => WidgetIcon::new("material", '\u{e6b5}'),
        Kind::ComponentRef => WidgetIcon::new("flutterflow-icons", '\u{e915}'),
        Kind::CustomWidget => WidgetIcon::new("widget-lucide", '\u{e29c}'),
        Kind::Carousel => WidgetIcon::new("flutterflow-icons", '\u{e9d8}'),
        Kind::StaggeredView => WidgetIcon::new("flutterflow-icons", '\u{e978}'),
        Kind::SwipeableStack => WidgetIcon::new("flutterflow-icons", '\u{e989}'),
        Kind::FlippableCard => WidgetIcon::new("flutterflow-icons", '\u{e98e}'),
        Kind::StickyHeader => WidgetIcon::new("flutterflow-icons", '\u{e9cb}'),
        Kind::AspectRatio => WidgetIcon::new("material", '\u{e0a3}'),
        Kind::Transform => WidgetIcon::new("material", '\u{e678}'),
        Kind::Blur => WidgetIcon::new("material", '\u{e0ed}'),
        // FFShaderWrapperClass.icon 0xc3e5c4 / FFShaderFillClass.icon 0xc3e5b8 (MaterialIcons).
        Kind::ShaderWrapper => WidgetIcon::new("material", '\u{e2e0}'),
        Kind::ShaderFill => WidgetIcon::new("material", '\u{e653}'),
        Kind::Form => WidgetIcon::new("flutterflow-icons", '\u{e951}'),
        Kind::ConditionalBuilder => WidgetIcon::new("flutterflow-icons", '\u{e98c}'),
        Kind::MouseRegion => WidgetIcon::new("flutterflow-icons", '\u{e99c}'),
        Kind::Draggable => WidgetIcon::new("flutterflow-icons", '\u{e9e7}'),
        Kind::DragTarget => WidgetIcon::new("flutterflow-icons", '\u{e9e6}'),
        Kind::RichText => WidgetIcon::new("flutterflow-icons", '\u{e9ae}'),
        // FFRichTextSpanClass.icon (0xc3e8c4): Material short_text.
        Kind::RichTextSpan => WidgetIcon::new("material", '\u{e59d}'),
        Kind::Markdown => WidgetIcon::new("flutterflow-icons", '\u{e9db}'),
        Kind::HtmlView => WidgetIcon::new("flutterflow-icons", '\u{e93a}'),
        Kind::Chart => WidgetIcon::new("flutterflow-icons", '\u{e97a}'),
        Kind::Calendar => WidgetIcon::new("material", '\u{f5fe}'),
        Kind::DataTable => WidgetIcon::new("material", '\u{e047}'),
        Kind::PaginatedDataTable => WidgetIcon::new("flutterflow-icons", '\u{e9ab}'),
        Kind::Barcode => WidgetIcon::new("flutterflow-icons", '\u{e9a5}'),
        Kind::LottieAnimation => WidgetIcon::new("flutterflow-icons", '\u{e925}'),
        Kind::RiveAnimation => WidgetIcon::new("flutterflow-icons", '\u{e936}'),
        Kind::MediaDisplay => WidgetIcon::new("material", '\u{f272}'),
        Kind::PlaceholderWidget => WidgetIcon::new("material", '\u{e1a9}'),
        Kind::SlidableListTile => WidgetIcon::new("flutterflow-icons", '\u{e932}'),
        Kind::CheckboxGroup => WidgetIcon::new("flutterflow-icons", '\u{e952}'),
        Kind::Signature => WidgetIcon::new("flutterflow-icons", '\u{e979}'),
        Kind::CreditCardForm => WidgetIcon::new("material", '\u{e19f}'),
        Kind::LanguageSelector => WidgetIcon::new("material", '\u{ebe7}'),
        Kind::PlacePicker => WidgetIcon::new("material", '\u{e4c9}'),
        Kind::VideoPlayer => WidgetIcon::new("material", '\u{e6a5}'),
        Kind::AudioPlayer => WidgetIcon::new("material", '\u{f0d0}'),
        Kind::YoutubePlayer => WidgetIcon::new("font-awesome-brands", '\u{f167}'),
        Kind::WebView => WidgetIcon::new("material", '\u{f2ca}'),
        Kind::PdfViewer => WidgetIcon::new("material", '\u{e4c0}'),
        Kind::GoogleMap => WidgetIcon::new("material", '\u{f1ae}'),
        Kind::StaticMap => WidgetIcon::new("material", '\u{f2a9}'),
        Kind::MuxBroadcast => WidgetIcon::new("flutterflow-icons", '\u{e984}'),
        Kind::AdBanner => WidgetIcon::new("material", '\u{e045}'),
        Kind::ChatPage => WidgetIcon::new("material", '\u{e154}'),
        Kind::ChatPreview => WidgetIcon::new("material", '\u{ef44}'),
        Kind::GenUIChat => WidgetIcon::new("material", '\u{f3a8}'),
    }
}

/// Font Awesome's brands (the "font-awesome-brands" family).
pub const BRANDS_FONT: &[u8] = include_bytes!("../assets/FontAwesomeBrands.otf");

/// These three original families were previously absent from the reconstruction.
pub fn register_fonts(fonts: &mut egui::FontDefinitions) {
    for (name, bytes) in [
        ("textfield-icons", include_bytes!("../assets/TextFieldIcon.ttf").as_slice()),
        ("font-awesome-brands", BRANDS_FONT),
        ("widget-lucide", include_bytes!("../assets/WidgetLucide.ttf").as_slice()),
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
        let reference: serde_json::Value = serde_json::from_str(include_str!(
            "../evidence/widget-icons20261111/reference.json")).unwrap();
        let ctx = egui::Context::default();
        crate::setup_style(&ctx);
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            ctx.fonts_mut(|fonts| {
                for (name, expected) in reference["icons"].as_object().unwrap() {
                    // ListTile's getter is the base class's (Icons.add, "inherited_default"); the live
                    // original draws ▤ in its tree and panel head (right/00-explorer.png).
                    if name == "ListTile" { continue; }
                    let kind: Kind = serde_json::from_value(serde_json::Value::String(name.clone())).unwrap();
                    let icon = for_kind(kind);
                    assert_eq!(icon.glyph as u64, expected["codepoint"].as_u64().unwrap(), "{name}");
                    assert_eq!(icon.family, expected["family"].as_str().unwrap(), "{name}");
                    assert!(fonts.has_glyph(&icon.font(24.0), icon.glyph), "Missing original glyph: {name}");
                }
                for label in crate::model::PAGE_ELEMENTS {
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

