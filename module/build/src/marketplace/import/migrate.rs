//! A marketplace template's widgets, components, theme and custom code brought to the current FlutterFlow format.
//!
//! The templates are stored as FlutterFlow saved them, often years ago: their values sit in the proto's old fields
//! (`text: {legacyText: "Sign In"}`, `padding: {legacyTop: 24}`, `opacity: {legacyOpacity: 1}`), which FlutterFlow's
//! editor migrates when a project is opened, while « Download Project YAMLs » (what `ff_import` reads) writes the
//! current ones (`textValue: {inputValue: "Sign In"}`, `topValue: {inputValue: 24}`). This does that migration:
//!
//! - the general rule, true of 300 000 values in the 629 templates: `legacyFoo: v` → `fooValue: {inputValue: v}`;
//! - the fields with another form, by name (`TEXT_FIELDS`…) or by name and parent (animation values, gradients…);
//! - the bindings of the old format, `props.legacyOverrides: [{tagPath, variable}]`: each tagPath (proto field
//!   numbers, named with `legacy_tags.json`, see `schema::learn`) points at the value it binds, which gets the variable;
//! - old references by key or name (`legacyNodeKey`, `legacyComponentClassKey`, `legacyFfWidgetClass`) → `…KeyRef`;
//! - old types (`legacyType`, `legacyIsList`, `legacyCollectionIdentifier`…) → `dataType`.
//!
//! The actions (`triggerActions`, `legacyActions`), the routing (authPageInfo, the pages' order, the initial page),
//! the backend collections and the API config are migrated by `logic`: they are left as they are here.
//!
//! Nothing is dropped without being counted: `Report` counts every field migrated, the obsolete ones left out
//! (`OBSOLETE`, settings of the editor itself) and lists anything that couldn't be placed (`lost`, expected empty).

use super::json::{key_ref, obj, J, Obj};
use indexmap::IndexMap;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::OnceLock;

/// The field numbers of the widget properties (`props`), by message: `{"props.text": {"1": "legacyText", …}}`.
fn tags() -> &'static HashMap<String, HashMap<String, String>> {
    static TAGS: OnceLock<HashMap<String, HashMap<String, String>>> = OnceLock::new();
    TAGS.get_or_init(|| serde_json::from_str(include_str!("legacy_tags.json")).expect("legacy_tags.json"))
}

/// Subtrees migrated elsewhere (`logic`) or not FlutterFlow values.
const SKIP: &[&str] = &["triggerActions", "legacyActions", "editMetadata"];
/// Fields of the editor's own housekeeping, with no meaning in the project's content.
const OBSOLETE: &[&str] = &["legacyHasMigrated", "legacyMigratedToNullSafety", "legacyUseLegacyFolders", "legacyNullSafety",
    "legacyVisibleToTeam", "legacyRandomData", "legacyAnimationKey", "legacyHasBeenUpdated"];
const SUBTYPE: &[(&str, &str)] = &[("legacyCollectionIdentifier", "collectionIdentifier"), ("legacyDataStructIdentifier", "dataStructIdentifier"),
    ("legacyEnumIdentifier", "enumIdentifier"), ("legacyTableIdentifier", "tableIdentifier"), ("legacySqliteQueryIdentifier", "sqliteQueryIdentifier")];
/// Animation effects and generated data keep their numbers as text: `{inputValue: {serializedValue: "600"}}`.
const SERIALIZED_PARENTS: &[&str] = &["effects", "animations", "fade", "slide", "move", "scale", "rotate", "tilt", "shake", "saturate",
    "blur", "randomData", "integer", "double", "shimmer", "flipH", "flipV", "rotate3d"];
const SERIALIZED_KEYS: &[&str] = &["legacyBegin", "legacyEnd", "legacyBeginDx", "legacyBeginDy", "legacyEndDx", "legacyEndDy",
    "legacyDuration", "legacyDelay", "legacyBeginVertical", "legacyBeginHorizontal", "legacyEndVertical",
    "legacyEndHorizontal", "legacyHz", "legacyOffsetDx", "legacyOffsetDy", "legacyRotationDegrees",
    "legacyMinLength", "legacyMaxLength", "legacyMin", "legacyMax", "legacyAngle", "legacySize"];
/// Texts kept as plain strings in the old format, now a text value of their own.
const TEXT_FIELDS: &[(&str, &str)] = &[("legacyHintText", "hintText"), ("legacyLabelText", "labelText"), ("legacyInitialText", "initialText"),
    ("legacyLabel", "label"), ("legacyTitle", "title"), ("legacySubtitle", "subtitle"), ("legacyDismissText", "dismissText"),
    ("legacyMessage", "message")];

const OVERRIDES: &str = "\0overrides";
const ICON_SIZE: &str = "\0iconSize";
const PUBSPEC: &str = "\0pubspec";
const DEFAULT_APP_BAR: &str = "\0defaultAppBar";

fn text_field(key: &str) -> Option<&'static str> {
    TEXT_FIELDS.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

/// What the migration did: fields migrated and obsolete (counted), the values it couldn't place (by kind).
#[derive(Default, Debug, Clone)]
pub struct Report {
    pub migrated: usize,
    pub obsolete: usize,
    pub lost: IndexMap<String, usize>,
    pub overrides: usize,
}

impl Report {
    fn lose(&mut self, what: String) {
        *self.lost.entry(what).or_default() += 1;
    }

    /// `fullapp-migration.json`.
    pub fn as_json(&self) -> J {
        obj([("migrated", J::Int(self.migrated as i64)), ("obsolete", J::Int(self.obsolete as i64)),
            ("lost", J::Obj(self.lost.iter().map(|(k, n)| (k.clone(), J::Int(*n as i64))).collect())), ("overrides", J::Int(self.overrides as i64))])
    }
}

pub(super) fn lower(name: &str) -> String {
    let mut c = name.chars();
    match c.next() {
        Some(first) => first.to_lowercase().chain(c).collect(),
        None => String::new(),
    }
}

