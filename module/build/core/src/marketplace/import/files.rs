//! A migrated template as the files of FlutterFlow's « Download Project YAMLs » (what `ff_import` reads): its
//! details, pages and components (one file a widget, its tree's outline), theme, state, custom code, API calls,
//! data types, collections, translations, walkthroughs, plus `fullapp-marketplace.json` (which template) and
//! `fullapp-migration.json` (what the migration did, `migrate::Report`).

use super::json::{dumps, key_ref, obj, J, Obj};
use super::{logic, migrate};
use indexmap::IndexMap;
use std::collections::{BTreeMap, HashSet};

/// The catalogue's description of a template's source: its identifier, name, kind and how it was stored.
#[derive(Clone, Debug, Default)]
pub struct Item {
    pub id: String,
    pub name: String,
    /// SAMPLE_APP, LIBRARY or TEMPLATE.
    pub kind: String,
    /// PAGE or COMPONENT (a TEMPLATE's).
    pub template_type: Option<String>,
    /// Stored as a whole project (else, for the oldest ones, as the widget class or the custom code alone).
    pub project_proto: bool,
}

impl Item {
    /// The message its source is: FFProject, or for the oldest templates FFWidgetClass (a page or component) and
    /// FFCustomCode (a library of code).
    pub fn schema(&self) -> &'static str {
        match (self.project_proto, self.kind.as_str()) {
            (false, "TEMPLATE") => "FFWidgetClass",
            (false, "LIBRARY") => "FFCustomCode",
            _ => "FFProject",
        }
    }
}

fn identifier(value: &J, fallback: usize) -> String {
    let ident = value.get("identifier");
    let ident = ident.map(|i| if i.is_null() { &J::Null } else { i });
    ident.and_then(|i| i.get("key")).filter(|k| k.truthy())
        .or_else(|| ident.and_then(|i| i.get("name")).filter(|n| n.truthy()))
        .map(J::py_str).unwrap_or_else(|| fallback.to_string())
}

/// Python's `{k: v for k, v in d.items() if k not in skip}`.
fn without(d: &J, skip: &[&str]) -> J {
    J::Obj(d.as_obj().map(|o| o.iter().filter(|(k, _)| !skip.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect()).unwrap_or_default())
}

fn node_files(node: &J, directory: &str, files: &mut IndexMap<String, J>) -> J {
    let key = node["key"].py_str();
    let base = format!("{directory}/id-{key}");
    files.insert(format!("{base}.yaml"), without(node, &["children", "triggerActions"]));
    for (i, trigger) in node.get("triggerActions").map(J::items).unwrap_or(&[]).iter().enumerate() {
        files.insert(format!("{base}/trigger_actions/id-{i}.yaml"), trigger.clone());
    }
    let mut slots: IndexMap<Option<J>, String> = IndexMap::new();
    if let Some(map) = node.get("childPropertyMap").and_then(J::as_obj) {
        for (name, refs) in map {
            let keys = refs.get("keyRefs").map(J::items).unwrap_or(&[]).iter().map(|r| r.get("key").cloned())
                .chain(refs.get("legacyKeys").map(J::items).unwrap_or(&[]).iter().map(|k| Some(k.clone())));
            for r in keys.collect::<Vec<_>>() {
                slots.insert(r, name.clone());
            }
        }
    }
    let mut outline = Obj::new();
    outline.insert("key".into(), node["key"].clone());
    for child in node.get("children").map(J::items).unwrap_or(&[]) {
        let entry = node_files(child, directory, files);
        let mut slot = slots.get(&child.get("key").cloned()).cloned().filter(|s| !s.is_empty());
        if node.get("type").and_then(J::as_str) == Some("Scaffold") && slot.is_none() {
            // The Scaffold's other elements (FloatingActionButton, Drawer, EndDrawer) stay among its children.
            slot = match child.get("type").and_then(J::as_str) {
                Some("AppBar") => Some("appBar".into()),
                Some("FloatingActionButton" | "Drawer" | "EndDrawer") => None,
                _ => Some("body".into()),
            };
        }
        match slot {
            Some(s) if ["body", "appBar", "header", "collapsed", "expanded", "front", "back", "content", "title"].contains(&s.as_str()) && !outline.contains_key(&s) => {
                outline.insert(s, entry);
            }
            _ => {
                if let Some(J::Arr(children)) = Some(outline.entry("children".to_string()).or_insert_with(|| J::Arr(vec![]))) {
                    children.push(entry);
                }
            }
        }
    }
    J::Obj(outline)
}

/// The keys of the library widget classes a project uses (`componentClassKeyRef: {key, dependencyProjectId}`).
fn library_refs(value: &J, out: &mut HashSet<J>) {
    match value {
        J::Obj(o) => {
            if let Some(r) = o.get("componentClassKeyRef").filter(|r| r.is_obj()) {
                if r.get("dependencyProjectId").is_some_and(J::truthy) && r.get("key").is_some_and(J::truthy) {
                    out.insert(r["key"].clone());
                }
            }
            for v in o.values() {
                library_refs(v, out);
            }
        }
        J::Arr(a) => {
            for v in a {
                library_refs(v, out);
            }
        }
        _ => {}
    }
}

impl std::hash::Hash for J {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        dumps(self).hash(state)
    }
}

