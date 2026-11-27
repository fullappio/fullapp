//! The local template marketplace. FlutterFlow keeps its templates and its marketplace on its
//! servers (collections `marketplace_items` and `user_templates`, loaded once signed in); they
//! belong to FlutterFlow and to the creators who publish or sell them, and aren't copied here.
//! The marketplace holds what is the person's: projects they exported from their own FlutterFlow
//! account with "Download Project YAMLs" (each as an app, its pages and its components, read by
//! `ff_import`), the templates they save from their projects here, template files they import,
//! and the few starter templates that come with the app. Everything lives on this computer.

use crate::editor::property::inspector::Fresh;
use crate::core::model::*;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ItemKind {
    App,
    Page,
    Component,
    Element,
}

impl ItemKind {
    pub fn label(self) -> &'static str {
        match self {
            ItemKind::App => "Apps",
            ItemKind::Page => "Pages",
            ItemKind::Component => "Components",
            ItemKind::Element => "UI Elements",
        }
    }
}

/// Where a template comes from, as the galleries filter them.
pub const FROM_FLUTTERFLOW: &str = "From FlutterFlow";
pub const MINE: &str = "My Templates";
pub const BUILT_IN: &str = "Built in";

/// What a template holds: a whole project, a page, or a widget tree (a component's root or an
/// element to drop into a page).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Content {
    Project(Project),
    Page(Page),
    Node(Node),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub kind: ItemKind,
    /// FROM_FLUTTERFLOW, MINE or BUILT_IN.
    pub source: String,
    /// The FlutterFlow project it came from, or the gallery category it was saved under.
    pub group: String,
    pub description: String,
    pub content: Content,
    /// The components its widgets use, carried along so they show in another project.
    #[serde(default)]
    pub components: Vec<Component>,
    /// The theme of the project it came from, for its preview (added to a project, it takes that
    /// project's theme, as the original's templates do).
    #[serde(default)]
    pub theme: Option<Theme>,
}

impl Item {
    /// A fresh copy of the template's page, with new ids and the given name.
    pub fn page(&self, name: &str) -> Option<Page> {
        let Content::Page(page) = &self.content else { return None };
        let mut page = page.clone();
        page.id = new_id();
        page.root = page.root.cloned_fresh();
        if let Some(bar) = page.app_bar.as_mut() { if bar.title == page.name { bar.title = name.into(); } }
        page.name = name.into();
        page.route = route_for(name);
        Some(page)
    }

    /// A fresh copy of the template's widget tree.
    pub fn node(&self) -> Option<Node> {
        match &self.content {
            Content::Node(n) => Some(n.cloned_fresh()),
            Content::Page(p) => Some(p.root.cloned_fresh()),
            Content::Project(_) => None,
        }
    }

    /// A fresh project from an app template, named `name`.
    pub fn project(&self, name: &str) -> Option<Project> {
        let Content::Project(p) = &self.content else { return None };
        let mut p = p.clone();
        p.name = name.into();
        p.package_name = package_for(name);
        for page in p.pages.iter_mut() { page.root = page.root.cloned_fresh(); }
        for c in p.components.iter_mut() { c.root = c.root.cloned_fresh(); }
        Some(p)
    }

    /// Adds the components the template uses to a project that doesn't have them yet.
    pub fn bring_components(&self, project: &mut Project) {
        for c in &self.components {
            if project.components.iter().all(|have| have.id != c.id) { project.components.push(c.clone()); }
        }
    }
}

/// The components a tree uses (and the ones those use), from a project.
fn used_components(project: &Project, roots: &[&Node]) -> Vec<Component> {
    let mut ids: Vec<u64> = vec![];
    let mut queue: Vec<Node> = roots.iter().map(|n| (*n).clone()).collect();
    while let Some(n) = queue.pop() {
        n.walk(&mut |x| {
            if x.kind == Kind::ComponentRef && !ids.contains(&x.props.component()) {
                ids.push(x.props.component());
                if let Some(c) = project.components.iter().find(|c| c.id == x.props.component()) { queue.push(c.root.clone()); }
            }
        });
    }
    project.components.iter().filter(|c| ids.contains(&c.id)).cloned().collect()
}

