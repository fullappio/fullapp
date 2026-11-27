//! What a FlutterFlow archive (« Download Project YAMLs ») holds besides its widgets and their actions: the backend
//! queries of the widgets (Firestore, Supabase, SQLite, Algolia, API calls) with their filters, ordering, limit and
//! cache (app-query-cache.yaml), the folders (folders.yaml), the project's media (app-assets.yaml and every uploaded
//! file, fetched from FlutterFlow's storage or found in the code export beside the archive, then kept in the
//! project's own media folder), the action blocks (app-action-components/, and a component's own), the app events
//! (app_event/), the enums, the environment values, the storyboard, the custom files (main.dart's initial actions,
//! Info.plist and entitlement hooks) and the settings of the archive's root files (authentication, Firebase,
//! Supabase, AdMob, RevenueCat, permissions, app bar, routing, deployment…).
//!
//! `ff_import` calls each part; the actions inside the action blocks are read by the importer's own action reader
//! (passed as `convert`). The keys of the blocks and of the events (`Keys`) are what an archive's
//! `executeActionComponent` and `triggerAppEventAction` name them by: their current names are found from those keys
//! (an archive keeps the name an action had when it was made: VocoStar's « paywallCredits » is « paywallR1 »).

use crate::core::bindings::Input;
use crate::import::flutterflow::{argb, at, declared_type, flag, num, text_of, words, yaml};
use crate::editor::property::inspector::{BackendQuery, QueryCache, QueryFilter, QueryKind, QueryOrder};
use crate::core::model::*;
use crate::core::project_setting as setting;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

/// The names an archive's references point at, by key.
#[derive(Clone, Debug, Default)]
pub struct Keys {
    /// Action blocks (app-action-components/ and each component's widget-class-action-components/): key → name.
    pub action_blocks: HashMap<String, String>,
    /// App events (app_event/): key → name.
    pub app_events: HashMap<String, String>,
    /// Query caches (app-query-cache.yaml's databaseRequestManagers): key → name.
    pub query_caches: HashMap<String, String>,
    /// Data structs (data-structs/): key → name.
    pub data_structs: HashMap<String, String>,
}

/// The files of a folder of the archive: `<dir>/id-<key>.yaml`, not the files inside their own folders.
fn defs<'a>(files: &'a BTreeMap<String, String>, dir: &str) -> Vec<(&'a String, Value)> {
    let prefix = format!("{dir}/id-");
    files.iter().filter(|(k, _)| k.starts_with(&prefix) && k.ends_with(".yaml") && !k[prefix.len()..].contains('/'))
        .filter_map(|(k, t)| crate::editor::data::yaml_edit::to_json(t).ok().map(|v| (k, v))).collect()
}

/// The key a definition file is named by (`…/id-<key>.yaml`), when its identifier has none.
fn file_key(path: &str) -> String {
    path.rsplit('/').next().unwrap_or(path).trim_start_matches("id-").trim_end_matches(".yaml").to_string()
}

/// The keys of the archive's action blocks, app events, query caches and data structs.
pub fn keys(files: &BTreeMap<String, String>) -> Keys {
    let mut keys = Keys::default();
    for (path, v) in defs(files, "app-action-components") {
        if let Some(name) = text_of(&v, "identifier.name") { keys.action_blocks.insert(text_of(&v, "identifier.key").unwrap_or_else(|| file_key(path)), name); }
    }
    for (path, text) in files.iter().filter(|(k, _)| k.contains("/widget-class-action-components/id-") && k.ends_with(".yaml")) {
        let Ok(v) = crate::editor::data::yaml_edit::to_json(text) else { continue };
        if let Some(name) = text_of(&v, "identifier.name") { keys.action_blocks.insert(text_of(&v, "identifier.key").unwrap_or_else(|| file_key(path)), name); }
    }
    for (path, v) in defs(files, "app_event") {
        let name = text_of(&v, "identifier.name").or_else(|| text_of(&v, "name"));
        if let Some(name) = name { keys.app_events.insert(text_of(&v, "identifier.key").unwrap_or_else(|| file_key(path)), name); }
    }
    for m in yaml(files, "app-query-cache.yaml").and_then(|v| v.get("databaseRequestManagers").cloned()).and_then(|v| v.as_array().cloned()).unwrap_or_default() {
        if let (Some(key), Some(name)) = (text_of(&m, "identifier.key"), text_of(&m, "identifier.name")) { keys.query_caches.insert(key, name); }
    }
    for (path, v) in defs(files, "data-structs") {
        if let Some(name) = text_of(&v, "identifier.name") { keys.data_structs.insert(text_of(&v, "identifier.key").unwrap_or_else(|| file_key(path)), name); }
    }
    keys
}

// ---------------------------------------------------------------- backend queries

/// FFPostgresFilter / FFFirestoreFilter relations, as the inspector names them.
fn relation(r: &str) -> String {
    match r {
        "EQUAL_TO" | "EQUALS" => "Equal To", "NOT_EQUAL_TO" | "NOT_EQUALS" => "Not Equal To",
        "LESS_THAN" => "Less Than", "LESS_THAN_OR_EQUAL_TO" => "Less Than Or Equal To",
        "GREATER_THAN" => "Greater Than", "GREATER_THAN_OR_EQUAL_TO" => "Greater Than Or Equal To",
        "IN" | "IN_LIST" | "WHERE_IN" => "In", "NOT_IN" | "NOT_IN_LIST" | "WHERE_NOT_IN" => "Not In",
        "ARRAY_CONTAINS" => "Array Contains", "ARRAY_CONTAINS_ANY" => "Array Contains Any",
        "IS" | "IS_NULL" => "Is", "LIKE" => "Like", "ILIKE" => "ILike", "CONTAINS" => "Contains",
        "TEXT_SEARCH" | "FULL_TEXT_SEARCH" | "TEXT_SEARCH_QUERY" => "Search (Full-Text)",
        other => return words(other),
    }.into()
}

/// The field a filter or an ordering names (a column, a Firestore field, a field of a struct field).
fn field_name(v: &Value) -> Option<String> {
    let mut parts: Vec<String> = vec![];
    for path in ["fieldIdentifier.name", "collectionFieldIdentifier.name", "columnIdentifier.name", "field.name", "fieldName", "column"] {
        if let Some(n) = text_of(v, path) { parts.push(n); break; }
    }
    for f in v.get("dataStructFieldIdentifiers").and_then(Value::as_array).cloned().unwrap_or_default() {
        if let Some(n) = text_of(&f, "name") { parts.push(n); }
    }
    (!parts.is_empty()).then(|| parts.join("."))
}

/// The filters of a query: a list, or a tree of « where » groups (`isAnd`, `filters`), flattened; whether any of them
/// is an « or ».
fn filters(v: &Value, value: &mut dyn FnMut(&Value) -> Option<Input>, out: &mut Vec<QueryFilter>, any: &mut bool) {
    match v {
        Value::Array(items) => for f in items { filters(f, value, out, any) },
        Value::Object(o) => {
            if o.get("isAnd").and_then(Value::as_bool) == Some(false) || text_of(v, "operator").as_deref() == Some("OR") { *any = true; }
            let mut nested = false;
            for key in ["filters", "where", "legacyFilters", "legacyWhere", "conditions", "filter"] {
                if let Some(inner) = o.get(key) { filters(inner, value, out, any); nested = true; }
            }
            if nested && field_name(v).is_none() { return; }
            let Some(field) = field_name(v) else { return };
            let mut filter = QueryFilter { field, relation: relation(&text_of(v, "relation").unwrap_or_else(|| "EQUAL_TO".into())), ..Default::default() };
            for key in ["value", "filterValue", "valueVariable", "compareValue"] {
                if let Some(x) = v.get(key) {
                    if let Some(input) = value(x) { filter.value = input; break; }
                }
            }
            if let Some(t) = text_of(v, "textSearchType") { filter.search_type = words(&t); }
            if let Some(l) = text_of(v, "textSearchConfig").or_else(|| text_of(v, "textSearchConfig.language")) { filter.language = l; }
            out.push(filter);
        }
        _ => {}
    }
}

fn orders(v: &Value) -> Vec<QueryOrder> {
    let mut out = vec![];
    for key in ["orderBys", "orderBy", "orderings", "ordering"] {
        let list = match v.get(key) { Some(Value::Array(a)) => a.clone(), Some(o @ Value::Object(_)) => vec![o.clone()], _ => continue };
        for o in list {
            let Some(field) = field_name(&o) else { continue };
            let descending = flag(&o, "descending").or_else(|| flag(&o, "isDescending")).unwrap_or(false)
                || flag(&o, "ascending") == Some(false)
                || text_of(&o, "direction").or_else(|| text_of(&o, "order")).is_some_and(|d| d.to_uppercase().starts_with("DESC"));
            out.push(QueryOrder { field, descending });
        }
    }
    out
}

/// The cache of a query (`requestManagerSettings`: « Enable Query Caching », its scope and its name from
/// app-query-cache.yaml).
pub fn query_cache(request: &Value, keys: &Keys, value: &mut dyn FnMut(&Value) -> Option<Input>) -> QueryCache {
    let mut cache = QueryCache::default();
    let Some(settings) = request.get("requestManagerSettings") else { return cache };
    if flag(settings, "useRequestManager") != Some(true) { return cache; }
    cache.enabled = true;
    cache.scope = if text_of(settings, "scope").as_deref() == Some("APP") { "App Level" } else { "Page Level" }.into();
    let key = text_of(settings, "managerIdentifier.key").unwrap_or_default();
    cache.name = keys.query_caches.get(&key).cloned().or_else(|| text_of(settings, "managerIdentifier.name")).unwrap_or(key);
    if let Some(input) = settings.get("uniqueQueryKey").and_then(|v| value(v)) { cache.unique_key = input; }
    if let Some(mut input) = settings.get("overrideCache").and_then(|v| value(v)) { input.ty = VarType::Boolean; cache.override_cache = input; }
    cache
}

