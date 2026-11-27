//! The logic of a decoded marketplace template brought to the shape FlutterFlow's « Download Project YAMLs » writes.
//!
//! The templates were saved by older FlutterFlow editors: their actions, conditions, variables, page references and
//! backend keep the proto's old fields (`legacy…`), which the editor migrates when it opens a project. This does the
//! same for what the actions read (`ff_import_actions`, `ff_import_data`): the widgets' tree, properties and theme
//! are `migrate`'s. Each rule only fills a current field that is absent, so running it twice changes nothing.
//!
//! - triggers: `legacyTriggerType` → `trigger.triggerType`; a widget's `legacyActions` (each action naming its
//!   trigger) → `triggerActions`;
//! - actions: the action's own `trigger` and `legacyHasBeenUpdated` dropped, `legacyNonBlocking` → `nonBlocking`, a
//!   disabled action (`disableAction.actionNode`) → the action with `disableAction: true`, `legacyUploadMedia` →
//!   `uploadData`; the widgets, pages and components an action names (`legacy…Key`, `legacy…NodeKey`,
//!   `legacy…Name`) → their `…NodeKeyRef` / `…KeyPath`;
//! - conditions: `legacyCondition` / `legacyTrueAction` → `trueActions`;
//! - variables: `legacyNodeKey` → `nodeKeyRef`, `legacyActionKey` → `actionKeyRef`, `legacyFunctionCall` →
//!   `functionCall`, `legacyReducers` → `operations`;
//! - declared types: `legacyType`, `legacyIsList`, `legacyCollectionIdentifier`, `legacyDataStructIdentifier`,
//!   `legacyNonNullable` → `dataType`;
//! - queries: `legacyWhere` → `where.filters`, `legacyFilters` → `filters`;
//! - the project: `authPageInfo`'s pages (by key, or by name in the oldest templates), the nav bar's page order, the
//!   template author's Firebase configuration left out (the clone connects its own), the API calls kept in
//!   `legacyEndpoints`, the Firestore collections (`collections/id-<key>.yaml`) and the pages' and components' own
//!   action blocks (`…/widget-class-action-components/`).

use super::json::{key_ref, obj, J, Obj};
use indexmap::IndexMap;

/// The widget, page or component an action or a variable names: the old field (a key, or a name) → the current one.
const NODE_REFS: &[(&str, &str)] = &[
    ("legacyPageNodeKey", "pageNodeKeyRef"),
    ("legacyComponentClassNodeKey", "componentClassNodeKeyRef"),
    ("legacyWidgetClassNodeKey", "widgetClassNodeKeyRef"),
    ("legacyDatabaseRequestNodeKey", "databaseRequestNodeKeyRef"),
    ("legacyPageViewKey", "pageViewNodeKeyRef"),
    ("legacyCarouselKey", "carouselNodeKeyRef"),
    ("legacyScrollableKey", "scrollableNodeKeyRef"),
    ("legacyAnimationKey", "animationNodeKeyRef"),
    ("legacyEmailFieldKey", "emailFieldKeyRef"),
    ("legacyPasswordFieldKey", "passwordFieldKeyRef"),
    ("legacyConfirmPasswordFieldKey", "confirmPasswordFieldKeyRef"),
    ("legacyTimerActionKey", "timerActionKeyRef"),
    ("legacyNodeKey", "nodeKeyRef"),
    ("legacyActionKey", "actionKeyRef"),
    ("legacyOriginalNodeKey", "originalNodeKeyRef"),
    ("legacySwipeableStackKey", "swipeableStackNodeKeyRef"),
    ("legacySmsCodeVerifyPageNodeKey", "smsCodeVerifyPageNodeKeyRef"),
];
/// A page or component an action names by its name (the oldest templates): its key once the project's are known.
const NAME_REFS: &[(&str, &str)] = &[
    ("legacyPageName", "pageNodeKeyRef"),
    ("legacyComponentClassName", "componentClassNodeKeyRef"),
    ("legacyFfWidgetClass", "widgetClassNodeKeyRef"),
    ("legacySmsCodeVerifyPageName", "smsCodeVerifyPageNodeKeyRef"),
];
/// The same as a key path (`{keyPath: [{key}]}`), or a list of them.
const NODE_PATHS: &[(&str, &str)] = &[("legacyFormKey", "formNodeKeyPath"), ("legacyFormKeyRef", "formNodeKeyPath")];
const NODE_PATH_LISTS: &[(&str, &str)] = &[("legacyTextFieldNodeKeys", "nodeKeyPaths"), ("legacyTextFieldNodeKeyRefs", "nodeKeyPaths")];
const NODE_REF_LISTS: &[(&str, &str)] = &[("legacySignatureNodeKeys", "signatureNodeKeyRefs")];

