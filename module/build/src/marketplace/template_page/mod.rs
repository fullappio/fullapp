use crate::dashboard::Palette;
use crate::studio::FlowApp;
use crate::{studio::{projects_dir, Editing, LeftTab}, import::flutterflow as ff_import, core::model::{ImageFit, Project}};
use egui::{vec2, Align2, FontId, Sense, Stroke, StrokeKind, Ui};
use serde::Deserialize;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    thread::JoinHandle,
    time::Duration,
};

mod browse;
mod detail;
mod update;
const PAGE_SIZE: usize = 18;

#[derive(Deserialize)]
struct Listing {
    id: String,
    name: String,
    kind: String,
    category: String,
    price: Option<u64>,
    description: String,
    available: bool,
    #[serde(default)]
    starter: bool,
    #[serde(default)]
    featured: bool,
    #[serde(default)]
    platforms: Vec<String>,
    #[serde(default)]
    features: Vec<String>,
    #[serde(default)]
    services: Vec<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    objects: std::collections::BTreeMap<String, usize>,
    #[serde(default)]
    ratings: Ratings,
    #[serde(default)]
    downloads: usize,
    #[serde(default)]
    version: Option<u32>,
    #[serde(default)]
    updated: String,
    #[serde(default)]
    demo: String,
    #[serde(default)]
    documentation: String,
    #[serde(default)]
    instructions: String,
    #[serde(default)]
    images: Vec<PathBuf>,
    /// How many of `images` are the cover and gallery photos; the rest are screenshots.
    #[serde(default)]
    gallery: usize,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Ratings {
    avg_rating: f64,
    total_count: u64,
    five_count: u64,
    four_count: u64,
    three_count: u64,
    two_count: u64,
    one_count: u64,
}

impl Listing {
    fn kind_label(&self) -> &str {
        match self.kind.as_str() {
            "SAMPLE_APP" => "App",
            "LIBRARY" => "Library",
            "TEMPLATE" => "Page / component",
            _ => &self.kind,
        }
    }

    fn price_label(&self) -> String {
        if self.available {
            "Free".into()
        } else if let Some(cents) = self.price {
            format!("${:.2}", cents as f64 / 100.0)
        } else {
            "Listing".into()
        }
    }
}

struct Catalog {
    root: PathBuf,
    listings: Vec<Listing>,
}

impl Catalog {
    /// The catalogue of the marketplace folder `root`: its snapshot of the published listings (`catalog.json`), the
    /// free ones with their source in `templates/` importable (crate::marketplace::import::catalog).
    fn read(root: &Path) -> Result<Self, String> {
        let listings = crate::marketplace::import::catalog::listings(root)?
            .into_iter()
            .map(serde_json::from_value::<Listing>)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        if listings
            .iter()
            .any(|l| !crate::marketplace::import::catalog::valid_id(&l.id))
        {
            return Err("Invalid marketplace item identifier".into());
        }
        Ok(Self {
            root: root.to_owned(),
            listings,
        })
    }

    /// The marketplace folder: the one chosen, else the one in FullApp's data, beside the app, or in the sources.
    fn root() -> Option<PathBuf> {
        let support = crate::brand::data_dir();
        let saved = std::fs::read_to_string(support.join("marketplace-path"))
            .ok()
            .map(PathBuf::from);
        let bundled = std::env::current_exe()
            .ok()
            .and_then(|p| Some(p.parent()?.parent()?.join("Resources/marketplace-local")));
        let roots = [
            saved,
            Some(support.join("marketplace-local")),
            bundled,
            Some(crate::repo::root().join("marketplace-local")),
        ];
        roots.into_iter().flatten().find(|root| root.join("catalog.json").is_file() && root.join("templates").is_dir())
    }

