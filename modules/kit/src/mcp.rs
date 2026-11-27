use std::path::PathBuf;

use crate::ProjectDirs;

#[derive(Clone, Debug, PartialEq)]
pub struct McpTool {
    pub name: String,
    pub description: String,
    pub input_schema: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq)]
pub struct McpContext {
    pub dir: PathBuf,
    pub project: Option<ProjectDirs>,
}

#[derive(Clone, Copy)]
pub struct McpTools {
    pub prefix: &'static str,
    pub list: fn() -> Vec<McpTool>,
    pub call: fn(&McpContext, &str, &serde_json::Value) -> Result<String, String>,
}
