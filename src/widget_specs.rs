//! Settings of the specialised widgets, as the live captures of the test page "My App ›
//! ModulesTest" show them (evidence/original-screens20261113/right/<widget>/, read with
//! page-view-deep20261113/ocr_sections.py: labels in order, the values shown by default, switch
//! states). Each row is drawn by right.rs (`spec_ui`) and its value kept in `Props.spec` as text;
//! the export reads the values back with the accessors below. Defaults are the captures' unless a
//! row says it is estimated.

use crate::model::{ColorRef, Kind, Props};

/// What a row edits.
#[derive(Clone, Copy, Debug)]
pub enum F {
    /// A bold sub-title.
    Head,
    Switch(bool),
    /// A number always shown ("0.0" too).
    Num(f32),
    /// A number left empty while unset.
    Opt,
    /// A whole number (durations in ms, counts).
    Int(i64),
    /// A decimal kept as written (map coordinates).
    Dec(&'static str),
    Text(&'static str),
    Long(&'static str),
    /// Options, then the default.
    Choice(&'static [&'static str], &'static str),
    /// A segmented control (glyph, label), then the default label.
    Seg(&'static [(char, &'static str)], &'static str),
    /// A theme colour name, "#rrggbbaa", or "" (Unset).
    Color(&'static str),
    /// A theme text style name.
    Style(&'static str),
    /// A Material icon name.
    Icon(&'static str),
    /// Four values: start, top, end, bottom.
    Pad(f32, f32, f32, f32),
    /// Width and height (size modes) of the widget itself.
    Size,
    /// The widget's shared text block, under this heading ("" for none).
    TextBlock,
    /// The widget's main text (Props.text) in a one-line field.
    MainText,
    /// Muted help text.
    Note,
    /// A path or URL in a field that wraps onto more lines (right/strips/videoplayer, lottieanimation).
    Path(&'static str),
    /// Box Fit as the original's seven icons (FIT_ICONS), then the default.
    Fit(&'static str),
    /// A checkbox under its label (Auto Animate: right/strips/lottieanimation, riveanimation).
    Check(bool),
    /// The artboards of the Rive file at "path" (crate::rive_file), then the default.
    RiveArtboard(&'static str),
    /// The chosen artboard's animations as checkboxes (comma separated), then "Preview Animations".
    RiveAnimations(&'static str),
    /// Text shadows ("x,y,blur;..."): bold "Shadows", each shadow, "+ Add Shadow"
    /// (right/live/chart-xaxis-open).
    Shadows,
}

#[derive(Clone, Copy, Debug)]
pub struct R {
    pub label: &'static str,
    pub key: &'static str,
    pub f: F,
    /// Two half rows side by side.
    pub half: bool,
    /// Cells per line for side-by-side rows: 2 (half) or 4 (quarter, the chart's Axis Bounds).
    pub cols: u8,
    /// Shown only when this key is on ("key") or has this value ("key=value").
    pub when: &'static str,
}

const fn r(label: &'static str, key: &'static str, f: F) -> R { R { label, key, f, half: false, cols: 1, when: "" } }
const fn h(label: &'static str, key: &'static str, f: F) -> R { R { label, key, f, half: true, cols: 2, when: "" } }
const fn q(label: &'static str, key: &'static str, f: F) -> R { R { label, key, f, half: true, cols: 4, when: "" } }
const fn head(label: &'static str) -> R { R { label, key: "", f: F::Head, half: false, cols: 1, when: "" } }
/// A head whose title carries ⚙ for `key` ("Icon ⚙").
const fn head_var(label: &'static str, key: &'static str) -> R { R { label, key, f: F::Head, half: false, cols: 1, when: "" } }
impl R {
    const fn when(self, when: &'static str) -> R { R { when, ..self } }
}

/// Lucide glyphs of the six main-axis alignments (lucide_icons_flutter codepoints.json).
pub const MAIN6: &[(char, &str)] = &[('\u{e274}', "Start"), ('\u{e272}', "Center"), ('\u{e273}', "End"),
    ('\u{e03c}', "Space Evenly"), ('\u{e275}', "Space Around"), ('\u{e276}', "Space Between")];
const CURVES: &[&str] = &["Unset", "Linear", "Ease", "Ease In", "Ease Out", "Ease In Out", "Fast Out Slow In", "Bounce In", "Bounce Out", "Elastic In", "Elastic Out"];
// The text look rows of the chart axes (right/live/chart-xaxis-open).
const WEIGHTS: &[&str] = &["100 - Thin", "200 - Extra Light", "300 - Light", "400 - Normal", "500 - Medium", "600 - Semi Bold", "700 - Bold", "800 - Extra Bold", "900 - Black"];
const OVERFLOW: &[&str] = &["Unspecified", "Clip", "Ellipsis", "Fade", "Visible"];
const ALIGN4: &[(char, &str)] = &[('\u{e185}', "Left"), ('\u{e182}', "Center"), ('\u{e183}', "Right"), ('\u{e184}', "Justify")];
/// Box Fit in the original's order and icons (lucide_icons_flutter codepoints.json: move e121,
/// square e167, scan e257, move-horizontal e1c6, move-vertical e1c7, x e1b2, shrink e220), as
/// the Image panel (right/strips/riveanimation zoomed: four-way arrows, four inward arrows).
pub const FIT_ICONS: &[(char, &str)] = &[('\u{e121}', "Fill"), ('\u{e167}', "Contain"), ('\u{e257}', "Cover"), ('\u{e1c6}', "Fit Width"),
    ('\u{e1c7}', "Fit Height"), ('\u{e1b2}', "None"), ('\u{e220}', "Scale Down")];
const SOURCE: &[&str] = &["Network", "Asset"];

static PIN_CODE: &[R] = &[
    r("Keyboard Type", "keyboard", F::Choice(&["Number", "Text", "Phone", "Email"], "Number")),
    r("Animation", "animation", F::Choice(&["Slide", "Fade", "Scale", "None"], "Slide")),
    r("Animation Curve", "curve", F::Choice(CURVES, "Unset")),
    r("Animation Duration (ms)", "duration", F::Opt),
    r("Obscure Text", "obscure", F::Switch(false)),
    r("Obscuring Character", "obscuring", F::Choice(&["*", "●", "•", "#"], "*")),
    r("Blink When Obscuring", "blink", F::Switch(false)),
    r("Blink Duration", "blink_ms", F::Int(500)),
    r("Hint Text", "hint", F::Switch(true)),
    r("Hint Character", "hint_char", F::Choice(&["●", "*", "-", "_"], "●")).when("hint"),
    r("Auto Focus", "autofocus", F::Switch(true)),
    r("Auto Fill", "autofill", F::Switch(false)),
    r("Pin Code Alignment", "align", F::Seg(MAIN6, "Space Evenly")),
    r("Pin Field Shape", "shape", F::Choice(&["Box", "Underline", "Circle"], "Box")),
    h("Field Height", "field_h", F::Num(44.0)), h("Field Width", "field_w", F::Num(44.0)),
    h("Border Radius", "radius", F::Num(12.0)), h("Border Width", "border_w", F::Num(2.0)),
    h("Active Color", "active", F::Color("Primary Text")), h("Inactive Color", "inactive", F::Color("Alternate")),
    h("Selected Color", "selected", F::Color("Primary")), h("Background Color", "background", F::Color("")),
    h("Error Text Height", "error_h", F::Num(16.0)), h("Error Border Width", "error_w", F::Opt),
    h("Error Border Color", "error_color", F::Color("")),
    r("Read Only", "read_only", F::Switch(false)),
    r("Haptic Feedback", "haptic", F::Switch(false)),
    r("Enable Active Fill", "active_fill", F::Switch(false)),
    r("Show Cursor", "cursor", F::Switch(true)),
    h("Cursor Color", "cursor_color", F::Color("")).when("cursor"),
    // right/strips/pincode: its own text style section.
    r("Pin Code Text Style", "", F::TextBlock),
];

static CHECKBOX_GROUP: &[R] = &[
    r("Disable", "disabled", F::Switch(false)),
    r("Item Padding", "item_pad", F::Pad(0.0, 0.0, 0.0, 0.0)),
    head("Checkbox Style"),
    h("Checked Color", "checked", F::Color("Primary")), h("Check Border Color", "border", F::Color("Secondary Text")),
    h("Check Color", "check", F::Color("Info")),
    r("Border Radius", "radius", F::Num(4.0)),
    head("Label Style"),
    r("Label Padding", "label_pad", F::Pad(0.0, 0.0, 0.0, 0.0)),
    r("Checked Label Text Style", "", F::TextBlock),
    head("Unchecked Label Text Style"),
    r("Theme Text Style", "unchecked.style", F::Style("Body Medium")),
    h("Font Size", "unchecked.size", F::Opt), h("Text Color", "unchecked.color", F::Color("")),
];

static CREDIT_CARD: &[R] = &[
    r("Obscure Card Number", "obscure_number", F::Switch(true)),
    r("Obscure CVV", "obscure_cvv", F::Switch(false)),
    r("Line Spacing", "spacing", F::Num(12.0)),
    r("Text Style", "", F::TextBlock),
    head("Input Decoration Properties"),
    r("Input Border Type", "border_type", F::Choice(&["Outline", "Underline", "None"], "Outline")),
    r("Filled", "filled", F::Switch(true)),
    h("Border Color", "border", F::Color("")), h("Fill Color", "fill", F::Color("Secondary Background")),
    h("Border Width", "border_w", F::Num(1.0)), h("Border Radius", "radius", F::Num(8.0)),
    r("Content Padding", "content_pad", F::Pad(12.0, 12.0, 12.0, 12.0)),
    r("Dense", "dense", F::Switch(false)),
];

static TEXT_FIELD: &[R] = &[
    r("Custom Label Style", "label.custom", F::Switch(false)),
    r("Theme Text Style", "label.style", F::Style("Label Medium")).when("label.custom"),
    h("Font Size", "label.size", F::Opt).when("label.custom"), h("Text Color", "label.color", F::Color("")).when("label.custom"),
    r("Custom Hint Style", "hint.custom", F::Switch(false)),
    r("Theme Text Style", "hint.style", F::Style("Label Medium")).when("hint.custom"),
    h("Font Size", "hint.size", F::Opt).when("hint.custom"), h("Text Color", "hint.color", F::Color("")).when("hint.custom"),
    r("Custom Error Style", "error.custom", F::Switch(false)),
    r("Theme Text Style", "error.style", F::Style("Body Small")).when("error.custom"),
    h("Font Size", "error.size", F::Opt).when("error.custom"), h("Text Color", "error.color", F::Color("Error")).when("error.custom"),
];

static DROP_DOWN: &[R] = &[
    head("DropDown Multi Select"),
    r("Allow Multi Select", "multi", F::Switch(false)),
    head("DropDown Search"),
    r("Is Searchable", "search", F::Switch(false)),
    r("Search Hint Text", "search_hint", F::Text("Search...")).when("search"),
    // 3..: drawn by right.rs after the text style (right/strips/dropdown).
    r("Max Height", "max_h", F::Opt),
    h("Fill Color", "fill", F::Color("Secondary Background")), h("Menu Elevation", "elevation", F::Num(2.0)),
    h("Border Width", "border_w", F::Num(0.0)), h("Focus Border Color", "focus_border", F::Color("")),
    r("Hides Underline", "hides_underline", F::Switch(false)),
    r("Fix Position", "fix_position", F::Switch(false)),
    h("Horizontal", "offset_x", F::Opt), h("Vertical", "offset_y", F::Opt),
    r("Icon", "icon", F::Icon("keyboard_arrow_down_rounded")),
    h("Icon Size", "icon_size", F::Num(24.0)), h("Icon Color", "icon_color", F::Color("Secondary Text")),
];

static CALENDAR: &[R] = &[
    r("Style", "style", F::Choice(&["Modern", "Classic"], "Modern")),
    r("Selection", "selection", F::Choice(&["Single Date", "Date Range"], "Single Date")),
    r("Initial Date", "initial", F::Text("")),
    h("Color", "color", F::Color("Primary")), h("Icon Colors", "icon_color", F::Color("Secondary Text")),
    r("Week View", "week", F::Switch(false)),
    r("Start week on Monday", "monday", F::Switch(false)),
    r("Row Height", "row_h", F::Num(40.0)),
    r("Header", "header", F::Choice(&["Label", "Hidden"], "Label")),
    h("Months Shown", "months", F::Int(1)), h("Cell Radius", "cell_radius", F::Num(8.0)),
    r("Show Outside Days", "outside", F::Switch(true)),
    r("Fixed Weeks", "fixed", F::Switch(false)),
    r("Show Week Numbers", "week_numbers", F::Switch(false)),
    r("Show Navigation", "nav", F::Switch(true)),
    r("Booked Dates", "booked", F::Text("")),
    r("Title Style", "title_style", F::Style("Title Medium")),
    r("Day of Week Style", "dow_style", F::Style("Label Medium")),
    r("Date Style", "date_style", F::Style("Body Medium")),
    r("Selected Date Style", "selected_style", F::Style("Title Small")),
    r("Today Date Style", "today_style", F::Style("Body Medium")),
    r("Booked Date Style", "booked_style", F::Style("Body Medium")),
    r("Inactive Date Style", "inactive_style", F::Style("Body Medium")),
];

static LANGUAGE: &[R] = &[
    r("", "", F::Size),
    h("Background Color", "background", F::Color("Secondary Background")), h("Border Radius", "radius", F::Num(8.0)),
    h("Border Color", "border", F::Color("#00000000")),
    h("Dropdown Items Color", "items", F::Color("")), h("Dropdown Icon Color", "icon", F::Color("")),
    h("Flag Size", "flag", F::Num(24.0)), h("Flag & Text Gap", "gap", F::Opt),
    r("Hide Flags", "hide_flags", F::Switch(true)),
    r("Text Style", "", F::TextBlock),
];

static AUDIO: &[R] = &[
    head("Audio Options"),
    r("Title", "title", F::Text("")),
    r("Audio Type", "source", F::Choice(SOURCE, "Network")),
    r("Path", "path", F::Path("https://filesamples.com/samples/audio/mp3/sample3.mp3")),
    r("Pause on Forward Navigation", "pause_nav", F::Switch(true)),
    r("Play in Background", "background", F::Choice(&["Disabled, restore on foreground", "Disabled", "Enabled"], "Disabled, restore on foreground")),
    head("Audio Player Properties"),
    h("Fill Color", "fill", F::Color("Secondary Background")), h("Playback Button Color", "button", F::Color("Primary")),
    h("Active Track Color", "active", F::Color("Primary")), h("Inactive Track Color", "inactive", F::Color("Alternate")),
    h("Elevation", "elevation", F::Num(0.0)),
    r("Title Text Style", "", F::TextBlock),
    // right/strips/audioplayer: the time under the track has its own style.
    head("Playback Duration Text Style"),
    r("Theme Text Style", "duration.style", F::Style("Label Medium")),
    h("Font Size", "duration.size", F::Opt), h("Text Color", "duration.color", F::Color("")),
];

static VIDEO: &[R] = &[
    r("", "", F::Size),
    r("Aspect Ratio", "aspect", F::Opt),
    r("Video Type", "source", F::Choice(SOURCE, "Network")),
    r("Path", "path", F::Path("https://assets.mixkit.co/videos/529/529-720.mp4")),
    r("Auto Play", "autoplay", F::Switch(false)),
    r("Loop Video", "loop", F::Switch(true)),
    r("Show Controls", "controls", F::Switch(true)),
    r("Allow Full Screen", "fullscreen", F::Switch(true)),
    r("Include Playback Speed Menu", "speed", F::Switch(false)),
    r("Load on Page Load", "preload", F::Switch(true)),
    r("Pause on Forward Navigation", "pause_nav", F::Switch(true)),
];

static YOUTUBE: &[R] = &[
    r("", "", F::Size),
    r("URL", "url", F::Path("https://www.youtube.com/watch?v=GpXjU-ieAKU")),
    r("Mute Video", "mute", F::Switch(false)),
    r("Show Controls", "controls", F::Switch(true)),
    r("Show Full Screen Control", "fullscreen", F::Switch(true)),
    r("Pause on Forward Navigation", "pause_nav", F::Switch(true)),
    r("Strict related videos", "strict", F::Switch(true)),
];

static MEDIA: &[R] = &[
    r("Media Path", "path", F::Text("")),
    r("UI Builder View", "view", F::Choice(&["Image", "Video"], "Image")),
    head("Image Properties"),
    r("", "", F::Size),
    r("Border Radius", "radius", F::Num(8.0)),
    r("Box Fit", "fit", F::Fit("Cover")),
    r("Cached", "cached", F::Switch(false)),
    head("Video Player Properties"),
    r("Aspect Ratio", "aspect", F::Opt),
    r("Auto Play", "autoplay", F::Switch(false)),
    r("Loop Video", "loop", F::Switch(true)),
    r("Show Controls", "controls", F::Switch(true)),
    r("Allow Full Screen", "fullscreen", F::Switch(true)),
    r("Include Playback Speed Menu", "speed", F::Switch(false)),
    r("Pause on Forward Navigation", "pause_nav", F::Switch(true)),
];

static PDF: &[R] = &[
    r("PDF Source", "source", F::Choice(SOURCE, "Network")),
    r("Network Path", "path", F::Path("http://www.pdf995.com/samples/pdf.pdf")),
    r("", "", F::Size),
    r("Horizontal Scroll", "horizontal", F::Switch(false)),
    head("Proxy Settings"),
    r("Use Proxy", "proxy", F::Switch(true)),
    r("Use Custom Proxy URL", "custom_proxy", F::Switch(false)),
    r("Proxy URL", "proxy_url", F::Text("")).when("custom_proxy"),
];

static WEB_VIEW: &[R] = &[
    r("", "", F::Size),
    r("Webview URL", "url", F::Path("https://flutter.dev")),
    r("Load content from HTML", "html_on", F::Switch(false)),
    r("HTML", "html", F::Long("")).when("html_on"),
    r("Bypass Domain Restrictions", "bypass", F::Switch(false)),
    r("Force Allow Vertical Scrolling", "vertical", F::Switch(false)),
    r("Force Allow Horizontal Scrolling", "horizontal", F::Switch(false)),
];

static GOOGLE_MAP: &[R] = &[
    r("Num Markers", "markers", F::Choice(&["Multiple", "Single", "None"], "None")),
    r("Marker Type", "marker_type", F::Choice(&["Document", "LatLng", "Data Type"], "Document")).when("markers!=None"),
    r("Marker Document", "marker_document", F::Text("")).when("markers=Single&marker_type=Document"),
    r("Marker LatLng", "marker_latlng", F::Text("")).when("markers=Single&marker_type=LatLng"),
    r("Marker Data Type", "marker_data", F::Text("")).when("markers=Single&marker_type=Data Type"),
    r("Marker Documents", "marker_documents", F::Long("")).when("markers=Multiple&marker_type=Document"),
    r("Marker LatLngs", "marker_latlngs", F::Long("")).when("markers=Multiple&marker_type=LatLng"),
    r("Marker Data Types", "marker_datas", F::Long("")).when("markers=Multiple&marker_type=Data Type"),
    r("Marker Icon", "marker_icon", F::Choice(&["Default", "Asset"], "Default")),
    r("Marker Color", "marker_color", F::Choice(&["Violet", "Red", "Orange", "Yellow", "Green", "Cyan", "Azure", "Blue", "Magenta", "Rose"], "Violet")),
    r("Map Type", "map_type", F::Choice(&["Roadmap", "Satellite", "Terrain", "Hybrid"], "Roadmap")),
    r("Map Style", "map_style", F::Choice(&["Standard", "Silver", "Retro", "Dark", "Night", "Aubergine"], "Standard")),
    h("Initial Map Center (Lat, Lng)", "lat", F::Dec("13.106061")), h(" ", "lng", F::Dec("-59.613158")),
    r("Initial Map Zoom", "zoom", F::Num(14.0)),
    r("Allow Interacting with the Map", "interact", F::Switch(true)),
    r("Allow Zooming the Map", "zooming", F::Switch(true)),
    r("Show Zoom Buttons on the Map", "zoom_buttons", F::Switch(true)),
    r("Map Takes Gesture Preference", "gestures", F::Switch(false)),
    r("Show User Location", "user_location", F::Switch(false)),
    r("Show Compass", "compass", F::Switch(false)),
    r("Show Map Toolbar", "toolbar", F::Switch(false)),
    r("Show Traffic on Map", "traffic", F::Switch(false)),
    r("Center Map on Marker Tap", "center_tap", F::Switch(true)),
    r("Update Page On Map Move", "update_move", F::Switch(false)),
];

static STATIC_MAP: &[R] = &[
    r("Mapbox API Key", "key", F::Text("")),
    r("Get it from mapbox.com", "", F::Note),
    h("Location (Lat, Lng)", "lat", F::Dec("9.341465")), h(" ", "lng", F::Dec("-79.891704")),
    r("Map Style", "style", F::Choice(&["Light", "Dark", "Streets", "Outdoors", "Satellite"], "Light")),
    h("Map Zoom", "zoom", F::Int(12)), h("Map Tilt", "tilt", F::Num(0.0)),
    h("Map Rotation", "rotation", F::Num(0.0)),
    h("Map Marker Color", "marker_color", F::Color("")),
    r("Map Marker URL", "marker_url", F::Text("")),
    r("Marker will not be resized from URL", "", F::Note),
    head("Static Map Image"),
    r("", "", F::Size),
    r("Border Radius", "radius", F::Num(0.0)),
    r("Cached", "cached", F::Switch(false)),
    r("Box Fit", "fit", F::Fit("Cover")),
];

// right/strips/placepicker: "Button Default Style" is the panel's own section (widget_specs::title).
static PLACE_PICKER: &[R] = &[
    h("Width", "w", F::Num(200.0)), h("Height", "h", F::Num(40.0)),
    h("Fill Color", "fill", F::Color("Primary")), h("Elevation", "elevation", F::Num(0.0)),
    h("Border Color", "border", F::Color("#00000000")), h("Border Width", "border_w", F::Num(1.0)),
    r("Border Radius", "radius", F::Num(8.0)),
    head("Button Text"),
    r("Text", "", F::MainText),
    r("", "", F::TextBlock),
    // right/strips/placepicker: "Icon ⚙" with the icon (Place ×), its size and colour and its
    // padding (Max Lines sits beside Text Align in the text block).
    head_var("Icon", "icon"),
    r("", "icon", F::Icon("place")),
    h("Icon Size", "icon_size", F::Num(16.0)), h("Icon Color", "icon_color", F::Color("Info")),
    r("Icon Padding", "btn_pad", F::Pad(0.0, 0.0, 0.0, 0.0)),
];

static BARCODE: &[R] = &[
    r("Barcode Dimensions", "dims", F::Choice(&["2D Barcode", "1D Barcode"], "2D Barcode")),
    r("Barcode Type", "type", F::Choice(&["QR-Code", "Data Matrix", "PDF417", "Aztec"], "QR-Code")).when("dims=2D Barcode"),
    r("Barcode Type", "type1", F::Choice(&["Code 128", "Code 39", "Code 93", "EAN-13", "EAN-8", "UPC-A", "ITF"], "Code 128")).when("dims=1D Barcode"),
    r("Barcode Value", "value", F::Text("https://flutterflow.io/")),
    h("Width", "w", F::Num(200.0)), h("Height", "h", F::Num(200.0)),
    h("Foreground Color", "fg", F::Color("Primary Text")), h("Background Color", "bg", F::Color("#00000000")),
    // round19/code/Barcode.dart: drawText true; right/strips/barcode: on, greyed for a 2D code.
    r("Show Text", "show_text", F::Switch(true)),
];

static CHART: &[R] = &[
    r("Chart Type", "type", F::Choice(&["Line", "Bar", "Pie"], "Line")),
    head("Chart Data"),
    // right/strips/chart: "Data Source ⚙" ("Unset" until chosen; here a variable or typed
    // values, comma separated) and "Legend Name".
    r("Data Source", "values", F::Text("")),
    r("Legend Name", "legend", F::Text("")),
    head("Line Properties"),
    h("Line Color", "color", F::Color("Primary")), h("Line Thickness", "thickness", F::Num(2.0)),
    r("Curved Lines", "curved", F::Switch(true)),
    r("Prevent overshooting", "overshoot", F::Switch(false)).when("curved"),
    r("Dashed Line", "dashed", F::Switch(false)),
    r("Show Dots", "dots", F::Switch(false)),
    r("Fill Below Line", "fill_below", F::Switch(true)),
    h("Fill Color", "fill", F::Color("Accent 1")).when("fill_below"),
    head("Chart Properties"),
    h("Width", "w", F::Num(370.0)), h("Height", "h", F::Num(230.0)),
    r("Show Legend", "legend_on", F::Switch(false)),
    head("Chart Styling Properties"),
    h("Background Color", "background", F::Color("Secondary Background")),
    r("Show Grid", "grid", F::Switch(false)),
    r("Show Border", "border", F::Switch(false)),
    // right/strips/chart: off on a new chart.
    r("Enable Tooltip", "tooltip", F::Switch(false)),
    r("Axis Bounds", "", F::Note),
    // right/compare/R-chart: one line of four, Min X | Min Y | Max X | Max Y.
    q("Min X", "min_x", F::Opt), q("Min Y", "min_y", F::Opt), q("Max X", "max_x", F::Opt), q("Max Y", "max_y", F::Opt),
    // right/live/chart-xaxis-open: each axis has a title, Show Labels, Label Interval | Reserved
    // Size and the labels' text look (theme style, size, colour shown here).
    head("X Axis Properties"),
    r("Title Text Properties", "", F::Note),
    r("Text", "x_title", F::Text("")),
    r("Theme Text Style", "x_title_style", F::Style("Body Medium")),
    r("Font Family", "x_title_family", F::Choice(&["Secondary Family", "Primary Family"], "Secondary Family")),
    r("Font Weight", "x_title_weight", F::Choice(WEIGHTS, "400 - Normal")),
    h("Font Size", "x_title_size", F::Num(14.0)), h("Text Color", "x_title_color", F::Color("")),
    r("Text Align", "x_title_align", F::Seg(ALIGN4, "Left")),
    r("Shadows", "x_title_shadows", F::Shadows),
    r("Text Overflow Replacement", "x_title_overflow", F::Choice(OVERFLOW, "Unspecified")),
    r("Show Labels", "x_labels", F::Switch(false)),
    h("Label Interval", "x_interval", F::Num(10.0)), h("Reserved Size", "x_reserved", F::Num(32.0)),
    r("Label Text Properties", "", F::Note),
    r("Theme Text Style", "x_label_style", F::Style("Body Medium")),
    r("Font Family", "x_label_family", F::Choice(&["Secondary Family", "Primary Family"], "Secondary Family")),
    r("Font Weight", "x_label_weight", F::Choice(WEIGHTS, "400 - Normal")),
    h("Font Size", "x_label_size", F::Num(14.0)), h("Text Color", "x_label_color", F::Color("")),
    r("Text Align", "x_label_align", F::Seg(ALIGN4, "Left")),
    r("Shadows", "x_label_shadows", F::Shadows),
    r("Text Overflow Replacement", "x_label_overflow", F::Choice(OVERFLOW, "Unspecified")),
    head("Y Axis Properties"),
    r("Title Text Properties", "", F::Note),
    r("Text", "y_title", F::Text("")),
    r("Theme Text Style", "y_title_style", F::Style("Body Medium")),
    r("Font Family", "y_title_family", F::Choice(&["Secondary Family", "Primary Family"], "Secondary Family")),
    r("Font Weight", "y_title_weight", F::Choice(WEIGHTS, "400 - Normal")),
    h("Font Size", "y_title_size", F::Num(14.0)), h("Text Color", "y_title_color", F::Color("")),
    r("Text Align", "y_title_align", F::Seg(ALIGN4, "Left")),
    r("Shadows", "y_title_shadows", F::Shadows),
    r("Text Overflow Replacement", "y_title_overflow", F::Choice(OVERFLOW, "Unspecified")),
    r("Show Labels", "y_labels", F::Switch(false)),
    h("Label Interval", "y_interval", F::Num(10.0)), h("Reserved Size", "y_reserved", F::Num(32.0)),
    r("Label Text Properties", "", F::Note),
    r("Theme Text Style", "y_label_style", F::Style("Body Medium")),
    r("Font Family", "y_label_family", F::Choice(&["Secondary Family", "Primary Family"], "Secondary Family")),
    r("Font Weight", "y_label_weight", F::Choice(WEIGHTS, "400 - Normal")),
    h("Font Size", "y_label_size", F::Num(14.0)), h("Text Color", "y_label_color", F::Color("")),
    r("Text Align", "y_label_align", F::Seg(ALIGN4, "Left")),
    r("Shadows", "y_label_shadows", F::Shadows),
    r("Text Overflow Replacement", "y_label_overflow", F::Choice(OVERFLOW, "Unspecified")),
];

static EXPANDABLE: &[R] = &[
    r("Active View", "view", F::Choice(&["Collapsed", "Expanded"], "Collapsed")),
    r("Initially Expanded", "initial", F::Switch(false)),
    r("Tap Header to Toggle", "tap_header", F::Switch(true)),
    r("Tap Body to Expand", "tap_expand", F::Switch(false)),
    r("Tap Body to Collapse", "tap_collapse", F::Switch(false)),
    head("Style Properties"),
    r("", "", F::Size),
    h("Background Color", "background", F::Color("")),
    r("Header Alignment", "header_align", F::Choice(&["Center", "Start", "End"], "Center")),
    head("Icon Properties"),
    r("Has Icon", "has_icon", F::Switch(true)),
    r("Collapsed Icon", "collapsed_icon", F::Icon("expand_more")).when("has_icon"),
    r("Expanded Icon", "expanded_icon", F::Icon("expand_less")).when("has_icon"),
    h("Icon Size", "icon_size", F::Opt).when("has_icon"), h("Icon Color", "icon_color", F::Color("")).when("has_icon"),
];

static RIVE: &[R] = &[
    r("Animation Source", "source", F::Choice(SOURCE, "Network")),
    r("Path", "path", F::Path("https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv")),
    // right/strips/riveanimation: the artboards and animations read from the file, Main Loop ticked.
    r("Artboard", "artboard", F::RiveArtboard("New Artboard")),
    r("Animations", "animations", F::RiveAnimations("Main Loop")),
    r("Animation Type", "type", F::Choice(&["Once", "Loop"], "Once")),
    r("Auto Animate", "auto", F::Check(true)),
    h("Width", "w", F::Num(150.0)), h("Height", "h", F::Num(130.0)),
    // round19/code/RiveAnimation.dart: fit cover.
    r("Box Fit", "fit", F::Fit("Cover")),
];

static LOTTIE: &[R] = &[
    r("Animation Source", "source", F::Choice(SOURCE, "Network")),
    r("Path", "path", F::Path("https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json")),
    // right/lottieanimation: Auto Animate ticked for a new Lottie, as a checkbox under its label.
    r("Auto Animate", "auto", F::Check(true)),
    r("Animation Type", "type", F::Choice(&["Loop", "Once"], "Loop")),
    r("Frame Rate", "frame_rate", F::Opt),
    h("Width", "w", F::Num(200.0)), h("Height", "h", F::Num(200.0)),
    r("Box Fit", "fit", F::Fit("Contain")),
];

static SWIPEABLE: &[R] = &[
    r("Loop", "loop", F::Switch(false)),
    r("Allowed Swipe Direction", "direction", F::Choice(&["All", "Horizontal", "Vertical"], "All")),
    // right/strips/swipeablestack: Swipe Threshold | Max Angle and the offsets are empty until set.
    h("Card Display Count", "count", F::Int(3)), h("Next Card Scale", "scale", F::Num(0.9)),
    h("Swipe Threshold", "threshold", F::Opt), h("Max Angle", "max_angle", F::Opt),
    r("Back Card Offset", "", F::Note),
    h("Horizontal", "offset_x", F::Opt), h("Vertical", "offset_y", F::Opt),
    r("Card Padding", "card_pad", F::Pad(0.0, 0.0, 0.0, 0.0)),
];

static DRAGGABLE: &[R] = &[
    r("Type", "type", F::Choice(&["String", "Integer", "Double", "Boolean"], "String")),
    r("Value", "value", F::Text("")),
    // right/live/draggable-*-open: two folded sections, each a switch; when on, the second and
    // third children are what shows in place and under the pointer.
    head("Child When Dragging"),
    r("Enable", "child_when_dragging", F::Switch(false)),
    head("Feedback"),
    r("Use Custom Feedback", "custom_feedback", F::Switch(false)),
];

static MOUSE_REGION: &[R] = &[
    r("Opaque", "opaque", F::Switch(false)),
    r("Mouse Cursor", "cursor", F::Choice(&["Automatic", "Basic", "Click", "Text", "Forbidden", "Grab", "Grabbing", "Move", "Help", "Wait", "Precise", "None"], "Automatic")),
];

static FLIPPABLE: &[R] = &[
    r("Edit Back of Card", "back", F::Switch(false)),
    r("Flip on Tap", "flip_tap", F::Switch(true)),
    r("Flip Direction", "direction", F::Choice(&["Horizontal", "Vertical"], "Horizontal")),
    r("Flip Animation Duration (ms)", "duration", F::Int(400)),
];

static TRANSFORM: &[R] = &[
    r("Transform Type", "type", F::Choice(&["Rotate", "Scale", "Translate"], "Rotate")),
    r("Rotate (degree)", "rotate", F::Num(0.0)).when("type=Rotate"),
    r("Scale", "scale", F::Num(1.0)).when("type=Scale"),
    h("Translate X", "dx", F::Num(0.0)).when("type=Translate"), h("Translate Y", "dy", F::Num(0.0)).when("type=Translate"),
    // right/strips/transform: the origin as an alignment.
    r("Transform Origin and Alignment", "origin", F::Choice(&["Center", "Top Left", "Top Center", "Top Right", "Center Left", "Center Right", "Bottom Left", "Bottom Center", "Bottom Right"], "Center")),
    r("Implicit Animation", "animate", F::Switch(false)),
];

static STICKY_HEADER: &[R] = &[
    r("Allow Header Overlap", "overlap", F::Switch(false)),
];

static TOOLTIP: &[R] = &[
    r("Show Tooltip on Focus", "focus", F::Switch(false)),
    h("Tail Width", "tail_w", F::Num(24.0)), h("Tail Length", "tail_l", F::Num(12.0)),
    h("Background Color", "background", F::Color("Secondary Background")), h("Offset", "offset", F::Num(4.0)),
    h("Border Radius", "radius", F::Num(8.0)), h("Elevation", "elevation", F::Num(4.0)),
    h("Wait Duration (ms)", "wait", F::Opt), h("Show Duration (ms)", "show", F::Opt),
];

static RADIO: &[R] = &[
    r("Change Selected Text Style", "selected.custom", F::Switch(true)),
    head("Radio Button Selected Text Style"),
    r("Theme Text Style", "selected.style", F::Style("Body Medium")).when("selected.custom"),
    h("Font Size", "selected.size", F::Opt).when("selected.custom"), h("Text Color", "selected.color", F::Color("Primary Text")).when("selected.custom"),
    head("Radio Button Properties"),
    h("Option Height", "height", F::Num(32.0)), h("Option Width", "width", F::Opt),
    r("Option Spacing", "spacing", F::Opt),
    r("Margin", "margin", F::Pad(0.0, 0.0, 0.0, 0.0)),
    r("Axis", "axis", F::Choice(&["Vertical", "Horizontal"], "Vertical")),
    r("Alignment", "align", F::Choice(&["Start", "Center", "End"], "Start")),
    r("Button Position", "position", F::Choice(&["Left", "Right"], "Left")),
    h("Selected Color", "selected_color", F::Color("Primary")), h("Unselected Color", "unselected_color", F::Color("Secondary Text")),
    r("Allow Unselected", "allow_unselected", F::Switch(false)),
    r("Disable", "disable", F::Switch(false)),
];

/// The rows of a widget kind (empty for widgets drawn by their own code).
pub fn rows(kind: Kind) -> &'static [R] {
    match kind {
        Kind::PinCode => PIN_CODE,
        Kind::CheckboxGroup => CHECKBOX_GROUP,
        Kind::CreditCardForm => CREDIT_CARD,
        Kind::TextField => TEXT_FIELD,
        Kind::DropDown => DROP_DOWN,
        Kind::Calendar => CALENDAR,
        Kind::LanguageSelector => LANGUAGE,
        Kind::AudioPlayer => AUDIO,
        Kind::VideoPlayer => VIDEO,
        Kind::YoutubePlayer => YOUTUBE,
        Kind::MediaDisplay => MEDIA,
        Kind::PdfViewer => PDF,
        Kind::WebView => WEB_VIEW,
        Kind::GoogleMap => GOOGLE_MAP,
        Kind::StaticMap => STATIC_MAP,
        Kind::PlacePicker => PLACE_PICKER,
        Kind::Barcode => BARCODE,
        Kind::Chart => CHART,
        Kind::Expandable => EXPANDABLE,
        Kind::RiveAnimation => RIVE,
        Kind::LottieAnimation => LOTTIE,
        Kind::SwipeableStack => SWIPEABLE,
        Kind::Draggable => DRAGGABLE,
        Kind::MouseRegion => MOUSE_REGION,
        Kind::FlippableCard => FLIPPABLE,
        Kind::Transform => TRANSFORM,
        Kind::Tooltip => TOOLTIP,
        Kind::RadioButton => RADIO,
        Kind::StickyHeader => STICKY_HEADER,
        _ => &[],
    }
}

/// The section title of a spec-drawn widget (captures), when it differs from "<Kind> Properties".
pub fn title(kind: Kind) -> Option<&'static str> {
    Some(match kind {
        Kind::PinCode => "Pin Code Properties",
        Kind::Calendar => "Calendar",
        Kind::LanguageSelector => "Language Selector",
        Kind::AudioPlayer => "Audio Player",
        Kind::VideoPlayer => "Video Player",
        Kind::YoutubePlayer => "YouTube Player",
        Kind::MediaDisplay => "Media Display",
        Kind::PdfViewer => "PDF Viewer",
        Kind::WebView => "WebView",
        Kind::GoogleMap => "Google Map",
        Kind::StaticMap => "Static Map",
        Kind::PlacePicker => "Button Default Style",
        Kind::Barcode => "Barcode",
        Kind::Chart => "Chart",
        Kind::Expandable => "Expandable Properties",
        Kind::RiveAnimation => "Rive Animation",
        Kind::LottieAnimation => "Lottie Animation",
        Kind::SwipeableStack => "SwipeableStack Properties",
        Kind::Draggable => "Draggable Properties",
        Kind::MouseRegion => "Mouse Region Properties",
        Kind::FlippableCard => "Flippable Card Properties",
        Kind::Transform => "Transform Properties",
        Kind::CreditCardForm => "Credit Card Form",
        Kind::StickyHeader => "Sticky Header Properties",
        _ => return None,
    })
}

/// Whether the widget's property sheet has a row for this key.
pub fn has_row(kind: Kind, key: &str) -> bool { row(kind, key).is_some() }

fn row(kind: Kind, key: &str) -> Option<&'static R> {
    // A head_var carries the key for its ⚙ only; the default is on the row under it.
    rows(kind).iter().find(|r| r.key == key && !matches!(r.f, F::Head))
}

/// A value as text: the widget's own, else the row's default.
/// The switch rows that carry the "Set from variable" ⚙ in the original (right/strips, OCR: the
/// icon reads as a trailing mark after the label). Numbers, colours, texts and icons always do.
pub const VARIABLE_SWITCHES: &[(&str, &str)] = &[("PinCode", "Obscure Text"), ("PinCode", "Haptic Feedback"), ("AudioPlayer", "Pause on Forward Navigation"), ("Calendar", "Fixed Weeks"), ("Calendar", "Show Navigation"), ("Calendar", "Show Outside Days"), ("Calendar", "Show Week Numbers"), ("Calendar", "Start week on Monday"), ("Calendar", "Week View"), ("Chart", "Prevent overshooting"), ("Chart", "Show Grid"), ("CreditCardForm", "Obscure Card Number"), ("DropDown", "Hides Underline"), ("DropDown", "Hint Text"), ("Expandable", "Tap Body to Expand"), ("FlippableCard", "Flip on Tap"), ("GoogleMap", "Center Map on Marker Tap"), ("GoogleMap", "Show Compass"), ("GoogleMap", "Show Traffic on Map"), ("GoogleMap", "Show User Location"), ("LanguageSelector", "Hide Flags"), ("LottieAnimation", "Auto Animate"), ("MediaDisplay", "Allow Full Screen"), ("MediaDisplay", "Auto Play"), ("MediaDisplay", "Include Playback Speed Menu"), ("MediaDisplay", "Loop Video"), ("MediaDisplay", "Pause on Forward Navigation"), ("MediaDisplay", "Show Controls"), ("MouseRegion", "Opaque"), ("PdfViewer", "Horizontal Scroll"), ("PinCode", "Blink When Obscuring"), ("PinCode", "Enable Active Fill"), ("PinCode", "Read Only"), ("RiveAnimation", "Auto Animate"), ("StickyHeader", "Allow Header Overlap"), ("SwipeableStack", "Loop"), ("TextField", "Filled"), ("TextField", "Hint Text"), ("TextField", "Read Only"), ("VideoPlayer", "Allow Full Screen"), ("VideoPlayer", "Include Playback Speed Menu"), ("VideoPlayer", "Loop Video"), ("VideoPlayer", "Show Controls"), ("WebView", "Bypass Domain Restrictions"), ("WebView", "Force Allow Horizontal Scrolling"), ("WebView", "Force Allow Vertical Scrolling"), ("YoutubePlayer", "Mute Video"), ("YoutubePlayer", "Pause on Forward Navigation"), ("YoutubePlayer", "Show Controls"), ("YoutubePlayer", "Strict related videos")];
/// Optional numbers the original shows half wide and without ⚙ (right/strips/lottieanimation,
/// videoplayer, mediadisplay).
pub const PLAIN_HALF: &[(&str, &str)] = &[("LottieAnimation", "frame_rate"), ("VideoPlayer", "aspect"), ("MediaDisplay", "aspect")];
pub fn plain_half(kind: Kind, key: &str) -> bool { PLAIN_HALF.iter().any(|(k, c)| *k == kind.label() && *c == key) }
pub fn variable_switch(kind: Kind, label: &str) -> bool { VARIABLE_SWITCHES.iter().any(|(k, l)| *k == kind.label() && *l == label) }

pub fn raw(p: &Props, kind: Kind, key: &str) -> String {
    if let Some(v) = p.spec.get(key) { return v.clone(); }
    // A chart's extra series ("values@1"...) default to the first series' rows.
    let key = key.split_once('@').map(|(base, _)| base).unwrap_or(key);
    match row(kind, key).map(|r| r.f) {
        Some(F::Switch(v)) | Some(F::Check(v)) => v.to_string(),
        Some(F::Num(v)) => v.to_string(),
        Some(F::Int(v)) => v.to_string(),
        Some(F::Dec(v)) => v.to_string(),
        Some(F::Path(v)) | Some(F::Fit(v)) | Some(F::RiveArtboard(v)) | Some(F::RiveAnimations(v)) => v.to_string(),
        Some(F::Text(v)) | Some(F::Long(v)) | Some(F::Choice(_, v)) | Some(F::Seg(_, v)) | Some(F::Color(v)) | Some(F::Style(v)) | Some(F::Icon(v)) => v.to_string(),
        Some(F::Pad(a, b, c, d)) => format!("{a},{b},{c},{d}"),
        _ => String::new(),
    }
}

pub fn on(p: &Props, kind: Kind, key: &str) -> bool { raw(p, kind, key) == "true" }
pub fn num(p: &Props, kind: Kind, key: &str) -> f32 { raw(p, kind, key).trim().parse().unwrap_or(0.0) }
/// A width or height as Dart: double.infinity for ∞, a share of the screen in % mode, else the number.
pub fn dim(p: &Props, kind: Kind, key: &str) -> String {
    let v = num(p, kind, key);
    let axis = if key.starts_with('w') { "width" } else { "height" };
    if v.is_infinite() { "double.infinity".into() }
    else if p.spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%") { format!("MediaQuery.sizeOf(context).{axis} * {:.2}", v / 100.0) }
    else { format!("{v:.1}") }
}
pub fn opt(p: &Props, kind: Kind, key: &str) -> Option<f32> { raw(p, kind, key).trim().parse().ok().filter(|v: &f32| v.is_finite()) }
pub fn text(p: &Props, kind: Kind, key: &str) -> String { raw(p, kind, key) }
pub fn pad(p: &Props, kind: Kind, key: &str) -> [f32; 4] {
    let v: Vec<f32> = raw(p, kind, key).split(',').map(|s| s.trim().parse().unwrap_or(0.0)).collect();
    [v.first().copied().unwrap_or(0.0), v.get(1).copied().unwrap_or(0.0), v.get(2).copied().unwrap_or(0.0), v.get(3).copied().unwrap_or(0.0)]
}
pub fn color(p: &Props, kind: Kind, key: &str) -> ColorRef { decode_color(&raw(p, kind, key)) }

pub fn decode_color(s: &str) -> ColorRef {
    let s = s.trim();
    if s.is_empty() { return ColorRef::None; }
    if let Some(hex) = s.strip_prefix('#') {
        let n = |i: usize| u8::from_str_radix(hex.get(i..i + 2).unwrap_or("ff"), 16).unwrap_or(255);
        return ColorRef::Custom([n(0), n(2), n(4), if hex.len() >= 8 { n(6) } else { 255 }]);
    }
    ColorRef::theme(s)
}

pub fn encode_color(c: &ColorRef) -> String {
    match c {
        ColorRef::None => String::new(),
        ColorRef::Theme(n) => n.clone(),
        ColorRef::Custom(v) => format!("#{:02x}{:02x}{:02x}{:02x}", v[0], v[1], v[2], v[3]),
    }
}

/// Whether a row shows, given its `when`: "key" (on), "key=value", "key!=value", several joined
/// by "&" (all of them).
pub fn visible(p: &Props, kind: Kind, row: &R) -> bool {
    if row.when.is_empty() { return true; }
    row.when.split('&').all(|condition| {
        if let Some((key, value)) = condition.split_once("!=") { return raw(p, kind, key) != value; }
        match condition.split_once('=') {
            Some((key, value)) => raw(p, kind, key) == value,
            None => on(p, kind, condition),
        }
    })
}

/// A row label's hover text in the original.
pub fn tip(kind: Kind, key: &str) -> Option<&'static str> {
    match (kind, key) {
        (Kind::GoogleMap, "marker_type") => Some("Set whether to populate these markers from Firestore Document(s), LatLng(s), or Data Type(s). Documents and data types must include a LatLng field."),
        (Kind::GoogleMap, "marker_color") => Some("NOTE: Marker color does not work in Flutter web, but will render correctly on mobile."),
        _ => None,
    }
}

/// The Google Map's LatLng markers ("lat, lng" per line), by its Num Markers and Marker Type.
pub fn map_markers(p: &Props, kind: Kind) -> Vec<(f64, f64)> {
    if raw(p, kind, "marker_type") != "LatLng" { return vec![]; }
    let source = match raw(p, kind, "markers").as_str() { "Single" => raw(p, kind, "marker_latlng"), "Multiple" => raw(p, kind, "marker_latlngs"), _ => return vec![] };
    source.lines().filter_map(|line| {
        let (lat, lng) = line.split_once(',')?;
        let (lat, lng) = (lat.trim().parse::<f64>().ok()?, lng.trim().parse::<f64>().ok()?);
        ((-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lng)).then_some((lat, lng))
    }).take(if raw(p, kind, "markers") == "Single" { 1 } else { usize::MAX }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Node;

    #[test]
    fn defaults_come_from_the_captures_and_values_round_trip() {
        let mut node = Node::new(Kind::PinCode);
        assert_eq!(text(&node.props, Kind::PinCode, "animation"), "Slide");
        assert!(on(&node.props, Kind::PinCode, "autofocus"));
        assert_eq!(num(&node.props, Kind::PinCode, "field_h"), 44.0);
        assert_eq!(color(&node.props, Kind::PinCode, "selected"), ColorRef::theme("Primary"));
        assert_eq!(opt(&node.props, Kind::PinCode, "error_w"), None);
        node.props.spec.insert("error_w".into(), "3".into());
        assert_eq!(opt(&node.props, Kind::PinCode, "error_w"), Some(3.0));
        assert_eq!(decode_color(&encode_color(&ColorRef::Custom([1, 2, 3, 0]))), ColorRef::Custom([1, 2, 3, 0]));
        assert!(!visible(&node.props, Kind::Transform, &TRANSFORM[2]));
        // Every key is unique within its widget, so a value never answers two rows.
        for kind in [Kind::PinCode, Kind::CheckboxGroup, Kind::Calendar, Kind::Chart, Kind::GoogleMap, Kind::TextField, Kind::RadioButton] {
            let keys: Vec<_> = rows(kind).iter().filter(|r| !r.key.is_empty()).map(|r| r.key).collect();
            let unique: std::collections::HashSet<_> = keys.iter().collect();
            assert_eq!(keys.len(), unique.len(), "{kind:?}");
        }
    }
}