    fn locate() -> Result<Self, String> {
        match Self::root() {
            Some(root) => Self::read(&root),
            None => Err("Choose the marketplace-local folder to load the catalog.".into()),
        }
    }
}

/// The marketplace folder found as the Templates page finds it (Test Live's instance, when not given one).
pub(crate) fn catalog_root() -> Option<PathBuf> {
    Catalog::root()
}

/// The name of template `id` in the catalogue of `root`.
pub(crate) fn listing_name(root: &Path, id: &str) -> Option<String> {
    let catalog = Catalog::read(root).ok()?;
    catalog.listings.into_iter().find(|l| l.id == id).map(|l| l.name)
}

type Imported = Result<(Project, ff_import::Report), String>;

/// Template `id` of the marketplace folder `root` read as a FullApp project (Clone for Free, Test Live): its source
/// decoded and migrated by FullApp (crate::marketplace::import), the media it misses from the cache fetched first.
pub(crate) fn import(root: &Path, id: &str) -> Imported {
    crate::marketplace::import::import(root, id, crate::marketplace::import::Media::Fetch)
}

/// An archive of « Download Project YAMLs » files read as a marketplace template (`--local-backend export`).
pub(crate) fn import_archive(path: &Path) -> Imported {
    let files = ff_import::read_archive(path)?;
    let cache = std::env::var_os("FULLAPP_TEMPLATE_ASSETS").map(PathBuf::from);
    ff_import::marketplace_project_at(&files, cache.as_deref())
}

#[derive(Default)]
pub(crate) struct State {
    catalog: Option<Result<Arc<Catalog>, String>>,
    query: String,
    kind: String,
    section: String,
    platform: String,
    feature: String,
    detail_tab: usize,
    page: usize,
    selected: Option<usize>,
    importing: Option<JoinHandle<Imported>>,
    error: String,
    /// The Test Live windows started from here, by template: true while each runs.
    test_live: std::collections::HashMap<String, Arc<crate::marketplace::test_live::Instance>>,
    /// The custom Flutter SDK of Local Run, handed to Test Live.
    flutter_sdk: String,
    /// « Update marketplace » running, and its last report (or why it failed).
    update: Option<update::Job>,
    update_result: Option<Result<String, String>>,
}

impl State {
    pub(crate) fn detail_id(&self) -> Option<usize> {
        self.selected
    }

