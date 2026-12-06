use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub mod props;
pub mod bindings;
pub mod formats;
pub mod icon;
pub mod inspector;
pub mod opacity;
pub mod page_options;
pub mod responsive;
pub mod schema;
pub mod sources;
#[cfg(test)]
pub mod layering_tests;
pub use formats::{upgrade, upgrade_keeping_trees};
#[cfg(any(test, feature = "test-support"))]
pub use formats::SKIP_PROPS_STEP;
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(not(any(test, feature = "test-support")))]
pub static NEXT_ID: AtomicU64 = AtomicU64::new(1);
#[cfg(any(test, feature = "test-support"))]
pub static NEXT_ID: AtomicU64 = AtomicU64::new(1 << 32);

pub fn new_id() -> u64 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

pub fn restart_ids(next: u64) {
    NEXT_ID.store(next, Ordering::Relaxed);
}

pub fn ids_from(min: u64) {
    NEXT_ID.fetch_max(min, Ordering::Relaxed);
}

pub fn bump_ids(project: &Project) {
    let mut max = 0;
    for p in &project.pages {
        max = max.max(p.id);
        p.root.walk(&mut |n| max = max.max(n.id));
        for slot in p.slots() { slot.walk(&mut |n| max = max.max(n.id)); }
    }
    for c in &project.components {
        max = max.max(c.id);
        c.root.walk(&mut |n| max = max.max(n.id));
    }
    for style in &project.theme.widgets { max = max.max(style.id); }
    let cur = NEXT_ID.load(Ordering::Relaxed);
    if max + 1 > cur {
        NEXT_ID.store(max + 1, Ordering::Relaxed);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Kind {
    Container,
    Row,
    Column,
    Stack,
    Card,
    ListView,
    GridView,
    Wrap,
    Spacer,
    PageView,
    TabBar,
    Expandable,
    Text,
    Image,
    CircleImage,
    Icon,
    Button,
    IconButton,
    Divider,
    VerticalDivider,
    ProgressBar,
    Badge,
    TextField,
    Checkbox,
    CheckboxListTile,
    Switch,
    SwitchListTile,
    Slider,
    DropDown,
    RadioButton,
    ChoiceChips,
    RatingBar,
    CountController,
    PinCode,
    Tooltip,
    Timer,
    ToggleIcon,
    ListTile,
    ComponentRef,
    CustomWidget,
    Carousel,
    StaggeredView,
    SwipeableStack,
    FlippableCard,
    StickyHeader,
    AspectRatio,
    Transform,
    Blur,
    Form,
    ConditionalBuilder,
    MouseRegion,
    Draggable,
    DragTarget,
    RichText,
    RichTextSpan,
    Markdown,
    HtmlView,
    Chart,
    Calendar,
    DataTable,
    PaginatedDataTable,
    Flex,
    ShaderWrapper,
    ShaderFill,
    Tab,
    DataTableHeader,
    SlidableActionWidget,
    ChildSlot,
    Barcode,
    LottieAnimation,
    RiveAnimation,
    MediaDisplay,
    PlaceholderWidget,
    SlidableListTile,
    CheckboxGroup,
    Signature,
    CreditCardForm,
    LanguageSelector,
    PlacePicker,
    VideoPlayer,
    AudioPlayer,
    YoutubePlayer,
    WebView,
    PdfViewer,
    GoogleMap,
    StaticMap,
    MuxBroadcast,
    AdBanner,
    ChatPage,
    ChatPreview,
    GenUIChat,
    NativePaywall,
}

pub struct Category {
    pub name: &'static str,
    pub kinds: &'static [Kind],
}

pub const PALETTE: &[Category] = &[
    Category {
        name: "Frequently Used Elements",
        kinds: &[Kind::Text, Kind::Column, Kind::Row, Kind::Container, Kind::Image, Kind::Button],
    },
    Category {
        name: "Layout Elements",
        kinds: &[
            Kind::Container,
            Kind::Row,
            Kind::Column,
            Kind::Stack,
            Kind::Card,
            Kind::ListView,
            Kind::GridView,
            Kind::Spacer,
            Kind::Divider,
            Kind::VerticalDivider,
            Kind::TabBar,
            Kind::PageView,
            Kind::Carousel,
            Kind::Expandable,
            Kind::Wrap,
            Kind::Form,
            Kind::StaggeredView,
            Kind::FlippableCard,
            Kind::SwipeableStack,
            Kind::PaginatedDataTable,
            Kind::Flex,
        ],
    },
    Category {
        name: "Base Elements",
        kinds: &[
            Kind::Text,
            Kind::RichText,
            Kind::Image,
            Kind::CircleImage,
            Kind::Icon,
            Kind::Button,
            Kind::IconButton,
            Kind::ListTile,
            Kind::SlidableListTile,
            Kind::VideoPlayer,
            Kind::YoutubePlayer,
            Kind::Calendar,
            Kind::ToggleIcon,
            Kind::AudioPlayer,
            Kind::WebView,
            Kind::StaticMap,
            Kind::GoogleMap,
            Kind::AdBanner,
            Kind::LottieAnimation,
            Kind::Blur,
            Kind::AspectRatio,
            Kind::ShaderWrapper,
            Kind::ShaderFill,
            Kind::Transform,
            Kind::MediaDisplay,
            Kind::RiveAnimation,
            Kind::PdfViewer,
            Kind::ProgressBar,
            Kind::LanguageSelector,
            Kind::Badge,
            Kind::Chart,
            Kind::MuxBroadcast,
            Kind::Timer,
            Kind::MouseRegion,
            Kind::Barcode,
            Kind::PaginatedDataTable,
            Kind::Tooltip,
            Kind::ConditionalBuilder,
            Kind::StickyHeader,
            Kind::Markdown,
            Kind::Draggable,
            Kind::DragTarget,
            Kind::GenUIChat,
            Kind::NativePaywall,
        ],
    },
    Category {
        name: "Form Elements",
        kinds: &[
            Kind::TextField,
            Kind::DropDown,
            Kind::Checkbox,
            Kind::CheckboxListTile,
            Kind::Switch,
            Kind::SwitchListTile,
            Kind::RadioButton,
            Kind::PinCode,
            Kind::Slider,
            Kind::RatingBar,
            Kind::CreditCardForm,
            Kind::CountController,
            Kind::ChoiceChips,
            Kind::PlacePicker,
            Kind::Form,
            Kind::CheckboxGroup,
            Kind::Signature,
        ],
    },
];

pub const PAGE_ELEMENTS: &[&str] = &["AppBar", "FloatingActionButton", "Drawer", "End Drawer"];

pub fn palette_label(kind: Kind) -> &'static str {
    match kind {
        Kind::PaginatedDataTable => "DataTable",
        Kind::CountController => "Counter Button",
        Kind::Form => "Form Validation",
        Kind::GenUIChat => "GenUI Chat",
        Kind::NativePaywall => "Native Paywall",
        _ => kind.label(),
    }
}

pub fn palette_score(label: &str, query: &str) -> Option<f64> {
    let query = query.trim();
    if query.is_empty() { return Some(0.0); }
    let aliases = PALETTE_ALIASES.iter().find(|(l, _)| *l == label).map(|(_, a)| *a).unwrap_or(&[]);
    let score = std::iter::once(label).chain(aliases.iter().copied())
        .map(|term| crate::editor::left::palette_search::named_score(term, query)).fold(f64::INFINITY, f64::min);
    (score < crate::editor::left::palette_search::MATCH_THRESHOLD).then_some(score)
}

pub const PALETTE_ALIASES: &[(&str, &[&str])] = &[
    ("Checkbox", &["switch", "toggle", "check box button"]),
    ("Switch", &["toggle", "checkbox", "switch toggle button"]),
    ("CheckboxListTile", &["checkbox list tile button"]),
    ("SwitchListTile", &["switch list tile toggle button"]),
    ("ToggleIcon", &["toggle", "switch", "toggle icon button"]),
    ("Signature", &["draw"]),
    ("MuxBroadcast", &["mux"]),
    ("StaticMap", &["image"]),
    ("CheckboxGroup", &["list", "multi select"]),
    ("ChoiceChips", &["multi select"]),
    ("Native Paywall", &["paywall", "fullrevenue", "revenuecat", "subscription", "iap", "purchase"]),
];

pub fn palette_widget_count(query: &str) -> usize {
    PALETTE.iter().flat_map(|section| section.kinds.iter().copied())
        .filter(|kind| palette_score(palette_label(*kind), query).is_some())
        .collect::<std::collections::HashSet<_>>().len()
}

pub fn page_element_matches(label: &str, query: &str) -> bool {
    let tile = match label { "FloatingActionButton" => "FAB", "End Drawer" => "EndDrawer", other => other };
    palette_score(tile, query).is_some() || (label == "FloatingActionButton" && palette_score(label, query).is_some())
}

pub fn palette_summary(query: &str) -> String {
    let widgets = palette_widget_count(query);
    let pages = PAGE_ELEMENTS.iter().filter(|label| page_element_matches(label, query)).count();
    format!("{widgets} widget{} · {pages} page element{}",
        if widgets == 1 { "" } else { "s" }, if pages == 1 { "" } else { "s" })
}

impl Kind {
    pub fn is_multi_child(self) -> bool {
        matches!(
            self,
            Kind::Row
                | Kind::Column
                | Kind::Flex
                | Kind::Stack
                | Kind::ListView
                | Kind::GridView
                | Kind::Wrap
                | Kind::PageView
                | Kind::TabBar
                | Kind::Expandable
                | Kind::Carousel
                | Kind::StaggeredView
                | Kind::SwipeableStack
                | Kind::FlippableCard
                | Kind::StickyHeader
                | Kind::Form
                | Kind::ConditionalBuilder
        )
    }

    pub fn is_single_child(self) -> bool {
        matches!(
            self,
            Kind::Container | Kind::Card | Kind::Tooltip | Kind::AspectRatio | Kind::ShaderWrapper | Kind::Transform | Kind::Blur | Kind::MouseRegion | Kind::Draggable | Kind::DragTarget
                | Kind::PlaceholderWidget
                | Kind::DataTableHeader
        )
    }

    pub fn accepts_children(self) -> bool {
        self.is_multi_child() || self.is_single_child()
    }

    pub fn dart_name(self) -> &'static str {
        self.label()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MainAxis {
    Start,
    Center,
    End,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CrossAxis {
    Start,
    Center,
    End,
    Stretch,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Align9 {
    pub x: i8,
    pub y: i8,
}

impl Align9 {
    pub const TOP_LEFT: Align9 = Align9 { x: -1, y: -1 };
    pub const CENTER: Align9 = Align9 { x: 0, y: 0 };
    pub fn dart(self) -> String {
        format!("AlignmentDirectional({}.0, {}.0)", self.x, self.y)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SizeMode {
    Auto,
    Fixed,
    Fill,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextAlignment {
    Start,
    Center,
    End,
    Justify,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ColorRef {
    Theme(String),
    Custom([u8; 4]),
    None,
}

impl ColorRef {
    pub fn theme(name: &str) -> Self {
        ColorRef::Theme(name.to_string())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageFit {
    #[default]
    Cover,
    Contain,
    Fill,
    FitWidth,
    FitHeight,
    None,
    ScaleDown,
}

impl ImageFit {
    pub fn dart(self) -> &'static str {
        match self {
            Self::Cover => "cover", Self::Contain => "contain", Self::Fill => "fill", Self::FitWidth => "fitWidth",
            Self::FitHeight => "fitHeight", Self::None => "none", Self::ScaleDown => "scaleDown",
        }
    }
}

pub use props::WidgetProps;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FieldValidation {
    pub field: u64,
    pub required: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub required_message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_chars: Option<u32>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub min_message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_chars: Option<u32>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub max_message: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub rule: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub regex: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub invalid_message: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub option_message: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub check: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub on_error: Vec<Action>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FormExtras {
    pub check_border_color: ColorRef,
    pub check_color: ColorRef,
    pub check_radius: f32,
    pub circular_check: bool,
    pub density: String,
    pub active_track_color: ColorRef,
    pub inactive_track_color: ColorRef,
    pub inactive_thumb_color: ColorRef,
    pub step: Option<f32>,
    pub inactive_color: ColorRef,
    pub show_value: bool,
    pub round_value: bool,
    pub decimals: u8,
    pub disabled: bool,
    pub indent: Option<f32>,
    pub end_indent: Option<f32>,
    pub line_width: Option<f32>,
    pub diameter: f32,
    pub start_angle: Option<f32>,
    pub animate: bool,
    pub cached: bool,
    pub error_image: bool,
    pub expandable: bool,
    pub hero: bool,
    pub image_align: Align9,
    pub initial_option: String,
    pub loading: bool,
    pub interactive: bool,
    pub unrated_color: ColorRef,
    pub icon_padding: [f32; 4],
    pub vertical: bool,
    pub count_min: Option<f32>,
    pub count_max: Option<f32>,
    pub decrement_icon: String,
    pub decrement_color: ColorRef,
    pub increment_icon: String,
    pub increment_color: ColorRef,
    pub control_icon_size: f32,
    pub disabled_icon_color: ColorRef,
    pub content_padding: [f32; 4],
    pub show_badge: bool,
    pub badge_start: bool,
    pub badge_padding: [f32; 4],
    pub count_up: bool,
    pub timer_format: String,
    pub update_interval_ms: f32,
    pub off_icon: String,
    pub off_icon_size: Option<f32>,
    pub off_icon_color: ColorRef,
    pub run_spacing: f32,
    pub wrap_vertical: bool,
    pub wrap_alignment: String,
    pub run_alignment: String,
    pub wrap_cross: String,
    pub vertical_up: bool,
    pub clip: String,
    pub main_spacing: Option<f32>,
    pub grid_horizontal: bool,
    pub sigma_y: Option<f32>,
    pub apply_blur: bool,
    pub backdrop: bool,
    pub tooltip_trigger: String,
    pub prefer_above: bool,
    pub selectable: bool,
    pub disable_options: bool,
    pub disable_preview: bool,
    pub disabled_colors: [ColorRef; 4],
    pub platform_android: bool,
}

impl Default for FormExtras {
    fn default() -> Self {
        Self {
            check_border_color: ColorRef::theme("Alternate"), check_color: ColorRef::theme("Info"), check_radius: 4.0,
            circular_check: false, density: "Dense".into(),
            active_track_color: ColorRef::theme("Primary"), inactive_track_color: ColorRef::theme("Alternate"),
            inactive_thumb_color: ColorRef::theme("Secondary Background"),
            step: None, inactive_color: ColorRef::theme("Alternate"), show_value: false, round_value: true, decimals: 2, disabled: false,
            indent: None, end_indent: None, line_width: None,
            diameter: 120.0, start_angle: None, animate: true,
            cached: false, error_image: false, expandable: false, hero: false, image_align: Align9 { x: 0, y: 0 },
            initial_option: String::new(), loading: false,
            interactive: true, unrated_color: ColorRef::theme("Accent 1"), icon_padding: [0.0; 4], vertical: false,
            count_min: None, count_max: None, decrement_icon: "remove_rounded".into(), decrement_color: ColorRef::theme("Secondary Text"),
            increment_icon: "add_rounded".into(), increment_color: ColorRef::theme("Primary"), control_icon_size: 24.0,
            disabled_icon_color: ColorRef::theme("Alternate"), content_padding: [12.0, 0.0, 12.0, 0.0],
            show_badge: true, badge_start: false, badge_padding: [8.0; 4],
            count_up: false, timer_format: "mm:ss".into(), update_interval_ms: 1000.0,
            off_icon: String::new(), off_icon_size: None, off_icon_color: ColorRef::theme("Secondary Text"),
            run_spacing: 0.0, wrap_vertical: false, wrap_alignment: "Start".into(), run_alignment: "Start".into(), wrap_cross: "Start".into(),
            vertical_up: false, clip: "No clip".into(), main_spacing: None, grid_horizontal: false,
            sigma_y: None, apply_blur: true, backdrop: false, tooltip_trigger: "Tap".into(), prefer_above: false, selectable: false,
            disable_options: false, disable_preview: false,
            disabled_colors: [ColorRef::None, ColorRef::None, ColorRef::None, ColorRef::None],
            platform_android: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TextLook {
    pub style: String,
    pub family: String,
    pub weight: u16,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub size: f32,
    pub color: ColorRef,
    pub line_height: f32,
    pub letter_spacing: f32,
    pub align: TextAlignment,
    pub shadows: Vec<[f32; 3]>,
    pub overflow: Option<TextOverflowMode>,
}

impl TextLook {
    pub fn new(style: &str, color: &str) -> Self {
        TextLook { style: style.into(), color: ColorRef::theme(color), ..TextLook::default() }
    }
}

impl Default for TextLook {
    fn default() -> Self {
        TextLook { style: "Body Medium".into(), family: String::new(), weight: 0, italic: false, underline: false, strike: false, size: 0.0,
            color: ColorRef::None, line_height: 0.0, letter_spacing: 0.0, align: TextAlignment::Start, shadows: Vec::new(), overflow: None }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ListTileExtras {
    pub content_padding: Option<[f32; 4]>,
    pub radius: Option<[f32; 4]>,
    pub dense: bool,
    pub leading: bool,
    pub title: TextLook,
    pub subtitle: TextLook,
}

impl Default for ListTileExtras {
    fn default() -> Self {
        ListTileExtras { content_padding: None, radius: None, dense: false, leading: false,
            title: TextLook::new("Title Large", "Primary Text"), subtitle: TextLook::new("Label Medium", "Secondary Text") }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChipLook {
    pub color: ColorRef,
    pub icon_color: ColorRef,
    pub icon_size: Option<f32>,
    pub elevation: f32,
    pub border_color: ColorRef,
    pub border_width: Option<f32>,
    pub radius: f32,
    pub padding: [f32; 4],
    pub text: TextLook,
}

impl Default for ChipLook {
    fn default() -> Self {
        Self { color: ColorRef::None, icon_color: ColorRef::None, icon_size: None, elevation: 0.0, border_color: ColorRef::None, border_width: None, radius: 8.0, padding: [12.0, 8.0, 12.0, 8.0],
            text: TextLook::new("Body Medium", "Info") }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChipsExtras {
    pub initial_option: String,
    pub multiselect: bool,
    pub require_selection: bool,
    pub row_spacing: Option<f32>,
    pub alignment: String,
    pub disabled: bool,
    pub selected: ChipLook,
    pub unselected: ChipLook,
}

impl Default for ChipsExtras {
    fn default() -> Self {
        Self {
            initial_option: String::new(), multiselect: false, require_selection: false, row_spacing: Some(8.0),
            alignment: "Start".into(), disabled: false, selected: ChipLook::default(),
            unselected: ChipLook { color: ColorRef::theme("Secondary Background"), border_color: ColorRef::theme("Alternate"), border_width: Some(1.0), text: TextLook::new("Body Medium", "Secondary Text"), ..ChipLook::default() },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TextFieldExtras {
    pub initial_value: String,
    pub align_label_with_hint: bool,
    pub border_type: String,
    pub not_filled: bool,
    pub focus_border_color: ColorRef,
    pub error_border_color: ColorRef,
    pub hover_color: ColorRef,
    pub content_padding: [f32; 4],
    pub dense: bool,
}

impl Default for TextFieldExtras {
    fn default() -> Self {
        Self {
            initial_value: String::new(), align_label_with_hint: false, border_type: String::new(), not_filled: false,
            focus_border_color: ColorRef::None, error_border_color: ColorRef::None, hover_color: ColorRef::None,
            content_padding: [0.0; 4], dense: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ListViewSettings {
    pub reorderable: bool,
    pub drag_handle: DragHandle,
    pub drag_component: u64,
    pub start_at_end: bool,
    pub separator: SeparatorType,
    pub separator_component: u64,
    pub separator_width: Option<f32>,
    pub separator_height: Option<f32>,
    pub apply_to_start_end: bool,
    pub start_spacing: Option<f32>,
    pub end_spacing: Option<f32>,
    pub show_empty: bool,
    pub empty_kind: String,
    pub empty_component: u64,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub empty_args: BTreeMap<String, bindings::Input>,
    pub empty_image: String,
    pub empty_view_in_builder: bool,
    pub empty_width: Option<f32>,
    pub empty_height: Option<f32>,
    pub empty_center: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SeparatorType {
    #[default]
    Spacing,
    Component,
}

impl SeparatorType {
    pub const ALL: [SeparatorType; 2] = [SeparatorType::Spacing, SeparatorType::Component];

    pub fn label(self) -> &'static str {
        match self {
            SeparatorType::Spacing => "Spacing",
            SeparatorType::Component => "Component",
        }
    }
}

pub fn list_horizontal(n: &Node) -> bool {
    n.props.spec.get("scrollDirection").is_some_and(|v| v == "horizontal")
}

pub fn scrolls_vertically(n: &Node) -> bool {
    matches!(n.kind, Kind::ListView | Kind::GridView | Kind::StaggeredView) && !list_horizontal(n)
}

pub fn list_separator_component<'a>(project: &'a Project, n: &Node) -> Option<&'a Component> {
    let lv = n.props.list_view();
    if n.kind != Kind::ListView || lv.reorderable || lv.separator != SeparatorType::Component {
        return None;
    }
    project.component(lv.separator_component)
}

pub fn list_padding(project: &Project, n: &Node) -> (f32, f32) {
    let lv = n.props.list_view();
    if lv.apply_to_start_end && list_separator_component(project, n).is_none() {
        (n.props.spacing(), n.props.spacing())
    } else {
        (lv.start_spacing.unwrap_or(0.0), lv.end_spacing.unwrap_or(0.0))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DragHandle {
    #[default]
    Default,
    EntireItem,
    Custom,
}

impl DragHandle {
    pub const ALL: [DragHandle; 3] = [DragHandle::Default, DragHandle::EntireItem, DragHandle::Custom];

    pub fn label(self) -> &'static str {
        match self {
            DragHandle::Default => "Default",
            DragHandle::EntireItem => "Entire Item",
            DragHandle::Custom => "Custom",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScrollPhysics {
    #[default]
    Unset,
    Bouncing,
    Clamping,
    Never,
    Always,
}

impl ScrollPhysics {
    pub const ALL: [ScrollPhysics; 5] = [ScrollPhysics::Unset, ScrollPhysics::Bouncing, ScrollPhysics::Clamping, ScrollPhysics::Never, ScrollPhysics::Always];

    pub fn label(self) -> &'static str {
        match self {
            ScrollPhysics::Unset => "Unset",
            ScrollPhysics::Bouncing => "Bouncing",
            ScrollPhysics::Clamping => "Clamping",
            ScrollPhysics::Never => "Never",
            ScrollPhysics::Always => "Always",
        }
    }

    pub fn dart(self) -> Option<&'static str> {
        match self {
            ScrollPhysics::Unset => None,
            ScrollPhysics::Bouncing => Some("BouncingScrollPhysics"),
            ScrollPhysics::Clamping => Some("ClampingScrollPhysics"),
            ScrollPhysics::Never => Some("NeverScrollableScrollPhysics"),
            ScrollPhysics::Always => Some("AlwaysScrollableScrollPhysics"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScrollSettings {
    pub scrollable: bool,
    pub primary: bool,
    pub physics: ScrollPhysics,
    pub intrinsic: bool,
}

impl Default for ScrollSettings {
    fn default() -> Self {
        ScrollSettings { scrollable: false, primary: true, physics: ScrollPhysics::Unset, intrinsic: false }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CarouselSettings {
    pub vertical: bool,
    pub initial_index: u32,
    pub loop_items: bool,
    pub center_items: bool,
    pub viewport_fraction: f32,
    pub shrink_factor: f32,
    pub auto_play: bool,
    pub auto_play_duration_ms: u32,
    pub auto_play_delay_ms: u32,
    pub replay: bool,
}

impl Default for CarouselSettings {
    fn default() -> Self {
        CarouselSettings {
            vertical: false,
            initial_index: 1,
            loop_items: true,
            center_items: false,
            viewport_fraction: 0.5,
            shrink_factor: 0.25,
            auto_play: false,
            auto_play_duration_ms: 800,
            auto_play_delay_ms: 4000,
            replay: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PageViewSettings {
    pub vertical: bool,
    pub allow_swipe: bool,
    pub keep_alive: bool,
    pub update_on_swipe: bool,
    pub margin: [f32; 4],
    pub initial_index: u32,
    pub show_indicator: bool,
    pub indicator_x: f32,
    pub indicator_y: f32,
    pub indicator_padding: [f32; 4],
    pub active_color: ColorRef,
    pub inactive_color: ColorRef,
    pub dot_width: f32,
    pub dot_height: f32,
    pub expansion_factor: f32,
    pub spacing: f32,
    pub radius: f32,
    pub outline: bool,
}

impl Default for PageViewSettings {
    fn default() -> Self {
        PageViewSettings {
            vertical: false,
            allow_swipe: true,
            keep_alive: false,
            update_on_swipe: false,
            margin: [0.0, 0.0, 0.0, 40.0],
            initial_index: 0,
            show_indicator: true,
            indicator_x: 0.0,
            indicator_y: 1.0,
            indicator_padding: [0.0, 0.0, 0.0, 16.0],
            active_color: ColorRef::theme("Primary"),
            inactive_color: ColorRef::theme("Accent 1"),
            dot_width: 8.0,
            dot_height: 8.0,
            expansion_factor: 1.0,
            spacing: 8.0,
            radius: 8.0,
            outline: false,
        }
    }
}

pub fn label_medium() -> String {
    "Label Medium".into()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DataTableSettings {
    pub num_rows: Option<u32>,
    pub builder_rows: u32,
    pub builder_columns: Option<u32>,
    #[serde(skip)]
    pub columns_dynamic: bool,
    #[serde(skip)]
    pub variable_columns: Option<u32>,
    pub paginated: bool,
    pub selectable: bool,
    pub rebuild_on_select: bool,
    pub hide_paginator: bool,
    pub show_first_last: bool,
    #[serde(with = "opt_f32_infinity")]
    pub table_width: Option<f32>,
    #[serde(with = "opt_f32_infinity")]
    pub table_height: Option<f32>,
    #[serde(with = "opt_f32_infinity")]
    pub min_width: Option<f32>,
    pub heading_row_height: f32,
    pub data_row_height: f32,
    pub column_spacing: f32,
    pub heading_row_color: ColorRef,
    pub row_color: ColorRef,
    pub alternate_row_color: ColorRef,
    pub sort_icon_color: ColorRef,
    pub border_radius: f32,
    pub add_horizontal_dividers: bool,
    pub horizontal_divider_color: ColorRef,
    pub horizontal_divider_thickness: f32,
    pub add_bottom_divider: bool,
    pub hide_default_dividers: bool,
    pub add_vertical_dividers: bool,
    pub vertical_divider_color: ColorRef,
    pub vertical_divider_thickness: f32,
    pub checkbox_selected_fill: ColorRef,
    pub checkbox_unselected_fill: ColorRef,
    pub checkbox_unselected_border: ColorRef,
    pub checkbox_selected_border: ColorRef,
    pub checkbox_check: ColorRef,
}

impl Default for DataTableSettings {
    fn default() -> Self {
        let black54 = ColorRef::Custom([0, 0, 0, 0x8A]);
        DataTableSettings {
            num_rows: None,
            builder_rows: 4,
            builder_columns: None,
            columns_dynamic: false,
            variable_columns: None,
            paginated: true,
            selectable: false,
            rebuild_on_select: false,
            hide_paginator: false,
            show_first_last: false,
            table_width: None,
            table_height: None,
            min_width: None,
            heading_row_height: 56.0,
            data_row_height: 48.0,
            column_spacing: 20.0,
            heading_row_color: ColorRef::theme("Primary"),
            row_color: ColorRef::theme("Secondary Background"),
            alternate_row_color: ColorRef::theme("Primary Background"),
            sort_icon_color: ColorRef::theme("Primary"),
            border_radius: 8.0,
            add_horizontal_dividers: true,
            horizontal_divider_color: ColorRef::theme("Secondary Background"),
            horizontal_divider_thickness: 1.0,
            add_bottom_divider: false,
            hide_default_dividers: true,
            add_vertical_dividers: false,
            vertical_divider_color: ColorRef::theme("Secondary Background"),
            vertical_divider_thickness: 1.0,
            checkbox_selected_fill: ColorRef::Custom([0, 0, 0, 0]),
            checkbox_unselected_fill: ColorRef::Custom([0, 0, 0, 0]),
            checkbox_unselected_border: black54.clone(),
            checkbox_selected_border: black54.clone(),
            checkbox_check: black54,
        }
    }
}

pub fn data_table_parts(n: &Node) -> (Vec<&Node>, Vec<&Node>) {
    n.children.iter().partition(|c| c.kind == Kind::DataTableHeader)
}

pub fn data_table_columns_dynamic(n: &Node) -> bool {
    n.kind == Kind::PaginatedDataTable && (n.props.bindings.contains_key("num_columns") || n.props.data_table().columns_dynamic)
}

pub fn builder_column_count(t: &DataTableSettings) -> u32 {
    t.builder_columns.or(t.variable_columns).unwrap_or(4).min(1000)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextOverflowMode {
    Clip,
    Ellipsis,
    Fade,
    Visible,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ButtonExtras {
    pub font_family: String,
    pub font_weight: u16,
    pub strikethrough: bool,
    pub line_height: f32,
    pub letter_spacing: f32,
    pub text_shadows: Vec<[f32; 3]>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub text_shadow_colors: Vec<ColorRef>,
    pub show_loading: bool,
    pub disable_options: bool,
    pub disabled_color: ColorRef,
    pub disabled_text_color: ColorRef,
    pub hover_style: bool,
    pub hover_color: ColorRef,
    pub hover_text_color: ColorRef,
    pub hover_border_color: ColorRef,
    pub hover_elevation: Option<f32>,
    pub disable_preview: bool,
    pub icon_color: ColorRef,
    pub icon_trailing: bool,
    pub icon_padding: [f32; 4],
}

pub mod f32_infinity {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(v: &f32, s: S) -> Result<S::Ok, S::Error> {
        if v.is_infinite() { s.serialize_str("infinity") } else { s.serialize_f32(*v) }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<f32, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Stored { Number(f32), Text(String), Null(()) }
        Ok(match Stored::deserialize(d)? {
            Stored::Number(v) => v,
            Stored::Text(s) if s == "infinity" => f32::INFINITY,
            Stored::Text(s) => return Err(serde::de::Error::custom(format!("{s} isn't a size"))),
            Stored::Null(()) => f32::INFINITY,
        })
    }
}

pub mod opt_f32_infinity {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(v: &Option<f32>, s: S) -> Result<S::Ok, S::Error> {
        match v {
            Some(v) if v.is_infinite() => s.serialize_str("infinity"),
            Some(v) => s.serialize_some(v),
            None => s.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<f32>, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Stored { Number(f32), Text(String), Null(()) }
        Ok(match Stored::deserialize(d)? {
            Stored::Number(v) => Some(v),
            Stored::Text(s) if s == "infinity" => Some(f32::INFINITY),
            Stored::Text(s) => return Err(serde::de::Error::custom(format!("{s} isn't a size"))),
            Stored::Null(()) => None,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ContainerExtras {
    pub border_style: String,
    pub border_sides: [bool; 4],
    #[serde(with = "f32_infinity")]
    pub min_width: f32,
    #[serde(with = "f32_infinity")]
    pub min_height: f32,
    #[serde(with = "f32_infinity")]
    pub max_width: f32,
    #[serde(with = "f32_infinity")]
    pub max_height: f32,
    pub clip: bool,
    pub box_shadow: bool,
    pub background_image: String,
    pub implicit_animated: bool,
    pub safe_area: bool,
}

impl Default for ContainerExtras {
    fn default() -> Self {
        Self { border_style: "Solid".into(), border_sides: [true; 4], min_width: 0.0, min_height: 0.0, max_width: 0.0, max_height: 0.0,
            clip: false, box_shadow: false, background_image: String::new(), implicit_animated: false, safe_area: false }
    }
}

impl Default for ButtonExtras {
    fn default() -> Self {
        Self {
            font_family: String::new(), font_weight: 400, strikethrough: false, line_height: 0.0, letter_spacing: 0.0,
            text_shadows: vec![], text_shadow_colors: vec![], show_loading: true, disable_options: false, disabled_color: ColorRef::None,
            disabled_text_color: ColorRef::None, hover_style: false, hover_color: ColorRef::None, hover_text_color: ColorRef::None,
            hover_border_color: ColorRef::None, hover_elevation: None, disable_preview: false,
            icon_color: ColorRef::None, icon_trailing: false, icon_padding: [0.0; 4],
        }
    }
}

impl TextOverflowMode {
    pub const ALL: [TextOverflowMode; 4] = [TextOverflowMode::Clip, TextOverflowMode::Ellipsis, TextOverflowMode::Fade, TextOverflowMode::Visible];

    pub fn label(self) -> &'static str {
        match self {
            TextOverflowMode::Clip => "Clip",
            TextOverflowMode::Ellipsis => "Ellipsis",
            TextOverflowMode::Fade => "Fade",
            TextOverflowMode::Visible => "Visible",
        }
    }

    pub fn dart(self) -> &'static str {
        match self {
            TextOverflowMode::Clip => "TextOverflow.clip",
            TextOverflowMode::Ellipsis => "TextOverflow.ellipsis",
            TextOverflowMode::Fade => "TextOverflow.fade",
            TextOverflowMode::Visible => "TextOverflow.visible",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum GradientDirection {
    Rtl,
    #[default]
    Ltr,
    Ttb,
    Btt,
}

impl GradientDirection {
    pub const ALL: [GradientDirection; 4] = [GradientDirection::Rtl, GradientDirection::Ltr, GradientDirection::Ttb, GradientDirection::Btt];

    pub fn dart(self) -> &'static str {
        match self {
            GradientDirection::Rtl => "GradientDirection.rtl",
            GradientDirection::Ltr => "GradientDirection.ltr",
            GradientDirection::Ttb => "GradientDirection.ttb",
            GradientDirection::Btt => "GradientDirection.btt",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TextGradient {
    pub colors: Vec<ColorRef>,
    pub direction: GradientDirection,
    pub radial: bool,
    pub radius: f32,
}

impl Default for TextGradient {
    fn default() -> Self {
        TextGradient { colors: vec![ColorRef::theme("Primary"), ColorRef::theme("Secondary")], direction: GradientDirection::Ltr, radial: false, radius: TEXT_GRADIENT_RADIUS }
    }
}

pub const TEXT_GRADIENT_RADIUS: f32 = 1.0;

pub fn set_text_gradient(p: &mut WidgetProps, on: bool) {
    if on {
        *p.auto_size_mut() = false;
        *p.text_gradient_mut() = Some(TextGradient::default());
    } else {
        *p.text_gradient_mut() = None;
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TextAnimation {
    pub duration_ms: f32,
    pub curve: Option<String>,
}

impl Default for TextAnimation {
    fn default() -> Self {
        TextAnimation { duration_ms: TEXT_ANIMATION_MS, curve: None }
    }
}

pub const TEXT_ANIMATION_MS: f32 = 600.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TabBarStyle {
    #[default]
    Indicator,
    Button,
    ToggleButton,
}

impl TabBarStyle {
    pub const ALL: [TabBarStyle; 3] = [TabBarStyle::Indicator, TabBarStyle::Button, TabBarStyle::ToggleButton];

    pub fn label(self) -> &'static str {
        match self {
            TabBarStyle::Indicator => "Indicator",
            TabBarStyle::Button => "Button",
            TabBarStyle::ToggleButton => "Toggle Button",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TabBarSettings {
    pub style: TabBarStyle,
    pub unselected_label_color: ColorRef,
    pub custom_unselected_style: bool,
    pub unselected_style: String,
    pub unselected_family: String,
    pub unselected_weight: u16,
    pub unselected_size: f32,
    pub unselected_line_height: f32,
    pub unselected_letter_spacing: f32,
    pub unselected_align: TextAlignment,
    pub unselected_shadows: Vec<[f32; 3]>,
    pub unselected_overflow: Option<TextOverflowMode>,
    pub label_padding: Option<[f32; 4]>,
    pub indicator_color: ColorRef,
    pub indicator_weight: f32,
    pub fill_color: ColorRef,
    pub idle_fill_color: ColorRef,
    pub border_color: ColorRef,
    pub idle_border_color: ColorRef,
    pub border_width: f32,
    pub border_radius: f32,
    pub elevation: f32,
    pub button_margin: [f32; 4],
    pub padding: [f32; 4],
    pub initial_index: u32,
    pub at_bottom: bool,
    pub scrollable: bool,
    pub alignment: f32,
    pub prevent_swipe: bool,
    pub keep_alive: bool,
    #[serde(skip)]
    pub active: usize,
}

impl Default for TabBarSettings {
    fn default() -> Self {
        TabBarSettings {
            style: TabBarStyle::Indicator,
            unselected_label_color: ColorRef::theme("Secondary Text"),
            custom_unselected_style: true,
            unselected_style: "Title Medium".into(),
            unselected_family: String::new(),
            unselected_weight: 0,
            unselected_size: 0.0,
            unselected_line_height: 0.0,
            unselected_letter_spacing: 0.0,
            unselected_align: TextAlignment::Start,
            unselected_shadows: Vec::new(),
            unselected_overflow: None,
            label_padding: None,
            indicator_color: ColorRef::theme("Primary"),
            indicator_weight: 0.0,
            fill_color: ColorRef::theme("Accent 1"),
            idle_fill_color: ColorRef::theme("Alternate"),
            border_color: ColorRef::theme("Primary"),
            idle_border_color: ColorRef::theme("Alternate"),
            border_width: 2.0,
            border_radius: 8.0,
            elevation: 0.0,
            button_margin: [8.0, 0.0, 8.0, 0.0],
            padding: [0.0; 4],
            initial_index: 0,
            at_bottom: false,
            scrollable: false,
            alignment: 0.0,
            prevent_swipe: false,
            keep_alive: false,
            active: 0,
        }
    }
}

pub fn reaches_component(project: &Project, node: &Node, target: u64) -> bool {
    let mut seen = std::collections::HashSet::new();
    let mut todo = vec![node];
    while let Some(n) = todo.pop() {
        let mut found = false;
        n.walk(&mut |c| {
            if c.kind == Kind::ComponentRef {
                let id = c.props.component();
                if id == target { found = true; }
                if seen.insert(id) {
                    if let Some(component) = project.component(id) { todo.push(&component.root); }
                }
            }
        });
        if found { return true; }
    }
    false
}

pub fn nests_tab_bar(root: &Node, parent: u64, node: &Node) -> bool {
    let mut has_tab_bar = false;
    node.walk(&mut |n| has_tab_bar |= n.kind == Kind::TabBar);
    if !has_tab_bar {
        return false;
    }
    let mut at = Some(parent);
    while let Some(id) = at {
        if root.find(id).is_some_and(|n| n.kind == Kind::TabBar) {
            return true;
        }
        at = root.parent_of(id).map(|(p, _)| p);
    }
    false
}

pub fn tab_bar_parts(n: &Node) -> (Vec<&Node>, Vec<&Node>) {
    let tabs = n.children.iter().step_by(2).collect();
    let pages = n.children.iter().skip(1).step_by(2).collect();
    (tabs, pages)
}

pub fn white_color() -> ColorRef {
    ColorRef::Custom([255, 255, 255, 255])
}

pub fn lays_out_horizontally(n: &Node) -> bool {
    n.kind == Kind::Row || (n.kind == Kind::Flex && n.props.flex_horizontal())
}

pub fn signature_pen_width(p: &WidgetProps) -> f32 {
    if p.pen_stroke_width() > 0.0 { p.pen_stroke_width() } else { 2.0 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trigger {
    OnTap,
    OnDoubleTap,
    OnLongPress,
    OnChanged,
    OnSubmit,
    OnFocusChange,
    OnSelected,
    OnToggledOn,
    OnToggledOff,
    OnCompleted,
    OnPageSwipe,
    OnToggle,
    OnReorder,
    OnScrolledToEnd,
    OnScrolledToStart,
    OnScrollDirectionChanged,
    OnAccept,
    OnDragEnter,
    OnDragExit,
    OnPullToRefresh,
    OnTapDown,
    OnTapUp,
    OnTapCancel,
    OnHorizontalDragDown,
    OnHorizontalDragUpdate,
    OnHorizontalDragEnd,
    OnVerticalDragUpdate,
    OnVerticalDragEnd,
    OnPanUpdate,
    OnHorizontalDragStart,
    OnDataChange,
    Callback(u8),
    OnShortcut(u8),
}

pub const SHORTCUT_LABELS: [&str; 16] = ["On Shortcut Press", "On Shortcut Press 2", "On Shortcut Press 3", "On Shortcut Press 4", "On Shortcut Press 5",
    "On Shortcut Press 6", "On Shortcut Press 7", "On Shortcut Press 8", "On Shortcut Press 9", "On Shortcut Press 10", "On Shortcut Press 11",
    "On Shortcut Press 12", "On Shortcut Press 13", "On Shortcut Press 14", "On Shortcut Press 15", "On Shortcut Press 16"];

pub const CALLBACK_LABELS: [&str; 16] = ["Callback 1", "Callback 2", "Callback 3", "Callback 4", "Callback 5", "Callback 6", "Callback 7", "Callback 8",
    "Callback 9", "Callback 10", "Callback 11", "Callback 12", "Callback 13", "Callback 14", "Callback 15", "Callback 16"];

impl Trigger {
    pub const ALL: [Trigger; 31] = [Trigger::OnTap, Trigger::OnDoubleTap, Trigger::OnLongPress, Trigger::OnChanged,
        Trigger::OnSubmit, Trigger::OnFocusChange, Trigger::OnSelected, Trigger::OnToggledOn, Trigger::OnToggledOff,
        Trigger::OnCompleted, Trigger::OnPageSwipe, Trigger::OnToggle, Trigger::OnReorder,
        Trigger::OnScrolledToEnd, Trigger::OnScrolledToStart, Trigger::OnScrollDirectionChanged, Trigger::OnAccept,
        Trigger::OnDragEnter, Trigger::OnDragExit, Trigger::OnPullToRefresh, Trigger::OnTapDown, Trigger::OnTapUp, Trigger::OnTapCancel,
        Trigger::OnHorizontalDragDown, Trigger::OnHorizontalDragUpdate, Trigger::OnHorizontalDragEnd, Trigger::OnVerticalDragUpdate,
        Trigger::OnVerticalDragEnd, Trigger::OnPanUpdate, Trigger::OnHorizontalDragStart, Trigger::OnDataChange];
    pub const GESTURES: [(Trigger, &'static str, &'static str); 10] = [(Trigger::OnTapDown, "onTapDown", "details"), (Trigger::OnTapUp, "onTapUp", "details"),
        (Trigger::OnTapCancel, "onTapCancel", ""), (Trigger::OnHorizontalDragDown, "onHorizontalDragDown", "details"),
        (Trigger::OnHorizontalDragUpdate, "onHorizontalDragUpdate", "details"), (Trigger::OnHorizontalDragEnd, "onHorizontalDragEnd", "details"),
        (Trigger::OnVerticalDragUpdate, "onVerticalDragUpdate", "details"), (Trigger::OnVerticalDragEnd, "onVerticalDragEnd", "details"),
        (Trigger::OnPanUpdate, "onPanUpdate", "details"), (Trigger::OnHorizontalDragStart, "onHorizontalDragStart", "details")];
    pub fn label(self) -> &'static str {
        match self {
            Trigger::OnTap => "On Tap",
            Trigger::OnDoubleTap => "On Double Tap",
            Trigger::OnLongPress => "On Long Press",
            Trigger::OnChanged => "On Change",
            Trigger::OnSubmit => "On Submit",
            Trigger::OnFocusChange => "On Focus Change",
            Trigger::OnSelected => "On Selected",
            Trigger::OnToggledOn => "On Toggled On",
            Trigger::OnToggledOff => "On Toggled Off",
            Trigger::OnCompleted => "On Completed",
            Trigger::OnPageSwipe => "On Page Swipe",
            Trigger::OnToggle => "On Toggle",
            Trigger::OnReorder => "On Reorder",
            Trigger::OnScrolledToEnd => "On Scrolled To End",
            Trigger::OnScrolledToStart => "On Scrolled To Start",
            Trigger::OnScrollDirectionChanged => "On Scroll Direction Changed",
            Trigger::OnAccept => "On Accept",
            Trigger::OnDragEnter => "On Drag Enter",
            Trigger::OnDragExit => "On Drag Exit",
            Trigger::OnPullToRefresh => "On Pull To Refresh",
            Trigger::OnTapDown => "On Tap Down",
            Trigger::OnTapUp => "On Tap Up",
            Trigger::OnTapCancel => "On Tap Cancel",
            Trigger::OnHorizontalDragDown => "On Horizontal Drag Down",
            Trigger::OnHorizontalDragUpdate => "On Horizontal Drag Update",
            Trigger::OnHorizontalDragEnd => "On Horizontal Drag End",
            Trigger::OnVerticalDragUpdate => "On Vertical Drag Update",
            Trigger::OnVerticalDragEnd => "On Vertical Drag End",
            Trigger::OnPanUpdate => "On Pan Update",
            Trigger::OnHorizontalDragStart => "On Horizontal Drag Start",
            Trigger::OnDataChange => "On Data Change",
            Trigger::Callback(i) => CALLBACK_LABELS[(i.max(1) as usize - 1).min(CALLBACK_LABELS.len() - 1)],
            Trigger::OnShortcut(i) => SHORTCUT_LABELS[(i.max(1) as usize - 1).min(SHORTCUT_LABELS.len() - 1)],
        }
    }

    pub fn from_label(label: &str) -> Option<Trigger> {
        Trigger::ALL.iter().copied().find(|t| t.label() == label)
            .or_else(|| CALLBACK_LABELS.iter().position(|l| *l == label).map(|i| Trigger::Callback(i as u8 + 1)))
            .or_else(|| SHORTCUT_LABELS.iter().position(|l| *l == label).map(|i| Trigger::OnShortcut(i as u8 + 1)))
    }

    pub fn shortcuts(count: usize) -> impl Iterator<Item = Trigger> {
        (1..=count.min(SHORTCUT_LABELS.len())).map(|i| Trigger::OnShortcut(i as u8))
    }

    pub fn callbacks(count: usize) -> impl Iterator<Item = Trigger> {
        (1..=count.min(CALLBACK_LABELS.len())).map(|i| Trigger::Callback(i as u8))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StateOp {
    Set,
    Toggle,
    Increment,
    Decrement,
    Clear,
    AddToList,
    RemoveFromList,
    RemoveAtIndex,
    InsertAtIndex,
    SetAtIndex,
    ClearList,
}

impl StateOp {
    pub const ALL: [StateOp; 11] = [StateOp::Set, StateOp::Toggle, StateOp::Increment, StateOp::Decrement, StateOp::Clear,
        StateOp::AddToList, StateOp::RemoveFromList, StateOp::RemoveAtIndex, StateOp::InsertAtIndex, StateOp::SetAtIndex, StateOp::ClearList];
    pub fn label(self) -> &'static str {
        match self {
            StateOp::Set => "Set Value",
            StateOp::Toggle => "Toggle Value",
            StateOp::Increment => "Increment Value",
            StateOp::Decrement => "Decrement Value",
            StateOp::Clear => "Reset Value",
            StateOp::AddToList => "Add to List",
            StateOp::RemoveFromList => "Remove from List",
            StateOp::RemoveAtIndex => "Remove from Index",
            StateOp::InsertAtIndex => "Insert at Index",
            StateOp::SetAtIndex => "Update Item at Index",
            StateOp::ClearList => "Clear List",
        }
    }
    pub fn is_list_op(self) -> bool {
        matches!(self, StateOp::AddToList | StateOp::RemoveFromList | StateOp::RemoveAtIndex | StateOp::InsertAtIndex | StateOp::SetAtIndex | StateOp::ClearList)
    }
    pub fn needs_index(self) -> bool {
        matches!(self, StateOp::RemoveAtIndex | StateOp::InsertAtIndex | StateOp::SetAtIndex)
    }
    pub fn needs_value(self) -> bool {
        matches!(self, StateOp::Set | StateOp::Increment | StateOp::Decrement | StateOp::AddToList | StateOp::RemoveFromList | StateOp::InsertAtIndex | StateOp::SetAtIndex)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Action {
    NavigateTo { page: u64 },
    NavigateBack,
    ShowSnackBar { message: String, millis: u32 },
    UpdateAppState {
        variable: String,
        op: StateOp,
        value: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        index: String,
    },
    LaunchUrl { url: String },
    Wait { millis: u32 },
    CopyToClipboard { text: String },
    ShowAlertDialog { title: String, message: String },
    ToggleDarkMode,
    Do(ActionCall),
    Conditional {
        condition: Condition,
        then: Vec<Action>,
        #[serde(default)]
        else_ifs: Vec<ElseIf>,
        otherwise: Vec<Action>,
    },
    Loop { condition: Condition, body: Vec<Action> },
    Parallel { branches: Vec<Vec<Action>> },
    TryCatch { body: Vec<Action>, catch: Vec<Action> },
    Terminate,
    LoopBreak,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ActionCall {
    pub kind: String,
    #[serde(default)]
    pub params: BTreeMap<String, String>,
    #[serde(default)]
    pub disabled: bool,
    #[serde(default)]
    pub output: String,
}

impl ActionCall {
    pub fn get(&self, key: &str) -> &str {
        self.params.get(key).map(|s| s.as_str()).unwrap_or("")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CondOp {
    Equal,
    NotEqual,
    Greater,
    Less,
    GreaterOrEqual,
    LessOrEqual,
    IsTrue,
    IsFalse,
    IsSet,
    IsEmpty,
    Contains,
}

impl CondOp {
    pub const ALL: [CondOp; 11] = [
        CondOp::Equal,
        CondOp::NotEqual,
        CondOp::Greater,
        CondOp::Less,
        CondOp::GreaterOrEqual,
        CondOp::LessOrEqual,
        CondOp::IsTrue,
        CondOp::IsFalse,
        CondOp::IsSet,
        CondOp::IsEmpty,
        CondOp::Contains,
    ];
    pub fn label(self) -> &'static str {
        match self {
            CondOp::Equal => "Equal To",
            CondOp::NotEqual => "Not Equal To",
            CondOp::Greater => "Greater Than",
            CondOp::Less => "Less Than",
            CondOp::GreaterOrEqual => "Greater Than or Equal",
            CondOp::LessOrEqual => "Less Than or Equal",
            CondOp::IsTrue => "Is True",
            CondOp::IsFalse => "Is False",
            CondOp::IsSet => "Is Set and Not Empty",
            CondOp::IsEmpty => "Is Empty",
            CondOp::Contains => "Contains",
        }
    }
    pub fn unary(self) -> bool {
        matches!(self, CondOp::IsTrue | CondOp::IsFalse | CondOp::IsSet | CondOp::IsEmpty)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Condition {
    pub left: String,
    pub op: CondOp,
    pub right: String,
    #[serde(default)]
    pub extra: Vec<Condition>,
    #[serde(default)]
    pub any: bool,
}

impl Default for Condition {
    fn default() -> Self {
        Condition { left: String::new(), op: CondOp::IsTrue, right: String::new(), extra: vec![], any: false }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ElseIf {
    pub condition: Condition,
    pub actions: Vec<Action>,
}

impl Action {

    pub fn branches(&self) -> Vec<&Vec<Action>> {
        match self {
            Action::Conditional { then, else_ifs, otherwise, .. } => {
                let mut v = vec![then];
                v.extend(else_ifs.iter().map(|e| &e.actions));
                v.push(otherwise);
                v
            }
            Action::Loop { body, .. } => vec![body],
            Action::Parallel { branches } => branches.iter().collect(),
            Action::TryCatch { body, catch } => vec![body, catch],
            _ => vec![],
        }
    }

    pub fn branch_mut(&mut self, b: usize) -> Option<&mut Vec<Action>> {
        match self {
            Action::Conditional { then, else_ifs, otherwise, .. } => {
                let n = else_ifs.len();
                if b == 0 {
                    Some(then)
                } else if b <= n {
                    else_ifs.get_mut(b - 1).map(|e| &mut e.actions)
                } else if b == n + 1 {
                    Some(otherwise)
                } else {
                    None
                }
            }
            Action::Loop { body, .. } => (b == 0).then_some(body),
            Action::Parallel { branches } => branches.get_mut(b),
            Action::TryCatch { body, catch } => match b {
                0 => Some(body),
                1 => Some(catch),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn templates() -> Vec<Action> {
        vec![
            Action::NavigateTo { page: 0 },
            Action::NavigateBack,
            Action::ShowSnackBar { message: "Saved!".into(), millis: 4000 },
            Action::UpdateAppState { variable: String::new(), op: StateOp::Set, value: String::new(), index: String::new() },
            Action::LaunchUrl { url: "https://example.com".into() },
            Action::Wait { millis: 1000 },
            Action::CopyToClipboard { text: String::new() },
            Action::ShowAlertDialog { title: "Heads up".into(), message: "Something happened.".into() },
            Action::ToggleDarkMode,
        ]
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActionFlow {
    pub trigger: Trigger,
    pub actions: Vec<Action>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Effect {
    Fade,
    Scale,
    Slide,
    Shake,
    Shimmer,
    Blur,
    Rotate,
    Flip,
    Tint,
    Saturate,
    Tilt,
}

impl Effect {
    pub const ALL: [Effect; 11] = [
        Effect::Fade,
        Effect::Scale,
        Effect::Slide,
        Effect::Shake,
        Effect::Shimmer,
        Effect::Blur,
        Effect::Rotate,
        Effect::Flip,
        Effect::Tint,
        Effect::Saturate,
        Effect::Tilt,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Effect::Fade => "Fade",
            Effect::Scale => "Scale",
            Effect::Slide => "Move",
            Effect::Shake => "Shake",
            Effect::Shimmer => "Shimmer",
            Effect::Blur => "Blur",
            Effect::Rotate => "Rotate",
            Effect::Flip => "Flip",
            Effect::Tint => "Tint",
            Effect::Saturate => "Saturate",
            Effect::Tilt => "Tilt",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnimTrigger {
    OnPageLoad,
    OnActionTrigger,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Animation {
    pub trigger: AnimTrigger,
    pub effect: Effect,
    pub delay_ms: u32,
    pub duration_ms: u32,
    #[serde(default)]
    pub settings: inspector::AnimationSettings,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub id: u64,
    pub kind: Kind,
    #[serde(default)]
    pub name: String,
    pub props: WidgetProps,
    pub children: Vec<Node>,
    #[serde(default)]
    pub flows: Vec<ActionFlow>,
    #[serde(default)]
    pub animations: Vec<Animation>,
    #[serde(default)]
    pub inspector: inspector::Inspector,
}

impl Node {
    pub fn with(mut self, f: impl FnOnce(&mut WidgetProps)) -> Node {
        f(&mut self.props);
        self
    }

    pub fn kids(mut self, kids: Vec<Node>) -> Node {
        self.children = kids;
        self
    }

    pub fn on_tap(mut self, a: Action) -> Node {
        self.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![a] });
        self
    }

    pub fn display_name(&self) -> String {
        if self.name.is_empty() { default_name(self.kind).to_string() } else { self.name.clone() }
    }

    pub fn walk(&self, f: &mut dyn FnMut(&Node)) {
        f(self);
        for c in &self.children {
            c.walk(f);
        }
    }

    pub fn any(&self, f: &dyn Fn(&Node) -> bool) -> bool {
        f(self) || self.children.iter().any(|c| c.any(f))
    }

    pub fn walk_mut(&mut self, f: &mut dyn FnMut(&mut Node)) {
        f(self);
        for c in &mut self.children {
            c.walk_mut(f);
        }
    }

    pub fn find(&self, id: u64) -> Option<&Node> {
        if self.id == id {
            return Some(self);
        }
        self.children.iter().find_map(|c| c.find(id))
    }

    pub fn find_mut(&mut self, id: u64) -> Option<&mut Node> {
        if self.id == id {
            return Some(self);
        }
        self.children.iter_mut().find_map(|c| c.find_mut(id))
    }

    pub fn parent_of(&self, id: u64) -> Option<(u64, usize)> {
        for (i, c) in self.children.iter().enumerate() {
            if c.id == id {
                return Some((self.id, i));
            }
            if let Some(r) = c.parent_of(id) {
                return Some(r);
            }
        }
        None
    }

    pub fn remove(&mut self, id: u64) -> Option<Node> {
        if let Some(i) = self.children.iter().position(|c| c.id == id) {
            return Some(self.children.remove(i));
        }
        for c in &mut self.children {
            if let Some(n) = c.remove(id) {
                return Some(n);
            }
        }
        None
    }

    pub fn can_take(&self, kind: Kind) -> bool {
        if kind == Kind::VerticalDivider && self.kind != Kind::Row { return false; }
        if kind == Kind::StickyHeader && !scrolls_vertically(self) { return false; }
        match self.kind {
            Kind::RichText => kind == Kind::RichTextSpan,
            Kind::TabBar | Kind::PaginatedDataTable | Kind::SlidableListTile => false,
            _ => !matches!(kind, Kind::RichTextSpan | Kind::Tab | Kind::DataTableHeader | Kind::SlidableActionWidget) && self.can_take_child(),
        }
    }

    pub fn refusal(&self, kind: Kind) -> Option<String> {
        if self.can_take(kind) {
            None
        } else if kind == Kind::VerticalDivider && self.kind != Kind::Row {
            Some("VerticalDivider can only be added to Row".into())
        } else if kind == Kind::RichTextSpan {
            Some("Text span can not be added to other widgets.".into())
        } else if kind == Kind::StickyHeader {
            Some("StickyHeader can only be added in a widget that is vertically scrollable.".into())
        } else if self.kind == Kind::SlidableListTile || kind == Kind::SlidableActionWidget {
            Some("Add a SlidableActionWidget in the ListTile \"Slidable Properties\"".into())
        } else if self.kind == Kind::PaginatedDataTable || kind == Kind::DataTableHeader {
            Some("Cannot add a widget directly to the Paginated Data Table widget.".into())
        } else if self.kind == Kind::TabBar || kind == Kind::Tab {
            Some("Add a tab in the \"Active Tab\" selector".into())
        } else {
            Some(format!("{} does not accept children.", self.kind.label()))
        }
    }

    pub fn can_take_child(&self) -> bool {
        if self.kind.is_multi_child() {
            true
        } else if self.kind.is_single_child() {
            self.children.is_empty()
        } else {
            false
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AppBar {
    pub title: String,
    pub fill: ColorRef,
    pub text_color: ColorRef,
    pub center_title: bool,
    pub back_button: bool,
    pub elevation: f32,
    #[serde(default = "color_none")]
    pub button_color: ColorRef,
    #[serde(default)]
    pub appbar_height: Option<f32>,
    #[serde(default)]
    pub toolbar_height: Option<f32>,
    #[serde(default)]
    pub title_style: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub template: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub after_body: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_widget: Option<Box<Node>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leading: Option<Box<Node>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<Node>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bottom: Option<Box<Node>>,
    #[serde(default, skip_serializing_if = "page_options::AppBarOptions::is_default")]
    pub options: page_options::AppBarOptions,
}

pub fn color_none() -> ColorRef {
    ColorRef::None
}

impl Default for AppBar {
    fn default() -> Self {
        AppBar {
            title: "Page Title".into(),
            fill: ColorRef::theme("Primary"),
            text_color: ColorRef::Custom([255, 255, 255, 255]),
            center_title: false,
            back_button: false,
            button_color: ColorRef::None,
            appbar_height: None,
            toolbar_height: None,
            elevation: 2.0,
            title_style: String::new(),
            template: String::new(),
            after_body: false,
            title_widget: None,
            leading: None,
            actions: vec![],
            bottom: None,
            options: Default::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NavItem {
    pub label: String,
    pub icon: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NavItemStyle {
    pub always_show: bool,
    pub icon_size: Option<f32>,
    pub different_active_icon: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub active_icon: String,
    pub active_icon_size: Option<f32>,
    pub custom_text_style: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_color: Option<ColorRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_icon_color: Option<ColorRef>,
}

impl NavItemStyle {
    pub fn is_default(&self) -> bool { *self == Self::default() }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SafeAreaEdges {
    pub left: bool,
    pub top: bool,
    pub right: bool,
    pub bottom: bool,
}

impl SafeAreaEdges {
    pub const fn all(enabled: bool) -> Self {
        Self { left: enabled, top: enabled, right: enabled, bottom: enabled }
    }

    pub fn any(self) -> bool { self.left || self.top || self.right || self.bottom }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub id: u64,
    pub name: String,
    pub route: String,
    pub description: String,
    pub background: ColorRef,
    pub app_bar: Option<AppBar>,
    pub nav_item: Option<NavItem>,
    #[serde(default, skip_serializing_if = "NavItemStyle::is_default")]
    pub nav_style: NavItemStyle,
    pub fab: Option<String>,
    pub safe_area: bool,
    #[serde(default)]
    pub safe_area_edges: Option<SafeAreaEdges>,
    #[serde(default)]
    pub opacity: opacity::Opacity,
    pub hide_keyboard_on_tap: bool,
    #[serde(default)]
    pub exclude_background_dismiss_from_accessibility: bool,
    #[serde(default)]
    pub disable_android_back_button: bool,
    #[serde(default)]
    pub disable_resize_to_avoid_bottom_inset: bool,
    pub root: Node,
    #[serde(default)]
    pub on_load: Vec<Action>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_dispose: Vec<Action>,
    #[serde(default)]
    pub params: Vec<Variable>,
    #[serde(default)]
    pub state: Vec<Variable>,
    #[serde(default)]
    pub drawer: bool,
    #[serde(default)]
    pub end_drawer: bool,
    #[serde(default, skip_serializing_if = "page_options::FabOptions::is_default")]
    pub fab_options: page_options::FabOptions,
    #[serde(default, skip_serializing_if = "page_options::DrawerOptions::is_default")]
    pub drawer_options: page_options::DrawerOptions,
    #[serde(default, skip_serializing_if = "page_options::DrawerOptions::is_default")]
    pub end_drawer_options: page_options::DrawerOptions,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub bindings: bindings::Bindings,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub imports: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub extra_properties: String,
}

pub fn default_photo() -> String {
    let seed = (new_id() % 1000) as u32;
    format!("https://picsum.photos/seed/{seed}/600")
}

pub fn default_name(kind: Kind) -> &'static str {
    match kind {
        Kind::PaginatedDataTable => palette_label(kind),
        Kind::SlidableListTile => "ListTile",
        _ => kind.label(),
    }
}

pub fn new_page_root(p: &mut WidgetProps) {
    p.width_mode = SizeMode::Fill;
    p.height_mode = SizeMode::Fill;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Title,
    Leading,
    Action(usize),
    Background,
    Bottom,
    Fab,
    Drawer,
    EndDrawer,
}

impl Page {
    pub fn slots(&self) -> Vec<&Node> {
        self.slots_with().into_iter().map(|(_, n)| n).collect()
    }

    pub fn slots_with(&self) -> Vec<(Slot, &Node)> {
        let mut out = vec![];
        if let Some(bar) = &self.app_bar {
            if let Some(n) = bar.title_widget.as_deref() { out.push((Slot::Title, n)); }
            if let Some(n) = bar.leading.as_deref() { out.push((Slot::Leading, n)); }
            out.extend(bar.actions.iter().enumerate().map(|(i, n)| (Slot::Action(i), n)));
            if let Some(n) = bar.options.background.as_deref() { out.push((Slot::Background, n)); }
            if let Some(n) = bar.bottom.as_deref() { out.push((Slot::Bottom, n)); }
        }
        if let Some(n) = self.fab_options.child.as_ref().filter(|_| self.fab.is_some()) { out.push((Slot::Fab, n)); }
        if let Some(n) = self.drawer_options.child.as_ref().filter(|_| self.drawer) { out.push((Slot::Drawer, n)); }
        if let Some(n) = self.end_drawer_options.child.as_ref().filter(|_| self.end_drawer) { out.push((Slot::EndDrawer, n)); }
        out
    }

    pub fn slots_mut(&mut self) -> Vec<&mut Node> {
        let mut trees = self.trees_mut();
        trees.remove(0);
        trees
    }

    pub fn trees_mut(&mut self) -> Vec<&mut Node> {
        let Page { root, app_bar, fab, fab_options, drawer, drawer_options, end_drawer, end_drawer_options, .. } = self;
        let mut out: Vec<&mut Node> = vec![root];
        if let Some(bar) = app_bar {
            if let Some(n) = bar.title_widget.as_deref_mut() { out.push(n); }
            if let Some(n) = bar.leading.as_deref_mut() { out.push(n); }
            out.extend(bar.actions.iter_mut());
            if let Some(n) = bar.options.background.as_deref_mut() { out.push(n); }
            if let Some(n) = bar.bottom.as_deref_mut() { out.push(n); }
        }
        if fab.is_some() { if let Some(n) = fab_options.child.as_mut() { out.push(n); } }
        if *drawer { if let Some(n) = drawer_options.child.as_mut() { out.push(n); } }
        if *end_drawer { if let Some(n) = end_drawer_options.child.as_mut() { out.push(n); } }
        out
    }

    pub fn find_in_slots(&self, id: u64) -> Option<(Slot, &Node)> {
        self.slots_with().into_iter().find_map(|(slot, root)| root.find(id).map(|n| (slot, n)))
    }

    pub fn find_in_slots_mut(&mut self, id: u64) -> Option<&mut Node> {
        self.slots_mut().into_iter().find_map(|root| root.find_mut(id))
    }

    pub fn remove_from_slots(&mut self, id: u64) -> Option<Node> {
        if let Some(bar) = &mut self.app_bar {
            if bar.leading.as_ref().is_some_and(|n| n.id == id) { return bar.leading.take().map(|b| *b); }
            if bar.bottom.as_ref().is_some_and(|n| n.id == id) { return bar.bottom.take().map(|b| *b); }
            if bar.title_widget.as_ref().is_some_and(|n| n.id == id) { bar.title.clear(); return bar.title_widget.take().map(|b| *b); }
            if let Some(i) = bar.actions.iter().position(|n| n.id == id) { return Some(bar.actions.remove(i)); }
        }
        for o in [&mut self.drawer_options, &mut self.end_drawer_options] {
            if o.child.as_ref().is_some_and(|n| n.id == id) { return o.child.take(); }
        }
        self.slots_mut().into_iter().find_map(|root| root.remove(id))
    }

    pub fn find_any(&self, id: u64) -> Option<&Node> {
        self.root.find(id).or_else(|| self.find_in_slots(id).map(|(_, n)| n))
    }

    pub fn find_any_mut(&mut self, id: u64) -> Option<&mut Node> {
        if self.root.find(id).is_some() { return self.root.find_mut(id); }
        self.find_in_slots_mut(id)
    }

    pub fn walk_all(&self, f: &mut dyn FnMut(&Node)) {
        self.root.walk(&mut |n| f(n));
        for slot in self.slots() { slot.walk(&mut |n| f(n)); }
    }

    pub fn new(name: &str) -> Page {
        Page {
            id: new_id(),
            name: name.to_string(),
            route: route_for(name),
            description: String::new(),
            background: ColorRef::theme("Primary Background"),
            app_bar: None,
            nav_item: None,
            nav_style: NavItemStyle::default(),
            fab: None,
            safe_area: true,
            safe_area_edges: None,
            opacity: Default::default(),
            hide_keyboard_on_tap: true,
            exclude_background_dismiss_from_accessibility: false,
            disable_android_back_button: false,
            disable_resize_to_avoid_bottom_inset: false,
            root: Node::new(Kind::Column).with(new_page_root),
            on_load: vec![],
            on_dispose: vec![],
            params: vec![],
            state: vec![],
            drawer: false,
            end_drawer: false,
            fab_options: Default::default(),
            drawer_options: Default::default(),
            end_drawer_options: Default::default(),
            bindings: Default::default(),
            imports: vec![],
            extra_properties: String::new(),
        }
    }

    pub fn effective_safe_area_edges(&self) -> SafeAreaEdges {
        self.safe_area_edges.unwrap_or_else(|| SafeAreaEdges::all(self.safe_area))
    }

    pub fn set_safe_area_enabled(&mut self, enabled: bool) {
        if let Some(edges) = &mut self.safe_area_edges { *edges = SafeAreaEdges::all(enabled); }
        else { self.safe_area = enabled; }
    }

    pub fn select_safe_area_mode(&mut self, independent: bool) {
        if independent {
            if !self.safe_area_edges.is_some_and(SafeAreaEdges::any) {
                self.safe_area_edges = Some(SafeAreaEdges::all(true));
            }
        } else {
            self.safe_area = true;
            self.safe_area_edges = None;
        }
    }
}

pub fn route_for(name: &str) -> String {
    let mut s = String::from("/");
    let mut first = true;
    for c in name.chars().filter(|c| c.is_alphanumeric()) {
        if first {
            s.extend(c.to_lowercase());
            first = false;
        } else {
            s.push(c);
        }
    }
    s
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Component {
    pub id: u64,
    pub name: String,
    pub root: Node,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VarType {
    String,
    Integer,
    Double,
    Boolean,
    Color,
    DateTime,
    ImagePath,
    DataType,
    Enum,
    ChildWidget,
    CustomClass,
    Action,
    LatLng,
    VideoPath,
    AudioPath,
    DocumentReference,
    Document,
    Json,
    TimestampRange,
    GooglePlace,
    SqliteRow,
    UploadedFile,
    CustomEnum,
    BuiltInEnum,
}

impl VarType {
    pub const ALL: [VarType; 11] = [
        VarType::String,
        VarType::Integer,
        VarType::Double,
        VarType::Boolean,
        VarType::Color,
        VarType::DateTime,
        VarType::LatLng,
        VarType::ImagePath,
        VarType::DataType,
        VarType::Enum,
        VarType::CustomClass,
    ];
    pub fn label(self) -> &'static str {
        match self {
            VarType::String => "String",
            VarType::Integer => "Integer",
            VarType::Double => "Double",
            VarType::Boolean => "Boolean",
            VarType::Color => "Color",
            VarType::DateTime => "DateTime",
            VarType::ImagePath => "ImagePath",
            VarType::DataType => "Data Type",
            VarType::Enum => "Enum",
            VarType::ChildWidget => "Child Widget",
            VarType::CustomClass => "Custom Class",
            VarType::Action => "Action",
            VarType::LatLng => "LatLng",
            VarType::VideoPath => "VideoPath",
            VarType::AudioPath => "AudioPath",
            VarType::DocumentReference => "DocumentReference",
            VarType::Document => "Document",
            VarType::Json => "JSON",
            VarType::TimestampRange => "TimestampRange",
            VarType::GooglePlace => "GooglePlace",
            VarType::SqliteRow => "SQLite Row",
            VarType::UploadedFile => "Uploaded File (Bytes)",
            VarType::CustomEnum => "Custom Enum",
            VarType::BuiltInEnum => "Built-in Enum",
        }
    }
    pub const STATE_TYPES: [(VarType, char); 22] = [
        (VarType::Integer, '\u{e0ef}'), (VarType::Double, '\u{e132}'), (VarType::String, '\u{e198}'), (VarType::ImagePath, '\u{e0f6}'),
        (VarType::VideoPath, '\u{e1a5}'), (VarType::AudioPath, '\u{e55a}'), (VarType::Boolean, '\u{e18b}'), (VarType::Color, '\u{e1dd}'),
        (VarType::DocumentReference, '\u{e0ad}'), (VarType::Document, '\u{e0ad}'), (VarType::DateTime, '\u{e087}'), (VarType::Json, '\u{e36a}'),
        (VarType::TimestampRange, '\u{e2bd}'), (VarType::LatLng, '\u{e111}'), (VarType::GooglePlace, '\u{e468}'), (VarType::Enum, '\u{e36a}'),
        (VarType::DataType, '\u{e36a}'), (VarType::SqliteRow, '\u{e58a}'), (VarType::UploadedFile, '\u{e32a}'), (VarType::CustomClass, '\u{e093}'),
        (VarType::CustomEnum, '\u{e093}'), (VarType::BuiltInEnum, '\u{e36a}'),
    ];
    pub fn state_icon(self) -> char { Self::STATE_TYPES.iter().find(|(t, _)| *t == self).map(|(_, g)| *g).unwrap_or('\u{e198}') }
    pub fn dart(self) -> &'static str {
        match self {
            VarType::String | VarType::ImagePath | VarType::Enum => "String",
            VarType::Integer => "int",
            VarType::Double => "double",
            VarType::Boolean => "bool",
            VarType::Color => "Color",
            VarType::DateTime => "DateTime",
            VarType::DataType | VarType::CustomClass => "dynamic",
            VarType::Action => "Future Function()",
            VarType::ChildWidget => "Widget",
            VarType::LatLng => "LatLng",
            VarType::VideoPath | VarType::AudioPath => "String",
            VarType::TimestampRange => "DateTimeRange",
            VarType::DocumentReference | VarType::Document | VarType::Json | VarType::GooglePlace | VarType::SqliteRow
                | VarType::UploadedFile | VarType::CustomEnum | VarType::BuiltInEnum => "dynamic",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Variable {
    pub name: String,
    pub ty: VarType,
    pub is_list: bool,
    pub default: String,
    pub persisted: bool,
    #[serde(default)]
    pub data_type: String,
    #[serde(default = "variable_required")]
    pub required: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub action_args: Vec<Variable>,
}

pub fn variable_required() -> bool { true }

impl Variable {
    pub fn action_dart(&self) -> String {
        let args: Vec<String> = self.action_args.iter().map(|a| {
            let base = if a.is_list { format!("List<{}>", a.ty.dart()) } else { a.ty.dart().to_string() };
            format!("{base}{} {}", if a.required { "" } else { "?" }, a.name)
        }).collect();
        format!("Future Function({})", args.join(", "))
    }
}

impl Variable {
    pub fn new(name: &str, ty: VarType, default: &str) -> Variable {
        Variable { name: name.into(), ty, is_list: false, default: default.into(), persisted: false, data_type: String::new(), required: true, description: String::new(), action_args: Vec::new() }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DataType {
    pub name: String,
    pub fields: Vec<Variable>,
    #[serde(default)]
    pub folder: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ThemeColor {
    pub name: String,
    pub light: [u8; 4],
    pub dark: [u8; 4],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TextStyleDef {
    pub name: String,
    pub size: f32,
    pub bold: bool,
    pub heading_font: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Theme {
    pub colors: Vec<ThemeColor>,
    pub styles: Vec<TextStyleDef>,
    pub heading_font: String,
    pub body_font: String,
    pub dark_mode_supported: bool,
    #[serde(default)]
    pub widgets: Vec<WidgetTheme>,
    #[serde(default)]
    pub breakpoints: responsive::Breakpoints,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WidgetTheme {
    pub id: u64,
    pub name: String,
    pub kind: Kind,
    pub props: WidgetProps,
}

fn hex(v: u32) -> [u8; 4] {
    [(v >> 16) as u8, (v >> 8) as u8, v as u8, 255]
}

impl Default for Theme {
    fn default() -> Self {
        let c = |n: &str, l: u32, d: u32| ThemeColor { name: n.into(), light: hex(l), dark: hex(d) };
        let mut colors = vec![
            c("Primary", 0x4B39EF, 0x4B39EF),
            c("Secondary", 0x39D2C0, 0x39D2C0),
            c("Tertiary", 0xEE8B60, 0xEE8B60),
            c("Alternate", 0xE0E3E7, 0x262D34),
            c("Primary Text", 0x14181B, 0xFFFFFF),
            c("Secondary Text", 0x57636C, 0x95A1AC),
            c("Primary Background", 0xF1F4F8, 0x1D2428),
            c("Secondary Background", 0xFFFFFF, 0x14181B),
            c("Accent 1", 0x4B39EF, 0x4B39EF),
            c("Accent 2", 0x39D2C0, 0x39D2C0),
            c("Accent 3", 0xEE8B60, 0xEE8B60),
            c("Accent 4", 0xFFFFFF, 0x262D34),
            c("Success", 0x249689, 0x249689),
            c("Error", 0xFF5963, 0xFF5963),
            c("Warning", 0xF9CF58, 0xF9CF58),
            c("Info", 0xFFFFFF, 0xFFFFFF),
        ];
        for (i, a) in [(8usize, 0x4C), (9, 0x4D), (10, 0x4D)] {
            colors[i].light[3] = a;
            colors[i].dark[3] = a;
        }
        colors[11].light = [0xFF, 0xFF, 0xFF, 0xCC];
        colors[11].dark[3] = 0xB3;
        let s = |n: &str, size: f32, bold: bool, h: bool| TextStyleDef { name: n.into(), size, bold, heading_font: h };
        Theme {
            colors,
            styles: vec![
                s("Display Large", 64.0, true, true),
                s("Display Medium", 44.0, true, true),
                s("Display Small", 36.0, true, true),
                s("Headline Large", 32.0, true, true),
                s("Headline Medium", 28.0, true, true),
                s("Headline Small", 24.0, true, true),
                s("Title Large", 20.0, true, true),
                s("Title Medium", 18.0, true, true),
                s("Title Small", 16.0, true, true),
                s("Label Large", 16.0, false, false),
                s("Label Medium", 14.0, false, false),
                s("Label Small", 12.0, false, false),
                s("Body Large", 16.0, false, false),
                s("Body Medium", 14.0, false, false),
                s("Body Small", 12.0, false, false),
            ],
            heading_font: "Inter Tight".into(),
            body_font: "Inter".into(),
            dark_mode_supported: true,
            widgets: vec![],
            breakpoints: Default::default(),
        }
    }
}

impl Theme {
    pub fn color(&self, name: &str, dark: bool) -> [u8; 4] {
        self.colors
            .iter()
            .find(|c| c.name == name)
            .map(|c| if dark { c.dark } else { c.light })
            .unwrap_or([255, 0, 255, 255])
    }

    pub fn style(&self, name: &str) -> TextStyleDef {
        self.styles
            .iter()
            .find(|s| s.name == name)
            .cloned()
            .unwrap_or(TextStyleDef { name: name.into(), size: 14.0, bold: false, heading_font: false })
    }

    pub fn style_default_color(name: &str) -> &'static str {
        if name.starts_with("Label") {
            "Secondary Text"
        } else {
            "Primary Text"
        }
    }
}

pub const PROJECT_FORMAT: u32 = 9;

pub fn first_format() -> u32 { 1 }

pub fn project_from_value(mut v: serde_json::Value) -> Result<Project, String> {
    upgrade(&mut v)?;
    let mut project = project_from_full_value(v)?;
    let rewritten = crate::export::codegen::custom_rewrite::upgrade_project(&mut project);
    project.code_rewrites.extend(rewritten);
    Ok(project)
}

pub fn project_from_full_value(v: serde_json::Value) -> Result<Project, String> {
    match serde_json::from_value::<Project>(v.clone()) {
        Ok(p) => Ok(p),
        Err(e) if e.to_string().starts_with("invalid type: null, expected f") => numbers_written_as_null(&v).ok_or(e.to_string()),
        Err(e) => Err(e.to_string()),
    }
}

pub fn numbers_written_as_null(v: &serde_json::Value) -> Option<Project> {
    let mut text = serde_json::to_string_pretty(v).ok()?;
    for _ in 0..text.matches("null").count() {
        let e = match serde_json::from_str::<Project>(&text) {
            Ok(p) => return Some(p),
            Err(e) if e.to_string().starts_with("invalid type: null, expected f") => e,
            Err(_) => return None,
        };
        let start: usize = text.split_inclusive('\n').take(e.line().saturating_sub(1)).map(str::len).sum();
        let end = start + e.column();
        let at = end.checked_sub(4).filter(|at| text.get(*at..end) == Some("null"))?;
        text.replace_range(at..end, "0.0");
    }
    None
}

pub fn project_from_full_value_listing_unknown(v: serde_json::Value) -> Result<(Project, Vec<String>), String> {
    let mut unknown = vec![];
    let p = serde_ignored::deserialize(v, |path| unknown.push(path.to_string())).map_err(|e: serde_json::Error| e.to_string())?;
    Ok((p, unknown))
}

pub fn project_from_json(text: &str) -> Result<Project, String> {
    project_from_value(serde_json::from_str(text).map_err(|e| e.to_string())?)
}

pub fn project_to_value(p: &Project) -> serde_json::Value {
    let mut v = serde_json::to_value(p).expect("a project is always JSON");
    crate::core::storage::compact_project(&mut v);
    v["format_version"] = PROJECT_FORMAT.into();
    v
}

pub fn project_to_json(p: &Project) -> String {
    serde_json::to_string_pretty(&project_to_value(p)).expect("a project is always JSON")
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Project {
    #[serde(default = "first_format")]
    pub format_version: u32,
    pub name: String,
    pub pages: Vec<Page>,
    pub components: Vec<Component>,
    pub initial_page: u64,
    pub theme: Theme,
    pub app_state: Vec<Variable>,
    #[serde(default)]
    pub constants: Vec<Variable>,
    #[serde(default)]
    pub design_tokens: Vec<Variable>,
    #[serde(default)]
    pub remote_config: Vec<Variable>,
    pub data_types: Vec<DataType>,
    #[serde(default)]
    pub collections: Vec<DataType>,
    #[serde(default)]
    pub custom_code: Vec<sources::SourceFile>,
    pub show_nav_bar: bool,
    pub package_name: String,
    #[serde(default)]
    pub assets: Vec<String>,
    #[serde(default)]
    pub updated: u64,
    #[serde(default)]
    pub enums: Vec<schema::EnumDef>,
    #[serde(default)]
    pub api_calls: Vec<schema::ApiCall>,
    #[serde(default)]
    pub api_groups: Vec<schema::ApiGroup>,
    #[serde(default)]
    pub app_events: Vec<schema::AppEvent>,
    #[serde(default)]
    pub ai_agents: Vec<schema::AiAgent>,
    #[serde(default)]
    pub env_values: Vec<schema::EnvValue>,
    #[serde(default)]
    pub current_env: String,
    #[serde(default)]
    pub test_groups: Vec<schema::TestGroup>,
    #[serde(default)]
    pub test_parameters: Vec<schema::KeyValue>,
    #[serde(default)]
    pub storyboard: BTreeMap<u64, [f32; 2]>,
    #[serde(default)]
    pub storyboard_components: Vec<u64>,
    #[serde(default)]
    pub schema_folders: Vec<String>,
    #[serde(default)]
    pub settings: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub action_blocks: Vec<ActionBlock>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub code_rewrites: Vec<sources::Rewritten>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ActionBlock {
    pub id: u64,
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub params: Vec<Variable>,
    #[serde(default)]
    pub actions: Vec<Action>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<u64>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub callback: bool,
}

impl Project {
    pub fn roots(&self) -> Vec<&Node> {
        let mut out = vec![];
        for p in &self.pages { out.push(&p.root); out.extend(p.slots()); }
        out.extend(self.components.iter().map(|c| &c.root));
        out
    }

    pub fn owned_roots(&self) -> Vec<(u64, &Node)> {
        let mut out = vec![];
        for p in &self.pages { out.push((p.id, &p.root)); out.extend(p.slots().into_iter().map(|n| (p.id, n))); }
        out.extend(self.components.iter().map(|c| (c.id, &c.root)));
        out
    }

    pub fn blank(name: &str) -> Project {
        let mut home = Page::new("HomePage");
        home.app_bar = Some(AppBar { after_body: true, ..AppBar::default() });
        Project {
            format_version: PROJECT_FORMAT,
            name: name.into(),
            initial_page: home.id,
            pages: vec![home],
            components: vec![],
            theme: Theme::default(),
            app_state: vec![],
            constants: vec![],
            design_tokens: vec![],
            remote_config: vec![],
            data_types: vec![],
            collections: vec![],
            custom_code: vec![],
            show_nav_bar: false,
            package_name: package_for(name),
            assets: vec![],
            updated: 0,
            enums: vec![],
            api_calls: vec![],
            api_groups: vec![],
            app_events: vec![],
            ai_agents: vec![],
            env_values: vec![],
            current_env: String::new(),
            test_groups: vec![],
            test_parameters: vec![],
            storyboard: BTreeMap::new(),
            storyboard_components: vec![],
            action_blocks: vec![],
            code_rewrites: vec![],
            schema_folders: vec![],
            settings: BTreeMap::new(),
        }
    }

    pub fn page(&self, id: u64) -> Option<&Page> {
        self.pages.iter().find(|p| p.id == id)
    }

    pub fn page_index(&self, id: u64) -> Option<usize> {
        self.pages.iter().position(|p| p.id == id)
    }

    pub fn component(&self, id: u64) -> Option<&Component> {
        self.components.iter().find(|c| c.id == id)
    }
}

pub fn bundle_id(project: &Project) -> String {
    let tail: String = project.name.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect();
    let tail = if tail.is_empty() { "myapp".to_string() } else { tail };
    crate::core::project_setting::app::PACKAGE_ID.or(project, &format!("com.mycompany.{tail}"))
}

pub fn package_for(name: &str) -> String {
    let mut words: Vec<String> = vec![];
    for part in name.split(|c: char| !c.is_ascii_alphanumeric()).filter(|p| !p.is_empty()) {
        let chars: Vec<char> = part.chars().collect();
        let mut word = String::new();
        for (i, c) in chars.iter().enumerate() {
            let next_lower = chars.get(i + 1).is_some_and(|n| n.is_ascii_lowercase());
            let prev = if i > 0 { Some(chars[i - 1]) } else { None };
            let starts = c.is_ascii_uppercase() && prev.is_some_and(|p| p.is_ascii_lowercase() || p.is_ascii_digit() || (p.is_ascii_uppercase() && next_lower));
            if starts && !word.is_empty() { words.push(std::mem::take(&mut word)); }
            word.push(c.to_ascii_lowercase());
        }
        if !word.is_empty() { words.push(word); }
    }
    let s = words.join("_");
    if s.is_empty() {
        "my_app".into()
    } else if s.starts_with(|c: char| c.is_ascii_digit()) {
        format!("app_{s}")
    } else if crate::core::diagnostics::package_name_error(&s).is_some() {
        format!("{s}_app")
    } else {
        s
    }
}

pub fn project_name_error(name: &str) -> Option<String> {
    let name = name.trim();
    if name.is_empty() {
        return Some("Project name cannot be empty.".into());
    }
    if name.chars().count() < 4 {
        return Some("Project name must be at least 4 characters long.".into());
    }
    if !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return Some("Project name has to start with a letter.".into());
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == ' ') {
        return Some("Name can only have letters, numbers or hyphens.".into());
    }
    let snake = package_for(name);
    if snake.ends_with("_app") && !name.to_ascii_lowercase().replace([' ', '-'], "_").ends_with("_app") {
        let plain = snake.trim_end_matches("_app");
        return Some(if ["flutter", "flutter_test", "flutter_localizations", "flutter_web_plugins", "flutter_driver", "integration_test", "dart"].contains(&plain) {
            format!("Project name cannot be \"{name}\"")
        } else {
            "Project name invalid as it is a reserved keyword in Dart.".into()
        });
    }
    None
}

pub const PAGE_TEMPLATES: &[&str] = &["Blank", "Sign In", "Profile", "List", "Settings", "Detail", "Dashboard"];

pub fn txt(t: &str, style: &str) -> Node {
    Node::new(Kind::Text).with(|p| {
        *p.text_mut() = t.into();
        *p.style_mut() = style.into();
        *p.color_mut() = ColorRef::theme(Theme::style_default_color(style));
    })
}

pub fn pad(n: Node, l: f32, t: f32, r: f32, b: f32) -> Node {
    n.with(|p| p.padding = [l, t, r, b])
}

pub fn col(spacing: f32, kids: Vec<Node>) -> Node {
    Node::new(Kind::Column)
        .with(|p| {
            *p.spacing_mut() = spacing;
            p.width_mode = SizeMode::Fill;
            *p.cross_axis_mut() = CrossAxis::Stretch;
        })
        .kids(kids)
}

pub fn row(kids: Vec<Node>) -> Node {
    Node::new(Kind::Row).with(|p| p.width_mode = SizeMode::Fill).kids(kids)
}

pub fn button(t: &str) -> Node {
    Node::new(Kind::Button).with(|p| {
        *p.text_mut() = t.into();
        p.width_mode = SizeMode::Fill;
        p.height = 48.0;
        *p.radius_mut() = 12.0;
    })
}

pub fn tile(title: &str, sub: &str, icon: &str) -> Node {
    Node::new(Kind::ListTile).with(|p| {
        *p.text_mut() = title.into();
        *p.label_mut() = sub.into();
        *p.icon_mut() = icon.into();
        *p.radius_mut() = 12.0;
    })
}

pub fn page_from_template(template: &str, name: &str) -> Page {
    let mut page = Page::new(name);
    page.app_bar = Some(AppBar { title: name.into(), after_body: true, ..AppBar::default() });
    let body = match template {
        "Sign In" => {
            page.app_bar = None;
            pad(
                col(
                    16.0,
                    vec![
                        txt("Welcome back", "Headline Medium"),
                        txt("Sign in to continue.", "Label Medium"),
                        Node::new(Kind::TextField).with(|p| *p.label_mut() = "Email".into()),
                        Node::new(Kind::TextField).with(|p| {
                            *p.label_mut() = "Password".into();
                            *p.obscure_mut() = true;
                        }),
                        button("Sign In").on_tap(Action::ShowSnackBar { message: "Signed in".into(), millis: 3000 }),
                        txt("Forgot password?", "Label Medium").with(|p| *p.text_align_mut() = TextAlignment::Center),
                    ],
                ),
                24.0,
                80.0,
                24.0,
                24.0,
            )
        }
        "Profile" => pad(
            col(
                12.0,
                vec![
                    Node::new(Kind::CircleImage).with(|p| {
                        p.width = 96.0;
                        p.height = 96.0;
                        *p.image_seed_mut() = 5;
                    }),
                    txt("Alex Doe", "Headline Small"),
                    txt("alex@example.com", "Label Medium"),
                    Node::new(Kind::Divider),
                    tile("Edit profile", "Name, photo and bio", "person"),
                    tile("Notifications", "Choose what you hear about", "notifications"),
                    tile("Log out", "", "logout"),
                ],
            )
            .with(|p| *p.cross_axis_mut() = CrossAxis::Center),
            16.0,
            24.0,
            16.0,
            16.0,
        ),
        "List" => pad(
            Node::new(Kind::ListView)
                .with(|p| {
                    *p.spacing_mut() = 12.0;
                    p.width_mode = SizeMode::Fill;
                })
                .kids(
                    (1..=5)
                        .map(|i| {
                            Node::new(Kind::Card)
                                .with(|p| {
                                    p.width_mode = SizeMode::Fill;
                                    *p.radius_mut() = 12.0;
                                })
                                .kids(vec![row(vec![
                                    Node::new(Kind::Image).with(|p| {
                                        p.width = 64.0;
                                        p.height = 64.0;
                                        *p.image_seed_mut() = i;
                                    }),
                                    pad(
                                        Node::new(Kind::Column)
                                            .with(|p| {
                                                p.flex = 1;
                                                *p.spacing_mut() = 4.0;
                                            })
                                            .kids(vec![
                                                txt(&format!("Item {i}"), "Title Medium"),
                                                txt("A short description", "Label Medium"),
                                            ]),
                                        12.0,
                                        0.0,
                                        0.0,
                                        0.0,
                                    ),
                                    Node::new(Kind::Icon).with(|p| *p.icon_mut() = "chevron_right".into()),
                                ])])
                        })
                        .collect(),
                ),
            16.0,
            16.0,
            16.0,
            16.0,
        ),
        "Settings" => pad(
            col(
                8.0,
                vec![
                    txt("Preferences", "Title Medium"),
                    Node::new(Kind::SwitchListTile).with(|p| {
                        *p.text_mut() = "Dark mode".into();
                        *p.label_mut() = "Use the dark theme".into();
                        *p.checked_mut() = false;
                    }),
                    Node::new(Kind::SwitchListTile).with(|p| {
                        *p.text_mut() = "Notifications".into();
                        *p.label_mut() = "Get updates".into();
                        *p.checked_mut() = true;
                    }),
                    Node::new(Kind::CheckboxListTile).with(|p| {
                        *p.text_mut() = "Newsletter".into();
                        *p.label_mut() = "Once a month".into();
                    }),
                    Node::new(Kind::Slider),
                ],
            ),
            16.0,
            16.0,
            16.0,
            16.0,
        ),
        "Detail" => col(
            0.0,
            vec![
                Node::new(Kind::Image).with(|p| {
                    p.width_mode = SizeMode::Fill;
                    p.height = 260.0;
                    *p.radius_mut() = 0.0;
                    *p.image_seed_mut() = 3;
                }),
                pad(
                    col(
                        8.0,
                        vec![
                            txt("Lakeside cabin", "Headline Medium"),
                            Node::new(Kind::RatingBar).with(|p| *p.value_mut() = 4.0),
                            txt("A quiet place by the water with room for four.", "Body Medium"),
                            button("Book now"),
                        ],
                    ),
                    16.0,
                    16.0,
                    16.0,
                    16.0,
                ),
            ],
        ),
        "Dashboard" => pad(
            col(
                16.0,
                vec![
                    txt("Overview", "Headline Small"),
                    Node::new(Kind::GridView)
                        .with(|p| {
                            *p.columns_mut() = 2;
                            *p.spacing_mut() = 12.0;
                            *p.aspect_mut() = 1.4;
                            p.width_mode = SizeMode::Fill;
                        })
                        .kids(
                            ["Sales", "Visits", "Orders", "Returns"]
                                .iter()
                                .enumerate()
                                .map(|(i, t)| {
                                    Node::new(Kind::Container)
                                        .with(|p| {
                                            p.width_mode = SizeMode::Fill;
                                            p.height_mode = SizeMode::Fill;
                                            *p.radius_mut() = 12.0;
                                            p.padding = [12.0; 4];
                                            *p.align_mut() = Align9::TOP_LEFT;
                                        })
                                        .kids(vec![col(
                                            4.0,
                                            vec![
                                                txt(t, "Label Medium"),
                                                txt(&format!("{}", (i + 1) * 128), "Headline Small"),
                                            ],
                                        )])
                                })
                                .collect(),
                        ),
                    Node::new(Kind::ProgressBar).with(|p| *p.value_mut() = 0.7),
                ],
            ),
            16.0,
            16.0,
            16.0,
            16.0,
        ),
        _ => {
            let mut c = Node::new(Kind::Column);
            c.props.width_mode = SizeMode::Fill;
            c.props.height_mode = SizeMode::Fill;
            *c.props.cross_axis_mut() = CrossAxis::Center;
            c
        }
    };
    page.root = body;
    page.root.props.width_mode = SizeMode::Fill;
    if template != "Blank" {
        page.root.props.height_mode = SizeMode::Fill;
    }
    page
}

pub const PROJECT_TEMPLATES: &[&str] = &["Blank", "Travel App", "Task List", "Shop"];

pub fn project_from_template(template: &str, name: &str) -> Project {
    let mut p = Project::blank(name);
    match template {
        "Travel App" => {
            p.app_state = vec![
                Variable::new("favoriteCount", VarType::Integer, "0"),
                Variable { persisted: true, ..Variable::new("userName", VarType::String, "Traveler") },
                Variable::new("isBooked", VarType::Boolean, "false"),
            ];
            p.data_types = vec![DataType {
                name: "Destination".into(),
                fields: vec![
                    Variable::new("title", VarType::String, ""),
                    Variable::new("nights", VarType::Integer, "1"),
                    Variable::new("price", VarType::Double, "0"),
                    Variable::new("photo", VarType::ImagePath, ""),
                ],
                folder: String::new(),
            }];
            let mut detail = Page::new("DestinationDetails");
            let detail_id = detail.id;
            let mut home = Page::new("HomePage");
            home.app_bar = Some(AppBar { title: "Explore".into(), ..AppBar::default() });
            home.nav_item = Some(NavItem { label: "Home".into(), icon: "home".into() });
            home.root = pad(
                col(
                    14.0,
                    vec![
                        txt("Hi {{userName}}, where to next?", "Title Large"),
                        Node::new(Kind::TextField).with(|p| {
                            *p.label_mut() = "Search destinations".into();
                            *p.icon_mut() = "search".into();
                        }),
                        Node::new(Kind::ChoiceChips).with(|p| {
                            *p.options_mut() = vec!["Beaches".into(), "Cities".into(), "Mountains".into()];
                        }),
                        Node::new(Kind::ListView)
                            .with(|p| {
                                *p.spacing_mut() = 12.0;
                                p.width_mode = SizeMode::Fill;
                            })
                            .kids(
                                [("Harbor town", "3 nights", 2u32), ("Alpine lodge", "5 nights", 4), ("Old quarter", "2 nights", 6)]
                                    .iter()
                                    .map(|(t, s, seed)| {
                                        Node::new(Kind::Card)
                                            .with(|p| {
                                                p.width_mode = SizeMode::Fill;
                                                *p.radius_mut() = 16.0;
                                                p.padding = [10.0; 4];
                                            })
                                            .kids(vec![row(vec![
                                                Node::new(Kind::Image).with(|p| {
                                                    p.width = 72.0;
                                                    p.height = 72.0;
                                                    *p.radius_mut() = 12.0;
                                                    *p.image_seed_mut() = *seed;
                                                }),
                                                pad(
                                                    Node::new(Kind::Column)
                                                        .with(|p| {
                                                            p.flex = 1;
                                                            *p.spacing_mut() = 4.0;
                                                        })
                                                        .kids(vec![txt(t, "Title Medium"), txt(s, "Label Medium")]),
                                                    12.0,
                                                    0.0,
                                                    0.0,
                                                    0.0,
                                                ),
                                                Node::new(Kind::Icon).with(|p| *p.icon_mut() = "chevron_right".into()),
                                            ])])
                                            .on_tap(Action::NavigateTo { page: detail_id })
                                    })
                                    .collect(),
                            ),
                    ],
                ),
                16.0,
                16.0,
                16.0,
                16.0,
            );
            home.root.props.height_mode = SizeMode::Fill;

            detail.root = Node::new(Kind::Column)
                .with(|p| {
                    p.width_mode = SizeMode::Fill;
                    p.height_mode = SizeMode::Fill;
                    *p.cross_axis_mut() = CrossAxis::Stretch;
                })
                .kids(vec![
                    Node::new(Kind::Stack)
                        .with(|p| {
                            p.width_mode = SizeMode::Fill;
                        })
                        .kids(vec![
                            Node::new(Kind::Image).with(|p| {
                                p.width_mode = SizeMode::Fill;
                                p.height = 340.0;
                                *p.radius_mut() = 0.0;
                                *p.image_seed_mut() = 4;
                            }),
                            pad(
                                row(vec![
                                    Node::new(Kind::IconButton)
                                        .with(|p| {
                                            *p.icon_mut() = "arrow_back".into();
                                            *p.fill_mut() = ColorRef::Custom([0, 0, 0, 80]);
                                        })
                                        .on_tap(Action::NavigateBack),
                                    Node::new(Kind::Spacer),
                                    Node::new(Kind::IconButton)
                                        .with(|p| {
                                            *p.icon_mut() = "favorite_border".into();
                                            *p.fill_mut() = ColorRef::Custom([0, 0, 0, 80]);
                                        })
                                        .on_tap(Action::UpdateAppState {
                                            variable: "favoriteCount".into(),
                                            op: StateOp::Increment,
                                            value: "1".into(),
                                            index: String::new(),
                                        }),
                                ]),
                                16.0,
                                48.0,
                                16.0,
                                0.0,
                            ),
                        ]),
                    pad(
                        col(
                            10.0,
                            vec![
                                row(vec![
                                    txt("Alpine lodge", "Headline Medium").with(|p| p.flex = 1),
                                    Node::new(Kind::Badge).with(|p| *p.text_mut() = "$220".into()),
                                ]),
                                txt("5 night stay", "Title Medium"),
                                Node::new(Kind::RatingBar).with(|p| *p.value_mut() = 4.0),
                                txt("Description", "Label Medium"),
                                txt(
                                    "Wake up to quiet hills, walk the trails and come back to a warm fire. Saved {{favoriteCount}} times.",
                                    "Body Medium",
                                ),
                                button("Reserve").on_tap(Action::UpdateAppState {
                                    variable: "isBooked".into(),
                                    op: StateOp::Set,
                                    value: "true".into(),
                                    index: String::new(),
                                }),
                            ],
                        ),
                        20.0,
                        20.0,
                        20.0,
                        20.0,
                    ),
                ]);
            detail.root.walk_mut(&mut |n| {
                if n.kind == Kind::Button && n.props.text() == "Reserve" {
                    n.flows[0].actions.push(Action::ShowSnackBar { message: "Booked!".into(), millis: 3000 });
                }
            });
            let mut profile = page_from_template("Profile", "ProfilePage");
            profile.nav_item = Some(NavItem { label: "Profile".into(), icon: "person".into() });
            let mut saved = page_from_template("List", "SavedPage");
            saved.nav_item = Some(NavItem { label: "Saved".into(), icon: "favorite".into() });
            p.initial_page = home.id;
            p.pages = vec![home, saved, profile, detail];
            p.show_nav_bar = true;
            p.components = vec![Component {
                id: new_id(),
                name: "PriceTag".into(),
                root: Node::new(Kind::Container)
                    .with(|p| {
                        p.width_mode = SizeMode::Auto;
                        p.height_mode = SizeMode::Auto;
                        *p.radius_mut() = 8.0;
                        p.padding = [10.0, 6.0, 10.0, 6.0];
                    })
                    .kids(vec![txt("$99", "Label Large")]),
            }];
        }
        "Task List" => {
            p.app_state = vec![Variable::new("doneCount", VarType::Integer, "0")];
            let mut home = page_from_template("Settings", "TasksPage");
            home.app_bar = Some(AppBar { title: "My Tasks".into(), ..AppBar::default() });
            home.root = pad(
                col(
                    8.0,
                    vec![
                        txt("{{doneCount}} done today", "Title Medium"),
                        Node::new(Kind::CheckboxListTile).with(|p| {
                            *p.text_mut() = "Buy groceries".into();
                            *p.label_mut() = "Today".into();
                        }),
                        Node::new(Kind::CheckboxListTile).with(|p| {
                            *p.text_mut() = "Call the plumber".into();
                            *p.label_mut() = "Tomorrow".into();
                        }),
                        Node::new(Kind::CheckboxListTile).with(|p| {
                            *p.text_mut() = "Plan weekend".into();
                            *p.label_mut() = "Friday".into();
                        }),
                        button("Mark one done").on_tap(Action::UpdateAppState {
                            variable: "doneCount".into(),
                            op: StateOp::Increment,
                            value: "1".into(),
                            index: String::new(),
                        }),
                    ],
                ),
                16.0,
                16.0,
                16.0,
                16.0,
            );
            home.root.props.height_mode = SizeMode::Fill;
            p.initial_page = home.id;
            p.pages = vec![home];
        }
        "Shop" => {
            let home = page_from_template("Dashboard", "ShopHome");
            let list = page_from_template("List", "Products");
            let detail = page_from_template("Detail", "ProductDetail");
            p.initial_page = home.id;
            p.pages = vec![home, list, detail];
        }
        _ => {}
    }
    p
}

#[cfg(test)]
mod format_tests {
    use super::*;

    #[test]
    fn a_file_without_a_format_number_is_format_1() {
        let mut v = serde_json::to_value(Project::blank("Old")).unwrap();
        v.as_object_mut().unwrap().remove("format_version");
        let p = project_from_value(v).unwrap();
        assert_eq!(p.format_version, PROJECT_FORMAT);
        assert_eq!(p.name, "Old");
    }

    #[test]
    fn a_newer_format_is_refused_with_a_message() {
        let mut v = serde_json::to_value(Project::blank("New")).unwrap();
        v["format_version"] = (PROJECT_FORMAT + 1).into();
        assert!(project_from_value(v).unwrap_err().contains("newer version of FullApp"));
    }
}

#[cfg(test)]
mod infinity_tests {
    use super::*;

    #[test]
    fn an_infinite_table_size_survives_saving() {
        let mut p = Project::blank("Table");
        let mut t = Node::new(Kind::PaginatedDataTable);
        t.props.data_table_mut().table_width = Some(f32::INFINITY);
        t.props.data_table_mut().min_width = Some(f32::INFINITY);
        t.props.data_table_mut().table_height = Some(300.0);
        p.pages[0].root.children.push(t);
        let saved = serde_json::to_string(&p).unwrap();
        assert!(saved.contains("\"table_width\":\"infinity\""), "{saved}");
        assert_eq!(project_from_json(&saved).unwrap(), p);
    }

    #[test]
    fn an_infinite_container_size_saves_and_opens_again() {
        let mut p = Project::blank("Infinity");
        let mut c = Node::new(Kind::Container);
        c.props.container_mut().max_width = f32::INFINITY;
        c.props.container_mut().min_height = 40.0;
        p.pages[0].root.children.push(c);
        let saved = serde_json::to_string(&p).unwrap();
        assert!(saved.contains("\"max_width\":\"infinity\""), "{saved}");
        let opened = project_from_json(&saved).unwrap();
        assert_eq!(opened, p);
        let old = saved.replace("\"max_width\":\"infinity\"", "\"max_width\":null");
        assert_eq!(project_from_json(&old).unwrap(), p);
    }

    #[test]
    fn a_project_saved_with_a_number_that_isn_t_finite_opens_again() {
        let mut p = Project::blank("Huge");
        let mut t = Node::new(Kind::Text);
        t.props.padding = [f32::INFINITY, 4.0, f32::NAN, 2.0];
        p.pages[0].root.children.push(t);
        let saved = project_to_json(&p);
        let opened = project_from_json(&saved).expect("the saved project opens");
        assert_eq!(opened.pages[0].root.children[0].props.padding, [0.0, 4.0, 0.0, 2.0]);
        assert_eq!(opened.pages[0].app_bar, p.pages[0].app_bar);
    }
}
