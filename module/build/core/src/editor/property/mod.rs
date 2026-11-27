//! Right side: page settings and the properties, actions and animations of the selected widget.

use crate::core::model::*;
use ecolor::Color32;

/// The head's fields: #121415 edged #2E333A, 8 round (03-column/01-panneau-haut).
pub const HEAD_FIELD_FILL: Color32 = Color32::from_rgb(0x12, 0x14, 0x15);
pub const HEAD_FIELD_EDGE: Color32 = Color32::from_rgb(0x2E, 0x33, 0x3A);
/// A head button's hover, a tooltip's edge (03-column/42-hover-style-theme, 40-hover-titre-type).
pub const HEAD_HOVER: Color32 = Color32::from_rgb(0x1B, 0x1E, 0x22);
pub const TIP_EDGE: Color32 = Color32::from_rgb(0x28, 0x2C, 0x32);

/// The tooltips' text size (03-column/49-hover-onglet-6: « Documentation & Accessibility » 172 wide).
pub const TIP_SIZE: f32 = 12.0;

/// The name an instance goes by while it has none of its own: its component's (CardMediaList), its custom widget's
/// (CameraRecord), as FlutterFlow's panel heads it (04-, 05-…-rightpanel.png); else its kind's.
pub fn default_name(project: &Project, n: &Node) -> String {
    match n.kind {
        Kind::ComponentRef => project.component(n.props.component()).map(|c| c.name.clone()).unwrap_or_else(|| n.kind.label().to_string()),
        Kind::CustomWidget if !n.props.custom_name().is_empty() => n.props.custom_name().clone(),
        // A slidable ListTile is still « ListTile » (31-slidablelisttile/01-ajout), a PaginatedDataTable « DataTable »
        // (21-datatable/01-ajout).
        _ => crate::core::model::default_name(n.kind).to_string(),
    }
}

pub const TAB_BAR_FILL: Color32 = Color32::from_rgb(0x1B, 0x1E, 0x22);
pub const TAB_BAR_EDGE: Color32 = Color32::from_rgb(0x23, 0x27, 0x2D);

// ---------------------------------------------------------------- property helpers

pub fn matches_query(q: &str, title: &str) -> bool {
    q.is_empty() || title.to_lowercase().contains(&q.to_lowercase())
}

/// The description a section title shows in its ⓘ (App strings; right/hover/i-*). Kind-specific first.
pub fn section_info(kind: &str, title: &str) -> Option<&'static str> {
    if kind == "AppBar" { return crate::editor::property::app_bar::section_info(title); }
    Some(match (kind, title) {
        (_, "Padding") => "Sets the padding of this Widget.\nYou can set the (Left, Top, Right, Bottom) values\nindependently, or at the same time.",
        (_, "Alignment") => "Where to position this widget within its parent.",
        // The page's (01-page/42-, 43-, 04-hover-info-*).
        (_, "Page (Scaffold) Properties") => "Basic properties for the default scaffold of the page.",
        (_, "Nav Bar Item Properties") => "Properties of the Nav Bar item for this page.",
        (_, "Additional Flutter Properties") => crate::editor::property::page_panel::TIP_FLUTTER,
        ("Text", "Text Properties") => "Appearance properties for this text.",
        (_, "Value Key") => "A key that uniquely identifies this widget. This is primarily used for testing but will be present in the generated application code.",
        ("ListTile" | "SlidableListTile", "Slidable Properties") => "Toggle whether this ListTile is slidable and add slidable actions.",
        ("ListTile" | "SlidableListTile", "Style Properties") => "Appearance properties for this ListTile.",
        (_, "Carousel Properties") => "Appearance and behavior properties for this carousel.",
        (_, "PageView Properties" | "Page View Properties") => "Appearance and behavior properties for this PageView.",
        (_, "Expandable Properties") => "Appearance and behavior properties for this Expandable widget. This widget consists of a Header, Collapsed version, and Expanded version. You can edit each of these widgets as you please and toggle whether you are currently editing the collapsed or expanded section.",
        ("CountController", "Container Properties") => "Appearance properties for the CountController container.",
        ("CountController", _) if title.starts_with("Count") => "Appearance properties for this CountController.",
        ("AudioPlayer", "Audio Player") => "Appearance properties for this Audio Player.",
        ("DropDown", "DropDown Properties") => "Appearance properties for this Dropdown.",
        ("DropDown", "DropDown Search") => "Search properties for this DropDown.",
        ("DropDown", "DropDown Multi Select") => "Multi select properties for this DropDown.",
        ("Container", "Container Properties") => "Appearance properties for this container.",
        ("Card", "Card Properties") => "Layout properties for this card.",
        ("ListView", "ListView Properties") => "Layout properties for this ListView.",
        ("Column", "Column Properties") => "Layout properties for this column.",
        ("Row", "Row Properties") => "Layout properties for this row.",
        ("Flex", "Flex Properties") => "Layout properties for this flex widget.",
        ("GridView", "GridView Properties") => "Layout properties for this grid view.",
        ("StaggeredView", "StaggeredView Properties") => "Layout properties for this staggered view.",
        ("SwipeableStack", "SwipeableStack Properties") => "Layout properties for this swipeable stack.",
        ("Wrap", "Wrap Properties") => "Layout properties for this wrap.",
        ("Image", "Image") => "Image source and layout properties for this image.",
        ("CircleImage", "Image") => "Path and layout properties for this image.",
        ("VideoPlayer", "Video Player") => "Video source and layout properties for this video player.",
        ("Button", "Button Default Style") => "Style and dimension properties for this button.",
        ("Form", _) if title.starts_with("Form") => "Validation properties for this form.",
        ("SlidableActionWidget", _) => "Appearance properties for this Slidable Action Widget.",
        ("Draggable", "Child When Dragging") => "A component to display in the position of the draggable widget when it is being dragged.",
        ("Draggable", "Feedback") => "A component that appears and moves with the cursor while the item is being dragged. By default, this will show the same widget as the child.",
        _ => return None,
    })
}
/// « Unset » in red (03-column/67-conditional-on).
pub const UNSET_RED: Color32 = Color32::from_rgb(0xCB, 0x4D, 0x3B);

