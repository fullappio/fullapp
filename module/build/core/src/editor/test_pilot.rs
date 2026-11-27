//! Test Pilot project navigation and reusable instruction parameters.
use crate::{core::model::Project, editor::data::schema::PilotTest};
use std::collections::BTreeMap;

/// Test-local values override project parameters. Expand only the original
/// instruction, so a value containing {{another}} is not expanded recursively.
pub fn instructions(project: &Project, test: &PilotTest) -> String {
    let values: BTreeMap<_, _> = project.test_parameters.iter().chain(&test.params)
        .map(|p| (p.key.as_str(), p.value.as_str())).collect();
    let mut rest = test.description.as_str();
    let mut out = String::new();
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let token = &rest[start + 2..];
        let Some(end) = token.find("}}") else { out.push_str(&rest[start..]); return out };
        let name = &token[..end];
        if let Some(value) = values.get(name) { out.push_str(value); }
        else { out.push_str(&rest[start..start + end + 4]); }
        rest = &token[end + 2..];
    }
    out.push_str(rest);
    out
}
