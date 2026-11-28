pub use fullapp_build_core::ai::dsl::*;
pub mod workspace;

pub use parse::DslError;

#[cfg(test)]
use crate::core::model::{Kind, Node, Page, Project};
#[cfg(test)]
use serde_json::json;
#[cfg(test)]
use std::collections::HashSet;

#[cfg(test)]
mod tests;