/// A section title's size; a row label's (« Conditional », « Opacity »).
pub const SECTION_TITLE: f32 = 13.0;
pub const ROW_LABEL: f32 = 13.0;
pub const SECTION_RULE: Color32 = Color32::from_rgb(0x21, 0x25, 0x2A);

/// What a number field keeps of its text, at each change: its longest start that is a number being typed (a `-`,
/// digits, one `.`, digits), as FlutterFlow's fields filter (typed one key at a time, `1e40` gives 140; pasted whole,
/// `1.2.3` gives 1.2).
pub fn number_text(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        let ok = c.is_ascii_digit() || (c == '.' && !out.contains('.')) || (c == '-' && out.is_empty());
        if !ok { break; }
        out.push(c);
    }
    out
}

pub fn font_weight_label(weight: u16) -> String {
    let name = match weight { 100 => "Thin", 200 => "Extra Light", 300 => "Light", 400 => "Normal", 500 => "Medium", 600 => "Semi Bold", 700 => "Bold", 800 => "Extra Bold", 900 => "Black", _ => "Normal" };
    format!("{weight} - {name}")
}

/// A Button's padding around it (spec "outer_padding", "start,top,end,bottom"); none while unset or unreadable.
pub fn outer_padding(p: &WidgetProps) -> [f32; 4] {
    let v: Vec<f32> = p.spec.get("outer_padding").map(|s| s.split(',').filter_map(|x| x.trim().parse().ok()).collect()).unwrap_or_default();
    if v.len() == 4 { [v[0], v[1], v[2], v[3]] } else { [0.0; 4] }
}

// ---------------------------------------------------------------- widget properties

/// A full text style (the list tiles' Title and Subtitle on round13/swlt): Theme Text Style, Font
/// Family, Font Weight | Styling, Font Size | Text Color, Line Height | Letter Spacing, Text Align,
/// Shadows and Text Overflow Replacement; empty values show the theme style's.
/// The variable keys of a list tile's Title / Subtitle look: font size, colour, line height, spacing.
pub use crate::widget::code::look_keys;

/// The variable keys of the four corners (top left, top right, bottom left, bottom right) and of
/// the all-corners value, as the Container's export reads them.
pub use crate::widget::RADIUS_KEYS;

pub mod animation;
pub mod app_bar;
pub mod form_validation;
pub mod icon_picker;
pub mod inspector;
pub mod inspector_export;
pub mod opacity;
pub mod page_panel;
pub mod widget_specs;