/// Python's `str(v)` of a number kept as text: `600.0` → "600", `true` → "true".
fn number_text(v: &J) -> String {
    match v {
        J::Float(f) if f.is_finite() && f.fract() == 0.0 => format!("{}", *f as i64),
        J::Bool(b) => if *b { "true".into() } else { "false".into() },
        _ => v.py_str(),
    }
}

fn text_value(v: J) -> J {
    match v {
        J::Str(_) => obj([("textValue", obj([("inputValue", v)]))]),
        v => v,
    }
}

/// legacyFoo → fooValue (legacyLegacyFoo → legacyFooValue: the field was renamed twice).
fn default_name(key: &str) -> String {
    lower(&key["legacy".len()..]) + "Value"
}

/// Python's `key[6:]`: the name without « legacy ».
fn after_legacy(key: &str) -> &str {
    key.get(6..).unwrap_or("")
}

fn pop(d: &mut Obj, key: &str) -> Option<J> {
    d.shift_remove(key)
}

/// `d.setdefault(key, {})` read as an object (None when the key holds something else).
fn setdefault_obj<'a>(d: &'a mut Obj, key: &str) -> Option<&'a mut Obj> {
    d.entry(key.to_string()).or_insert_with(|| J::Obj(Obj::new())).as_obj_mut()
}

struct Migration {
    report: Report,
    /// Components by name, for the oldest references (`legacyFfWidgetClass: "NavBarWithMiddleButton"`), as the key of
    /// their root widget: the archive names a component by it (`component/id-<root key>`), and the oldest projects key
    /// their classes by name (`widgetClasses: {messagePreview: {node: {key: Container_dr31gpj7}}}`).
    components: HashMap<Option<String>, J>,
}

impl Migration {
    fn new(project: &J) -> Self {
        let mut components = HashMap::new();
        if let Some(classes) = project.get("widgetClasses").filter(|c| c.truthy()).and_then(J::as_obj) {
            for (k, w) in classes {
                if !w.is_obj() {
                    continue;
                }
                let name = w.get("name").and_then(J::as_str).map(str::to_string);
                let key = w.sub("node").get("key").filter(|k| k.truthy()).cloned().unwrap_or_else(|| J::Str(k.clone()));
                components.insert(name, key);
            }
        }
        Self { report: Report::default(), components }
    }

    // ------------------------------------------------------------------ types

    /// legacyType & co. → dataType (a list: listType; a collection, struct or enum: subType).
    fn types(&mut self, d: &mut Obj, parent: &str) {
        if !d.contains_key("legacyType") && !SUBTYPE.iter().any(|(k, _)| d.contains_key(*k)) {
            return;
        }
        if parent == "widgetProperty" {
            // Which of its values a property pass holds (ICON, COLOR, DIMENSIONS): said by the value itself now.
            pop(d, "legacyType");
            self.report.obsolete += 1;
            return;
        }
        let scalar = pop(d, "legacyType").filter(|s| !s.is_null());
        let is_list = pop(d, "legacyIsList").is_some_and(|v| v.truthy());
        let non_nullable = pop(d, "legacyNonNullable");
        let subs: Vec<(&str, J)> = SUBTYPE.iter().filter_map(|(old, new)| pop(d, old).map(|v| (*new, v))).collect();
        let widget_type = pop(d, "legacyWidgetPropertyType");
        let fresh = !d.get("dataType").is_some_and(J::is_obj);
        let mut new = Obj::new();
        {
            let data_type = if fresh { &mut new } else { d.get_mut("dataType").and_then(J::as_obj_mut).expect("an object") };
            if let Some(v) = non_nullable {
                data_type.entry("nonNullable".to_string()).or_insert(v);
            }
            for (name, ident) in subs {
                if ident.truthy() {
                    if let Some(sub) = setdefault_obj(data_type, "subType") {
                        sub.entry(name.to_string()).or_insert(ident);
                    }
                }
            }
            if let Some(v) = widget_type {
                if let Some(sub) = setdefault_obj(data_type, "subType") {
                    sub.entry("widgetPropertyType".to_string()).or_insert(v);
                }
            }
            if let Some(scalar) = scalar {
                if !data_type.contains_key("scalarType") && !data_type.contains_key("listType") {
                    if is_list {
                        data_type.insert("listType".into(), obj([("scalarType", scalar)]));
                    } else {
                        data_type.insert("scalarType".into(), scalar);
                    }
                }
            }
        }
        if fresh && !new.is_empty() {
            d.insert("dataType".into(), J::Obj(new));
        }
        self.report.migrated += 1;
    }

    // ------------------------------------------------------------------ overrides

    /// props.legacyOverrides: each variable set on the value its tagPath names (resolved by `legacy_tags.json`).
    fn place_overrides(&mut self, props: &mut Obj) {
        let overrides = pop(props, "legacyOverrides").filter(J::truthy);
        for o in overrides.as_ref().map(J::items).unwrap_or(&[]) {
            let variable = o.get("variable").filter(|v| !v.is_null()).cloned();
            let tags: &[J] = o.get("tagPath").filter(|t| t.truthy()).map(J::items).unwrap_or(&[]);
            let mut ctx = "props".to_string();
            let mut names: Vec<String> = vec![];
            for tag in tags {
                let Some(name) = self::tags().get(&ctx).and_then(|t| t.get(&tag.py_str())) else { break };
                names.push(name.clone());
                ctx = format!("{ctx}.{name}");
            }
            let Some(variable) = variable.filter(|_| names.len() == tags.len() && !names.is_empty()) else {
                self.report.lose(format!("override props.{}", tags.iter().map(J::py_str).collect::<Vec<_>>().join(".")));
                continue;
            };
            let mut target: &mut Obj = props;
            for name in &names[..names.len() - 1] {
                if !target.get(name).is_some_and(J::is_obj) {
                    target.insert(name.clone(), J::Obj(Obj::new()));
                }
                target = target.get_mut(name).and_then(J::as_obj_mut).expect("an object");
            }
            if let Some(o) = setdefault_obj(target, OVERRIDES) {
                o.insert(names[names.len() - 1].clone(), variable);
            }
            self.report.overrides += 1;
        }
    }

