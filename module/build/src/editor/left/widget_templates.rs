//! "Save as Template" from a widget's name row (layout-template glyph; App strings "Save as
//! Template", "Save this widget block as a template that you can reuse across projects."). The
//! blocks are kept beside the projects folder, so every project's Templates tab lists them.

use crate::editor::property::inspector::Fresh;
use crate::core::model::Node;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Serialize, Deserialize)]
pub struct Template {
    pub name: String,
    pub node: Node,
}

pub fn file() -> PathBuf {
    crate::studio::projects_dir().parent().map(Path::to_path_buf).unwrap_or_else(crate::studio::projects_dir).join("widget-templates.json")
}

pub fn load_from(path: &Path) -> Vec<Template> {
    let Some(mut list) = std::fs::read_to_string(path).ok().and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok()) else { return vec![] };
    for t in list.as_array_mut().into_iter().flatten() {
        if let Some(node) = t.get_mut("node") { crate::core::model::formats::widget_to_current(node); }
    }
    serde_json::from_value(list).unwrap_or_default()
}

pub fn list() -> Vec<Template> {
    load_from(&file())
}

/// Saves a copy of the block under its widget name (made unique) and returns that name.
pub fn save_to(path: &Path, node: &Node) -> Result<String, String> {
    let mut all = load_from(path);
    let base = node.display_name();
    let name = (0..).map(|i| if i == 0 { base.clone() } else { format!("{base} {}", i + 1) })
        .find(|n| !all.iter().any(|t| t.name.eq_ignore_ascii_case(n))).unwrap_or(base);
    all.push(Template { name: name.clone(), node: node.cloned_fresh() });
    let text = serde_json::to_string_pretty(&all).map_err(|e| e.to_string())?;
    if let Some(parent) = path.parent() { std::fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
    std::fs::write(path, text).map_err(|e| e.to_string())?;
    Ok(name)
}

pub fn save(node: &Node) -> Result<String, String> {
    save_to(&file(), node)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::Kind;

    #[test]
    fn saved_blocks_keep_their_children_and_get_unique_names() {
        let path = std::env::temp_dir().join(format!("fullapp-templates-{}.json", std::process::id()));
        let _ = std::fs::write(&path, "[]");
        let mut row = Node::new(Kind::Row);
        row.children.push(Node::new(Kind::Icon));
        assert_eq!(save_to(&path, &row).unwrap(), "Row");
        assert_eq!(save_to(&path, &row).unwrap(), "Row 2");
        let all = load_from(&path);
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].node.children.len(), 1);
        assert_ne!(all[0].node.id, row.id);
        let _ = std::fs::write(&path, "[]");
    }
}