const TYPE_FIELDS: &[&str] = &["legacyType", "legacyIsList", "legacyCollectionIdentifier", "legacyDataStructIdentifier", "legacyNonNullable",
    "legacyEnumIdentifier", "legacyWidgetPropertyType"];

/// A trigger's old name → the current one.
fn trigger_name(kind: &J) -> J {
    match kind.as_str() {
        Some("ON_FORM_WIDGET_SELECTED") => J::from("ON_SELECTED"),
        _ => kind.clone(),
    }
}

fn pop(d: &mut Obj, key: &str) -> Option<J> {
    d.shift_remove(key)
}

/// `"Scaffold_x"` or `{key: …}` → `{key: …}`; None for an empty one.
fn reference(value: &J) -> Option<J> {
    match value {
        J::Obj(o) => o.get("key").is_some_and(J::truthy).then(|| value.clone()),
        J::Str(s) if !s.is_empty() => Some(key_ref(value.clone())),
        _ => None,
    }
}

/// `legacyType` & co. → `dataType` (`{scalarType}` or `{listType: {scalarType}}`, with its `subType`).
fn data_type(v: &Obj) -> Option<J> {
    let kind = v.get("legacyType").filter(|k| k.truthy())?;
    if kind.as_str() == Some("DATA_TYPE_UNDEFINED") {
        return None;
    }
    let scalar = obj([("scalarType", kind.clone())]);
    let mut t = if v.get("legacyIsList").is_some_and(J::truthy) { obj([("listType", scalar)]) } else { scalar };
    let mut sub = Obj::new();
    for (old, new) in [("legacyCollectionIdentifier", "collectionIdentifier"), ("legacyDataStructIdentifier", "dataStructIdentifier"), ("legacyEnumIdentifier", "enumIdentifier")] {
        if let Some(x) = v.get(old).filter(|x| x.truthy()) {
            sub.insert(new.into(), x.clone());
        }
    }
    let t_obj = t.as_obj_mut().unwrap();
    if !sub.is_empty() {
        t_obj.insert("subType".into(), J::Obj(sub));
    }
    if v.get("legacyNonNullable").is_some_and(J::truthy) {
        t_obj.insert("nonNullable".into(), J::Bool(true));
    }
    Some(t)
}

/// The old operations on a variable (`legacyReducers`) as the current `operations`.
fn reducers(reducers: &J, base_type: Option<&J>) -> Vec<J> {
    let mut out = vec![];
    let items = if reducers.truthy() { reducers.items() } else { &[] };
    for r in items {
        let Some(r) = r.as_obj() else { continue };
        if let Some(access) = r.get("accessField") {
            let ident = access.get("identifier").cloned().unwrap_or_else(|| J::Obj(Obj::new()));
            let field = obj([("fieldIdentifier", J::Obj(ident.as_obj().cloned().unwrap_or_default()))]);
            let kind = if base_type.and_then(J::as_str) == Some("DataStruct") { "accessDataStructField" } else { "accessDocumentField" };
            out.push(obj([(kind, field)]));
        } else if let Some(J::Obj(op)) = r.get("operation") {
            for (k, v) in op {
                if k != "returnParam" {
                    let mut one = Obj::new();
                    one.insert(k.clone(), v.clone());
                    out.push(J::Obj(one));
                }
            }
        }
    }
    out
}

/// A variable (`source`, `baseVariable`…) in the current shape.
fn variable(v: &mut Obj) {
    if v.contains_key("legacyFunctionCall") && !v.contains_key("functionCall") {
        let call = pop(v, "legacyFunctionCall").unwrap();
        v.insert("functionCall".into(), call);
    }
    if let Some(old) = pop(v, "legacyReducers") {
        let base = v.get("legacyInitialParameter").filter(|p| p.truthy()).and_then(|p| p.get("legacyType")).cloned();
        let ops = reducers(&old, base.as_ref());
        if !ops.is_empty() && !v.get("operations").is_some_and(J::truthy) {
            v.insert("operations".into(), J::Arr(ops));
        }
    }
    pop(v, "legacyInitialParameter");
}