impl Eq for J {}

/// Whether a project calls a custom function or action of one of its libraries (`customFunction: {name, key,
/// projectId}` with the library's project).
fn library_code_refs(value: &J) -> bool {
    match value {
        J::Obj(o) => o.iter().any(|(k, v)| {
            (matches!(k.as_str(), "customFunction" | "customActionIdentifier") && v.get("projectId").is_some_and(J::truthy)) || library_code_refs(v)
        }),
        J::Arr(a) => a.iter().any(library_code_refs),
        _ => false,
    }
}

/// A reference to a component the clone now has is to its own.
fn localise(value: &mut J, added: &IndexMap<String, J>) {
    match value {
        J::Obj(o) => {
            for v in o.values_mut() {
                if let J::Obj(inner) = v {
                    if inner.get("key").and_then(J::as_str).is_some_and(|k| added.contains_key(k)) && inner.contains_key("dependencyProjectId") {
                        inner.shift_remove("dependencyProjectId");
                    }
                }
                localise(v, added);
            }
        }
        J::Arr(a) => {
            for v in a {
                localise(v, added);
            }
        }
        _ => {}
    }
}

fn names_of(entries: &J) -> HashSet<Option<J>> {
    entries.items().iter().map(|e| e.sub("identifier").get("name").cloned()).collect()
}

