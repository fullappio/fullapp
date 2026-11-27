//! Reading back an archive this build's « Download Project YAMLs » wrote (crate::export::project_yaml, marked with
//! `fullappFormat` in app-details.yaml): the same project, ids included (the 8-character keys are made from them,
//! `project_yaml::id_of_key`). Each widget is gathered back as the agent's compact view (its settings under their
//! names, `ai_builder::compact_node`) and completed as the agent's are (`ai_builder::fix_node`). An archive of the
//! original goes through `ff_import`, which knows its own defaults.

use crate::core::model::*;
use crate::export::project_yaml::{camel_name, id_of_key, lower_first, snake_name, style_name, FORMAT_KEY, KNOWN_ACTIONS};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

const TYPES: [VarType; 24] = [VarType::String, VarType::Integer, VarType::Double, VarType::Boolean, VarType::Color, VarType::DateTime, VarType::ImagePath,
    VarType::DataType, VarType::Enum, VarType::ChildWidget, VarType::CustomClass, VarType::Action, VarType::LatLng, VarType::VideoPath, VarType::AudioPath,
    VarType::DocumentReference, VarType::Document, VarType::Json, VarType::TimestampRange, VarType::GooglePlace, VarType::SqliteRow, VarType::UploadedFile,
    VarType::CustomEnum, VarType::BuiltInEnum];

fn yaml(files: &BTreeMap<String, String>, path: &str) -> Option<Value> {
    files.get(path).and_then(|t| crate::editor::data::yaml_edit::to_json(t).ok())
}

/// The archive was written by this build (app-details.yaml says its format).
pub fn is_fullapp(files: &BTreeMap<String, String>) -> bool {
    yaml(files, "app-details.yaml").is_some_and(|d| format_of(&d).is_some())
}

/// The format an archive of this build was written in (`fullappFormat`).
fn format_of(details: &Value) -> Option<&Value> {
    details.get(FORMAT_KEY)
}

/// "PRIMARY_TEXT" → the theme's colour of that name ("Primary Text"), else the words.
fn theme_name(constant: &str, theme: &Theme) -> String {
    theme.colors.iter().find(|c| style_name(&c.name) == constant).map(|c| c.name.clone()).unwrap_or_else(|| {
        constant.split('_').filter(|w| !w.is_empty()).map(|w| { let l = w.to_lowercase(); let mut c = l.chars(); c.next().map(|f| f.to_uppercase().chain(c).collect::<String>()).unwrap_or_default() }).collect::<Vec<_>>().join(" ")
    })
}

/// A colour in the original's shape (`{themeColor: …}` or `{value: "<ARGB>"}`), exactly those.
fn ff_color(v: &Value, theme: &Theme) -> Option<ColorRef> {
    let o = v.as_object().filter(|o| o.len() == 1)?;
    if let Some(name) = o.get("themeColor").and_then(Value::as_str) { return Some(ColorRef::Theme(theme_name(name, theme))); }
    let n: u32 = o.get("value")?.as_str()?.parse().ok()?;
    Some(ColorRef::Custom([(n >> 16) as u8, (n >> 8) as u8, n as u8, (n >> 24) as u8]))
}

/// A setting's value back in the agent's form (project_yaml::encode_prop's inverse).
fn decode_prop(kind: Kind, name: &str, v: &Value, theme: &Theme) -> Value {
    let color = crate::widget::spec(kind).and_then(|s| s.props.iter().find(|p| p.name == name)).is_some_and(|p| matches!(p.ty, crate::widget::PropType::Color));
    if color {
        return match v { Value::Null => Value::Null, v => ff_color(v, theme).map(|c| crate::widget::color_value(&c)).unwrap_or_else(|| v.clone()) };
    }
    if let Some(c) = ff_color(v, theme) { return serde_json::to_value(c).unwrap_or_default(); }
    match (name, v) {
        ("fontWeight", Value::String(s)) if s.starts_with('w') => s[1..].parse::<i64>().map(|n| json!(n)).unwrap_or_else(|_| v.clone()),
        ("mainAxisAlignment", Value::String(s)) => s.strip_prefix("main_axis_").map(|r| json!(camel_name(r))).unwrap_or_else(|| v.clone()),
        ("crossAxisAlignment", Value::String(s)) => s.strip_prefix("cross_axis_").map(|r| json!(camel_name(r))).unwrap_or_else(|| v.clone()),
        ("textAlign", Value::String(s)) => s.strip_prefix("ALIGN_").map(|r| json!(r.to_lowercase())).unwrap_or_else(|| v.clone()),
        _ => v.clone(),
    }
}