/// `legacyCondition` / `legacyTrueAction` → `trueActions: [{condition, trueAction}]`.
fn condition_actions(c: &mut Obj) {
    if c.contains_key("legacyCondition") || c.contains_key("legacyTrueAction") {
        let mut case = Obj::new();
        if let Some(x) = pop(c, "legacyCondition") {
            case.insert("condition".into(), x);
        }
        if let Some(x) = pop(c, "legacyTrueAction") {
            case.insert("trueAction".into(), x);
        }
        if let Some(J::Arr(list)) = Some(c.entry("trueActions".to_string()).or_insert_with(|| J::Arr(vec![]))) {
            list.insert(0, J::Obj(case));
        }
    }
}

/// An action (`{key, <kind>: {…}}`) in the current shape.
fn action(a: &mut Obj) {
    pop(a, "trigger");
    pop(a, "legacyHasBeenUpdated");
    if let Some(x) = pop(a, "legacyNonBlocking") {
        a.entry("nonBlocking".to_string()).or_insert(x);
    }
    if a.get("disableAction").is_some_and(J::is_obj) {
        let disabled = pop(a, "disableAction").unwrap();
        let inner = disabled.sub("actionNode").sub("action").clone();
        if let J::Obj(inner) = inner {
            for (k, x) in inner {
                if k != "key" {
                    a.entry(k).or_insert(x);
                }
            }
        }
        a.insert("disableAction".into(), J::Bool(true));
    }
    if a.contains_key("legacyUploadMedia") && !a.contains_key("uploadData") {
        let settings = pop(a, "legacyUploadMedia").unwrap();
        a.insert("uploadData".into(), obj([("settings", settings)]));
    }
    pop(a, "legacyOutputParameter");
}

/// The old references of one object (a widget, a page, a component by key) as the current ones.
fn keys(v: &mut Obj, classes: &Obj) {
    for (old, new) in NODE_REFS {
        if let Some(x) = pop(v, old) {
            if let Some(r) = reference(&x) {
                if !v.contains_key(*new) {
                    v.insert(new.to_string(), r);
                }
            }
        }
    }
    for (old, new) in NAME_REFS {
        if let Some(x) = pop(v, old) {
            if let Some(key) = page_key(&x, classes).filter(J::truthy) {
                if !v.contains_key(*new) {
                    v.insert(new.to_string(), key_ref(key));
                }
            }
        }
    }
    for (old, new) in NODE_PATHS {
        if let Some(x) = pop(v, old) {
            if let Some(r) = reference(&x) {
                if !v.contains_key(*new) {
                    v.insert(new.to_string(), obj([("keyPath", J::Arr(vec![r]))]));
                }
            }
        }
    }
    for (old, new) in NODE_PATH_LISTS {
        if let Some(x) = pop(v, old) {
            let refs: Vec<J> = x.items().iter().filter_map(reference).collect();
            if !refs.is_empty() && !v.contains_key(*new) {
                v.insert(new.to_string(), J::Arr(refs.into_iter().map(|r| obj([("keyPath", J::Arr(vec![r]))])).collect()));
            }
        }
    }
    for (old, new) in NODE_REF_LISTS {
        if let Some(x) = pop(v, old) {
            let refs: Vec<J> = x.items().iter().filter_map(reference).collect();
            if !refs.is_empty() && !v.contains_key(*new) {
                v.insert(new.to_string(), J::Arr(refs));
            }
        }
    }
    if let Some(x) = pop(v, "legacySignatureKey") {
        if let Some(r) = reference(&x) {
            v.entry("signatureNodeKeyRef".to_string()).or_insert(r);
        }
    }
}

/// A Firestore query's `legacyWhere` list → `where: {filters: [{baseFilter}]}`; a Supabase one's `legacyFilters`.
fn where_(q: &mut Obj) {
    if let Some(filters) = pop(q, "legacyWhere") {
        let items = if filters.truthy() { filters.items().to_vec() } else { vec![] };
        if !items.is_empty() && !q.contains_key("where") {
            q.insert("where".into(), obj([("filters", J::Arr(items.into_iter().map(|f| obj([("baseFilter", f)])).collect()))]));
        }
    }
    if q.contains_key("legacyFilters") && !q.contains_key("filters") {
        let f = pop(q, "legacyFilters").unwrap();
        q.insert("filters".into(), f);
    }
}