    /// Clears the catalogue's search and filters and shows `section`.
    fn reset(&mut self, section: &str) {
        self.query.clear();
        self.kind.clear();
        self.platform.clear();
        self.feature.clear();
        self.section = section.into();
        self.page = 0;
    }
}

pub(crate) fn show(app: &mut FlowApp, ui: &mut Ui, p: Palette) {
    app.dashboard.marketplace.flutter_sdk.clone_from(&app.local.custom_sdk);
    let state = &mut app.dashboard.marketplace;
    update::poll(state);
    let catalog = state
        .catalog
        .get_or_insert_with(|| Catalog::locate().map(Arc::new))
        .clone();
    match catalog {
        Ok(catalog) if app.dashboard.page == crate::dashboard::Page::TemplateDetail => {
            if let Some(item) = state.selected.and_then(|i| catalog.listings.get(i)) {
                let nav = detail::draw(state, ui, p, &catalog, item);
                let browse = !matches!(nav, detail::Nav::Stay | detail::Nav::Projects);
                match nav {
                    detail::Nav::Stay | detail::Nav::Back => {}
                    detail::Nav::Projects => app.dashboard.page = crate::dashboard::Page::Projects,
                    detail::Nav::Home => state.reset(""),
                    detail::Nav::Apps => {
                        state.reset("All");
                        state.kind = "SAMPLE_APP".into();
                    }
                    detail::Nav::Libraries => {
                        state.reset("All");
                        state.kind = "LIBRARY".into();
                    }
                    detail::Nav::Search(tag) => {
                        state.reset("All");
                        state.query = tag;
                    }
                }
                if browse {
                    app.dashboard.page = crate::dashboard::Page::Templates;
                }
            } else {
                app.dashboard.page = crate::dashboard::Page::Templates;
            }
        }
        Ok(catalog) => match browse::draw(state, ui, p, &catalog) {
            browse::Destination::Item(index) => {
                state.selected = Some(index);
                state.detail_tab = 0;
                state.error.clear();
                app.dashboard.page = crate::dashboard::Page::TemplateDetail;
            }
            browse::Destination::Personal => app.dashboard.personal_templates = true,
            browse::Destination::Stay => {}
        },
        Err(message) => {
            ui.add_space(88.0);
            ui.label(message);
            // No marketplace folder yet: FullApp can make one in its data from the marketplace itself.
            let fresh = crate::brand::data_dir().join("marketplace-local");
            update::bar(state, ui, p, Some(&fresh), "Download the marketplace");
            if ui.button("Choose marketplace folder…").clicked() {
                if let Some(path) = crate::studio::file_dialog::FileDialog::new().pick_folder() {
                    let result = Catalog::read(&path);
                    if result.is_ok() {
                        if let Err(e) = std::fs::write(
                            crate::brand::data_dir().join("marketplace-path"),
                            path.to_string_lossy().as_bytes(),
                        ) {
                            ui.label(e.to_string());
                        }
                    }
                    state.catalog = Some(result.map(Arc::new));
                }
            }
        }
    }
    if state
        .importing
        .as_ref()
        .is_some_and(|job| job.is_finished())
    {
        let result = state
            .importing
            .take()
            .unwrap()
            .join()
            .unwrap_or_else(|_| Err("The template importer stopped.".into()));
        match result {
            Err(e) => state.error = e,
            Ok((mut project, report)) => {
                // A clone keeps its own local data, apart from the template's Test Live and from other clones.
                crate::run::local_backend::fresh_namespace(&mut project);
                let stamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos();
                let path =
                    projects_dir().join(format!("marketplace-{stamp}-{}.json", std::process::id()));
                let component = if report.pages == 0 {
                    project.components.first().map(|c| c.id)
                } else {
                    None
                };
                let open_code =
                    report.pages == 0 && component.is_none() && !project.custom_code.is_empty();
                app.open_project(project, Some(path));
                if let Some(id) = component {
                    app.editing = Editing::Component(id);
                }
                if open_code {
                    app.left = LeftTab::CustomCode;
                }
                if app.save() {
                    app.toast(format!(
                        "Imported {} pages, {} components, {} actions ({} skipped)",
                        report.pages, report.components, report.actions, report.actions_skipped
                    ));
                }
            }
        }
    }
}

fn paint_cover(ui: &Ui, catalog: &Catalog, item: &Listing, rect: egui::Rect) {
    let Some(cover) = item.images.first() else { return };
    let Some(path) = thumbnail(&item.id, &catalog.root.join(cover)) else {
        ui.ctx().request_repaint_after(Duration::from_millis(250));
        return;
    };
    crate::render::media::paint(
        ui.painter(),
        &path.to_string_lossy(),
        rect,
        ImageFit::Cover,
        5.0,
    );
}

/// A listing's cover thumbnail, made in the background the first time (crate::marketplace::import::catalog::thumbnail):
/// None until it is there; the cover itself when it can't be made.
fn thumbnail(id: &str, cover: &Path) -> Option<PathBuf> {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    // By cover: a listing whose cover changed (« Update marketplace ») gets a new thumbnail.
    static MADE: OnceLock<Mutex<HashMap<PathBuf, Option<PathBuf>>>> = OnceLock::new();
    let made = MADE.get_or_init(Default::default);
    if let Some(done) = made.lock().unwrap().get(cover) {
        return done.clone();
    }
    made.lock().unwrap().insert(cover.to_path_buf(), None);
    let (id, cover) = (id.to_string(), cover.to_path_buf());
    let _ = std::thread::Builder::new().name("marketplace-thumbnail".into()).spawn(move || {
        let path = crate::marketplace::import::catalog::thumbnail(&id, &cover).unwrap_or_else(|| cover.clone());
        made.lock().unwrap().insert(cover, Some(path));
    });
    None
}
