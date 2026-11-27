use crate::export::codegen::{Gen, color, edge, icon, style};
use crate::core::dart::Call;
use crate::core::model::{Action, ColorRef, Kind, Node, TabBarStyle, TextAlignment, TextOverflowMode, Theme, Trigger, WidgetProps};
use serde_json::{Value, json};
use super::text::{ALIGNS, OVERFLOWS};
use super::{PropSpec, PropType, WidgetSpec, color_from, color_value, from};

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
    icon: super::WidgetIcon::new("material", '\u{e638}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_tab_bar_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.color_mut() = ColorRef::theme("Primary Text");
    *p.style_mut() = "Title Medium".into();
    p.flex = 1;
}

fn new_tab_bar_children() -> Vec<crate::core::model::Node> {
    #[allow(unused_imports)]
    use crate::core::model::*;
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
    icon: super::WidgetIcon::new("material", '\u{e047}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_tab_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.text_mut() = "Example Tab".into();
    *p.icon_mut() = String::new();
}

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

macro_rules! bar_color {
    ($name:literal, $label:literal, $field:ident, $binding:expr, $help:literal) => {
        PropSpec { name: $name, label: $label, ty: PropType::Color, optional: true, help: $help, binding: $binding, fields: &[concat!("tab_bar.", stringify!($field))],
            get: |p| color_value(&p.tab_bar().$field), set: |p, v| { p.tab_bar_mut().$field = color_from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

macro_rules! bar_value {
    ($name:literal, $label:literal, $ty:expr, $optional:literal, $field:ident, $binding:expr, $help:literal) => {
        PropSpec { name: $name, label: $label, ty: $ty, optional: $optional, help: $help, binding: $binding, fields: &[concat!("tab_bar.", stringify!($field))],
            get: |p| json!(p.tab_bar().$field), set: |p, v| { p.tab_bar_mut().$field = from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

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

const NOT_EXPORTED_AS_ORIGINAL: &str = "shown in the panel and saved, but not exported, as in the original (TabBarCodeGen writes only labelStyle / unselectedLabelStyle, and a TextStyle has no alignment or overflow): no effect on the tabs";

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
    PropSpec { name: "iconColor", label: "Icon Color", ty: PropType::Color, optional: true, help: "the icon's colour; null takes the label's", binding: None, fields: &["color"],
        get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("iconColor", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "alignHorizontally", label: "Align Horizontally", ty: PropType::Bool, optional: false, help: "the icon left of the label (a centred Row) instead of above it",
        binding: None, fields: &["icon_inline"], get: |p| json!(p.icon_inline()), set: |p, v| { *p.icon_inline_mut() = from("alignHorizontally", v)?; Ok(()) }, ff: Some("tab.horizontal"), dart: None },
    PropSpec { name: "iconMargin", label: "Icon Margin", ty: PropType::Object, optional: false, help: "[start, top, end, bottom] around the icon; written when not all 0", binding: None,
        fields: &["padding"], get: |p| json!(p.padding), set: |p, v| { p.padding = from("iconMargin", v)?; Ok(()) }, ff: None, dart: None },
];

pub(crate) fn theme_weight(theme: &Theme, style: &str) -> u16 {
    if theme.styles.iter().any(|s| s.name == style && s.bold) { 600 } else { 400 }
}

pub fn issues(n: &Node) -> Vec<(u8, String)> {
    let mut v = vec![];
    if n.kind != Kind::TabBar {
        return v;
    }
    let (tabs, pages) = crate::core::model::tab_bar_parts(n);
    if n.children.is_empty() {
        v.push((2, "TabBar has no tabs".into()));
    } else if tabs.iter().any(|t| t.kind != Kind::Tab) || pages.iter().any(|p| p.kind != Kind::PlaceholderWidget) {
        v.push((2, "TabBar is improperly configured. You may need to delete and rebuild it.".into()));
    }
    v
}

pub const BUTTON_TAB_BAR_IMPORT: &str = "/«support_dir»/«button_tab_bar_file»";

pub fn uses_button_tab_bar(root: &Node) -> bool {
    root.any(&|n| n.kind == Kind::TabBar && n.props.tab_bar().style != TabBarStyle::Indicator)
}

pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let t = p.tab_bar();
    let (tabs, pages) = crate::core::model::tab_bar_parts(n);
    let initial = match crate::core::bindings::dart_value(g.project, p, "initial_tab_index") {
        Some(v) => format!("({v}).toInt().clamp(0, {})", tabs.len().saturating_sub(1)),
        None => (t.initial_index as usize).min(tabs.len().saturating_sub(1)).to_string(),
    };
    let top = (!t.at_bottom).then(|| bar(g, n, ind + 3));
    let physics = match crate::core::bindings::dart_value(g.project, p, "prevent_swipe") {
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
        .arg_call("child", Call::new("Column").arg_if(crate::action::export::targets(g.project, &["tab_bar"]).contains(&n.id), "key", || format!("{tab_key}('{}')", n.id, tab_key = g.names.tab_key)).arg_list("children", children))
}

pub(crate) fn bar(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let t = p.tab_bar();
    let (tabs, _) = crate::core::model::tab_bar_parts(n);
    let button = t.style != TabBarStyle::Indicator;
    let mut c = Call::new(if button { g.names.button_tab_bar } else { "TabBar" })
        .arg_if(button, "useToggleButtonStyle", || (t.style == TabBarStyle::ToggleButton).to_string())
        .arg_if(t.scrollable, "isScrollable", || "true".into())
        .arg_if(t.scrollable && !button, "tabAlignment", || format!("TabAlignment.{}", if t.alignment <= -1.0 { "start" } else { "center" }))
        .arg("labelColor", g.bound_color(p, "color", p.color()))
        .arg("unselectedLabelColor", g.bound_color(p, "unselected_color", &t.unselected_label_color));
    if let Some(pad) = &t.label_padding {
        c = c.arg("labelPadding", edge(pad));
    }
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
        if let Some(w) = crate::core::bindings::dart_value(g.project, p, "indicator_weight") {
            c = c.arg("indicatorWeight", format!("({w}).toDouble()"));
        } else if t.indicator_weight > 0.0 {
            c = c.arg("indicatorWeight", format!("{:.1}", t.indicator_weight));
        }
    }
    c = c.arg_if(t.padding != [0.0; 4], "padding", || edge(&t.padding));
    c = c.arg_list("tabs", tabs.iter().map(|tab| tab_code(g, tab)).collect());
    let actions: Vec<Vec<Action>> = tabs.iter().map(|tab| tab.flows.iter().filter(|f| f.trigger == Trigger::OnTap).flat_map(|f| f.actions.clone()).collect()).collect();
    let on_tap = g.block(ind + 2, |g, at| {
        g.line(at, "onTap: (i) async {");
        g.line(at + 1, "[");
        for list in &actions {
            g.line(at + 2, "() async {");
            g.actions(at + 3, list);
            g.line(at + 2, "},");
        }
        g.line(at + 1, "][i]();");
        if let Some(flow) = n.flows.iter().find(|f| f.trigger == Trigger::OnChanged && !f.actions.is_empty()) { g.actions(at + 1, &flow.actions); }
        g.line(at, "},");
    });
    Call::new("Align").arg("alignment", format!("Alignment({:.1}, 0)", t.alignment)).arg_call("child", c.arg_block(on_tap))
}

pub(crate) fn unselected_style(g: &Gen, p: &WidgetProps) -> String {
    let t = p.tab_bar();
    let mut extra = String::new();
    if !t.unselected_family.is_empty() { extra.push_str(&format!("fontFamily: '{}', ", t.unselected_family.replace('\'', ""))); }
    if t.unselected_weight != 0 { extra.push_str(&format!("fontWeight: FontWeight.w{}, ", t.unselected_weight)); }
    if t.unselected_size > 0.0 || p.bindings.contains_key("unselected_size") { extra.push_str(&format!("fontSize: {:.1}, ", g.number(p, "unselected_size", t.unselected_size))); }
    if t.unselected_letter_spacing != 0.0 || p.bindings.contains_key("unselected_letter_spacing") { extra.push_str(&format!("letterSpacing: {}, ", g.number(p, "unselected_letter_spacing", crate::export::codegen::dart_f32(t.unselected_letter_spacing)))); }
    if t.unselected_line_height > 0.0 || p.bindings.contains_key("unselected_line_height") { extra.push_str(&format!("lineHeight: {:.2}, ", g.number(p, "unselected_line_height", t.unselected_line_height))); }
    if !t.unselected_shadows.is_empty() {
        let shadows: Vec<String> = t.unselected_shadows.iter().map(|s| format!("Shadow(color: Color(0x40000000), offset: Offset({:.1}, {:.1}), blurRadius: {:.1})", s[0], s[1], s[2])).collect();
        extra.push_str(&format!("shadows: [{}], ", shadows.join(", ")));
    }
    if extra.is_empty() { style(&t.unselected_style) } else { format!("{}.override({})", style(&t.unselected_style), extra.trim_end_matches(", ")) }
}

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

pub(crate) const M3_INDICATOR_THICKNESS: f64 = 3.0;

pub(crate) fn material3(project: &crate::core::model::Project) -> bool {
    crate::core::project_setting::theme::MATERIAL3.on(project)
}

pub(crate) const M3_OUTLINE_VARIANT: u32 = 0xFFCA_C4D0;

pub fn default_tab(index: usize) -> Node {
    Node::new(Kind::Tab).with(|p| *p.text_mut() = format!("Tab {}", index + 1))
}

pub fn default_tab_page() -> Node {
    Node::new(Kind::PlaceholderWidget).kids(vec![Node::new(Kind::Column)])
}

pub fn upgrade_tab_bars(project: &mut crate::core::model::Project) {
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
