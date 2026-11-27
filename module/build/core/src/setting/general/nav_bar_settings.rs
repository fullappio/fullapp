//! GENERAL › Nav Bar & App Bar as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/
//! 01-general/03-nav-bar-app-bar): the Nav Bar section (Show Nav Bar, its responsive visibility; with two pages or
//! more the Layout card — Nav Bar Style and its preview — and the Styling card of that style; the Pages card with
//! each page's label and icons) and the App Bar section (Add App Bar on new pages, its responsive visibility, and
//! the Styling card: TYPE, STYLE, ICON, TEXT).
//!
//! Settings (`project.settings`): navbar.visibility, navbar.style, navbar.background / selected / unselected /
//! indicator / border, navbar.labels_selected / labels_unselected, navbar.border_width, navbar.radius,
//! navbar.button_radius, navbar.gap, navbar.animation_ms, navbar.alignment, navbar.unselected_border, navbar.haptic,
//! navbar.safe_area, navbar.width (+ navbar.width_unit), navbar.elevation, navbar.button_margin /
//! navbar.button_padding (« l,t,r,b »), navbar.component, navbar.order; each page's `nav_item` and `nav_style`;
//! appbar.show, appbar.visibility, appbar.type, appbar.height (+ appbar.height_unit), appbar.elevation,
//! appbar.background, appbar.back_icon, appbar.icon_size, appbar.icon_color, appbar.font_family, appbar.title_size,
//! appbar.title_color, appbar.text_style. Their effect on the exported code: codegen::main_file (the nav bar) and
//! codegen::page (each page's app bar, settings_visual::apply_app_bar_default for new pages).
use crate::core::model::{NavItem, Project};
use crate::core::project_setting as setting;

pub const DOCS: &str = "https://docs.flutterflow.io/resources/ui/pages/nav-bar-and-app-bar/";
pub const TUTORIAL: &str = "https://www.youtube.com/watch?v=_kmrrYNvz9Y";

pub const STYLES: [&str; 4] = ["Flutter Default Nav Bar", "Google Nav Bar", "Floating Nav Bar", "Custom Nav Bar Component"];
pub const APP_BAR_TYPES: [&str; 4] = ["Large Header", "Large Header \u{2192} Back Button", "Back Button \u{2192} Center Title", "Back Button \u{2192} Left Title"];
pub const TIP_ADD_APP_BAR: &str = "When enabled, new pages automatically include an App Bar using these settings.";
pub const TIP_NAV_ICON: &str = "The Nav Bar icon for this page. If active icon is set, it will override this icon when the page is selected.";
pub const TIP_COMPONENT: &str = "A component is nav-bar compatible if it declares:\n• selectedIndex \u{2014} Integer parameter (non-nullable)\n• onItemTapped \u{2014} Action parameter taking one non-nullable Integer argument\n\nAnd has no other required parameters or required child slots.";
pub const TIP_PADDING: &str = "Sets the padding of this Widget. You can set the (Left, Top, Right, Bottom) values independently, or at the same time.";
pub const VISIBILITY_TIPS: [&str; 4] = [
    "Visibility on phone\n\n[screen width smaller than 479.0px]",
    "Visibility on tablet\n\n[screen width between 479.0 and 767.0px]",
    "Visible on tablet (landscape)\n\n[screen width between 767.0 and 991.0px]",
    "Visible on large screens (desktop/laptop)\n\n[screen width greater than 991.0px]",
];
pub const ALIGNMENTS: [(&str, &str); 6] = [
    ("Start", "Start. Place child elements as close to the beginning as possible."),
    ("Center", "Center. Place child elements as close to the middle as possible."),
    ("End", "End. Place child elements as close to the end as possible."),
    ("Space Evenly", "Space Evenly. Evenly space child elements."),
    ("Space Around", "Space Around. Place the free space evenly between the child elements with some extra space at the beginning and end."),
    ("Space Between", "Space Between. Place the free space evenly between the child elements."),
];
/// The device glyphs of the responsive buttons (Lucide: smartphone, tablet, tablet landscape, monitor).
pub const DEVICES: [char; 4] = ['\u{e163}', '\u{e17e}', '\u{e1cd}', '\u{e11d}'];

pub const COL: f32 = 280.0;
pub const FIELD_W: f32 = 264.0;

pub fn style(p: &Project) -> &'static str {
    match setting::navbar::STYLE.or(p, "").as_str() {
        "Google Nav Bar" => STYLES[1],
        "Floating Nav Bar" | "Floating" => STYLES[2],
        "Custom Nav Bar Component" => STYLES[3],
        _ => STYLES[0],
    }
}

pub fn nav_visibility(p: &Project) -> crate::export::responsive::Visibility {
    setting::navbar::VISIBILITY.parse(p).unwrap_or(crate::export::responsive::Visibility { mobile: true, tablet: true, tablet_landscape: true, desktop: true })
}

pub fn app_bar_visibility(p: &Project) -> crate::export::responsive::Visibility {
    setting::appbar::VISIBILITY.parse(p).unwrap_or(crate::export::responsive::Visibility { mobile: true, tablet: true, tablet_landscape: true, desktop: true })
}

pub fn app_bar_type(p: &Project) -> &'static str {
    let t = setting::appbar::TYPE.get(p);
    APP_BAR_TYPES.iter().copied().find(|x| *x == t).unwrap_or(APP_BAR_TYPES[0])
}

