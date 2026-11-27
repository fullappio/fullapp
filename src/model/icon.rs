#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WidgetIcon {
    pub family: &'static str,
    pub glyph: char,
}

impl WidgetIcon {
    pub const fn new(family: &'static str, glyph: char) -> Self { Self { family, glyph } }
}

pub const COMPONENT: WidgetIcon = WidgetIcon::new("flutterflow-icons", '\u{e915}');
pub const PAGE: WidgetIcon = WidgetIcon::new("flutterflow-icons", '\u{e914}');
pub const CUSTOM: WidgetIcon = WidgetIcon::new("widget-lucide", '\u{e29c}');
pub const SCAFFOLD: WidgetIcon = WidgetIcon::new("material", '\u{e4aa}');
pub const PLACEHOLDER: WidgetIcon = WidgetIcon::new("material", '\u{e1a9}');

pub fn page_element(label: &str) -> Option<WidgetIcon> {
    match label {
        "AppBar" => Some(WidgetIcon::new("flutterflow-icons", '\u{e907}')),
        "FloatingActionButton" => Some(WidgetIcon::new("flutterflow-icons", '\u{e908}')),
        "Drawer" | "End Drawer" => Some(WidgetIcon::new("material", '\u{f8b5}')),
        _ => None,
    }
}
