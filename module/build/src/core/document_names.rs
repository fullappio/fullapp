//! Local editor safeguards: names must remain distinct after Flutter code generation.
//! These are reconstruction rules, not recovered FlutterFlow validation constants.
use crate::{studio::Editing, core::model::Project};

pub fn name_error(project: &Project, name: &str, exclude: Option<Editing>) -> Option<String> {
    // A hyphen is allowed: FlutterFlow keeps page and component names such as « HomePage-2 », « ai-chat » or
    // « ContactUs-01 » (the marketplace's templates), whose code drops it (home_page2_widget.dart, HomePage2Widget).
    if !name.starts_with(|c: char| c.is_ascii_alphabetic())
        || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return Some("Start with a letter and use only letters, numbers, underscores or hyphens.".into());
    }
    let key = crate::export::codegen::snake(name).to_lowercase();
    let collision = project.pages.iter().filter(|p| exclude != Some(Editing::Page(p.id)))
        .map(|p| p.name.as_str())
        .chain(project.components.iter().filter(|c| exclude != Some(Editing::Component(c.id)))
            .map(|c| c.name.as_str()))
        .find(|other| crate::export::codegen::snake(other).to_lowercase() == key
            || crate::export::codegen::pascal(other) == crate::export::codegen::pascal(name));
    collision.map(|other| format!("This name conflicts with {other} in the generated Flutter code."))
}

pub fn unique(project: &Project, requested: &str, fallback: &str, page: bool) -> String {
    let mut base: String = requested.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
    if base.is_empty() { base = fallback.into(); }
    if !base.starts_with(|c: char| c.is_ascii_alphabetic()) { base = format!("{fallback}{base}"); }
    let mut candidate = base.clone();
    let mut suffix = 2;
    while name_error(project, &candidate, None).is_some()
        || (page && project.pages.iter().any(|p| p.route == crate::core::model::route_for(&candidate))) {
        candidate = format!("{base}{suffix}");
        suffix += 1;
    }
    candidate
}

pub fn rename_error(project: &Project, name: &str, target: Editing) -> Option<String> {
    if let Some(error) = name_error(project, name, Some(target)) { return Some(error); }
    if let Editing::Page(id) = target {
        let page = project.page(id)?;
        if page.route == crate::core::model::route_for(&page.name)
            && project.pages.iter().any(|p| p.id != id && p.route == crate::core::model::route_for(name)) {
            return Some("Another page already uses the route for this name.".into());
        }
    }
    None
}

pub fn project_errors(project: &Project) -> Vec<String> {
    let mut errors = vec![];
    for (target, name) in project.pages.iter().map(|p| (Editing::Page(p.id), &p.name))
        .chain(project.components.iter().map(|c| (Editing::Component(c.id), &c.name))) {
        if let Some(error) = name_error(project, name, Some(target)) {
            errors.push(format!("{name}: {error}"));
        }
    }
    let mut routes = std::collections::HashSet::new();
    for page in &project.pages {
        if !routes.insert(&page.route) {
            errors.push(format!("{}: route {} is used by more than one page.", page.name, page.route));
        }
    }
    errors
}
