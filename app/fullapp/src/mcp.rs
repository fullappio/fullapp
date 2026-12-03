use fullapp_module::mcp::{McpContext, McpTools};
use serde_json::Value;
use std::path::Path;

fn guarded(run: impl FnOnce() -> Result<String, String>) -> Result<String, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)).unwrap_or_else(|e| {
        let why = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
        Err(format!("FullApp failed on this call ({why}); nothing was changed. Please report it; try another way meanwhile."))
    })
}

pub(crate) struct Studios {
    context: McpContext,
    studios: Vec<McpTools>,
}

impl Studios {
    pub(crate) fn new(dir: &Path) -> Studios {
        Studios {
            context: fullapp_build::ai::mcp_tools::context(dir),
            studios: crate::shell::registered().flat_map(|info| info.mcp_tools.iter().copied()).collect(),
        }
    }

    fn resolve<'a>(&self, name: &'a str) -> Option<(&McpTools, &'a str)> {
        let has = |studio: &McpTools, tool: &str| (studio.list)().iter().any(|t| t.name == tool);
        self.studios.iter().find_map(|studio| name.strip_prefix(studio.prefix).and_then(|rest| rest.strip_prefix('_')).filter(|tool| has(studio, tool)).map(|tool| (studio, tool)))
            .or_else(|| self.studios.iter().find(|studio| has(studio, name)).map(|studio| (studio, name)))
    }
}

impl fullapp_agent::mcp::Tools for Studios {
    fn list(&self) -> Vec<fullapp_agent::mcp::Tool> {
        self.studios.iter().flat_map(|studio| (studio.list)().into_iter().map(move |t| fullapp_agent::mcp::Tool {
            name: format!("{}_{}", studio.prefix, t.name),
            description: t.description,
            input_schema: t.input_schema,
        })).collect()
    }

    fn call(&self, name: &str, arguments: &Value) -> Result<String, String> {
        let (studio, tool) = self.resolve(name).ok_or_else(|| format!("unknown tool {name}"))?;
        guarded(|| (studio.call)(&self.context, tool, arguments))
    }
}

pub fn serve(dir: &Path) {
    let info = fullapp_agent::mcp::ServerInfo { name: fullapp_build::ai::mcp_tools::SERVER.into(), version: env!("CARGO_PKG_VERSION").into() };
    fullapp_agent::mcp::serve_stdio(&info, &Studios::new(dir));
}

#[cfg(test)]
mod tests {
    use super::*;
    use fullapp_agent::mcp::Tools;
    use serde_json::json;

    #[test]
    fn one_server_lists_every_studios_tools_and_keeps_the_old_names() {
        let dir = fullapp_build::repo::root().join("target/test-scratch/mcp-studios");
        let _ = std::fs::remove_dir_all(&dir);
        fullapp_build::ai::builder::write_project_file(&dir, &fullapp_build::core::model::Project::blank("Studios")).unwrap();
        let studios = Studios::new(&dir);
        let names: Vec<String> = studios.list().into_iter().map(|t| t.name).collect();
        assert_eq!(names.iter().filter(|n| n.starts_with("build_")).count(), (fullapp_build::ai::mcp_tools::TOOLS.list)().len());
        assert!(names.contains(&"build_get_page_dart".to_string()) && names.contains(&"design_list_frames".to_string()), "{names:?}");
        assert!(!names.contains(&"get_page_dart".to_string()));
        let project = studios.call("build_get_project", &json!({})).unwrap();
        assert!(project.starts_with("Project \"Studios\""), "{project}");
        assert_eq!(studios.call("get_project", &json!({})).unwrap(), project);
        assert!(studios.call("build_nope", &json!({})).unwrap_err().contains("unknown tool build_nope"));
        assert!(studios.call("design_list_frames", &json!({})).is_ok() || studios.context.project.is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