/// A widget's backend query that isn't an API call (`databaseRequest`: firestore, document, postgres — a Supabase
/// query —, sqlite, algolia), with its filters, ordering, limit, single row, streaming and pagination. `value` reads
/// a value passed to it (a filter's), as the widget's other values are read.
pub fn backend_query(request: &Value, keys: &Keys, value: &mut dyn FnMut(&Value) -> Option<Input>) -> Option<BackendQuery> {
    let mut q = BackendQuery::default();
    let mut any = false;
    // The collection or table its result names, for a query that doesn't name it itself (a Supabase query keeps it in
    // `returnParameter` only: ElectroStock's products).
    let returned = |k: &str| text_of(request, &format!("returnParameter.dataType.subType.{k}.name"));
    if let Some(f) = request.get("firestore").or_else(|| request.get("firestoreQuery")) {
        q.kind = QueryKind::Collection;
        q.source = text_of(f, "collectionIdentifier.name").or_else(|| text_of(f, "collection.name")).or_else(|| returned("collectionIdentifier"))?;
        if let Some(w) = f.get("where").or_else(|| f.get("legacyWhere")).or_else(|| f.get("filters")) { filters(w, value, &mut q.filters, &mut any); }
        q.orders = orders(f);
        q.limit = num(f, "limit").or_else(|| num(f, "limitValue.inputValue")).unwrap_or(0.0).max(0.0) as u32;
        // « Single Document »: the query's flag, or what it returns (a Document, not a list of them).
        let returns_one = request.pointer("/returnParameter/dataType").is_some_and(|t| t.get("listType").is_none() && text_of(t, "scalarType").as_deref() == Some("Document"));
        q.single = flag(f, "returnSingleDocument").or_else(|| flag(f, "isSingleDocument")).unwrap_or(returns_one);
        q.single_time = flag(f, "singleTimeQuery").unwrap_or(false);
        q.ignore_empty = flag(f, "ignoreEmptyValues").unwrap_or(false);
        q.filter_null = flag(f, "filterOnNull").unwrap_or(false);
        q.hide_if_empty = flag(f, "hideOnEmpty").unwrap_or(false);
        if let Some(p) = f.get("pagination").or_else(|| f.get("infiniteScroll")) { q.infinite_scroll = true; q.page_size = num(p, "pageSize").unwrap_or(25.0) as u32; }
    } else if let Some(d) = request.get("document") {
        q.kind = QueryKind::Document;
        q.source = text_of(d, "collectionIdentifier.name").or_else(|| returned("collectionIdentifier")).unwrap_or_default();
        // The reference: a value (`{variable: …}`), or the variable itself (Meal Planners MealDetails: its parameters
        // REFERENCE).
        let reference = d.get("reference").or_else(|| d.get("documentReference")).cloned()
            .map(|r| if r.get("source").is_some() { serde_json::json!({ "variable": r }) } else { r });
        if let Some(input) = reference.as_ref().and_then(|r| value(r)) { q.reference = input; }
        q.single_time = flag(d, "singleTimeQuery").unwrap_or(false);
    } else if let Some(p) = request.get("postgres").or_else(|| request.get("postgresQuery")).or_else(|| request.get("supabaseQuery")) {
        q.kind = QueryKind::Supabase;
        q.source = text_of(p, "tableIdentifier.name").or_else(|| text_of(p, "table.name")).or_else(|| returned("tableIdentifier"))?;
        for key in ["filters", "filter", "where", "legacyFilters"] {
            if let Some(w) = p.get(key) { filters(w, value, &mut q.filters, &mut any); break; }
        }
        if flag(p, "legacyIsOrQuery") == Some(true) { any = true; }
        q.orders = orders(p);
        q.limit = num(p, "limit").or_else(|| num(p, "limitValue.inputValue")).unwrap_or(0.0).max(0.0) as u32;
        q.single = flag(p, "isSingleRow").unwrap_or(false);
        q.hide_if_empty = flag(p, "hideOnEmpty").unwrap_or(false);
        q.listen_for_changes = flag(p, "isStreamingSupabaseQuery").unwrap_or(false);
        q.single_time = !q.listen_for_changes;
        if let Some(pg) = p.get("pagination") { q.infinite_scroll = true; q.page_size = num(pg, "pageSize").unwrap_or(25.0) as u32; }
    } else if let Some(s) = request.get("sqlite").or_else(|| request.get("sqliteQueryCall")) {
        q.kind = QueryKind::Sqlite;
        q.source = text_of(s, "sqliteQueryIdentifier.name").or_else(|| text_of(s, "queryIdentifier.name"))?;
        for v in s.get("variables").and_then(Value::as_array).cloned().unwrap_or_default() {
            let Some(name) = text_of(&v, "variableIdentifier.name") else { continue };
            if let Some(input) = value(&v) { q.arguments.insert(name, input); }
        }
    } else if let Some(a) = request.get("algolia").or_else(|| request.get("algoliaSearchQuery")) {
        q.kind = QueryKind::Algolia;
        q.source = text_of(a, "collectionIdentifier.name").or_else(|| text_of(a, "indexName"))?;
        if let Some(input) = a.get("searchTerm").or_else(|| a.get("searchString")).and_then(|v| value(v)) { q.search = input; }
        if let Some(n) = num(a, "maxResults").or_else(|| num(a, "maxResultsValue.inputValue")) { q.limit = n as u32; }
    } else {
        return None;
    }
    q.filter_any = any;
    q.cache = query_cache(request, keys, value);
    Some(q)
}

// ---------------------------------------------------------------- folders, storyboard

/// folders.yaml: the folders of the pages and components, inside one another as in the original (« pages › OnBoard,
/// main, Settings »), each page and component in its own. FlutterFlow's own custom code folder (`__ff_custom_code__`
/// and its Actions, Functions and Widgets) holds the project's custom code: FlutterFlow 7.2.44 lists it as
/// « CustomCode 44 » among the person's folders (VocoStar's 30 actions, 7 functions and 7 widgets).
pub fn folders(files: &BTreeMap<String, String>, project: &mut Project, page_ids: &HashMap<String, u64>, component_ids: &HashMap<String, u64>) -> usize {
    let Some(v) = yaml(files, "folders.yaml") else { return 0 };
    let mut config = crate::editor::code::file_editor::configuration(project);
    // Each folder by key: its unique name, its parent's.
    let mut by_key: HashMap<String, String> = HashMap::new();
    fn walk(list: &Value, parent: &str, config: &mut crate::editor::code::file_editor::Configuration, by_key: &mut HashMap<String, String>) {
        for f in list.as_array().cloned().unwrap_or_default() {
            let (Some(key), Some(name)) = (text_of(&f, "key"), text_of(&f, "name")) else { continue };
            let code = match key.as_str() {
                "__ff_custom_code__" => "*",
                "__ff_custom_code_actions__" => "Actions",
                "__ff_custom_code_functions__" => "Functions",
                "__ff_custom_code_widgets__" => "Widgets",
                _ if key.starts_with("__ff_") => continue,
                _ => "",
            };
            // Folder names are unique in the explorer: a second « Settings » is « Settings 2 ».
            let mut unique = name.clone();
            let mut n = 2;
            while config.folders.iter().any(|x| x.name.eq_ignore_ascii_case(&unique)) { unique = format!("{name} {n}"); n += 1; }
            config.folders.push(crate::editor::code::file_editor::Folder { name: unique.clone(), parent: parent.to_string(), code: code.into(), ..Default::default() });
            by_key.insert(key, unique.clone());
            if let Some(children) = f.get("children") { walk(children, &unique, config, by_key); }
        }
    }
    let before = config.folders.len();
    walk(v.get("rootFolders").unwrap_or(&Value::Null), "", &mut config, &mut by_key);
    if let Some(Value::Object(map)) = v.get("widgetClassKeyToFolderKey") {
        for (class, folder) in map {
            let Some(name) = folder.as_str().and_then(|k| by_key.get(k)) else { continue };
            let Some(f) = config.folders.iter_mut().find(|f| &f.name == name) else { continue };
            if let Some(id) = page_ids.get(class) { if !f.pages.contains(id) { f.pages.push(*id); } }
            if let Some(id) = component_ids.get(class) { if !f.components.contains(id) { f.components.push(*id); } }
        }
    }
    // The custom code a folder of the person holds (`folderKey`: FlutterFlow's « CustomCode › Utility »): its code
    // files, actions, widgets and functions, listed by the folder as the explorer shows them.
    for (dir, category) in [("custom-code-files", crate::editor::data::sources::CODE_FILES), ("custom-actions", "Actions"), ("custom-widgets", "Widgets"), ("custom-functions", "Functions")] {
        for (_, def) in defs(files, dir) {
            let Some(folder) = text_of(&def, "folderKey").and_then(|k| by_key.get(&k)) else { continue };
            let name = if category == crate::editor::data::sources::CODE_FILES { crate::import::flutterflow::code_file_name(&def) } else { text_of(&def, "identifier.name") };
            let Some(name) = name else { continue };
            let path = crate::editor::data::sources::source_path(&crate::editor::data::sources::SourceFile { name, category: category.into(), ..Default::default() });
            let Some(f) = config.folders.iter_mut().find(|f| &f.name == folder) else { continue };
            // A folder holding its category's code already (FlutterFlow's own Actions, Widgets) needn't list it.
            if f.code == category || f.code == "*" && category == crate::editor::data::sources::CODE_FILES { continue; }
            if !f.sources.contains(&path) { f.sources.push(path); }
        }
    }
    let added = config.folders.len() - before;
    crate::editor::code::file_editor::store(project, &config);
    added
}

/// library-values.yaml (a library's « Publish as Library › Library Values », FlutterFlow's
/// `appSettings.librarySettings.libraryParameters`): each value's name, type, default and nullability, as the
/// Library Values settings keep them (`library_page::values`); an enum's default is said by its value's name.
pub fn library_values(files: &BTreeMap<String, String>, project: &mut Project) -> usize {
    let Some(v) = yaml(files, "library-values.yaml") else { return 0 };
    let Some(Value::Array(params)) = v.get("libraryParameters") else { return 0 };
    let mut list = crate::setting::app_setting::library::values(project);
    let before = list.len();
    for p in params {
        let Some(name) = text_of(p, "identifier.name").filter(|n| !n.is_empty()) else { continue };
        if list.iter().any(|v| v.name == name) { continue; }
        let t = at(p, "dataType").cloned().unwrap_or(Value::Null);
        let scalar = text_of(&t, "scalarType").or_else(|| text_of(&t, "listType.scalarType")).unwrap_or_else(|| "String".into());
        let mut value = crate::setting::app_setting::library::LibValue { name, nullable: flag(&t, "nonNullable") != Some(true), ..Default::default() };
        let default = text_of(p, "defaultValue.serializedValue").unwrap_or_default();
        match scalar.as_str() {
            "Enum" => {
                value.ty = "Enum".into();
                value.data_type = text_of(&t, "subType.enumIdentifier.name").unwrap_or_default();
                // FlutterFlow keeps the value by its key: its name, as the settings show it.
                let key = text_of(&t, "subType.enumIdentifier.key");
                value.default = defs(files, "enums").into_iter().map(|(_, e)| e)
                    .find(|e| text_of(e, "identifier.key") == key || text_of(e, "identifier.name").as_deref() == Some(value.data_type.as_str()))
                    .and_then(|e| e.get("elements").and_then(Value::as_array).cloned())
                    .and_then(|els| els.iter().find(|x| text_of(x, "identifier.key").as_deref() == Some(default.as_str()) || text_of(x, "identifier.name").as_deref() == Some(default.as_str()))
                        .and_then(|x| text_of(x, "identifier.name")))
                    .unwrap_or(default);
            }
            "DataStruct" => {
                value.ty = "Data Type".into();
                value.data_type = text_of(&t, "subType.dataStructIdentifier.name").unwrap_or_default();
                value.default = default;
            }
            other => {
                let ty = match other { "ImagePath" | "VideoPath" | "AudioPath" | "Integer" | "Double" | "String" | "Color" | "Boolean" | "DateTime" | "JSON" | "Action" => other, _ => "String" };
                value.ty = ty.into();
                // A colour as the settings type it (#RRGGBB), not FlutterFlow's ARGB number.
                value.default = match (ty, default.parse::<u64>()) {
                    ("Color", Ok(n)) => format!("#{:06X}", n & 0xFF_FFFF),
                    _ => default,
                };
            }
        }
        list.push(value);
    }
    let added = list.len() - before;
    if added > 0 { crate::setting::app_setting::library::store(project, &list); }
    added
}

