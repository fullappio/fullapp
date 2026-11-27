//! The page's AppBar as FlutterFlow 7.2.44 shows it once selected in the Widget Tree
//! (evidence/parite/proprietes/flutterflow/04-appbar): the panel of a widget (head « AppBar », its name, ◇ and the
//! layout button, the tabs Properties / Actions / Animations, the search), its settings (Visibility › Conditional,
//! Background Color, Elevation, Show Default Button, AppBar Behavior, Layout Properties, Title Properties, Background
//! Properties, Additional Flutter Properties), what they show on the canvas and the code they write.
//!
//! The bar's look stays in `model::AppBar` (fill, elevation, back button, heights, centre title); what this panel adds
//! is kept in `AppBar::options` (`Options`), absent from a project saved before and from a bar left as it was made.
//! The title is the bar's Text (crate::editor::property::app_bar_title): it has its own panel.

use crate::core::bindings::BindingDart;
use crate::core::model::*;

pub use crate::core::model::page_options::AppBarOptions as Options;

// ---------------------------------------------------------------- model


/// The page bindings the bar's ⚙ set (`Page::bindings`).
pub const VISIBLE: &str = "app_bar.visible";
pub const FILL: &str = "app_bar.fill";
pub const ELEVATION: &str = "app_bar.elevation";
pub const BACK_BUTTON: &str = "app_bar.back_button";
pub const BUTTON_COLOR: &str = "app_bar.button_color";
pub const PINNED: &str = "app_bar.pinned";
pub const CENTER_TITLE: &str = "app_bar.center_title";

/// The bar's heights: AppBar Height, Toolbar Height, Expanded Height, Collapsed Height, Bottom Height.
pub const HEIGHTS: [&str; 5] = ["appbar", "toolbar", "expanded", "collapsed", "bottom"];

/// The Bottom Height a new bottom section has (27-bottom-section-on).
pub const BOTTOM_HEIGHT: f32 = 70.0;

/// A height as set: in points, in % of the screen's height, or ∞.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Height { Px(f32), Percent(f32), Infinite }

impl Height {
    /// In points on a screen `screen` high.
    pub fn points(self, screen: f32) -> f32 {
        match self { Height::Px(v) => v, Height::Percent(v) => screen * v / 100.0, Height::Infinite => screen }
    }
    /// As Dart.
    pub fn dart(self) -> String {
        match self {
            Height::Px(v) => crate::export::codegen::dart_f32(v),
            Height::Percent(v) => format!("MediaQuery.sizeOf(context).height * {}", crate::export::codegen::dart_f32(v / 100.0)),
            Height::Infinite => "double.infinity".into(),
        }
    }
}

pub fn slot<'a>(bar: &'a mut AppBar, key: &str) -> &'a mut Option<f32> {
    match key {
        "appbar" => &mut bar.appbar_height,
        "toolbar" => &mut bar.toolbar_height,
        "expanded" => &mut bar.options.expanded_height,
        "collapsed" => &mut bar.options.collapsed_height,
        _ => &mut bar.options.bottom_height,
    }
}

/// The height `key` of the bar, None while unset.
pub fn height(bar: &AppBar, key: &str) -> Option<Height> {
    if bar.options.infinite.iter().any(|k| k == key) { return Some(Height::Infinite); }
    let value = match key {
        "appbar" => bar.appbar_height,
        "toolbar" => bar.toolbar_height,
        "expanded" => bar.options.expanded_height,
        "collapsed" => bar.options.collapsed_height,
        _ => bar.options.bottom_height,
    }?;
    Some(if bar.options.percent.iter().any(|k| k == key) { Height::Percent(value) } else { Height::Px(value) })
}

/// Whether the height `key` is in % (its PX | % switch).
pub fn in_percent(bar: &AppBar, key: &str) -> bool { bar.options.percent.iter().any(|k| k == key) }

