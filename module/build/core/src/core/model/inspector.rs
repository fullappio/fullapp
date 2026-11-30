use super::*;
use super::bindings::{Binding, Input};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Inspector {
    pub backend: Option<BackendQuery>,
    pub dynamic: Option<DynamicChildren>,
    pub documentation: String,
    pub description: String,
    pub semantic_label: String,
    pub exclude_semantics: bool,
    pub focus_border: Option<FocusBorder>,
    pub focus_traversal_group: bool,
    pub focus_order: Option<f32>,
    pub exclude_focus: bool,
    pub testing_key: String,
    pub additional_properties: String,
    pub component_state: Vec<Variable>,
    pub component_parameters: Vec<Variable>,
    pub component_arguments: BTreeMap<String, Input>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub component_on_init: Vec<crate::core::model::Action>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub component_on_dispose: Vec<crate::core::model::Action>,
    pub animation_options: [AnimationOptions; 2],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FocusBorderStyle { #[default] Unset, Solid, Dotted, Dashed, DashDotted }

impl FocusBorderStyle {
    pub const ALL: [Self; 5] = [Self::Unset, Self::Solid, Self::Dotted, Self::Dashed, Self::DashDotted];
    pub fn label(self) -> &'static str {
        match self { Self::Unset => "Unset", Self::Solid => "Solid", Self::Dotted => "Dotted", Self::Dashed => "Dashed", Self::DashDotted => "Dash Dotted" }
    }
    pub fn styled(self) -> bool { matches!(self, Self::Dotted | Self::Dashed | Self::DashDotted) }
    pub fn dash_name(self) -> &'static str {
        match self { Self::Dotted => "dotted", Self::Dashed => "dashed", Self::DashDotted => "dashDotted", _ => "solid" }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FocusBorder {
    pub show: bool,
    pub width: Option<f32>,
    pub color: ColorRef,
    pub radius: f32,
    pub style: FocusBorderStyle,
    pub dash_length: Option<f32>,
    pub dash_gap: Option<f32>,
    pub padding: f32,
    pub border_text: bool,
}

impl Default for FocusBorder {
    fn default() -> Self {
        FocusBorder { show: false, width: None, color: ColorRef::None, radius: 0.0, style: FocusBorderStyle::Unset, dash_length: None, dash_gap: None, padding: 0.0, border_text: false }
    }
}

pub const FOCUS_DASH_LENGTH: f32 = 4.0;
pub const FOCUS_DASH_GAP: f32 = 4.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum QueryKind { #[default] Collection, Document, Api, Supabase, Sqlite, Algolia, Appwrite }
impl QueryKind {
    pub const ALL: [Self; 7] = [Self::Collection, Self::Document, Self::Api, Self::Supabase, Self::Sqlite, Self::Algolia, Self::Appwrite];
    pub fn label(self) -> &'static str { match self {
        Self::Collection => "Query Collection", Self::Document => "Document from Reference",
        Self::Api => "API Call", Self::Supabase => "Supabase Query",
        Self::Sqlite => "SQLite Query", Self::Algolia => "Algolia Search", Self::Appwrite => "Appwrite Query",
    } }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BackendQuery {
    pub kind: QueryKind,
    pub source: String,
    pub single: bool,
    pub limit: u32,
    pub single_time: bool,
    pub filters: Vec<QueryFilter>,
    pub orders: Vec<QueryOrder>,
    pub filter_any: bool,
    pub ignore_empty: bool,
    pub filter_null: bool,
    pub hide_if_empty: bool,
    pub infinite_scroll: bool,
    pub page_size: u32,
    pub listen_for_changes: bool,
    pub arguments: BTreeMap<String, Input>,
    pub reference: Input,
    pub search: Input,
    pub cache: QueryCache,
    pub loading: QueryWidget,
    pub show_empty: bool,
    pub empty: QueryWidget,
}
impl Default for BackendQuery {
    fn default() -> Self { Self {
        kind: QueryKind::Collection, source: String::new(), single: false, limit: 0,
        single_time: false, filters: vec![], orders: vec![], filter_any: false,
        ignore_empty: false, filter_null: false, hide_if_empty: false,
        infinite_scroll: false, page_size: 25, listen_for_changes: false,
        arguments: BTreeMap::new(), reference: Input::literal(VarType::String, ""),
        search: Input::literal(VarType::String, ""), cache: Default::default(),
        loading: Default::default(), show_empty: false, empty: Default::default(),
    } }
}
impl BackendQuery {
    pub fn effective_page_size(&self) -> u32 { if self.page_size == 0 { 25 } else { self.page_size } }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QueryFilter {
    pub field: String,
    pub relation: String,
    pub value: Input,
    pub search_type: String,
    pub language: String,
}
impl Default for QueryFilter { fn default() -> Self { Self {
    field: String::new(), relation: "Equal To".into(), value: Input::literal(VarType::String, ""),
    search_type: "Websearch".into(), language: String::new(),
} } }
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QueryOrder { pub field: String, pub descending: bool }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QueryCache {
    pub enabled: bool, pub scope: String, pub name: String,
    pub unique_key: Input, pub override_cache: Input,
}
impl Default for QueryCache { fn default() -> Self { Self {
    enabled: false, scope: "Page Level".into(), name: String::new(),
    unique_key: Input::literal(VarType::String, ""), override_cache: Input::literal(VarType::Boolean, "false"),
} } }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QueryWidget {
    pub kind: String, pub image_type: String, pub image: String, pub component: u64,
    pub width: f32, pub padding: f32, pub center: bool, pub view_in_builder: bool,
}
impl Default for QueryWidget { fn default() -> Self { Self {
    kind: "Default".into(), image_type: "Network".into(), image: String::new(), component: 0,
    width: 100.0, padding: 0.0, center: true, view_in_builder: false,
} } }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DynamicChildren { pub variable: String, pub value: Option<Binding>, pub max_items: i64 }
impl Default for DynamicChildren {
    fn default() -> Self { Self { variable: String::new(), value: None, max_items: 0 } }
}
impl DynamicChildren {
    pub fn max_items_text(&self) -> String {
        if self.max_items == 0 { String::new() } else { self.max_items.to_string() }
    }
    pub fn set_max_items_text(&mut self, text: &str) {
        self.max_items = text.trim().parse().unwrap_or(0);
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AnimationOptions { pub looping: bool, pub reverse: bool, pub hide_before: bool, pub apply_same: bool,
    pub apply_initial: bool }
impl Default for AnimationOptions { fn default() -> Self { Self { looping: false, reverse: false, hide_before: false, apply_same: false, apply_initial: true } } }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AnimationSettings {
    pub curve: String, pub values: BTreeMap<String, Input>,
    #[serde(default)] pub original_units: bool,
}
impl Default for AnimationSettings { fn default() -> Self { Self { curve: "Ease In Out".into(), values: BTreeMap::new(), original_units: true } } }
