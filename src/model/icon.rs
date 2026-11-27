use super::Kind;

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