// ---------------------------------------------------------------- in the editor

type Cache = (Option<std::time::SystemTime>, Option<std::time::SystemTime>, std::sync::Arc<Vec<Item>>);
static CACHE: std::sync::Mutex<Option<Cache>> = std::sync::Mutex::new(None);
static PREVIEWS: std::sync::Mutex<Option<std::collections::HashMap<String, std::sync::Arc<Project>>>> = std::sync::Mutex::new(None);

/// The catalog, read again only when the person's library files change.
pub fn cached() -> std::sync::Arc<Vec<Item>> {
    let modified = |p: PathBuf| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let stamps = (modified(library_file()), modified(crate::editor::left::widget_templates::file()));
    let mut cache = CACHE.lock().unwrap();
    match cache.as_ref() {
        Some((a, b, items)) if (*a, *b) == stamps => items.clone(),
        _ => {
            let items = std::sync::Arc::new(catalog());
            *cache = Some((stamps.0, stamps.1, items.clone()));
            *PREVIEWS.lock().unwrap() = None;
            items
        }
    }
}

/// The template with this id.
pub fn by_id(id: &str) -> Option<Item> { cached().iter().find(|i| i.id == id).cloned() }

/// The project a template's preview is drawn with: an app's own, else the open project's theme
/// with the components the template carries.
fn preview_project(item: &Item, theme: &Theme) -> std::sync::Arc<Project> {
    let mut previews = PREVIEWS.lock().unwrap();
    previews.get_or_insert_with(Default::default).entry(item.id.clone()).or_insert_with(|| {
        std::sync::Arc::new(match &item.content {
            Content::Project(p) => p.clone(),
            _ => { let mut p = project_from_template("Blank", "Preview"); p.theme = item.theme.clone().unwrap_or_else(|| theme.clone()); p.components = item.components.clone(); p }
        })
    }).clone()
}

/// A template drawn in `area`: an app's start page, a page at phone width, a widget tree
/// scaled to fit.
pub fn draw_preview(painter: &egui::Painter, area: egui::Rect, item: &Item, theme: &Theme, time: f64) {
    let project = preview_project(item, theme);
    let painter = painter.with_clip_rect(area.intersect(painter.clip_rect()));
    let runtime = crate::editor::canvas::editor_runtime(&project);
    match &item.content {
        Content::Project(p) => crate::studio::dialogs::thumbnail(&painter, area, p, time),
        Content::Page(page) => {
            let mut r = crate::render::Renderer::new(&project, &runtime, painter.clone(), false, area.width() / 390.0, false, 0.0);
            painter.rect_filled(area, 4, match page.background { ColorRef::None => r.tc("Primary Background"), ref c => r.color(c) });
            r.draw(&page.root, area, 0);
        }
        Content::Node(node) => {
            let mut r = crate::render::Renderer::new(&project, &runtime, painter.clone(), false, 1.0, false, 0.0);
            painter.rect_filled(area, 4, r.tc("Primary Background"));
            let natural = r.size(node, 360.0, f32::INFINITY);
            let scale = ((area.width() - 16.0) / natural.x.max(1.0)).min((area.height() - 16.0) / natural.y.max(1.0)).min(1.0);
            r.s = scale;
            let size = r.size(node, 360.0 * scale, f32::INFINITY);
            r.draw(node, egui::Rect::from_center_size(area.center(), size), 0);
        }
    }
}