    fn apply_overrides(&mut self, d: &mut Obj) {
        let Some(J::Obj(overrides)) = pop(d, OVERRIDES) else { return };
        for (name, mut variable) in overrides {
            self.tree(&mut variable, "variable");
            let new = rename(&name);
            let value = d.get(&new);
            let value_is_obj = value.is_some_and(J::is_obj);
            if new == "optionsLabels" || value.and_then(J::as_obj).is_some_and(|v| !(v.contains_key("inputValue") || v.contains_key("mostRecentInputValue") || new.ends_with("Value"))) {
                // A message bound whole (an icon a component's caller passes, a list of labels).
                if !value_is_obj && !d.contains_key(&new) {
                    d.insert(new.clone(), J::Obj(Obj::new()));
                }
                if let Some(o) = d.get_mut(&new).and_then(J::as_obj_mut) {
                    o.insert("variable".into(), variable);
                }
                continue;
            }
            let mut recent = None;
            if let Some(input) = value.and_then(|v| v.get("inputValue")) {
                recent = Some(input.clone());
                // A bound picture: FlutterFlow's builder keeps showing the one it had (Meal Planner's meal cards), as
                // the variable's UI Builder value.
                if new == "pathValue" {
                    if let (J::Obj(var), J::Str(path)) = (&mut variable, input) {
                        if !path.is_empty() {
                            var.entry("uiBuilderValue".to_string()).or_insert_with(|| obj([("serializedValue", J::Str(path.clone()))]));
                        }
                    }
                }
            }
            let mut bound = Obj::new();
            bound.insert("variable".into(), variable);
            if let Some(recent) = recent {
                bound.insert("mostRecentInputValue".into(), recent);
            }
            d.insert(new, J::Obj(bound));
        }
    }

    // ------------------------------------------------------------------ the walk

    fn tree(&mut self, v: &mut J, parent: &str) {
        match v {
            J::Arr(a) => {
                for x in a {
                    self.tree(x, parent);
                }
            }
            J::Obj(d) => self.tree_obj(d, parent),
            _ => {}
        }
    }

    fn tree_obj(&mut self, d: &mut Obj, parent: &str) {
        if let Some(J::Obj(props)) = d.get_mut("props") {
            self.place_overrides(props);
        }
        self.types(d, parent);
        let keys: Vec<String> = d.keys().cloned().collect();
        for key in keys {
            if SKIP.contains(&key.as_str()) || !d.contains_key(&key) || key.starts_with('\0') {
                continue;
            }
            if key.starts_with("legacy") {
                self.legacy(d, &key, parent);
            } else if let Some(x) = d.get_mut(&key) {
                self.tree(x, &key);
            }
        }
        self.late(d, parent);
        self.apply_overrides(d);
    }

    /// Sets `name` unless the current format already has it (then the old value is superseded, not lost).
    fn put(&mut self, d: &mut Obj, name: &str, value: J) {
        if d.get(name).is_some_and(|v| !(v.is_null() || v.as_obj().is_some_and(Obj::is_empty))) {
            self.report.migrated += 1;
            return;
        }
        d.insert(name.to_string(), value);
        self.report.migrated += 1;
    }