/// Every object under `x` brought to the current shape.
fn walk(x: &mut J, classes: &Obj) {
    match x {
        J::Arr(a) => {
            for y in a {
                walk(y, classes);
            }
        }
        J::Obj(o) => walk_obj(o, classes),
        _ => {}
    }
}

fn walk_obj(x: &mut Obj, classes: &Obj) {
    if let Some(kind) = pop(x, "legacyTriggerType") {
        let trigger = x.entry("trigger".to_string()).or_insert_with(|| J::Obj(Obj::new()));
        if let J::Obj(t) = trigger {
            t.entry("triggerType".to_string()).or_insert_with(|| trigger_name(&kind));
        }
    }
    if let Some(J::Obj(trigger)) = x.get_mut("trigger") {
        if trigger.get("triggerType").and_then(J::as_str) == Some("ON_FORM_WIDGET_SELECTED") {
            trigger.insert("triggerType".into(), J::from("ON_SELECTED"));
        }
    }
    if let Some(old) = pop(x, "legacyActions") {
        // A widget's oldest actions: each one names its trigger; one chain per trigger, in their order.
        let mut chains: IndexMap<String, (J, Vec<J>)> = IndexMap::new();
        let items = if old.truthy() { old.items().to_vec() } else { vec![] };
        for a in items {
            let kind = a.get("trigger").filter(|t| t.truthy()).cloned().unwrap_or_else(|| J::from("ON_TAP"));
            chains.entry(kind.py_repr()).or_insert_with(|| (kind.clone(), vec![])).1.push(a);
        }
        for (_, (kind, chain)) in chains {
            let mut root: Option<J> = None;
            for a in chain.into_iter().rev() {
                let mut step = obj([("action", a)]);
                if let Some(r) = root.take() {
                    step.as_obj_mut().unwrap().insert("followUpAction".into(), r);
                }
                root = Some(step);
            }
            let entry = obj([("trigger", obj([("triggerType", trigger_name(&kind))])), ("rootAction", root.unwrap_or(J::Null))]);
            if let Some(J::Arr(list)) = Some(x.entry("triggerActions".to_string()).or_insert_with(|| J::Arr(vec![]))) {
                list.push(entry);
            }
        }
    }
    if let Some(J::Obj(c)) = x.get_mut("conditionActions") {
        condition_actions(c);
    }
    if let Some(J::Obj(a)) = x.get_mut("action") {
        action(a);
    }
    if x.get("source").is_some_and(|s| s.as_str().is_some()) {
        variable(x);
    }
    if x.contains_key("legacyType") && !x.contains_key("dataType") {
        // An input value's own type (`inputValue.legacyType`) only says what it is: dropped.
        if let Some(t) = data_type(x) {
            if !x.contains_key("serializedValue") {
                x.insert("dataType".into(), t);
            }
        }
    }
    if x.contains_key("legacyType") || x.contains_key("legacyIsList") {
        for k in TYPE_FIELDS {
            pop(x, k);
        }
    }
    keys(x, classes);
    if x.contains_key("legacyWhere") || x.contains_key("legacyFilters") {
        where_(x);
    }
    for y in x.values_mut() {
        walk(y, classes);
    }
}

/// A page named by its key, or (the oldest templates) by its name, as its Scaffold's key.
fn page_key(name_or_key: &J, classes: &Obj) -> Option<J> {
    if !name_or_key.truthy() {
        return None;
    }
    if let Some(s) = name_or_key.as_str() {
        if let Some(w) = classes.get(s) {
            return w.get("node").and_then(|n| n.get("key")).cloned();
        }
    }
    for w in classes.values() {
        if w.get("name") == Some(name_or_key) || w.sub("node").get("key") == Some(name_or_key) {
            return w.get("node").and_then(|n| n.get("key")).cloned();
        }
    }
    None
}

