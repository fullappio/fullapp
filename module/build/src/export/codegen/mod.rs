//! Turns a project into a Flutter project's source files (what "View Code" and "Download Code" show).
//!
//! Only the assembly of the files lives here, one module per file or group of files; the code of each widget is its
//! registry entry's (crate::widget), written inside the common wrappers of `tree::Gen`.

pub use fullapp_build_core::export::codegen::*;
use crate::core::model::*;
pub mod custom_rewrite;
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
pub use support::*;
pub use theme::*;
pub use tree::*;
pub use write::*;
