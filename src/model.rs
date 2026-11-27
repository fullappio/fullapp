//! Project data: pages, widget trees, theme, app state, data types and actions.
//! Values follow MECHANICS.md (sources and estimates are listed there).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
mod props;
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(not(test))]
static NEXT_ID: AtomicU64 = AtomicU64::new(1);
/// Tests write ids by hand (a span 4265, a T6 block 519000…) beside widgets made with `new_id`, from this counter
/// shared by every test running in parallel: when the others had brought it to 4265 just as a fixture made its
/// RichText, two widgets had that id and the panel shown was the wrong one (`a_bound_span_shows_its_variables`
/// failed now and then on a loaded machine). The counter starts above every hand-written id.
#[cfg(test)]
static NEXT_ID: AtomicU64 = AtomicU64::new(1 << 32);

pub fn new_id() -> u64 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

/// Restarts the ids at `next`: the marketplace's parity check imports a template twice, by two paths, and compares
/// the projects (crate::marketplace_import::parity).
pub fn restart_ids(next: u64) {
    NEXT_ID.store(next, Ordering::Relaxed);
}

/// Ids made from now on are at least `min`: told apart from the numbers of a project's values (crate::conformity).
pub fn ids_from(min: u64) {
    NEXT_ID.fetch_max(min, Ordering::Relaxed);
}

/// Make sure freshly made ids never collide with ids loaded from disk.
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

// ---------------------------------------------------------------- widgets

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Kind {
    // Layout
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
    // Base elements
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
    // Form elements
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
    // Utility
    Tooltip,
    Timer,
    ToggleIcon,
    ListTile,
    // A placed component instance
    ComponentRef,
    CustomWidget,
    // Additional supported kinds; some legacy kinds are no longer offered in the palette.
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
    // Base elements
    RichText,
    /// FFRichTextSpanClass: one span of a RichText, never in the palette (allowedParents 0x121c778).
    RichTextSpan,
    Markdown,
    HtmlView,
    Chart,
    Calendar,
    DataTable,
    PaginatedDataTable,
    /// FFFlexClass: a Row or a Column chosen by "Is Horizontal" (0xd39f5c).
    Flex,
    /// FFShaderWrapperClass: a material_palette effect drawn over its child (0x473dfc).
    ShaderWrapper,
    /// FFShaderFillClass: a material_palette effect filling its size (0x46fee4).
    ShaderFill,
    /// FFTabClass: one tab of a TabBar, never in the palette (allowedParents 0x121c908).
    Tab,
    /// FFDataTableHeader: one column header of a Paginated Data Table (allowedParents 0x121c59c).
    DataTableHeader,
    /// FFSlidableActionWidget: one action revealed by sliding a ListTile (allowedParents 0x121c820).
    SlidableActionWidget,
    /// FFChildSlotClass: where a component shows one of its Child Widget parameters; its
    /// `label` is the parameter's name.
    ChildSlot,
    Barcode,
    LottieAnimation,
    RiveAnimation,
    MediaDisplay,
    PlaceholderWidget,
    SlidableListTile,
    // Form elements
    CheckboxGroup,
    Signature,
    CreditCardForm,
    LanguageSelector,
    PlacePicker,
    // Media and maps
    VideoPlayer,
    AudioPlayer,
    YoutubePlayer,
    WebView,
    PdfViewer,
    GoogleMap,
    StaticMap,
    MuxBroadcast,
    AdBanner,
    // Chat and AI
    ChatPage,
    ChatPreview,
    GenUIChat,
}

pub struct Category {
    pub name: &'static str,
    pub kinds: &'static [Kind],
}

/// Implemented entries from the original palette constructor lists, in their original order.
/// See evidence/widget-catalog-alignment/catalog-reference.json.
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

/// A widget's name on its palette tile, where the original's differs from the widget's own
/// (panels/01-palette/18-list-scroll-*: "DataTable", "Counter Button").
pub fn palette_label(kind: Kind) -> &'static str {
    match kind {
        Kind::PaginatedDataTable => "DataTable",
        Kind::CountController => "Counter Button",
        Kind::Form => "Form Validation",
        Kind::GenUIChat => "GenUI Chat",
        _ => kind.label(),
    }
}

/// Count real available kinds once, including when they appear in multiple sections.
/// The widget palette's search: the original's named-item text_search scorer (palette_search.rs:
/// Jaro-Winkler over five terms, threshold 2.0). Lower is better; None when it doesn't match.
/// The original also searches aliases this rebuild doesn't have (panels/01-palette/queries.json:
/// "swit" tops ToggleIcon and Checkbox, "zzqx" finds MuxBroadcast).
pub fn palette_score(label: &str, query: &str) -> Option<f64> {
    let query = query.trim();
    if query.is_empty() { return Some(0.0); }
    let aliases = PALETTE_ALIASES.iter().find(|(l, _)| *l == label).map(|(_, a)| *a).unwrap_or(&[]);
    let score = std::iter::once(label).chain(aliases.iter().copied())
        .map(|term| crate::palette_search::named_score(term, query)).fold(f64::INFINITY, f64::min);
    (score < crate::palette_search::MATCH_THRESHOLD).then_some(score)
}

/// Other names the original's palette search finds widgets by, inferred from 16 searches typed in
/// it (panels/01-palette/queries.json: "switch" and "toggle" top Checkbox, Switch and ToggleIcon;
/// "draw" finds Signature; "zzqx" and "mux" find MuxBroadcast; "mux" then ChoiceChips and
/// CheckboxGroup; "list" CheckboxGroup; "imag" StaticMap; "but" Counter Button). With them the
/// scorer gives the original's three top results on 14 of the 16 searches; "dr" and "live" differ
/// only in how ties are ordered. Inferred: the original's own list of these names wasn't found.
///
/// FlutterFlow Studio 7.2.44 (widgets/01-palette/89-recherche-button): « Button » finds ToggleIcon after IconButton,
/// and Checkbox, Switch, CheckboxListTile, SwitchListTile after RadioButton and Counter Button (which no longer ranks
/// with Button itself): button names that only contain the word, longer than the widgets' own.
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
];

pub fn palette_widget_count(query: &str) -> usize {
    PALETTE.iter().flat_map(|section| section.kinds.iter().copied())
        .filter(|kind| palette_score(palette_label(*kind), query).is_some())
        .collect::<std::collections::HashSet<_>>().len()
}

pub fn page_element_matches(label: &str, query: &str) -> bool {
    // The tiles read FAB and EndDrawer (panels/01-palette/39-search-fab); they are what's scored.
    let tile = match label { "FloatingActionButton" => "FAB", "End Drawer" => "EndDrawer", other => other };
    // The FAB is found by its whole name too (01-palette/89-recherche-button: « Button » lists FAB under PAGE ELEMENTS).
    palette_score(tile, query).is_some() || (label == "FloatingActionButton" && palette_score(label, query).is_some())
}

pub fn palette_summary(query: &str) -> String {
    let widgets = palette_widget_count(query);
    let pages = PAGE_ELEMENTS.iter().filter(|label| page_element_matches(label, query)).count();
    format!("{widgets} widget{} · {pages} page element{}",
        if widgets == 1 { "" } else { "s" }, if pages == 1 { "" } else { "s" })
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Container => "Container",
            Kind::Row => "Row",
            Kind::Flex => "Flex",
            Kind::ShaderWrapper => "ShaderWrapper",
            Kind::ShaderFill => "ShaderFill",
            Kind::Column => "Column",
            Kind::Stack => "Stack",
            Kind::Card => "Card",
            Kind::ListView => "ListView",
            Kind::GridView => "GridView",
            Kind::Wrap => "Wrap",
            Kind::Spacer => "Spacer",
            Kind::PageView => "PageView",
            Kind::TabBar => "TabBar",
            Kind::Expandable => "Expandable",
            Kind::Text => "Text",
            Kind::Image => "Image",
            Kind::CircleImage => "CircleImage",
            Kind::Icon => "Icon",
            Kind::Button => "Button",
            Kind::IconButton => "IconButton",
            Kind::Divider => "Divider",
            Kind::VerticalDivider => "VerticalDivider",
            Kind::ProgressBar => "ProgressBar",
            Kind::Badge => "Badge",
            Kind::TextField => "TextField",
            Kind::Checkbox => "Checkbox",
            Kind::CheckboxListTile => "CheckboxListTile",
            Kind::Switch => "Switch",
            Kind::SwitchListTile => "SwitchListTile",
            Kind::Slider => "Slider",
            Kind::DropDown => "DropDown",
            Kind::RadioButton => "RadioButton",
            Kind::ChoiceChips => "ChoiceChips",
            Kind::RatingBar => "RatingBar",
            Kind::CountController => "CountController",
            Kind::PinCode => "PinCode",
            Kind::Tooltip => "Tooltip",
            Kind::Timer => "Timer",
            Kind::ToggleIcon => "ToggleIcon",
            Kind::ListTile => "ListTile",
            Kind::ComponentRef => "Component",
            Kind::CustomWidget => "Custom Widget",
            other => crate::extra::label(other),
        }
    }

    /// Original FlutterFlow glyph together with its required font family.
    pub fn icon(self) -> crate::widget_icons::WidgetIcon {
        crate::widget_icons::for_kind(self)
    }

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

/// One of nine alignments (x, y) in -1..=1.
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

/// A colour: one of the theme's named colours, or a custom value.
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

/// One field's rules in a Form (FlutterFlow's `Form.validations[]`: Form Validation › each field of the form), kept
/// on the Form (spec "validations", `crate::form_validation`): the field, Required and its message, the minimum and
/// maximum number of characters and their messages, a rule (Email, Username, Website, Custom with its regular
/// expression) and its message; a DropDown's or a PinCode's « nothing chosen » message; a date or a file that must be
/// chosen, and the actions run when a choice is missing.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FieldValidation {
    /// The field's widget id.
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
    /// "" (none), "Email", "Username", "Website" or "Custom".
    #[serde(skip_serializing_if = "String::is_empty")]
    pub rule: String,
    /// The Custom rule's regular expression.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub regex: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub invalid_message: String,
    /// A DropDown's « Please choose an option » (FlutterFlow's `selectedOptionFailMsg`).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub option_message: String,
    /// What the rule checks when it isn't a field's value (FlutterFlow's `datePicker` and `uploadData` rules):
    /// "date" (a date its widget's Date/Time Picker chose), "upload" (a file its widget's Upload Media uploaded); ""
    /// for a field's value (crate::form_validation::DATE, UPLOAD).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub check: String,
    /// The actions run when the rule fails, before Validate Form gives false (FlutterFlow's
    /// `onValidationError.actionOnError`: a snack bar, a custom action…): a DropDown's, a date's, an upload's.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub on_error: Vec<Action>,
}