pub fn set_flag(list: &mut Vec<String>, key: &str, on: bool) {
    list.retain(|k| k != key);
    if on { list.push(key.to_string()); }
}

/// Sets the height `key`: a value (None: unset), ∞, and whether it is in %.
pub fn set_height(bar: &mut AppBar, key: &str, value: Option<f32>, infinite: bool, percent: bool) {
    *slot(bar, key) = value.filter(|v| v.is_finite());
    set_flag(&mut bar.options.infinite, key, infinite);
    set_flag(&mut bar.options.percent, key, percent);
}

/// The name the bar goes by (the panel's name field, the Widget Tree's row).
pub fn name(bar: &AppBar) -> &str {
    if bar.options.name.is_empty() { "AppBar" } else { &bar.options.name }
}

/// Add Background Widget: « AppBar Background » holding an Image that fills it, a photo as a new Image has
/// (30-background-widget-on).
pub fn new_background() -> Node {
    let mut image = Node::new(Kind::Image);
    image.props.width_mode = SizeMode::Fill;
    image.props.height_mode = SizeMode::Fill;
    *image.props.radius_mut() = 0.0;
    let mut slot = Node::new(Kind::PlaceholderWidget);
    slot.name = BACKGROUND_NAME.into();
    slot.children.push(image);
    slot
}

/// The background's row in the Widget Tree.
pub const BACKGROUND_NAME: &str = "AppBar Background";

pub const LABEL: f32 = 12.5;
/// What a section ending on a switch takes off before its line (the next title 52 under the switch's label).
pub const LAST_ROW: f32 = -2.0;
pub const TIP_WRAP: f32 = 280.0;

/// FlexibleSpaceBar's own title padding (left, top, right, bottom): 72 at the start and 16 below, 16 below when centred.
pub fn default_title_padding(centred: bool) -> [f32; 4] {
    if centred { [0.0, 0.0, 0.0, 16.0] } else { [72.0, 0.0, 0.0, 16.0] }
}

pub const SHOW_DEFAULT_BUTTON_TIP: &str = "Whether to show the default button (usually a back arrow) if the user can navigate back, or could also be a \"Show Drawer\"/menu icon if you have a Drawer on your page.";
pub const COLLAPSIBLE_TIP: &str = "Whether the AppBar is a SliverAppBar that can collapse/expand as the user scrolls through the page. A SliverAppBar can also have different scroll behaviors than a traditional AppBar.";
pub const PINNED_TIP: &str = "Whether to pin the AppBar to the top of the page, or allow it to disappear as the user scrolls.";
pub const SNAP_TIP: &str = "With Floating: the AppBar snaps fully into view as soon as you start scrolling up, instead of following the scroll.";
pub const FLOATING_TIP: &str = "Whether to make the AppBar \"floating\" so that it reappears as soon as you start scrolling up.";
pub const EXPANDED_HEIGHT_TIP: &str = "The overall expanded height of the SliverAppBar (typically unset). By default this will be the Toolbar height plus the Bottom section height. See those properties for their respective defaults.";
pub const COLLAPSED_HEIGHT_TIP: &str = "The collapsed height of the SliverAppBar toolbar (typically unset). This does not include the Bottom section height. By default this will be just the Toolbar height.";
pub const BACKGROUND_TIP: &str = "Add a background widget to the AppBar that will be stacked behind the Toolbar (leading, title, actions) and the Bottom section. If the AppBar is collapsible (SliverAppBar), it will only show while the AppBar is expanded.";

/// The ⓘ of the AppBar's section titles (16-hover-info-layout, 26-hover-info-behavior).
pub fn section_info(title: &str) -> Option<&'static str> {
    match title {
        "AppBar Behavior" => Some("Configure properties related to how this AppBar should behave."),
        "Layout Properties" => Some("Configure the layout properties of the AppBar."),
        _ => None,
    }
}

// ---------------------------------------------------------------- canvas

