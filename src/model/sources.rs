use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Parameter {
    pub name: String,
    pub ty: String,
    pub is_list: bool,
    pub nullable: bool,
}
impl Default for Parameter {
    fn default() -> Self {
        Self {
            name: "value".into(),
            ty: "String".into(),
            is_list: false,
            nullable: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CloudSettings {
    pub memory: String,
    pub timeout_seconds: u32,
    pub require_authentication: bool,
    pub region: String,
}

impl Default for CloudSettings {
    fn default() -> Self {
        // 0x2294884 emits only configured options; 0x2294b40 omits an empty region.
        Self { memory: String::new(), timeout_seconds: 0, require_authentication: false, region: String::new() }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SourceFile {
    pub name: String,
    pub category: String,
    pub description: String,
    pub source: String,
    pub parameters: Vec<Parameter>,
    pub return_type: String,
    pub return_list: bool,
    pub return_nullable: bool,
    pub include_context: bool,
    pub cloud: CloudSettings,
    /// "Exclude from compilation" (actions and widgets, orig/08-custom-items/29): left out of the build.
    pub exclude: bool,
}

impl Default for SourceFile {
    fn default() -> Self {
        Self { name: "customAction".into(), category: "Actions".into(), description: String::new(), source: "import 'package:flutter/material.dart';\n\nFuture<dynamic> customAction(BuildContext context) async {\n  return null;\n}\n".into(), parameters: vec![], return_type: "dynamic".into(), return_list: false, return_nullable: false, include_context: true, cloud: CloudSettings::default(), exclude: false }
    }
}


/// What the rewrite changed in one custom code file, kept in the project until the editor has shown it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rewritten {
    pub name: String,
    pub category: String,
    /// The code as it was: Undo puts it back.
    pub before: String,
    /// Each change and how many times: "`FFAppState()` → `AppState.instance` (12)".
    pub changes: Vec<String>,
}
