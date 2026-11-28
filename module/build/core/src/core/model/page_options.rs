use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppBarOptions {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub conditional: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub collapsible: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub pinned: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub floating: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub snap: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expanded_height: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collapsed_height: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bottom_height: Option<f32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub percent: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub infinite: Vec<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub flexible_space: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_padding: Option<[f32; 4]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<Box<Node>>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub edit_background: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub additional: String,
}

impl AppBarOptions {
    pub fn is_default(&self) -> bool { *self == Self::default() }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FabOptions {
    pub name: String,
    pub conditional: bool,
    pub opacity: super::opacity::Opacity,
    pub padding: [f32; 4],
    pub alignment: Option<(f32, f32)>,
    pub value_key: String,
    pub extended: bool,
    pub extended_icon: String,
    pub color: ColorRef,
    pub elevation: f32,
    pub autofocus: bool,
    pub additional: String,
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