/// The components a project uses from its FlutterFlow libraries (dependencies.yaml), taken from the library's own
/// project when the local marketplace has it (« Legacy - Part 1 » uses ToggleButton's Container_xbopai9m): the
/// clone gets them as its own components, as FlutterFlow resolves them from the library. `libraries`: the decoded
/// library projects by their name.
pub fn library_classes(data: &mut J, libraries: &dyn Fn(Option<&J>) -> Option<J>) {
    let Some(d) = data.as_obj_mut() else { return };
    d.entry("widgetClasses".to_string()).or_insert_with(|| J::Obj(Obj::new()));
    let classes = d["widgetClasses"].clone();
    let mut wanted = HashSet::new();
    library_refs(&classes, &mut wanted);
    if let Some(c) = classes.as_obj() {
        for (k, w) in c {
            wanted.remove(&J::Str(k.clone()));
            if w.is_obj() {
                wanted.remove(w.sub("node").get("key").unwrap_or(&J::Null));
            }
        }
    }
    let deps: Vec<J> = d.get("dependencies").filter(|x| x.truthy()).map(J::items).unwrap_or(&[]).to_vec();
    let mut added: IndexMap<String, J> = IndexMap::new();
    for dep in &deps {
        let library = libraries(dep.get("name"));
        let lib_classes = library.as_ref().map(|l| l.sub("widgetClasses").clone()).unwrap_or(J::Null);
        for (key, widget) in lib_classes.as_obj().into_iter().flatten() {
            let root = widget.sub("node").get("key").filter(|k| k.truthy()).cloned().unwrap_or_else(|| J::Str(key.clone()));
            let root_key = root.py_str();
            if wanted.contains(&root) && !added.contains_key(&root_key) {
                added.insert(root_key, widget.clone());
            }
        }
    }
    // A custom function or action of a library called without any of its components (« Chat UI Kit »'s
    // getPreviousIndex, from « Utility Functions Library »): its code comes over all the same, as FlutterFlow resolves
    // the library's code for the project.
    let uses_code = d.values().any(library_code_refs);
    if !added.is_empty() || uses_code {
        if !added.is_empty() {
            if let Some(J::Obj(c)) = d.get_mut("widgetClasses") {
                for (k, w) in &added {
                    c.insert(k.clone(), w.clone());
                }
            }
            if let Some(J::Arr(keys)) = Some(d.entry("componentKeys".to_string()).or_insert_with(|| J::Arr(vec![]))) {
                keys.extend(added.keys().map(|k| J::Str(k.clone())));
            }
        }
        // With the library's custom code they draw with (ToggleButton's CustomRippleWidget) and its packages.
        let code = d.entry("customCode".to_string()).or_insert_with(|| J::Obj(Obj::new()));
        if let J::Obj(code) = code {
            for dep in &deps {
                let own = libraries(dep.get("name")).map(|l| l.sub("customCode").clone()).unwrap_or(J::Obj(Obj::new()));
                for field in ["customWidgets", "customActions", "customFunctions"] {
                    let names = names_of(code.get(field).unwrap_or(&J::Null));
                    let extra: Vec<J> = own.get(field).map(J::items).unwrap_or(&[]).iter().filter(|e| !names.contains(&e.sub("identifier").get("name").cloned())).cloned().collect();
                    if let Some(J::Arr(list)) = Some(code.entry(field.to_string()).or_insert_with(|| J::Arr(vec![]))) {
                        list.extend(extra);
                    }
                }
                let info = code.entry("pubspecPackageInfo".to_string()).or_insert_with(|| J::Obj(Obj::new()));
                let Some(info) = info.as_obj_mut() else { continue };
                let packages = info.entry("pubspecDependencies".to_string()).or_insert_with(|| J::Arr(vec![]));
                let J::Arr(packages) = packages else { continue };
                let known: HashSet<Option<J>> = packages.iter().map(|p| p.get("name").cloned()).collect();
                let theirs = own.sub("pubspecPackageInfo").get("pubspecDependencies").map(J::items).unwrap_or(&[]).to_vec();
                packages.extend(theirs.into_iter().filter(|p| !known.contains(&p.get("name").cloned())));
            }
        }
    }
    localise(data, &added);
}

/// The archive's files of a decoded template (`data`, its `schema`), migrated: path → content (JSON, or the Dart code
/// of a custom function, action or widget).
pub fn project_files(data: J, item: &Item, libraries: &dyn Fn(Option<&J>) -> Option<J>) -> BTreeMap<String, String> {
    files_of(data, item, libraries).into_iter().map(|(k, v)| (k, match v { J::Str(s) => s, v => dumps(&v) })).collect()
}