/// The Firestore collections (`backend.collections`) as `collections/id-<key>.yaml`: name, fields and their types.
fn collections(data: &mut J, classes: &Obj, out: &mut IndexMap<String, J>) {
    let Some(J::Obj(cs)) = data.get_mut("backend").filter(|b| b.truthy()).and_then(|b| b.get_mut("collections")) else { return };
    for (key, c) in cs.iter_mut() {
        let J::Obj(c) = c else { continue };
        if let Some(fields) = c.get_mut("fields").filter(|f| f.truthy()) {
            match fields {
                J::Obj(f) => {
                    for x in f.values_mut() {
                        walk(x, classes);
                    }
                }
                J::Arr(f) => {
                    for x in f {
                        walk(x, classes);
                    }
                }
                _ => {}
            }
        }
        let mut copy = c.clone();
        pop(&mut copy, "editMetadata");
        let name = copy.get("identifier").filter(|i| i.truthy()).and_then(|i| i.get("name")).filter(|n| n.truthy()).cloned().unwrap_or_else(|| J::Str(key.clone()));
        copy.entry("identifier".to_string()).or_insert_with(|| obj([("name", name)]));
        let id = copy.get("identifier").filter(|i| i.truthy()).and_then(|i| i.get("key")).filter(|k| k.truthy()).map(J::py_str).unwrap_or_else(|| key.clone());
        out.insert(format!("collections/id-{id}.yaml"), J::Obj(copy));
    }
}

/// Whether widget class `reference` of `data` is a page (else a component).
pub fn is_page(data: &J, reference: &str, root: &J) -> bool {
    let pages = data.get("pageKeys").filter(|p| p.truthy()).or_else(|| data.get("legacyPages")).filter(|p| p.truthy()).map(J::items).unwrap_or(&[]);
    pages.iter().any(|p| p.as_str() == Some(reference)) || root.get("key").is_some_and(|k| pages.contains(k))
        || (root.get("type").and_then(J::as_str) == Some("Scaffold") && !data.get("componentKeys").is_some_and(J::truthy))
}