    fn legacy(&mut self, d: &mut Obj, key: &str, parent: &str) {
        let Some(v) = pop(d, key) else { return };
        if OBSOLETE.contains(&key) {
            self.report.obsolete += 1;
            return;
        }
        if key.ends_with("NodeKey") || key.ends_with("ActionKey") || ["legacyComponentClassKey", "legacyFormKey", "legacyScrollableKey", "legacyPageViewKey", "legacyTimerActionKey"].contains(&key) {
            // legacyNodeKey: "Text_x" → nodeKeyRef: {key: "Text_x"}
            if let J::Str(_) = v {
                self.put(d, &(lower(after_legacy(key)) + "Ref"), key_ref(v));
                return;
            }
        }
        if key.ends_with("NodeKeys") {
            if let J::Arr(a) = v {
                let name = lower(&key[6..key.len() - 1]) + "Refs";
                self.put(d, &name, J::Arr(a.into_iter().map(key_ref).collect()));
                return;
            }
        }
        if key == "legacyKeys" {
            if let J::Arr(a) = v {
                if let Some(J::Arr(refs)) = Some(d.entry("keyRefs".to_string()).or_insert_with(|| J::Arr(vec![]))) {
                    for k in a {
                        let r = key_ref(k);
                        if !refs.contains(&r) {
                            refs.push(r);
                        }
                    }
                }
                self.report.migrated += 1;
                return;
            }
        }
        if key == "legacyFfWidgetClass" || key == "legacyComponentClassName" {
            let name = v.as_str().map(str::to_string);
            let found = if v.is_null() || v.as_str().is_some() { self.components.get(&name).cloned() } else { None };
            let Some(r) = found else {
                self.report.lose(format!("{parent}.{key}: no component named {}", v.py_repr()));
                return;
            };
            let name = if parent == "parameterValues" { "widgetClassNodeKeyRef" } else if key == "legacyComponentClassName" { "componentClassNodeKeyRef" } else { "componentClassKeyRef" };
            self.put(d, name, key_ref(r));
            return;
        }
        if key == "legacyExpanded" {
            self.put(d, "expandedType", J::from(if v.truthy() { "EXPANDED" } else { "UNEXPANDED" }));
            return;
        }
        if key == "legacyOverflowReplacement" {
            self.put(d, "overflowReplacement", J::Str(v.py_str().to_uppercase()));
            return;
        }
        if key == "legacyButtonSize" {
            self.put(d, "buttonSize", obj([("pixelsValue", obj([("inputValue", v)]))]));
            return;
        }
        if let Some(field) = text_field(key) {
            if !SERIALIZED_PARENTS.contains(&parent) && !(key == "legacyTitle" && v.is_obj()) {
                let mut value = text_value(v);
                self.tree(&mut value, key);
                if let (Some(J::Obj(existing)), J::Obj(value)) = (d.get_mut(field), &value) {
                    if !existing.contains_key("textValue") {
                        for (k, x) in value {
                            if !existing.contains_key(k) {
                                existing.insert(k.clone(), x.clone());
                            }
                        }
                        self.report.migrated += 1;
                        return;
                    }
                }
                self.put(d, field, value);
                return;
            }
        }
        if key == "legacyText" && parent == "tab" {
            self.put(d, "text", obj([("textValue", obj([("inputValue", v)]))]));
            return;
        }
        if key == "legacyOptionsLabels" {
            let items = if v.truthy() { v.items().to_vec() } else { vec![] };
            let labels = items.into_iter().map(|o| {
                if o.is_obj() {
                    let mut o = o;
                    self.tree(&mut o, key);
                    obj([("translatableText", o)])
                } else {
                    obj([("translatableText", obj([("textValue", obj([("inputValue", o)]))]))])
                }
            }).collect();
            self.put(d, "optionsLabels", obj([("values", J::Arr(labels))]));
            return;
        }
        if key == "legacyOptionsValues" {
            let mut v = v;
            self.tree(&mut v, key);
            self.put(d, "optionsValues", obj([("values", v)]));
            return;
        }
        if key == "legacyInitialOptionKeyValue" {
            let mut v = v;
            self.tree(&mut v, key);
            self.put(d, "initialOptionKeyValue", obj([("values", J::Arr(vec![v]))]));
            return;
        }
        if ["legacyOptions", "legacyOption", "legacyInitiallySelected"].contains(&key) {
            if let J::Arr(a) = v {
                let texts = a.into_iter().map(|o| {
                    let mut o = if o.as_str().is_some() { text_value(o) } else { o };
                    self.tree(&mut o, key);
                    o
                }).collect();
                let name = if key == "legacyOption" { "options".to_string() } else { lower(after_legacy(key)) };
                self.put(d, &name, obj([("texts", J::Arr(texts))]));
                return;
            }
        }
        if parent == "colors" && (key == "legacyColor" || key == "legacyTransitionPoint") {
            let value = if key == "legacyColor" { obj([("color", v)]) } else { obj([("serializedValue", J::Str(number_text(&v)))]) };
            self.put(d, &lower(after_legacy(key)), obj([("inputValue", value)]));
            return;
        }
        if key == "legacyListPieChartColors" {
            let items = if v.truthy() { v.items().to_vec() } else { vec![] };
            self.put(d, "listPieChartColors", J::Arr(items.into_iter().map(|c| obj([("inputValue", obj([("color", c)]))])).collect()));
            return;
        }
        if key == "legacyDonutHoleColor" {
            self.put(d, "donutHoleColor", obj([("inputValue", obj([("color", v)]))]));
            return;
        }
        if SERIALIZED_KEYS.contains(&key) && SERIALIZED_PARENTS.contains(&parent) && !v.is_obj() {
            self.put(d, &lower(after_legacy(key)), obj([("inputValue", obj([("serializedValue", J::Str(number_text(&v)))]))]));
            return;
        }
        if key == "legacyHero" {
            if let Some(hero) = setdefault_obj(d, "hero") {
                hero.entry("enabled".to_string()).or_insert(J::Bool(v.truthy()));
            }
            self.report.migrated += 1;
            return;
        }
        if key == "legacyHeroTag" {
            if let Some(hero) = setdefault_obj(d, "hero") {
                if !hero.contains_key("tagValue") {
                    hero.insert("tagValue".into(), obj([("inputValue", v)]));
                }
            }
            self.report.migrated += 1;
            return;
        }
        if key == "legacyRotate" && parent == "transform" {
            let radians = match v { J::Int(i) => i as f64, J::Float(f) => f, J::Bool(b) => b as i64 as f64, _ => 0.0 };
            self.put(d, "rotateInDegreesValue", obj([("inputValue", J::Float(round6(radians.to_degrees())))]));
            return;
        }
        if key == "legacyLegacyColor" && parent == "boxDecoration" {
            self.put(d, "colorValue", obj([("inputValue", obj([("value", J::Str(v.py_str()))]))]));
            return;
        }
        if (key == "legacyFunctionCall" || key == "legacyCondition") && v.is_obj() {
            let mut v = v;
            self.tree(&mut v, key);
            self.put(d, &lower(after_legacy(key)), v);
            return;
        }
        if key == "legacyInitialParameter" {
            self.initial_parameter(d, v);
            return;
        }
        if key == "legacyReducers" {
            let items = if v.truthy() { v.items().to_vec() } else { vec![] };
            let mut ops = vec![];
            for r in items {
                ops.extend(self.reducer(r, key));
            }
            self.put(d, "operations", J::Arr(ops));
            return;
        }
        if key == "legacyWhere" || key == "legacyFilters" {
            if let J::Arr(_) = v {
                let mut v = v;
                self.tree(&mut v, key);
                self.put(d, &lower(after_legacy(key)), obj([("filters", v), ("isAnd", J::Bool(true))]));
                return;
            }
        }
        if key == "legacyPubspecDependencies" {
            // Gathered into customCode.pubspecPackageInfo by `project`.
            d.insert(PUBSPEC.into(), v);
            self.report.migrated += 1;
            return;
        }
        if key == "legacyDefaultAppBar" {
            let mut v = v;
            self.tree(&mut v, "defaultAppBar");
            d.insert(DEFAULT_APP_BAR.into(), v);
            self.report.migrated += 1;
            return;
        }
        if (key == "legacyWidth" || key == "legacyHeight") && parent == "button" {
            // The button's size before `dimensions`: kept when `dimensions` doesn't say it.
            let axis = if key == "legacyWidth" { "width" } else { "height" };
            let dims = d.entry("dimensions".to_string()).or_insert_with(|| J::Obj(Obj::new()));
            if let J::Obj(dims) = dims {
                if !dims.get(axis).is_some_and(J::truthy) {
                    dims.insert(axis.into(), obj([("pixelsValue", obj([("inputValue", v)]))]));
                }
            }
            self.report.migrated += 1;
            return;
        }
        if key == "legacyIconSize" && parent == "iconButton" {
            d.insert(ICON_SIZE.into(), v);
            return;
        }
        let name = rename(key);
        let mut v = v;
        self.tree(&mut v, key);
        self.put(d, &name, obj([("inputValue", v)]));
    }