/// The same, as values in the order the files are written.
pub fn files_of(mut data: J, item: &Item, libraries: &dyn Fn(Option<&J>) -> Option<J>) -> IndexMap<String, J> {
    let schema = item.schema();
    if schema == "FFProject" && data.get("dependencies").is_some_and(J::truthy) {
        library_classes(&mut data, libraries);
    }
    if schema == "FFWidgetClass" {
        let key = data["node"]["key"].clone();
        let pages = if item.template_type.as_deref() == Some("PAGE") { vec![key.clone()] } else { vec![] };
        let mut classes = Obj::new();
        classes.insert(key.py_str(), data);
        data = obj([("name", J::from(item.name.as_str())), ("widgetClasses", J::Obj(classes)), ("pageKeys", J::Arr(pages))]);
    } else if schema == "FFCustomCode" {
        data = obj([("name", J::from(item.name.as_str())), ("customCode", data)]);
    }
    let mut migration = migrate::Report::default();
    migrate::project(&mut data, &mut migration);
    let added = logic::migrate(&mut data);
    let empty = J::Obj(Obj::new());
    let classes = data.get("widgetClasses").unwrap_or(&empty);
    let pages: Vec<J> = data.get("pageKeys").filter(|p| p.truthy()).or_else(|| data.get("legacyPages")).filter(|p| p.truthy()).map(J::items).unwrap_or(&[]).to_vec();
    let mut initial = data.get("initialPageKeyRef").and_then(|r| r.get("key")).cloned();
    if !initial.as_ref().is_some_and(J::truthy) && !pages.is_empty() {
        let index = match data.get("legacyInitialPageIndex") { Some(J::Int(i)) => *i, _ => 0 };
        initial = Some(pages[if 0 <= index && (index as usize) < pages.len() { index as usize } else { 0 }].clone());
    }
    if let Some(J::Str(s)) = &initial {
        if let Some(w) = classes.get(s) {
            initial = Some(w["node"]["key"].clone());
        }
    }
    let mut details = Obj::new();
    for k in ["name", "authPageInfo", "allAppNames", "routingSettings"] {
        if let Some(v) = data.get(k) {
            details.insert(k.into(), v.clone());
        }
    }
    let name = details.get("name").filter(|n| n.truthy()).cloned().unwrap_or_else(|| J::from(item.name.as_str()));
    details.insert("name".into(), name);
    if let Some(initial) = initial.filter(J::truthy) {
        details.insert("initialPageKeyRef".into(), key_ref(initial));
    }
    let mut files: IndexMap<String, J> = IndexMap::new();
    files.insert("app-details.yaml".into(), J::Obj(details));
    files.insert("fullapp-marketplace.json".into(), obj([("item", J::from(item.id.as_str())), ("schema", J::from(schema))]));
    files.insert("fullapp-migration.json".into(), migration.as_json());
    for (reference, widget) in classes.as_obj().into_iter().flatten() {
        let root = &widget["node"];
        let kind = if logic::is_page(&data, reference, root) { "page" } else { "component" };
        let base = format!("{kind}/id-{}", root["key"].py_str());
        files.insert(format!("{base}.yaml"), without(widget, &["node"]));
        let tree = format!("{base}/{kind}-widget-tree-outline");
        let outline = node_files(root, &format!("{tree}/node"), &mut files);
        files.insert(format!("{tree}.yaml"), obj([("node", outline)]));
    }
    let get = |v: &J, k: &str| v.get(k).cloned().unwrap_or(J::Obj(Obj::new()));
    let theme = get(&data, "theme");
    let code = get(&data, "customCode");
    let backend = get(&data, "backend");
    let state = get(&data, "appState");
    let settings = get(&data, "appSettings");
    let opt = |v: &J, k: &str| v.get(k).cloned().unwrap_or(J::Null);
    for (path, value) in [
        ("theme.yaml", theme.clone()), ("theme/color-scheme.yaml", opt(&theme, "colorScheme")),
        ("app-state.yaml", state.clone()), ("app-constants.yaml", opt(&data, "appConstants")),
        ("authentication.yaml", opt(&data, "authentication")), ("nav-bar.yaml", opt(&data, "navBar")),
        ("dependencies.yaml", obj([("dependencies", data.get("dependencies").cloned().unwrap_or(J::Arr(vec![])))])),
        ("app-bar.yaml", opt(&data, "defaultAppBar")), ("storyboard.yaml", opt(&data, "storyboard")),
        ("custom-code-dependencies.yaml", opt(&code, "pubspecPackageInfo")),
        ("environment-settings.yaml", opt(&settings, "environmentSettings")), ("platforms.yaml", opt(&settings, "platformSettings")),
        ("permissions.yaml", opt(&settings, "permissionsSettings")), ("languages.yaml", opt(&settings, "internationalizationSettings")),
        ("push-notifications.yaml", opt(&settings, "pushNotificationSettings")), ("app-query-cache.yaml", state.clone()),
        // Settings › Gemini (enableGemini): its action wrote no code without it (Gemini AI Template's chat).
        ("gemini.yaml", opt(&settings, "geminiSettings")),
        // The AI agents (backend.agents), which Send Message to an agent calls (Legacy Complete's story summary).
        ("ai-agents.yaml", obj([("agents", backend.get("agents").cloned().unwrap_or(J::Arr(vec![])))])),
        // The Supabase Edge Functions (backend.supabaseEdgeFunctionsConfig), which their call action invokes.
        ("supabase-edge-functions.yaml", opt(&backend, "supabaseEdgeFunctionsConfig")),
    ] {
        files.insert(path.into(), value);
    }
    // The translations, one file a text as the export writes them (languages/translation/id-<key>.yaml).
    let mut languages = settings.get("internationalizationSettings").filter(|l| l.truthy()).and_then(J::as_obj).cloned().unwrap_or_default();
    let translations = languages.shift_remove("textTranslations").filter(J::truthy);
    for (key, entry) in translations.as_ref().and_then(J::as_obj).into_iter().flatten() {
        files.insert(format!("languages/translation/id-{key}.yaml"), without(entry, &["editMetadata"]));
    }
    files.insert("languages.yaml".into(), if languages.is_empty() { J::Null } else { J::Obj(languages) });
    for (field, folder, source) in [("customFunctions", "custom-functions", "function-code.dart"), ("customActions", "custom-actions", "action-code.dart"),
        ("customWidgets", "custom-widgets", "widget-code.dart")] {
        for (i, entry) in code.get(field).map(J::items).unwrap_or(&[]).iter().enumerate() {
            let base = format!("{folder}/id-{}", identifier(entry, i));
            files.insert(format!("{base}.yaml"), without(entry, &["code"]));
            files.insert(format!("{base}/{source}"), entry.get("code").cloned().unwrap_or_else(|| J::from("")));
        }
    }
    for (i, entry) in code.sub("customFiles").get("files").map(J::items).unwrap_or(&[]).iter().enumerate() {
        let kind = entry.get("type").map(J::py_str).unwrap_or_else(|| i.to_string());
        files.insert(format!("custom-file/id-{kind}.yaml"), entry.clone());
    }
    // Beyond what the former chain wrote (marketplace_import::parity::ADDED): the custom code's own Dart files, which
    // its widgets and actions import (`custom_code/intl_phone_field.dart`), and a library's Library Values.
    for (i, entry) in code.sub("customCodeFiles").get("customCodeFiles").map(J::items).unwrap_or(&[]).iter().enumerate() {
        files.insert(format!("custom-code-files/id-{}.yaml", identifier(entry, i)), entry.clone());
    }
    files.insert("library-values.yaml".into(), opt(&settings, "librarySettings"));
    // The explorer's folders (« Download Project YAMLs »' folders.yaml): the pages' and components' (« pages ›
    // LoginFlow »), the custom code's (« CustomCode › Utility »), and which page or component each one holds.
    let generation = data.sub("codeGenerationSettings");
    if generation.get("rootFolders").is_some_and(J::truthy) {
        files.insert("folders.yaml".into(), obj([("rootFolders", generation["rootFolders"].clone()),
            ("widgetClassKeyToFolderKey", generation.get("widgetClassKeyToFolderKey").cloned().unwrap_or(J::Obj(Obj::new())))]));
    }
    let schema_config = get(&backend, "dataSchemaConfig");
    let api = get(&backend, "apiConfig");
    for (folder, entries) in [("api-group", opt(&api, "apiGroups")), ("api-endpoint", opt(&api, "endpoints")),
        ("data-structs", opt(&schema_config, "dataStructs")), ("enums", opt(&schema_config, "enums")),
        ("app-action-components", opt(&get(&state, "actionComponentsConfig"), "actionComponents")), ("app_event", opt(&data, "appEvents"))] {
        for (i, entry) in entries.items().iter().enumerate() {
            let base = format!("{folder}/id-{}", identifier(entry, i));
            files.insert(format!("{base}.yaml"), entry.clone());
            if folder == "api-group" {
                for (j, endpoint) in entry.get("endpoints").map(J::items).unwrap_or(&[]).iter().enumerate() {
                    files.insert(format!("{base}/api-group-endpoint/id-{}.yaml", identifier(endpoint, j)), endpoint.clone());
                }
            }
        }
    }
    // The walkthroughs (App Settings › Walkthroughs), one file each.
    for (i, entry) in data.sub("walkthroughs").get("walkthroughs").filter(|w| w.truthy()).map(J::items).unwrap_or(&[]).iter().enumerate() {
        files.insert(format!("walkthrough/id-{}.yaml", identifier(entry, i)), entry.clone());
    }
    for (k, v) in added {
        files.insert(k, v);
    }
    files.retain(|_, v| !v.is_null());
    files
}