/// The toolbar's and the bottom section's heights on the canvas, in points: the Toolbar Height (else the AppBar
/// Height, else `default`), a collapsible bar's Expanded Height in place of both, on a screen `screen` high.
pub fn canvas_heights(bar: &AppBar, default: f32, screen: f32) -> (f32, f32) {
    let get = |key: &str| height(bar, key).map(|h| h.points(screen).clamp(0.0, screen.max(0.0)));
    let toolbar = get("toolbar").or_else(|| (!bar.options.collapsible).then(|| get("appbar")).flatten()).unwrap_or(default);
    let bottom = get("bottom").unwrap_or(0.0);
    match get("expanded").filter(|_| bar.options.collapsible) {
        Some(expanded) => (toolbar.min(expanded), (expanded - toolbar).max(0.0)),
        None => (toolbar, bottom),
    }
}

// ---------------------------------------------------------------- export

/// What the page's file says of its bar, made in crate::export::codegen::page: the title's code, the leading button's lines
/// (`leading:` and `iconTheme:`, empty without), and the App Bar settings' toolbar height when they set one.
pub struct Parts<'a> {
    pub title: &'a str,
    pub leading_lines: &'a str,
    pub has_back: bool,
    pub settings_toolbar: Option<f32>,
    /// The Leading widget's code (`AppBar::leading`), the Actions' (`AppBar::actions`) and the Bottom's
    /// (`AppBar::bottom`).
    pub leading: Option<&'a str>,
    pub actions: &'a [String],
    pub bottom: Option<&'a str>,
}

