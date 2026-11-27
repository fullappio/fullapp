//! The local marketplace's templates imported by FullApp itself, from the catalogue snapshot (`catalog.json`) and
//! the templates' sources (`templates/<id>.pbtxt`), without network once the media are cached:
//!
//! 1. `proto`: the source (FlutterFlow's project proto, serialized) read as FlutterFlow's JSON of it, with the
//!    schema learned from the templates (`learn`, `schema.json`);
//! 2. `migrate` and `logic`: the old fields (`legacy…`) of the widgets, theme, components, state, actions and backend
//!    brought to the current format, as FlutterFlow's editor does when it opens a project;
//! 3. `files`: the result as the files of « Download Project YAMLs », with the components the template uses from
//!    its libraries (themselves templates of the catalogue);
//! 4. `ff_import::marketplace_project_at` reads them as « Clone for Free » and Test Live do; `assets` keeps the
//!    templates' pictures, animations and fonts in the cache it reads them from.
//!
//! `catalog` gives the Templates page its listings; `update` brings the folder up to date from the marketplace itself
//! (its catalogue, the free templates' sources, the listings' pictures, and their checks).

pub mod assets;
pub mod catalog;
pub mod files;
pub mod json;
pub mod learn;
pub mod logic;
pub mod migrate;
pub mod parity;
pub mod proto;
pub mod update;

use files::Item;
use json::J;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

/// The sources a marketplace folder holds: the templates the catalogue gives for free and whose source is there.
pub struct Sources {
    root: PathBuf,
    items: HashMap<String, Item>,
    /// The templates whose source is here, in the catalogue's order.
    order: Vec<String>,
    /// The libraries by their project's name (dependencies.yaml names them so), in the catalogue's order.
    libraries: OnceLock<HashMap<String, String>>,
}

/// Whether a catalogue listing is given for free.
pub fn is_free(item: &serde_json::Value) -> bool {
    item.get("price_cents").is_none_or(|p| p.is_null() || p.as_f64() == Some(0.0))
}

impl Sources {
    /// The sources of `root` (a `marketplace-local` folder), read once per change of its catalogue.
    pub fn of(root: &Path) -> Result<Arc<Sources>, String> {
        static CACHE: OnceLock<Mutex<HashMap<PathBuf, (std::time::SystemTime, Arc<Sources>)>>> = OnceLock::new();
        let catalog = root.join("catalog.json");
        let modified = std::fs::metadata(&catalog).and_then(|m| m.modified()).map_err(|e| format!("{}: {e}", catalog.display()))?;
        let cache = CACHE.get_or_init(Default::default);
        if let Some((when, sources)) = cache.lock().unwrap().get(root) {
            if *when == modified {
                return Ok(sources.clone());
            }
        }
        let items = catalog::raw_items(root)?;
        let sources = Arc::new(Sources::from_items(root, &items));
        cache.lock().unwrap().insert(root.to_path_buf(), (modified, sources.clone()));
        Ok(sources)
    }