/// Settings of the captured form and display widgets (right/checkbox, switch, slider, divider,
/// progressbar, image, circleimage, iconbutton, dropdown, radiobutton).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FormExtras {
    // Checkbox
    pub check_border_color: ColorRef,
    pub check_color: ColorRef,
    pub check_radius: f32,
    pub circular_check: bool,
    /// "Dense" or "Standard".
    pub density: String,
    // Switch
    pub active_track_color: ColorRef,
    pub inactive_track_color: ColorRef,
    pub inactive_thumb_color: ColorRef,
    // Slider
    pub step: Option<f32>,
    pub inactive_color: ColorRef,
    pub show_value: bool,
    pub round_value: bool,
    pub decimals: u8,
    pub disabled: bool,
    // Divider
    pub indent: Option<f32>,
    pub end_indent: Option<f32>,
    pub line_width: Option<f32>,
    // ProgressBar
    pub diameter: f32,
    pub start_angle: Option<f32>,
    pub animate: bool,
    // Image
    pub cached: bool,
    pub error_image: bool,
    pub expandable: bool,
    pub hero: bool,
    pub image_align: Align9,
    // DropDown / RadioButton
    pub initial_option: String,
    // IconButton
    pub loading: bool,
    // RatingBar
    pub interactive: bool,
    pub unrated_color: ColorRef,
    pub icon_padding: [f32; 4],
    pub vertical: bool,
    // CountController
    pub count_min: Option<f32>,
    pub count_max: Option<f32>,
    pub decrement_icon: String,
    pub decrement_color: ColorRef,
    pub increment_icon: String,
    pub increment_color: ColorRef,
    pub control_icon_size: f32,
    pub disabled_icon_color: ColorRef,
    pub content_padding: [f32; 4],
    // Badge
    pub show_badge: bool,
    pub badge_start: bool,
    pub badge_padding: [f32; 4],
    // Timer
    pub count_up: bool,
    pub timer_format: String,
    pub update_interval_ms: f32,
    // ToggleIcon: the off icon (empty = the on icon's outlined form), its size and colour.
    pub off_icon: String,
    pub off_icon_size: Option<f32>,
    pub off_icon_color: ColorRef,
    // Wrap
    pub run_spacing: f32,
    pub wrap_vertical: bool,
    pub wrap_alignment: String,
    pub run_alignment: String,
    pub wrap_cross: String,
    pub vertical_up: bool,
    pub clip: String,
    // GridView
    pub main_spacing: Option<f32>,
    pub grid_horizontal: bool,
    // Blur
    pub sigma_y: Option<f32>,
    pub apply_blur: bool,
    pub backdrop: bool,
    // Tooltip
    pub tooltip_trigger: String,
    pub prefer_above: bool,
    // Markdown
    pub selectable: bool,
    // Switch / Checkbox and their list tiles: "Switch / Checkbox Disable Options" (round13/switch,
    // checkbox, checkboxlisttile, swlt). The condition is the "disabled" binding (Boolean).
    pub disable_options: bool,
    /// "Preview in UI Builder": the canvas draws the disabled look.
    pub disable_preview: bool,
    /// Switch: Disabled Active (Thumb) Color, Disabled Active Track Color, Disabled Inactive
    /// Track Color, Disabled Inactive Thumb Color. Checkbox: [0] is the Disabled Check Color.
    pub disabled_colors: [ColorRef; 4],
    /// Switch, SwitchListTile, Slider: "Platform Type" Android (Material) instead of Adaptive
    /// (the default, round13/platform).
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

/// A text style edited in full (the list tiles' Title and Subtitle): theme style, family ("" =
/// the style's: Primary Family for display, headline and title styles, Secondary Family for the
/// others), weight (0 = the style's), styling, size (0 = the style's), colour, line height,
/// letter spacing, align, shadows and overflow replacement.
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

/// Switch / Checkbox list tiles (round13/swlt, right/checkboxlisttile): Content Padding, Border
/// Radius (start-top, end-top, start-bottom, end-bottom), Dense, Leading, and the Title and
/// Subtitle styles (Title Large / Primary Text, Label Medium / Secondary Text).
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

/// One chip look of ChoiceChips ("Selected / Unselected Chip Style" on the capture).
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
    /// Label Padding: start, top, end, bottom.
    pub padding: [f32; 4],
    /// "Selected / Unselected Text Style" (right/strips/choicechips).
    pub text: TextLook,
}

impl Default for ChipLook {
    fn default() -> Self {
        Self { color: ColorRef::None, icon_color: ColorRef::None, icon_size: None, elevation: 0.0, border_color: ColorRef::None, border_width: None, radius: 8.0, padding: [12.0, 8.0, 12.0, 8.0],
            text: TextLook::new("Body Medium", "Info") }
    }
}

/// ChoiceChips settings of the capture besides the options and the selected colour (fill).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChipsExtras {
    pub initial_option: String,
    pub multiselect: bool,
    pub require_selection: bool,
    pub row_spacing: Option<f32>,
    /// Wrap alignment: Start, Center, End, Space Between, Space Around, Space Evenly.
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

/// TextField settings of the live capture (right/textfield): Initial Value, Align Label With
/// Hint and the Input Decoration Properties.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TextFieldExtras {
    pub initial_value: String,
    pub align_label_with_hint: bool,
    /// "Outline" (also empty), "Underline" or "None".
    pub border_type: String,
    /// Filled is on unless this is set (the capture's default).
    pub not_filled: bool,
    pub focus_border_color: ColorRef,
    pub error_border_color: ColorRef,
    pub hover_color: ColorRef,
    /// Content Padding: start, top, end, bottom; all zero means Flutter's default.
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

/// "ListView Properties" (FFListViewClass.internalPropertyEditors 0xd62f48): "Reorderable",
/// "Drag Handle" with its component, and "Start at End".
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ListViewSettings {
    pub reorderable: bool,
    pub drag_handle: DragHandle,
    /// The component used as the handle when the drag handle is Custom (0 = none).
    pub drag_component: u64,
    pub start_at_end: bool,
    /// "List Separator Type" (FFListSeparatorType; COMPONENT = 1).
    pub separator: SeparatorType,
    /// The separator component and its "Width" / "Height" (None = null).
    pub separator_component: u64,
    pub separator_width: Option<f32>,
    pub separator_height: Option<f32>,
    /// "Apply to Start & End": the spacing also pads the start and end of the list.
    pub apply_to_start_end: bool,
    /// "Start Spacing" / "End Spacing", shown while Apply to Start & End is off.
    pub start_spacing: Option<f32>,
    pub end_spacing: Option<f32>,
    /// "Empty List Widget" (capture right/listview/lv-empty*.png): shown instead of an empty
    /// generated list. Widget Type is "Component" (empty string too) or "Image".
    pub show_empty: bool,
    pub empty_kind: String,
    pub empty_component: u64,
    /// The values given to the Empty List Widget component's parameters (by name), as an instance's.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub empty_args: BTreeMap<String, crate::bindings::Input>,
    pub empty_image: String,
    pub empty_view_in_builder: bool,
    pub empty_width: Option<f32>,
    pub empty_height: Option<f32>,
    pub empty_center: bool,
}

/// FFListView.FFListSeparatorType: fixed spacing or a component. The labels follow the help
/// text "Whether to separate items with fixed spacing or with a custom component."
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

/// A ListView's axis (Additional Properties "scrollDirection").
pub fn list_horizontal(n: &Node) -> bool {
    n.inspector.widget_fields.get("scrollDirection").is_some_and(|input| input.value == "horizontal")
}

/// Whether a widget scrolls vertically: the parents a StickyHeader may go in (60-stickyheader/00: refused in a
/// Column, added in a ListView; the original's message, « StickyHeader can only be added in a widget that is
/// vertically scrollable. »).
pub fn scrolls_vertically(n: &Node) -> bool {
    matches!(n.kind, Kind::ListView | Kind::GridView | Kind::StaggeredView) && !list_horizontal(n)
}

/// _isSeparatorComponentSetAndValid (0x45e4e8): a list that isn't reorderable, set to a
/// component separator whose component exists.
pub fn list_separator_component<'a>(project: &'a Project, n: &Node) -> Option<&'a Component> {
    let lv = n.props.list_view();
    if n.kind != Kind::ListView || lv.reorderable || lv.separator != SeparatorType::Component {
        return None;
    }
    project.component(lv.separator_component)
}

/// The padding before the first and after the last item (ListViewCodeGen 0x45b400): the
/// spacing on both ends with Apply to Start & End (unless a component separates the items),
/// else Start Spacing and End Spacing.
pub fn list_padding(project: &Project, n: &Node) -> (f32, f32) {
    let lv = n.props.list_view();
    if lv.apply_to_start_end && list_separator_component(project, n).is_none() {
        (n.props.spacing(), n.props.spacing())
    } else {
        (lv.start_spacing.unwrap_or(0.0), lv.end_spacing.unwrap_or(0.0))
    }
}

/// FFListViewDragMode: DEFAULT_HANDLE, WHOLE_ITEM, CUSTOM_WIDGET. The labels are the ones
/// the "Drag Handle" help text uses.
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

/// FFScrollPhysics (Unset, BOUNCING, CLAMPING, NEVER, ALWAYS).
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

    /// The physics class generateInternalCodeFlex writes (0x4457a0-0x445810).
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

/// "Scrollable" (ScrollableProperty 0x24bfb7c), Column "Primary", "Scroll Physics" and
/// "Use Intrinsic Width / Height" (FFColumnClass 0xcebf74, FFRowClass 0xe12c10, FFFlexClass
/// 0xd39f5c). A new Column is created with one switch on (defaultProto 0xee3340), taken as
/// Primary since a new Column does not scroll.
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

/// FFCarousel fields (FFCarouselClass.internalPropertyEditors 0xccb064) with the defaults
/// of its default proto (0xee1010): initial index 1, loop on, items not centred, auto play
/// off with an 800 ms transition and a 4000 ms delay, no replay, horizontal. The viewport
/// fraction and shrink factor are boxed pool Doubles (estimated).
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

