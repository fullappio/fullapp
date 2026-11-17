//! One list of a project's problems for every place that shows them (PLAN_MIGRATION.md, phase 2): the editor's
//! status bar, the export, `--check-project` and the agent's get_diagnostics.

use crate::model::Project;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Suggestion,
    Warning,
    Error,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub message: String,
    /// The page or component and the widget it is about (0 for the page itself), when it has one.
    pub at: Option<(u64, u64)>,
    /// The export refuses to run while this is there.
    pub blocks_export: bool,
}

/// What stops the export, in groups in the order the export checks them (it reports the first group that has
/// any): names, files, backend queries, cloud packages, custom code, then sources of custom code.
pub fn export_groups(p: &Project) -> Vec<Vec<String>> {
    vec![
        crate::document_names::project_errors(p),
        crate::file_editor::project_errors(p),
        crate::inspector::project_errors(p),
        crate::sources::cloud_package_error(p).into_iter().collect(),
        crate::custom::project_errors(p),
        p.custom_code.iter().filter_map(|file| crate::sources::source_error(file, &p.custom_code).map(|error| format!("{}: {error}", file.name))).collect(),
    ]
}

/// Images the project uses that aren't on disk (the export can't copy them).
pub fn missing_media(p: &Project) -> Vec<String> {
    crate::media::sources(p)
        .into_iter()
        .filter(|source| !crate::media::is_remote(source) && !std::path::Path::new(source).exists())
        // A custom shader's .frag file (Shader Asset) is a shader, not an image.
        .map(|source| format!("{}: {} unavailable (no file at {source})", crate::media::name(&source), if source.to_lowercase().ends_with(".frag") { "Shader" } else { "Image" }))
        .collect()
}

/// Every problem of the project: what blocks the export, then the editor's own checks (FlowApp::project_issues).
/// A message both give is listed once.
pub fn of_project(p: &Project) -> Vec<Diagnostic> {
    let mut v: Vec<Diagnostic> = export_groups(p)
        .into_iter()
        .flatten()
        .chain(missing_media(p))
        .map(|message| Diagnostic { severity: Severity::Error, message, at: None, blocks_export: true })
        .collect();
    for (severity, message, at) in crate::app::FlowApp::project_issues(p) {
        // The same message on another widget is another problem: only an export check without a place merges.
        if let Some(d) = v.iter_mut().find(|d| d.blocks_export && d.at.is_none() && d.message == message) {
            d.at = at;
            continue;
        }
        let severity = match severity { 2 => Severity::Error, 1 => Severity::Warning, _ => Severity::Suggestion };
        v.push(Diagnostic { severity, message, at, blocks_export: false });
    }
    // With the exact canvas on: Flutter's constraint errors the app would meet laying a page out (an Expanded in a
    // scrollable Column, a Fill width in a Row…), found before the export (docs/phase5/conception_mise_en_page.md § 3.8).
    if crate::layout::canvas::enabled_anywhere() {
        for (page, node, message) in crate::layout::diagnose(p) {
            v.push(Diagnostic { severity: Severity::Warning, message: format!("Layout: {message}"), at: Some((page, node)), blocks_export: false });
        }
    }
    v
}

/// A diagnostic said with where it is: "HomePage › Text #12: …".
pub fn describe(p: &Project, d: &Diagnostic) -> String {
    let Some((owner, node)) = d.at else { return d.message.clone() };
    let Some((name, root)) = p.page(owner).map(|pg| (&pg.name, &pg.root)).or_else(|| p.component(owner).map(|c| (&c.name, &c.root))) else {
        return d.message.clone();
    };
    match root.find(node) {
        Some(n) if node != 0 => format!("{name} › {:?} #{node}: {}", n.kind, d.message),
        _ => format!("{name}: {}", d.message),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_image_blocks_the_export_and_shows_in_the_list() {
        let mut p = crate::model::Project::blank("Media");
        p.assets.push("/nowhere/logo.png".into());
        let d = of_project(&p);
        assert!(d.iter().any(|d| d.blocks_export && d.message == "logo.png: Image unavailable (no file at /nowhere/logo.png)"), "{d:?}");
    }

    #[test]
    fn a_message_from_both_lists_is_given_once() {
        for f in std::fs::read_dir("golden/projects").unwrap().flatten() {
            let p = crate::model::project_from_json(&std::fs::read_to_string(f.path()).unwrap()).unwrap();
            let d = of_project(&p);
            for (i, a) in d.iter().enumerate() {
                assert!(!d[i + 1..].iter().any(|b| b.message == a.message && b.at == a.at), "{}: {} twice", p.name, a.message);
            }
        }
    }
}
