use std::io::ErrorKind;

use fullapp_module::mcp::{McpContext, McpTool, McpTools};
use serde_json::{json, Value};

use crate::design::model::Design;

pub const MCP_TOOLS: McpTools = McpTools { prefix: "design", list: tools, call };

fn tools() -> Vec<McpTool> {
    vec![McpTool {
        name: "list_frames".into(),
        description: "The project's Design document: its theme (fonts, light colours) and its screens (frames), each with its id, device and size.".into(),
        input_schema: json!({ "type": "object", "properties": {} }),
    }]
}

fn call(context: &McpContext, name: &str, _: &Value) -> Result<String, String> {
    match name {
        "list_frames" => list_frames(context),
        other => Err(format!("unknown tool {other}")),
    }
}

fn list_frames(context: &McpContext) -> Result<String, String> {
    let dirs = context.project.as_ref().ok_or("This folder was not prepared from a FullApp project: its Design document is unknown.")?;
    let path = dirs.design.join("design.json");
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok("The project has no Design document yet.".into()),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let design: Design = serde_json::from_slice(&bytes).map_err(|e| format!("The Design document can't be read: {e}"))?;
    let colors = design.theme.light.iter().map(|(name, value)| format!("{name} {value}")).collect::<Vec<_>>().join(", ");
    let mut out = format!("Design \"{}\"\nFonts: {}, {}\nColours: {colors}\nFrames:\n", design.name, design.theme.font_primary, design.theme.font_secondary);
    for f in design.frames.iter().filter(|f| !f.pending) {
        out.push_str(&format!("- {} (id {}, {}, {:.0}×{:.0})\n", f.name, f.id, f.device, f.w, f.h));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fullapp_module::ProjectDirs;

    #[test]
    fn list_frames_says_the_design_of_the_agents_project() {
        let root = std::env::temp_dir().join(format!("fullapp-design-mcp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let dirs = ProjectDirs::new(root.join("app.json"));
        let context = McpContext { dir: root.clone(), project: Some(dirs.clone()) };
        assert_eq!(call(&context, "list_frames", &json!({})).unwrap(), "The project has no Design document yet.");
        let mut design = Design::new("Shop", crate::design::theme::default_theme());
        design.frames.push(crate::design::model::Frame::new("Home", crate::design::model::DEVICES[0].id, crate::design::model::Node::new(crate::design::model::Kind::Column)));
        std::fs::create_dir_all(&dirs.design).unwrap();
        std::fs::write(dirs.design.join("design.json"), serde_json::to_vec(&design).unwrap()).unwrap();
        let text = call(&context, "list_frames", &json!({})).unwrap();
        assert!(text.starts_with("Design \"Shop\"") && text.contains("- Home (id "), "{text}");
        assert!(call(&McpContext { dir: root.clone(), project: None }, "list_frames", &json!({})).is_err());
        assert!(call(&context, "nope", &json!({})).unwrap_err().contains("unknown tool"));
        std::fs::remove_dir_all(root).unwrap();
    }
}
