use crate::core::model::*;
use std::collections::HashMap;
pub use crate::widget::toggle_icon::toggle_off_icon;

#[derive(Clone, Default, Debug)]
pub struct RtVal {
    pub text: String,
    pub on: Option<bool>,
    pub num: Option<f32>,
    pub sel: Option<usize>,
    pub multi: Vec<usize>,
    pub points: Vec<Vec<(f32, f32)>>,
    pub draft: String,
    pub scroll: f32,
    pub scroll_fraction: Option<f32>,
    pub drag_y: f32,
}

#[derive(Clone, Default)]
pub struct Runtime {
    pub text_scale: Option<f32>,
    pub show_overflows: bool,
    pub live_inputs: bool,
    pub vals: HashMap<u64, RtVal>,
    pub app_state: HashMap<String, String>,
    pub constants: HashMap<String, String>,
    pub page_state: HashMap<String, String>,
    pub animation_starts: HashMap<u64, f64>,
}

impl Runtime {
    pub fn resolve(&self, text: &str) -> String {
        if let Some(binding) = crate::editor::code::custom::decode(text) { return format!("ƒ {} · Dart Preview", binding.name); }
        let mut values = self.constants.clone();
        values.extend(self.page_state.clone());
        values.extend(self.app_state.clone());
        if text.contains(crate::editor::data::variable_sources::WIDGET_REF) {
            for id in self.vals.keys() {
                if let Some(v) = self.widget_value(*id) {
                    values.insert(format!("{}{id}", crate::editor::data::variable_sources::WIDGET_REF), v);
                }
            }
        }
        crate::studio::resolve_vars(text, &values)
    }

    pub fn widget_value(&self, id: u64) -> Option<String> {
        let v = self.vals.get(&id)?;
        Some(match (v.on, v.num) {
            (Some(on), _) => on.to_string(),
            (None, Some(num)) => num.to_string(),
            _ => v.text.clone(),
        })
    }

    pub fn from_project(p: &Project) -> Runtime {
        let mut r = Runtime::default();
        r.constants.insert("__random_seed".into(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos().to_string());
        for v in &p.app_state {
            r.app_state.insert(v.name.clone(), v.default.clone());
        }
        for v in &p.constants { r.constants.insert(v.name.clone(), v.default.clone()); }
        let environments=crate::setting::project_setup::environment::model::environments(p);
        let index=environments.iter().position(|n|n==crate::editor::data::schema::env_name(&p.current_env)).unwrap_or(0);
        for value in &p.env_values {if !value.private {r.constants.insert(format!("env.{}",value.name),value.values.get(index).cloned().unwrap_or_default());}}
        r
    }
}

pub fn align_self(n: &Node) -> Option<(f32, f32)> {
    let (x, y) = n.props.spec.get("align_self")?.split_once(',')?;
    Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
}

pub mod fa_renamed;
pub mod media;
pub mod shaders;
pub mod text_engine;
