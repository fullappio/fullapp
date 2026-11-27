//! TabBar and its Tab children in the widget registry (PLAN_MIGRATION.md, phase 4, family 5).
//!
//! A TabBar is TabBarCodeGen.internalGenerateCode (0x47ab14): a DefaultTabController holding a Column of the bar
//! (`Align(alignment: Alignment(x, 0), child: TabBar(…))`, or FlutterFlowButtonTabBar for the button styles: the
//! support file lib/core/widgets/full_button_tab_bar.dart that codegen::all_files adds) and an Expanded
//! TabBarView of its pages, the bar above or below them. The original keeps a TabController in the page model; this
//! export lets the DefaultTabController hold it (nothing in the page state). Its children alternate a Tab and its
//! page (tabChildren 0x47c144 keeps even positions, tabViewChildren 0x47c040 odd ones: model::tab_bar_parts); each
//! page is a PlaceholderWidget ("TabBar Page") holding the page's content, written in a KeepAliveWidgetWrapper with
//! Keep Tab State Alive (util.dart). New tabs and their pages come from the "Active Tab" selector
//! (`active_tab`, default_tab / default_tab_page); a tab deleted takes its page with it (FlowApp).
//!
//! The panel's sections (FFTabBarClass.internalPropertyEditors 0xe24c48) follow Value Key; the bar has no section of
//! the common title. A Tab is a child kind: its panel replaces the whole panel (`tab_panel`).