/// FFPageView fields (FFPageViewClass.internalPropertyEditors 0xd6c26c). The indicator
/// colours (ACCENT_1 inactive, PRIMARY active) and the horizontal axis come from the default
/// proto (0xee8484); its sizes, alignment and paddings are boxed pool Doubles (estimated).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PageViewSettings {
    pub vertical: bool,
    /// "Allow swipe scrolling".
    pub allow_swipe: bool,
    /// "Keep Page State Alive".
    pub keep_alive: bool,
    /// "Update <PageView> on Swipe": rebuild the page when the page changes.
    pub update_on_swipe: bool,
    /// "Margin" around the pages.
    pub margin: [f32; 4],
    /// "Initial Page Index".
    pub initial_index: u32,
    /// Indicator Properties.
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
    /// "Outline": dots drawn as outlines (PaintingStyle.stroke).
    pub outline: bool,
}

impl Default for PageViewSettings {
    fn default() -> Self {
        PageViewSettings {
            vertical: false,
            allow_swipe: true,
            keep_alive: false,
            // round14/pageview (a new PageView in the original): Update Page on Swipe off,
            // Margin bottom 40, indicator at (0, 1) with 16 below, dots 8 × 8, expansion 1,
            // spacing 8, radius 8.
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

fn label_medium() -> String {
    "Label Medium".into()
}

/// FFPaginatedDataTable fields. Colours, the column count and the divider switches come from
/// FFPaginatedDataTableClass.defaultProto (0xee8874); its heights, spacing, radius and
/// thicknesses are boxed pool Doubles that can't be read statically (estimated).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DataTableSettings {
    /// "Number of Rows (Optional)": the total, when more rows load later.
    pub num_rows: Option<u32>,
    /// "UI Builder Number of Rows (Optional)": rows drawn in the builder (defaults to 4).
    pub builder_rows: u32,
    /// "UI Builder Number of Columns (Optional)" (displayNumColumns): columns drawn in the builder
    /// when they come from a variable; unset, the variable's value is used.
    pub builder_columns: Option<u32>,
    /// Set while the canvas draws a resolved table: its "Number of Columns" was bound to a
    /// variable (the binding itself is gone once resolved), and that variable's value.
    #[serde(skip)]
    pub columns_dynamic: bool,
    #[serde(skip)]
    pub variable_columns: Option<u32>,
    pub paginated: bool,
    pub selectable: bool,
    pub rebuild_on_select: bool,
    pub hide_paginator: bool,
    pub show_first_last: bool,
    /// Layout Properties: "Table Width", "Table Height", "Min Width" (unset by default).
    /// ∞ (the panel's ∞ button) is saved as "infinity": written null it read back as unset, and the table lost it.
    #[serde(with = "opt_f32_infinity")]
    pub table_width: Option<f32>,
    #[serde(with = "opt_f32_infinity")]
    pub table_height: Option<f32>,
    #[serde(with = "opt_f32_infinity")]
    pub min_width: Option<f32>,
    pub heading_row_height: f32,
    pub data_row_height: f32,
    pub column_spacing: f32,
    /// Style Properties.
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
    /// Selectable Checkbox Properties.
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

/// A Paginated Data Table's column headers (DataTableHeader nodes, each holding its
/// label) and the cells of one data row, in column order (createDefaultChildren
/// 0xee8d70 keeps them as "headers" and "columns").
pub fn data_table_parts(n: &Node) -> (Vec<&Node>, Vec<&Node>) {
    n.children.iter().partition(|c| c.kind == Kind::DataTableHeader)
}

/// areDataTableColumnsDynamic (0x3f7c00): the columns are generated when "Number of Columns" is
/// set from a variable (numColumnsValue.hasVariable, 0x185434).
pub fn data_table_columns_dynamic(n: &Node) -> bool {
    n.kind == Kind::PaginatedDataTable && (n.props.bindings.contains_key("num_columns") || n.props.data_table().columns_dynamic)
}

/// The builder's count of generated columns (0xb6b608): "UI Builder Number of Columns" when set,
/// else the variable's value, else 4 (the setting's help text, 0xd6eb40). The rebuild stops
/// drawing at 1000 columns, as it does for rows.
pub fn builder_column_count(t: &DataTableSettings) -> u32 {
    t.builder_columns.or(t.variable_columns).unwrap_or(4).min(1000)
}

/// FFText_OverflowReplacement, in the editor's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextOverflowMode {
    Clip,
    Ellipsis,
    Fade,
    Visible,
}

/// Button settings from the original's Button Text, Button Default Style, Disable / Hover and
/// Icon Properties sections that the shared props don't hold.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ButtonExtras {
    pub font_family: String,
    /// 0 means the theme style's weight.
    pub font_weight: u16,
    pub strikethrough: bool,
    /// 0 means unset.
    pub line_height: f32,
    pub letter_spacing: f32,
    /// x, y, blur of black shadows at 25 %.
    pub text_shadows: Vec<[f32; 3]>,
    /// Each shadow's colour (the Text's Shadows › Color, Secondary Text for a new one); a shadow without one is black at
    /// 25 %.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub text_shadow_colors: Vec<ColorRef>,
    pub show_loading: bool,
    pub disable_options: bool,
    pub disabled_color: ColorRef,
    pub disabled_text_color: ColorRef,
    pub hover_style: bool,
    pub hover_color: ColorRef,
    pub hover_text_color: ColorRef,
    /// Button Hover Style › Border Color and Elevation; Disable Options › Preview in UI Builder
    /// (round13/button). The disabled condition is the "disabled" binding.
    pub hover_border_color: ColorRef,
    pub hover_elevation: Option<f32>,
    pub disable_preview: bool,
    pub icon_color: ColorRef,
    pub icon_trailing: bool,
    pub icon_padding: [f32; 4],
}

/// An f32 that may be infinite, saved as "infinity". A null (what earlier builds wrote for ∞) reads as ∞.
mod f32_infinity {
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

/// An optional f32 that may be infinite: unset is null, ∞ is "infinity". A null from earlier builds stays unset (∞
/// and unset were both written null then; the ∞ can't be told apart any more).
mod opt_f32_infinity {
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

/// Container settings from the original's Container Properties, Box Shadow, Background Image,
/// Implicit Animated and Safe Area rows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ContainerExtras {
    /// "Solid" (the others aren't exported: Flutter's Border has no dashes).
    pub border_style: String,
    /// Top, right, bottom, left.
    pub border_sides: [bool; 4],
    /// 0 means unset; ∞ (the panel's ∞ button) is saved as "infinity" (JSON has no infinity: it used to be written
    /// null, and the project then failed to open).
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

    /// _maybeOverflowReplacementCode (0x41d310).
    pub fn dart(self) -> &'static str {
        match self {
            TextOverflowMode::Clip => "TextOverflow.clip",
            TextOverflowMode::Ellipsis => "TextOverflow.ellipsis",
            TextOverflowMode::Fade => "TextOverflow.fade",
            TextOverflowMode::Visible => "TextOverflow.visible",
        }
    }
}

/// FFTextGradient_FFGradientDirection (FFTextGradientDirectionExt 0x41d1e8).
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

/// FFTextGradient: colours, direction, linear or radial, radius (radial only).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TextGradient {
    pub colors: Vec<ColorRef>,
    pub direction: GradientDirection,
    pub radial: bool,
    pub radius: f32,
}

impl Default for TextGradient {
    /// kTextLinearGradientTemplates (0xe2a4e0) "Primary to Secondary", used when the gradient is
    /// switched on (0xe2a0f0), which then sets the radius to 1.0.
    fn default() -> Self {
        TextGradient { colors: vec![ColorRef::theme("Primary"), ColorRef::theme("Secondary")], direction: GradientDirection::Ltr, radial: false, radius: TEXT_GRADIENT_RADIUS }
    }
}

/// The radius the gradient switch writes (0xe2a0f0: `fmov d0, #1.0`).
pub const TEXT_GRADIENT_RADIUS: f32 = 1.0;

/// The Text "Gradient" switch (0xe2a0f0): on copies the template and turns Auto Size off; off
/// removes the gradient.
pub fn set_text_gradient(p: &mut WidgetProps, on: bool) {
    if on {
        *p.auto_size_mut() = false;
        *p.text_gradient_mut() = Some(TextGradient::default());
    } else {
        *p.text_gradient_mut() = None;
    }
}

/// FFTextStyleAnimation: what "Animate Changes" stores.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TextAnimation {
    pub duration_ms: f32,
    pub curve: Option<String>,
}

impl Default for TextAnimation {
    /// The toggle's callback (0xe29fb8) starts at 600 ms with no curve.
    fn default() -> Self {
        TextAnimation { duration_ms: TEXT_ANIMATION_MS, curve: None }
    }
}

/// FFTextClass "Animate Changes" default duration (0xe29fb8: 600 passed to IntToFFValue).
pub const TEXT_ANIMATION_MS: f32 = 600.0;

/// FFTabBar.tabBarStyle: INDICATOR, BUTTON or TOGGLE_BUTTON.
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

/// FFTabBar fields with the defaults of FFTabBarClass.defaultProto (0xeee874). The label
/// colour and label style are the node's `color` (PRIMARY_TEXT) and `style` (TITLE_MEDIUM).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TabBarSettings {
    pub style: TabBarStyle,
    /// "Unselected Color": SECONDARY_TEXT.
    pub unselected_label_color: ColorRef,
    /// "Custom Unselected Label Style" and the style it picks (TITLE_MEDIUM).
    pub custom_unselected_style: bool,
    pub unselected_style: String,
    /// The rest of "Unselected Label Style" (round13/tabbar): font family ("" = Primary Family),
    /// weight (0 = the theme style's), size (0 = the theme style's), line height, letter spacing,
    /// align, shadows and overflow replacement.
    pub unselected_family: String,
    pub unselected_weight: u16,
    pub unselected_size: f32,
    pub unselected_line_height: f32,
    pub unselected_letter_spacing: f32,
    pub unselected_align: TextAlignment,
    pub unselected_shadows: Vec<[f32; 3]>,
    pub unselected_overflow: Option<TextOverflowMode>,
    /// "Label Padding"; None leaves Flutter's default.
    pub label_padding: Option<[f32; 4]>,
    /// Indicator style: "Color" (PRIMARY) and "Weight" (0 leaves Flutter's 2.0).
    pub indicator_color: ColorRef,
    pub indicator_weight: f32,
    /// Button styles: "Fill Color" (ACCENT_1), "Idle Fill Color" (ALTERNATE),
    /// "Border Color" (PRIMARY), "Idle Border Color" (ALTERNATE).
    pub fill_color: ColorRef,
    pub idle_fill_color: ColorRef,
    pub border_color: ColorRef,
    pub idle_border_color: ColorRef,
    /// "Border Width" 2.0 and "Border Radius" 8.0 (fmov d0 at 0xeeeabc / 0xeeead4).
    pub border_width: f32,
    pub border_radius: f32,
    pub elevation: f32,
    /// "Button Margin" (start/end) and "Tab Bar Margin" (all sides): set by the default
    /// proto from boxed pool Doubles PP+0x24c20 and PP+0x4558 whose values aren't read.
    pub button_margin: [f32; 4],
    pub padding: [f32; 4],
    /// "Initial Tab Index".
    pub initial_index: u32,
    /// "Tab Bar Position": the bar under the pages instead of above.
    pub at_bottom: bool,
    /// "Tab Bar Scrollable".
    pub scrollable: bool,
    /// "Tab Bar Horizontal Alignment": Alignment(x, 0).
    pub alignment: f32,
    /// "Prevent Swiping To Switch Tabs".
    pub prevent_swipe: bool,
    /// "Keep Tab State Alive".
    pub keep_alive: bool,
    /// "Active Tab": the tab the editor shows (editor state, never saved).
    #[serde(skip)]
    pub active: usize,
}

