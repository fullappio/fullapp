//! What the canvas paints with: the preview's runtime values (`Runtime`), the boxes the editor hit-tests (`Placed`)
//! and the `Renderer`, the painter, zoom and theme a widget's own drawing uses (`widgets::<w>::paint`, the builder's
//! hints, the overflow band, `widgets::platform_paint`). The layout itself is the exact
//! engine's (`crate::render::layout`, doc/phase5/conception_mise_en_page.md): `Renderer::size` and `Renderer::draw` lay a
//! node out and draw it with it, outside a page (thumbnails, previews of a component or of a dragged item).

use crate::core::model::*;
use std::collections::HashMap;
pub use crate::widget::toggle_icon::toggle_off_icon;

/// Live values of a running preview (what the user typed, toggled or picked).
#[derive(Clone, Default, Debug)]
pub struct RtVal {
    pub text: String,
    pub on: Option<bool>,
    pub num: Option<f32>,
    pub sel: Option<usize>,
    pub multi: Vec<usize>,
    /// Signature strokes, in 0..1 coordinates of the widget.
    pub points: Vec<Vec<(f32, f32)>>,
    /// Chat input being typed.
    pub draft: String,
    /// A scrollable's offset in logical pixels, or a Scroll To fraction of its furthest offset.
    pub scroll: f32,
    pub scroll_fraction: Option<f32>,
    /// A Swipeable Stack's card dragged down or up (the across drag is `num`).
    pub drag_y: f32,
}

#[derive(Clone, Default)]
pub struct Runtime {
    /// Canvas Settings › Adjust Text Sizing: the scale applied to text styles (none = 1).
    pub text_scale: Option<f32>,
    /// Canvas Settings › Show Overflows: Flutter's overflow bands on Rows and Columns.
    pub show_overflows: bool,
    /// The preview: its text fields are live egui text boxes over the canvas, which draws them without their text.
    pub live_inputs: bool,
    pub vals: HashMap<u64, RtVal>,
    pub app_state: HashMap<String, String>,
    pub constants: HashMap<String, String>,
    /// The shown page's state variables.
    pub page_state: HashMap<String, String>,
    pub animation_starts: HashMap<u64, f64>,
}

impl Runtime {
    pub fn resolve(&self, text: &str) -> String {
        if let Some(binding) = crate::editor::code::custom::decode(text) { return format!("ƒ {} · Dart Preview", binding.name); }
        let mut values = self.constants.clone();
        values.extend(self.page_state.clone());
        values.extend(self.app_state.clone());
        // The widgets' values an action reads ({{widget:57}}).
        if text.contains(crate::editor::data::variable_sources::WIDGET_REF) {
            for id in self.vals.keys() {
                if let Some(v) = self.widget_value(*id) {
                    values.insert(format!("{}{id}", crate::editor::data::variable_sources::WIDGET_REF), v);
                }
            }
        }
        crate::studio::resolve_vars(text, &values)
    }

    /// A widget's value in the preview, as an action reads it (`{{widget:57}}`): its state, number or text.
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


/// A widget's own alignment ("align_self": the Align the original wraps it in), x and y in -1..1.
pub fn align_self(n: &Node) -> Option<(f32, f32)> {
    let (x, y) = n.props.spec.get("align_self")?.split_once(',')?;
    Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
}

pub mod fa_renamed;
pub mod media;
pub mod shaders;
pub mod text_engine;