    /// What depends on other fields being migrated first.
    fn late(&mut self, d: &mut Obj, parent: &str) {
        if let Some(size) = pop(d, ICON_SIZE) {
            let placed = setdefault_obj(d, "iconValue").and_then(|icon| {
                let input = icon.entry("inputValue".to_string()).or_insert_with(|| J::Obj(Obj::new()));
                input.as_obj_mut().filter(|i| !i.contains_key("sizeValue"))
            });
            if let Some(icon) = placed {
                icon.insert("sizeValue".into(), obj([("inputValue", size)]));
            }
            self.report.migrated += 1;
        }
        // A colour passed to a component's parameter (widgetProperty.legacyColor) is the pass's value now.
        if let Some(J::Obj(prop)) = d.get_mut("widgetProperty") {
            if prop.get("colorValue").is_some_and(J::is_obj) {
                let colour = pop(prop, "colorValue").and_then(|c| c.get("inputValue").cloned()).filter(|c| !c.is_null());
                let empty = prop.is_empty();
                if let Some(colour) = colour {
                    if !d.contains_key("inputValue") {
                        d.insert("inputValue".into(), obj([("color", colour)]));
                    }
                }
                if empty {
                    pop(d, "widgetProperty");
                }
            }
        }
        // The old `dataType.legacyNonNullable`.
        if parent == "dataType" {
            if let Some(v) = pop(d, "nonNullableValue") {
                let input = v.get("inputValue").cloned().unwrap_or(J::Null);
                d.entry("nonNullable".to_string()).or_insert(input);
            }
        }
    }

    /// A variable's old declaration: its name is the component parameter it reads; its type is said again by the
    /// variable's source and operations.
    fn initial_parameter(&mut self, d: &mut Obj, v: J) {
        if !v.is_obj() {
            self.report.obsolete += 1;
            return;
        }
        let name = v.sub("identifier").get("name").cloned();
        if d.get("source").and_then(J::as_str) == Some("WIDGET_CLASS_PARAMETER") && name.as_ref().is_some_and(J::truthy) && !d.get("baseVariable").is_some_and(J::truthy) {
            d.insert("baseVariable".into(), obj([("widgetClass", obj([("paramIdentifier", obj([("name", name.unwrap())]))]))]));
            self.report.migrated += 1;
        } else {
            self.report.obsolete += 1;
        }
    }

    /// An old operation on a value: a document's field, or the operation itself (item at the current index…).
    fn reducer(&mut self, r: J, parent: &str) -> Vec<J> {
        let J::Obj(mut r) = r else { return vec![] };
        if r.contains_key("accessField") {
            let ident = r.get("accessField").map(|a| a.sub("identifier").clone()).filter(J::truthy).unwrap_or_else(|| J::Obj(Obj::new()));
            self.report.migrated += 1;
            return vec![obj([("accessDocumentField", obj([("fieldIdentifier", ident)]))])];
        }
        if let Some(J::Obj(op)) = r.shift_remove("operation") {
            let mut ops = Obj::new();
            for (k, mut x) in op {
                if k == "returnParam" || k == "legacyReturnParam" {
                    continue;
                }
                self.tree(&mut x, parent);
                ops.insert(k, x);
            }
            self.report.migrated += 1;
            return if ops.is_empty() { vec![] } else { vec![J::Obj(ops)] };
        }
        self.report.lose(format!("legacyReducers: {}", r.keys().cloned().collect::<Vec<_>>().join(",")));
        vec![]
    }
}

fn rename(name: &str) -> String {
    if !name.starts_with("legacy") {
        return name.to_string();
    }
    if name == "legacyzBorderColor" {
        return "borderColorValue".into();
    }
    if name == "legacyOptionsLabels" || name == "legacyOptionsValues" {
        return lower(after_legacy(name));
    }
    if let Some(field) = text_field(name) {
        return field.into();
    }
    if name.starts_with("legacyLegacy") && name != "legacyLegacyOverriddenTextMaxChars" {
        // The oldest value of a field renamed twice (legacyLegacyFillColor): the current field's.
        return default_name(&name["legacy".len()..]);
    }
    default_name(name)
}

/// Python's `round(x, 6)`.
fn round6(x: f64) -> f64 {
    format!("{x:.6}").parse().unwrap_or(x)
}

/// What the walk gathered on the way (`\0…`), in its order.
enum Lifted {
    AppBar(J),
    Pubspec(J),
}

/// The values gathered on the way (`\0…`) put where the current format keeps them.
fn lift(data: &mut J) {
    let mut found = vec![];
    gather(data, &mut found);
    let Some(project) = data.as_obj_mut() else { return };
    for lifted in found {
        match lifted {
            Lifted::AppBar(bar) => {
                if !project.get("defaultAppBar").is_some_and(J::truthy) {
                    project.insert("defaultAppBar".into(), bar);
                }
            }
            Lifted::Pubspec(lines) => {
                let Some(code) = setdefault_obj(project, "customCode") else { continue };
                let Some(info) = setdefault_obj(code, "pubspecPackageInfo") else { continue };
                let Some(J::Arr(deps)) = Some(info.entry("pubspecDependencies".to_string()).or_insert_with(|| J::Arr(vec![]))) else { continue };
                let lines = if lines.truthy() { lines.items().to_vec() } else { vec![] };
                for line in lines {
                    let line = line.py_str();
                    let (name, version) = line.split_once(':').unwrap_or((&line, ""));
                    let (name, version) = (name.trim(), version.trim());
                    if !name.is_empty() && !deps.iter().any(|x| x.get("name").and_then(J::as_str) == Some(name)) {
                        deps.push(obj([("name", J::from(name)), ("version", J::from(version))]));
                    }
                }
            }
        }
    }
}

