//! Opacity controls recovered from the original generic widget wrappers.
//! Original capture 250 and evidence/page-visibility record the provenance.
use crate::core::{bindings::Input, model::Project};

pub use crate::core::model::opacity::*;

pub fn dart_open(opacity: &Opacity, project: &Project) -> Option<String> {
    if !opacity.is_set() { return None; }
    let value = dart_number(&opacity.value, project, 1.0);
    Some(if let Some(animation) = &opacity.animation {
        let duration = dart_number(&animation.duration, project, DEFAULT_DURATION_MS);
        // Equivalent to the original num.ms extension, including fractional ms.
        let curve = match animation.curve.as_str() {
            "Ease In" => "easeIn", "Ease Out" => "easeOut", "Bounce" => "bounceOut",
            "Elastic" => "elasticOut", "Linear" => "linear", "Ease In Out Quint" => "easeInOutQuint", _ => "easeInOut",
        };
        format!("AnimatedOpacity(opacity: {value}, duration: Duration(microseconds: (({duration}) * 1000).round()), curve: Curves.{curve}, child:")
    } else {
        format!("Opacity(opacity: {value}, child:")
    })
}

pub fn dart_number(input: &Input, project: &Project, fallback: f64) -> String {
    input.variable.as_ref().map(|v| format!("({}).toDouble()", crate::editor::data::variable_sources::dart(v, project)))
        .unwrap_or_else(|| format!("{:?}", input.value.parse::<f64>().ok().filter(|v| v.is_finite()).unwrap_or(fallback)))
}

#[derive(Clone, Copy)]
pub struct Motion { pub from: f32, pub target: f32, pub start: f64 }
impl Motion {
    pub fn sample(self, time: f64, seconds: f64, curve: &str) -> f32 {
        let progress = if seconds > 0.0 { ((time - self.start) / seconds).clamp(0.0, 1.0) as f32 } else { 1.0 };
        self.from + (self.target - self.from) * crate::editor::property::inspector::curve(curve, progress)
    }
}