impl Default for TabBarSettings {
    fn default() -> Self {
        TabBarSettings {
            style: TabBarStyle::Indicator,
            unselected_label_color: ColorRef::theme("Secondary Text"),
            // On for a new Tab Bar on both captures (right/tabbar, round13/tabbar).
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
            // "Tab Bar Margin" 0.0 on round13/tabbar.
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

/// Whether `node` shows `target`, through its instances and the components they show in turn: putting it inside
/// `target` would make a component that contains itself (the exported widgets build each other without end).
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

/// A TabBar's children alternate tab and page (tabChildren 0x47c144 keeps even
/// positions, tabViewChildren 0x47c040 odd ones). Each page is a PlaceholderWidget
/// slot ("TabBar Page") holding the page content.
/// Whether putting `node` under `parent` would put a TabBar inside another TabBar
/// (FFTabBarClass.shouldBeAdded 0xc8d5b0).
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

fn white_color() -> ColorRef {
    ColorRef::Custom([255, 255, 255, 255])
}

/// Whether a node lays its children out in a row (Row, or a horizontal Flex).
pub fn lays_out_horizontally(n: &Node) -> bool {
    n.kind == Kind::Row || (n.kind == Kind::Flex && n.props.flex_horizontal())
}

/// Pen width a signature draws with: its own value, or 2.0 when unset (0xb8ca74).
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
    /// ON_REORDER (ListViewCodeGen 0x45b400), "On Reorder".
    OnReorder,
    /// ON_SCROLLED_TO_END, ON_SCROLLED_TO_START, ON_SCROLL_DIRECTION_CHANGED (0x45b4c4-0x45b52c).
    OnScrolledToEnd,
    OnScrolledToStart,
    OnScrollDirectionChanged,
    /// A DragTarget's "On Accept": a Draggable dropped on it.
    OnAccept,
    /// A DragTarget's "On Drag Enter" and "On Drag Exit": a Draggable comes over it, or leaves it.
    OnDragEnter,
    OnDragExit,
    /// A scrollable's "On Pull To Refresh" (a RefreshIndicator around it).
    OnPullToRefresh,
    /// A widget's finer gestures (FlutterFlow's ON_TAP_DOWN… ON_PAN_UPDATE): a GestureDetector around it, the
    /// gesture's details its action inputs.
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
    /// A widget's backend query gave a new result (FlutterFlow's « On Data Change »).
    OnDataChange,
    /// The flow given to an Action parameter of a custom widget or a component instance (FlutterFlow's CALLBACK
    /// trigger, `trigger.parameterIdentifier`): the parameter is connected to it by its label (« Callback 2 »,
    /// `custom_args` or `component_arguments`), its arguments are the flow's action inputs (`{{position}}`). Numbered
    /// from 1, one per parameter of the widget; not a gesture, so not in `ALL`.
    Callback(u8),
    /// FlutterFlow's « On Shortcut Press » (ON_SHORTCUT_PRESS): keys pressed together run the flow while the widget (or
    /// the page, on its body's root) is shown. Numbered from 1, one per shortcut of the widget; its keys in
    /// `spec["shortcut@<n>"]` (crate::shortcuts). Not a gesture, so not in `ALL`.
    OnShortcut(u8),
}

/// The labels of the shortcut triggers (`Trigger::OnShortcut`).
const SHORTCUT_LABELS: [&str; 16] = ["On Shortcut Press", "On Shortcut Press 2", "On Shortcut Press 3", "On Shortcut Press 4", "On Shortcut Press 5",
    "On Shortcut Press 6", "On Shortcut Press 7", "On Shortcut Press 8", "On Shortcut Press 9", "On Shortcut Press 10", "On Shortcut Press 11",
    "On Shortcut Press 12", "On Shortcut Press 13", "On Shortcut Press 14", "On Shortcut Press 15", "On Shortcut Press 16"];

/// The labels of the callback triggers (`Trigger::Callback`), from « Callback 1 ».
const CALLBACK_LABELS: [&str; 16] = ["Callback 1", "Callback 2", "Callback 3", "Callback 4", "Callback 5", "Callback 6", "Callback 7", "Callback 8",
    "Callback 9", "Callback 10", "Callback 11", "Callback 12", "Callback 13", "Callback 14", "Callback 15", "Callback 16"];

impl Trigger {
    pub const ALL: [Trigger; 31] = [Trigger::OnTap, Trigger::OnDoubleTap, Trigger::OnLongPress, Trigger::OnChanged,
        Trigger::OnSubmit, Trigger::OnFocusChange, Trigger::OnSelected, Trigger::OnToggledOn, Trigger::OnToggledOff,
        Trigger::OnCompleted, Trigger::OnPageSwipe, Trigger::OnToggle, Trigger::OnReorder,
        Trigger::OnScrolledToEnd, Trigger::OnScrolledToStart, Trigger::OnScrollDirectionChanged, Trigger::OnAccept,
        Trigger::OnDragEnter, Trigger::OnDragExit, Trigger::OnPullToRefresh, Trigger::OnTapDown, Trigger::OnTapUp, Trigger::OnTapCancel,
        Trigger::OnHorizontalDragDown, Trigger::OnHorizontalDragUpdate, Trigger::OnHorizontalDragEnd, Trigger::OnVerticalDragUpdate,
        Trigger::OnVerticalDragEnd, Trigger::OnPanUpdate, Trigger::OnHorizontalDragStart, Trigger::OnDataChange];
    /// The gestures a GestureDetector around the widget answers (`codegen::tree`), with its callback and the argument
    /// it gets.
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

    /// The trigger of a label: a gesture's (`ALL`) or a callback's (« Callback 2 »).
    pub fn from_label(label: &str) -> Option<Trigger> {
        Trigger::ALL.iter().copied().find(|t| t.label() == label)
            .or_else(|| CALLBACK_LABELS.iter().position(|l| *l == label).map(|i| Trigger::Callback(i as u8 + 1)))
            .or_else(|| SHORTCUT_LABELS.iter().position(|l| *l == label).map(|i| Trigger::OnShortcut(i as u8 + 1)))
    }

    /// The shortcut triggers (« On Shortcut Press »…), `count` of them.
    pub fn shortcuts(count: usize) -> impl Iterator<Item = Trigger> {
        (1..=count.min(SHORTCUT_LABELS.len())).map(|i| Trigger::OnShortcut(i as u8))
    }

    /// The callback triggers a widget with `count` Action parameters offers (« Callback 1 »…).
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
    // The list operations of FlutterFlow's Update App State (its "Add to List", "Remove from List", "Remove from
    // Index", "Insert at Index", "Update Item at Index"), and emptying the list. The ones at an index take
    // `UpdateAppState.index`.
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
    /// An operation on a list variable.
    pub fn is_list_op(self) -> bool {
        matches!(self, StateOp::AddToList | StateOp::RemoveFromList | StateOp::RemoveAtIndex | StateOp::InsertAtIndex | StateOp::SetAtIndex | StateOp::ClearList)
    }
    /// It takes an index (`UpdateAppState.index`).
    pub fn needs_index(self) -> bool {
        matches!(self, StateOp::RemoveAtIndex | StateOp::InsertAtIndex | StateOp::SetAtIndex)
    }
    /// It takes a value.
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
        /// The index the list operations at an index work on (a number, or `{{name}}`); empty for the others, and
        /// then not saved (projects saved before list operations read and write the same).
        #[serde(default, skip_serializing_if = "String::is_empty")]
        index: String,
    },
    LaunchUrl { url: String },
    Wait { millis: u32 },
    CopyToClipboard { text: String },
    ShowAlertDialog { title: String, message: String },
    ToggleDarkMode,
    /// Any action of the catalogue in actions.rs, with its settings by name.
    Do(ActionCall),
    /// If / Else If… / Else (the original's FFConditionActions: a list of FFTrueConditionAction, then the false actions).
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
    /// More checks combined with this one (FFCombineConditions): all of them (AND) or any (OR).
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
    pub fn title(&self) -> &'static str {
        match self {
            Action::NavigateTo { .. } => "Navigate To",
            Action::NavigateBack => "Navigate Back",
            Action::ShowSnackBar { .. } => "Show Snack Bar",
            Action::UpdateAppState { .. } => "Update App State",
            Action::LaunchUrl { .. } => "Launch URL",
            Action::Wait { .. } => "Wait (Delay)",
            Action::CopyToClipboard { .. } => "Copy to Clipboard",
            Action::ShowAlertDialog { .. } => "Alert Dialog",
            // Older projects' toggle shows under the original's name (the App's strings: "Set Dark Mode").
            Action::ToggleDarkMode => "Set Dark Mode",
            Action::Do(c) => crate::actions::def(&c.kind).map(|d| d.label).unwrap_or("Action"),
            Action::Conditional { .. } => "Conditional",
            Action::Loop { .. } => "Loop (While)",
            Action::Parallel { .. } => "Parallel Actions",
            Action::TryCatch { .. } => "Try/Catch",
            Action::Terminate => "Terminate",
            Action::LoopBreak => "Break Loop",
        }
    }

    /// The nested action lists of a control-flow action (branch number -> list).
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
    /// Animation effects the original offers (one source file per effect, observed).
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
    pub settings: crate::inspector::AnimationSettings,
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
    pub inspector: crate::inspector::Inspector,
}