/// storyboard.yaml: where each page and component card sits; the components placed on it are on the storyboard.
/// The walkthroughs (`walkthrough/id-<key>.yaml`, App Settings › Walkthroughs): each one's page and steps (the widget
/// it shows, the component it shows it with, where and in what shape), kept as the Walkthroughs page keeps them.
pub fn walkthroughs(files: &BTreeMap<String, String>, project: &mut Project, page_ids: &HashMap<String, u64>, component_ids: &HashMap<String, u64>, widget_ids: &HashMap<String, u64>) {
    use crate::setting::visual::{Tour, TourStep};
    let mut tours = crate::setting::visual::tours(project);
    for (_, w) in defs(files, "walkthrough") {
        let Some(name) = text_of(&w, "name") else { continue };
        if tours.iter().any(|t| t.name == name) { continue; }
        let mut tour = Tour { name, page: text_of(&w, "pageKeyRef.key").and_then(|k| page_ids.get(&k).copied()).unwrap_or(0), ..Default::default() };
        let hex = |v: Option<&Value>| v.and_then(|c| text_of(c, "value")).and_then(|c| argb(&c)).map(|c| format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]));
        for s in w.get("steps").and_then(Value::as_array).cloned().unwrap_or_default() {
            let mut step = TourStep {
                target: text_of(&s, "target.keyRef.key").and_then(|k| widget_ids.get(&k).copied()).unwrap_or(0),
                content: text_of(&s, "componentKeyRef.key").and_then(|k| component_ids.get(&k).copied()).unwrap_or(0),
                placement: text_of(&s, "contentAlignment").map(|a| words(&a)).unwrap_or_default(),
                ..Default::default()
            };
            if let Some(shape) = text_of(&s, "focusShape") { step.shape = words(&shape); }
            if let Some(a) = text_of(&s, "skipAlignment") { step.skip_alignment = words(&a); }
            if let Some(c) = hex(s.get("overlayColor")) { step.overlay = c.clone(); tour.overlay = c; }
            tour.steps.push(step);
        }
        tours.push(tour);
    }
    if !tours.is_empty() { setting::walk::TOURS.store(project, &tours); }
}

pub fn storyboard(files: &BTreeMap<String, String>, project: &mut Project, page_ids: &HashMap<String, u64>, component_ids: &HashMap<String, u64>) {
    let Some(Value::Object(positions)) = yaml(files, "storyboard.yaml").and_then(|v| v.get("storyboardPositions").cloned()) else { return };
    for (key, p) in positions {
        let (Some(x), Some(y)) = (num(&p, "x"), num(&p, "y")) else { continue };
        if let Some(id) = page_ids.get(&key) { project.storyboard.insert(*id, [x, y]); }
        if let Some(id) = component_ids.get(&key) {
            project.storyboard.insert(*id, [x, y]);
            if !project.storyboard_components.contains(id) { project.storyboard_components.push(*id); }
        }
    }
}

// ---------------------------------------------------------------- action blocks, app events

/// A parameter list (`parameters: [{identifier, dataType}]`).
fn params(v: &Value, keys: &Keys) -> Vec<Variable> {
    v.get("parameters").and_then(Value::as_array).cloned().unwrap_or_default().iter().filter_map(|p| {
        let name = text_of(p, "identifier.name")?;
        let t = p.get("dataType").cloned().unwrap_or(Value::Null);
        let (ty, mut structure, list) = declared_type(&t);
        if structure.is_empty() { structure = struct_of(&t, keys); }
        let mut var = Variable::new(&name, if structure.is_empty() { ty } else { VarType::DataType }, &text_of(p, "defaultValue.serializedValue").unwrap_or_default());
        var.data_type = structure;
        var.is_list = list;
        var.required = flag(&t, "nonNullable").unwrap_or(false);
        var.description = text_of(p, "description").unwrap_or_default();
        Some(var)
    }).collect()
}

/// The data struct a type names by key only.
fn struct_of(t: &Value, keys: &Keys) -> String {
    text_of(t, "subType.dataStructIdentifier.key").or_else(|| text_of(t, "listType.subType.dataStructIdentifier.key"))
        .and_then(|k| keys.data_structs.get(&k).cloned()).unwrap_or_default()
}

/// The action blocks: the app's (app-action-components/), then each component's own (its
/// widget-class-action-components/, a block of that component's scope, as a page's), with their parameters,
/// description and actions (read by `convert` over the inline chain). Returns the actions read and left out.
pub fn action_blocks(files: &BTreeMap<String, String>, project: &mut Project, keys: &Keys, component_ids: &HashMap<String, u64>, page_ids: &HashMap<String, u64>,
    convert: &mut dyn FnMut(&Value) -> (Vec<Action>, usize)) -> (usize, usize) {
    let mut found: Vec<(Value, Option<u64>)> = defs(files, "app-action-components").into_iter().map(|(_, v)| (v, None)).collect();
    for (path, text) in files.iter().filter(|(k, _)| k.contains("/widget-class-action-components/id-") && k.ends_with(".yaml")) {
        let Ok(v) = crate::editor::data::yaml_edit::to_json(text) else { continue };
        // component/id-<Container_key>/widget-class-action-components/… or page/id-<Scaffold_key>/…
        let owner = path.split('/').nth(1).map(|d| d.trim_start_matches("id-").to_string()).unwrap_or_default();
        let scope = component_ids.get(&owner).or_else(|| page_ids.get(&owner)).copied();
        found.push((v, scope));
    }
    let (mut read, mut skipped) = (0, 0);
    for (v, scope) in found {
        let Some(name) = text_of(&v, "identifier.name") else { continue };
        if project.action_blocks.iter().any(|b| b.name == name && b.page == scope) { continue; }
        let (actions, left) = v.get("actions").filter(|a| a.get("rootAction").is_some()).map(|a| convert(a)).unwrap_or_default();
        read += actions.len();
        skipped += left;
        project.action_blocks.push(ActionBlock {
            id: new_id(), name, description: text_of(&v, "description").unwrap_or_default(),
            params: params(&v, keys), actions, page: scope, callback: false,
        });
    }
    (read, skipped)
}

/// The app events (app_event/): name, scope (« GLOBAL » when the archive says so; FlutterFlow leaves the other
/// scope out), the data they carry, and the global handler block, found by its key.
pub fn app_events(files: &BTreeMap<String, String>, project: &mut Project, keys: &Keys) {
    for (path, v) in defs(files, "app_event") {
        let Some(name) = keys.app_events.get(&text_of(&v, "identifier.key").unwrap_or_else(|| file_key(path))).cloned() else { continue };
        if project.app_events.iter().any(|e| e.name == name) { continue; }
        let handler = text_of(&v, "globalHandlerActionComponentIdentifier.key").and_then(|k| keys.action_blocks.get(&k).cloned())
            .or_else(|| text_of(&v, "globalHandlerActionComponentIdentifier.name")).unwrap_or_default();
        let data = v.get("dataTypeParameter").map(|p| {
            let t = p.get("dataType").unwrap_or(p);
            let (_, s, _) = declared_type(t);
            if s.is_empty() { struct_of(t, keys) } else { s }
        }).unwrap_or_default();
        let nullable = v.get("dataTypeParameter").and_then(|p| flag(p, "dataType.nonNullable")).map(|n| !n).unwrap_or(true);
        project.app_events.push(crate::editor::data::schema::AppEvent {
            // A global handler makes it global (VocoStar's four events leave the scope out, and FlutterFlow's code runs
            // their handler blocks in handleGlobalEvent).
            scope: if text_of(&v, "scope").as_deref() == Some("GLOBAL") || !handler.is_empty() { "GLOBAL" } else { "LOCAL" }.into(),
            name,
            description: text_of(&v, "description").unwrap_or_default(), data_type: if flag(&v, "hasData") == Some(false) { String::new() } else { data },
            nullable, handler, wait: flag(&v, "waitForCompletion").unwrap_or(true),
        });
    }
}

// ---------------------------------------------------------------- enums, environment values

/// The enums (enums/id-<key>.yaml: FFEnumDefinition, its elements).
/// The Firestore collections (`collections/id-<key>.yaml`: name and fields with their types), as the Firestore page
/// lists them (`Project::collections`).
pub fn collections(files: &BTreeMap<String, String>, project: &mut Project) {
    for (_, v) in defs(files, "collections") {
        let Some(name) = text_of(&v, "identifier.name") else { continue };
        let fields: Vec<Value> = match v.get("fields") { Some(Value::Object(o)) => o.values().cloned().collect(), Some(Value::Array(a)) => a.clone(), _ => vec![] };
        let fields = fields.iter().filter_map(|f| {
            let field = text_of(f, "identifier.name")?;
            let (ty, structure, list) = crate::import::flutterflow::declared_type(f.get("dataType").unwrap_or(&Value::Null));
            let mut var = Variable::new(&field, ty, "");
            var.is_list = list;
            var.data_type = structure;
            Some(var)
        }).collect();
        if !project.collections.iter().any(|c| c.name == name) { project.collections.push(DataType { name, fields, folder: String::new() }); }
    }
}

pub fn enums(files: &BTreeMap<String, String>, project: &mut Project) {
    for dir in ["enums", "enum", "custom-enums"] {
        for (_, v) in defs(files, dir) {
            let Some(name) = text_of(&v, "identifier.name") else { continue };
            let values: Vec<String> = ["elements", "values", "enumValues"].iter().find_map(|k| v.get(*k).and_then(Value::as_array).cloned()).unwrap_or_default().iter()
                .filter_map(|e| e.as_str().map(str::to_string).or_else(|| text_of(e, "identifier.name")).or_else(|| text_of(e, "name"))).collect();
            if !project.enums.iter().any(|e| e.name == name) { project.enums.push(crate::editor::data::schema::EnumDef { name, values, folder: String::new() }); }
        }
    }
}

/// environment-settings.yaml: the environment the app is built for and the environment values (FFEnvironmentValue:
/// one value per environment in `valuesMap`, private or not).
pub fn environment(files: &BTreeMap<String, String>, project: &mut Project) {
    let Some(v) = yaml(files, "environment-settings.yaml") else { return };
    // Production is the default one (an empty `current_env`).
    if let Some(name) = text_of(&v, "currentEnvironment.name").filter(|n| n != crate::editor::data::schema::ENVIRONMENTS[0]) {
        if crate::editor::data::schema::ENVIRONMENTS.contains(&name.as_str()) { project.current_env = name; }
    }
    let env_index = |key: &str, name: &str| -> Option<usize> {
        let k = key.to_uppercase();
        if k == "PROD" || name == "Production" { Some(0) } else if k.starts_with("DEV") || name == "Development" { Some(1) } else { None }
    };
    let names: HashMap<String, String> = v.get("environments").and_then(Value::as_array).cloned().unwrap_or_default().iter()
        .filter_map(|e| Some((text_of(e, "key")?, text_of(e, "name").unwrap_or_default()))).collect();
    for e in v.get("environmentValues").and_then(Value::as_array).cloned().unwrap_or_default() {
        let Some(name) = text_of(&e, "parameter.identifier.name").or_else(|| text_of(&e, "identifier.name")) else { continue };
        let (ty, _, _) = declared_type(at(&e, "parameter.dataType").unwrap_or(&Value::Null));
        let mut value = crate::editor::data::schema::EnvValue { name: name.clone(), ty, private: flag(&e, "isPrivate").unwrap_or(false), ..Default::default() };
        if let Some(Value::Object(map)) = e.get("valuesMap") {
            for (key, x) in map {
                let shown = text_of(x, "serializedValue").or_else(|| text_of(x, "inputValue.serializedValue")).or_else(|| x.as_str().map(str::to_string)).unwrap_or_default();
                if let Some(i) = env_index(key, names.get(key).map(String::as_str).unwrap_or("")) { value.values[i] = shown; }
            }
        }
        if !project.env_values.iter().any(|x| x.name == name) { project.env_values.push(value); }
    }
}

// ---------------------------------------------------------------- settings

fn set(project: &mut Project, key: &setting::Key, value: impl ToString) { key.set(project, value.to_string()); }