use super::panel::{Editor, PanelCtx, Row, Section};
use super::text::{ALIGNS, OVERFLOWS};
use super::{color_from, color_value, from, PropSpec, PropType, WidgetSpec};
use crate::app::{FlowApp, LUCIDE_ROTATE_CW, LUCIDE_SCAN, LUCIDE_SQUARE, MUTED, PANEL2, TEXT};
use crate::codegen::{color, edge, icon, style, Gen};
use crate::dart::Call;
use crate::model::{Action, ColorRef, Kind, Node, WidgetProps, TabBarStyle, TextAlignment, TextOverflowMode, Theme, Trigger, VarType};
use crate::right::{color_chip, color_field, dropdown, font_weight_label, lucide_text, number_box, optional_box, padding_editor, padding_editor_labeled, row, seg_bar, style_combo, sub_section, switch_line, toggle, value_box};
use egui::{vec2, Align2, Color32, FontId, RichText, Sense, Ui};
use serde_json::{json, Value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::TabBar,
    label: "TabBar",
    new: new_tab_bar_props,
    children: new_tab_bar_children,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &["options"],
    description: "Tabs above or below their pages: a DefaultTabController holding a Column of the bar (Flutter TabBar for the indicator style, «button_tab_bar» for the button and toggleButton styles) and an Expanded TabBarView. Its children alternate a Tab and its page: tab 1, page 1, tab 2, page 2…; each page is a PlaceholderWidget (\"TabBar Page\") whose one child is the page's content. Keep every tab followed by its page (a page alone or a tab in a page's place is an error). The number of tabs is the number of Tab children (DefaultTabController's length). A tab's On Tap actions run when it is tapped (onTap).",
    props: &PROPS,
    rules: super::no_rules,
    panel: &[],
    sections: &SECTIONS,
    build: Some(build),
    icon: super::WidgetIcon::new("material", '\u{e638}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_tab_bar_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // FFTabBarClass.defaultProto (0xeee874).
    *p.color_mut() = ColorRef::theme("Primary Text");
    *p.style_mut() = "Title Medium".into();
    // Exported in Expanded when added to a page (round19/code, round20/code/DataTable.dart).
    p.flex = 1;
}

fn new_tab_bar_children() -> Vec<crate::model::Node> {
    #[allow(unused_imports)]
    use crate::model::*;
    // FFTabBarClass.defaultProto (0xeee874): three tab / page pairs.
    (0..3).flat_map(|i| [super::tab_bar::default_tab(i), super::tab_bar::default_tab_page()]).collect()
}

pub static TAB: WidgetSpec = WidgetSpec {
    kind: Kind::Tab,
    label: "Tab",
    new: new_tab_props,
    children: Vec::new,
    dropped: |_| {},
    code: |_, _, _| super::Code::Line("const SizedBox(),".into()),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "One tab of a TabBar (only as its child, each followed by its page): Tab(text, icon, iconMargin), or with alignHorizontally a centred Row of the icon (in a Padding of iconMargin) and a text-only Tab. Its label's style and colours are the TabBar's.",
    props: &TAB_PROPS,
    rules: super::no_rules,
    panel: &[],
    sections: &TAB_SECTIONS,
    build: None,
    icon: super::WidgetIcon::new("material", '\u{e047}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_tab_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // FFTabClass.defaultProto (0xeee7bc).
    *p.text_mut() = "Example Tab".into();
    *p.icon_mut() = String::new();
}

/// The style as the agent writes it (stored `tab_bar.style`).
const STYLES: [(TabBarStyle, &str); 3] = [(TabBarStyle::Indicator, "indicator"), (TabBarStyle::Button, "button"), (TabBarStyle::ToggleButton, "toggleButton")];

fn align_value(a: TextAlignment) -> Value {
    json!(ALIGNS[a as usize])
}

fn align_from(name: &str, v: Value) -> Result<TextAlignment, String> {
    let s: String = from(name, v)?;
    Ok(match s.as_str() {
        "start" => TextAlignment::Start,
        "center" => TextAlignment::Center,
        "end" => TextAlignment::End,
        "justify" => TextAlignment::Justify,
        _ => return Err(format!("\"{name}\" is one of {}", ALIGNS.join(", "))),
    })
}

fn overflow_value(o: Option<TextOverflowMode>) -> Value {
    o.map(|m| json!(OVERFLOWS[m as usize])).unwrap_or(Value::Null)
}

fn overflow_from(name: &str, v: Value) -> Result<Option<TextOverflowMode>, String> {
    if v.is_null() {
        return Ok(None);
    }
    let s: String = from(name, v)?;
    Ok(Some(match s.as_str() {
        "clip" => TextOverflowMode::Clip,
        "ellipsis" => TextOverflowMode::Ellipsis,
        "fade" => TextOverflowMode::Fade,
        "visible" => TextOverflowMode::Visible,
        _ => return Err(format!("\"{name}\" is one of {} or null", OVERFLOWS.join(", "))),
    }))
}

/// A colour of the bar's settings (null: none).
macro_rules! bar_color {
    ($name:literal, $label:literal, $field:ident, $binding:expr, $help:literal) => {
        PropSpec { name: $name, label: $label, ty: PropType::Color, optional: true, help: $help, binding: $binding, fields: &[concat!("tab_bar.", stringify!($field))],
            get: |p| color_value(&p.tab_bar().$field), set: |p, v| { p.tab_bar_mut().$field = color_from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

/// A switch, a number, a text or a list of the bar's settings.
macro_rules! bar_value {
    ($name:literal, $label:literal, $ty:expr, $optional:literal, $field:ident, $binding:expr, $help:literal) => {
        PropSpec { name: $name, label: $label, ty: $ty, optional: $optional, help: $help, binding: $binding, fields: &[concat!("tab_bar.", stringify!($field))],
            get: |p| json!(p.tab_bar().$field), set: |p, v| { p.tab_bar_mut().$field = from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

/// A setting of the label style, kept in the fields a Text uses (`font_size/font_size_mut`, `button/button_mut.line_height`…: the accessors of `WidgetProps`).
macro_rules! label_value {
    ($name:literal, $label:literal, $ty:expr, $field:literal, $binding:expr, $help:literal, $top:ident / $top_mut:ident) => {
        PropSpec { name: $name, label: $label, ty: $ty, optional: false, help: $help, binding: $binding, fields: &[$field],
            get: |p| json!(p.$top()), set: |p, v| { *p.$top_mut() = from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
    ($name:literal, $label:literal, $ty:expr, $field:literal, $binding:expr, $help:literal, $top:ident / $top_mut:ident . $sub:ident) => {
        PropSpec { name: $name, label: $label, ty: $ty, optional: false, help: $help, binding: $binding, fields: &[$field],
            get: |p| json!(p.$top().$sub), set: |p, v| { p.$top_mut().$sub = from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

/// Text Align and Text Overflow Replacement of the two label styles: kept as in the original (decided 17/11).
const NOT_EXPORTED_AS_ORIGINAL: &str = "shown in the panel and saved, but not exported, as in the original (TabBarCodeGen writes only labelStyle / unselectedLabelStyle, and a TextStyle has no alignment or overflow): no effect on the tabs";

// Not `padding` / `elevation`: those stored fields are the widget's padding and a shadow.
static PROPS: [PropSpec; 44] = [
    PropSpec { name: "tabBarStyle", label: "Tab Bar Style", ty: PropType::Choice(&["indicator", "button", "toggleButton"]), optional: false,
        help: "indicator: Flutter's TabBar with an indicator line; button / toggleButton: «button_tab_bar» (useToggleButtonStyle for toggleButton)", binding: None,
        fields: &["tab_bar.style"],
        get: |p| json!(STYLES.iter().find(|(s, _)| *s == p.tab_bar().style).map_or("indicator", |(_, n)| *n)),
        set: |p, v| {
            let name: String = from("tabBarStyle", v)?;
            p.tab_bar_mut().style = STYLES.iter().find(|(_, n)| *n == name).map(|(s, _)| *s).ok_or("\"tabBarStyle\" is one of indicator, button, toggleButton")?;
            Ok(())
        }, ff: None, dart: None },
    // The selected label's colour and style are the widget's text fields (`color`, `style`…), as on a Text.
    PropSpec { name: "labelColor", label: "Selected Color", ty: PropType::Color, optional: true, help: "the selected tab's label colour", binding: Some("color"), fields: &["color"],
        get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("labelColor", v)?; Ok(()) }, ff: Some("tabBar.labelColorValue"), dart: Some("labelColor") },
    bar_color!("unselectedLabelColor", "Unselected Color", unselected_label_color, Some("unselected_color"), "the other tabs' label colour").with_ff("tabBar.unselectedLabelColorValue").with_dart("unselectedLabelColor"),
    bar_value!("labelPadding", "Label Padding", PropType::Object, true, label_padding, None, "[start, top, end, bottom] around each label; null leaves Flutter's default"),
    label_value!("labelThemeStyle", "Theme Text Style", PropType::Text, "style", None, "the selected label's theme text style: Title Medium, Body Large, Label Small…", style/style_mut),
    label_value!("labelFontFamily", "Font Family", PropType::Text, "button.font_family", None, "empty keeps the theme's family", button/button_mut.font_family),
    label_value!("labelFontWeight", "Font Weight", PropType::Integer, "button.font_weight", None, "100 to 900; 400 (or 0) keeps the theme style's weight", button/button_mut.font_weight),
    label_value!("labelBold", "Bold", PropType::Bool, "bold", None, "the same as labelFontWeight 600 (kept from imported projects)", bold/bold_mut),
    label_value!("labelFontSize", "Font Size", PropType::Number, "font_size", Some("font_size"), "0 keeps the theme style's size", font_size/font_size_mut),
    label_value!("labelLineHeight", "Line Height", PropType::Number, "button.line_height", Some("line_height"), "a multiple of the font size; 0 keeps the theme's", button/button_mut.line_height),
    label_value!("labelLetterSpacing", "Letter Spacing", PropType::Number, "button.letter_spacing", Some("letter_spacing"), "", button/button_mut.letter_spacing),
    PropSpec { name: "labelTextAlign", label: "Text Align", ty: PropType::Choice(ALIGNS), optional: false, help: NOT_EXPORTED_AS_ORIGINAL, binding: None, fields: &["text_align"],
        get: |p| align_value(p.text_align()), set: |p, v| { *p.text_align_mut() = align_from("labelTextAlign", v)?; Ok(()) }, ff: None, dart: None },
    label_value!("labelShadows", "Shadows", PropType::Object, "button.text_shadows", None, "a list of [x, y, blur]", button/button_mut.text_shadows),
    PropSpec { name: "labelOverflow", label: "Text Overflow Replacement", ty: PropType::Choice(OVERFLOWS), optional: true, help: NOT_EXPORTED_AS_ORIGINAL, binding: None,
        fields: &["text_overflow"], get: |p| overflow_value(p.text_overflow()), set: |p, v| { *p.text_overflow_mut() = overflow_from("labelOverflow", v)?; Ok(()) }, ff: None, dart: None },
    label_value!("labelItalic", "Italic", PropType::Bool, "italic", None, "no row in the panel; exported in labelStyle", italic/italic_mut),
    label_value!("labelUnderline", "Underline", PropType::Bool, "underline", None, "no row in the panel; exported in labelStyle", underline/underline_mut),
    label_value!("labelLineThrough", "Strikethrough", PropType::Bool, "button.strikethrough", None, "no row in the panel; exported in labelStyle", button/button_mut.strikethrough),
    bar_value!("customUnselectedLabelStyle", "Custom Unselected Label Style", PropType::Bool, false, custom_unselected_style, None, "the unselected labels have their own style (the unselectedLabel… props); off, they take the selected label's"),
    bar_value!("unselectedLabelThemeStyle", "Theme Text Style", PropType::Text, false, unselected_style, None, "the unselected labels' theme text style"),
    bar_value!("unselectedLabelFontFamily", "Font Family", PropType::Text, false, unselected_family, None, "empty keeps the theme's family"),
    bar_value!("unselectedLabelFontWeight", "Font Weight", PropType::Integer, false, unselected_weight, None, "100 to 900; 0 keeps the theme style's weight"),
    bar_value!("unselectedLabelFontSize", "Font Size", PropType::Number, false, unselected_size, Some("unselected_size"), "0 keeps the theme style's size"),
    bar_value!("unselectedLabelLineHeight", "Line Height", PropType::Number, false, unselected_line_height, Some("unselected_line_height"), "0 keeps the theme's"),
    bar_value!("unselectedLabelLetterSpacing", "Letter Spacing", PropType::Number, false, unselected_letter_spacing, Some("unselected_letter_spacing"), ""),
    PropSpec { name: "unselectedLabelTextAlign", label: "Text Align", ty: PropType::Choice(ALIGNS), optional: false, help: NOT_EXPORTED_AS_ORIGINAL, binding: None,
        fields: &["tab_bar.unselected_align"], get: |p| align_value(p.tab_bar().unselected_align),
        set: |p, v| { p.tab_bar_mut().unselected_align = align_from("unselectedLabelTextAlign", v)?; Ok(()) }, ff: None, dart: None },
    bar_value!("unselectedLabelShadows", "Shadows", PropType::Object, false, unselected_shadows, None, "a list of [x, y, blur]"),
    PropSpec { name: "unselectedLabelOverflow", label: "Text Overflow Replacement", ty: PropType::Choice(OVERFLOWS), optional: true, help: NOT_EXPORTED_AS_ORIGINAL, binding: None,
        fields: &["tab_bar.unselected_overflow"], get: |p| overflow_value(p.tab_bar().unselected_overflow),
        set: |p, v| { p.tab_bar_mut().unselected_overflow = overflow_from("unselectedLabelOverflow", v)?; Ok(()) }, ff: None, dart: None },
    bar_color!("indicatorColor", "Color", indicator_color, Some("indicator_color"), "the indicator's colour (indicator style)").with_ff("tabBar.indicatorColorValue").with_dart("indicatorColor"),
    bar_value!("indicatorWeight", "Weight", PropType::Number, false, indicator_weight, Some("indicator_weight"), "the indicator's thickness (indicator style); 0 leaves Flutter's 2.0").with_ff("tabBar.indicatorWeightValue").with_dart("indicatorWeight"),
    bar_color!("backgroundColor", "Fill Color", fill_color, None, "the selected tab's fill (button styles)").with_ff("tabBar.backgroundColorValue"),
    bar_color!("unselectedBackgroundColor", "Idle Fill Color", idle_fill_color, None, "the other tabs' fill (button styles)").with_ff("tabBar.unselectedBackgroundColorValue"),
    bar_color!("borderColor", "Border Color", border_color, None, "the selected tab's border (button styles)").with_ff("tabBar.borderColorValue"),
    bar_color!("unselectedBorderColor", "Idle Border Color", idle_border_color, None, "the other tabs' border (button styles; \"Div Border Color\" for toggleButton)").with_ff("tabBar.unselectedBorderColorValue"),
    bar_value!("borderWidth", "Border Width", PropType::Number, false, border_width, None, "the buttons' border width (button styles)").with_ff("tabBar.borderWidthValue"),
    bar_value!("borderRadius", "Border Radius", PropType::Number, false, border_radius, None, "the buttons' corner radius (button styles)").with_ff("tabBar.borderRadiusValue"),
    bar_value!("buttonElevation", "Elevation", PropType::Number, false, elevation, None, "«button_tab_bar»'s elevation (button styles; no row for toggleButton)").with_ff("tabBar.elevationValue"),
    bar_value!("buttonMargin", "Button Margin", PropType::Object, false, button_margin, None, "[start, top, end, bottom] around each button (button styles; no row for toggleButton)"),
    bar_value!("tabBarMargin", "Tab Bar Margin", PropType::Object, false, padding, None, "the bar's padding, [start, top, end, bottom]; written when not all 0"),
    bar_value!("initialIndex", "Initial Tab Index", PropType::Integer, false, initial_index, Some("initial_tab_index"), "the tab shown first (DefaultTabController's initialIndex), at most the last tab").with_ff("tabBar.initialIndexValue").with_dart("initialIndex"),
    PropSpec { name: "tabBarPosition", label: "Tab Bar Position", ty: PropType::Choice(&["top", "bottom"]), optional: false, help: "the bar above or below the pages", binding: None,
        fields: &["tab_bar.at_bottom"], get: |p| json!(if p.tab_bar().at_bottom { "bottom" } else { "top" }),
        set: |p, v| {
            let s: String = from("tabBarPosition", v)?;
            p.tab_bar_mut().at_bottom = match s.as_str() { "top" => false, "bottom" => true, _ => return Err("\"tabBarPosition\" is one of top, bottom".into()) };
            Ok(())
        }, ff: None, dart: None },
    bar_value!("isScrollable", "Tab Bar Scrollable", PropType::Bool, false, scrollable, None, "the tabs scroll horizontally instead of sharing the width").with_ff("tabBar.scrollableValue").with_dart("isScrollable"),
    bar_value!("tabBarAlignment", "Tab Bar Horizontal Alignment", PropType::Number, false, alignment, None, "-1 (start), 0 (centre) or 1 (end): the bar's Alignment(x, 0), and TabAlignment.start (-1) or center of a scrollable indicator bar; the panel shows it while isScrollable"),
    bar_value!("preventSwipe", "Prevent Swiping To Switch Tabs", PropType::Bool, false, prevent_swipe, Some("prevent_swipe"), "the pages don't swipe (NeverScrollableScrollPhysics)"),
    bar_value!("keepAlive", "Keep Tab State Alive", PropType::Bool, false, keep_alive, None, "each page keeps its state while another tab shows (KeepAliveWidgetWrapper)"),
];

static TAB_PROPS: [PropSpec; 6] = [
    PropSpec { name: "text", label: "Text", ty: PropType::Text, optional: false, help: "the tab's label; from a variable with the binding \"text\"", binding: Some("text"),
        fields: &["text"], get: |p| json!(p.text()), set: |p, v| { *p.text_mut() = from("text", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "icon", label: "Icon", ty: PropType::Text, optional: false, help: "a Material icon's name (\"home\"); empty for none", binding: None, fields: &["icon"],
        get: |p| json!(p.icon()), set: |p, v| { *p.icon_mut() = from("icon", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "iconSize", label: "Icon Size", ty: PropType::Number, optional: false, help: "the icon's size", binding: None, fields: &["icon_size"],
        get: |p| json!(p.icon_size()), set: |p, v| { *p.icon_size_mut() = from("iconSize", v)?; Ok(()) }, ff: None, dart: None },
    // Not `color`: the stored field `color` is a text's colour (here the icon's).
    PropSpec { name: "iconColor", label: "Icon Color", ty: PropType::Color, optional: true, help: "the icon's colour; null takes the label's", binding: None, fields: &["color"],
        get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("iconColor", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "alignHorizontally", label: "Align Horizontally", ty: PropType::Bool, optional: false, help: "the icon left of the label (a centred Row) instead of above it",
        binding: None, fields: &["icon_inline"], get: |p| json!(p.icon_inline()), set: |p, v| { *p.icon_inline_mut() = from("alignHorizontally", v)?; Ok(()) }, ff: Some("tab.horizontal"), dart: None },
    // Not `padding`: the stored `padding` is the margin around the icon here (Tab's iconMargin).
    PropSpec { name: "iconMargin", label: "Icon Margin", ty: PropType::Object, optional: false, help: "[start, top, end, bottom] around the icon; written when not all 0", binding: None,
        fields: &["padding"], get: |p| json!(p.padding), set: |p, v| { p.padding = from("iconMargin", v)?; Ok(()) }, ff: None, dart: None },
];

/// The sections after Value Key (round13/tabbar, right/strips/tabbar): Label, Tab and General Properties.
/// Drawn at the original's pixels by crate::layout_props (widgets/flutterflow/12-tabbar).
static SECTIONS: [Section; 3] = [
    Section::Titled("Label Properties", "label padding selected unselected color style", &[Row::Editor(Editor::Custom(crate::layout_props::tab_label_properties))]),
    Section::Titled("Tab Properties", "tab bar style indicator button toggle fill border radius elevation margin", &[Row::Editor(Editor::Custom(crate::layout_props::tab_properties))]),
    Section::Titled("General Properties", "initial index position scrollable alignment margin swiping keep alive", &[Row::Editor(Editor::Custom(crate::layout_props::tab_general_properties))]),
];

/// FFTabClass.internalPropertyEditors (0xe23714): its label, and the icon with its size, colour, alignment and margin.
static TAB_SECTIONS: [Section; 2] = [
    Section::Titled("Label", "label text style", &[Row::Editor(Editor::Custom(tab_label))]),
    Section::Titled("Icon", "icon size color align horizontally margin", &[Row::Editor(Editor::Custom(tab_icon))]),
];

/// The "Active Tab" selector (ActiveTabProperty 0x1fe9394): which tab the editor shows,
/// and "+ Add Tab" (a default tab and page, 0x1fe9b3c).
pub fn active_tab(app: &mut FlowApp, ui: &mut Ui) {
    let Some(n) = app.selected_node() else { return };
    let labels: Vec<String> = crate::model::tab_bar_parts(n).0.iter().map(|t| t.props.text().clone()).collect();
    let mut active = n.props.tab_bar().active.min(labels.len().saturating_sub(1));
    let mut add = false;
    // At the original's pixels (widgets/flutterflow/12-tabbar/01, 17): a searchable list, « + Add Tab » last.
    if let Some(i) = crate::layout_props::active_tab(ui, &labels, active) {
        if i == labels.len() { add = true; } else { active = i; }
    }
    if let Some(n) = app.selected_node_mut().as_deref_mut() {
        if add {
            let count = crate::model::tab_bar_parts(n).0.len();
            n.children.push(default_tab(count));
            n.children.push(default_tab_page());
            active = count;
        }
        n.props.tab_bar_mut().active = active;
    }
}

/// round13/tabbar: Label Padding (always shown), Selected | Unselected Color, the "Label Style" and "Unselected Label
/// Style" blocks (no Styling or Text Color: the colours are above).
fn label_properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    // "Label\nPadding" beside its mode switch (right/strips/tabbar).
    let mut pad = p.tab_bar().label_padding.unwrap_or([0.0; 4]);
    padding_editor_labeled(ui, Some("Label\nPadding"), &mut pad, &[]);
    if pad != p.tab_bar().label_padding.unwrap_or([0.0; 4]) { p.tab_bar_mut().label_padding = Some(pad); }
    // Selected | Unselected Color with ⚙ (right/strips/tabbar).
    // Edited as copies (two of the kind's values at once), written back when changed.
    let (mut selected, mut unselected) = (p.color().clone(), p.tab_bar().unselected_label_color.clone());
    ui.columns(2, |cols| {
        crate::bindings::row_keyed(&mut cols[0], "Selected Color", id, "color", VarType::Color, bindings, choices, |ui| color_chip(ui, ("tb-sel", id), &mut selected, theme, ColorRef::None));
        crate::bindings::row_keyed(&mut cols[1], "Unselected Color", id, "unselected_color", VarType::Color, bindings, choices, |ui| color_chip(ui, ("tb-unsel", id), &mut unselected, theme, ColorRef::None));
    });
    if selected != *p.color() { *p.color_mut() = selected; }
    if unselected != p.tab_bar().unselected_label_color { p.tab_bar_mut().unselected_label_color = unselected; }
    // "Label Style ⌄" and "Unselected Label Style ⌄" fold; Font Size, Line Height and
    // Letter Spacing carry ⚙ (right/strips/tabbar).
    if sub_section(ui, "", "Label Style") {
        // Edited as copies (several of the kind's values at once), written back when changed.
        let (mut style, mut font_size, mut align, mut overflow, mut b) = (p.style().clone(), p.font_size(), p.text_align(), p.text_overflow(), p.button().clone());
        let mut weight = if p.bold() { 600 } else if b.font_weight == 400 { theme_weight(theme, &style) } else { b.font_weight };
        let before = weight;
        label_style(ui, ("tb-label", id), theme, &mut style, &mut b.font_family, &mut weight, &mut font_size,
            &mut b.line_height, &mut b.letter_spacing, &mut align, &mut b.text_shadows, &mut overflow,
            Some((id, &mut *bindings, choices, ["font_size", "line_height", "letter_spacing"])));
        if weight != before { *p.bold_mut() = false; b.font_weight = weight; }
        if style != *p.style() { *p.style_mut() = style; }
        if font_size != p.font_size() { *p.font_size_mut() = font_size; }
        if align != p.text_align() { *p.text_align_mut() = align; }
        if overflow != p.text_overflow() { *p.text_overflow_mut() = overflow; }
        if b != *p.button() { *p.button_mut() = b; }
    }
    switch_line(ui, "Custom Unselected Label Style", false, &mut p.tab_bar_mut().custom_unselected_style);
    if p.tab_bar().custom_unselected_style && sub_section(ui, "", "Unselected Label Style") {
        let t = p.tab_bar_mut();
        let mut weight = if t.unselected_weight == 0 { theme_weight(theme, &t.unselected_style) } else { t.unselected_weight };
        let before = weight;
        label_style(ui, ("tb-unlabel", id), theme, &mut t.unselected_style, &mut t.unselected_family, &mut weight, &mut t.unselected_size,
            &mut t.unselected_line_height, &mut t.unselected_letter_spacing, &mut t.unselected_align, &mut t.unselected_shadows, &mut t.unselected_overflow,
            Some((id, &mut *bindings, choices, ["unselected_size", "unselected_line_height", "unselected_letter_spacing"])));
        if weight != before { t.unselected_weight = weight; }
    }
}

/// Tab Bar Style, then the indicator's Color ⚙ | Weight ⚙, or the buttons' colours, border, Elevation and Button
/// Margin (neither for the toggle buttons, whose idle border is "Div Border Color").
fn tab_properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let t = ctx.props.tab_bar_mut();
    ui.label(RichText::new("Tab Bar Style").color(MUTED).size(12.5))
        .on_hover_text("Appearance properties for the tabs that tells the user which tab is selected/unselected.");
    dropdown(ui, t.style.label(), |ui| {
        for style in TabBarStyle::ALL {
            if ui.selectable_label(t.style == style, style.label()).clicked() { t.style = style; ui.close(); }
        }
    });
    if t.style == TabBarStyle::Indicator {
        ui.columns(2, |cols| {
            // ⚙ on both (right/strips/tabbar).
            crate::bindings::row_keyed(&mut cols[0], "Color", id, "indicator_color", VarType::Color, bindings, choices, |ui| color_chip(ui, ("tb-ind", id), &mut t.indicator_color, theme, ColorRef::None));
            crate::bindings::row_keyed(&mut cols[1], "Weight", id, "indicator_weight", VarType::Double, bindings, choices, |ui| {
                let mut weight = (t.indicator_weight > 0.0).then_some(t.indicator_weight);
                optional_box(ui, ("tb-weight", id), &mut weight);
                t.indicator_weight = weight.unwrap_or(0.0);
            });
        });
    } else {
        let toggle_style = t.style == TabBarStyle::ToggleButton;
        row(ui, "Fill Color", |ui| color_field(ui, ("tb-fill", id), &mut t.fill_color, theme, false));
        row(ui, "Idle Fill Color", |ui| color_field(ui, ("tb-ifill", id), &mut t.idle_fill_color, theme, false));
        row(ui, "Border Color", |ui| color_field(ui, ("tb-border", id), &mut t.border_color, theme, false));
        row(ui, if toggle_style { "Div Border Color" } else { "Idle Border Color" }, |ui| color_field(ui, ("tb-iborder", id), &mut t.idle_border_color, theme, false));
        row(ui, "Border Width", |ui| { ui.add(egui::DragValue::new(&mut t.border_width).range(0.0..=20.0)); });
        row(ui, "Border Radius", |ui| { ui.add(egui::DragValue::new(&mut t.border_radius).range(0.0..=100.0)); });
        if !toggle_style {
            row(ui, "Elevation", |ui| { ui.add(egui::DragValue::new(&mut t.elevation).range(0.0..=24.0)); });
            ui.label(RichText::new("Button Margin").color(MUTED).size(12.0));
            padding_editor(ui, &mut t.button_margin, &[]);
        }
    }
}

/// Initial Tab Index ⚙ (half width), Tab Bar Position, Tab Bar Scrollable and, while scrollable, its Horizontal
/// Alignment, Tab Bar Margin, Prevent Swiping ⚙ and Keep Tab State Alive.
fn general_properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, choices) = (ctx.id, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let t = ctx.props.tab_bar_mut();
    ui.allocate_ui(vec2(ui.available_width() / 2.0, 52.0), |ui| {
        crate::bindings::row_keyed(ui, "Initial Tab Index", id, "initial_tab_index", VarType::Integer, bindings, choices, |ui| {
            let mut index = (t.initial_index > 0).then_some(t.initial_index as f32);
            optional_box(ui, ("tb-index", id), &mut index);
            t.initial_index = index.map(|v| v.round().max(0.0) as u32).unwrap_or(0);
        });
    });
    ui.label(RichText::new("Tab Bar Position").color(MUTED).size(12.5));
    dropdown(ui, if t.at_bottom { "Bottom" } else { "Top" }, |ui| {
        for (bottom, label) in [(false, "Top"), (true, "Bottom")] {
            if ui.selectable_label(t.at_bottom == bottom, label).clicked() { t.at_bottom = bottom; ui.close(); }
        }
    });
    switch_line(ui, "Tab Bar Scrollable", false, &mut t.scrollable);
    // Only a scrollable bar is aligned (TabAlignment.start / center); hidden otherwise, as on
    // the capture where Tab Bar Scrollable is off.
    if t.scrollable {
        row(ui, "Tab Bar Horizontal Alignment", |ui| {
            for (x, label) in [(-1.0, "⇤"), (0.0, "↔"), (1.0, "⇥")] {
                ui.selectable_value(&mut t.alignment, x, label);
            }
        });
    }
    uniform_margin(ui, ("tb-margin", id), "Tab Bar\nMargin", &mut t.padding);
    crate::bindings::row_inline(ui, "Prevent Swiping To Switch Tabs", id, "prevent_swipe", VarType::Boolean, bindings, choices, |ui| { toggle(ui, &mut t.prevent_swipe).on_hover_text("Whether to prevent switching tabs by swiping left or right on the content in the tab view."); });
    switch_line(ui, "Keep Tab State Alive", false, &mut t.keep_alive).on_hover_text("Whether to keep each tab's state alive when switching tabs instead of (possibly) re-generating the widget every time. This can be useful, for example, if there is an API call or Firestore Query in any of the tabs.");
}

/// A theme text style's weight as the captures show it (Title Medium "600 - Semi Bold",
/// Label Medium "400 - Normal").
fn theme_weight(theme: &Theme, style: &str) -> u16 {
    if theme.styles.iter().any(|s| s.name == style && s.bold) { 600 } else { 400 }
}

/// A variable on a row of the label style: the widget's id, its variables, the choices and the rows' keys.
type Bound<'a> = Option<(u64, &'a mut crate::bindings::Bindings, &'a [crate::bindings::Choice], [&'static str; 3])>;

/// The Tab Bar's label style block (round13/tabbar): Theme Text Style, Font Family, Font Weight
/// (full width), Font Size (empty shows the theme size), Line Height | Letter Spacing, Text Align,
/// Shadows and Text Overflow Replacement.
#[allow(clippy::too_many_arguments)]
fn label_style(ui: &mut Ui, salt: (&str, u64), theme: &Theme, style: &mut String, family: &mut String, weight: &mut u16, size: &mut f32,
    line: &mut f32, spacing: &mut f32, align: &mut TextAlignment, shadows: &mut Vec<[f32; 3]>, overflow: &mut Option<TextOverflowMode>,
    mut bound: Bound) {
    ui.label(RichText::new("Theme Text Style").color(MUTED).size(12.5));
    style_combo(ui, (salt, "style"), style, theme);
    ui.label(RichText::new("Font Family").color(MUTED).size(12.5));
    let shown = if family.is_empty() { "Primary Family".to_string() } else { family.clone() };
    dropdown(ui, &shown, |ui| {
        if ui.selectable_label(family.is_empty(), "Primary Family").clicked() { family.clear(); ui.close(); }
        for name in crate::left::FONTS { if ui.selectable_label(family == name, *name).clicked() { *family = name.to_string(); ui.close(); } }
    });
    ui.label(RichText::new("Font Weight").color(MUTED).size(12.5));
    dropdown(ui, &font_weight_label(*weight), |ui| {
        for w in [100u16, 200, 300, 400, 500, 600, 700, 800, 900] { if ui.selectable_value(weight, w, font_weight_label(w)).clicked() { ui.close(); } }
    });
    let theme_size = theme.styles.iter().find(|s| s.name == *style).map(|s| s.size).unwrap_or(14.0);
    // Each with ⚙ when the widget's variables are given (bound: id, bindings, choices, keys).
    let row = |ui: &mut Ui, label: &str, i: usize, bound: &mut Bound, add: &mut dyn FnMut(&mut Ui)| {
        match bound.as_mut() {
            Some((id, bindings, choices, keys)) => crate::bindings::row_keyed(ui, label, *id, keys[i], VarType::Double, bindings, choices, |ui| add(ui)),
            None => { ui.label(RichText::new(label).color(MUTED).size(12.5)); add(ui); }
        }
    };
    ui.columns(2, |cols| {
        let mut shown = if *size > 0.0 { *size } else { theme_size };
        row(&mut cols[0], "Font Size", 0, &mut bound, &mut |ui| { if value_box(ui, (salt, "size"), &mut shown) { *size = shown; } });
    });
    ui.columns(2, |cols| {
        row(&mut cols[0], "Line Height", 1, &mut bound, &mut |ui| { number_box(ui, (salt, "line"), line); });
        row(&mut cols[1], "Letter Spacing", 2, &mut bound, &mut |ui| { number_box(ui, (salt, "spacing"), spacing); });
    });
    ui.label(RichText::new("Text Align").color(MUTED).size(12.5));
    ui.allocate_ui(vec2(132.0, 32.0), |ui| {
        let aligns = [(TextAlignment::Start, '\u{e185}', "Left"), (TextAlignment::Center, '\u{e182}', "Center"), (TextAlignment::End, '\u{e183}', "Right"), (TextAlignment::Justify, '\u{e184}', "Justify")];
        let options: Vec<(char, &str)> = aligns.iter().map(|(_, g, t)| (*g, *t)).collect();
        let at = aligns.iter().position(|(a, _, _)| *a == *align).unwrap_or(0);
        if let Some(i) = seg_bar(ui, (salt, "align"), &options, at) { *align = aligns[i].0; }
    });
    ui.label(RichText::new("Shadows").font(FontId::new(13.0, crate::render::bold_family())).color(TEXT));
    let mut remove = None;
    for (i, shadow) in shadows.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            for (j, label) in ["x", "y", "blur"].iter().enumerate() {
                ui.label(RichText::new(*label).color(MUTED).size(11.0));
                ui.add(egui::DragValue::new(&mut shadow[j]).range(if j == 2 { 0.0..=100.0 } else { -50.0..=50.0 }));
            }
            if ui.small_button("×").clicked() { remove = Some(i); }
        });
    }
    if let Some(i) = remove { shadows.remove(i); }
    if crate::settings_ui::add_animated(ui, "Add Shadow", true).clicked() { shadows.push([2.0, 2.0, 4.0]); }
    ui.label(RichText::new("Text Overflow Replacement").color(MUTED).size(12.5));
    let shown = overflow.map(|m| m.label()).unwrap_or("Unspecified");
    dropdown(ui, shown, |ui| {
        if ui.selectable_label(overflow.is_none(), "Unspecified").clicked() { *overflow = None; ui.close(); }
        for mode in TextOverflowMode::ALL { if ui.selectable_label(*overflow == Some(mode), mode.label()).clicked() { *overflow = Some(mode); ui.close(); } }
    });
}

/// A margin edited as the captures' Tab Bar Margin: label on the left with the each side / all
/// sides switch, the token hexagon and reset; all sides shows a slider and its value.
fn uniform_margin(ui: &mut Ui, salt: (&str, u64), label: &str, p: &mut [f32; 4]) {
    let lucide = |size: f32| FontId::new(size, egui::FontFamily::Name("lucide-light".into()));
    let mode_id = ui.make_persistent_id((salt, "mode"));
    let mut each = ui.data(|d| d.get_temp::<bool>(mode_id)).unwrap_or(p.iter().any(|v| *v != p[0]));
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(vec2(56.0, 34.0), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.set_width(56.0);
            ui.add(egui::Label::new(RichText::new(label).color(MUTED).size(12.5)).wrap());
        });
        egui::Frame::new().fill(PANEL2).corner_radius(7).inner_margin(egui::Margin::same(2)).show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for (glyph, tip, value) in [(LUCIDE_SCAN, "Independent Padding", true), (LUCIDE_SQUARE, "Uniform Padding", false)] {
                let on = each == value;
                let (r, resp) = ui.allocate_exact_size(vec2(36.0, 24.0), Sense::click());
                if on { ui.painter().rect_filled(r, 5, Color32::from_rgb(0x14, 0x15, 0x18)); }
                ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), lucide(13.0), if on { TEXT } else { MUTED });
                if resp.on_hover_text(tip).clicked() { each = value; }
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(egui::Button::new(lucide_text(LUCIDE_ROTATE_CW, 13.0).color(MUTED)).frame(false)).on_hover_text("Reset").clicked() { *p = [0.0; 4]; }
            ui.add(egui::Button::new(lucide_text('\u{e0f3}', 13.0).color(MUTED)).frame(false)).on_hover_text("Spacing tokens");
        });
    });
    ui.data_mut(|d| d.insert_temp(mode_id, each));
    if each {
        padding_editor(ui, p, &[]);
    } else {
        ui.horizontal(|ui| {
            let mut all = p[0];
            ui.spacing_mut().slider_width = (ui.available_width() - 110.0).max(60.0);
            if ui.add(egui::Slider::new(&mut all, 0.0..=100.0).show_value(false)).changed() { *p = [all.round(); 4]; }
            let mut v = p[0];
            if value_box(ui, (salt, "all"), &mut v) { *p = [v; 4]; }
        });
    }
}

/// The tab's Text ⚙ (its variable on "text", which the export writes), then "Edit Label Style", which selects its
/// TabBar (`PanelCtx::select_parent`).
fn tab_label(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    crate::bindings::row_keyed(ui, "Text", ctx.id, "text", VarType::String, ctx.bindings, ctx.choices, |ui| { ui.text_edit_singleline(p.text_mut()); });
    if ui.button("Edit Label Style").on_hover_text("You can edit the label style from the TabBar properties. Click here to do so.").clicked() {
        ctx.select_parent = true;
    }
}

/// The icon's checkbox and picker, then its size, colour, Align Horizontally and margin while there is one.
fn tab_icon(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, theme) = (ctx.id, ctx.theme);
    let p = &mut *ctx.props;
    ui.label(RichText::new("Tab icon type, size, and color.").color(MUTED).size(12.0));
    row(ui, "Icon", |ui| {
        let mut has = !p.icon().is_empty();
        if ui.checkbox(&mut has, "").changed() {
            *p.icon_mut() = if has { "add".into() } else { String::new() };
        }
        if has {
            crate::left::icon_combo(ui, &format!("tab-icon{id}"), p.icon_mut());
        }
    });
    if !p.icon().is_empty() {
        row(ui, "Icon Size", |ui| { ui.add(egui::DragValue::new(p.icon_size_mut()).range(4.0..=96.0)); });
        row(ui, "Icon Color", |ui| color_field(ui, ("tab-icon-color", id), p.color_mut(), theme, true));
        row(ui, "Align Horizontally", |ui| { toggle(ui, p.icon_inline_mut()).on_hover_text("By default the icon is rendered above the label. Check this button to align it to the left instead."); });
        ui.label(RichText::new("Icon Margin").color(MUTED).size(12.0));
        padding_editor(ui, &mut p.padding, &[]);
    }
}

/// The whole properties panel of a tab: the registry's sections; "Edit Label Style" then selects its TabBar.
pub fn tab_panel(app: &mut FlowApp, ui: &mut Ui) {
    let parent = app.selected.and_then(|id| app.root().and_then(|r| r.parent_of(id))).map(|(p, _)| p);
    let theme = app.project.theme.clone();
    let q = app.prop_query.clone();
    // The variables Text's ⚙ offers, as in a widget's own panel (right::widget_props).
    let mut choices = crate::inspector::scoped_choices(app);
    if app.page().is_none() {
        crate::variable_sources::extend_widget_choices(app.root(), &mut choices);
    }
    let Some(mut n_part) = app.selected_node_mut() else { return };
    let n = &mut *n_part;
    let mut bindings = n.props.bindings.clone();
    let mut ctx = PanelCtx { kind: Kind::Tab, id: n.id, props: &mut n.props, theme: &theme, bindings: &mut bindings, choices: &choices, assets: &[], custom_icons: &[],
        spacing_tokens: &[], fields: &mut n.inspector.widget_fields, children: &n.children, media_directory: std::path::Path::new(""), imported: None, undone: false,
        testing_key: &mut n.inspector.testing_key, query: &q, components: &[], paginated: false, index_host: None, name: "", columns: None, select_parent: false, vars: &[],
        custom_code: &[], component_definitions: &[], component_arguments: &mut n.inspector.component_arguments, open_custom: None, open_flow: None, flows: &[] };
    super::panel::draw(ui, TAB.panel, &mut ctx);
    super::panel::draw_sections(ui, &q, TAB.sections, &mut ctx);
    let select_parent = ctx.select_parent;
    if n.props.bindings != bindings {
        n.props.bindings = bindings;
    }
    drop(n_part);
    if select_parent {
        app.selected = parent;
    }
}

/// TabBarCodeGen.projectErrorsInternal (0x4e4544): no tab at all, or a child that isn't a Tab where a tab goes or a
/// page where a page goes. `project_issues` checks it at its place (after the action inputs, before the focus border),
/// so it stays there rather than in the kind's rules.
pub fn issues(n: &Node) -> Vec<(u8, String)> {
    let mut v = vec![];
    if n.kind != Kind::TabBar {
        return v;
    }
    let (tabs, pages) = crate::model::tab_bar_parts(n);
    if n.children.is_empty() {
        v.push((2, "TabBar has no tabs".into()));
    } else if tabs.iter().any(|t| t.kind != Kind::Tab) || pages.iter().any(|p| p.kind != Kind::PlaceholderWidget) {
        v.push((2, "TabBar is improperly configured. You may need to delete and rebuild it.".into()));
    }
    v
}

/// The support file's import, which a page or component with a bar in the button styles needs
/// (TabBarCodeGen.requiredImportsInternal 0x40a5cc).
pub const BUTTON_TAB_BAR_IMPORT: &str = "/«support_dir»/«button_tab_bar_file»";

/// Whether a tree holds a TabBar drawn as buttons, which needs full_button_tab_bar.dart.
pub fn uses_button_tab_bar(root: &Node) -> bool {
    root.any(&|n| n.kind == Kind::TabBar && n.props.tab_bar().style != TabBarStyle::Indicator)
}

/// `DefaultTabController(length, initialIndex, child: Column(children: [bar, Expanded(child: TabBarView(…))]))` for a
/// call written at `ind`, the bar after the pages when it is at the bottom. Initial Tab Index is at most the last tab
/// (its variable too, toInt().clamp(…)); Prevent Swiping writes NeverScrollableScrollPhysics (`(v) ? … : null` from a variable);
/// a missing page is `Container()`; with Keep Tab State Alive each page is built by a KeepAliveWidgetWrapper
/// (shouldWrapInKeepAliveWidget 0x18d9e8, wrapInKeepAliveWidget 0x18d980).
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let t = p.tab_bar();
    let (tabs, pages) = crate::model::tab_bar_parts(n);
    let initial = match crate::bindings::dart_value(g.project, p, "initial_tab_index") {
        Some(v) => format!("({v}).toInt().clamp(0, {})", tabs.len().saturating_sub(1)),
        None => (t.initial_index as usize).min(tabs.len().saturating_sub(1)).to_string(),
    };
    // The Column's children are written at ind + 3, the TabBarView's arguments at ind + 5.
    let top = (!t.at_bottom).then(|| bar(g, n, ind + 3));
    let physics = match crate::bindings::dart_value(g.project, p, "prevent_swipe") {
        Some(v) => Some(format!("({v}) ? const NeverScrollableScrollPhysics() : null")),
        None => t.prevent_swipe.then(|| "const NeverScrollableScrollPhysics()".to_string()),
    };
    let views = g.block(ind + 5, |g, at| {
        g.line(at, "children: [");
        for i in 0..tabs.len() {
            let page_ind = if t.keep_alive {
                g.line(at + 1, "KeepAliveWidgetWrapper(");
                g.line(at + 2, "builder: (context) =>");
                at + 3
            } else {
                at + 1
            };
            match pages.get(i) {
                Some(page) => g.node(page, page_ind),
                None => g.line(page_ind, "Container(),"),
            }
            if t.keep_alive {
                g.line(at + 1, "),");
            }
        }
        g.line(at, "],");
    });
    let mut view = Call::new("TabBarView");
    if let Some(physics) = physics {
        view = view.arg("physics", physics);
    }
    let expanded = Call::new("Expanded").arg_call("child", view.arg_block(views));
    let bottom = t.at_bottom.then(|| bar(g, n, ind + 3));
    let children: Vec<Call> = top.into_iter().chain([expanded]).chain(bottom).collect();
    Call::new("DefaultTabController")
        .arg("length", tabs.len().to_string())
        .arg("initialIndex", initial)
        // A TabBar the Tab Bar action moves: its Column's key, under the DefaultTabController (crate::action_exports).
        .arg_call("child", Call::new("Column").arg_if(crate::action_exports::targets(g.project, &["tab_bar"]).contains(&n.id), "key", || format!("{tab_key}('{}')", n.id, tab_key = g.names.tab_key)).arg_list("children", children))
}

/// The bar for a call written at `ind`: `Align(alignment: Alignment(x, 0), child: TabBar(…))`, or a
/// FlutterFlowButtonTabBar for the button styles (0x47ab14): the label colours (⚙), Label Padding, both label styles
/// (the colours left to labelColor / unselectedLabelColor), the indicator or the buttons' settings, the Tab Bar Margin
/// when set, the tabs, then onTap with one closure per tab (its On Tap actions), even when they're empty.
fn bar(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let t = p.tab_bar();
    let (tabs, _) = crate::model::tab_bar_parts(n);
    let button = t.style != TabBarStyle::Indicator;
    let mut c = Call::new(if button { g.names.button_tab_bar } else { "TabBar" })
        .arg_if(button, "useToggleButtonStyle", || (t.style == TabBarStyle::ToggleButton).to_string())
        // round18/tabbar-code.dart, round19/code/TabBar-button.dart: isScrollable only when on.
        .arg_if(t.scrollable, "isScrollable", || "true".into())
        .arg_if(t.scrollable && !button, "tabAlignment", || format!("TabAlignment.{}", if t.alignment <= -1.0 { "start" } else { "center" }))
        .arg("labelColor", g.bound_color(p, "color", p.color()))
        .arg("unselectedLabelColor", g.bound_color(p, "unselected_color", &t.unselected_label_color));
    if let Some(pad) = &t.label_padding {
        c = c.arg("labelPadding", edge(pad));
    }
    // The colours come from labelColor / unselectedLabelColor; the styles keep their overrides.
    let mut label = p.clone();
    *label.color_mut() = ColorRef::None;
    label.bindings.remove("color");
    let label_style = g.text_style_code(&label, p.style());
    c = c.arg("labelStyle", label_style.clone());
    let unselected = if t.custom_unselected_style { unselected_style(g, p) } else { label_style };
    c = c.arg("unselectedLabelStyle", unselected);
    if button {
        c = c
            .arg("backgroundColor", color(&t.fill_color))
            .arg("unselectedBackgroundColor", color(&t.idle_fill_color))
            .arg("borderColor", color(&t.border_color))
            .arg("unselectedBorderColor", color(&t.idle_border_color))
            .arg("borderWidth", format!("{:.1}", t.border_width))
            .arg("borderRadius", format!("{:.1}", t.border_radius))
            .arg("elevation", format!("{:.1}", t.elevation))
            .arg("buttonMargin", edge(&t.button_margin));
    } else {
        c = c.arg("indicatorColor", g.bound_color(p, "indicator_color", &t.indicator_color));
        if let Some(w) = crate::bindings::dart_value(g.project, p, "indicator_weight") {
            c = c.arg("indicatorWeight", format!("({w}).toDouble()"));
        } else if t.indicator_weight > 0.0 {
            c = c.arg("indicatorWeight", format!("{:.1}", t.indicator_weight));
        }
    }
    // The Tab Bar margin, only when set (round18/tabbar-code.dart writes none at 0).
    c = c.arg_if(t.padding != [0.0; 4], "padding", || edge(&t.padding));
    c = c.arg_list("tabs", tabs.iter().map(|tab| tab_code(g, tab)).collect());
    let actions: Vec<Vec<Action>> = tabs.iter().map(|tab| tab.flows.iter().filter(|f| f.trigger == Trigger::OnTap).flat_map(|f| f.actions.clone()).collect()).collect();
    // The TabBar's arguments are written at ind + 2.
    let on_tap = g.block(ind + 2, |g, at| {
        g.line(at, "onTap: (i) async {");
        g.line(at + 1, "[");
        for list in &actions {
            g.line(at + 2, "() async {");
            g.actions(at + 3, list);
            g.line(at + 2, "},");
        }
        g.line(at + 1, "][i]();");
        // The Tab Bar's own On Tab Change (an import's), after the tab's.
        if let Some(flow) = n.flows.iter().find(|f| f.trigger == Trigger::OnChanged && !f.actions.is_empty()) { g.actions(at + 1, &flow.actions); }
        g.line(at, "},");
    });
    Call::new("Align").arg("alignment", format!("Alignment({:.1}, 0)", t.alignment)).arg_call("child", c.arg_block(on_tap))
}

/// The custom Unselected Label Style: its theme style with what it changes (family, weight, size, letter spacing, line
/// height, each of the last three possibly a variable, and shadows).
fn unselected_style(g: &Gen, p: &WidgetProps) -> String {
    let t = p.tab_bar();
    let mut extra = String::new();
    if !t.unselected_family.is_empty() { extra.push_str(&format!("fontFamily: '{}', ", t.unselected_family.replace('\'', ""))); }
    if t.unselected_weight != 0 { extra.push_str(&format!("fontWeight: FontWeight.w{}, ", t.unselected_weight)); }
    // Each possibly a variable (⚙: right/strips/tabbar).
    if t.unselected_size > 0.0 || p.bindings.contains_key("unselected_size") { extra.push_str(&format!("fontSize: {:.1}, ", g.number(p, "unselected_size", t.unselected_size))); }
    if t.unselected_letter_spacing != 0.0 || p.bindings.contains_key("unselected_letter_spacing") { extra.push_str(&format!("letterSpacing: {}, ", g.number(p, "unselected_letter_spacing", crate::codegen::dart_f32(t.unselected_letter_spacing)))); }
    if t.unselected_line_height > 0.0 || p.bindings.contains_key("unselected_line_height") { extra.push_str(&format!("lineHeight: {:.2}, ", g.number(p, "unselected_line_height", t.unselected_line_height))); }
    if !t.unselected_shadows.is_empty() {
        let shadows: Vec<String> = t.unselected_shadows.iter().map(|s| format!("Shadow(color: Color(0x40000000), offset: Offset({:.1}, {:.1}), blurRadius: {:.1})", s[0], s[1], s[2])).collect();
        extra.push_str(&format!("shadows: [{}], ", shadows.join(", ")));
    }
    if extra.is_empty() { style(&t.unselected_style) } else { format!("{}.override({})", style(&t.unselected_style), extra.trim_end_matches(", ")) }
}

/// TabCodeGen.internalGenerateCode (0x47a544): `Tab(text, icon, iconMargin)`, or with "Align Horizontally" a centred
/// Row of the icon (in Padding when it has a margin) and a text-only Tab, each on one line.
fn tab_code(g: &Gen, tab: &Node) -> Call {
    let p = &tab.props;
    let text = g.bound_text(p, "text", p.text());
    let icon = (!p.icon().is_empty()).then(|| {
        Call::new("Icon").inline(icon(p.icon())).arg_if(*p.color() != ColorRef::None, "color", || color(p.color())).arg("size", format!("{:.1}", p.icon_size())).one_line()
    });
    let margin = (p.padding != [0.0; 4]).then(|| edge(&p.padding));
    match icon {
        Some(icon) if p.icon_inline() => {
            let icon = match margin {
                Some(m) => Call::new("Padding").arg("padding", m).arg_call("child", icon).one_line(),
                None => icon,
            };
            Call::new("Row")
                .arg("mainAxisAlignment", "MainAxisAlignment.center")
                .arg_list("children", vec![icon, Call::new("Tab").arg("text", text).one_line().trailing_comma()])
        }
        icon => {
            let mut c = Call::new("Tab").arg("text", text);
            if let Some(icon) = icon {
                c = c.arg_call("icon", icon);
                if let Some(m) = margin {
                    c = c.arg("iconMargin", m);
                }
            }
            c
        }
    }
}

/// Material 3's `_TabsPrimaryDefaultsM3.indicatorWeight` for a label-sized indicator (the effective thickness is the
/// larger of it and the TabBar's `indicatorWeight`).
const M3_INDICATOR_THICKNESS: f64 = 3.0;

/// The project's theme uses Material 3 (Theme › Use Material 3 theme; off by default, as the original's canvas).
fn material3(project: &crate::model::Project) -> bool {
    crate::settings::get(project, "theme.material3", "false") == "true"
}
/// `ColorScheme.fromSeed(Color(0xff6750a4)).outlineVariant` (the exported light theme's divider under the tabs).
const M3_OUTLINE_VARIANT: u32 = 0xFFCA_C4D0;

/// One tab of the bar (tabs.dart `Tab.build` inside `_TabBarState.build`): `Center(heightFactor: 1)` ›
/// `Padding(labelPadding)` › `SizedBox(height: 46 | 72)` › `Center(widthFactor: 1)` › the label (a `Column` of
/// the icon and the text with both), in a `Stack` with the label-sized indicator when selected, under
/// `Padding(bottom: indicatorWeight)`.
fn tab_box(cx: &mut crate::layout::BuildCx, bar: &Node, tab: &Node, selected: bool, weight: f64, text_and_icon: bool) -> crate::layout::BoxId {
    use crate::layout::compose;
    use crate::layout::geom::{Alignment, Axis, Edges, Size};
    use crate::layout::prim::{FlexSpec, LeafRule, MainAxisAlignment, MainAxisSize, ParagraphBox, StackSpec, TextOverflow, TextWidthBasis};
    use crate::layout::text::ParagraphSpec;
    use crate::layout::tree::{Decoration, Paint, Positioned};
    let p = &bar.props;
    let t = p.tab_bar();
    // `_TabStyle`: the label style replaces the DefaultTextStyle (no Material bodyMedium below it).
    let mut style = p.clone();
    if !selected && t.custom_unselected_style {
        *style.style_mut() = t.unselected_style.clone();
    }
    *style.color_mut() = if selected {
        if *p.color() == ColorRef::None { ColorRef::theme("Primary") } else { p.color().clone() }
    } else {
        t.unselected_label_color.clone()
    };
    let text = crate::render::resolve_text(cx.project, cx.rt, tab.props.text());
    let mut span = crate::layout::style::span(cx, &style, text);
    span.letter_spacing = None;
    span.height = None;
    span.leading_distribution = None;
    let mut spec = ParagraphSpec::new(vec![span]);
    spec.text_scale = cx.media.text_scale;
    let label_width = cx.text.shape(&spec).max_intrinsic_width();
    let paragraph = ParagraphBox::new(cx.text, spec, false, TextOverflow::Fade, TextWidthBasis::Parent);
    let text_box = compose::paragraph(&mut cx.tree, paragraph);
    cx.tree.node_mut(text_box).origin.flutter = "Text";
    let tp = &tab.props;
    let icon = (!tp.icon().is_empty()).then(|| compose::leaf(&mut cx.tree, LeafRule::Fixed(Size::square(tp.icon_size() as f64))));
    let margin = Edges::ltrb(tp.padding[0] as f64, tp.padding[1] as f64, tp.padding[2] as f64, tp.padding[3] as f64);
    let (own, own_height) = match icon {
        // `Row(mainAxisAlignment: center, children: [Padding(iconMargin, Icon), Tab(text)])`.
        Some(icon) if tp.icon_inline() => {
            let icon = compose::padding(&mut cx.tree, margin, Some(icon));
            let centered = compose::align_factors(&mut cx.tree, Alignment::CENTER, Some(1.0), None, Some(text_box));
            let tab = compose::sized_box(&mut cx.tree, None, Some(46.0), Some(centered));
            let spec = FlexSpec { direction: Axis::Horizontal, main_axis_size: MainAxisSize::Max, main_axis_alignment: MainAxisAlignment::Center, ..FlexSpec::default() };
            (compose::flex(&mut cx.tree, spec, &[icon, tab]), 46.0)
        }
        Some(icon) => {
            // `iconMargin`, or Material 3's `EdgeInsets.only(bottom: 2)`.
            let m = if tp.padding == [0.0; 4] { Edges::ltrb(0.0, 0.0, 0.0, 2.0) } else { margin };
            let icon = compose::padding(&mut cx.tree, m, Some(icon));
            let spec = FlexSpec { direction: Axis::Vertical, main_axis_alignment: MainAxisAlignment::Center, ..FlexSpec::default() };
            let column = compose::flex(&mut cx.tree, spec, &[icon, text_box]);
            let centered = compose::align_factors(&mut cx.tree, Alignment::CENTER, Some(1.0), None, Some(column));
            (compose::sized_box(&mut cx.tree, None, Some(72.0), Some(centered)), 72.0)
        }
        None => {
            let centered = compose::align_factors(&mut cx.tree, Alignment::CENTER, Some(1.0), None, Some(text_box));
            (compose::sized_box(&mut cx.tree, None, Some(46.0), Some(centered)), 46.0)
        }
    };
    cx.tree.node_mut(own).origin.flutter = "Tab";
    let mut padding = match &t.label_padding {
        Some(e) => Edges::ltrb(e[0] as f64, e[1] as f64, e[2] as f64, e[3] as f64),
        None => Edges::symmetric(16.0, 0.0),
    };
    if text_and_icon && own_height == 46.0 {
        padding = padding.add(Edges::symmetric(0.0, 13.0));
    }
    let padded = compose::padding(&mut cx.tree, padding, Some(own));
    let center = compose::align_factors(&mut cx.tree, Alignment::CENTER, None, Some(1.0), Some(padded));
    let semantics = compose::leaf(&mut cx.tree, LeafRule::Smallest);
    let mut stack_children = vec![center, semantics];
    if selected && t.style == TabBarStyle::Indicator && !material3(cx.project) {
        // Material 2 (the project's theme without Material 3, as the original's canvas: widgets/flutterflow/12-tabbar/
        // 01-ajout): the indicator the whole tab wide, `weight` thick, square.
        let d = Decoration { color: Some(cx.color(&t.indicator_color)), ..Default::default() };
        let line = compose::proxy(&mut cx.tree, Paint::Decoration(d, Default::default()), None, "UnderlineTabIndicator");
        let pos = Positioned { left: Some(0.0), right: Some(0.0), bottom: Some(0.0), height: Some(weight), ..Default::default() };
        stack_children.push(compose::positioned(&mut cx.tree, pos, line));
    } else if selected && t.style == TabBarStyle::Indicator {
        // `UnderlineTabIndicator` of the label's width at the bottom of the bar, its top corners rounded by 3.
        let thickness = weight.max(M3_INDICATOR_THICKNESS);
        let d = Decoration { color: Some(cx.color(&t.indicator_color)), border_radius: Some([3.0, 3.0, 0.0, 0.0]), ..Default::default() };
        let line = compose::proxy(&mut cx.tree, Paint::Decoration(d, Default::default()), None, "UnderlineTabIndicator");
        let line = compose::sized_box(&mut cx.tree, Some(label_width), None, Some(line));
        let line = compose::align(&mut cx.tree, Alignment::CENTER, Some(line));
        let pos = Positioned { left: Some(padding.left), right: Some(padding.right), bottom: Some(weight - thickness), height: Some(thickness), ..Default::default() };
        stack_children.push(compose::positioned(&mut cx.tree, pos, line));
    }
    let stack = compose::stack(&mut cx.tree, StackSpec { clip: false, ..StackSpec::default() }, &stack_children);
    // Material 2's indicator is over the tab's bottom; Material 3's under it.
    let b = if material3(cx.project) || t.style != TabBarStyle::Indicator { compose::padding(&mut cx.tree, Edges::ltrb(0.0, 0.0, 0.0, weight), Some(stack)) } else { stack };
    let b = compose::proxy(&mut cx.tree, Paint::None, Some(b), "InkWell");
    // The tab is a node of the project: selectable on the canvas, though the export gives it no key.
    cx.nodes.push(crate::layout::build::NodeBoxes {
        id: tab.id, kind: tab.kind, outer: center, placed: center, own, depth: cx.depth, in_component: cx.in_component, parts: Vec::new(),
    });
    b
}

/// `code()` lowered (conception § 3.5, step 5): `DefaultTabController` › `Column(children: [Align(Alignment(x, 0),
/// TabBar(…)), Expanded(TabBarView(children: pages))])` (the bar last when at the bottom). The bar is Material 3's
/// TabBar (tabs.dart `_TabBarState.build`): its tabs in a `Flex` (each `Expanded`, or in a horizontal
/// `SingleChildScrollView` when scrollable), the 1 dp divider and the indicator painted; the TabBarView a
/// `PageView` (each page tight to it, the shown tab's in view). The button styles (FlutterFlowButtonTabBar) are laid
/// out the same way.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    use crate::layout::geom::{Alignment, Axis, Edges};
    use crate::layout::prim::{FlexSpec, MainAxisSize, ScrollOffset, SliverLayout, StackSpec, ViewportSpec};
    use crate::layout::tree::{Decoration, Paint, Positioned};
    let p = &n.props;
    let t = p.tab_bar();
    let (tabs, pages) = crate::model::tab_bar_parts(n);
    let count = tabs.len().max(1);
    // The running tab in the preview, the editor's Active Tab otherwise (`Renderer::tab_index`).
    let shown = if cx.preview() { cx.rt.vals.get(&n.id).and_then(|v| v.sel).unwrap_or(t.initial_index as usize) } else { t.active }.min(count - 1);
    let weight = if t.indicator_weight > 0.0 { t.indicator_weight as f64 } else { 2.0 };
    let text_and_icon = tabs.iter().any(|tab| !tab.props.icon().is_empty() && !tab.props.icon_inline());
    cx.depth += 1;
    let mut tab_boxes = Vec::with_capacity(tabs.len());
    for (i, tab) in tabs.iter().enumerate() {
        let b = tab_box(cx, n, tab, i == shown, weight, text_and_icon);
        tab_boxes.push(if t.scrollable { b } else { compose::expanded(&mut cx.tree, 1, b) });
    }
    cx.depth -= 1;
    let label_bar = compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Horizontal, main_axis_size: if t.scrollable { MainAxisSize::Min } else { MainAxisSize::Max }, ..FlexSpec::default() }, &tab_boxes);
    // The divider the indicator painter (or `_DividerPainter`) draws along the bottom: Material 3's only.
    let divider_color = if material3(cx.project) { M3_OUTLINE_VARIANT } else { 0 };
    let divider = compose::proxy(&mut cx.tree, Paint::Decoration(Decoration { color: Some(divider_color), ..Default::default() }, Default::default()), None, "Divider");
    let divider = compose::positioned(&mut cx.tree, Positioned { left: Some(0.0), right: Some(0.0), bottom: Some(0.0), height: Some(1.0), ..Default::default() }, divider);
    let edges = |e: [f32; 4]| Edges::ltrb(e[0] as f64, e[1] as f64, e[2] as f64, e[3] as f64);
    let free = StackSpec { clip: false, ..StackSpec::default() };
    let mut bar = if t.scrollable {
        let inner = if t.padding != [0.0; 4] { compose::padding(&mut cx.tree, edges(t.padding), Some(label_bar)) } else { label_bar };
        let scroll = compose::scroll_view(&mut cx.tree, Axis::Horizontal, 0.0, Some(inner));
        // Material 3: `Align(heightFactor: 1, alignment: start | center)` over the divider.
        let alignment = if t.style != TabBarStyle::Indicator || t.alignment <= -1.0 { Alignment::CENTER_LEFT } else { Alignment::CENTER };
        let align = compose::align_factors(&mut cx.tree, alignment, None, Some(1.0), Some(scroll));
        compose::stack(&mut cx.tree, free, &[divider, align])
    } else {
        let b = compose::stack(&mut cx.tree, free, &[divider, label_bar]);
        if t.padding != [0.0; 4] { compose::padding(&mut cx.tree, edges(t.padding), Some(b)) } else { b }
    };
    cx.tree.node_mut(bar).origin.flutter = "TabBar";
    bar = compose::align(&mut cx.tree, Alignment::new(t.alignment as f64, 0.0), Some(bar));
    // `TabBarView` › `PageView`: each page tight to the view.
    let mut page_boxes = Vec::with_capacity(tabs.len());
    for i in 0..tabs.len() {
        page_boxes.push(match pages.get(i) {
            Some(page) => cx.child(page),
            None => compose::container(&mut cx.tree, Default::default()),
        });
    }
    let spec = ViewportSpec { axis: Axis::Horizontal, shrink_wrap: false, padding: Edges::ZERO, sliver: SliverLayout::Fill { fraction: 1.0, pad_ends: true }, offset: ScrollOffset::Page(shown as f64) };
    let view = compose::viewport(&mut cx.tree, spec, &page_boxes, "TabBarView");
    let view = compose::expanded(&mut cx.tree, 1, view);
    let children = if t.at_bottom { [view, bar] } else { [bar, view] };
    compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Vertical, ..FlexSpec::default() }, &children)
}

