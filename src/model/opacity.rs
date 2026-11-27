use super::{bindings::Input, VarType};
use serde::{Deserialize, Serialize};

pub const DEFAULT_DURATION_MS: f64 = 300.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Opacity {
    pub value: Input,
    pub animation: Option<OpacityAnimation>,
}

impl Default for Opacity {
    fn default() -> Self {
        Self { value: Input::literal(VarType::Double, "1.0"), animation: None }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OpacityAnimation {
    pub duration: Input,
    pub curve: String,
}

impl Default for OpacityAnimation {
    fn default() -> Self {
        Self { duration: Input::literal(VarType::Double, DEFAULT_DURATION_MS.to_string()), curve: "Ease In Out".into() }
    }
}

impl Opacity {
    // nodeHasOpacitySet 0x18d800: variables need a wrapper; literal 1 does not.
    pub fn is_set(&self) -> bool {
        self.value.variable.is_some() || self.value.value.parse::<f64>().unwrap_or(1.0) != 1.0
    }

    // AnimatedOpacityProperty enable callback 0x24b9ea4 creates a fresh
    // 300 ms / EASE_IN_OUT configuration. Disabling clears that message.
    pub fn set_animated(&mut self, enabled: bool) {
        self.animation = enabled.then(OpacityAnimation::default);
    }
}
