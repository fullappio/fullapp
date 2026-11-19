//! Turns a project into a Flutter project's source files (what "View Code" and "Download Code" show).
//!
//! Only the assembly of the files lives here, one module per file or group of files; the code of each widget is its
//! registry entry's (crate::widgets), written inside the common wrappers of `tree::Gen`.

use crate::model::*;

mod action_code;
pub mod custom_rewrite;
mod app_state;
mod const_names;
mod dart_tokens;
mod expr;
mod files;
mod main_file;
mod material_names;
mod names;
mod page;
mod pubspec;
mod samples;
pub(crate) mod standard;
mod standard_const;
mod standard_mounted;
mod standard_lints;
mod standard_state;
mod state_access;
mod standard_theme;
mod standard_l10n;
mod support;
mod theme;
mod tree;
mod widget_rules;
mod write;
#[cfg(test)]
pub(crate) mod tests;

pub use app_state::*;
pub use expr::*;
pub use files::*;
pub use main_file::*;
pub use names::*;
pub use page::*;
pub use pubspec::*;
pub use samples::*;
pub(crate) use state_access::{app_state_target, app_state_value, is_build_mark, read_order};
pub use support::*;
pub use theme::*;
pub use tree::*;
pub use write::*;

#[derive(Clone)]
pub struct CodeFile {
    pub path: String,
    pub text: String,
}

/// One widget's exported code (for comparing with the original's "Copy Widget Code").
pub fn widget_code(project: &Project, node: &Node) -> String {
    let mut g = Gen::new(project);
    g.node(node, 0);
    g.out
}

#[cfg(test)]
mod widget_dump {
    use super::*;

    #[test]
    fn dump_default_widgets() {
        let project = Project::blank("Widgets");
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/widget-code");
        std::fs::create_dir_all(&dir).unwrap();
        let all: Vec<Kind> = crate::model::PALETTE.iter().flat_map(|c| c.kinds.iter().copied()).collect();
        for kind in all {
            let node = Node::new(kind);
            std::fs::write(dir.join(format!("{}.dart", kind.label().replace(' ', ""))), widget_code(&project, &node)).unwrap();
        }
    }
}
