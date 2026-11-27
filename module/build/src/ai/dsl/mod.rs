//! The Dart page format for the agent (PLAN_MIGRATION.md, phase 6): a page or a component written as a Dart
//! expression that reads like Flutter, and read back exactly.
//!
//! ```dart
//! final homePage = Page(
//!   id: 12,
//!   name: 'HomePage',
//!   route: '/homePage',
//!   root: Column(
//!     id: 34,
//!     children: [
//!       Text(id: 56, text: 'Hello', fontSize: 24.0, color: '#FF5722'),
//!     ],
//!   ),
//! );
//! ```
//!
//! A widget is the agent's view of it (`ai_builder::compact_node`) without the JSON around it: `Kind(…)` with its
//! `id`, its props (the registry's under their Flutter names, then the other stored fields), its other non-default
//! fields (`name`, `inspector`, `animations`, `flows`) and `children: […]`. Values are JSON written as Dart literals.
//! Reading builds the same JSON and completes it as the agent's project file is completed (`ai_builder::fix_node`,
//! `ai_builder::complete_page`), so the Dart view and the JSON view are one and the same data.
//!
//! Only pages and components are written in Dart; app state, data types, theme and settings stay JSON (MCP) for now.
//! The agent's files, `--check-dart` / `--apply-dart` and the MCP tools: `workspace`.

pub use fullapp_build_core::ai::dsl::*;
pub mod workspace;

pub use parse::DslError;
use parse::{Arg, Call, Expr, ExprKind, Parser, Pos};

use crate::core::model::{Component, Kind, Node, Page, Project};
use serde_json::{json, Map, Value};
use std::collections::HashSet;

#[cfg(test)]
mod tests;