fn gather(v: &mut J, found: &mut Vec<Lifted>) {
    match v {
        J::Obj(d) => {
            if let Some(bar) = pop(d, DEFAULT_APP_BAR) {
                found.push(Lifted::AppBar(bar));
            }
            if let Some(lines) = pop(d, PUBSPEC) {
                found.push(Lifted::Pubspec(lines));
            }
            for x in d.values_mut() {
                gather(x, found);
            }
        }
        J::Arr(a) => {
            for x in a {
                gather(x, found);
            }
        }
        _ => {}
    }
}

const LIST_OPERATIONS: &[&str] = &["listContains", "listNumItems", "listItemAtIndex", "listHasValueOperation", "listTakeOperation",
    "listMapOperation", "listFilterOperation", "listSortOperation", "listUniqueOperation", "indexInList"];
const LIST_UPDATES: &[&str] = &["addToList", "removeFromList", "removeFromListAtIndex", "updateAtIndex", "insertAtIndex", "clearList"];

/// How an undeclared state variable is used: the values it is given, read or updated as a list, the kinds of update
/// (`updateType`) and the type of the property it is read for.
#[derive(Default, Clone)]
struct Use {
    values: BTreeSet<String>,
    list: bool,
    types: HashSet<Option<String>>,
    hint: Option<&'static str>,
}

/// The type of the value a property `key` takes (the variable set on it).
fn hint(key: Option<&str>) -> Option<&'static str> {
    let key = key.unwrap_or("").to_lowercase();
    if key.contains("color") {
        Some("Color")
    } else if ["visible", "condition", "toggle", "value_value", "valuevalue", "checked"].iter().any(|k| key.contains(k)) {
        Some("Boolean")
    } else if ["pixels", "width", "height", "size", "opacity"].iter().any(|k| key.contains(k)) {
        Some("Double")
    } else if key.contains("path") {
        Some("ImagePath")
    } else if key.contains("text") {
        Some("String")
    } else {
        None
    }
}

/// Python's `int(x)` succeeds.
fn python_int(s: &str) -> bool {
    let t = s.trim();
    let t = t.strip_prefix(['+', '-']).unwrap_or(t);
    digits_with_underscores(t)
}

fn digits_with_underscores(t: &str) -> bool {
    !t.is_empty() && !t.starts_with('_') && !t.ends_with('_') && !t.contains("__") && t.chars().all(|c| c.is_ascii_digit() || c == '_')
}

/// Python's `float(x)` succeeds.
fn python_float(s: &str) -> bool {
    let t = s.trim();
    let t = t.strip_prefix(['+', '-']).unwrap_or(t);
    let l = t.to_ascii_lowercase();
    if ["inf", "infinity", "nan"].contains(&l.as_str()) {
        return true;
    }
    let (mantissa, exp) = match l.find('e') {
        Some(i) => (&l[..i], Some(&l[i + 1..])),
        None => (l.as_str(), None),
    };
    if let Some(exp) = exp {
        let exp = exp.strip_prefix(['+', '-']).unwrap_or(exp);
        if !digits_with_underscores(exp) {
            return false;
        }
    }
    match mantissa.split_once('.') {
        Some((a, b)) => (a.is_empty() || digits_with_underscores(a)) && (b.is_empty() || digits_with_underscores(b)) && !(a.is_empty() && b.is_empty()),
        None => digits_with_underscores(mantissa),
    }
}

fn scalar(values: &BTreeSet<String>) -> &'static str {
    if values.iter().all(|v| v == "true" || v == "false") {
        "Boolean"
    } else if values.iter().all(|v| python_int(v)) {
        "Integer"
    } else if values.iter().all(|v| python_float(v)) {
        "Double"
    } else {
        "String"
    }
}

fn kind_of(u: &Use) -> &'static str {
    if u.values.is_empty() {
        if let Some(h) = u.hint {
            return h;
        }
        // A list nothing types: of texts (a generated list's items, compared with them).
        if u.list {
            return "String";
        }
    }
    scalar(&u.values)
}

/// The `localState` an old template reads without saying whose it is, with its name.
fn untyped_local(v: &Obj) -> Option<&str> {
    let local = v.get("baseVariable").filter(|b| b.is_obj())?.get("localState")?.as_obj()?;
    if local.contains_key("stateVariableType") || !local.get("fieldIdentifier").is_some_and(J::is_obj) {
        return None;
    }
    local.get("fieldIdentifier")?.get("name").filter(|n| n.truthy())?.as_str()
}