fn hex(c: [u8; 4]) -> String { format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]) }

/// A colour (`{themeColor}` or `{value}`) as the settings keep one (#RRGGBB).
fn colour_hex(project: &Project, v: Option<&Value>) -> Option<String> {
    let v = v?;
    let v = v.get("inputValue").unwrap_or(v);
    match text_of(v, "themeColor").map(|n| words(&n)).or_else(|| text_of(v, "paletteColorName")) {
        Some(name) => Some(hex(project.theme.color(name.trim(), false))),
        None => argb(&text_of(v, "value")?).map(hex),
    }
}

/// The settings of the archive's root files, as the project's settings keep them. `asset` gives a file's place in
/// the project (« projects/<id>/assets/… » → the file). What isn't taken (a private key) is said in `notes`.
pub fn settings(files: &BTreeMap<String, String>, project: &mut Project, keys: &Keys, page_ids: &HashMap<String, u64>, asset: &dyn Fn(&str) -> String, notes: &mut Vec<String>) {
    let file = |name: &str| yaml(files, name).unwrap_or(Value::Null);
    let details = file("app-details.yaml");
    // The app's package name (app-details.yaml › allAppNames, the current environment's, else Production's) and display
    // name.
    let env = text_of(&file("environment-settings.yaml"), "currentEnvironment.key").unwrap_or_else(|| "PROD".into());
    let names = details.pointer(&format!("/allAppNames/appNames/{env}")).or_else(|| details.pointer("/allAppNames/appNames/PROD"));
    // The application id (App Details › Package Name: `app.package_id`); the Dart package stays the project's name in
    // snake_case, as FlutterFlow names its pubspec (« voco_star »).
    if let Some(package) = names.and_then(|n| text_of(n, "packageName")).filter(|p| !p.is_empty()) { set(project, &setting::app::PACKAGE_ID, package); }
    if let Some(display) = names.and_then(|n| text_of(n, "displayName")).filter(|p| !p.is_empty()) { set(project, &setting::app::DISPLAY_NAME, display); }
    // The deep link's URL scheme and host: FlutterFlow's are the project's name (« vocostar :// vocostar.com ») until
    // set otherwise; the archive keeps only those set otherwise.
    let scheme: String = text_of(&details, "name").unwrap_or_default().to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    if !scheme.is_empty() {
        let routing = details.get("routingSettings");
        set(project, &setting::routing::SCHEME, routing.and_then(|r| text_of(r, "urlScheme")).unwrap_or_else(|| scheme.clone()));
        set(project, &setting::routing::HOST, routing.and_then(|r| text_of(r, "host").or_else(|| text_of(r, "urlHost"))).unwrap_or_else(|| format!("{scheme}.com")));
    }
    // Routing (app-details.yaml › routingSettings).
    if let Some(r) = details.get("routingSettings") {
        if let Some(on) = flag(r, "enableRouting") { set(project, &setting::app::ROUTING, on); }
        if let Some(on) = flag(r, "overrideDefaultTransition") { set(project, &setting::routing::OVERRIDE_TRANSITION, on); }
        if let Some(ms) = num(r, "transition.durationMillis") { set(project, &setting::routing::TRANSITION_MS, ms as u32); }
        if let Some(t) = text_of(r, "transition.transitionType") {
            // As App Details' Transition Type names them (7.2.44).
            let label = match t.as_str() { "FADE" => "Fade", "RIGHT_TO_LEFT" => "Slide Left", "LEFT_TO_RIGHT" => "Slide Right", "TOP_TO_BOTTOM" => "Slide Down", "BOTTOM_TO_TOP" => "Slide Up", "SCALE" => "Scale", "NONE" | "INSTANT" => "Instant", _ => "Default" };
            set(project, &setting::routing::TRANSITION, label);
        }
        if let Some(on) = flag(r, "defaultPageRequiresAuth") { set(project, &setting::routing::AUTH_DEFAULT, on); }
        if let Some(on) = flag(r, "enableRouteObservers") { set(project, &setting::routing::OBSERVERS, on); }
    }
    // Authentication (authentication.yaml): on, its kind, the user's data struct; the app opens on the sign-in page
    // when signed out and on the home page when signed in (app-details.yaml › authPageInfo).
    let auth = file("authentication.yaml");
    if flag(&auth, "active") == Some(true) {
        set(project, &setting::auth::ENABLED, true);
        let kind = if auth.get("custom").is_some() { "Custom" } else if auth.get("supabase").is_some() { "Supabase" } else { "Firebase Auth" };
        set(project, &setting::auth::TYPE, kind);
        if let Some(persist) = flag(&auth, "custom.persistAuthData") { set(project, &setting::auth::PERSIST, persist); }
        if let Some(name) = text_of(&auth, "custom.userDataTypeIdentifier.key").and_then(|k| keys.data_structs.get(&k).cloned()) {
            set(project, &setting::auth::ASSOCIATE_DATA, true);
            set(project, &setting::auth::USER_DATA_TYPE, name);
        }
        if let Some(c) = text_of(&auth, "firebase.usersCollectionIdentifier.name") { set(project, &setting::auth::USERS_COLLECTION, c); }
        let page = |path: &str| text_of(&details, path).and_then(|k| page_ids.get(&k).copied());
        if let (Some(home), Some(sign_in)) = (page("authPageInfo.homePageNodeKeyRef.key"), page("authPageInfo.signInPageNodeKeyRef.key")) {
            set(project, &setting::app::LOGGED_IN_PAGE, home);
            project.initial_page = sign_in;
        }
    }
    // Firebase: the project of its web config (authentication.yaml › firebaseConfigFileInfos), its services.
    if let Some(web) = at(&auth, "firebaseConfigFileInfos.0.webConfig").and_then(Value::as_str) {
        let field = |name: &str| web.split(&format!("\"{name}\": \"")).nth(1).and_then(|r| r.split('"').next()).map(str::to_string);
        if let Some(id) = field("projectId") { set(project, &setting::firebase::PROJECT_ID, id); }
        if let Some(bucket) = field("storageBucket") { set(project, &setting::firebase::STORAGE_BUCKET, bucket); }
    }
    for (name, key) in [("firebase-crashlytics.yaml", setting::firebase::CRASHLYTICS), ("firebase-app-check.yaml", setting::firebase::APP_CHECK),
        ("firebase-performance-monitoring.yaml", setting::firebase::PERF), ("firebase-remote-config.yaml", setting::firebase::REMOTE_CONFIG),
        ("ad-mob.yaml", setting::admob::ENABLED), ("revenue-cat.yaml", setting::revenuecat::ENABLED), ("push-notifications.yaml", setting::push::ENABLED), ("sqlite.yaml", setting::sqlite::ENABLED)] {
        if let Some(on) = flag(&file(name), "enabled") { set(project, &key, on); }
    }
    let ga = file("firebase-analytics.yaml");
    if let Some(on) = flag(&ga, "enabled") { set(project, &setting::ga::ENABLED, on); }
    for (field, key) in [("onPageLoad", setting::ga::PAGE_VIEW), ("onActionsStart", setting::ga::ACTION_START), ("onIndividualActions", setting::ga::ACTIONS), ("onAuth", setting::ga::AUTH)] {
        if let Some(on) = flag(&ga, &format!("automaticEventSettings.{field}")) { set(project, &key, on); }
    }
    let admob = file("ad-mob.yaml");
    for (field, key) in [("showTestAds", setting::admob::TEST_ADS), ("showConsentAtLaunch", setting::admob::CONSENT_AT_LAUNCH), ("tagForChildDirectedTreatment", setting::admob::CHILD_DIRECTED)] {
        if let Some(on) = flag(&admob, field) { set(project, &key, on); }
    }
    for (field, key) in [("androidAppId", setting::admob::ANDROID_APP), ("iosAppId", setting::admob::IOS_APP)] {
        if let Some(v) = text_of(&admob, field) { set(project, &key, v); }
    }
    let rc = file("revenue-cat.yaml");
    for (field, key) in [("appStoreKey", setting::revenuecat::APPLE), ("playStoreKey", setting::revenuecat::GOOGLE), ("webBillingKey", setting::revenuecat::WEB_BILLING)] {
        if let Some(v) = text_of(&rc, field) { set(project, &key, v); }
    }
    for (field, key) in [("debugLoggingEnabled", setting::revenuecat::DEBUG), ("loadDataAfterAppLaunch", setting::revenuecat::LOAD_ON_LAUNCH)] {
        if let Some(on) = flag(&rc, field) { set(project, &key, on); }
    }
    if let Some(on) = flag(&file("push-notifications.yaml"), "autoPromptUsersForNotificationsPermission") { set(project, &setting::push::PERMISSION_ON_LAUNCH, on); }
    if let Some(on) = flag(&file("gemini.yaml"), "enableGemini") { set(project, &setting::gemini::ENABLED, on); }
    // The Supabase Edge Functions (`marketplace_import::files`' supabase-edge-functions.yaml): their code and
    // parameters, which the Edge Function action invokes (`online_actions::edge_function`).
    for e in file("supabase-edge-functions.yaml").get("edgeFunctions").and_then(Value::as_array).cloned().unwrap_or_default() {
        let Some(name) = text_of(&e, "identifier.name").filter(|n| !n.trim().is_empty()) else { continue };
        if project.custom_code.iter().any(|f| f.category == crate::action::online::EDGE && f.name == name) { continue }
        let parameters = e.get("parameters").and_then(Value::as_array).cloned().unwrap_or_default().iter().filter_map(|p| {
            let scalar = text_of(p, "dataType.scalarType").or_else(|| text_of(p, "dataType.listType.scalarType")).unwrap_or_default();
            let ty = match scalar.as_str() { "Integer" => "int", "Double" => "double", "Boolean" => "bool", "Color" => "Color", "DateTime" => "DateTime", "String" | "ImagePath" | "VideoPath" | "AudioPath" => "String", _ => "dynamic" };
            Some(crate::editor::code::custom::Parameter { name: text_of(p, "identifier.name")?, ty: ty.into(), is_list: at(p, "dataType.listType").is_some(), nullable: flag(p, "dataType.nonNullable") != Some(true) })
        }).collect();
        project.custom_code.push(crate::editor::data::sources::SourceFile {
            name, category: crate::action::online::EDGE.into(), description: text_of(&e, "description").unwrap_or_default(),
            source: text_of(&e, "code").unwrap_or_default(), parameters, return_type: "dynamic".into(), include_context: false, ..Default::default()
        });
    }
    // The AI agents (`marketplace_import::files`' ai-agents.yaml): Send Message to an agent names one by its key.
    for a in file("ai-agents.yaml").get("agents").and_then(Value::as_array).cloned().unwrap_or_default() {
        let Some(name) = text_of(&a, "identifier.name").or_else(|| text_of(&a, "name")) else { continue };
        if project.ai_agents.iter().any(|x| x.name == name) { continue }
        let mut agent = crate::editor::data::schema::AiAgent { name, ..Default::default() };
        if let Some(d) = text_of(&a, "description") { agent.description = d; }
        if let Some(p) = text_of(&a, "aiModel.provider") { agent.provider = p; }
        if let Some(m) = text_of(&a, "aiModel.model") { agent.model = m; }
        if let Some(t) = num(&a, "aiModel.parameters.temperature.inputValue") { agent.temperature = t; }
        if let Some(t) = num(&a, "aiModel.parameters.topP.inputValue") { agent.top_p = t; }
        if let Some(t) = num(&a, "aiModel.parameters.maxTokens.inputValue") { agent.max_tokens = t.max(0.0) as u32; }
        for m in a.pointer("/aiModel/messages").and_then(Value::as_array).cloned().unwrap_or_default() {
            let text = text_of(&m, "text").unwrap_or_default();
            match text_of(&m, "role").as_deref() {
                Some("SYSTEM") => agent.system_message = text,
                Some(role) => agent.preloaded.push(crate::editor::data::schema::KeyValue { key: role.to_lowercase(), value: text }),
                None => {}
            }
        }
        if let Some(r) = text_of(&a, "responseOptions.responseType") { agent.response_type = r; }
        for t in a.pointer("/requestOptions/requestTypes").and_then(Value::as_array).cloned().unwrap_or_default() {
            match t.as_str() { Some("IMAGE") => agent.image = true, Some("AUDIO") => agent.audio = true, Some("VIDEO") => agent.video = true, Some("PDF") => agent.pdf = true, _ => {} }
        }
        project.ai_agents.push(agent);
    }
    let platforms = file("platforms.yaml");
    for (field, key) in [("enableWeb", setting::platform::WEB), ("enableMacos", setting::platform::MACOS), ("enableWindows", setting::platform::WINDOWS), ("enableLinux", setting::platform::LINUX)] {
        if let Some(on) = flag(&platforms, field) { set(project, &key, on); }
    }
    let download = file("download-code-settings.yaml");
    if let Some(on) = flag(&download, "applyFixesToGithub") { set(project, &setting::github::DART_FIX, on); }
    if let Some(on) = flag(&download, "applyFixesToDownload") { set(project, &setting::download::DART_FIX, on); }
    // Supabase (miscellaneous.yaml › backend, postgres.yaml): its URL and anon key when the archive has them.
    let misc = file("miscellaneous.yaml");
    let supabase = at(&misc, "backend.supabaseConfig").or_else(|| at(&misc, "backend.supabaseSelfHostedConfig")).cloned().unwrap_or(Value::Null);
    if let Some(url) = text_of(&supabase, "projectConfig.apiUrl").or_else(|| text_of(&supabase, "projectConfig.url")) { set(project, &setting::supabase::URL, url); set(project, &setting::supabase::ENABLED, true); }
    if let Some(key) = text_of(&supabase, "projectConfig.anonKey") { set(project, &setting::supabase::ANON_KEY, key); }
    if flag(&supabase, "projectConfig.enabled") == Some(true) { set(project, &setting::supabase::ENABLED, true); }
    // Web publishing (web-publishing.yaml › webSettings.PROD).
    let web = file("web-publishing.yaml");
    if let Some(sub) = text_of(&web, "webSettings.PROD.subdomain") { set(project, &setting::web::SUBDOMAIN, sub); }
    if let Some(o) = text_of(&web, "webSettings.PROD.orientation") {
        set(project, &setting::app::ORIENTATION, if o.starts_with("PORTRAIT") { "Portrait" } else if o.starts_with("LANDSCAPE") { "Landscape" } else { "None" });
    }
    // Mobile deployment (mobile-deployment.yaml): the App Store and Google Play settings, not the App Store private
    // key (a secret: entered again in Settings › Mobile Deployment).
    let deploy = file("mobile-deployment.yaml");
    if let Some(prod) = at(&deploy, "codemagicSettingsMap.PROD") {
        for (path, key) in [("appStoreSettings.ascKeyId", setting::deploy::ASC_KEY_ID), ("appStoreSettings.ascIssuerId", setting::deploy::ASC_ISSUER), ("appStoreSettings.ascAppId", setting::deploy::APP_ID), ("buildVersion.buildVersion", setting::deploy::VERSION)] {
            if let Some(v) = text_of(prod, path) { set(project, &key, v); }
        }
        if let Some(track) = text_of(prod, "playStoreSettings.playTrack") { set(project, &setting::deploy::TRACK, track.to_lowercase()); }
        if text_of(prod, "appStoreSettings.ascPrivateKey").is_some_and(|k| !k.is_empty()) {
            notes.push("mobile-deployment.yaml: the App Store Connect private key isn't imported (enter it again in Settings › Mobile Deployment)".into());
        }
    }
    // Permissions (permissions.yaml): the app's own, with their messages; the others are custom permissions (Settings ›
    // Permissions › Custom: their iOS key, Android name and message, as FlutterFlow lists them).
    let mut custom: Vec<Vec<String>> = vec![];
    for p in file("permissions.yaml").get("userDefinedPermissions").and_then(Value::as_array).cloned().unwrap_or_default() {
        let message = text_of(&p, "message.textValue.inputValue").unwrap_or_default();
        let name = match text_of(&p, "type").as_deref() {
            Some("CAMERA") => "Camera", Some("MICROPHONE") => "Microphone", Some("PHOTO_LIBRARY") => "Photo Library", Some("LOCATION") => "Location",
            Some("CONTACTS") => "Contacts", Some("CALENDAR") => "Calendar", Some("BLUETOOTH") => "Bluetooth", Some("NOTIFICATIONS") => "Notifications",
            _ => {
                let ios = text_of(&p, "names.iosName").unwrap_or_default();
                let android = text_of(&p, "names.androidName").unwrap_or_default();
                if !ios.is_empty() || !android.is_empty() { custom.push(vec!["Custom".into(), ios, android, message, String::new()]); }
                continue;
            }
        };
        set(project, &setting::perm::on(name), true);
        set(project, &setting::perm::message(name), message);
    }
    if !custom.is_empty() { setting::perm::CUSTOM.set_rows(project, &custom); }
    // App assets (app-assets.yaml): icon, splash, error image.
    let assets = file("app-assets.yaml");
    for (path, key) in [("appIconPath", setting::assets::LAUNCHER_ICON), ("splashImage.path", setting::assets::SPLASH_IMAGE), ("errorImagePath", setting::assets::ERROR_IMAGE),
        ("androidAdaptiveIcon.foregroundImagePath", setting::assets::ADAPTIVE_ICON), ("webFaviconPath", setting::assets::FAVICON), ("faviconPath", setting::assets::FAVICON)] {
        if let Some(p) = text_of(&assets, path).filter(|p| !p.is_empty()) { set(project, &key, asset(&p)); }
    }
    if let Some(c) = colour_hex(project, at(&assets, "splashImage.backgroundColor")) { set(project, &setting::assets::SPLASH_COLOR, c); }
    if let Some(c) = colour_hex(project, at(&assets, "androidAdaptiveIcon.backgroundColor")) { set(project, &setting::assets::ADAPTIVE_BACKGROUND, c); }
    if let Some(ms) = num(&assets, "splashImage.minSplashScreenDuration") { set(project, &setting::assets::SPLASH_DURATION, ms as u32); }
    if let Some(fit) = text_of(&assets, "splashImage.fit") {
        let label = match fit.as_str() { "FF_BOX_FIT_COVER" => "Cover", "FF_BOX_FIT_FILL" => "Fill", "FF_BOX_FIT_FIT_WIDTH" => "Fit Width", "FF_BOX_FIT_FIT_HEIGHT" => "Fit Height", _ => "Contain" };
        set(project, &setting::assets::SPLASH_FIT, label);
    }
    for (side, key) in [("width", setting::assets::SPLASH_WIDTH), ("height", setting::assets::SPLASH_HEIGHT)] {
        if let Some(px) = num(&assets, &format!("splashImage.dimensions.{side}.pixelsValue.inputValue")) { set(project, &key, px); }
        // A share of the screen: on the 393 dp wide phone the canvas shows.
        else if let Some(pc) = num(&assets, &format!("splashImage.dimensions.{side}.percentOfScreenSizeValue.inputValue")) { set(project, &key, (pc / 100.0 * 393.0).round()); }
    }
    // The loading indicator (theme.yaml › loadingIndicatorStyle).
    let theme = file("theme.yaml");
    if let Some(style) = theme.get("loadingIndicatorStyle") {
        let kind = match text_of(style, "type").as_deref() {
            Some("SK_THREE_BOUNCE") => "Three Bounce", Some("SK_FADING_CIRCLE") => "Fading Circle", Some("SK_PULSE") | Some("SK_RIPPLE") | Some("SK_DOUBLE_BOUNCE") => "Pulse",
            Some("SK_WAVE") => "Wave", Some("LINEAR") => "Linear", _ => "Circular",
        };
        set(project, &setting::assets::LOADING_INDICATOR, kind);
        if let Some(c) = colour_hex(project, style.get("color")) { set(project, &setting::assets::LOADING_COLOR, c); }
        if let Some(d) = num(style, "diameter") { set(project, &setting::assets::LOADING_SIZE, d); }
    }
    // The default app bar (app-bar.yaml).
    let bar = file("app-bar.yaml");
    if bar.is_object() {
        if let Some(c) = colour_hex(project, bar.get("backgroundColor")) { set(project, &setting::appbar::BACKGROUND, c); }
        if let Some(e) = num(&bar, "elevation") { set(project, &setting::appbar::ELEVATION, e); }
        if let Some(c) = colour_hex(project, at(&bar, "defaultIcon.colorValue")) { set(project, &setting::appbar::ICON_COLOR, c); }
        if let Some(c) = colour_hex(project, at(&bar, "textStyle.colorValue")) { set(project, &setting::appbar::TITLE_COLOR, c); }
        if let Some(s) = num(&bar, "textStyle.fontSizeValue.inputValue") { set(project, &setting::appbar::TITLE_SIZE, s); }
        if let Some(on) = flag(&bar, "addOnNewPages") { set(project, &setting::appbar::SHOW, on); }
        if let Some(on) = flag(&bar, "centerTitle") { set(project, &setting::appbar::CENTER_TITLE, on); }
        if let Some(name) = text_of(&bar, "defaultIcon.iconDataValue.inputValue.name") {
            set(project, &setting::appbar::BACK, if name.contains("chevron") || name.contains("ios") { "Chevron" } else { "Arrow" });
        }
    }
    // The FlutterFlow libraries the project uses (dependencies.yaml).
    let libraries: Vec<Vec<String>> = file("dependencies.yaml").get("dependencies").and_then(Value::as_array).cloned().unwrap_or_default().iter()
        .filter_map(|d| Some(vec![text_of(d, "name")?, text_of(d, "projectId").unwrap_or_default(), text_of(d, "version").unwrap_or_default()])).collect();
    if !libraries.is_empty() { setting::deps::LIBRARIES.set_rows(project, &libraries); }
    // Custom files (custom-file/): main.dart's initial and final actions, Info.plist and entitlements entries.
    let mut config = crate::editor::code::file_editor::configuration(project);
    for (path, v) in defs(files, "custom-file") {
        let _ = path;
        let target = match text_of(&v, "type").as_deref() {
            Some("MAIN") => crate::editor::code::file_editor::MAIN, Some("INFO_PLIST") => "ios/Runner/Info.plist", Some("ENTITLEMENTS") => "ios/Runner/Runner.entitlements",
            Some("ANDROID_MANIFEST") => "android/app/src/main/AndroidManifest.xml", Some("APP_DELEGATE") => "ios/Runner/AppDelegate.swift",
            Some("BUILD_GRADLE") => "android/app/build.gradle", Some("PROGUARD") => "android/app/proguard-rules.pro", _ => continue,
        };
        let settings = config.files.entry(target.to_string()).or_default();
        for a in v.get("actions").and_then(Value::as_array).cloned().unwrap_or_default() {
            // By its key: the reference keeps the name the action had when it was added (PNTA's
            // « pntaInitializeMain », now « pntaInitialize »).
            let current = text_of(&a, "identifier.key").and_then(|k| yaml(files, &format!("custom-actions/id-{k}.yaml"))).and_then(|d| text_of(&d, "identifier.name"));
            let Some(name) = current.or_else(|| text_of(&a, "identifier.name")) else { continue };
            let list = if text_of(&a, "type").as_deref() == Some("FINAL_ACTION") { &mut settings.final_actions } else { &mut settings.initial_actions };
            if !list.contains(&name) { list.push(name); }
        }
        for h in v.get("hooks").and_then(Value::as_array).cloned().unwrap_or_default() {
            let kind = match text_of(&h, "type").as_deref() {
                Some("INFO_PLIST_PROPERTY") => "property", Some("ENTITLEMENT") => "entitlement", Some("ACTIVITY_TAG") => "activity", Some("APPLICATION_TAG") => "application",
                Some("APP_COMPONENT_TAG") => "component", Some("PROGUARD_RULE") => "rule", Some("GRADLE_DEPENDENCY") => "dependency", Some("GRADLE_PLUGIN") => "plugin",
                Some("GRADLE_REPOSITORY") => "repository", Some("APP_DELEGATE_IMPORT") => "import", Some("APP_DELEGATE_SNIPPET") => "snippet", _ => continue,
            };
            let mut value = text_of(&h, "content").unwrap_or_default();
            // An entitlement written as its key alone (« Waveform Display »'s audio-input): a capability's switch,
            // whose value is true; a plist key needs one.
            if kind == "entitlement" && value.trim_end().ends_with("</key>") && value.matches("<key>").count() == 1 { value = format!("{}\n<true/>", value.trim_end()); }
            let entry = crate::editor::code::file_editor::FileEntry { kind: kind.into(), name: text_of(&h, "identifier.name").unwrap_or_default(), value };
            if !settings.entries.iter().any(|e| e.kind == entry.kind && e.name == entry.name) { settings.entries.push(entry); }
        }
        // The {{variables}} its hooks use: a typed value, else one the library's user sets (a Library Value, which a
        // clone of the library itself leaves empty: Branch's « branchKey »).
        for p in v.get("parameters").and_then(Value::as_object).map(|o| o.values().cloned().collect::<Vec<_>>()).unwrap_or_default() {
            let Some(name) = text_of(&p, "parameter.identifier.name") else { continue };
            if settings.variables.iter().any(|x| x.name == name) { continue; }
            let ty = match text_of(&p, "parameter.dataType.scalarType").as_deref() { Some("Integer") => "Integer", Some("Double") => "Double", Some("Boolean") => "Boolean", _ => "String" };
            let value = text_of(&p, "value.inputValue.serializedValue").unwrap_or_default();
            settings.variables.push(crate::editor::code::file_editor::FileVariable { name, ty: ty.into(), value });
        }
    }
    if !config.files.is_empty() { crate::editor::code::file_editor::store(project, &config); }
}