impl Node {
    pub fn new(kind: Kind) -> Node {
        let mut p = WidgetProps::default();
        match kind {
            Kind::Container => {
                p.width_mode = SizeMode::Fixed;
                p.width = 100.0;
                p.height_mode = SizeMode::Fixed;
                p.height = 100.0;
                *p.fill_mut() = ColorRef::theme("Secondary Background");
            }
            // round19/code/Card.dart: elevation 0.0, radius 8.0, no padding.
            Kind::Card => {
                *p.fill_mut() = ColorRef::theme("Secondary Background");
                *p.elevation_mut() = 0.0;
                *p.radius_mut() = 8.0;
                p.padding = [0.0; 4];
            }
            Kind::Row => {
                *p.cross_axis_mut() = CrossAxis::Center;
            }
            Kind::Column => {
                *p.cross_axis_mut() = CrossAxis::Start;
            }
            // 22-flex/03: Cross Axis Alignment Center.
            Kind::Flex => {
                *p.cross_axis_mut() = CrossAxis::Center;
            }
            Kind::Stack => *p.align_mut() = Align9::TOP_LEFT,
            Kind::ListView => {
                *p.spacing_mut() = 8.0;
            }
            Kind::GridView => {
                *p.columns_mut() = 2;
                *p.spacing_mut() = 10.0;
                *p.aspect_mut() = 1.0;
            }
            // 16-wrap/03: Spacing 0.0.
            Kind::Wrap => *p.spacing_mut() = 0.0,
            Kind::Spacer => p.flex = 1,
            // round14/pageview: Width inf, Height 500.
            Kind::PageView => {
                p.width_mode = SizeMode::Fill;
                p.height_mode = SizeMode::Fixed;
                p.height = 500.0;
            }
            // FFTabBarClass.defaultProto (0xeee874).
            Kind::TabBar => {
                *p.color_mut() = ColorRef::theme("Primary Text");
                *p.style_mut() = "Title Medium".into();
            }
            // FFTabClass.defaultProto (0xeee7bc).
            Kind::Tab => {
                *p.text_mut() = "Example Tab".into();
                *p.icon_mut() = String::new();
            }
            // 15-expandable/03: Width inf, Height 200 (its header and views are its slots, extra::default_children;
            // `text` is an older Expandable's header).
            Kind::Expandable => {
                *p.text_mut() = "Expandable header".into();
                p.width_mode = SizeMode::Fill;
                p.height_mode = SizeMode::Fixed;
                p.height = 200.0;
            }
            Kind::Text => {
                *p.text_mut() = "Hello World".into();
                *p.color_mut() = ColorRef::theme("Primary Text");
            }
            // The original drops a 200 x 200 photo from picsum.photos (its new-image template
            // "https://picsum.photos/seed/${_random.nextInt(1000)}/600"; WidgetsTest captures).
            Kind::Image => {
                p.width_mode = SizeMode::Fixed;
                p.width = 200.0;
                p.height_mode = SizeMode::Fixed;
                p.height = 200.0;
                *p.radius_mut() = 8.0;
                *p.image_path_mut() = default_photo();
            }
            Kind::CircleImage => {
                p.width = 200.0;
                p.height = 200.0;
                p.width_mode = SizeMode::Fixed;
                p.height_mode = SizeMode::Fixed;
                *p.image_path_mut() = default_photo();
            }
            // WidgetsTest capture: a black arrow pointing back, 24.
            Kind::Icon => {
                *p.icon_mut() = "arrow_back".into();
                *p.color_mut() = ColorRef::theme("Primary Text");
            }
            Kind::Button => {
                *p.text_mut() = "Button".into();
                *p.fill_mut() = ColorRef::theme("Primary");
                *p.color_mut() = ColorRef::Custom([255, 255, 255, 255]);
                *p.radius_mut() = 8.0;
                p.width_mode = SizeMode::Auto;
                p.height_mode = SizeMode::Fixed;
                p.height = 40.0;
                p.padding = [16.0, 0.0, 16.0, 0.0];
                *p.style_mut() = "Title Small".into();
                *p.elevation_mut() = 0.0;
                *p.icon_mut() = String::new();
            }
            Kind::IconButton => {
                // right/iconbutton: Arrow Back, Primary fill, Info icon, radius 8, size 40.
                *p.icon_mut() = "arrow_back".into();
                *p.fill_mut() = ColorRef::theme("Primary");
                *p.color_mut() = ColorRef::theme("Info");
                *p.radius_mut() = 8.0;
                p.width = 40.0;
                *p.icon_size_mut() = 24.0;
            }
            Kind::Divider => {
                p.height = 2.0;
                *p.border_width_mut() = 2.0;
                *p.color_mut() = ColorRef::theme("Alternate");
            }
            Kind::VerticalDivider => {
                // right/verticaldivider: thickness 2, height 100.
                p.width = 2.0;
                *p.border_width_mut() = 2.0;
                *p.color_mut() = ColorRef::theme("Alternate");
                p.height_mode = SizeMode::Fixed;
                p.height = 100.0;
            }
            Kind::ProgressBar => {
                // right/progressbar: circular, 120 across, 12 thick, "50%" in Headline Small.
                *p.circular_mut() = true;
                *p.text_mut() = "50%".into();
                *p.style_mut() = "Headline Small".into();
                // The weight follows the style ("600 - Semi Bold": right/strips/progressbar).
                p.button_mut().font_weight = 0;
                *p.value_mut() = 0.5;
                *p.fill_mut() = ColorRef::theme("Accent 4");
                *p.color_mut() = ColorRef::theme("Primary");
                p.width_mode = SizeMode::Fill;
                p.height = 12.0;
            }
            Kind::Badge => {
                *p.style_mut() = "Title Small".into();
                *p.elevation_mut() = 4.0;
                *p.text_mut() = "1".into();
                *p.fill_mut() = ColorRef::theme("Primary");
                *p.color_mut() = ColorRef::Custom([255, 255, 255, 255]);
            }
            Kind::TextField => {
                *p.label_mut() = "Label here...".into();
                *p.hint_mut() = "".into();
                p.width_mode = SizeMode::Fill;
                *p.radius_mut() = 8.0;
                *p.border_color_mut() = ColorRef::theme("Alternate");
                *p.border_width_mut() = 2.0;
                *p.fill_mut() = ColorRef::theme("Secondary Background");
                *p.color_mut() = ColorRef::theme("Primary Text");
            }
            Kind::Checkbox => {
                *p.color_mut() = ColorRef::theme("Primary");
                *p.checked_mut() = true;
            }
            Kind::CheckboxListTile | Kind::SwitchListTile => {
                *p.text_mut() = "Title".into();
                *p.label_mut() = "Subtitle".into();
                p.width_mode = SizeMode::Fill;
                // Initial value ticked on both captures.
                *p.checked_mut() = true;
                // Tile Color: Secondary Background on both captures.
                *p.fill_mut() = ColorRef::theme("Secondary Background");
                if kind == Kind::SwitchListTile {
                    // round13/swlt: Active Thumb Color Alternate, Track Color Primary, the
                    // inactive colours Unset, Content Padding and Border Radius empty.
                    *p.color_mut() = ColorRef::theme("Alternate");
                    p.form_mut().inactive_thumb_color = ColorRef::None;
                    p.form_mut().inactive_track_color = ColorRef::None;
                } else {
                    // right/checkboxlisttile: Checked Color Primary, Content Padding 12 start
                    // and end, Border Radius 8.
                    *p.color_mut() = ColorRef::theme("Primary");
                    p.list_tile_mut().content_padding = Some([12.0, 0.0, 12.0, 0.0]);
                    p.list_tile_mut().radius = Some([8.0; 4]);
                }
            }
            Kind::Switch => {
                *p.color_mut() = ColorRef::theme("Primary");
                *p.checked_mut() = true;
            }
            // 77-slider/02: Width empty (the slider takes its parent's width).
            Kind::Slider => {
                *p.min_mut() = 0.0;
                *p.max_mut() = 10.0;
                *p.value_mut() = 5.0;
                *p.color_mut() = ColorRef::theme("Primary");
            }
            Kind::DropDown => {
                *p.options_mut() = vec!["Option 1".into(), "Option 2".into(), "Option 3".into()];
                // right/strips/dropdown: "Select...".
                *p.hint_mut() = "Select...".into();
                p.width = 200.0;
                p.width_mode = SizeMode::Fixed;
                *p.radius_mut() = 8.0;
                *p.border_color_mut() = ColorRef::theme("Alternate");
                *p.border_width_mut() = 2.0;
                *p.fill_mut() = ColorRef::theme("Secondary Background");
                *p.color_mut() = ColorRef::theme("Primary Text");
            }
            Kind::RadioButton => {
                *p.options_mut() = vec!["Option 1".into(), "Option 2".into(), "Option 3".into()];
                // WidgetsTest capture: a new one shows Option 1 chosen.
                p.form_mut().initial_option = "Option 1".into();
                // 75-radiobutton/01-ajout: the options not chosen in Secondary Text.
                *p.color_mut() = ColorRef::theme("Secondary Text");
            }
            // 81-choicechips/03…07: Initial Option empty (the canvas shows the first chip chosen), Icon Color Info and
            // Secondary Text, Icon Size 16, no border on the unselected chips, Label Padding empty.
            Kind::ChoiceChips => {
                *p.options_mut() = vec!["Option 1".into(), "Option 2".into(), "Option 3".into()];
                *p.fill_mut() = ColorRef::theme("Primary");
                *p.color_mut() = ColorRef::theme("Primary Text");
                *p.spacing_mut() = 8.0;
                let c = p.chips_mut();
                c.selected.icon_color = ColorRef::theme("Info");
                c.selected.icon_size = Some(16.0);
                c.selected.padding = [0.0; 4];
                c.unselected.icon_color = ColorRef::theme("Secondary Text");
                c.unselected.icon_size = Some(16.0);
                c.unselected.border_color = ColorRef::None;
                c.unselected.border_width = None;
                c.unselected.padding = [0.0; 4];
            }
            Kind::RatingBar => {
                // round19/code/RatingBar.dart: star_rounded in Primary, 5 of them, 24.0.
                *p.value_mut() = 3.0;
                *p.max_mut() = 5.0;
                *p.color_mut() = ColorRef::theme("Primary");
                *p.icon_mut() = "star_rounded".into();
                *p.icon_size_mut() = 24.0;
            }
            Kind::CountController => {
                *p.style_mut() = "Title Large".into();
                p.button_mut().font_weight = 600;
                *p.value_mut() = 0.0;
                *p.step_mut() = 1.0;
                *p.min_mut() = 0.0;
                *p.max_mut() = 10.0;
                // 80-counter-button/04…07: the count in Primary Text, the box 120 × 40, Border Color, Border Width and
                // Elevation empty.
                *p.fill_mut() = ColorRef::theme("Secondary Background");
                *p.radius_mut() = 8.0;
                p.width_mode = SizeMode::Fixed;
                p.width = 120.0;
                p.height_mode = SizeMode::Fixed;
                p.height = 40.0;
            }
            Kind::PinCode => {
                // right/pincode: Pin Length 6; 76-pincode/06: the Pin Code Text Style in Body Large.
                *p.columns_mut() = 6;
                *p.style_mut() = "Body Large".into();
                *p.border_color_mut() = ColorRef::theme("Alternate");
                *p.color_mut() = ColorRef::theme("Primary Text");
                *p.border_width_mut() = 2.0;
                *p.radius_mut() = 12.0;
            }
            // round19/code/Tooltip.dart: "Message..." in Body Large.
            Kind::Tooltip => {
                *p.text_mut() = "Message...".into();
                *p.style_mut() = "Body Large".into();
            }
            Kind::Timer => {
                *p.value_mut() = 60.0;
                *p.style_mut() = "Headline Small".into();
                *p.color_mut() = ColorRef::theme("Primary Text");
            }
            Kind::ToggleIcon => {
                // right/strips/toggleicon: Check Box in Primary, Check Box Outline Blank in
                // Secondary Text, 24.0.
                *p.icon_mut() = "check_box".into();
                *p.color_mut() = ColorRef::theme("Primary");
                *p.icon_size_mut() = 24.0;
                p.form_mut().off_icon = "check_box_outline_blank".into();
                p.form_mut().off_icon_color = ColorRef::theme("Secondary Text");
                *p.checked_mut() = false;
            }
            // round19/code/ListTile.dart.
            Kind::ListTile => {
                *p.text_mut() = "Title".into();
                *p.label_mut() = "Subtitle".into();
                *p.icon_mut() = "arrow_forward_ios_rounded".into();
                *p.icon_size_mut() = 24.0;
                *p.radius_mut() = 8.0;
                *p.fill_mut() = ColorRef::theme("Secondary Background");
                *p.color_mut() = ColorRef::theme("Secondary Text");
                p.width_mode = SizeMode::Fill;
            }
            Kind::ComponentRef => {}
            other => crate::extra::defaults(other, &mut p),
        }
        // round19/code (round20/code/DataTable.dart for the PaginatedDataTable, its Expansion strip on Expanded):
        // exported in Expanded when added to a page; a new Slider is the plain one.
        if matches!(kind, Kind::GridView | Kind::Markdown | Kind::GoogleMap | Kind::PageView | Kind::StaggeredView | Kind::SwipeableStack | Kind::Expandable | Kind::TabBar | Kind::PaginatedDataTable) {
            p.flex = 1;
        }
        if kind == Kind::Slider { p.form_mut().platform_android = true; }
        // What was set back to its default above is not kept.
        p.compact();
        let children = crate::extra::default_children(kind);
        Node { id: new_id(), kind, name: String::new(), props: p, children, flows: vec![], animations: vec![], inspector: Default::default() }
    }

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

