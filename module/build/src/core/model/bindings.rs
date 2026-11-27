use super::VarType;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Source {
    AppState, PageState, PageParameter, Constant, Environment,
    Responsive, DesignToken, Global, WidgetState, WidgetFocus,
    Conditional, InlineFunction, CustomFunction, RevenueCat,
    Internationalization, Random, Sample, RemoteConfig, CustomExpression, CombineText,
    ComponentParameter, ComponentState,
    BackendQuery, DynamicItem,
}

impl Source {
    pub const ALL: [Self; 24] = [Self::Responsive, Self::PageParameter, Self::ComponentParameter, Self::DynamicItem,
        Self::PageState, Self::ComponentState, Self::DesignToken, Self::Global, Self::AppState,
        Self::WidgetState, Self::WidgetFocus, Self::Conditional, Self::InlineFunction,
        Self::CustomFunction, Self::RevenueCat, Self::Internationalization, Self::Random,
        Self::Sample, Self::RemoteConfig, Self::Constant, Self::Environment, Self::BackendQuery, Self::CombineText, Self::CustomExpression];
    pub fn label(&self) -> &'static str {
        match self {
            Self::AppState => "App State", Self::PageState => "Page State", Self::PageParameter => "Page Parameters",
            Self::Constant => "Constants", Self::Environment => "Environment Values",
            Self::Responsive => "Responsive Value", Self::DesignToken => "Design Tokens",
            Self::Global => "Global Properties", Self::WidgetState => "Widget State", Self::WidgetFocus => "Widget Focus State",
            Self::Conditional => "Conditional Value (If/Then/Else)", Self::InlineFunction => "Inline Function",
            Self::CustomFunction => "Custom Functions", Self::RevenueCat => "Revenue Cat",
            Self::Internationalization => "Internationalization", Self::Random => "Random Data", Self::Sample => "Sample Data",
            Self::RemoteConfig => "Firebase Remote Config",
            Self::CustomExpression => "Custom Code Expression", Self::CombineText => "Combine Text",
            Self::ComponentParameter => "Component Parameters", Self::ComponentState => "Component State",
            Self::BackendQuery => "Backend Query", Self::DynamicItem => "Generated Dynamic Children",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Input {
    pub ty: VarType,
    pub value: String,
    #[serde(default)]
    pub variable: Option<Box<Binding>>,
}
impl Input {
    pub fn literal(ty: VarType, value: impl Into<String>) -> Self { Self { ty, value: value.into(), variable: None } }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Binding {
    pub source: Source,
    pub name: String,
    #[serde(default)]
    pub page: Option<u64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub args: BTreeMap<String, Input>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ty: Option<VarType>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub operation: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub shown: String,
}
impl Binding {
    pub fn new(source: Source, name: impl Into<String>) -> Self {
        Self { source, name: name.into(), page: None, args: BTreeMap::new(), ty: None, operation: String::new(), shown: String::new() }
    }
}

pub type Bindings = BTreeMap<String, Binding>;