fn uses_walk(v: &J, refs: &mut Vec<String>, uses: &mut HashMap<String, Use>, update_type: Option<&J>, prop: Option<&str>) {
    match v {
        J::Obj(d) => {
            let update_type = d.get("updateType").or(update_type);
            if let Some(name) = untyped_local(d) {
                refs.push(name.to_string());
                let use_ = uses.entry(name.to_string()).or_default();
                let operations: Vec<&Obj> = d.get("operations").map(J::items).unwrap_or(&[]).iter().filter_map(J::as_obj).collect();
                // A list when read as one, or when a list is generated from it.
                if operations.iter().any(|o| LIST_OPERATIONS.iter().any(|k| o.contains_key(*k))) || prop == Some("generatorVariable") {
                    use_.list = true;
                }
                // Read as it is, or as a list's item: the type of the property it is set on.
                if let Some(h) = hint(prop) {
                    if operations.is_empty() || operations.iter().all(|o| o.contains_key("listItemAtIndex")) {
                        use_.hint.get_or_insert(h);
                    }
                }
            }
            let field = d.get("fieldIdentifier").filter(|f| f.truthy()).or_else(|| d.get("localStateField"));
            if let Some(name) = field.filter(|f| f.is_obj()).and_then(|f| f.get("name")).filter(|n| n.truthy()).and_then(J::as_str) {
                if ["setValue", "clearValue"].iter().chain(LIST_UPDATES).any(|k| d.contains_key(*k)) {
                    let use_ = uses.entry(name.to_string()).or_default();
                    use_.types.insert(update_type.map(J::py_str).filter(|_| update_type.is_some_and(|u| !u.is_null())));
                    if LIST_UPDATES.iter().any(|k| d.contains_key(*k)) {
                        use_.list = true;
                    }
                    for k in std::iter::once(&"setValue").chain(LIST_UPDATES) {
                        let Some(x) = d.get(*k).filter(|x| x.is_obj()) else { continue };
                        let value = x.sub("inputValue").get("serializedValue");
                        if let Some(value) = value.filter(|v| !v.is_null()) {
                            use_.values.insert(value.py_str());
                        }
                    }
                }
            }
            for (k, x) in d {
                let next = if ["variable", "baseVariable", "inputValue", "value"].contains(&k.as_str()) { prop } else { Some(k.as_str()) };
                uses_walk(x, refs, uses, update_type, next);
            }
        }
        J::Arr(a) => {
            for x in a {
                uses_walk(x, refs, uses, update_type, prop);
            }
        }
        _ => {}
    }
}

fn set_kinds(v: &mut J, kinds: &HashMap<String, &'static str>) {
    match v {
        J::Obj(d) => {
            if let Some(name) = untyped_local(d).map(str::to_string) {
                if let Some(local) = d.get_mut("baseVariable").and_then(|b| b.get_mut("localState")).and_then(J::as_obj_mut) {
                    local.insert("stateVariableType".into(), J::from(kinds[&name]));
                }
            }
            for x in d.values_mut() {
                set_kinds(x, kinds);
            }
        }
        J::Arr(a) => {
            for x in a {
                set_kinds(x, kinds);
            }
        }
        _ => {}
    }
}

fn state_name(f: &J) -> Option<String> {
    f.sub("parameter").sub("identifier").get("name").and_then(J::as_str).map(str::to_string)
}

fn declared_type(kind: &str, list: bool) -> J {
    if list { obj([("listType", obj([("scalarType", J::from(kind))]))]) } else { obj([("scalarType", J::from(kind))]) }
}

/// A state variable an old template reads without saying whose it is (`localState: {fieldIdentifier}` without
/// `stateVariableType`): the page's or component's own when it declares one of that name
/// (`classModel.stateFields`), else the app's (iMessage's « messageReaction »).
///
/// A variable declared nowhere (a page or component template of the marketplace, which comes without the project's
/// app state: BMW APP's « Blue », Dynamic item selector's « itemsSelected ») is declared: the page's or component's
/// when its updates say so (`updateType: WIDGET`), else the app's (FlutterFlow's former « Local State »), with the
/// type its uses give it: a list when it is read or updated as one, of the values it is given (Boolean when they are
/// true or false, or none is given).
fn state_kinds(data: &mut J, report: &mut Report) {
    let app: HashSet<Option<String>> = data.sub("appState").get("fields").filter(|f| f.truthy()).map(J::items).unwrap_or(&[]).iter()
        .map(state_name).collect();
    let mut missing_app: IndexMap<String, Use> = IndexMap::new();
    if let Some(J::Obj(classes)) = data.get_mut("widgetClasses") {
        for widget in classes.values_mut() {
            let J::Obj(w) = widget else { continue };
            let attached = match w.get("classModel") {
                None => {
                    w.insert("classModel".into(), J::Obj(Obj::new()));
                    true
                }
                Some(J::Obj(_)) => true,
                Some(_) => false,
            };
            let mut detached = Obj::new();
            let own_fields: Vec<J> = {
                let model = if attached { w.get("classModel").and_then(J::as_obj).unwrap() } else { &detached };
                model.get("stateFields").filter(|f| f.truthy()).map(J::items).unwrap_or(&[]).to_vec()
            };
            let mut own: HashSet<Option<String>> = own_fields.iter().map(state_name).collect();
            let (mut refs, mut uses) = (vec![], HashMap::new());
            uses_walk(widget, &mut refs, &mut uses, None, None);
            let J::Obj(w) = widget else { continue };
            let mut kinds: HashMap<String, &'static str> = HashMap::new();
            for name in &refs {
                let use_ = uses.get(name).cloned().unwrap_or_default();
                let key = Some(name.clone());
                if !own.contains(&key) && !app.contains(&key) {
                    if use_.types.contains(&Some("WIDGET".to_string())) {
                        let field = obj([("parameter", obj([("identifier", obj([("name", J::from(name.as_str()))])), ("dataType", declared_type(kind_of(&use_), use_.list))]))]);
                        let model = if attached { w.get_mut("classModel").and_then(J::as_obj_mut).unwrap() } else { &mut detached };
                        if let Some(J::Arr(fields)) = Some(model.entry("stateFields".to_string()).or_insert_with(|| J::Arr(vec![]))) {
                            fields.push(field);
                        }
                        own.insert(key.clone());
                        report.migrated += 1;
                    } else {
                        let known = missing_app.entry(name.clone()).or_default();
                        known.values.extend(use_.values.iter().cloned());
                        known.list |= use_.list;
                        if let Some(h) = use_.hint {
                            known.hint.get_or_insert(h);
                        }
                    }
                }
                kinds.insert(name.clone(), if own.contains(&key) { "WIDGET_CLASS_STATE" } else { "APP_STATE" });
                report.migrated += 1;
            }
            set_kinds(widget, &kinds);
            let J::Obj(w) = widget else { continue };
            if attached && w.get("classModel").and_then(J::as_obj).is_some_and(Obj::is_empty) {
                pop(w, "classModel");
            }
        }
    }
    if !missing_app.is_empty() {
        let Some(project) = data.as_obj_mut() else { return };
        let state = project.entry("appState".to_string()).or_insert_with(|| J::Obj(Obj::new()));
        if !state.is_obj() {
            *state = J::Obj(Obj::new());
        }
        let fields = state.as_obj_mut().unwrap().entry("fields".to_string()).or_insert_with(|| J::Arr(vec![]));
        let J::Arr(fields) = fields else { return };
        let mut names: Vec<&String> = missing_app.keys().collect();
        names.sort();
        for name in names {
            let use_ = &missing_app[name];
            fields.push(obj([("parameter", obj([("identifier", obj([("name", J::from(name.as_str()))])), ("dataType", declared_type(kind_of(use_), use_.list))])), ("persisted", J::Bool(false))]));
            report.migrated += 1;
        }
    }
}