/// A template's main component (for "New Component" from a component template): a copy named
/// `name`, with the components it uses added to the project.
pub fn new_component(item: &Item, project: &mut Project, name: &str) -> Option<u64> {
    let Content::Node(node) = &item.content else { return None };
    let main = item.components.iter().find(|c| node.kind == Kind::ComponentRef && c.id == node.props.component())?;
    for c in item.components.iter().filter(|c| c.id != main.id) {
        if project.components.iter().all(|have| have.id != c.id) { project.components.push(c.clone()); }
    }
    let copy = Component { id: new_id(), name: name.into(), root: main.root.cloned_fresh() };
    let id = copy.id;
    project.components.push(copy);
    Some(id)
}

// ---------------------------------------------------------------- built in

static STARTERS: std::sync::OnceLock<Vec<Item>> = std::sync::OnceLock::new();

/// The starter apps and page templates that come with the app.
pub fn built_in() -> &'static [Item] {
    STARTERS.get_or_init(|| {
        let item = |kind, name: &str, description: &str, content| Item { id: format!("{BUILT_IN}:{}:{name}", ItemKind::label(kind)), name: name.into(), kind, source: BUILT_IN.into(), group: BUILT_IN.into(), description: description.into(), content, components: vec![], theme: None };
        let mut all: Vec<Item> = PROJECT_TEMPLATES.iter().filter(|t| **t != "Blank").map(|t| item(ItemKind::App, t, "A starter app that comes with FullApp.", Content::Project(project_from_template(t, t)))).collect();
        all.extend(PAGE_TEMPLATES.iter().filter(|t| **t != "Blank").map(|t| item(ItemKind::Page, t, "A page template that comes with FullApp.", Content::Page(page_from_template(t, t)))));
        all
    })
}

// ---------------------------------------------------------------- the person's library

/// Where the person's templates live: beside the projects folder, for every project.
pub fn library_file() -> PathBuf {
    crate::studio::projects_dir().parent().map(Path::to_path_buf).unwrap_or_else(crate::studio::projects_dir).join("template-library.json")
}

pub fn load_library(path: &Path) -> Vec<Item> {
    let items: Vec<Item> = std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str::<Vec<Item>>(&t).ok()).unwrap_or_default();
    // Ids made from now on stay clear of the ones the templates carry.
    for item in &items {
        match &item.content {
            Content::Project(p) => bump_ids(p),
            other => {
                let mut p = Project::blank("");
                p.components = item.components.clone();
                match other { Content::Page(page) => p.pages = vec![page.clone()], Content::Node(n) => p.pages[0].root = n.clone(), Content::Project(_) => {} }
                bump_ids(&p);
            }
        }
    }
    items
}