    /// The sources among `items` (the catalogue's listings) whose `templates/<id>.pbtxt` is in `root`.
    pub fn from_items(root: &Path, items: &[serde_json::Value]) -> Sources {
        let mut out = HashMap::new();
        let mut order = vec![];
        for item in items {
            let Some(id) = item.get("objectID").and_then(|v| v.as_str()) else { continue };
            if !is_free(item) || !catalog::valid_id(id) || !root.join(format!("templates/{id}.pbtxt")).is_file() {
                continue;
            }
            let text = |k: &str| item.get(k).and_then(|v| v.as_str()).map(str::to_string);
            order.push(id.to_string());
            out.insert(id.to_string(), Item {
                id: id.to_string(),
                name: text("name").unwrap_or_default(),
                kind: text("type").unwrap_or_default(),
                template_type: text("template_type"),
                project_proto: item.get("is_storing_project_proto").and_then(|v| v.as_bool()) == Some(true),
            });
        }
        Sources { root: root.to_path_buf(), items: out, order, libraries: OnceLock::new() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The templates whose source is here, in the catalogue's order.
    pub fn ids(&self) -> &[String] {
        &self.order
    }

    pub fn item(&self, id: &str) -> Option<&Item> {
        self.items.get(id)
    }

    /// Template `id`'s source, read as FlutterFlow's JSON of it.
    pub fn decoded(&self, id: &str) -> Result<J, String> {
        let item = self.item(id).ok_or_else(|| format!("{id} isn't a template of this marketplace folder."))?;
        let bytes = std::fs::read(self.root.join(format!("templates/{id}.pbtxt"))).map_err(|e| format!("{id}: {e}"))?;
        proto::decode(&bytes, item.schema())
    }

    /// The library project named `name` (as a project's dependencies.yaml names it), decoded.
    pub fn library(&self, name: Option<&J>) -> Option<J> {
        let name = name?.as_str()?;
        let id = self.libraries.get_or_init(|| self.library_names()).get(name)?.clone();
        self.decoded(&id).ok()
    }

    fn library_names(&self) -> HashMap<String, String> {
        let mut out = HashMap::new();
        for id in self.ids() {
            let item = &self.items[id];
            if item.kind != "LIBRARY" || item.schema() != "FFProject" {
                continue;
            }
            let Ok(bytes) = std::fs::read(self.root.join(format!("templates/{id}.pbtxt"))) else { continue };
            if let Some(name) = proto::root_text(&bytes, "FFProject", "name").filter(|n| !n.is_empty()) {
                out.entry(name).or_insert_with(|| id.clone());
            }
        }
        out
    }

    /// Template `id` as the files of « Download Project YAMLs », migrated.
    pub fn files(&self, id: &str) -> Result<BTreeMap<String, String>, String> {
        let item = self.item(id).ok_or_else(|| format!("{id} isn't a template of this marketplace folder."))?.clone();
        let data = self.decoded(id)?;
        Ok(files::project_files(data, &item, &|name| self.library(name)))
    }
}

/// How an import gets the media its template misses from the cache.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Media {
    /// Fetched first, when the network allows (« Clone for Free », Test Live).
    Fetch,
    /// Read from the cache only (the benches: the same figures on every run).
    Cached,
}

/// Template `id` of the marketplace folder `root` read as a FullApp project, as « Clone for Free » and Test Live
/// import it: its pictures, animations and fonts from the media cache (`<root>/template-assets`, else
/// `$FULLAPP_TEMPLATE_ASSETS`), those missing fetched first when `media` says so (`assets`).
pub fn import(root: &Path, id: &str, media: Media) -> Result<(crate::core::model::Project, crate::import::flutterflow::Report), String> {
    let sources = Sources::of(root)?;
    let item = sources.item(id).ok_or_else(|| format!("{id} isn't a template of this marketplace folder."))?.clone();
    let data = sources.decoded(id)?;
    let cache = assets::cache_dir(root);
    if let (Some(cache), Media::Fetch, true) = (&cache, media, assets::may_download()) {
        let wanted = assets::template_references(&sources, id, &data);
        let _ = assets::fetch_missing(cache, &wanted, &assets::Fetch::default(), false, &|_, _, _| {});
    }
    let files = files::project_files(data, &item, &|name| sources.library(name));
    crate::import::flutterflow::marketplace_project_at(&files, cache.as_deref().filter(|c| c.join("index.json").is_file()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    fn fixtures() -> PathBuf {
        crate::repo::root().join("module/build/core/src/marketplace/import/fixture")
    }

    /// Templates of every kind the marketplace holds (an old page and its NavBar, a library of code alone, an app
    /// taking components from a library, old bindings by field number, old actions, undeclared local state, an app
    /// with API calls, collections and translations): their files are those the former Python chain wrote
    /// (`expected.json`, the first 16 hex digits of each file's SHA-256), as the 629 templates were checked to be.
    #[test]
    fn the_fixtures_give_the_files_the_former_chain_wrote() {
        let sources = Sources::of(&fixtures()).unwrap();
        let expected: BTreeMap<String, BTreeMap<String, String>> =
            serde_json::from_str(&std::fs::read_to_string(fixtures().join("expected.json")).unwrap()).unwrap();
        for (id, files) in &expected {
            let ours: BTreeMap<String, String> = sources.files(id).unwrap().into_iter().filter(|(p, _)| !parity::ADDED.iter().any(|a| p.starts_with(a)))
                .map(|(path, text)| (path, catalog::hex(&Sha256::digest(text.as_bytes()))[..16].to_string())).collect();
            assert_eq!(&ours, files, "{id}");
            let (project, report) = crate::import::flutterflow::marketplace_project(&sources.files(id).unwrap()).unwrap();
            assert!(report.pages + report.components > 0 || !project.custom_code.is_empty(), "{id} imported empty");
        }
    }

    #[test]
    fn a_template_is_read_from_its_source_with_its_library() {
        let sources = Sources::of(&fixtures()).unwrap();
        // « Translate using Groq » takes its components from the « tkqf… » library, whose project the folder holds.
        let files = sources.files("OlD5kSHOCZqUZHAj6eS0").unwrap();
        let ours = sources.decoded("OlD5kSHOCZqUZHAj6eS0").unwrap();
        let components = files.keys().filter(|k| k.starts_with("component/id-") && k.matches('/').count() == 1).count();
        assert!(components > ours.get("componentKeys").map(J::items).map(<[J]>::len).unwrap_or(0));
        assert_eq!(sources.item("Swc1cs83qkMvJjHGawqx").unwrap().schema(), "FFWidgetClass");
        assert_eq!(sources.item("ESwTcVpODKa512tri9AE").unwrap().schema(), "FFCustomCode");
        let listings = catalog::listings(&fixtures()).unwrap();
        assert!(listings.iter().all(|l| l["available"] == serde_json::json!(true)));
    }

    /// The custom code's own files and a library's Library Values are written too (the former chain left them out).
    #[test]
    fn custom_code_files_and_library_values_are_written() {
        let data = json::loads(r#"{"name": "L", "customCode": {"customCodeFiles": {"customCodeFiles": [
            {"code": "class A {}", "identifier": {"name": "a.dart", "key": "k1"}, "folderKey": ""}]}},
            "appSettings": {"librarySettings": {"libraryParameters": [{"identifier": {"name": "appName", "key": "v1"},
            "dataType": {"scalarType": "String"}}]}}}"#).unwrap();
        let item = Item { id: "x".into(), name: "L".into(), kind: "LIBRARY".into(), template_type: None, project_proto: true };
        let files = files::project_files(data, &item, &|_| None);
        assert!(files["custom-code-files/id-k1.yaml"].contains("class A {}"));
        assert!(files["library-values.yaml"].contains("appName"));
    }
}