/// The bar as the Scaffold's `appBar:` lines, or, collapsible, as the SliverAppBar of the body's NestedScrollView
/// (the second value: the sliver's lines, and the first empty).
pub fn scaffold_code(project: &Project, page: &Page, ab: &AppBar, parts: &Parts) -> (String, Option<String>) {
    use crate::export::codegen::{color, dart_f32};
    let o = &ab.options;
    let bound = |key: &str| page.bindings.get(key).map(|b| b.dart(project));
    let mut args: Vec<String> = vec![];
    if o.collapsible {
        args.push(format!("pinned: {}", bound(PINNED).unwrap_or_else(|| o.pinned.to_string())));
        args.push(format!("floating: {}", o.floating));
        // Snap needs Floating (SliverAppBar's assertion).
        if o.snap && o.floating { args.push("snap: true".into()); }
        if let Some(h) = height(ab, "expanded") { args.push(format!("expandedHeight: {}", h.dart())); }
        if let Some(h) = height(ab, "collapsed") { args.push(format!("collapsedHeight: {}", h.dart())); }
    }
    args.push(format!("backgroundColor: {}", bound(FILL).unwrap_or_else(|| color(&ab.fill))));
    args.push(format!("automaticallyImplyLeading: {}", bound(BACK_BUTTON).unwrap_or_else(|| parts.has_back.to_string())));
    let mut lines: Vec<String> = args.iter().map(|a| format!("{a},\n")).collect();
    if let Some(code) = parts.leading { lines.push(format!("leading: {code},\n")); }
    for line in parts.leading_lines.lines() { lines.push(format!("{},\n", line.trim_start().trim_end_matches(','))); }
    let mut rest = vec![];
    if !o.flexible_space { rest.push(format!("title: {}", parts.title)); }
    rest.push(format!("actions: [{}]", parts.actions.iter().map(|a| format!("\n  {},", a.replace('\n', "\n  "))).collect::<String>() + if parts.actions.is_empty() { "" } else { "\n" }));
    let centred = bound(CENTER_TITLE).unwrap_or_else(|| ab.center_title.to_string());
    if o.flexible_space || o.background.is_some() {
        let mut space = vec![];
        if o.flexible_space {
            space.push(format!("title: {}", parts.title));
            space.push(format!("centerTitle: {centred}"));
            if let Some([l, t, r, b]) = o.title_padding {
                space.push(format!("titlePadding: EdgeInsetsDirectional.fromSTEB({}, {}, {}, {})", dart_f32(l), dart_f32(t), dart_f32(r), dart_f32(b)));
            }
        }
        if let Some(image) = o.background.as_ref().and_then(|b| b.children.first()) {
            let mut g = crate::export::codegen::Gen { page: Some(page.id), ..crate::export::codegen::Gen::new(project) };
            g.node(image, 0);
            space.push(format!("background: {}", g.out.trim().trim_end_matches(',')));
        }
        if o.flexible_space { space.push("expandedTitleScale: 1.0".into()); }
        rest.push(format!("flexibleSpace: FlexibleSpaceBar(\n{}\n)", space.iter().map(|s| format!("  {},", s.replace('\n', "\n  "))).collect::<Vec<_>>().join("\n")));
    }
    rest.push(format!("centerTitle: {centred}"));
    rest.push(format!("elevation: {}", bound(ELEVATION).unwrap_or_else(|| format!("{:.1}", ab.elevation))));
    let toolbar = height(ab, "toolbar").map(|h| match h { Height::Px(v) => format!("{v:.1}"), h => h.dart() })
        .or_else(|| parts.settings_toolbar.map(|h| format!("{h:.1}")));
    if let Some(h) = toolbar { rest.push(format!("toolbarHeight: {h}")); }
    if let (Some(h), Some(child)) = (height(ab, "bottom").or(Some(Height::Px(BOTTOM_HEIGHT))), parts.bottom) {
        rest.push(format!("bottom: PreferredSize(\n  preferredSize: Size.fromHeight({}),\n  child: {},\n)", h.dart(), child.replace('\n', "\n  ")));
    } else if let Some(h) = height(ab, "bottom") {
        let constant = matches!(h, Height::Px(_));
        rest.push(format!("bottom: {}PreferredSize(\n  preferredSize: Size.fromHeight({}),\n  child: {}SizedBox(),\n)",
            if constant { "const " } else { "" }, h.dart(), if constant { "" } else { "const " }));
    }
    for a in o.additional.lines().map(str::trim).filter(|l| !l.is_empty()) { rest.push(a.trim_end_matches(',').to_string()); }
    lines.extend(rest.iter().map(|a| format!("{a},\n")));
    let indent = |depth: usize| -> String {
        lines.iter().map(|l| l.lines().map(|x| format!("{}{x}\n", " ".repeat(depth))).collect::<String>()).collect::<String>()
    };
    let condition = bound(VISIBLE).filter(|_| o.conditional);
    if o.collapsible {
        let sliver = format!("{}SliverAppBar(\n{}            ),\n", if let Some(c) = &condition { format!("            if ({c})\n            ") } else { "            ".into() }, indent(14));
        return (String::new(), Some(sliver));
    }
    let bar = format!("AppBar(\n{}        )", indent(10));
    let bar = match height(ab, "appbar") {
        Some(h) => {
            let h = match h { Height::Px(v) => format!("{v:.1}"), h => h.dart() };
            format!("PreferredSize(preferredSize: Size.fromHeight({h}), child: {bar})")
        }
        None => bar,
    };
    let bar = match condition {
        Some(c) => format!("{c}\n          ? {bar}\n          : null"),
        None => bar,
    };
    (format!("        appBar: {bar},\n"), None)
}

/// A collapsible bar: whether its header floats (`NestedScrollView.floatHeaderSlivers`).
pub fn floats(ab: &AppBar) -> bool { ab.options.floating }

/// The bar's ID in the head's tooltip (04-hover-titre-type: « ID: AppBar_owy8itgw »): stable for its page.
pub fn id_text(page: &Page) -> String {
    format!("AppBar_{}", crate::export::project_yaml::key(page.id.rotate_left(17) ^ 0xA99B_A12B))
}
