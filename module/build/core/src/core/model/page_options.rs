use super::*;
use serde::{Deserialize, Serialize};

/// What the AppBar's panel sets besides the look `model::AppBar` keeps. Every field is left out of the saved project
/// while it has its default, so a bar saved before reads the same and an unchanged bar is saved as before.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppBarOptions {
    /// The bar's own name (the panel's name field, the Widget Tree's row); empty: « AppBar ».
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Visibility › Conditional: the bar is shown only while the page's binding `VISIBLE` is true.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub conditional: bool,
    /// AppBar Behavior › Collapsible (SliverAppBar), and its Pinned and Floating.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub collapsible: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub pinned: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub floating: bool,
    /// Floating's Snap: the bar snaps fully into view as soon as the scroll goes up (SliverAppBar.snap).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub snap: bool,
    /// A collapsible bar's Expanded Height and Collapsed Height (unset: Flutter's).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expanded_height: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collapsed_height: Option<f32>,
    /// Layout Properties › Add Bottom Section: its Bottom Height (70.0 when the section is added); None: no section.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bottom_height: Option<f32>,
    /// The heights given in % of the screen's height (`HEIGHTS` keys), and those set to ∞ (`double.infinity`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub percent: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub infinite: Vec<String>,
    /// Title Properties › Use Flexible Space: the title in a FlexibleSpaceBar, with its Title Padding (unset: Flutter's
    /// 72 at the start and 16 at the bottom, or 16 at the bottom when centred).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub flexible_space: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_padding: Option<[f32; 4]>,
    /// Background Properties › Add Background Widget: « AppBar Background » and its Image, behind the toolbar.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<Box<Node>>,
    /// Background Properties › Edit in UI Builder: the canvas shows the background alone, to edit it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub edit_background: bool,
    /// Additional Flutter Properties: arguments written into the AppBar's constructor.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub additional: String,
}

impl AppBarOptions {
    pub fn is_default(&self) -> bool { *self == Self::default() }
}

/// The FloatingActionButton's settings (66-fab: Extended off, Color Primary, Elevation 8.0, Autofocus off).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FabOptions {
    /// Its name in the head, empty for « FloatingActionButton ».
    pub name: String,
    pub conditional: bool,
    pub opacity: super::opacity::Opacity,
    pub padding: [f32; 4],
    pub alignment: Option<(f32, f32)>,
    pub value_key: String,
    /// `FloatingActionButton.extended`: its child as the label, the Icon section's icon before it (None: no icon).
    pub extended: bool,
    pub extended_icon: String,
    pub color: ColorRef,
    pub elevation: f32,
    pub autofocus: bool,
    pub additional: String,
    /// Its child, an Icon (« add », white, 24) as the palette makes it: the tree's « Icon » under the button.
    pub child: Option<Node>,
}

impl Default for FabOptions {
    fn default() -> Self {
        Self { name: String::new(), conditional: false, opacity: Default::default(), padding: [0.0; 4], alignment: None, value_key: String::new(),
            extended: false, extended_icon: String::new(), color: ColorRef::theme("Primary"), elevation: 8.0, autofocus: false, additional: String::new(), child: None }
    }
}

impl FabOptions {
    pub fn is_default(&self) -> bool { *self == Self::default() }
}

/// A Drawer's (or EndDrawer's) settings (67-drawer: Width unset, Elevation 16.0).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DrawerOptions {
    pub name: String,
    pub opacity: super::opacity::Opacity,
    pub width: Option<f32>,
    pub width_percent: bool,
    pub width_infinite: bool,
    pub elevation: f32,
    pub additional: String,
    /// What the drawer holds (FlutterFlow's `childPropertyMap` of the Drawer: a Container, a Column…); None: the
    /// app's pages listed, as a new drawer shows them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub child: Option<Node>,
}

impl Default for DrawerOptions {
    fn default() -> Self {
        Self { name: String::new(), opacity: Default::default(), width: None, width_percent: false, width_infinite: false, elevation: 16.0, additional: String::new(), child: None }
    }
}

impl DrawerOptions {
    pub fn is_default(&self) -> bool { *self == Self::default() }
}