fn store_library(path: &Path, items: &[Item]) -> Result<(), String> {
    let text = serde_json::to_string(items).map_err(|e| e.to_string())?;
    if let Some(parent) = path.parent() { std::fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
    std::fs::write(path, text).map_err(|e| e.to_string())
}

/// The person's library: what they imported or saved, and the widget blocks saved with "Save as
/// Template".
pub fn library() -> Vec<Item> {
    let mut items = load_library(&library_file());
    items.extend(crate::editor::left::widget_templates::list().into_iter().map(|t| Item {
        id: format!("{MINE}:Saved:{}", t.name), name: t.name, kind: ItemKind::Element, source: MINE.into(), group: "Saved blocks".into(),
        description: "Saved with Save as Template.".into(), content: Content::Node(t.node), components: vec![], theme: None,
    }));
    items
}

/// Every template: the person's first, then the built-in ones.
pub fn catalog() -> Vec<Item> {
    let mut all = library();
    all.extend(built_in().iter().cloned());
    all
}

/// The sources the galleries offer as filters, with "All" first.
pub fn sources() -> [&'static str; 4] { ["All", FROM_FLUTTERFLOW, MINE, BUILT_IN] }

/// Templates of one kind from a source ("All" for any) whose name, group or description holds
/// the query.
pub fn find(items: &[Item], kind: ItemKind, source: &str, query: &str) -> Vec<Item> {
    let q = query.trim().to_lowercase();
    items.iter().filter(|i| i.kind == kind && (source == "All" || i.source == source))
        .filter(|i| q.is_empty() || i.name.to_lowercase().contains(&q) || i.group.to_lowercase().contains(&q) || i.description.to_lowercase().contains(&q))
        .cloned().collect()
}

fn unique_name(items: &[Item], kind: ItemKind, base: &str) -> String {
    (1..).map(|i| if i == 1 { base.to_string() } else { format!("{base} {i}") })
        .find(|n| !items.iter().any(|t| t.kind == kind && t.name.eq_ignore_ascii_case(n))).unwrap_or_else(|| base.to_string())
}

fn add(items: &mut Vec<Item>, mut item: Item) -> String {
    item.name = unique_name(items, item.kind, item.name.trim());
    item.id = format!("{}:{}:{}:{}", item.source, item.kind.label(), item.group, item.name);
    let name = item.name.clone();
    items.push(item);
    name
}

/// Saves one of the person's pages, components or widget trees as a template of theirs.
pub fn save_to(path: &Path, project: &Project, kind: ItemKind, name: &str, description: &str, content: Content) -> Result<String, String> {
    let components = match &content {
        Content::Page(p) => used_components(project, &[&p.root]),
        Content::Node(n) => used_components(project, &[n]),
        Content::Project(_) => vec![],
    };
    let mut items = load_library(path);
    let name = add(&mut items, Item { id: String::new(), name: name.into(), kind, source: MINE.into(), group: project.name.clone(), description: description.into(), content, components, theme: Some(project.theme.clone()) });
    store_library(path, &items)?;
    Ok(name)
}

pub fn save(project: &Project, kind: ItemKind, name: &str, description: &str, content: Content) -> Result<String, String> {
    save_to(&library_file(), project, kind, name, description, content)
}

/// Removes one of the person's templates.
pub fn remove_from(path: &Path, id: &str) -> Result<(), String> {
    let mut items = load_library(path);
    items.retain(|i| i.id != id);
    store_library(path, &items)
}

/// What importing a FlutterFlow archive added.
#[derive(Clone, Debug, Default)]
pub struct Imported {
    pub report: crate::import::flutterflow::Report,
    pub added: usize,
}

/// Adds a project exported from FlutterFlow ("Download Project YAMLs") to the library: the app
/// itself, each page and each component, carrying the components they use. A project imported
/// again replaces its earlier templates.
pub fn import_flutterflow_into(library: &Path, archive: &Path) -> Result<Imported, String> {
    let files = crate::import::flutterflow::read_archive(archive)?;
    let (project, report) = crate::import::flutterflow::project_from_at(&files, Some(archive))?;
    let group = project.name.clone();
    let mut items = load_library(library);
    items.retain(|i| !(i.source == FROM_FLUTTERFLOW && i.group == group));
    let before = items.len();
    let from = format!("From the FlutterFlow project {group}.");
    let item = |kind, name: &str, description: &str, content, components| Item { id: String::new(), name: name.into(), kind, source: FROM_FLUTTERFLOW.into(), group: group.clone(), description: description.into(), content, components, theme: Some(project.theme.clone()) };
    add(&mut items, item(ItemKind::App, &group, &format!("{from} {} pages, {} components.", report.pages, report.components), Content::Project(project.clone()), vec![]));
    for page in &project.pages {
        let description = if page.description.trim().is_empty() { from.clone() } else { format!("{} {from}", page.description.trim()) };
        add(&mut items, item(ItemKind::Page, &page.name, &description, Content::Page(page.clone()), used_components(&project, &[&page.root])));
    }
    for c in &project.components {
        let description = if c.root.inspector.description.trim().is_empty() { from.clone() } else { format!("{} {from}", c.root.inspector.description.trim()) };
        let mut root = c.root.clone();
        // Placed in a page, the component is an instance of itself, its parameters at their defaults.
        let mut uses = used_components(&project, &[&root]);
        uses.push(c.clone());
        root = Node::new(Kind::ComponentRef).with(|p| *p.component_mut() = c.id);
        root.name = c.name.clone();
        add(&mut items, item(ItemKind::Component, &c.name, &description, Content::Node(root), uses));
    }
    let added = items.len() - before;
    store_library(library, &items)?;
    Ok(Imported { report, added })
}

pub fn import_flutterflow(archive: &Path) -> Result<Imported, String> {
    import_flutterflow_into(&library_file(), archive)
}

/// A template file to share: some of the person's templates, as JSON.
pub fn export_to(path: &Path, items: &[Item]) -> Result<usize, String> {
    let text = serde_json::to_string(items).map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|e| e.to_string())?;
    Ok(items.len())
}

/// Adds the templates of a file saved by `export_to` to the library; returns how many.
pub fn import_file_into(library: &Path, file: &Path) -> Result<usize, String> {
    let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    let incoming: Vec<Item> = serde_json::from_str(&text).map_err(|_| "This file isn't a template file saved by this app.".to_string())?;
    let mut items = load_library(library);
    let count = incoming.len();
    for mut item in incoming {
        if item.source == BUILT_IN { item.source = MINE.into(); }
        add(&mut items, item);
    }
    store_library(library, &items)?;
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("fullapp-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_flutterflow_archive_becomes_an_app_its_pages_and_components() {
        let dir = temp("ff-library");
        let library = dir.join("library.json");
        let mut original = project_from_template("Travel App", "Round Trip");
        // A component used by a page, to see it carried along.
        let card = Component { id: new_id(), name: "PlaceCard".into(), root: Node::new(Kind::Container) };
        original.pages[0].root.children.push(Node::new(Kind::ComponentRef).with(|p| *p.component_mut() = card.id));
        original.components.push(card);
        let archive = dir.join("round-trip_yamls.zip");
        std::fs::write(&archive, crate::export::project_yaml::zip(&crate::export::project_yaml::files(&original))).unwrap();
        let imported = import_flutterflow_into(&library, &archive).unwrap();
        let items = load_library(&library);
        assert_eq!(imported.added, 1 + original.pages.len() + original.components.len());
        assert_eq!(items.iter().filter(|i| i.kind == ItemKind::Page).count(), original.pages.len());
        let first = items.iter().find(|i| i.kind == ItemKind::Page && i.name == original.pages[0].name).unwrap();
        assert!(first.components.iter().any(|c| c.name == "PlaceCard"));
        // Importing again replaces, doesn't duplicate.
        import_flutterflow_into(&library, &archive).unwrap();
        assert_eq!(load_library(&library).len(), items.len());
        let app = items.iter().find(|i| i.kind == ItemKind::App).unwrap().project("Copy").unwrap();
        assert_eq!(app.pages.len(), original.pages.len());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_library_saves_exports_and_imports() {
        let dir = temp("library");
        let library = dir.join("library.json");
        let project = project_from_template("Blank", "Mine");
        let node = Node::new(Kind::Button);
        assert_eq!(save_to(&library, &project, ItemKind::Element, "Buy", "", Content::Node(node.clone())).unwrap(), "Buy");
        assert_eq!(save_to(&library, &project, ItemKind::Element, "Buy", "", Content::Node(node)).unwrap(), "Buy 2");
        let file = dir.join("share.json");
        assert_eq!(export_to(&file, &load_library(&library)).unwrap(), 2);
        assert_eq!(import_file_into(&library, &file).unwrap(), 2);
        let names: Vec<String> = load_library(&library).into_iter().map(|i| i.name).collect();
        assert_eq!(names, ["Buy", "Buy 2", "Buy 3", "Buy 2 2"]);
        let id = load_library(&library)[0].id.clone();
        remove_from(&library, &id).unwrap();
        assert_eq!(load_library(&library).len(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

pub mod import;
pub mod template_page;
pub mod test_live;
