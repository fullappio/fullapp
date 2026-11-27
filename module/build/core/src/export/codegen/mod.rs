//! Turns a project into a Flutter project's source files (what "View Code" and "Download Code" show).
//!
//! Only the assembly of the files lives here, one module per file or group of files; the code of each widget is its
//! registry entry's (crate::widget), written inside the common wrappers of `tree::Gen`.

use crate::core::model::*;

pub mod action_code;
pub mod custom_rewrite;
pub mod app_state;
pub mod const_names;
pub mod dart_tokens;
pub mod expr;
pub mod files;
pub mod main_file;
pub mod material_names;
pub mod names;
pub mod page;
pub mod pubspec;
pub mod samples;
pub mod standard;
pub mod standard_const;
pub mod standard_mounted;
pub mod standard_lints;
pub mod standard_state;
pub mod state_access;
pub mod standard_theme;
pub mod standard_l10n;
pub mod support;
pub mod theme;
pub mod tree;
pub mod widget_rules;
pub mod write;

pub use app_state::*;
pub use expr::*;
pub use files::*;
pub use main_file::*;
pub use names::*;
pub use page::*;
pub use pubspec::*;
pub use samples::*;
pub use state_access::{app_state_target, app_state_value, is_build_mark, read_order};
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
        let dir = crate::repo::root().join("target/test-scratch/widget-code");
        std::fs::create_dir_all(&dir).unwrap();
        let all: Vec<Kind> = crate::core::model::PALETTE.iter().flat_map(|c| c.kinds.iter().copied()).collect();
        for kind in all {
            let node = Node::new(kind);
            std::fs::write(dir.join(format!("{}.dart", kind.label().replace(' ', ""))), widget_code(&project, &node)).unwrap();
        }
    }
}