#[cfg(test)]
mod tests {
    use crate::model::{ColorRef, Kind, Node, Project, TabBarStyle, TextAlignment, TextOverflowMode};
    use serde_json::{json, Value};

    /// Decided 17/11: the label styles' Text Align and Text Overflow Replacement stay as in the original (shown, saved,
    /// not exported: TabBarCodeGen writes only labelStyle / unselectedLabelStyle); their help says so.
    #[test]
    fn label_align_and_overflow_say_they_are_not_exported_as_in_the_original() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::TabBar).unwrap();
        for name in ["labelTextAlign", "labelOverflow", "unselectedLabelTextAlign", "unselectedLabelOverflow"] {
            let help = schema["props"][name]["help"].as_str().unwrap();
            assert!(help.contains("as in the original") && help.contains("no effect on the tabs"), "{name}: {help}");
        }
    }

    #[test]
    fn the_schemas_tell_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::TabBar).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["tabBarStyle"]["default"], json!("indicator"));
        assert_eq!(props["tabBarStyle"]["choices"], json!(["indicator", "button", "toggleButton"]));
        assert_eq!(props["labelColor"]["default"], json!("Primary Text"));
        assert_eq!(props["labelColor"]["bindable"], json!("color"));
        assert_eq!(props["unselectedLabelColor"]["default"], json!("Secondary Text"));
        assert_eq!(props["labelPadding"]["default"], Value::Null);
        assert_eq!(props["labelThemeStyle"]["default"], json!("Title Medium"));
        assert_eq!(props["customUnselectedLabelStyle"]["default"], json!(true));
        assert_eq!(props["unselectedLabelThemeStyle"]["default"], json!("Title Medium"));
        assert_eq!(props["unselectedLabelOverflow"]["default"], Value::Null);
        assert_eq!(props["indicatorColor"]["default"], json!("Primary"));
        assert_eq!(props["backgroundColor"]["default"], json!("Accent 1"));
        assert_eq!(props["unselectedBorderColor"]["default"], json!("Alternate"));
        assert_eq!((&props["borderWidth"]["default"], &props["borderRadius"]["default"]), (&json!(2.0), &json!(8.0)));
        assert_eq!(props["buttonMargin"]["default"], json!([8.0, 0.0, 8.0, 0.0]));
        assert_eq!(props["tabBarMargin"]["default"], json!([0.0, 0.0, 0.0, 0.0]));
        assert_eq!(props["tabBarPosition"]["default"], json!("top"));
        assert_eq!(props["initialIndex"]["bindable"], json!("initial_tab_index"));
        assert_eq!(props["preventSwipe"]["bindable"], json!("prevent_swipe"));
        assert_eq!(props["keepAlive"]["default"], json!(false));
        // The tabs and pages are told in the description.
        let description = schema["description"].as_str().unwrap();
        for word in ["Tab", "PlaceholderWidget", "TabBar Page", "FullButtonTabBar", "On Tap"] {
            assert!(description.contains(word), "{word}");
        }
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Tab).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::TAB.props.len());
        assert_eq!((&props["text"]["default"], &props["icon"]["default"], &props["iconColor"]["default"]), (&json!("Example Tab"), &json!(""), &Value::Null));
        assert_eq!((&props["alignHorizontally"]["default"], &props["iconMargin"]["default"]), (&json!(false), &json!([0.0, 0.0, 0.0, 0.0])));
    }

    fn set(p: &mut Project, id: u64, props: Value) -> Result<(), String> {
        crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props }).map(|_| ())
    }

    /// The agent's props reach the bar and its Dart: the style, colours, label styles, the buttons' settings, the
    /// position, scrolling and alignment, Prevent Swiping, Keep Tab State Alive; wrong values are refused.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Tabs");
        let bar = Node::new(Kind::TabBar);
        let id = bar.id;
        p.pages[0].root.children.push(bar);
        set(&mut p, id, json!({ "tabBarStyle": "toggleButton", "labelColor": "#123456", "unselectedLabelColor": null, "labelPadding": [4, 2, 4, 2],
            "labelThemeStyle": "Body Large", "labelFontFamily": "Inter", "labelFontWeight": 700, "labelFontSize": 18, "labelLineHeight": 1.5, "labelLetterSpacing": 0.5,
            "labelTextAlign": "center", "labelShadows": [[1, 2, 3]], "labelOverflow": "ellipsis", "labelItalic": true,
            "unselectedLabelThemeStyle": "Label Medium", "unselectedLabelFontFamily": "Roboto", "unselectedLabelFontWeight": 300, "unselectedLabelFontSize": 12,
            "unselectedLabelLineHeight": 1.25, "unselectedLabelLetterSpacing": 1, "unselectedLabelTextAlign": "end", "unselectedLabelShadows": [[0, 1, 2]],
            "unselectedLabelOverflow": "fade", "backgroundColor": "Primary", "unselectedBackgroundColor": "#FF0000", "borderColor": null, "unselectedBorderColor": "Tertiary",
            "borderWidth": 3, "borderRadius": 12, "buttonElevation": 2, "buttonMargin": [1, 2, 3, 4], "tabBarMargin": [8, 0, 8, 4], "initialIndex": 2,
            "tabBarPosition": "bottom", "isScrollable": true, "tabBarAlignment": 1, "preventSwipe": true, "keepAlive": true })).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        let t = n.props.tab_bar();
        assert_eq!((t.style, t.at_bottom, t.scrollable, t.alignment, t.initial_index), (TabBarStyle::ToggleButton, true, true, 1.0, 2));
        assert_eq!((t.unselected_label_color.clone(), t.border_color.clone()), (ColorRef::None, ColorRef::None));
        assert_eq!((n.props.text_align(), n.props.text_overflow(), t.unselected_align, t.unselected_overflow),
            (TextAlignment::Center, Some(TextOverflowMode::Ellipsis), TextAlignment::End, Some(TextOverflowMode::Fade)));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for line in ["initialIndex: 2,", "child: FullButtonTabBar(", "useToggleButtonStyle: true,", "isScrollable: true,", "labelColor: Color(0xFF123456),",
            "unselectedLabelColor: Colors.transparent,", "labelPadding: EdgeInsetsDirectional.fromSTEB(4.0, 2.0, 4.0, 2.0),",
            "labelStyle: context.appTextStyles.bodyLarge.override(fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, letterSpacing: 0.5, lineHeight: 1.50, shadows: [Shadow(color: Color(0x40000000), offset: Offset(1.0, 2.0), blurRadius: 3.0)]),",
            "unselectedLabelStyle: context.appTextStyles.labelMedium.override(fontFamily: 'Roboto', fontWeight: FontWeight.w300, fontSize: 12.0, letterSpacing: 1.0, lineHeight: 1.25, shadows: [Shadow(color: Color(0x40000000), offset: Offset(0.0, 1.0), blurRadius: 2.0)]),",
            "backgroundColor: context.appColors.primary,", "unselectedBackgroundColor: Color(0xFFFF0000),", "unselectedBorderColor: context.appColors.tertiary,",
            "borderWidth: 3.0,", "borderRadius: 12.0,", "elevation: 2.0,", "buttonMargin: EdgeInsetsDirectional.fromSTEB(1.0, 2.0, 3.0, 4.0),",
            "padding: EdgeInsetsDirectional.fromSTEB(8.0, 0.0, 8.0, 4.0),", "physics: const NeverScrollableScrollPhysics(),", "KeepAliveWidgetWrapper(", "alignment: Alignment(1.0, 0),"] {
            assert!(code.contains(line), "{line}\n{code}");
        }
        assert!(code.find("child: TabBarView(").unwrap() < code.find("child: FullButtonTabBar(").unwrap());
        // The agent reads back what it wrote; the stored settings aren't shown again.
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["tabBarStyle"], &view["props"]["labelPadding"], &view["props"]["tabBarPosition"]), (&json!("toggleButton"), &json!([4.0, 2.0, 4.0, 2.0]), &json!("bottom")));
        assert_eq!((&view["props"]["unselectedLabelColor"], &view["props"]["labelOverflow"]), (&Value::Null, &json!("ellipsis")));
        for stored in ["tab_bar", "button", "color", "style", "font_size", "text_align", "text_overflow", "italic"] {
            assert!(!view["props"].as_object().unwrap().contains_key(stored), "{stored}: {view}");
        }
        // Null takes Label Padding out; the indicator style writes the indicator again.
        set(&mut p, id, json!({ "labelPadding": null, "tabBarStyle": "indicator", "indicatorWeight": 3, "indicatorColor": "Alternate", "isScrollable": true, "tabBarAlignment": -1 })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for line in ["child: TabBar(", "tabAlignment: TabAlignment.start,", "indicatorColor: context.appColors.alternate,", "indicatorWeight: 3.0,"] {
            assert!(code.contains(line), "{line}\n{code}");
        }
        assert!(!code.contains("labelPadding:"), "{code}");
        for (prop, wrong, message) in [("tabBarStyle", json!("pill"), "\"tabBarStyle\" is one of indicator, button, toggleButton"), ("tabBarPosition", json!("left"), "\"tabBarPosition\" is one of top, bottom"),
            ("labelTextAlign", json!("middle"), "\"labelTextAlign\" is one of start, center, end, justify"), ("initialIndex", json!(-1), "\"initialIndex\" can't be -1"),
            ("unselectedLabelOverflow", json!("cut"), "\"unselectedLabelOverflow\" is one of clip, ellipsis, fade, visible or null")] {
            let e = set(&mut p, id, json!({ prop: wrong })).unwrap_err();
            assert!(e.contains(message), "{e}");
        }
    }

    /// A tab's props (the tab chosen in its bar) reach its Tab, or its Row with Align Horizontally.
    #[test]
    fn set_props_takes_flutter_names_on_a_tab() {
        let mut p = Project::blank("Tabs");
        let bar = Node::new(Kind::TabBar);
        let tab = bar.children[2].id;
        p.pages[0].root.children.push(bar);
        set(&mut p, tab, json!({ "text": "Inbox", "icon": "inbox", "iconSize": 20, "iconColor": "#123456", "iconMargin": [0, 4, 0, 0] })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("text: 'Inbox',\n") && code.contains("icon: Icon(Icons.inbox, color: Color(0xFF123456), size: 20.0),\n") && code.contains("iconMargin: EdgeInsetsDirectional.fromSTEB(0.0, 4.0, 0.0, 0.0),\n"), "{code}");
        set(&mut p, tab, json!({ "alignHorizontally": true, "iconColor": null })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 4.0, 0.0, 0.0), child: Icon(Icons.inbox, size: 20.0)),\n") && code.contains("Tab(text: 'Inbox',),\n"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(tab).unwrap());
        assert_eq!((&view["props"]["text"], &view["props"]["icon"], &view["props"]["alignHorizontally"], &view["props"]["iconMargin"]),
            (&json!("Inbox"), &json!("inbox"), &json!(true), &json!([0.0, 4.0, 0.0, 0.0])));
        assert!(!view["props"].as_object().unwrap().contains_key("padding") && !view["props"].as_object().unwrap().contains_key("icon_inline"), "{view}");
        let e = set(&mut p, tab, json!({ "iconMargin": 4 })).unwrap_err();
        assert!(e.contains("\"iconMargin\" can't be 4"), "{e}");
    }

    /// Letter Spacing of both label styles is written as set (0.25, not 0.2); Initial Tab Index from a variable is at
    /// most the last tab, as the panel's value.
    #[test]
    fn letter_spacing_and_bound_initial_index_are_exact() {
        let mut p = Project::blank("Tabs");
        p.app_state.push(crate::model::Variable::new("count", crate::model::VarType::Integer, "9"));
        let mut bar = Node::new(Kind::TabBar);
        bar.props.button_mut().letter_spacing = 0.25;
        bar.props.tab_bar_mut().custom_unselected_style = true;
        bar.props.tab_bar_mut().unselected_letter_spacing = 0.75;
        bar.props.bindings.insert("initial_tab_index".into(), serde_json::from_value(json!({ "source": "AppState", "name": "count", "ty": "Integer" })).unwrap());
        let tabs = crate::model::tab_bar_parts(&bar).0.len();
        p.pages[0].root.children.push(bar);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for line in ["letterSpacing: 0.25)".to_string(), "letterSpacing: 0.75)".to_string(), format!("initialIndex: (count).toInt().clamp(0, {}),", tabs - 1)] {
            assert!(code.contains(&line), "{line}\n{code}");
        }
    }

    /// A tab's Text has its ⚙ in the tab's panel (the variable the export writes can be seen and taken off).
    #[test]
    fn the_tab_panel_shows_the_text_variable() {
        use crate::app::{FlowApp, LeftTab, RightTab};
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        let mut project = Project::blank("Panels");
        let bar = Node::new(Kind::TabBar);
        let tab = crate::model::tab_bar_parts(&bar).0[0].id;
        project.pages[0].root.children.push(bar);
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(tab);
        app.right = RightTab::Properties;
        for _ in 0..3 { crate::audit::ui_test::frame(&ctx, &mut app, [1500.0, 9000.0], vec![]); }
        assert!(ctx.read_response(crate::bindings::button_id(tab, "text")).is_some());
    }
}