/// A declared type: (type, the struct / enum / class it names, list).
fn data_type(t: &Value) -> (VarType, String, bool) {
    let (inner, list) = match t.get("listType") { Some(i) => (i, true), None => (t, false) };
    let scalar = inner.get("scalarType").and_then(Value::as_str).unwrap_or("String");
    let ty = TYPES.into_iter().find(|ty| crate::export::project_yaml::scalar(*ty) == scalar).unwrap_or(VarType::String);
    let sub = inner.get("subType");
    let named = sub.and_then(|s| s.pointer("/dataStructIdentifier/name").or_else(|| s.pointer("/enumIdentifier/name")).or_else(|| s.get("typeName")))
        .and_then(Value::as_str).unwrap_or_default().to_string();
    (ty, named, list)
}

/// A variable as `project_yaml::variable_json` wrote it.
fn variable(v: &Value) -> Variable {
    let name = v.pointer("/identifier/name").and_then(Value::as_str).unwrap_or_default();
    let (ty, named, list) = data_type(v.get("dataType").unwrap_or(&Value::Null));
    let mut var = Variable::new(name, ty, v.pointer("/defaultValue/serializedValue").and_then(Value::as_str).unwrap_or_default());
    var.data_type = named;
    var.is_list = list;
    var.persisted = v.get("persisted").and_then(Value::as_bool).unwrap_or(false);
    var.required = v.get("required").and_then(Value::as_bool).unwrap_or(true);
    var.description = v.get("description").and_then(Value::as_str).unwrap_or_default().to_string();
    var.action_args = v.get("actionArgs").and_then(Value::as_array).map(|a| a.iter().map(variable).collect()).unwrap_or_default();
    var
}

fn variables(file: Option<Value>, inner: &str) -> Vec<Variable> {
    file.and_then(|f| f.get("fields").and_then(Value::as_array).cloned()).unwrap_or_default().iter().map(|f| variable(if inner.is_empty() { f } else { f.get(inner).unwrap_or(f) })).collect()
}

/// One action file back (project_yaml::action_json): the action whole under its type's name.
fn action(file: &Value) -> Option<Action> {
    for (k, v) in file.as_object()? {
        if k == "key" { continue; }
        // A call of the builder's catalogue: its kind and params.
        if v.get("kind").is_some() && v.get("params").is_some() {
            return serde_json::from_value(json!({ "Do": v })).ok();
        }
        if KNOWN_ACTIONS.contains(&k.as_str()) { continue; }
        let variant = crate::export::project_yaml::upper_first(k);
        if let Ok(a) = serde_json::from_value::<Action>(json!({ variant.clone(): v })) { return Some(a); }
        if let Ok(a) = serde_json::from_value::<Action>(json!(variant)) { return Some(a); }
    }
    None
}