    /// Whether this widget or one under it matches; stops at the first match.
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

    /// (parent id, index) of a node.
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

    /// Deep copy with fresh ids.
    pub fn cloned_fresh(&self) -> Node {
        let mut n = self.clone();
        let mut ids = std::collections::HashMap::new();
        n.walk_mut(&mut |x| {let id=new_id(); ids.insert(x.id,id);x.id=id;});
        crate::inspector::remap_references(&mut n,&ids);
        n
    }

    /// Whether `kind` may be put inside this widget. A RichText takes only its spans
    /// (shouldAddChildInternal 0xb9e500) and a span goes only in a RichText (0x121c778).
    /// A TabBar gets its tabs and pages only from its "Active Tab" selector
    /// (shouldAddChildInternal 0xb9eb1c) and a Tab only lives in a TabBar (0x121c908).
    pub fn can_take(&self, kind: Kind) -> bool {
        // A VerticalDivider goes in a Row only (widgets/flutterflow/11-verticaldivider/00-refus-dans-column).
        if kind == Kind::VerticalDivider && self.kind != Kind::Row { return false; }
        // A StickyHeader goes in a vertically scrollable widget only (60-stickyheader/00-refus-dans-column).
        if kind == Kind::StickyHeader && !scrolls_vertically(self) { return false; }
        match self.kind {
            Kind::RichText => kind == Kind::RichTextSpan,
            Kind::TabBar | Kind::PaginatedDataTable | Kind::SlidableListTile => false,
            _ => !matches!(kind, Kind::RichTextSpan | Kind::Tab | Kind::DataTableHeader | Kind::SlidableActionWidget) && self.can_take_child(),
        }
    }

    /// The original's message when `kind` can't go inside this widget.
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
            // FFListTileClass.shouldAddChildInternal (0xb9e424).
            Some("Add a SlidableActionWidget in the ListTile \"Slidable Properties\"".into())
        } else if self.kind == Kind::PaginatedDataTable || kind == Kind::DataTableHeader {
            // FFPaginatedDataTableClass.shouldAddChildInternal (0xb9e4d4).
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

// ---------------------------------------------------------------- pages

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AppBar {
    pub title: String,
    pub fill: ColorRef,
    pub text_color: ColorRef,
    pub center_title: bool,
    pub back_button: bool,
    pub elevation: f32,
    /// "Default Button Color" (None: the App Bar settings' icon colour).
    #[serde(default = "color_none")]
    pub button_color: ColorRef,
    /// "AppBar Height" (PreferredSize) and "Toolbar Height"; None = unset.
    #[serde(default)]
    pub appbar_height: Option<f32>,
    #[serde(default)]
    pub toolbar_height: Option<f32>,
    /// The title's theme text style (e.g. "Title Large"); empty = the App Bar settings' title.
    #[serde(default)]
    pub title_style: String,
    /// The FlutterFlow template the bar was made from (templateType, e.g. BACK_BUTTON_LEFT_TITLE); empty for a bar of
    /// widgets. The Widget Tree lists a template's bar after the body (VocoStar SettingsUser in FlutterFlow 7.2.44).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub template: String,
    /// The Widget Tree lists the bar after the page's body, as FlutterFlow 7.2.44 does for a page made blank (mytesta:
    /// Column, then AppBar); a project whose outline names the bar first (VocoStar's UserLibrary) keeps it first.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub after_body: bool,
    /// The title as the widget it is in FlutterFlow (the AppBar's « Text » child, ID Text_…): its own settings, actions,
    /// animations and documentation (crate::app_bar_title). None for a bar saved before (its title is `title`,
    /// `title_style` and `text_color`, made into a Text when it is selected); `title` and the two others mirror it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_widget: Option<Box<Node>>,
    /// The widget of the bar's Leading slot (FlutterFlow's `childPropertyMap.leading`: an IconButton opening the
    /// drawer, a logo…), in place of the default button; its own settings and actions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leading: Option<Box<Node>>,
    /// The widgets of the bar's Actions slot, at its end in their order (`AppBar(actions: [...])`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<Node>,
    /// The widget of the bar's Bottom slot (`AppBar(bottom: PreferredSize(child: …))`), under the toolbar in its Bottom
    /// Height.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bottom: Option<Box<Node>>,
    /// What the AppBar's panel sets besides the above (crate::app_bar: name, visibility, collapsing, heights, bottom
    /// section, flexible space, background, additional properties); left out of the project while unchanged.
    #[serde(default, skip_serializing_if = "crate::app_bar::Options::is_default")]
    pub options: crate::app_bar::Options,
}

fn color_none() -> ColorRef {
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

/// The rest of a page's Nav Bar Item Properties (FlutterFlow's navBarItem): Always Show Nav Bar on Page, the Nav Bar
/// Icon's size, a Different Active Icon (its icon and size), Custom Nav Bar Text Style. The panel shows and keeps them;
/// the bar's code reads the project's icon size (`navbar.icon_size`).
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
    /// The colours FlutterFlow keeps with the item's icons (`navIcon.colorValue`, `navActiveIcon.colorValue`): its
    /// panel doesn't show them and its code doesn't write them (the bar's selected and unselected colours do); kept so
    /// that the project says what the archive said.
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
    pub opacity: crate::opacity::Opacity,
    pub hide_keyboard_on_tap: bool,
    // Captured Scaffold controls; false preserves existing saved projects.
    #[serde(default)]
    pub exclude_background_dismiss_from_accessibility: bool,
    #[serde(default)]
    pub disable_android_back_button: bool,
    #[serde(default)]
    pub disable_resize_to_avoid_bottom_inset: bool,
    pub root: Node,
    #[serde(default)]
    pub on_load: Vec<Action>,
    /// The actions run when the page is closed (FlutterFlow's On Dispose, ON_DISPOSE): in its State's `dispose()`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_dispose: Vec<Action>,
    #[serde(default)]
    pub params: Vec<Variable>,
    /// Page state variables (Update Page State changes them).
    #[serde(default)]
    pub state: Vec<Variable>,
    #[serde(default)]
    pub drawer: bool,
    #[serde(default)]
    pub end_drawer: bool,
    /// The FloatingActionButton's, the Drawer's and the EndDrawer's settings (crate::page_elements).
    #[serde(default, skip_serializing_if = "crate::page_elements::FabOptions::is_default")]
    pub fab_options: crate::page_elements::FabOptions,
    #[serde(default, skip_serializing_if = "crate::page_elements::DrawerOptions::is_default")]
    pub drawer_options: crate::page_elements::DrawerOptions,
    #[serde(default, skip_serializing_if = "crate::page_elements::DrawerOptions::is_default")]
    pub end_drawer_options: crate::page_elements::DrawerOptions,
    /// Scaffold settings set from variables (Background Color ⚙: right/strips/page).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub bindings: crate::bindings::Bindings,
    /// The page's own imports (Page Imports › Add Import), written after the others in its file.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub imports: Vec<String>,
    /// Additional Flutter Properties: the Scaffold's own arguments (« name: value, » one per line), in its code only.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub extra_properties: String,
}

/// A photo as the original's palette gives a new image: picsum.photos with a random seed.
pub fn default_photo() -> String {
    let seed = (new_id() % 1000) as u32;
    format!("https://picsum.photos/seed/{seed}/600")
}

/// What a new page's root has that a new widget of its kind hasn't: the page's whole size. The agent's views compare
/// a page's root with it (storage::page_root_template).
/// The name a widget of the kind shows while it has none of its own (`Node::display_name`).
pub fn default_name(kind: Kind) -> &'static str {
    match kind {
        // The paginated table is « DataTable » in the tree and on the canvas, its panel's head « PaginatedDataTable »
        // (21-datatable/01-ajout).
        Kind::PaginatedDataTable => palette_label(kind),
        // A slidable ListTile is « ListTile » in the tree, on the canvas and in the panel's head (31-slidablelisttile).
        Kind::SlidableListTile => "ListTile",
        _ => kind.label(),
    }
}