/// FFTabBarClass.createDefaultTab (0xeeed80): a Tab labelled "Tab <index + 1>".
pub fn default_tab(index: usize) -> Node {
    Node::new(Kind::Tab).with(|p| *p.text_mut() = format!("Tab {}", index + 1))
}

/// FFTabBarClass.createDefaultTabView (0xeeec98): a PlaceholderWidget page holding a Column.
pub fn default_tab_page() -> Node {
    Node::new(Kind::PlaceholderWidget).kids(vec![Node::new(Kind::Column)])
}

/// Projects saved before tabs were widgets kept the labels in `options` and one child per
/// page; they become Tab / page pairs, each old child moved into its page.
pub fn upgrade_tab_bars(project: &mut crate::model::Project) {
    fn visit(n: &mut Node) {
        if n.kind == Kind::TabBar && !n.children.iter().any(|c| c.kind == Kind::Tab) {
            let labels = std::mem::take(n.props.options_mut());
            let mut pages: Vec<Node> = std::mem::take(&mut n.children);
            let count = labels.len().max(pages.len()).max(1);
            pages.resize_with(count, || Node::new(Kind::Column));
            for (i, content) in pages.into_iter().enumerate() {
                let mut tab = default_tab(i);
                if let Some(label) = labels.get(i) {
                    *tab.props.text_mut() = label.clone();
                }
                n.children.push(tab);
                n.children.push(Node::new(Kind::PlaceholderWidget).kids(vec![content]));
            }
            *n.props.color_mut() = ColorRef::theme("Primary Text");
            *n.props.style_mut() = "Title Medium".into();
        }
        for c in &mut n.children {
            visit(c);
        }
    }
    for page in &mut project.pages {
        visit(&mut page.root);
    }
    for comp in &mut project.components {
        visit(&mut comp.root);
    }
}