// ---------------------------------------------------------------- custom functions

/// A function's or argument's type in Dart: (type, list, nullable). A data struct is its class (« AppBoardStruct »).
fn dart_type(t: &Value, keys: &Keys) -> (String, bool, bool) {
    let list = t.get("listType").is_some();
    let scalar = text_of(t, "scalarType").or_else(|| text_of(t, "listType.scalarType")).unwrap_or_default();
    // By its key first: a reference keeps the name the struct had when it was made (VocoStar's « appVocal », now
    // « appVocals »).
    let structure = Some(struct_of(t, keys)).filter(|s| !s.is_empty())
        .or_else(|| text_of(t, "subType.dataStructIdentifier.name").or_else(|| text_of(t, "listType.subType.dataStructIdentifier.name"))).unwrap_or_default();
    let ty = match scalar.as_str() {
        "Integer" => "int".to_string(), "Double" => "double".into(), "Boolean" => "bool".into(), "DateTime" => "DateTime".into(), "Color" => "Color".into(),
        "String" | "ImagePath" | "VideoPath" | "AudioPath" => "String".into(),
        "DataStruct" if !structure.is_empty() => format!("{}Struct", crate::export::codegen::pascal(&structure)),
        _ => "dynamic".into(),
    };
    (ty, list, flag(t, "nonNullable") != Some(true))
}