pub fn new_page_root(p: &mut WidgetProps) {
    p.width_mode = SizeMode::Fill;
    p.height_mode = SizeMode::Fill;
}

/// Where a widget sits outside a page's body (`Page::slots`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Title,
    Leading,
    /// The bar's actions, by their place.
    Action(usize),
    Background,
    Bottom,
    Fab,
    Drawer,
    EndDrawer,
}

impl Page {
    /// The page's widgets outside its body, each the root of its own tree: the AppBar's title, Leading, Actions,
    /// background and Bottom, the FloatingActionButton's child, the Drawer's and the EndDrawer's content (only those the
    /// page shows). Finding a widget, reading or exporting a page's widgets goes through them as through `root`.
    pub fn slots(&self) -> Vec<&Node> {
        self.slots_with().into_iter().map(|(_, n)| n).collect()
    }

    /// `slots` with where each one sits.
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

    /// The page's body, then its slots (`slots`): every tree of its widgets, to change them.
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

    /// The widget `id` in one of the page's slots (`slots`), and the slot.
    pub fn find_in_slots(&self, id: u64) -> Option<(Slot, &Node)> {
        self.slots_with().into_iter().find_map(|(slot, root)| root.find(id).map(|n| (slot, n)))
    }

    pub fn find_in_slots_mut(&mut self, id: u64) -> Option<&mut Node> {
        self.slots_mut().into_iter().find_map(|root| root.find_mut(id))
    }

    /// Takes the widget `id` out of the page's slots: a slot's own widget empties the slot (the bar's title too), one
    /// under it leaves its parent.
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

    /// The widget `id` anywhere in the page: its body, then its slots.
    pub fn find_any(&self, id: u64) -> Option<&Node> {
        self.root.find(id).or_else(|| self.find_in_slots(id).map(|(_, n)| n))
    }

    pub fn find_any_mut(&mut self, id: u64) -> Option<&mut Node> {
        if self.root.find(id).is_some() { return self.root.find_mut(id); }
        self.find_in_slots_mut(id)
    }

    /// Every widget of the page, its body's then its slots'.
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
            // A blank page's Column centres across (its template below); a page made in code keeps a Column's own default.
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

    // Original onSelectMode 0x2063be4: independent mode preserves any enabled
    // edges; a missing/empty mask starts with all four. Uniform mode enables
    // Safe Area and removes the mask.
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

// ---------------------------------------------------------------- data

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
    /// One of the project's enums (its name is in `data_type`); stored as the value's name.
    Enum,
    /// A component's "Child Widget" parameter (FFBaseDataType ChildSlotParam, title from
    /// parameterTypeTitle 0x111e990): a widget the component shows where a ChildSlot is.
    /// Offered for component parameters only (allowedWidgetClassParametersMap 0xbcc298).
    ChildWidget,
    /// "Custom Class" (round13/childwidget/custom-class-type.png): an instance of a class of the
    /// project's custom code, its class name in `data_type` (Source / Class menus).
    CustomClass,
    /// A component's "Action" parameter (a callback), its arguments in `Variable.action_args`.
    /// Offered for component parameters only.
    Action,
    /// A geographic point, written "lat, lng" (the original's LatLng type).
    LatLng,
    // The rest of the original's field types (rubriques20261114/orig/02-page-tabs/11..13).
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
    /// The original's state field types, in its menu's order, with their Lucide icons.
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
    /// Component parameters: "Required" (ticked for a new parameter, round13/childwidget) and
    /// "Description".
    #[serde(default = "variable_required")]
    pub required: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// An Action parameter's arguments ("Action Parameter N"; `required` false = Nullable).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub action_args: Vec<Variable>,
}

fn variable_required() -> bool { true }

impl Variable {
    /// The Dart type of an Action parameter: `Future Function(int index)`.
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
    /// Data Schema folder; empty for none.
    #[serde(default)]
    pub folder: String,
}

// ---------------------------------------------------------------- theme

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
    pub breakpoints: crate::responsive::Breakpoints,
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
        // Colour roles observed in the program's strings; values see MECHANICS.md.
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
            // round14/theme-colors-dark.png: #262D34 at 70 % in dark mode.
            c("Accent 4", 0xFFFFFF, 0x262D34),
            // Order and values of the original's Semantic Colors (theme/05-presets.png).
            c("Success", 0x249689, 0x249689),
            c("Error", 0xFF5963, 0xFF5963),
            c("Warning", 0xF9CF58, 0xF9CF58),
            c("Info", 0xFFFFFF, 0xFFFFFF),
        ];
        // Accents are translucent in the original's palette.
        for (i, a) in [(8usize, 0x4C), (9, 0x4D), (10, 0x4D)] {
            colors[i].light[3] = a;
            colors[i].dark[3] = a;
        }
        // Accent 4 is white at 80 % (constant 0xCCFFFFFF in the snapshot).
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

    /// Secondary-text styles (labels) use the muted colour in the original's defaults.
    pub fn style_default_color(name: &str) -> &'static str {
        if name.starts_with("Label") {
            "Secondary Text"
        } else {
            "Primary Text"
        }
    }
}

// ---------------------------------------------------------------- project

/// The format of a saved project (PLAN_MIGRATION.md). A file saved before the number existed is format 1.
/// Format 2 saves each widget compact: only what differs from a new widget of its kind (crate::storage). Format 3: a
/// SlidableListTile has the ListTile's props (widgets::slidable_list_tile::upgrade_to_format_3). Format 4: a new
/// PaginatedDataTable is Expanded (widgets::data_table::upgrade_to_format_4). Format 5: a widget keeps only the stored
/// fields of its kind (widgets::own_fields, storage::strip_foreign_props; docs/phase4/props_par_type.md). Format 6: the
/// custom code says the standard names (codegen::custom_rewrite, PLAN_CODE_PROPRE.md phase 5). Format 7: the export has
/// one code style (the setting `export.code_style` is dropped), and a new Barcode's value is https://fullapp.dev (an
/// older one keeps https://flutterflow.io/; PLAN_CODE_PROPRE.md phase 6).
pub const PROJECT_FORMAT: u32 = 8;

fn first_format() -> u32 { 1 }

/// Read a saved project in any format this build knows, bringing an older format up to `PROJECT_FORMAT`.
pub fn project_from_value(mut v: serde_json::Value) -> Result<Project, String> {
    upgrade(&mut v)?;
    let mut project = project_from_full_value(v)?;
    // The custom code written with FlutterFlow's names says the standard ones (format 5 → 6, and since then on every
    // opening: a project saved in a later format may still hold such code, pasted or written by an older build). The
    // step reads the whole project (its theme's colours, its texts, its pages' classes), so it runs on the project once
    // read; what it changed is kept in the project until the editor has shown it (FlowApp::open_project, with Undo).
    let rewritten = crate::codegen::custom_rewrite::upgrade_project(&mut project);
    project.code_rewrites.extend(rewritten);
    Ok(project)
}

/// A project from JSON already in memory's layout: written by `serde_json::to_value` of a `Project` (a merge of such
/// values), or a saved file once `upgrade` has run on it. Never a saved file as it is: use `project_from_value`.
pub fn project_from_full_value(v: serde_json::Value) -> Result<Project, String> {
    match serde_json::from_value::<Project>(v.clone()) {
        Ok(p) => Ok(p),
        Err(e) if e.to_string().starts_with("invalid type: null, expected f") => numbers_written_as_null(&v).ok_or(e.to_string()),
        Err(e) => Err(e.to_string()),
    }
}

/// A project whose decimal numbers include `null`: a value that wasn't finite (a size typed `inf` or `1e99`, read
/// into an f32 as infinity) is written `null` by serde_json, and the file the builder had just saved could no longer
/// be opened ("invalid type: null, expected f32"). Each such `null` is read as 0, found from where the reading stops
/// in the text (serde_json says the line and column of a text, not of a value); an Option's `null` stays.
fn numbers_written_as_null(v: &serde_json::Value) -> Option<Project> {
    let mut text = serde_json::to_string_pretty(v).ok()?;
    for _ in 0..text.matches("null").count() {
        let e = match serde_json::from_str::<Project>(&text) {
            Ok(p) => return Some(p),
            Err(e) if e.to_string().starts_with("invalid type: null, expected f") => e,
            Err(_) => return None,
        };
        // The line and column of the last character read: the `l` ending the `null`.
        let start: usize = text.split_inclusive('\n').take(e.line().saturating_sub(1)).map(str::len).sum();
        let end = start + e.column();
        let at = end.checked_sub(4).filter(|at| text.get(*at..end) == Some("null"))?;
        text.replace_range(at..end, "0.0");
    }
    None
}

/// `project_from_full_value`, also listing the fields that don't exist in the format and were dropped (a misspelt prop
/// would otherwise vanish without a word), as paths like `pages.0.root.children.2.props.fontsize`.
pub fn project_from_full_value_listing_unknown(v: serde_json::Value) -> Result<(Project, Vec<String>), String> {
    let mut unknown = vec![];
    let p = serde_ignored::deserialize(v, |path| unknown.push(path.to_string())).map_err(|e: serde_json::Error| e.to_string())?;
    Ok((p, unknown))
}

/// Bring a saved project's JSON to this build's layout in memory, in place: a newer format is refused, each format
/// step runs, then compact widget trees (format 2 and later) are filled back from their templates (crate::storage).
pub fn upgrade(v: &mut serde_json::Value) -> Result<(), String> {
    if upgrade_keeping_trees(v)? {
        crate::storage::expand_project(v)?;
    }
    Ok(())
}