/// The decoded project (`FFProject` as JSON) with its logic in the current shape; the files it adds.
pub fn migrate(data: &mut J) -> IndexMap<String, J> {
    let classes: Obj = data.get("widgetClasses").and_then(J::as_obj).cloned().unwrap_or_default();
    // Pages, components and blocks: their actions (and the variables they read), and the pages' and components'
    // parameters and state.
    if let Some(J::Obj(ws)) = data.get_mut("widgetClasses") {
        for w in ws.values_mut() {
            let J::Obj(w) = w else { continue };
            if let Some(node) = w.get_mut("node") {
                walk(node, &classes);
            }
            for k in ["params", "classModel", "actionComponents"] {
                if let Some(x) = w.get_mut(k) {
                    walk(x, &classes);
                }
            }
        }
    }
    let Some(d) = data.as_obj_mut() else { return IndexMap::new() };
    if let Some(state) = d.get_mut("appState").filter(|s| s.truthy()) {
        if let Some(x) = state.get_mut("actionComponentsConfig") {
            walk(x, &classes);
        }
        if let Some(x) = state.get_mut("fields") {
            walk(x, &classes);
        }
    }
    if let Some(x) = d.get_mut("appEvents") {
        walk(x, &classes);
    }
    if let Some(x) = d.get_mut("appConstants").filter(|c| c.truthy()).and_then(|c| c.get_mut("fields")) {
        walk(x, &classes);
    }
    if let Some(x) = d.get_mut("backend").filter(|b| b.truthy()).and_then(|b| b.get_mut("dataSchemaConfig")).filter(|s| s.truthy()).and_then(|s| s.get_mut("dataStructs")) {
        walk(x, &classes);
    }
    if let Some(code) = d.get_mut("customCode").filter(|c| c.truthy()) {
        for k in ["customFunctions", "customActions", "customWidgets"] {
            if let Some(x) = code.get_mut(k) {
                walk(x, &classes);
            }
        }
    }
    // The API calls kept by name (`legacyEndpoints`): in the list of endpoints.
    if let Some(J::Obj(api)) = d.get_mut("backend").filter(|b| b.truthy()).and_then(|b| b.get_mut("apiConfig")).filter(|a| a.truthy()) {
        if api.get("legacyEndpoints").is_some_and(J::is_obj) {
            let names: Vec<Option<J>> = api.get("endpoints").filter(|e| e.truthy()).map(J::items).unwrap_or(&[]).iter()
                .map(|e| e.sub("identifier").get("name").cloned()).collect();
            if let Some(J::Obj(legacy)) = pop(api, "legacyEndpoints") {
                for (name, mut e) in legacy {
                    if !names.contains(&Some(J::Str(name.clone()))) {
                        if let J::Obj(o) = &mut e {
                            o.entry("identifier".to_string()).or_insert_with(|| obj([("name", J::Str(name.clone()))]));
                        }
                        if let Some(J::Arr(list)) = Some(api.entry("endpoints".to_string()).or_insert_with(|| J::Arr(vec![]))) {
                            list.push(e);
                        }
                    }
                }
            }
        }
        if let Some(x) = api.get_mut("endpoints") {
            walk(x, &classes);
        }
        if let Some(x) = api.get_mut("apiGroups") {
            walk(x, &classes);
        }
    }
    // The template author's Firebase project (its configuration files, web config with keys): never the clone's,
    // which connects its own (Settings › Firebase), as FlutterFlow's clone does.
    if let Some(J::Obj(auth)) = d.get_mut("authentication") {
        for k in ["firebaseConfigFileInfos", "legacyFirebaseConfigFileInfo"] {
            pop(auth, k);
        }
        if let Some(J::Obj(firebase)) = auth.get_mut("firebase") {
            for k in ["legacyConfigFileInfo", "configFileInfo"] {
                pop(firebase, k);
            }
        }
    }
    // The permissions' messages kept as old texts (`legacyText`).
    if let Some(J::Arr(perms)) = d.get_mut("appSettings").filter(|s| s.truthy()).and_then(|s| s.get_mut("permissionsSettings")).filter(|p| p.truthy())
        .and_then(|p| p.get_mut("userDefinedPermissions")).filter(|u| u.truthy()) {
        for perm in perms {
            if let Some(J::Obj(message)) = perm.get_mut("message") {
                if let Some(text) = pop(message, "legacyText") {
                    message.entry("textValue".to_string()).or_insert_with(|| obj([("inputValue", text)]));
                }
            }
        }
    }
    // The authentication's pages.
    if let Some(J::Obj(auth)) = d.get_mut("authPageInfo") {
        for (old, name, new) in [("legacyHomePageNodeKey", "legacyHomePageName", "homePageNodeKeyRef"), ("legacySignInPageNodeKey", "legacySignInPageName", "signInPageNodeKeyRef")] {
            let by_key = pop(auth, old).and_then(|k| page_key(&k, &classes)).filter(J::truthy);
            let key = match by_key {
                Some(k) => Some(k),
                None => pop(auth, name).and_then(|n| page_key(&n, &classes)).filter(J::truthy),
            };
            pop(auth, name);
            if let Some(key) = key {
                if !auth.contains_key(new) {
                    auth.insert(new.into(), key_ref(key));
                }
            }
        }
    }
    // The nav bar's pages in their order.
    if let Some(J::Obj(nav)) = d.get_mut("navBar") {
        for old in ["legacyPageKeyOrder", "legacyPageOrder"] {
            if let Some(list) = pop(nav, old) {
                let items = if list.truthy() { list.items().to_vec() } else { vec![] };
                let order: Vec<J> = items.iter().filter_map(|p| page_key(p, &classes)).filter(J::truthy).collect();
                if !order.is_empty() && !nav.contains_key("pageKeyRefOrder") {
                    nav.insert("pageKeyRefOrder".into(), J::Arr(order.into_iter().map(key_ref).collect()));
                }
            }
        }
    }
    let mut added = IndexMap::new();
    collections(data, &classes, &mut added);
    own_blocks(data, &mut added);
    added
}

/// The action blocks of a page or component (`classModel.actionComponentsConfig`) as the export writes them:
/// `<page|component>/id-<root key>/widget-class-action-components/id-<key>.yaml` (`files::project_files`' folders).
fn own_blocks(data: &J, out: &mut IndexMap<String, J>) {
    let Some(classes) = data.get("widgetClasses").filter(|c| c.truthy()).and_then(J::as_obj) else { return };
    for (reference, widget) in classes {
        let blocks = widget.sub("classModel").sub("actionComponentsConfig").get("actionComponents").filter(|b| b.truthy()).map(J::items).unwrap_or(&[]);
        if blocks.is_empty() {
            continue;
        }
        let root = &widget["node"];
        let kind = if is_page(data, reference, root) { "page" } else { "component" };
        for (i, block) in blocks.iter().enumerate() {
            let key = block.sub("identifier").get("key").filter(|k| k.truthy()).map(J::py_str).unwrap_or_else(|| i.to_string());
            out.insert(format!("{kind}/id-{}/widget-class-action-components/id-{key}.yaml", root["key"].py_str()), block.clone());
        }
    }
}