/// A widget's (or page's On Page Load) actions by trigger, from its trigger_actions folder, in their order.
fn chains(files: &BTreeMap<String, String>, dir: &str) -> Vec<(String, Vec<Action>, i64)> {
    let base = format!("{dir}/trigger_actions/");
    let mut out = vec![];
    for path in files.keys().filter(|p| p.starts_with(&base) && p.ends_with(".yaml") && !p[base.len()..].contains('/')) {
        let Some(chain) = yaml(files, path) else { continue };
        let trigger = chain.pointer("/trigger/triggerType").and_then(Value::as_str).unwrap_or_default().to_string();
        let folder = path.trim_end_matches(".yaml");
        let mut actions = vec![];
        let mut step = chain.get("rootAction").cloned();
        while let Some(s) = step {
            if let Some(k) = s.pointer("/action/key").and_then(Value::as_str) {
                if let Some(a) = yaml(files, &format!("{folder}/action/id-{k}.yaml")).as_ref().and_then(action) { actions.push(a); }
            }
            step = s.get("followUpAction").cloned();
        }
        out.push((trigger, actions, chain.get("index").and_then(Value::as_i64).unwrap_or(0)));
    }
    out.sort_by_key(|c| c.2);
    out
}

struct Reader<'a> {
    files: &'a BTreeMap<String, String>,
    theme: Theme,
    inspector_fields: Vec<String>,
}

impl Reader<'_> {
    /// A widget of an outline (`key` and its `children`) as the agent's compact JSON, its children too.
    fn node(&self, entry: &Value, dir: &str) -> Result<Value, String> {
        let full = entry.get("key").and_then(Value::as_str).ok_or("a widget of the outline has no key")?;
        let (ty, k) = full.rsplit_once('_').ok_or_else(|| format!("{full} isn't a widget key"))?;
        let file = yaml(self.files, &format!("{dir}/id-{full}.yaml")).ok_or_else(|| format!("{dir}/id-{full}.yaml is missing"))?;
        if let Some(t) = file.get("type").and_then(Value::as_str).filter(|t| *t != ty) {
            return Err(format!("{dir}/id-{full}.yaml: type is {t}, but this file describes a {ty}."));
        }
        let kind: Kind = match file.get("componentClassKeyRef") {
            Some(_) => Kind::ComponentRef,
            None => serde_json::from_value(json!(ty)).map_err(|_| format!("{full}: unknown widget type {ty}"))?,
        };
        let mut n = Map::new();
        n.insert("id".into(), json!(id_of_key(k).unwrap_or(0)));
        n.insert("kind".into(), serde_json::to_value(kind).unwrap_or_default());
        // The name a widget shows while it has none (« DataTable » for a PaginatedDataTable) isn't one of its own.
        if let Some(name) = file.get("name").and_then(Value::as_str).filter(|name| *name != kind.label() && *name != crate::core::model::default_name(kind)) { n.insert("name".into(), json!(name)); }
        // Its settings, in its type's section.
        let registry = crate::widget::agent_names(kind);
        let template = crate::core::storage::template_value(kind);
        let stored: Vec<String> = template["props"].as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
        let mut props = Map::new();
        let mut bindings = Map::new();
        let section = file.pointer(&format!("/props/{}", lower_first(ty))).and_then(Value::as_object).cloned().unwrap_or_default();
        for (field, v) in &section {
            let Some(name) = field.strip_suffix("Value") else { continue };
            if let Some(var) = v.get("variable") {
                let mut b = var.clone();
                let key = b.as_object_mut().and_then(|o| o.remove("bindingKey")).and_then(|k| k.as_str().map(str::to_string)).unwrap_or_else(|| snake_name(name));
                bindings.insert(key, b);
            }
            let Some(input) = v.get("inputValue") else { continue };
            if registry.iter().any(|r| r == name) || crate::widget::field::find(kind, name).is_some() {
                props.insert(name.to_string(), decode_prop(kind, name, input, &self.theme));
            } else {
                // A stored field: its name camelCased, or as it is when that would be a registry prop's (an empty
                // map, `spec`, isn't in the template: any other name is a stored one too).
                let s = [snake_name(name), name.to_string()].into_iter().find(|s| stored.contains(s)).unwrap_or_else(|| snake_name(name));
                props.insert(s.clone(), decode_prop(kind, &s, input, &self.theme));
            }
        }
        if !bindings.is_empty() { props.insert("bindings".into(), Value::Object(bindings)); }
        if !props.is_empty() { n.insert("props".into(), Value::Object(props)); }
        // Its inspector's settings, and its generated children.
        let mut inspector = Map::new();
        for (field, v) in file.as_object().into_iter().flatten() {
            let snake = snake_name(field);
            if self.inspector_fields.contains(&snake) && snake != "dynamic" { inspector.insert(snake, v.clone()); }
        }
        if let Some(g) = file.get("generatorVariable") {
            inspector.insert("dynamic".into(), json!({ "variable": g.pointer("/identifier/name").cloned().unwrap_or(json!("")), "value": g.get("variable").cloned().unwrap_or(Value::Null),
                "max_items": g.get("maxItems").cloned().unwrap_or(json!(0)) }));
        }
        if !inspector.is_empty() { n.insert("inspector".into(), Value::Object(inspector)); }
        if let Some(a) = file.get("animations") { n.insert("animations".into(), a.clone()); }
        let flows: Vec<Value> = chains(self.files, &format!("{dir}/id-{full}")).into_iter().filter_map(|(trigger, actions, _)| {
            let t = Trigger::ALL.into_iter().chain(Trigger::callbacks(16)).chain(Trigger::shortcuts(16)).find(|t| crate::export::project_yaml::trigger_name(*t) == trigger)?;
            Some(serde_json::to_value(ActionFlow { trigger: t, actions }).unwrap_or_default())
        }).collect();
        if !flows.is_empty() { n.insert("flows".into(), Value::Array(flows)); }
        let children = entry.get("children").and_then(Value::as_array).cloned().unwrap_or_default();
        let children: Vec<Value> = children.iter().map(|c| self.node(c, dir)).collect::<Result<_, _>>()?;
        n.insert("children".into(), Value::Array(children));
        Ok(Value::Object(n))
    }

    /// The root widget of a page's or component's outline (`node.body`), complete.
    fn root(&self, base: &str, outline: &str) -> Result<Node, String> {
        let tree = yaml(self.files, &format!("{base}/{outline}.yaml")).ok_or_else(|| format!("{base}/{outline}.yaml is missing"))?;
        let body = tree.pointer("/node/body").ok_or_else(|| format!("{base}/{outline}.yaml has no body"))?;
        let mut v = self.node(body, &format!("{base}/{outline}/node"))?;
        crate::ai::builder::fix_node(&mut v, &mut Default::default())?;
        serde_json::from_value(v).map_err(|e| format!("{base}: {e}"))
    }
}