/// `upgrade` without filling the widget trees back: says whether they are compact (format 2 and later), for a reader
/// that completes them itself (the agent's, which also reads the registry's prop names: ai_builder::fix_node).
pub fn upgrade_keeping_trees(v: &mut serde_json::Value) -> Result<bool, String> {
    let format = v.get("format_version").and_then(|f| f.as_u64()).unwrap_or(1);
    if format > PROJECT_FORMAT as u64 {
        return Err(format!("This project was saved by a newer version of FullApp (format {format}; this one reads up to {PROJECT_FORMAT})."));
    }
    // One step per format, oldest first, on the JSON as saved (widget trees still compact). Format 1 → 2: nothing
    // to convert (format 1 saved every widget whole). A step that changes a default of `widgets::template` must
    // write the old default into the compact widgets of older files first (golden/templates/).
    // Format 2 → 3: a SlidableListTile takes the ListTile's props (its template is unchanged).
    if format < 3 {
        crate::storage::each_widget(v, &mut crate::widgets::slidable_list_tile::upgrade_to_format_3);
    }
    // Format 3 → 4: a new PaginatedDataTable is Expanded (flex 1, as FlutterFlow adds it); an older compact one that
    // left its flex out had the old default, 0.
    if (2..4).contains(&format) {
        crate::storage::each_widget(v, &mut crate::widgets::data_table::upgrade_to_format_4);
    }
    // Format 4 → 5: the stored fields of other kinds (an older format wrote every field of `Props` on every widget, a
    // PageView's dots on a Text) take a new widget's value, so that a widget holds only its kind's groups.
    if format < 5 && !SKIP_PROPS_STEP.with(|s| s.get()) {
        crate::storage::each_widget(v, &mut crate::storage::strip_foreign_props);
    }
    // Format 6 → 7: one code style (the setting « Style du code » of PLAN_CODE_PROPRE.md phase 4 is read and dropped),
    // and an older Barcode keeps the value it showed (a new one has FullApp's).
    if format < 7 {
        if let Some(settings) = v.get_mut("settings").and_then(|s| s.as_object_mut()) {
            settings.remove(crate::codegen::OLD_CODE_STYLE_SETTING);
        }
        crate::storage::each_widget(v, &mut crate::widgets::barcode::upgrade_to_format_7);
    }
    // Format 7 → 8: the defaults and choice labels the « Widgets » parity took from the original; an older widget that
    // left one out keeps format 7's (crate::storage::upgrade_to_format_8).
    if format < 8 {
        crate::storage::each_widget(v, &mut |w| crate::storage::upgrade_to_format_8(w, format >= 2));
    }
    if let Some(o) = v.as_object_mut() { o.insert("format_version".into(), PROJECT_FORMAT.into()); }
    Ok(format >= 2)
}

thread_local! {
    /// Tests: read files without the props-by-kind step, to compare with what it gives.
    pub(crate) static SKIP_PROPS_STEP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn project_from_json(text: &str) -> Result<Project, String> {
    project_from_value(serde_json::from_str(text).map_err(|e| e.to_string())?)
}

/// A project as saved (format `PROJECT_FORMAT`): every widget tree compact (crate::storage).
pub fn project_to_value(p: &Project) -> serde_json::Value {
    let mut v = serde_json::to_value(p).expect("a project is always JSON");
    crate::storage::compact_project(&mut v);
    v["format_version"] = PROJECT_FORMAT.into();
    v
}

/// The text of a project file (pretty-printed), as every project file, snapshot and agent copy is written.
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
    pub custom_code: Vec<crate::sources::SourceFile>,
    pub show_nav_bar: bool,
    pub package_name: String,
    #[serde(default)]
    pub assets: Vec<String>,
    #[serde(default)]
    pub updated: u64,
    #[serde(default)]
    pub enums: Vec<crate::schema::EnumDef>,
    #[serde(default)]
    pub api_calls: Vec<crate::schema::ApiCall>,
    #[serde(default)]
    pub api_groups: Vec<crate::schema::ApiGroup>,
    #[serde(default)]
    pub app_events: Vec<crate::schema::AppEvent>,
    #[serde(default)]
    pub ai_agents: Vec<crate::schema::AiAgent>,
    #[serde(default)]
    pub env_values: Vec<crate::schema::EnvValue>,
    /// The environment the app is built for (Production when empty).
    #[serde(default)]
    pub current_env: String,
    #[serde(default)]
    pub test_groups: Vec<crate::schema::TestGroup>,
    #[serde(default)]
    pub test_parameters: Vec<crate::schema::KeyValue>,
    /// Where each page or component card sits on the storyboard (cards never moved use the automatic layout).
    #[serde(default)]
    pub storyboard: BTreeMap<u64, [f32; 2]>,
    /// Components added to the storyboard (one by one, as in the original).
    #[serde(default)]
    pub storyboard_components: Vec<u64>,
    /// Data Schema folders, kept even while empty.
    #[serde(default)]
    pub schema_folders: Vec<String>,
    /// App settings values (see settings.rs), by key.
    #[serde(default)]
    pub settings: BTreeMap<String, String>,
    /// App action blocks: reusable action flows with their own parameters.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub action_blocks: Vec<ActionBlock>,
    /// What the rewrite of the custom code into the standard names changed (the format step 5 → 6, an import from
    /// FlutterFlow), with the code as it was: kept until the editor has shown it once and offered Undo.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub code_rewrites: Vec<crate::codegen::custom_rewrite::Rewritten>,
}

/// An app action block ("Action Block Name", "Action Block Description (Optional)", its
/// "Action Block Parameter"s and the actions it runs).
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
    /// A Page Level block belongs to this page (Action Blocks › Scope: orig/04-actions/09).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<u64>,
    /// The actions of a callback (a custom action's Action argument, a periodic action's, `ff_import_actions`): a
    /// page's or component's is written where it is given, as FlutterFlow writes a callback (`(index) async { … }`),
    /// so that it reads what the widget giving it reads (the item of a generated list), not as a function of its own.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub callback: bool,
}

impl Project {
    /// Every tree of widgets of the project: each page's body and slots (`Page::slots`: its AppBar's, FAB's and
    /// drawers' widgets), then each component's root.
    pub fn roots(&self) -> Vec<&Node> {
        let mut out = vec![];
        for p in &self.pages { out.push(&p.root); out.extend(p.slots()); }
        out.extend(self.components.iter().map(|c| &c.root));
        out
    }

    /// `roots` with the page or component holding each.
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

/// App Details › Package Name: "app.package_id", by default "com.mycompany." and the project
/// name's letters and digits in lower case ("My App" → com.mycompany.myapp, round13/app-details.png;
/// the fallback "myapp" for a name without any is estimated).
pub fn bundle_id(project: &Project) -> String {
    let tail: String = project.name.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect();
    let tail = if tail.is_empty() { "myapp".to_string() } else { tail };
    crate::project_setting::app::PACKAGE_ID.or(project, &format!("com.mycompany.{tail}"))
}

pub fn package_for(name: &str) -> String {
    // As FlutterFlow names the pubspec (7.2.41, shots/chasse-bugs/ff C9: "FullApp chasse bugs" → full_app_chasse_bugs):
    // the project's name in snake_case, its words split at a capital too (FullApp → full_app).
    let mut words: Vec<String> = vec![];
    for part in name.split(|c: char| !c.is_ascii_alphanumeric()).filter(|p| !p.is_empty()) {
        let chars: Vec<char> = part.chars().collect();
        let mut word = String::new();
        for (i, c) in chars.iter().enumerate() {
            let next_lower = chars.get(i + 1).is_some_and(|n| n.is_ascii_lowercase());
            let prev = if i > 0 { Some(chars[i - 1]) } else { None };
            // a capital after a small letter or a digit (fullApp), or the last capital of a run before a small
            // letter (HTMLParser → html_parser)
            let starts = c.is_ascii_uppercase() && prev.is_some_and(|p| p.is_ascii_lowercase() || p.is_ascii_digit() || (p.is_ascii_uppercase() && next_lower));
            if starts && !word.is_empty() { words.push(std::mem::take(&mut word)); }
            word.push(c.to_ascii_lowercase());
        }
        if !word.is_empty() { words.push(word); }
    }
    let s = words.join("_");
    // A package name pub takes: not starting with a digit ("123 Shop"), not a reserved word nor a package the app
    // depends on ("Class", "Flutter"). FlutterFlow refuses such project names (`project_name_error`); a project named
    // so elsewhere (an import, a file) still gets a name that builds.
    if s.is_empty() {
        "my_app".into()
    } else if s.starts_with(|c: char| c.is_ascii_digit()) {
        format!("app_{s}")
    } else if crate::diagnostics::package_name_error(&s).is_some() {
        format!("{s}_app")
    } else {
        s
    }
}

/// FlutterFlow's check of a project's name (7.2.41: the editor's, pp+0xf8780, then the code generator's, pp+0x9aa78;
/// seen: shots/chasse-bugs/ff/C9), with its messages.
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
    // The pubspec's name it gives, before `package_for` makes it one pub takes.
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

// ---------------------------------------------------------------- templates

pub const PAGE_TEMPLATES: &[&str] = &["Blank", "Sign In", "Profile", "List", "Settings", "Detail", "Dashboard"];

fn txt(t: &str, style: &str) -> Node {
    Node::new(Kind::Text).with(|p| {
        *p.text_mut() = t.into();
        *p.style_mut() = style.into();
        *p.color_mut() = ColorRef::theme(Theme::style_default_color(style));
    })
}

fn pad(n: Node, l: f32, t: f32, r: f32, b: f32) -> Node {
    n.with(|p| p.padding = [l, t, r, b])
}

fn col(spacing: f32, kids: Vec<Node>) -> Node {
    Node::new(Kind::Column)
        .with(|p| {
            *p.spacing_mut() = spacing;
            p.width_mode = SizeMode::Fill;
            *p.cross_axis_mut() = CrossAxis::Stretch;
        })
        .kids(kids)
}

fn row(kids: Vec<Node>) -> Node {
    Node::new(Kind::Row).with(|p| p.width_mode = SizeMode::Fill).kids(kids)
}

fn button(t: &str) -> Node {
    Node::new(Kind::Button).with(|p| {
        *p.text_mut() = t.into();
        p.width_mode = SizeMode::Fill;
        p.height = 48.0;
        *p.radius_mut() = 12.0;
    })
}

fn tile(title: &str, sub: &str, icon: &str) -> Node {
    Node::new(Kind::ListTile).with(|p| {
        *p.text_mut() = title.into();
        *p.label_mut() = sub.into();
        *p.icon_mut() = icon.into();
        *p.radius_mut() = 12.0;
    })
}

/// Builds a page from one of the page templates (sample copy is ours, short and neutral).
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
            // A blank page's Column: Cross Axis Alignment Center (FlutterFlow 7.2.44, captures 03-column).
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

/// A starter project. "Travel App" is the sample the editor opens for screenshots.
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

    /// ∞ on a data table's Table Width / Height / Min Width used to be saved as null, and read back as unset.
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

    /// ∞ on a Container's Max W used to be saved as null, and the project then failed to open.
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
        // A project saved by an earlier build (null) opens with ∞.
        let old = saved.replace("\"max_width\":\"infinity\"", "\"max_width\":null");
        assert_eq!(project_from_json(&old).unwrap(), p);
    }

    /// Any other decimal that isn't finite (a padding read from `1e300`, a size typed `inf` or `NaN`) was saved as
    /// null, and the file the builder had just saved no longer opened ("invalid type: null, expected f32", found by
    /// the fuzz of fuzz_tests.rs). It opens, that number at 0; the Options' nulls stay None.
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