/// The App Bar's back icon (an icon picker value): « arrow_back_rounded » unless chosen.
pub fn back_icon(p: &Project) -> String {
    let v = setting::appbar::BACK_ICON.get(p);
    if !v.is_empty() { return v; }
    match setting::appbar::BACK.or(p, "").as_str() { "Chevron" => "chevron_left_rounded".into(), _ => "arrow_back_rounded".into() }
}

/// The App Bar's title style: the theme style chosen (Headline Medium), or « Custom ».
pub fn text_style(p: &Project) -> String { setting::appbar::TEXT_STYLE.or(p, "Headline Medium") }

/// The App Bar's title size, colour and family: the theme style's unless Custom; the fields override them.
pub fn title_size(p: &Project) -> Option<f32> {
    let v = setting::appbar::TITLE_SIZE.get(p);
    if text_style(p) == "Custom" { return v.trim().parse().ok(); }
    v.trim().parse().ok().or(Some(22.0))
}

/// A new nav bar item: « Home » and the outlined home icon (the original gives every page added the same).
pub fn new_item() -> NavItem { NavItem { label: "Home".into(), icon: "home_outlined".into() } }

/// Margin or padding of the nav buttons: left, top, right, bottom (« 4 » alone for all four).
pub fn sides(p: &Project, key: &setting::Key) -> Option<[f32; 4]> {
    let v = key.or(p, "");
    let parts: Vec<Option<f32>> = v.split(',').map(|s| s.trim().parse::<f32>().ok().filter(|v| v.is_finite())).collect();
    match parts.as_slice() {
        [Some(a)] => Some([*a; 4]),
        [l, t, r, b] if parts.iter().any(|x| x.is_some()) => Some([l.unwrap_or(0.0), t.unwrap_or(0.0), r.unwrap_or(0.0), b.unwrap_or(0.0)]),
        _ => None,
    }
}

/// The icons a Dart file generated with an icon font declares: `static const IconData name = IconData(0xe800, …)`.
pub fn dart_icons(dart: &str) -> Vec<(String, u32)> {
    let mut out = vec![];
    for line in dart.lines() {
        let Some(at) = line.find("IconData(") else { continue };
        let before = line[..at].trim_end().trim_end_matches('=').trim_end();
        let name = before.rsplit(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap_or("").to_string();
        let args = &line[at + "IconData(".len()..];
        let code = args.split(|c: char| c == ',' || c == ')').next().unwrap_or("").trim();
        let code = if let Some(h) = code.strip_prefix("0x") { u32::from_str_radix(h, 16).ok() } else { code.parse().ok() };
        if let (false, Some(code)) = (name.is_empty(), code) { out.push((name, code)); }
    }
    out
}

/// The Google fonts listed first, as the original's list (most used first); the others follow by name.
pub const POPULAR_FONTS: [&str; 24] = ["Roboto", "Open Sans", "Noto Sans JP", "Lato", "Montserrat", "Roboto Condensed", "Oswald", "Source Sans 3", "Poppins",
    "Raleway", "Roboto Mono", "Noto Sans", "Roboto Slab", "Ubuntu", "Nunito", "Playfair Display", "Merriweather", "PT Sans", "Rubik", "Work Sans",
    "Lora", "Mukta", "Nunito Sans", "Kanit"];

/// The project's custom fonts (Theme › Custom fonts): family names.
pub fn custom_fonts(p: &Project) -> Vec<String> {
    let map: std::collections::BTreeMap<String, Vec<String>> = setting::theme::TEXT_FONTS.load(p);
    let mut out: Vec<String> = map.into_keys().collect();
    for row in setting::theme::CUSTOM_FONTS.rows(p) { if let Some(f) = row.first().filter(|f| !f.trim().is_empty() && !out.contains(f)) { out.push(f.clone()); } }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_the_originals() {
        let p = crate::core::model::project_from_template("Blank", "mytesta");
        assert_eq!(style(&p), "Flutter Default Nav Bar");
        assert!(nav_visibility(&p).all() && app_bar_visibility(&p).all());
        assert_eq!(app_bar_type(&p), "Large Header");
        assert_eq!(back_icon(&p), "arrow_back_rounded");
        assert_eq!(text_style(&p), "Headline Medium");
        let item = new_item();
        assert_eq!((item.label.as_str(), item.icon.as_str()), ("Home", "home_outlined"));
    }

    #[test]
    fn a_dart_icon_file_gives_its_icons() {
        let dart = "class MyFlutterApp {\n  static const _kFontFam = 'MyFlutterApp';\n  static const IconData crown = IconData(0xe800, fontFamily: _kFontFam);\n  static const IconData star_1 = IconData(59393, fontFamily: _kFontFam);\n}";
        assert_eq!(dart_icons(dart), vec![("crown".to_string(), 0xe800), ("star_1".to_string(), 59393)]);
    }

    #[test]
    fn button_sides_read_one_value_or_four() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        let key = setting::navbar::BUTTON_MARGIN;
        assert_eq!(sides(&p, &key), None);
        key.set(&mut p, "4");
        assert_eq!(sides(&p, &key), Some([4.0; 4]));
        key.set(&mut p, "1,2,3,4");
        assert_eq!(sides(&p, &key), Some([1.0, 2.0, 3.0, 4.0]));
    }
}