/// The items of a folder (`<folder>/id-<key>.yaml`), in their order.
fn folder(files: &BTreeMap<String, String>, folder: &str) -> Vec<(String, Value)> {
    let mut items: Vec<(String, Value)> = files.keys()
        .filter(|k| k.starts_with(&format!("{folder}/id-")) && k.ends_with(".yaml") && k.matches('/').count() == 1)
        .filter_map(|k| yaml(files, k).map(|v| (k.clone(), v))).collect();
    items.sort_by_key(|(_, v)| v.get("index").and_then(Value::as_i64).unwrap_or(0));
    items
}

/// The project an archive of this build holds.
pub fn read(files: &BTreeMap<String, String>) -> Result<Project, String> {
    let details = yaml(files, "app-details.yaml").ok_or("This archive has no app-details.yaml.")?;
    let format = format_of(&details).and_then(Value::as_u64).unwrap_or(1);
    if format > PROJECT_FORMAT as u64 {
        return Err(format!("This archive was written by a newer version of FullApp (format {format}; this one reads up to {PROJECT_FORMAT})."));
    }
    let name = details.get("name").and_then(Value::as_str).unwrap_or("Imported app").to_string();
    let mut p = serde_json::to_value(Project::blank(&name)).map_err(|e| e.to_string())?;
    p["format_version"] = json!(PROJECT_FORMAT);
    for (field, key) in [("package_name", "packageName"), ("show_nav_bar", "showNavBar"), ("current_env", "currentEnv"), ("updated", "updated")] {
        if let Some(v) = details.get(key) { p[field] = v.clone(); }
    }
    if details.get("updated").is_none() { p["updated"] = json!(0); }
    // The theme first: colours are named after it.
    if let Some(Value::Object(t)) = yaml(files, "theme.yaml") {
        for (k, v) in t.iter().filter(|(k, _)| *k != "defaultTypography") { p["theme"][snake_name(k)] = v.clone(); }
    }
    let theme: Theme = serde_json::from_value(p["theme"].clone()).map_err(|e| format!("theme.yaml: {e}"))?;
    p["app_state"] = serde_json::to_value(variables(yaml(files, "app-state.yaml"), "parameter")).unwrap_or_default();
    p["constants"] = serde_json::to_value(variables(yaml(files, "app-constants.yaml"), "parameter")).unwrap_or_default();
    p["design_tokens"] = serde_json::to_value(variables(yaml(files, "design-tokens.yaml"), "parameter")).unwrap_or_default();
    p["remote_config"] = serde_json::to_value(variables(yaml(files, "remote-config.yaml"), "parameter")).unwrap_or_default();
    for (field, dir) in [("data_types", "data-structs"), ("collections", "collections")] {
        let list: Vec<DataType> = folder(files, dir).into_iter().map(|(_, v)| DataType {
            name: v.pointer("/identifier/name").and_then(Value::as_str).unwrap_or_default().into(),
            fields: v.get("fields").and_then(Value::as_array).map(|a| a.iter().map(variable).collect()).unwrap_or_default(),
            folder: v.get("folder").and_then(Value::as_str).unwrap_or_default().into(),
        }).collect();
        p[field] = serde_json::to_value(list).unwrap_or_default();
    }
    p["enums"] = Value::Array(folder(files, "enums").into_iter().map(|(_, v)| json!({ "name": v.pointer("/identifier/name").cloned().unwrap_or(json!("")),
        "values": v.get("values").cloned().unwrap_or(json!([])), "folder": v.get("folder").cloned().unwrap_or(json!("")) })).collect());
    // Custom code: each category's folder, its settings and its code file.
    let mut code = vec![];
    let folders: std::collections::BTreeSet<String> = files.keys().filter_map(|k| k.split_once("/id-").map(|(f, _)| f.to_string())).filter(|f| !f.contains('/') && (f.starts_with("custom-") || f == "cloud-functions")).collect();
    for dir in folders {
        for (path, v) in folder(files, &dir) {
            let mut f = Map::new();
            for (k, x) in v.as_object().into_iter().flatten().filter(|(k, _)| !matches!(k.as_str(), "identifier" | "index")) { f.insert(snake_name(k), x.clone()); }
            f.insert("name".into(), v.pointer("/identifier/name").cloned().unwrap_or(json!("")));
            let category = f.get("category").and_then(Value::as_str).unwrap_or("Actions").to_string();
            let (_, file) = crate::export::project_yaml::code_folder(&category);
            f.insert("source".into(), json!(files.get(&format!("{}/{file}", path.trim_end_matches(".yaml"))).cloned().unwrap_or_default()));
            code.push((v.get("index").and_then(Value::as_i64).unwrap_or(0), Value::Object(f)));
        }
    }
    code.sort_by_key(|(i, _)| *i);
    p["custom_code"] = Value::Array(code.into_iter().map(|(_, v)| v).collect());
    // Every setting, from its group's file.
    let mut settings = Map::new();
    for (path, _) in files.iter().filter(|(k, _)| !k.contains('/') && k.ends_with(".yaml")) {
        if let Some(Value::Object(s)) = yaml(files, path).and_then(|v| v.get("settings").cloned()) { settings.extend(s); }
    }
    p["settings"] = Value::Object(settings);
    for (field, file) in [("api_calls", "api-calls.yaml"), ("api_groups", "api-groups.yaml"), ("app_events", "app-events.yaml"), ("ai_agents", "ai-agents.yaml"),
        ("env_values", "environment-values.yaml"), ("test_groups", "test-groups.yaml"), ("test_parameters", "test-parameters.yaml"), ("storyboard", "storyboard.yaml"),
        ("storyboard_components", "storyboard-components.yaml"), ("schema_folders", "schema-folders.yaml"), ("assets", "assets.yaml"), ("action_blocks", "action-blocks.yaml")] {
        if let Some(v) = yaml(files, file).and_then(|f| f.get(&camel_name(field)).cloned()) { p[field] = v; }
    }
    let inspector_fields = serde_json::to_value(crate::editor::property::inspector::Inspector::default()).ok().and_then(|v| v.as_object().map(|o| o.keys().cloned().collect())).unwrap_or_default();
    let reader = Reader { files, theme, inspector_fields };
    let mut pages = vec![];
    for (path, v) in folder(files, "page") {
        let scaffold = path.trim_start_matches("page/id-").trim_end_matches(".yaml").to_string();
        let page_name = v.get("name").and_then(Value::as_str).unwrap_or("Page");
        let mut page = serde_json::to_value(Page::new(page_name)).map_err(|e| e.to_string())?;
        page["id"] = json!(id_of_key(scaffold.trim_start_matches("Scaffold_")).unwrap_or_else(new_id));
        for (k, x) in v.as_object().into_iter().flatten().filter(|(k, _)| !matches!(k.as_str(), "name" | "node" | "index" | "params" | "stateFields")) { page[snake_name(k)] = x.clone(); }
        page["params"] = serde_json::to_value(v.get("params").and_then(Value::as_array).map(|a| a.iter().map(variable).collect::<Vec<_>>()).unwrap_or_default()).unwrap_or_default();
        page["state"] = serde_json::to_value(v.get("stateFields").and_then(Value::as_array).map(|a| a.iter().map(variable).collect::<Vec<_>>()).unwrap_or_default()).unwrap_or_default();
        let base = format!("page/id-{scaffold}");
        let page_chains = chains(files, &format!("{base}/page-widget-tree-outline/node/id-{scaffold}"));
        let chain = |trigger: &str| page_chains.iter().find(|c| c.0 == trigger).map(|c| c.1.clone()).unwrap_or_default();
        page["on_load"] = serde_json::to_value(chain("ON_PAGE_LOAD")).unwrap_or_default();
        page["on_dispose"] = serde_json::to_value(chain("ON_DISPOSE")).unwrap_or_default();
        page["root"] = serde_json::to_value(reader.root(&base, "page-widget-tree-outline")?).unwrap_or_default();
        pages.push(page);
    }
    p["pages"] = Value::Array(pages);
    let mut components = vec![];
    for (path, v) in folder(files, "component") {
        let container = path.trim_start_matches("component/id-").trim_end_matches(".yaml").to_string();
        let base = format!("component/id-{container}");
        components.push(json!({ "id": id_of_key(container.trim_start_matches("Container_")).unwrap_or_else(new_id),
            "name": v.get("name").cloned().unwrap_or(json!("Component")), "root": serde_json::to_value(reader.root(&base, "component-widget-tree-outline")?).unwrap_or_default() }));
    }
    p["components"] = Value::Array(components);
    let initial = details.pointer("/initialPageKeyRef/key").and_then(Value::as_str).and_then(|k| id_of_key(k.trim_start_matches("Scaffold_")));
    p["initial_page"] = json!(initial.or_else(|| p["pages"][0]["id"].as_u64()).unwrap_or(0));
    let project: Project = serde_json::from_value(p).map_err(|e| format!("The archive doesn't make a project: {e}"))?;
    crate::core::model::bump_ids(&project);
    Ok(project)
}