/// The project (FFProject, as `files` wraps the other schemas) in the current format; `report` accumulates.
pub fn project(data: &mut J, report: &mut Report) {
    let mut m = Migration::new(data);
    let Some(d) = data.as_obj_mut() else { return };
    if let Some(J::Obj(classes)) = d.get_mut("widgetClasses") {
        for widget in classes.values_mut() {
            if widget.is_obj() {
                m.tree(widget, "widgetClass");
            }
        }
    }
    for key in ["theme", "navBar", "defaultAppBar", "customCode", "appState", "appConstants"] {
        let Some(J::Obj(part)) = d.get_mut(key) else { continue };
        let keep = if key == "navBar" { pop(part, "legacyPageKeyOrder").filter(|k| !k.is_null()) } else { None };
        m.tree_obj(part, key);
        if let Some(keep) = keep {
            part.insert("legacyPageKeyOrder".into(), keep); // logic's
        }
    }
    if let Some(J::Obj(settings)) = d.get_mut("appSettings") {
        if let Some(languages @ J::Obj(_)) = settings.get_mut("internationalizationSettings") {
            m.tree(languages, "internationalizationSettings");
        }
    }
    if let Some(J::Obj(backend)) = d.get_mut("backend") {
        if let Some(schema @ J::Obj(_)) = backend.get_mut("dataSchemaConfig") {
            m.tree(schema, "dataSchemaConfig");
        }
    }
    lift(data);
    state_kinds(data, &mut m.report);
    report.migrated += m.report.migrated;
    report.obsolete += m.report.obsolete;
    report.overrides += m.report.overrides;
    for (k, n) in m.report.lost {
        *report.lost.entry(k).or_default() += n;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::marketplace::import::json::loads;

    fn page(props: &str, node: &str) -> J {
        loads(&format!(r#"{{"name": "T", "widgetClasses": {{"Scaffold_a": {{"name": "Home", "node": {{
            "key": "Scaffold_a", "type": "Scaffold", "children": [{{"key": "Text_t", "type": "Text", "props": {props}{node}}}]}}}}}}}}"#)).unwrap()
    }

    fn migrated(mut data: J) -> (J, Report) {
        let mut report = Report::default();
        project(&mut data, &mut report);
        (data, report)
    }

    fn props(data: &J) -> &J {
        &data["widgetClasses"]["Scaffold_a"]["node"]["children"][0]["props"]
    }

    #[test]
    fn values_take_their_current_fields() {
        let (data, report) = migrated(page(r#"{
            "text": {"legacyText": "Sign In", "legacyFontSize": 24, "legacyColor": {"themeColor": "PRIMARY"}, "themeStyle": "DISPLAY_SMALL"},
            "padding": {"legacyTop": 24, "type": "FF_PADDING_ONLY"}, "opacity": {"legacyOpacity": 1}}"#, ""));
        let p = props(&data);
        assert_eq!(p["text"]["textValue"], loads(r#"{"inputValue": "Sign In"}"#).unwrap());
        assert_eq!(p["text"]["fontSizeValue"], loads(r#"{"inputValue": 24}"#).unwrap());
        assert_eq!(p["text"]["colorValue"], loads(r#"{"inputValue": {"themeColor": "PRIMARY"}}"#).unwrap());
        assert_eq!(p["padding"], loads(r#"{"type": "FF_PADDING_ONLY", "topValue": {"inputValue": 24}}"#).unwrap());
        assert_eq!(p["opacity"], loads(r#"{"opacityValue": {"inputValue": 1}}"#).unwrap());
        assert!(report.lost.is_empty());
    }

    #[test]
    fn an_override_binds_the_value_its_tag_path_names() {
        let variable = r#"{"source": "WIDGET_CLASS_PARAMETER", "legacyNodeKey": "Container_c", "baseVariable": {"widgetClass": {"paramIdentifier": {"name": "title"}}}}"#;
        let (data, report) = migrated(page(&format!(r#"{{"text": {{"legacyText": "Hello"}}, "legacyOverrides": [{{"tagPath": [2, 1], "variable": {variable}}}]}}"#), ""));
        let text = &props(&data)["text"];
        assert_eq!(text["textValue"]["mostRecentInputValue"], J::from("Hello"));
        assert_eq!(text["textValue"]["variable"]["nodeKeyRef"], loads(r#"{"key": "Container_c"}"#).unwrap());
        assert_eq!(report.overrides, 1);
    }

    #[test]
    fn old_types_become_a_data_type() {
        let (data, _) = migrated(loads(r#"{"name": "T", "appState": {"fields": [{"parameter": {"identifier": {"name": "tags"}, "legacyType": "String", "legacyIsList": true}}]}}"#).unwrap());
        assert_eq!(data["appState"]["fields"][0]["parameter"]["dataType"], loads(r#"{"listType": {"scalarType": "String"}}"#).unwrap());
    }

    #[test]
    fn actions_are_left_to_logic() {
        let action = r#"{"rootAction": {"action": {"navigate": {"legacyPageNodeKey": "Scaffold_b"}}}}"#;
        let (data, _) = migrated(page(r#"{"text": {"legacyText": "Go"}}"#, &format!(r#", "triggerActions": [{action}]"#)));
        assert_eq!(data["widgetClasses"]["Scaffold_a"]["node"]["children"][0]["triggerActions"][0], loads(action).unwrap());
    }
}