/// The custom functions (custom-functions/id-<key>.yaml, its code in function-code.dart): FlutterFlow keeps only the
/// body; the function is written whole, its arguments and return typed as declared (a data struct by its class),
/// the body between the markers the editor keeps it in. Before, none was read (VocoStar's 7).
pub fn custom_functions(files: &BTreeMap<String, String>, project: &mut Project, keys: &Keys) -> usize {
    let mut added = 0;
    let functions: Vec<String> = defs(files, "custom-functions").into_iter().filter_map(|(_, v)| text_of(&v, "identifier.name")).collect();
    for (path, v) in defs(files, "custom-functions") {
        let Some(name) = text_of(&v, "identifier.name") else { continue };
        if project.custom_code.iter().any(|f| f.category == "Functions" && f.name == name) { continue; }
        let body = files.get(&format!("{}/function-code.dart", path.trim_end_matches(".yaml"))).cloned().unwrap_or_default();
        let mut structs: Vec<String> = vec![];
        let mut parameters = vec![];
        for a in v.get("arguments").or_else(|| v.get("parameters")).and_then(Value::as_array).cloned().unwrap_or_default() {
            let Some(arg) = text_of(&a, "identifier.name") else { continue };
            let (ty, is_list, nullable) = dart_type(a.get("dataType").unwrap_or(&Value::Null), keys);
            if ty.ends_with("Struct") { structs.push(ty.clone()); }
            parameters.push(crate::editor::code::custom::Parameter { name: arg, ty, is_list, nullable });
        }
        let (return_type, return_list, return_nullable) = match at(&v, "returnParameter.dataType") {
            Some(t) => dart_type(t, keys),
            None => ("void".into(), false, false),
        };
        if return_type.ends_with("Struct") { structs.push(return_type.clone()); }
        // What the body uses: the original's automatic imports, only those it needs (an unused one is a warning).
        let mut head = String::new();
        if ["jsonDecode", "jsonEncode", "utf8", "base64", "json.", "latin1", "ascii"].iter().any(|w| body.contains(w)) { head.push_str("import 'dart:convert';
"); }
        if body.contains("Uint8List") || body.contains("ByteData") { head.push_str("import 'dart:typed_data';\n"); }
        // A place (LatLng), a file: FlutterFlow's custom functions file imports them.
        if body.contains("LatLng") || parameters.iter().any(|p| p.ty.contains("LatLng")) || return_type.contains("LatLng") {
            head.push_str(&format!("import '{}';\n", crate::export::codegen::Names::FLUTTERFLOW.support_import("lat_lng.dart")));
        }
        // Another custom function: FlutterFlow keeps them all in one file, the export one file each (index.dart).
        if functions.iter().any(|f| f != &name && body.contains(&format!("{f}("))) { head.push_str("import '/custom_code/functions/index.dart';\n"); }
        if body.contains("math.") { head.push_str("import 'dart:math' as math;
"); }
        if ["Color", "Colors", "Widget", "Icons", "TimeOfDay"].iter().any(|w| body.contains(w)) || return_type == "Color" || parameters.iter().any(|p| p.ty == "Color") { head.push_str("import 'package:flutter/material.dart';
"); }
        if ["DateFormat", "NumberFormat"].iter().any(|w| body.contains(w)) { head.push_str("import 'package:intl/intl.dart';
"); }
        for dt in &project.data_types {
            let class = format!("{}Struct", crate::export::codegen::pascal(&dt.name));
            if structs.contains(&class) || body.contains(&class) { head.push_str(&format!("import '/backend/schema/structs/{}_struct.dart';\n", crate::export::codegen::snake(&dt.name))); }
        }
        if !head.is_empty() { head.push('\n'); }
        let args: Vec<String> = parameters.iter().map(|p| format!("{} {}", crate::editor::code::custom::ty(&p.ty, p.is_list, p.nullable), p.name)).collect();
        let ret = crate::editor::code::custom::ty(&return_type, return_list, return_nullable);
        let body = if body.ends_with('\n') { body } else { format!("{body}\n") };
        let source = format!("{head}{ret} {name}({}) {{\n  /// MODIFY CODE ONLY BELOW THIS LINE\n\n{body}\n  /// MODIFY CODE ONLY ABOVE THIS LINE\n}}\n", args.join(", "));
        project.custom_code.push(crate::editor::data::sources::SourceFile {
            name, category: "Functions".into(), description: text_of(&v, "description").unwrap_or_default(), source, parameters,
            return_type, return_list, return_nullable, include_context: false, ..Default::default()
        });
        added += 1;
    }
    added
}

// ---------------------------------------------------------------- media

/// The project's id in the archive's file paths (« projects/<id>/assets/… »), the one most of them name.
pub fn project_id(referenced: &std::collections::BTreeSet<String>, archive: Option<&Path>) -> Option<String> {
    archive.and_then(|a| a.file_stem()).map(|s| s.to_string_lossy().split("_yamls").next().unwrap_or("").to_string())
        .filter(|id| referenced.iter().any(|p| p.starts_with(&format!("projects/{id}/"))))
        .or_else(|| {
            let mut counts: HashMap<&str, usize> = HashMap::new();
            for p in referenced { if let Some(id) = p.split('/').nth(1) { *counts.entry(id).or_default() += 1; } }
            counts.into_iter().max_by_key(|(n, c)| (*c, std::cmp::Reverse(*n))).map(|(id, _)| id.to_string())
        })
}

/// The media of the project's code export beside the archive (FlutterFlow's « Download Code »: a folder named by the
/// project id, or holding a pubspec.yaml, with assets/images, videos, audios, jsons, pdfs, rive_animations): the
/// files the project uploaded, the ones no widget names too (VocoStar's 001-003.mp4, paywall.png). FlutterFlow's
/// placeholder favicon.png in each folder, the icons it makes from the app's settings and the fonts (declared apart)
/// aren't.
pub fn code_export_media(archive: Option<&Path>, project_id: Option<&str>) -> Vec<PathBuf> {
    let Some(dir) = archive.and_then(Path::parent) else { return vec![] };
    let Ok(entries) = std::fs::read_dir(dir) else { return vec![] };
    let mut roots: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.is_dir()).filter(|p| {
        let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        project_id.is_some_and(|id| name == id || name.starts_with(&format!("{id}_")) || name.starts_with(&format!("{id}-")))
    }).collect();
    roots.sort();
    let mut out = vec![];
    for root in roots.into_iter().filter(|r| r.join("pubspec.yaml").is_file() || r.join("assets").is_dir()) {
        for kind in ["images", "videos", "audios", "jsons", "pdfs", "rive_animations"] {
            let Ok(files) = std::fs::read_dir(root.join("assets").join(kind)) else { continue };
            let mut files: Vec<PathBuf> = files.flatten().map(|e| e.path()).filter(|p| p.is_file()).filter(|p| {
                let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                // FlutterFlow writes these from the app's settings, they aren't uploads (app-assets.yaml names the uploads).
                !name.starts_with('.') && !matches!(name.as_str(), "favicon.png" | "app_launcher_icon.png" | "adaptive_foreground_icon.png" | "error_image.png" | "splash_image.png")
            }).collect();
            files.sort();
            out.extend(files);
        }
    }
    out
}

/// Every file the project names on this computer (its media, app assets, fonts, the images and animations of its
/// widgets): copied into `dir` as a media added by hand is (`media::import_file`), and named there, relative to
/// `base` when the folder is inside it (« vocostar.media/logo_<hash>.png », the same on every machine). Returns the
/// files copied.
pub fn own_media(project: &mut Project, dir: &Path, base: Option<&Path>) -> Result<usize, String> {
    let mut sources = crate::render::media::sources(project);
    for value in project.settings.iter().filter(|(k, _)| k.starts_with(setting::theme::TEXT_FONTS.name()) || k.starts_with(setting::theme::ICON_FONTS.name())).map(|(_, v)| v.clone()).collect::<Vec<_>>() {
        if let Ok(map) = serde_json::from_str::<BTreeMap<String, Value>>(&value) {
            for v in map.values() {
                match v { Value::String(s) => { sources.insert(s.clone()); } Value::Array(a) => sources.extend(a.iter().filter_map(|x| x.as_str().map(str::to_string))), _ => {} }
            }
        }
    }
    let mut moved: Vec<(String, String)> = vec![];
    for source in sources {
        let path = Path::new(&source);
        if crate::render::media::is_remote(&source) || !path.is_absolute() || !path.is_file() || path.starts_with(dir) { continue; }
        let copied = crate::render::media::import_file(path, dir)?;
        let named = base.and_then(|b| Path::new(&copied).strip_prefix(b).ok()).map(|r| r.to_string_lossy().replace('\\', "/")).unwrap_or(copied);
        moved.push((source, named));
    }
    if moved.is_empty() { return Ok(0); }
    // Every place a file is named (widgets, settings, bindings, the media list): the project as text, each name
    // replaced as a whole JSON string.
    let mut text = serde_json::to_string(project).map_err(|e| e.to_string())?;
    for (from, to) in &moved {
        let (from, to) = (serde_json::to_string(from).unwrap_or_default(), serde_json::to_string(to).unwrap_or_default());
        text = text.replace(&from, &to);
        // Inside a setting's JSON value (« theme.icon_fonts »), the name is escaped once more.
        let (from_inner, to_inner) = (serde_json::to_string(&from).unwrap_or_default(), serde_json::to_string(&to).unwrap_or_default());
        text = text.replace(&from_inner[1..from_inner.len() - 1], &to_inner[1..to_inner.len() - 1]);
    }
    *project = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let mut seen = std::collections::BTreeSet::new();
    project.assets.retain(|a| seen.insert(a.clone()));
    Ok(moved.len())
}

/// The data structs a reference names by an earlier name: a reference keeps the name the struct had when it was made
/// (VocoStar's app state « authUserData: Data (users) » points at the struct « user », key 42en8; « supportMessages »
/// at « appSupportMessages »). Each variable, field and event data type naming one is renamed to the struct's name now.
/// The (name, key) pairs an identifier field (`dataStructIdentifier`, `enumIdentifier`) gives in the archive's files,
/// in YAML (`name: x` on the lines after it) or in JSON (`"name":"x"` in its object): a reference keeps the name the
/// definition had when it was made.
fn identifier_refs(files: &BTreeMap<String, String>, field: &str) -> Vec<(String, String)> {
    let mut out = vec![];
    for text in files.values() {
        let mut rest = text.as_str();
        while let Some(at) = rest.find(field) {
            rest = &rest[at + field.len()..];
            let tail = rest.trim_start_matches('"').trim_start();
            let Some(tail) = tail.strip_prefix(':') else { continue };
            // Its object: JSON up to its closing brace, YAML its next two lines.
            let block: String = if tail.trim_start().starts_with('{') { tail[..tail.find('}').unwrap_or(tail.len().min(300))].to_string() } else { tail.lines().skip(1).take(2).collect::<Vec<_>>().join("\n") };
            let value = |k: &str| -> Option<String> {
                if let Some(i) = block.find(&format!("\"{k}\"")) {
                    let v = block[i + k.len() + 2..].trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
                    return Some(v[..v.find('"')?].to_string());
                }
                block.lines().find_map(|l| l.trim().strip_prefix(&format!("{k}:")).map(|v| v.trim().trim_matches('"').to_string()))
            };
            if let (Some(name), Some(key)) = (value("name"), value("key")) { out.push((name, key)); }
        }
    }
    out
}

/// The data structs and enums a reference names by an earlier name: a reference keeps the name the definition had
/// when it was made (VocoStar's app state « authUserData: Data (users) » points at the struct « user », key 42en8;
/// « supportMessages » at « appSupportMessages »; Autocomplete's struct field « type: Modifier » at the enum
/// « ModifierType »). Each variable, field and event data type naming one is renamed to its name now.
pub fn rename_structs(files: &BTreeMap<String, String>, project: &mut Project) {
    // A struct's earlier name and an enum's are apart (Autocomplete has a struct « Modifier » and an enum once named so).
    let (mut renames, mut enum_renames): (HashMap<String, String>, HashMap<String, String>) = Default::default();
    for (field, dirs, current, renames) in [
        ("dataStructIdentifier", &["data-structs"][..], project.data_types.iter().map(|d| d.name.clone()).collect::<Vec<_>>(), &mut renames),
        ("enumIdentifier", &["enums", "enum", "custom-enums"][..], project.enums.iter().map(|e| e.name.clone()).collect(), &mut enum_renames),
    ] {
        for (name, key) in identifier_refs(files, field) {
            let Some(now) = dirs.iter().find_map(|d| yaml(files, &format!("{d}/id-{key}.yaml"))).and_then(|d| text_of(&d, "identifier.name").or_else(|| text_of(&d, "name"))) else { continue };
            if now != name && !current.contains(&name) { renames.insert(name, now); }
        }
    }
    if renames.is_empty() && enum_renames.is_empty() { return; }
    let fix = |v: &mut Variable| {
        let table = if v.ty == VarType::Enum { &enum_renames } else { &renames };
        if let Some(now) = table.get(&v.data_type) { v.data_type = now.clone(); }
    };
    project.app_state.iter_mut().chain(project.constants.iter_mut()).for_each(fix);
    for p in project.pages.iter_mut() { p.state.iter_mut().chain(p.params.iter_mut()).for_each(fix); }
    for c in project.components.iter_mut() {
        let i = &mut c.root.inspector;
        i.component_state.iter_mut().chain(i.component_parameters.iter_mut()).for_each(fix);
    }
    for d in project.data_types.iter_mut().chain(project.collections.iter_mut()) { d.fields.iter_mut().for_each(fix); }
    for b in project.action_blocks.iter_mut() { b.params.iter_mut().for_each(fix); }
    for e in project.app_events.iter_mut() { if let Some(now) = renames.get(&e.data_type) { e.data_type = now.clone(); } }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn archive(files: &[(&str, &str)]) -> BTreeMap<String, String> {
        files.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn a_query_returning_one_document_is_a_single_document_query() {
        // Meal Planner's Profile: « company_information », a Document (not a list of them): its fields read from the
        // document, not from a list (« Invalid argument (index): "email" » in the browser).
        let one: Value = crate::editor::data::yaml_edit::to_json("returnParameter:\n  dataType:\n    scalarType: Document\n    subType:\n      collectionIdentifier:\n        name: company_information\nfirestore:\n  collectionIdentifier:\n    name: company_information\n").unwrap();
        let list: Value = crate::editor::data::yaml_edit::to_json("returnParameter:\n  dataType:\n    listType:\n      scalarType: Document\nfirestore:\n  collectionIdentifier:\n    name: meals\n").unwrap();
        let mut value = |_: &Value| None;
        assert!(backend_query(&one, &Keys::default(), &mut value).unwrap().single);
        assert!(!backend_query(&list, &Keys::default(), &mut value).unwrap().single);
    }

    #[test]
    fn a_supabase_query_keeps_its_table_filters_ordering_limit_and_cache() {
        let request: Value = crate::editor::data::yaml_edit::to_json("postgres:\n  tableIdentifier:\n    name: users_medias\n  filters:\n    - fieldIdentifier:\n        name: user_id\n      relation: EQUAL_TO\n      value:\n        inputValue:\n          serializedValue: abc\n  orderBys:\n    - fieldIdentifier:\n        name: created_at\n      descending: true\n  limit: 20\n  isSingleRow: false\n  isStreamingSupabaseQuery: true\nrequestManagerSettings:\n  useRequestManager: true\n  scope: APP\n  managerIdentifier:\n    key: k1\n").unwrap();
        let keys = Keys { query_caches: HashMap::from([("k1".to_string(), "userMedias".to_string())]), ..Default::default() };
        let mut value = |v: &Value| text_of(v, "inputValue.serializedValue").map(|s| Input::literal(VarType::String, s));
        let q = backend_query(&request, &keys, &mut value).unwrap();
        assert_eq!((q.kind, q.source.as_str(), q.limit, q.listen_for_changes), (QueryKind::Supabase, "users_medias", 20, true));
        assert_eq!((q.filters[0].field.as_str(), q.filters[0].relation.as_str(), q.filters[0].value.value.as_str()), ("user_id", "Equal To", "abc"));
        assert_eq!((q.orders[0].field.as_str(), q.orders[0].descending), ("created_at", true));
        assert!(q.cache.enabled);
        assert_eq!((q.cache.scope.as_str(), q.cache.name.as_str()), ("App Level", "userMedias"));
    }

    #[test]
    fn a_firestore_query_reads_its_where_group() {
        let request: Value = crate::editor::data::yaml_edit::to_json("firestore:\n  collectionIdentifier:\n    name: posts\n  where:\n    isAnd: false\n    filters:\n      - collectionFieldIdentifier:\n          name: author\n        relation: NOT_EQUAL_TO\n        value:\n          inputValue:\n            serializedValue: me\n      - collectionFieldIdentifier:\n          name: tags\n        relation: ARRAY_CONTAINS\n  singleTimeQuery: true\n  limit: 5\n").unwrap();
        let q = backend_query(&request, &Keys::default(), &mut |_| None).unwrap();
        assert_eq!((q.kind, q.source.as_str(), q.limit, q.single_time, q.filter_any), (QueryKind::Collection, "posts", 5, true, true));
        assert_eq!(q.filters.iter().map(|f| (f.field.as_str(), f.relation.as_str())).collect::<Vec<_>>(), [("author", "Not Equal To"), ("tags", "Array Contains")]);
    }

    #[test]
    fn folders_nest_and_hold_their_pages_and_components() {
        let files = archive(&[("folders.yaml", "rootFolders:\n  - key: f1\n    name: pages\n    children:\n      - key: f2\n        name: OnBoard\n      - key: f4\n        name: main\n  - key: f3\n    name: components\n  - key: __ff_custom_code__\n    name: CustomCode\n    children:\n      - key: __ff_custom_code_functions__\n        name: Functions\n      - key: __ff_custom_code_actions__\n        name: Actions\nwidgetClassKeyToFolderKey:\n  Scaffold_p1: f2\n  Container_c1: f3\n  Scaffold_gone: f2\n")]);
        let mut project = Project::blank("A");
        let pages = HashMap::from([("Scaffold_p1".to_string(), 11)]);
        let components = HashMap::from([("Container_c1".to_string(), 22)]);
        assert_eq!(folders(&files, &mut project, &pages, &components), 7);
        let c = crate::editor::code::file_editor::configuration(&project);
        let onboard = c.folders.iter().find(|f| f.name == "OnBoard").unwrap();
        assert_eq!((onboard.parent.as_str(), onboard.pages.as_slice()), ("pages", &[11u64][..]));
        assert_eq!(c.folders.iter().find(|f| f.name == "components").unwrap().components, [22]);
        // By name whatever the case, as FlutterFlow 7.2.44 lists them (evidence/vocostar-panels-20261120/flutterflow/01).
        assert_eq!(c.folder_tree().iter().map(|(i, d)| (c.folders[*i].name.as_str(), *d)).collect::<Vec<_>>(),
            [("components", 0), ("CustomCode", 0), ("Actions", 1), ("Functions", 1), ("pages", 0), ("main", 1), ("OnBoard", 1)]);
        // The custom code sits in its category's folder unless a folder lists it.
        let action = crate::editor::data::sources::SourceFile { name: "share".into(), category: "Actions".into(), ..Default::default() };
        assert_eq!(c.source_folder(&action).map(|i| c.folders[i].name.as_str()), Some("Actions"));
        let widget = crate::editor::data::sources::SourceFile { name: "TextArea".into(), category: "Widgets".into(), ..Default::default() };
        assert_eq!(c.source_folder(&widget), None);
    }

    #[test]
    fn action_blocks_and_events_keep_their_names_and_find_each_other_by_key() {
        let files = archive(&[
            ("app-action-components/id-b1.yaml", "identifier:\n  name: getAppVocals\n  key: b1\nparameters:\n  - identifier:\n      name: unlock\n    dataType:\n      scalarType: AudioPath\nactions:\n  rootAction:\n    key: r1\n    action:\n      waitAction:\n        durationMillisValue:\n          inputValue: 300\n      key: a1\n    followUpAction:\n      key: r2\n      action:\n        somethingElse: {}\n        key: a2\ndescription: Loads the vocals\n"),
            ("component/id-Container_c1/widget-class-action-components/id-b2.yaml", "identifier:\n  name: test\n  key: b2\nactions: {}\n"),
            ("app_event/id-e1.yaml", "identifier:\n  name: getAppDatabase\n  key: e1\nname: getAppDatabase\nscope: GLOBAL\nglobalHandlerActionComponentIdentifier:\n  name: refreshAppVocals\n  key: b1\n"),
            ("app_event/id-e2.yaml", "identifier:\n  name: getUserMedia\n  key: e2\nname: getUserMedia\n"),
        ]);
        let keys = keys(&files);
        assert_eq!(keys.action_blocks.get("b1").map(String::as_str), Some("getAppVocals"));
        assert_eq!(keys.app_events.get("e2").map(String::as_str), Some("getUserMedia"));
        let mut project = Project::blank("A");
        let components = HashMap::from([("Container_c1".to_string(), 7)]);
        // The chain is given to the converter (crate::import::flutterflow::action reads it), which says what it read.
        let (read, skipped) = action_blocks(&files, &mut project, &keys, &components, &HashMap::new(), &mut |chain| {
            (if chain.get("rootAction").is_some() { vec![Action::Wait { millis: 300 }] } else { vec![] }, 1)
        });
        assert_eq!((read, skipped), (1, 1));
        let block = project.action_blocks.iter().find(|b| b.name == "getAppVocals").unwrap();
        assert_eq!((block.description.as_str(), block.params[0].ty, block.page), ("Loads the vocals", VarType::AudioPath, None));
        assert_eq!(project.action_blocks.iter().find(|b| b.name == "test").unwrap().page, Some(7));
        app_events(&files, &mut project, &keys);
        let global = project.app_events.iter().find(|e| e.name == "getAppDatabase").unwrap();
        // The handler named by its key: the block's name now, not the one it had (« refreshAppVocals »).
        assert_eq!((global.scope.as_str(), global.handler.as_str()), ("GLOBAL", "getAppVocals"));
        // Without a scope or a handler: local.
        assert_eq!(project.app_events.iter().find(|e| e.name == "getUserMedia").unwrap().scope, "LOCAL");
    }

    #[test]
    fn root_files_become_the_project_settings() {
        let files = archive(&[
            ("app-details.yaml", "name: A\nauthPageInfo:\n  homePageNodeKeyRef:\n    key: Scaffold_home\n  signInPageNodeKeyRef:\n    key: Scaffold_in\nroutingSettings:\n  transition:\n    durationMillis: 250\n  enableRouting: true\n"),
            ("authentication.yaml", "active: true\ncustom:\n  userDataTypeIdentifier:\n    key: d1\n  persistAuthData: false\nfirebaseConfigFileInfos:\n  - webConfig: \"firebase.initializeApp({\\n  \\\"projectId\\\": \\\"my-app\\\",\\n  \\\"storageBucket\\\": \\\"my-app.appspot.com\\\"\\n});\"\n"),
            ("firebase-crashlytics.yaml", "enabled: true\n"),
            ("permissions.yaml", "userDefinedPermissions:\n  - type: CAMERA\n    message:\n      textValue:\n        inputValue: To film you.\n  - names:\n      iosName: NSUserTrackingUsageDescription\n    message:\n      textValue:\n        inputValue: Ads & you.\n"),
            ("app-assets.yaml", "appIconPath: projects/p/assets/k1/icon.png\nsplashImage:\n  path: projects/p/assets/k2/splash.png\n  fit: FF_BOX_FIT_COVER\n  backgroundColor:\n    value: \"4278190080\"\n  minSplashScreenDuration: 4000\n"),
            ("mobile-deployment.yaml", "codemagicSettingsMap:\n  PROD:\n    appStoreSettings:\n      ascKeyId: KEY\n      ascPrivateKey: SECRET\n"),
            ("custom-file/id-MAIN.yaml", "type: MAIN\nactions:\n  - type: INITIAL_ACTION\n    identifier:\n      name: initApp\n"),
            ("custom-file/id-ENTITLEMENTS.yaml", "type: ENTITLEMENTS\nhooks:\n  - type: ENTITLEMENT\n    identifier:\n      name: APS\n    content: <key>aps-environment</key>\n"),
            ("environment-settings.yaml", "currentEnvironment:\n  name: Production\n  key: PROD\nenvironmentValues:\n  - parameter:\n      identifier:\n        name: apiUrl\n      dataType:\n        scalarType: String\n    valuesMap:\n      PROD:\n        serializedValue: https://api\n      DEV:\n        serializedValue: https://dev\n"),
        ]);
        let mut project = Project::blank("A");
        let keys = Keys { data_structs: HashMap::from([("d1".to_string(), "users".to_string())]), ..Default::default() };
        let pages = HashMap::from([("Scaffold_home".to_string(), 1), ("Scaffold_in".to_string(), 2)]);
        let mut notes = vec![];
        settings(&files, &mut project, &keys, &pages, &|p| format!("/media/{}", p.rsplit('/').next().unwrap_or(p)), &mut notes);
        environment(&files, &mut project);
        let get = |k: &setting::Key| k.raw(&project).cloned().unwrap_or_default();
        assert_eq!((get(&setting::auth::TYPE), get(&setting::auth::USER_DATA_TYPE), get(&setting::app::LOGGED_IN_PAGE), project.initial_page), ("Custom".into(), "users".into(), "1".into(), 2));
        assert_eq!((get(&setting::firebase::PROJECT_ID), get(&setting::firebase::CRASHLYTICS), get(&setting::routing::TRANSITION_MS)), ("my-app".into(), "true".into(), "250".into()));
        assert_eq!((get(&setting::perm::on("Camera")), get(&setting::perm::message("Camera"))), ("true".into(), "To film you.".into()));
        assert_eq!((get(&setting::assets::LAUNCHER_ICON), get(&setting::assets::SPLASH_FIT), get(&setting::assets::SPLASH_COLOR), get(&setting::assets::SPLASH_DURATION)), ("/media/icon.png".into(), "Cover".into(), "#000000".into(), "4000".into()));
        assert_eq!(get(&setting::deploy::ASC_KEY_ID), "KEY");
        assert!(!project.settings.values().any(|v| v.contains("SECRET")) && notes.len() == 1);
        let c = crate::editor::code::file_editor::configuration(&project);
        assert_eq!(c.files[crate::editor::code::file_editor::MAIN].initial_actions, ["initApp"]);
        // A permission named by its Info.plist key: a custom permission (Settings › Permissions › Custom).
        assert_eq!(setting::perm::CUSTOM.rows(&project), [vec!["Custom".to_string(), "NSUserTrackingUsageDescription".into(), String::new(), "Ads & you.".into(), String::new()]]);
        assert_eq!(c.files["ios/Runner/Runner.entitlements"].entries[0].kind, "entitlement");
        assert_eq!(project.env_values[0].values, ["https://api", "https://dev"]);
    }

    #[test]
    fn a_custom_function_is_written_whole_with_its_types() {
        let files = archive(&[
            ("custom-functions/id-f1.yaml", "identifier:\n  name: appBoard\n  key: f1\narguments:\n  - identifier:\n      name: inputList\n    dataType:\n      listType:\n        scalarType: DataStruct\n      nonNullable: true\n      subType:\n        dataStructIdentifier:\n          name: appBoard\n  - identifier:\n      name: lang\n    dataType:\n      scalarType: String\nreturnParameter:\n  dataType:\n    scalarType: JSON\n"),
            ("custom-functions/id-f1/function-code.dart", "  return jsonDecode(lang ?? '{}');\n"),
        ]);
        let mut project = Project::blank("A");
        project.data_types.push(DataType { name: "appBoard".into(), fields: vec![], folder: String::new() });
        assert_eq!(custom_functions(&files, &mut project, &Keys::default()), 1);
        let f = &project.custom_code[0];
        assert_eq!((f.category.as_str(), f.parameters[0].ty.as_str(), f.parameters[0].is_list, f.return_type.as_str()), ("Functions", "AppBoardStruct", true, "dynamic"));
        assert!(f.source.starts_with("import 'dart:convert';\nimport '/backend/schema/structs/app_board_struct.dart';\n\ndynamic appBoard(List<AppBoardStruct> inputList, String? lang) {\n  /// MODIFY CODE ONLY BELOW THIS LINE\n"), "{}", f.source);
        assert!(f.source.contains("  return jsonDecode(lang ?? '{}');\n\n  /// MODIFY CODE ONLY ABOVE THIS LINE\n}\n"));
    }

    #[test]
    fn the_storyboard_keeps_its_cards_places() {
        let files = archive(&[("storyboard.yaml", "storyboardPositions:\n  Scaffold_p1:\n    x: 10\n    y: -20.5\n  Container_c1:\n    x: 0\n    y: 965\n")]);
        let mut project = Project::blank("A");
        storyboard(&files, &mut project, &HashMap::from([("Scaffold_p1".to_string(), 1)]), &HashMap::from([("Container_c1".to_string(), 2)]));
        assert_eq!((project.storyboard[&1], project.storyboard[&2], project.storyboard_components.as_slice()), ([10.0, -20.5], [0.0, 965.0], &[2u64][..]));
    }

    #[test]
    fn media_are_copied_into_the_project_and_named_there() {
        let dir = std::env::temp_dir().join(format!("ff-media-{}", new_id()));
        std::fs::create_dir_all(dir.join("cache")).unwrap();
        let file = dir.join("cache/process.json");
        std::fs::write(&file, b"{}").unwrap();
        let mut project = Project::blank("A");
        let source = file.to_string_lossy().to_string();
        project.assets.push(source.clone());
        setting::assets::ERROR_IMAGE.set(&mut project, source.clone());
        assert_eq!(own_media(&mut project, &dir.join("app.media"), Some(&dir)).unwrap(), 1);
        assert!(project.assets[0].starts_with("app.media/process_") && project.assets[0].ends_with(".json"), "{:?}", project.assets);
        assert_eq!(setting::assets::ERROR_IMAGE.str(&project), project.assets[0]);
        assert!(dir.join(&project.assets[0]).is_file());
        let _ = std::fs::remove_dir_all(dir);
    }
}
