use crate::core::bindings::{bound_value, Binding, Input, Source};
use crate::core::model::*;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Debug, Default)]
pub struct Outcome {
    pub actions: usize,
    pub left_out: usize,
    pub values_unread: usize,
    pub notes: Vec<String>,
    pub by_trigger: BTreeMap<String, usize>,
    pub by_kind: BTreeMap<String, usize>,
    pub left_out_by: BTreeMap<String, usize>,
}

impl Outcome {
    pub fn read(&mut self, trigger: &str, kind: &str) {
        self.actions += 1;
        *self.by_trigger.entry(if trigger.is_empty() { "Unknown".into() } else { trigger.to_string() }).or_default() += 1;
        let label = crate::action::def(kind).map(|d| d.label).unwrap_or(kind);
        *self.by_kind.entry(label.to_string()).or_default() += 1;
    }

    pub fn skip(&mut self, n: usize, why: &str) {
        self.left_out += n;
        *self.left_out_by.entry(why.to_string()).or_default() += n;
    }
}

pub const RAW_VISIBLE: &str = "ff_import.visible";
pub const RAW_CONDITION: &str = "ff_import.condition@";
pub const RAW_BIND: &str = "ff_import.bind@";
pub const RAW_CUSTOM_ARG: &str = "ff_import.custom_arg@";
pub const RAW_COMP_ARG: &str = "ff_import.comp_arg@";

pub fn raw_bind_key(prop: &str, ty: VarType) -> String {
    format!("{RAW_BIND}{prop}#{}", serde_json::to_string(&ty).unwrap_or_default().trim_matches('"'))
}

pub fn raw_bind_target(key: &str) -> Option<(String, VarType)> {
    let (prop, ty) = key.strip_prefix(RAW_BIND)?.split_once('#')?;
    Some((prop.to_string(), serde_json::from_str(&format!("\"{ty}\"")).ok()?))
}

pub fn raw_custom_arg_key(param: &str) -> String {
    format!("{RAW_CUSTOM_ARG}{param}")
}

pub fn raw_custom_arg_target(key: &str) -> Option<String> {
    key.strip_prefix(RAW_CUSTOM_ARG).map(str::to_string)
}

pub fn raw_comp_arg_key(param: &str, ty: VarType) -> String {
    format!("{RAW_COMP_ARG}{param}#{}", serde_json::to_string(&ty).unwrap_or_default().trim_matches('"'))
}

pub fn raw_comp_arg_target(key: &str) -> Option<(String, VarType)> {
    let (param, ty) = key.strip_prefix(RAW_COMP_ARG)?.split_once('#')?;
    Some((param.to_string(), serde_json::from_str(&format!("\"{ty}\"")).ok()?))
}

pub fn is_raw(key: &str) -> bool {
    key == RAW_VISIBLE
        || key.starts_with(RAW_CONDITION)
        || key.starts_with(RAW_BIND)
        || key.starts_with(RAW_CUSTOM_ARG)
        || key.starts_with(RAW_COMP_ARG)
}

pub const RAW_GENERATOR: &str = "ff_import.generator";

pub struct Keys<'a> {
    pub pages: &'a HashMap<String, u64>,
    pub components: &'a HashMap<String, u64>,
    pub widgets: &'a HashMap<String, u64>,
    pub state: &'a HashMap<String, String>,
}

pub fn yaml(files: &BTreeMap<String, String>, path: &str) -> Option<Value> {
    files.get(path).and_then(|t| crate::editor::data::yaml_edit::to_json(t).ok())
}

pub fn at<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(v, |v, k| match k.parse::<usize>() { Ok(i) if v.is_array() => v.get(i), _ => v.get(k) })
}

pub fn text_of(v: &Value, path: &str) -> Option<String> {
    at(v, path).and_then(|x| match x { Value::String(s) => Some(s.clone()), Value::Number(n) => Some(n.to_string()), Value::Bool(b) => Some(b.to_string()), _ => None })
}

pub fn flag(v: &Value, path: &str) -> Option<bool> {
    at(v, path).and_then(|x| x.as_bool().or_else(|| x.as_str().and_then(|s| s.parse().ok())))
}

pub fn ident(name: &str) -> String { crate::action::ident(name) }

pub fn builtin_constant(var: &Value) -> Option<(&'static str, &'static str)> {
    if text_of(var, "source").as_deref() != Some("CONSTANTS") { return None; }
    Some(match text_of(var, "baseVariable.constants.value")?.as_str() {
        "TRUE" => ("true", "true"),
        "FALSE" => ("false", "false"),
        "EMPTY_STRING" => ("''", ""),
        "NULL" => ("null", ""),
        "INFINITY" => ("double.infinity", "Infinity"),
        "BREAKPOINT_SMALL" => ("479.0", "479"),
        "BREAKPOINT_MEDIUM" => ("767.0", "767"),
        "BREAKPOINT_LARGE" => ("991.0", "991"),
        _ => return None,
    })
}

pub fn quote(s: &str) -> String { crate::export::codegen::state_literal(VarType::String, s) }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Owner {
    Page(u64),
    Component(u64),
    Block,
}

pub enum Slot {
    PageLoad,
    PageDispose,
    Flow(Trigger),
    Callback(String),
    Shortcut(Vec<u64>),
}

pub fn slot(chain: &Value) -> Option<Slot> {
    Some(match text_of(chain, "trigger.triggerType")?.as_str() {
        "ON_INIT_STATE" | "ON_PAGE_LOAD" => Slot::PageLoad,
        "ON_DISPOSE" => Slot::PageDispose,
        "ON_TAP" => Slot::Flow(Trigger::OnTap),
        "ON_DOUBLE_TAP" => Slot::Flow(Trigger::OnDoubleTap),
        "ON_LONG_PRESS" => Slot::Flow(Trigger::OnLongPress),
        "ON_TOGGLE_ON" => Slot::Flow(Trigger::OnToggledOn),
        "ON_TOGGLE_OFF" => Slot::Flow(Trigger::OnToggledOff),
        "ON_WIDGET_SWIPE" | "ON_PAGE_SWIPE" => Slot::Flow(Trigger::OnPageSwipe),
        "ON_TEXTFIELD_CHANGE" | "ON_CHANGE" | "ON_CHANGED" => Slot::Flow(Trigger::OnChanged),
        "ON_TEXTFIELD_SUBMIT" | "ON_SUBMIT" => Slot::Flow(Trigger::OnSubmit),
        "ON_FOCUS_CHANGE" => Slot::Flow(Trigger::OnFocusChange),
        "ON_SELECTED" | "ON_SELECT" => Slot::Flow(Trigger::OnSelected),
        "ON_TIMER_END" | "ON_COMPLETED" => Slot::Flow(Trigger::OnCompleted),
        "ON_TOGGLE" => Slot::Flow(Trigger::OnToggle),
        "ON_REORDER" => Slot::Flow(Trigger::OnReorder),
        "ON_SCROLL_TO_END" | "ON_SCROLLED_TO_END" => Slot::Flow(Trigger::OnScrolledToEnd),
        "ON_SCROLL_TO_START" | "ON_SCROLLED_TO_START" => Slot::Flow(Trigger::OnScrolledToStart),
        "ON_SCROLL_DIRECTION_CHANGED" => Slot::Flow(Trigger::OnScrollDirectionChanged),
        "ON_ACCEPT" | "ON_DRAG_ACCEPT" => Slot::Flow(Trigger::OnAccept),
        "ON_DRAG_ENTER" => Slot::Flow(Trigger::OnDragEnter),
        "ON_DRAG_EXIT" => Slot::Flow(Trigger::OnDragExit),
        "ON_PINCODE_COMPLETE" => Slot::Flow(Trigger::OnCompleted),
        "ON_DATE_SELECTED" => Slot::Flow(Trigger::OnChanged),
        "ON_PULL_TO_REFRESH" => Slot::Flow(Trigger::OnPullToRefresh),
        "ON_TAP_DOWN" => Slot::Flow(Trigger::OnTapDown),
        "ON_TAP_UP" => Slot::Flow(Trigger::OnTapUp),
        "ON_TAP_CANCEL" => Slot::Flow(Trigger::OnTapCancel),
        "ON_HORIZONTAL_DRAG_DOWN" => Slot::Flow(Trigger::OnHorizontalDragDown),
        "ON_HORIZONTAL_DRAG_UPDATE" => Slot::Flow(Trigger::OnHorizontalDragUpdate),
        "ON_HORIZONTAL_DRAG_END" => Slot::Flow(Trigger::OnHorizontalDragEnd),
        "ON_VERTICAL_DRAG_UPDATE" => Slot::Flow(Trigger::OnVerticalDragUpdate),
        "ON_VERTICAL_DRAG_END" => Slot::Flow(Trigger::OnVerticalDragEnd),
        "ON_PAN_UPDATE" => Slot::Flow(Trigger::OnPanUpdate),
        "ON_HORIZONTAL_DRAG_START" => Slot::Flow(Trigger::OnHorizontalDragStart),
        "ON_DATA_CHANGE" => Slot::Flow(Trigger::OnDataChange),
        "ON_SHORTCUT_PRESS" => Slot::Shortcut(chain.pointer("/trigger/shortcutInfo/keyboardKeys").and_then(Value::as_array)
            .map(|keys| keys.iter().filter_map(|k| k.as_str().and_then(|s| s.parse().ok()).or_else(|| k.as_u64())).collect()).unwrap_or_default()),
        "ON_TAB_CHANGE" => Slot::Flow(Trigger::OnChanged),
        "ON_MARKER_TAP" => Slot::Flow(Trigger::OnSelected),
        "CALLBACK" | "TRIGGER_UNDEFINED" => Slot::Callback(text_of(chain, "trigger.parameterIdentifier.key").or_else(|| text_of(chain, "trigger.parameterIdentifier.name"))
            .or_else(|| (text_of(chain, "trigger.triggerType").as_deref() != Some("TRIGGER_UNDEFINED")).then(String::new))?),
        _ => return None,
    })
}

pub enum Target {
    PageLoad(u64),
    PageDispose(u64),
    ComponentInit(u64),
    ComponentDispose(u64),
    Widget(u64, Slot),
}

pub struct Reader<'a> {
    pub files: &'a BTreeMap<String, String>,
    pub keys: &'a Keys<'a>,
    pub project: &'a Project,
    pub parameter_names: BTreeMap<String, BTreeMap<String, String>>,
    pub callback_inputs: BTreeMap<String, BTreeMap<String, Vec<String>>>,
    pub callback_keys: BTreeMap<String, BTreeMap<String, Vec<String>>>,
    pub inputs: Vec<String>,
    pub input_keys: Vec<String>,
    pub widget_scopes: BTreeMap<String, String>,
    pub languages: Vec<String>,
    pub generators: HashMap<String, (String, Option<Binding>)>,
    pub blocks: Vec<ActionBlock>,
    pub outcome: Outcome,
    pub trigger: String,
    pub at: String,
    pub widget: Option<u64>,
    pub widget_file: Option<String>,
    pub forms: usize,
    pub query_caches: HashMap<String, String>,
    pub periodic_names: HashMap<String, String>,
    pub walkthroughs: HashMap<String, String>,
    pub struct_fields: HashMap<String, String>,
    pub struct_field_keys: HashMap<(String, String), String>,
    pub block_params: HashMap<String, String>,
    pub state_names: HashMap<String, String>,
    pub output_names: HashMap<String, String>,
}

pub mod backend;
pub mod kinds;

pub fn import(project: &mut Project, files: &BTreeMap<String, String>, keys: &Keys) -> Outcome {
    let (targets, blocks, conditions, generated, builders, form_errors, outcome) = {
        let mut reader = Reader::new(files, keys, project);
        let generated = reader.generators_kept();
        let mut blocks = reader.action_blocks();
        let targets = reader.triggers();
        let form_errors = reader.form_errors();
        blocks.append(&mut reader.blocks);
        let conditions = reader.conditions();
        let builders = reader.builder_values();
        (targets, blocks, conditions, generated, builders, form_errors, std::mem::take(&mut reader.outcome))
    };
    for (form, field, actions) in form_errors {
        let Some(n) = node_mut(project, form) else { continue };
        let mut rules = crate::editor::property::form_validation::rules(&n.props);
        let Some(r) = rules.iter_mut().find(|r| r.field == field) else { continue };
        r.on_error = actions;
        crate::editor::property::form_validation::set_rules(&mut n.props, &rules);
    }
    for (id, param, value) in builders {
        if let Some(n) = node_mut(project, id) { n.props.custom_args_mut().insert(param, value); }
    }
    for (id, list) in generated {
        let Some(n) = node_mut(project, id) else { continue };
        n.props.spec.remove(RAW_GENERATOR);
        match list {
            Some((variable, b)) => n.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable, value: Some(b), max_items: 0 }),
            None => crate::import::flutterflow::unbind_items(n),
        }
    }
    let constants: HashMap<String, String> = project.constants.iter().map(|c| (c.name.clone(), c.default.clone())).collect();
    let roots = project.pages.iter_mut().flat_map(|p| p.trees_mut())
        .chain(project.components.iter_mut().map(|c| &mut c.root));
    for root in roots {
        root.walk_mut(&mut |n| {
            let keys: Vec<String> = n.props.spec.keys().filter(|k| is_raw(k)).cloned().collect();
            for key in keys {
                n.props.spec.remove(&key);
                let Some(b) = conditions.get(&(n.id, key.clone())) else { continue };
                if key == RAW_VISIBLE { n.props.bindings.insert("visible".into(), b.clone()); n.props.visible_if.clear(); }
                else if let Some((prop, _)) = raw_bind_target(&key) {
                    if b.source == Source::Constant && (prop == "width" || prop == "height") {
                        if let Some(x) = constants.get(&b.name).and_then(|v| v.trim().parse::<f32>().ok()).filter(|x| x.is_finite() && *x > 0.0) {
                            if prop == "width" { n.props.width = x; } else { n.props.height = x; }
                        }
                    }
                    n.props.bindings.insert(prop, b.clone());
                }
                else if let Some(param) = raw_custom_arg_target(&key) {
                    n.props.custom_args_mut().insert(param, bound_value(b));
                }
                else if let Some((param, ty)) = raw_comp_arg_target(&key) {
                    n.inspector.component_arguments.insert(param, Input { ty, value: String::new(), variable: Some(Box::new(b.clone())) });
                }
                else if let Ok(i) = key[RAW_CONDITION.len()..].parse::<usize>() { n.props.bindings.insert(crate::widget::conditional_builder::condition_key(i), b.clone()); }
            }
        });
    }
    for block in blocks {
        match project.action_blocks.iter_mut().find(|b| b.name == block.name && b.page == block.page) {
            Some(b) if b.actions.is_empty() => { b.actions = block.actions; if b.params.is_empty() { b.params = block.params; } }
            Some(_) => {}
            None => project.action_blocks.push(block),
        }
    }
    let action_params: HashMap<u64, Vec<String>> = project.components.iter()
        .map(|c| (c.id, c.root.inspector.component_parameters.iter().filter(|v| v.ty == VarType::Action).map(|v| v.name.clone()).collect())).collect();
    for (target, actions) in targets {
        match target {
            Target::PageLoad(id) => if let Some(p) = project.pages.iter_mut().find(|p| p.id == id) { p.on_load.extend(actions) },
            Target::PageDispose(id) => if let Some(p) = project.pages.iter_mut().find(|p| p.id == id) { p.on_dispose.extend(actions) },
            Target::ComponentInit(id) => if let Some(c) = project.components.iter_mut().find(|c| c.id == id) { c.root.inspector.component_on_init.extend(actions) },
            Target::ComponentDispose(id) => if let Some(c) = project.components.iter_mut().find(|c| c.id == id) { c.root.inspector.component_on_dispose.extend(actions) },
            Target::Widget(id, slot) => {
                let Some(n) = node_mut(project, id) else { continue };
                let trigger = match slot {
                    Slot::Flow(t) => t,
                    Slot::Callback(name) => {
                        let used = n.flows.iter().filter(|f| matches!(f.trigger, Trigger::Callback(_))).count();
                        let trigger = Trigger::Callback(used as u8 + 1);
                        if n.kind == Kind::ComponentRef {
                            n.inspector.component_arguments.insert(name, Input::literal(VarType::Action, trigger.label()));
                        } else {
                            let builders: Vec<(String, String)> = n.props.custom_args().iter().filter(|(_, v)| v.starts_with("{{builder:")).map(|(k, v)| (k.clone(), v.clone())).collect();
                            for (param, value) in builders {
                                let Some(mut spec) = value.strip_prefix("{{builder:").and_then(|v| v.strip_suffix("}}")).and_then(|j| serde_json::from_str::<Value>(j).ok()) else { continue };
                                let takes = spec.get("component").and_then(Value::as_u64).and_then(|c| action_params.get(&c)).is_some_and(|names| names.contains(&name));
                                let Some(args) = spec.get_mut("args").and_then(Value::as_object_mut).filter(|a| takes && !a.contains_key(&name)) else { continue };
                                args.insert(name.clone(), Value::String(format!("{{{{callback:{}}}}}", trigger.label())));
                                n.props.custom_args_mut().insert(param, format!("{{{{builder:{spec}}}}}"));
                            }
                            n.props.custom_args_mut().insert(name, trigger.label().to_string());
                        }
                        trigger
                    }
                    Slot::Shortcut(keys) => {
                        let trigger = Trigger::OnShortcut(crate::action::shortcuts::next(n));
                        if let Trigger::OnShortcut(i) = trigger { crate::action::shortcuts::set_keys(n, i, &keys); }
                        trigger
                    }
                    Slot::PageLoad | Slot::PageDispose => continue,
                };
                match n.flows.iter_mut().find(|f| f.trigger == trigger) {
                    Some(f) => f.actions.extend(actions),
                    None => n.flows.push(ActionFlow { trigger, actions }),
                }
            }
        }
    }
    let mut outcome = outcome;
    declare_updated_state(project, &mut outcome);
    let read = crate::editor::data::variable_sources::components_read_ids(project);
    for c in project.components.iter_mut().filter(|c| read.contains(&c.id)) {
        c.root.props.spec.insert(crate::editor::data::variable_sources::STATE_READ_OUTSIDE.into(), "1".into());
    }
    outcome
}

pub fn declare_updated_state(project: &mut Project, outcome: &mut Outcome) {
    fn wanted(list: &[Action], kinds: &[&str], out: &mut Vec<(String, Variable)>) {
        crate::action::walk(list, &mut |a| {
            let Action::Do(c) = a else { return };
            if !kinds.contains(&c.kind.as_str()) { return; }
            for field in std::iter::once(c.params.clone()).chain(crate::action::more_fields(c)) {
                let name = field.get("variable").cloned().unwrap_or_default();
                if name.trim().is_empty() { continue; }
                let op = field.get("op").map(String::as_str).unwrap_or("Set Value");
                let value = field.get("value").cloned().unwrap_or_default();
                let list = matches!(op, "Add to List" | "Remove from List" | "Remove from Index" | "Insert at Index" | "Update Item at Index" | "Clear List");
                let ty = match op {
                    "Toggle Value" => VarType::Boolean,
                    "Increment Value" | "Decrement Value" => if value.trim().parse::<i64>().is_ok() { VarType::Integer } else { VarType::Double },
                    _ => match crate::core::bindings::bound(&value).and_then(|b| b.ty) {
                        Some(t) => t,
                        None if value == "true" || value == "false" => VarType::Boolean,
                        None if value.trim().parse::<i64>().is_ok() => VarType::Integer,
                        None if value.trim().parse::<f64>().is_ok() => VarType::Double,
                        None => VarType::String,
                    },
                };
                let mut var = Variable::new(&name, if list && ty == VarType::String && value.starts_with("{{") { VarType::Json } else { ty }, "");
                var.is_list = list;
                out.push((c.kind.clone(), var));
            }
        });
    }
    let mut notes = vec![];
    let mut app = vec![];
    for i in 0..project.pages.len() {
        let mut found = vec![];
        let page = &project.pages[i];
        wanted(&page.on_load, &["update_app_state", "update_page_state"], &mut found);
        wanted(&page.on_dispose, &["update_app_state", "update_page_state"], &mut found);
        for b in project.action_blocks.iter().filter(|b| b.page == Some(page.id)) { wanted(&b.actions, &["update_app_state", "update_page_state"], &mut found); }
        page.walk_all(&mut |n| for f in &n.flows { wanted(&f.actions, &["update_app_state", "update_page_state"], &mut found) });
        for (kind, var) in found {
            if kind == "update_app_state" { app.push(var); continue; }
            let page = &mut project.pages[i];
            if !page.state.iter().any(|v| v.name == var.name) { notes.push(format!("page state {} of {} declared: its actions update it", var.name, page.name)); page.state.push(var); }
        }
    }
    for i in 0..project.components.len() {
        let mut found = vec![];
        let c = &project.components[i];
        for list in [&c.root.inspector.component_on_init, &c.root.inspector.component_on_dispose] { wanted(list, &["update_app_state", "update_component_state"], &mut found); }
        for b in project.action_blocks.iter().filter(|b| b.page == Some(c.id)) { wanted(&b.actions, &["update_app_state", "update_component_state"], &mut found); }
        c.root.walk(&mut |n| for f in &n.flows { wanted(&f.actions, &["update_app_state", "update_component_state"], &mut found) });
        for (kind, var) in found {
            if kind == "update_app_state" { app.push(var); continue; }
            let c = &mut project.components[i];
            if !c.root.inspector.component_state.iter().any(|v| v.name == var.name) { notes.push(format!("component state {} of {} declared: its actions update it", var.name, c.name)); c.root.inspector.component_state.push(var); }
        }
    }
    for block in project.action_blocks.iter().filter(|b| b.page.is_none()) { let mut found = vec![]; wanted(&block.actions, &["update_app_state"], &mut found); app.extend(found.into_iter().map(|(_, v)| v)); }
    for var in app {
        if !project.app_state.iter().any(|v| v.name == var.name) { notes.push(format!("app state {} declared: the actions update it", var.name)); project.app_state.push(var); }
    }
    outcome.notes.extend(notes);
}

pub fn declaring_component(files: &BTreeMap<String, String>, key: &str) -> Option<String> {
    files.iter().filter(|(path, text)| path.starts_with("component/id-") && path.ends_with(".yaml") && path.matches('/').count() == 1 && text.contains(key))
        .find(|(_, text)| crate::editor::data::yaml_edit::to_json(text).ok().and_then(|v| at(&v, "classModel.stateFields").and_then(Value::as_array).cloned())
            .is_some_and(|fields| fields.iter().any(|f| text_of(f, "parameter.identifier.key").as_deref() == Some(key))))
        .map(|(path, _)| path.trim_start_matches("component/id-").trim_end_matches(".yaml").to_string())
}

pub fn node_mut(project: &mut Project, id: u64) -> Option<&mut Node> {
    if let Some(page) = project.pages.iter().position(|p| p.find_any(id).is_some()) { return project.pages[page].find_any_mut(id); }
    project.components.iter_mut().find_map(|c| c.root.find_mut(id))
}

impl<'a> Reader<'a> {
    pub fn new(files: &'a BTreeMap<String, String>, keys: &'a Keys<'a>, project: &'a Project) -> Self {
        let mut parameter_names: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        let mut callback_inputs: BTreeMap<String, BTreeMap<String, Vec<String>>> = BTreeMap::new();
        let mut callback_keys: BTreeMap<String, BTreeMap<String, Vec<String>>> = BTreeMap::new();
        let mut widget_scopes = BTreeMap::new();
        for (path, text) in files {
            let definition = path.ends_with(".yaml") && (path.matches('/').count() == 1 || path.contains("/api-group-endpoint/"));
            if !definition { continue; }
            let Ok(v) = crate::editor::data::yaml_edit::to_json(text) else { continue };
            let scope = path.rsplit('/').next().unwrap_or_default().trim_start_matches("id-").trim_end_matches(".yaml").to_string();
            if path.starts_with("custom-widgets/") { if let Some(name) = text_of(&v, "identifier.name") { widget_scopes.insert(name, scope.clone()); } }
            let mut nested_names: Vec<(String, String)> = vec![];
            let names = parameter_names.entry(scope.clone()).or_default();
            let inputs = callback_inputs.entry(scope.clone()).or_default();
            let input_keys = callback_keys.entry(scope).or_default();
            let mut add = |p: &Value, fallback: &str| {
                if let Some(name) = text_of(p, "identifier.name") {
                    let key = text_of(p, "identifier.key").unwrap_or_else(|| fallback.to_string());
                    if let Some(Value::Array(nested)) = p.pointer("/dataType/nestedParams").or_else(|| p.pointer("/actionParamsValue/inputValue")) {
                        inputs.insert(key.clone(), nested.iter().filter_map(|n| text_of(n, "identifier.name")).collect());
                        input_keys.insert(key.clone(), nested.iter().filter(|n| text_of(n, "identifier.name").is_some())
                            .map(|n| text_of(n, "identifier.key").unwrap_or_default()).collect());
                        for n in nested {
                            if let (Some(k), Some(name)) = (text_of(n, "identifier.key"), text_of(n, "identifier.name")) { nested_names.push((k, name)); }
                        }
                    }
                    names.insert(key, name);
                }
            };
            match v.get("params") {
                Some(Value::Object(params)) => for (k, p) in params { add(p, k) },
                Some(Value::Array(params)) => for p in params { add(p, "") },
                _ => {}
            }
            for list in ["parameters", "arguments", "variables"] {
                if let Some(Value::Array(params)) = v.get(list) { for p in params { add(p, "") } }
            }
            for (k, name) in nested_names { names.entry(k).or_insert(name); }
        }
        let languages = yaml(files, "languages.yaml").and_then(|l| l.get("languages").and_then(Value::as_array).cloned()).unwrap_or_default()
            .iter().filter_map(|l| text_of(l, "language")).collect();
        let mut reader = Reader { files, keys, project, parameter_names, callback_inputs, callback_keys, inputs: vec![], input_keys: vec![], widget_scopes, languages, generators: HashMap::new(), blocks: vec![], outcome: Outcome::default(), trigger: String::new(), at: String::new(),
            widget: None, widget_file: None, forms: 0, query_caches: HashMap::new(), periodic_names: HashMap::new(), walkthroughs: HashMap::new(), struct_fields: HashMap::new(), struct_field_keys: HashMap::new(), block_params: HashMap::new(), state_names: HashMap::new(), output_names: HashMap::new() };
        reader.names();
        reader.generators = reader.generated_lists();
        reader
    }

    pub fn names(&mut self) {
        if let Some(Value::Array(managers)) = yaml(self.files, "app-query-cache.yaml").and_then(|v| v.get("databaseRequestManagers").cloned()) {
            for m in managers {
                if let (Some(k), Some(n)) = (text_of(&m, "identifier.key"), text_of(&m, "identifier.name")) { self.query_caches.insert(k, n); }
            }
        }
        for (path, text) in self.files {
            if path.starts_with("data-structs/") {
                let Ok(v) = crate::editor::data::yaml_edit::to_json(text) else { continue };
                let owner = text_of(&v, "identifier.key").unwrap_or_default();
                for f in v.get("fields").and_then(Value::as_array).cloned().unwrap_or_default() {
                    if let (Some(k), Some(n)) = (text_of(&f, "identifier.key"), text_of(&f, "identifier.name")) {
                        self.struct_field_keys.insert((owner.clone(), k.clone()), n.clone());
                        self.struct_fields.insert(k, n);
                    }
                }
            }
            if text.contains("outputVariableName") {
                let Ok(v) = crate::editor::data::yaml_edit::to_json(text) else { continue };
                let mut stack = vec![v];
                while let Some(x) = stack.pop() {
                    match x {
                        Value::Object(o) => {
                            if let (Some(k), Some(n)) = (o.get("key").and_then(Value::as_str), o.get("outputVariableName").and_then(Value::as_str)) { self.output_names.insert(k.to_string(), n.to_string()); }
                            stack.extend(o.into_iter().map(|(_, y)| y));
                        }
                        Value::Array(a) => stack.extend(a),
                        _ => {}
                    }
                }
            }
            if !path.starts_with("data-structs/") && (text.contains("startPeriodic") || text.contains("walkthroughIdentifier") || path.contains("walkthrough") || text.contains("\"localState\"")) {
                let Ok(v) = crate::editor::data::yaml_edit::to_json(text) else { continue };
                let mut stack = vec![v];
                while let Some(x) = stack.pop() {
                    match x {
                        Value::Object(o) => {
                            if let Some(field) = o.get("localState").and_then(|l| l.get("fieldIdentifier")) {
                                if let (Some(k), Some(n)) = (text_of(field, "key"), text_of(field, "name")) { self.state_names.entry(k).or_insert(n); }
                            }
                            if let Some(timer) = o.get("startPeriodic") {
                                if let (Some(k), Some(n)) = (o.get("key").and_then(Value::as_str), text_of(timer, "periodicTimerName")) { self.periodic_names.insert(k.to_string(), n); }
                            }
                            if let (Some(k), Some(n)) = (o.get("identifier").and_then(|i| text_of(i, "key")), o.get("identifier").and_then(|i| text_of(i, "name"))) {
                                if o.contains_key("steps") || path.contains("walkthrough") { self.walkthroughs.insert(k, n); }
                            }
                            stack.extend(o.into_iter().map(|(_, y)| y));
                        }
                        Value::Array(a) => stack.extend(a),
                        _ => {}
                    }
                }
            }
        }
    }

    pub fn declared_state(&self, owner: Owner, name: &str) -> bool {
        let p = self.project;
        p.app_state.iter().any(|v| v.name == name) || match owner {
            Owner::Page(id) => p.page(id).is_some_and(|x| x.state.iter().any(|v| v.name == name)),
            Owner::Component(id) => p.component(id).is_some_and(|c| c.root.inspector.component_state.iter().any(|v| v.name == name)),
            Owner::Block => false,
        }
    }

    pub fn output_name(&self, var: &Value) -> Option<String> {
        text_of(var, "baseVariable.actionOutput.actionKeyRef.key").and_then(|k| self.output_names.get(&k).cloned())
            .or_else(|| text_of(var, "baseVariable.actionOutput.outputVariableIdentifier.name"))
    }

    pub fn action_parameters(&self, scope: &str) -> Vec<String> {
        let Some(path) = self.files.keys().find(|p| p.ends_with(&format!("/id-{scope}.yaml")) && p.matches('/').count() == 1) else { return vec![] };
        let Some(v) = yaml(self.files, path) else { return vec![] };
        let mut out = vec![];
        let mut add = |p: &Value, fallback: &str| {
            let action = text_of(p, "dataType.scalarType").as_deref() == Some("Action") || text_of(p, "legacyType").as_deref() == Some("Action");
            if action { out.push(text_of(p, "identifier.key").or_else(|| text_of(p, "identifier.name")).unwrap_or_else(|| fallback.to_string())); }
        };
        match v.get("params") { Some(Value::Object(o)) => for (k, p) in o { add(p, k) }, Some(Value::Array(a)) => for p in a { add(p, "") }, _ => {} }
        for list in ["parameters", "arguments"] { if let Some(Value::Array(a)) = v.get(list) { for p in a { add(p, "") } } }
        out
    }

    pub fn generators_kept(&mut self) -> Vec<(u64, Option<(String, Binding)>)> {
        let mut raw = vec![];
        let roots = self.project.pages.iter().flat_map(|p| std::iter::once(&p.root).chain(p.slots()).map(|r| (Owner::Page(p.id), r)).collect::<Vec<_>>())
            .chain(self.project.components.iter().map(|c| (Owner::Component(c.id), &c.root)));
        for (owner, root) in roots {
            root.walk(&mut |n| if let Some(v) = n.props.spec.get(RAW_GENERATOR) {
                raw.push((owner, n.id, n.kind, n.props.spec.get("generator").cloned().unwrap_or_else(|| "item".into()), !n.children.is_empty(), v.clone()));
            });
        }
        let key_of: HashMap<u64, String> = self.keys.widgets.iter().map(|(k, id)| (*id, k.clone())).collect();
        let mut out = vec![];
        for (owner, id, kind, name, children, text) in raw {
            self.at = format!("the generated list of widget {id}");
            let usable = children && crate::editor::property::inspector::dynamic_supported(kind) && crate::editor::property::inspector::dynamic_name_error(&name).is_none();
            let b = serde_json::from_str::<Value>(&text).ok().filter(|_| usable).and_then(|v| self.bound(&v, owner, Some(VarType::Json)));
            let b = b.map(|b| if b.source != Source::Random { b } else {
                let mut list = Binding::new(Source::CustomExpression, crate::editor::data::variable_sources::DART);
                list.args.insert("vRandom".into(), Input { ty: VarType::Json, value: String::new(), variable: Some(Box::new(b)) });
                list.args.insert("expression".into(), Input::literal(VarType::String, "List.generate(5, (_) => vRandom)"));
                list.ty = Some(VarType::Json);
                list
            });
            match b {
                Some(b) => {
                    if let Some(key) = key_of.get(&id) { self.generators.insert(key.clone(), (name.clone(), Some(b.clone()))); }
                    out.push((id, Some((name, b))));
                }
                None => {
                    self.outcome.values_unread += 1;
                    self.note("a generated list's items couldn't be read: its template shows once".into());
                    out.push((id, None));
                }
            }
        }
        out
    }

    pub fn conditions(&mut self) -> HashMap<(u64, String), Binding> {
        let mut raw = vec![];
        let roots = self.project.pages.iter().flat_map(|p| std::iter::once(&p.root).chain(p.slots()).map(|r| (Owner::Page(p.id), r)).collect::<Vec<_>>())
            .chain(self.project.components.iter().map(|c| (Owner::Component(c.id), &c.root)));
        for (owner, root) in roots {
            root.walk(&mut |n| for (k, v) in &n.props.spec {
                if is_raw(k) { raw.push((owner, n.id, k.clone(), v.clone())); }
            });
        }
        let mut out = HashMap::new();
        for (owner, id, key, text) in raw {
            let target = raw_bind_target(&key).or_else(|| raw_comp_arg_target(&key)).or_else(|| raw_custom_arg_target(&key).map(|p| (p, VarType::Json)));
            self.at = match &target { Some((prop, _)) => format!("the {prop} of widget {id}"), None => format!("the condition of widget {id}") };
            let Ok(v) = serde_json::from_str::<Value>(&text) else { continue };
            let wrapped = if v.get("variable").is_none() && v.get("source").is_some() { serde_json::json!({ "variable": v }) } else { v };
            match self.bound(&wrapped, owner, Some(target.as_ref().map(|(_, ty)| *ty).unwrap_or(VarType::Boolean))) {
                Some(mut b) => {
                    if b.source == Source::CustomExpression && target.as_ref().is_some_and(|(prop, _)| prop == "text" || prop == "label") {
                        if let Some(e) = b.args.get_mut("expression") { e.value = format!("(({})?.toString() ?? '')", e.value); }
                    }
                    out.insert((id, key), b);
                }
                None => {
                    self.outcome.values_unread += 1;
                    let source = text_of(wrapped.get("variable").unwrap_or(&wrapped), "source").unwrap_or_default();
                    self.note(if target.is_some() { format!("a widget's value from {source} couldn't be read") } else { "a widget's condition couldn't be read".into() });
                    if key.starts_with(RAW_CONDITION) { out.insert((id, key), shown_condition(&wrapped)); }
                }
            }
        }
        out
    }

    pub fn builder_values(&mut self) -> Vec<(u64, String, String)> {
        let mut found = vec![];
        let roots = self.project.pages.iter().flat_map(|p| std::iter::once(&p.root).chain(p.slots()).map(|r| (Owner::Page(p.id), r)).collect::<Vec<_>>())
            .chain(self.project.components.iter().map(|c| (Owner::Component(c.id), &c.root)));
        for (owner, root) in roots {
            root.walk(&mut |n| for (param, value) in n.props.custom_args() {
                if value.starts_with("{{builder:") && value.contains("\"raw\":") { found.push((owner, n.id, param.clone(), value.clone())); }
            });
        }
        let mut out = vec![];
        for (owner, id, param, value) in found {
            let Some(mut spec) = value.strip_prefix("{{builder:").and_then(|v| v.strip_suffix("}}")).and_then(|j| serde_json::from_str::<Value>(j).ok()) else { continue };
            let raw = spec.as_object_mut().and_then(|o| o.remove("raw")).and_then(|r| r.as_object().cloned()).unwrap_or_default();
            self.at = format!("a value given to the component a Widget Builder of widget {id} builds");
            for (name, r) in raw {
                let ty = r.get("ty").and_then(|t| serde_json::from_value::<VarType>(t.clone()).ok());
                let Some(var) = r.get("var").cloned() else { continue };
                match self.bound(&serde_json::json!({ "variable": var }), owner, ty) {
                    Some(b) => { if let Some(args) = spec.get_mut("args").and_then(Value::as_object_mut) { args.insert(name, Value::String(crate::core::bindings::bound_value(&b))); } }
                    None => {
                        self.outcome.values_unread += 1;
                        self.note(format!("a value from {} given to a Widget Builder's component couldn't be read", text_of(&var, "source").unwrap_or_default()));
                    }
                }
            }
            out.push((id, param, format!("{{{{builder:{spec}}}}}")));
        }
        out
    }

    pub fn instance_class(&self, v: Option<&Value>) -> Option<String> {
        let v = v?;
        let mut stack = vec![v.clone()];
        while let Some(x) = stack.pop() {
            match x {
                Value::Object(o) => {
                    if let Some(n) = o.get("customInterfaceIdentifier").and_then(|i| text_of(i, "name")) { return Some(n); }
                    stack.extend(o.into_iter().map(|(_, y)| y));
                }
                Value::Array(a) => stack.extend(a),
                _ => {}
            }
        }
        None
    }

    pub fn note(&mut self, what: String) {
        let at = self.at.clone();
        self.outcome.notes.push(format!("{at}: {what}"));
    }

    pub fn generated_lists(&self) -> HashMap<String, (String, Option<Binding>)> {
        let mut out = HashMap::new();
        for (key, id) in self.keys.widgets {
            let Some(n) = crate::studio::find_node(self.project, *id) else { continue };
            let Some(d) = n.inspector.dynamic.as_ref().filter(|d| d.value.is_some() && crate::editor::property::inspector::dynamic_supported(n.kind) && crate::editor::property::inspector::dynamic_name_error(&d.variable).is_none() && !n.children.is_empty()) else { continue };
            out.insert(key.clone(), (d.variable.clone(), d.value.clone()));
        }
        out
    }

    pub fn parameter(&self, scope: Option<&str>, identifier: &Value) -> Option<String> {
        let key = text_of(identifier, "key");
        key.as_ref().and_then(|k| scope.and_then(|s| self.parameter_names.get(s)).and_then(|m| m.get(k)).cloned())
            .or_else(|| key.as_ref().and_then(|k| self.parameter_names.values().find_map(|m| m.get(k).cloned())))
            .or_else(|| text_of(identifier, "name"))
    }

    pub fn parameter_by_key(&self, scope: Option<&str>, key: &str) -> Option<String> {
        self.parameter(scope, &serde_json::json!({ "key": key }))
    }

    pub fn owner_key(&self, owner: Owner) -> Option<String> {
        let (map, id) = match owner { Owner::Page(id) => (self.keys.pages, id), Owner::Component(id) => (self.keys.components, id), Owner::Block => return None };
        map.iter().find(|(_, v)| **v == id).map(|(k, _)| k.clone())
    }

    pub fn named(&self, folder: &str, identifier: &Value) -> Option<String> {
        let own = |k: &str| (folder == "app-action-components").then(|| self.files.keys().find(|p| p.ends_with(&format!("/widget-class-action-components/id-{k}.yaml")))).flatten();
        text_of(identifier, "key").and_then(|k| yaml(self.files, &format!("{folder}/id-{k}.yaml")).or_else(|| own(&k).and_then(|p| yaml(self.files, p))))
            .and_then(|d| text_of(&d, "identifier.name").or_else(|| text_of(&d, "name")))
            .or_else(|| text_of(identifier, "name"))
    }

    pub fn triggers(&mut self) -> Vec<(Target, Vec<Action>)> {
        let paths: Vec<String> = self.files.keys().filter(|p| {
            (p.starts_with("page/") || p.starts_with("component/")) && p.ends_with(".yaml")
                && p.rsplit_once("/trigger_actions/").is_some_and(|(_, file)| file.starts_with("id-") && !file.contains('/'))
        }).cloned().collect();
        let mut out = vec![];
        for path in paths {
            let Some(chain) = yaml(self.files, &path) else { continue };
            let (before, _) = path.rsplit_once("/trigger_actions/").unwrap_or_default();
            let widget = before.rsplit_once("/id-").map(|(_, k)| k.to_string()).unwrap_or_default();
            let owner_key = path.split('/').nth(1).unwrap_or_default().trim_start_matches("id-").to_string();
            let owner = if path.starts_with("page/") { self.keys.pages.get(&owner_key).map(|id| Owner::Page(*id)) } else { self.keys.components.get(&owner_key).map(|id| Owner::Component(*id)) };
            self.at = format!("{} › {widget}", path.split("/node/").next().unwrap_or(&path));
            let folder = path.trim_end_matches(".yaml").to_string();
            let Some(owner) = owner else { self.left_out_chain(&chain, &folder, "its page or component isn't in the archive"); continue };
            let Some(slot) = slot(&chain) else {
                let trigger = text_of(&chain, "trigger.triggerType").unwrap_or_default();
                self.left_out_chain(&chain, &folder, &format!("trigger {trigger} isn't one this build has"));
                continue;
            };
            let mut inputs = vec![];
            let mut input_keys = vec![];
            let slot = match slot {
                Slot::Callback(key) => {
                    let file = yaml(self.files, &format!("{before}.yaml")).unwrap_or(Value::Null);
                    let widget = |path: &str| text_of(&file, &format!("{path}.key")).filter(|k| self.callback_inputs.contains_key(k))
                        .or_else(|| text_of(&file, &format!("{path}.name")).and_then(|n| self.widget_scopes.get(&n).cloned()));
                    let scope = text_of(&file, "componentClassKeyRef.key").or_else(|| widget("customWidgetIdentifier")).or_else(|| widget("parameterValues.customWidgetIdentifier"));
                    let scope = scope.or_else(|| text_of(&file, "customWidgetName").and_then(|n| self.widget_scopes.get(&n).cloned()))
                        .or_else(|| text_of(&file, "parameterValues.customWidgetName").and_then(|n| self.widget_scopes.get(&n).cloned()));
                    let key = if key.is_empty() { scope.as_ref().and_then(|s| self.action_parameters(s).into_iter().next()).unwrap_or_default() } else { key };
                    inputs = scope.as_ref().and_then(|s| self.callback_inputs.get(s)).and_then(|m| m.get(&key)).cloned()
                        .or_else(|| self.callback_inputs.values().find_map(|m| m.get(&key).cloned())).unwrap_or_default();
                    input_keys = scope.as_ref().and_then(|s| self.callback_keys.get(s)).and_then(|m| m.get(&key)).cloned()
                        .or_else(|| self.callback_keys.values().find_map(|m| m.get(&key).cloned())).filter(|k| k.len() == inputs.len()).unwrap_or_default();
                    Slot::Callback(self.parameter_by_key(scope.as_deref(), &key).or_else(|| text_of(&chain, "trigger.parameterIdentifier.name")).unwrap_or(key))
                }
                other => other,
            };
            self.trigger = match &slot {
                Slot::PageLoad => "On Page Load".into(),
                Slot::PageDispose => "On Dispose".into(),
                Slot::Flow(t) => t.label().to_string(),
                Slot::Callback(name) => format!("Callback ({name})"),
                Slot::Shortcut(keys) => format!("On Shortcut Press ({})", crate::action::shortcuts::describe(keys)),
            };
            let target = match (slot, owner) {
                (Slot::PageLoad, Owner::Page(id)) if widget == owner_key => Target::PageLoad(id),
                (Slot::PageDispose, Owner::Page(id)) if widget == owner_key => Target::PageDispose(id),
                (Slot::PageLoad, Owner::Component(id)) if widget == owner_key => Target::ComponentInit(id),
                (Slot::PageDispose, Owner::Component(id)) if widget == owner_key => Target::ComponentDispose(id),
                (slot @ Slot::Shortcut(_), Owner::Page(id)) if widget == owner_key => match self.project.page(id) {
                    Some(page) => Target::Widget(page.root.id, slot),
                    None => { self.left_out_chain(&chain, &folder, "its page isn't in the imported project"); continue }
                },
                (slot @ Slot::Shortcut(_), Owner::Component(id)) if widget == owner_key && !self.keys.widgets.get(&widget).is_some_and(|w| crate::studio::find_node(self.project, *w).is_some()) => match self.project.component(id) {
                    Some(c) => Target::Widget(c.root.id, slot),
                    None => { self.left_out_chain(&chain, &folder, "its component isn't in the imported project"); continue }
                },
                (slot @ (Slot::Flow(_) | Slot::Callback(_) | Slot::Shortcut(_)), _) => match self.keys.widgets.get(&widget).filter(|id| crate::studio::find_node(self.project, **id).is_some()) {
                    Some(id) => Target::Widget(*id, slot),
                    None => { self.left_out_chain(&chain, &folder, &format!("widget {widget} isn't in the imported tree")); continue }
                },
                _ => { self.left_out_chain(&chain, &folder, "a page trigger on a widget"); continue }
            };
            self.inputs = inputs;
            self.input_keys = input_keys;
            self.widget = self.keys.widgets.get(&widget).copied();
            self.widget_file = Some(format!("{before}.yaml"));
            let actions = self.chain(chain.get("rootAction"), Some(&folder), owner);
            self.inputs.clear();
            self.input_keys.clear();
            self.widget = None;
            if !actions.is_empty() { out.push((target, actions)); }
        }
        out
    }

    pub fn form_errors(&mut self) -> Vec<(u64, u64, Vec<Action>)> {
        let paths: Vec<String> = self.files.keys().filter(|p| {
            (p.starts_with("page/") || p.starts_with("component/")) && p.contains("/node/id-") && p.ends_with(".yaml") && !p.contains("/trigger_actions/")
        }).cloned().collect();
        let mut out = vec![];
        for path in paths {
            let key = path.rsplit_once("/id-").map(|(_, k)| k.trim_end_matches(".yaml").to_string()).unwrap_or_default();
            let Some(form) = self.keys.widgets.get(&key).copied().filter(|id| crate::studio::find_node(self.project, *id).is_some_and(|n| n.kind == Kind::Form)) else { continue };
            let Some(list) = yaml(self.files, &path).and_then(|w| at(&w, "props.form.validations").and_then(Value::as_array).cloned()) else { continue };
            let owner_key = path.split('/').nth(1).unwrap_or_default().trim_start_matches("id-").to_string();
            let owner = if path.starts_with("page/") { self.keys.pages.get(&owner_key).map(|id| Owner::Page(*id)) } else { self.keys.components.get(&owner_key).map(|id| Owner::Component(*id)) };
            let Some(owner) = owner else { continue };
            for v in &list {
                let Some((field_key, body)) = crate::editor::property::form_validation::error_action(v) else { continue };
                let Some(field) = self.keys.widgets.get(&field_key).copied() else { continue };
                self.trigger = "On Validation Error".into();
                self.at = format!("{} › {key}", path.split("/node/").next().unwrap_or(&path));
                self.widget = Some(field);
                self.widget_file = None;
                let read = self.action(body, owner);
                self.widget = None;
                match read {
                    Ok(actions) => {
                        let kind = actions.iter().find_map(|a| match a { Action::Do(c) => Some(c.kind.clone()), _ => None }).unwrap_or_default();
                        let trigger = self.trigger.clone();
                        self.outcome.read(&trigger, &kind);
                        if !actions.is_empty() { out.push((form, field, actions)); }
                    }
                    Err(why) => { self.outcome.skip(1, &why); self.note(why); }
                }
            }
        }
        out
    }

    pub fn left_out_chain(&mut self, chain: &Value, folder: &str, why: &str) {
        let n = self.count(chain.get("rootAction"), Some(folder));
        self.outcome.skip(n, why);
        self.note(format!("{n} action(s) left out: {why}"));
    }

    pub fn count(&self, step: Option<&Value>, folder: Option<&str>) -> usize {
        let mut n = 0;
        let mut step = step.cloned();
        while let Some(s) = step {
            if let Some(c) = s.get("conditionActions") {
                for t in c.get("trueActions").and_then(Value::as_array).cloned().unwrap_or_default() { n += self.count(t.get("trueAction"), folder); }
                n += self.count(c.get("falseAction"), folder);
            } else if let Some(l) = s.get("loopAction") {
                n += self.count(l.get("action"), folder);
            } else if let Some(p) = s.get("parallelActions") {
                for b in p.get("actions").and_then(Value::as_array).cloned().unwrap_or_default() { n += self.count(Some(&b), folder); }
            } else if s.get("action").is_some() {
                n += 1;
            }
            step = s.get("followUpAction").cloned();
        }
        n
    }

    pub fn chain(&mut self, step: Option<&Value>, folder: Option<&str>, owner: Owner) -> Vec<Action> {
        let mut out = vec![];
        let mut step = step.cloned();
        while let Some(s) = step {
            if let Some(c) = s.get("conditionActions") {
                out.extend(self.conditional(c, folder, owner));
            } else if let Some(l) = s.get("loopAction") {
                let body = self.chain(l.get("action"), folder, owner);
                if let Some(over) = l.get("loopOverList") {
                    out.extend(self.loop_over_list(over, body, owner));
                } else {
                    let condition = self.condition(l.get("condition"), owner);
                    out.push(Action::Loop { condition, body });
                }
            } else if let Some(p) = s.get("parallelActions") {
                let branches: Vec<Vec<Action>> = p.get("actions").and_then(Value::as_array).cloned().unwrap_or_default().iter().map(|b| self.chain(Some(b), folder, owner)).collect();
                if !branches.is_empty() { out.push(Action::Parallel { branches }); }
            } else if let Some(t) = s.get("terminate") {
                if flag(t, "returnValue.hasReturnValue") == Some(true) || t.pointer("/returnValue/value").is_some() {
                    let mut c = crate::action::new_call(crate::action::def("return_value").expect("return_value is in the catalogue"));
                    let value = self.value(t.pointer("/returnValue/value"), owner, None);
                    c.params.insert("value".into(), value);
                    let trigger = self.trigger.clone();
                    self.outcome.read(&trigger, "return_value");
                    out.push(Action::Do(c));
                } else {
                    out.push(Action::Terminate);
                }
            } else if let Some(a) = s.get("action") {
                let body = match (text_of(a, "key"), folder) {
                    (Some(k), Some(folder)) if a.as_object().is_some_and(|o| o.len() == 1) => yaml(self.files, &format!("{folder}/action/id-{k}.yaml"))
                        .or_else(|| Some(serde_json::json!({ "key": k }))),
                    _ => Some(a.clone()),
                };
                if body.as_ref().and_then(Value::as_object).is_some_and(|o| o.keys().all(|k| matches!(k.as_str(), "key" | "actionName" | "disableAction" | "nonBlocking" | "legacyHasBeenUpdated" | "trigger"))) {
                    self.note("an empty action (none chosen in the template): nothing to run".into());
                    step = s.get("followUpAction").cloned();
                    continue;
                }
                match body.as_ref().map(|b| self.action(b, owner)) {
                    Some(Ok(actions)) => {
                        let kind = actions.iter().find_map(|a| match a { Action::Do(c) => Some(c.kind.as_str()), _ => None }).unwrap_or_default();
                        let trigger = self.trigger.clone();
                        self.outcome.read(&trigger, kind);
                        out.extend(actions);
                    }
                    Some(Err(why)) => { self.outcome.skip(1, &why); self.note(why); }
                    None => { self.outcome.skip(1, "an action's file is missing"); self.note("an action's file is missing".into()); }
                }
            }
            step = s.get("followUpAction").cloned();
        }
        out
    }

    pub fn conditional(&mut self, c: &Value, folder: Option<&str>, owner: Owner) -> Option<Action> {
        let cases = c.get("trueActions").and_then(Value::as_array).cloned().unwrap_or_default();
        let mut branches = vec![];
        for case in &cases {
            let condition = self.condition(case.get("condition"), owner);
            let actions = self.chain(case.get("trueAction"), folder, owner);
            branches.push(ElseIf { condition, actions });
        }
        let otherwise = self.chain(c.get("falseAction"), folder, owner);
        if branches.is_empty() { return None; }
        let first = branches.remove(0);
        Some(Action::Conditional { condition: first.condition, then: first.actions, else_ifs: branches, otherwise })
    }

    pub fn loop_over_list(&mut self, over: &Value, body: Vec<Action>, owner: Owner) -> Vec<Action> {
        let key = text_of(over, "key").unwrap_or_default();
        let index = format!("loopIndex{}", crate::export::codegen::pascal(&key));
        let mut args = BTreeMap::new();
        let list = over.get("list").and_then(|l| self.dart(l, owner, &mut args, &mut vec![])).unwrap_or_else(|| "const []".into());
        let condition = self.expression(format!("{index} < (({list}) as List? ?? const []).length"), args, Some(VarType::Boolean));
        let mut start = crate::action::new_call(crate::action::def("loop_counter").expect("loop_counter is in the catalogue"));
        start.params.insert("name".into(), index.clone());
        start.params.insert("value".into(), "0".into());
        let mut next = crate::action::new_call(crate::action::def("loop_counter").expect("loop_counter is in the catalogue"));
        next.params.insert("name".into(), index.clone());
        next.params.insert("value".into(), format!("{index} + 1"));
        next.params.insert("assign".into(), "true".into());
        let mut body = body;
        body.push(Action::Do(next));
        vec![Action::Do(start), Action::Loop { condition: Condition { left: condition, op: CondOp::IsTrue, ..Default::default() }, body }]
    }

    pub fn condition(&mut self, v: Option<&Value>, owner: Owner) -> Condition {
        let Some(v) = v else { return Condition::default() };
        if v.get("confirmationDialogResponse").is_some() {
            return Condition { left: "confirmDialogResponse".into(), op: CondOp::IsTrue, ..Default::default() };
        }
        if v.get("revenueCatEntitlementResponse").is_some() {
            let mut b = Binding::new(Source::RevenueCat, "Has Active Subscription");
            b.ty = Some(VarType::Boolean);
            return Condition { left: bound_value(&b), op: CondOp::IsTrue, ..Default::default() };
        }
        if let Some(c) = self.native_condition(v, owner) { return c; }
        let left = match self.bound(v, owner, Some(VarType::Boolean)) {
            Some(b) => bound_value(&b),
            None => { self.outcome.values_unread += 1; self.note("a condition couldn't be read: it is never true".into()); "false".into() }
        };
        Condition { left, op: CondOp::IsTrue, ..Default::default() }
    }

    pub fn native_condition(&mut self, v: &Value, owner: Owner) -> Option<Condition> {
        let var = v.get("variable").unwrap_or(v);
        let Some(call) = var.get("functionCall").filter(|_| text_of(var, "source").as_deref() == Some("FUNCTION_CALL")) else {
            let left = self.leaf(var, owner)?;
            return Some(Condition { left, op: CondOp::IsTrue, ..Default::default() });
        };
        let values = call.get("values").and_then(Value::as_array).cloned().unwrap_or_default();
        if let Some(op) = text_of(call, "combineConditions.operator") {
            let mut parts = values.iter().map(|x| self.native_condition(x, owner)).collect::<Option<Vec<_>>>()?;
            if parts.is_empty() || parts.iter().any(|p| !p.extra.is_empty()) { return None; }
            let mut first = parts.remove(0);
            first.extra = parts;
            first.any = op == "OR_OP" || op == "OR";
            return Some(first);
        }
        let op = match text_of(call, "condition.relation")?.as_str() {
            "EQUAL_TO" => CondOp::Equal, "NOT_EQUAL_TO" => CondOp::NotEqual, "GREATER_THAN" => CondOp::Greater, "LESS_THAN" => CondOp::Less,
            "GREATER_THAN_OR_EQUAL_TO" => CondOp::GreaterOrEqual, "LESS_THAN_OR_EQUAL_TO" => CondOp::LessOrEqual,
            "EXISTS_AND_NON_EMPTY" => CondOp::IsSet, "DOES_NOT_EXIST_OR_IS_EMPTY" => CondOp::IsEmpty, _ => return None,
        };
        let left = self.leaf(values.first()?.get("variable")?, owner)?;
        let right = if op.unary() { String::new() } else { text_of(values.get(1)?, "inputValue.serializedValue")? };
        Some(Condition { left, op, right, ..Default::default() })
    }

    pub fn leaf(&mut self, var: &Value, owner: Owner) -> Option<String> {
        if var.get("operations").is_some_and(|o| o.as_array().is_some_and(|a| !a.is_empty())) { return None; }
        if text_of(var, "source").as_deref() == Some("ACTION_OUTPUTS") {
            let name = self.output_name(var)?;
            if self.project.app_state.iter().chain(&self.project.constants).any(|v| v.name == name) { return None; }
            return Some(ident(&name));
        }
        let b = self.source(var, owner)?;
        Some(bound_value(&b))
    }

    pub fn action(&mut self, body: &Value, owner: Owner) -> Result<Vec<Action>, String> {
        let kind = body.as_object().and_then(|o| o.keys().find(|k| !matches!(k.as_str(), "key" | "outputVariableName" | "disableAction" | "nonBlocking" | "actionName" | "shouldSetState" | "trigger" | "legacyHasBeenUpdated" | "legacyNonBlocking")).cloned())
            .ok_or("an action without a kind")?;
        let v = &body[kind.as_str()];
        let output = text_of(body, "outputVariableName").unwrap_or_default();
        let call = |id: &str| crate::action::def(id).map(crate::action::new_call).ok_or_else(|| format!("{id} isn't in the catalogue"));
        let mut c = match kind.as_str() {
            "navigate" => self.navigate(v, owner)?,
            "localStateUpdate" => return self.state_update(v, owner, body),
            "customAction" => {
                let mut c = call("custom_action")?;
                let name = self.named("custom-actions", v.get("customActionIdentifier").unwrap_or(&Value::Null)).ok_or("a custom action without a name")?;
                c.params.insert("name".into(), name.clone());
                let scope = text_of(v, "customActionIdentifier.key");
                for (key, arg) in v.pointer("/argumentValues/arguments").and_then(Value::as_object).cloned().unwrap_or_default() {
                    let param = self.parameter_by_key(scope.as_deref(), &key).unwrap_or(key.clone());
                    let value = if let Some(chain) = arg.get("action") {
                        let inputs = scope.as_ref().and_then(|s| self.callback_inputs.get(s)).and_then(|m| m.get(&key)).cloned().unwrap_or_default();
                        let block = self.callback_block(&name, &param, chain, inputs, owner);
                        format!("{{{{block:{block}}}}}")
                    } else { self.value(arg.get("value"), owner, None) };
                    c.params.insert(format!("arg:{param}"), value);
                }
                c.output = output.clone();
                c
            }
            "waitAction" => {
                let mut c = call("wait")?;
                c.params.insert("millis".into(), self.value(v.get("durationMillisValue"), owner, Some(VarType::Integer)));
                c
            }
            "executeActionComponent" => {
                let mut c = call("action_block")?;
                let name = self.named("app-action-components", v.get("actionComponentIdentifier").unwrap_or(&Value::Null)).ok_or("an action block without a name")?;
                c.params.insert("name".into(), name);
                let scope = text_of(v, "actionComponentIdentifier.key");
                for (key, arg) in v.pointer("/argumentValues/arguments").and_then(Value::as_object).cloned().unwrap_or_default() {
                    let param = self.parameter_by_key(scope.as_deref(), &key).unwrap_or(key.clone());
                    let value = self.value(arg.get("value"), owner, None);
                    c.params.insert(format!("arg:{param}"), value);
                }
                // "Update Page After" is the proto field `shouldSetState`:
                // true means the page rebuilds once the block has run, which is
                // also FlutterFlow's default (the field is absent in projects
                // saved before the toggle existed).
                c.params.insert("update_page_after".into(), flag(v, "shouldSetState").unwrap_or(true).to_string());
                c.output = output.clone();
                c
            }
            "triggerAppEventAction" => {
                let mut c = call("trigger_app_event")?;
                let event = self.named("app_event", v.get("appEventIdentifier").unwrap_or(&Value::Null)).ok_or("an app event without a name")?;
                c.params.insert("event".into(), event);
                let wait = text_of(v, "waitForCompletion.inputValue.serializedValue").or_else(|| text_of(v, "waitForCompletion.inputValue"));
                c.params.insert("wait".into(), (wait.as_deref() == Some("true")).to_string());
                if let Some(data) = v.get("eventData").or_else(|| v.get("data")) { c.params.insert("data".into(), self.value(Some(data), owner, None)); }
                if let Some(debug) = text_of(v, "debugId.inputValue.serializedValue").or_else(|| text_of(v, "debugId.inputValue")) { c.params.insert("debug".into(), debug); }
                c
            }
            "addLocalAppEventHandlerAction" => {
                let mut c = call("add_local_app_event_handler")?;
                let event = self.named("app_event", v.get("appEventIdentifier").unwrap_or(&Value::Null)).ok_or("a local app event without a name")?;
                c.params.insert("event".into(), event);
                let block = self.named("app-action-components", v.get("onLocalEventHandlerActionComponentIdentifier").unwrap_or(&Value::Null));
                if let Some(block) = block { c.params.insert("block".into(), block); }
                c
            }
            "cancelLocalAppEventHandlerAction" => {
                let mut c = call("cancel_local_app_event_handler")?;
                let event = self.named("app_event", v.get("appEventIdentifier").unwrap_or(&Value::Null)).ok_or("a local app event without a name")?;
                c.params.insert("event".into(), event);
                c
            }
            "alertDialog" => {
                if let Some(d) = v.get("confirmDialog") {
                    let mut c = call("confirm_dialog")?;
                    for (key, field) in [("title", "title"), ("message", "message"), ("cancel", "dismissText"), ("confirm", "confirmText")] {
                        c.params.insert(key.into(), self.text(d.get(field), owner));
                    }
                    c.output = if output.is_empty() { "confirmDialogResponse".into() } else { output.clone() };
                    c
                } else if let Some(d) = v.get("customDialog") {
                    let mut c = call("custom_dialog")?;
                    let component = text_of(d, "componentClassNodeKeyRef.key").or_else(|| text_of(d, "passedParameters.widgetClassNodeKeyRef.key"))
                        .and_then(|k| self.keys.components.get(&k)).copied();
                    let component = match component { Some(id) => id.to_string(), None if flag(body, "disableAction") == Some(true) => { self.note("a disabled dialog whose component was deleted: kept, disabled".into()); String::new() } None => return Err("its component isn't in the archive".into()) };
                    c.params.insert("component".into(), component);
                    if let Some(x) = flag(d, "barrierDismissible").or_else(|| flag(d, "isDismissible")) { c.params.insert("dismissible".into(), x.to_string()); }
                    self.passed(&mut c, d, owner);
                    c.output = output.clone();
                    c
                } else if let Some(d) = v.get("dismissDialog") {
                    let mut c = call("dismiss_dialog")?;
                    if flag(d, "hasResult") == Some(true) { c.params.insert("result".into(), self.value(d.get("resultValue"), owner, None)); }
                    c
                } else {
                    let d = v.get("informationalDialog").or_else(|| v.get("informDialog")).ok_or("an alert dialog of another kind")?;
                    let mut c = call("informational_dialog")?;
                    for (key, field) in [("title", "title"), ("message", "message"), ("button", "dismissText")] {
                        let text = self.text(d.get(field), owner);
                        c.params.insert(key.into(), if key == "button" && text.is_empty() { "Ok".into() } else { text });
                    }
                    // Older projects keep Non-Blocking inside the dialog itself.
                    if flag(d, "nonBlocking").or_else(|| flag(d, "legacyNonBlocking")) == Some(true) {
                        c.params.insert("non_blocking".into(), "true".into());
                    }
                    c
                }
            }
            "firebaseAnalyticsAction" => {
                let mut c = call("firebase_analytics")?;
                c.params.insert("event".into(), self.value(v.get("eventName"), owner, None));
                for p in v.get("eventParameters").and_then(Value::as_array).cloned().unwrap_or_default() {
                    let key = self.value(p.get("paramKey"), owner, None);
                    let value = self.value(p.get("paramValue"), owner, None);
                    if !key.is_empty() { c.params.insert(format!("param:{key}"), value); }
                }
                c
            }
            "setAppLanguage" => {
                let mut c = call("set_app_language")?;
                let language = match text_of(v, "language.language") { Some(l) => l, None if v.get("variable").is_some() => self.value(Some(v), owner, Some(VarType::String)), None => return Err("Set App Language without a language".into()) };
                c.params.insert("language".into(), language);
                c
            }
            "pageView" | "carousel" => {
                let mut c = call(if kind == "pageView" { "page_view" } else { "carousel" })?;
                let widget = text_of(v, "pageViewNodeKeyRef.key").or_else(|| text_of(v, "carouselNodeKeyRef.key")).and_then(|k| self.keys.widgets.get(&k)).ok_or("its page view isn't in the imported tree")?;
                c.params.insert("widget".into(), widget.to_string());
                let action = match text_of(v, "type").as_deref() { Some("PREVIOUS") => "Previous", Some("JUMP_TO") | Some("JUMP") => "Jump To", _ => "Next" };
                c.params.insert("action".into(), action.into());
                if v.get("jumpToIndex").is_some() { c.params.insert("index".into(), self.value(v.get("jumpToIndex"), owner, Some(VarType::Integer))); }
                c
            }
            "playSound" => {
                let mut c = call("play_sound")?;
                let source = v.get("network").or_else(|| v.get("asset")).or_else(|| v.get("audio"));
                c.params.insert("audio".into(), self.value(source, owner, Some(VarType::AudioPath)));
                if let Some(volume) = text_of(v, "volume") { c.params.insert("volume".into(), volume); }
                c.params.insert("name".into(), text_of(v, "name").unwrap_or_default());
                c.params.insert("await".into(), (flag(v, "awaitPlayback") == Some(true)).to_string());
                c
            }
            "stopSound" => {
                let mut c = call("stop_sound")?;
                c.params.insert("name".into(), text_of(v, "playSoundName").unwrap_or_default());
                c
            }
            "downloadFile" => {
                let mut c = call("download_file")?;
                let file = v.get("file").filter(|f| f.get("source").is_some()).map(|f| serde_json::json!({ "variable": f }));
                let url = v.get("url").cloned().or(file);
                c.params.insert("url".into(), self.value(url.as_ref(), owner, Some(VarType::String)));
                c.params.insert("filename".into(), self.value(v.get("filename"), owner, Some(VarType::String)));
                c
            }
            "database" if v.get("apiCall").is_none() => return self.database(v, owner, body, &output),
            "database" => {
                let api = v.get("apiCall").ok_or("a database action other than an API call")?;
                let mut c = call("api_call")?;
                let name = text_of(api, "endpointIdentifier.key").and_then(|k| self.endpoint_name(&k)).or_else(|| text_of(api, "endpointIdentifier.name")).ok_or("an API call without its endpoint")?;
                if !self.project.api_calls.iter().any(|a| a.name == name) { return Err(format!("API call {name} isn't in the project")); }
                c.params.insert("call".into(), name);
                for var in api.get("variables").and_then(Value::as_array).cloned().unwrap_or_default() {
                    let scope = text_of(api, "endpointIdentifier.key");
                    let Some(param) = var.get("variableIdentifier").and_then(|i| self.parameter(scope.as_deref(), i)) else { continue };
                    let value = self.value(Some(&var), owner, None);
                    c.params.insert(format!("arg:{param}"), value);
                }
                c.output = if output.is_empty() { "apiResult".into() } else { output.clone() };
                c
            }
            "auth" => match text_of(v, "type").as_deref() {
                Some(kind @ ("LOGIN" | "UPDATE_AUTH_USER")) if v.get("customAuthFields").is_some() => {
                    let mut c = call(if kind == "LOGIN" { "custom_auth_login" } else { "custom_auth_update" })?;
                    for (key, field) in [("token", "authToken"), ("refresh_token", "refreshToken"), ("expiry", "tokenExpiryTimestamp"), ("user_id", "userUid"), ("user_data", "userData")] {
                        if let Some(value) = v.pointer(&format!("/customAuthFields/{field}")) {
                            let value = self.value(Some(&serde_json::json!({ "variable": value })), owner, None);
                            c.params.insert(key.into(), value);
                        }
                    }
                    if kind == "LOGIN" { c.params.insert("then".into(), String::new()); }
                    c
                }
                Some("LOGOUT") => {
                    let mut c = call("logout")?;
                    c.params.insert("then".into(), self.auth_page(v, "signInPageNodeKeyRef"));
                    c
                }
                Some(kind) => self.auth(kind, v, owner)?,
                None => return Err("an authentication action without its kind".into()),
            },
            "bottomSheet" if flag(v, "isDismiss") == Some(true) && text_of(v, "componentClassNodeKeyRef.key").is_none() => {
                let mut c = call("dismiss_dialog")?;
                if flag(v, "hasResult") == Some(true) { c.params.insert("result".into(), self.value(v.get("resultValue"), owner, None)); }
                c
            }
            "bottomSheet" => {
                let mut c = call("bottom_sheet")?;
                let component = text_of(v, "componentClassNodeKeyRef.key").or_else(|| text_of(v, "passedParameters.widgetClassNodeKeyRef.key"))
                    .and_then(|k| self.keys.components.get(&k)).copied();
                let component = match component { Some(id) => id.to_string(), None if flag(body, "disableAction") == Some(true) => { self.note("a disabled bottom sheet whose component was deleted: kept, disabled".into()); String::new() } None => return Err("its component isn't in the archive".into()) };
                c.params.insert("component".into(), component);
                if let Some(d) = flag(v, "isDismissible") { c.params.insert("dismissible".into(), d.to_string()); }
                if let Some(h) = text_of(v, "dimensions.height.pixelsValue.inputValue") { c.params.insert("height".into(), h); }
                c.output = output.clone();
                for (key, field) in [("background", "backgroundColor"), ("barrier", "barrierColor")] {
                    if v.get(field).is_some_and(|x| x.as_object().is_some_and(|o| !o.is_empty())) { c.params.insert(key.into(), self.value(v.get(field), owner, Some(VarType::Color))); }
                }
                self.passed(&mut c, v, owner);
                c
            }
            "setDarkModeSetting" => {
                let mut c = call("set_dark_mode")?;
                let mode = match text_of(v, "setting").as_deref() { Some("LIGHT") => "Light", Some("DARK") => "Dark", Some("TOGGLE") => "Toggle", _ => "System" };
                c.params.insert("mode".into(), mode.into());
                c
            }
            "refreshDatabaseRequest" => {
                let mut c = call("refresh_database_request")?;
                let widget = text_of(v, "databaseRequestNodeKeyRef.key").and_then(|k| self.keys.widgets.get(&k)).ok_or("the widget of its request isn't in the imported tree")?;
                c.params.insert("widget".into(), widget.to_string());
                c
            }
            "rebuild" => {
                let mut c = call("rebuild")?;
                let scope = match text_of(v, "updateType").as_deref() { Some("APPLICATION") => "All Pages", Some("COMPONENT") => "Containing Component", _ => "Current Page" };
                c.params.insert("scope".into(), scope.into());
                c
            }
            "snackBar" => {
                let mut c = call("show_snack_bar")?;
                c.params.insert("message".into(), self.text(v.get("textMessage").or_else(|| v.get("message")), owner));
                if let Some(ms) = text_of(v, "durationMillis") { c.params.insert("duration".into(), ms); }
                c
            }
            "launchUrl" | "launchURL" => {
                let mut c = call("launch_url")?;
                let url = if v.get("url").is_some() { v.get("url") } else { Some(v) };
                c.params.insert("url".into(), self.value(url, owner, Some(VarType::String)));
                c
            }
            other => return match self.more(other, v, body, owner, &output) {
                Some(result) => result,
                None => Err(format!("{other} isn't an action this build has")),
            },
        };
        if flag(body, "disableAction") == Some(true) { c.disabled = true; }
        // Non-Blocking lives on the action wrapper (`nonBlocking`, field 80) in
        // FlutterFlow, not inside the action: custom actions, action blocks and
        // informational dialogs all carry the same toggle. Old projects name it
        // `legacyNonBlocking`, sometimes inside the action's own value (dialogs,
        // animations), so both places are read.
        let non_blocking = (flag(body, "nonBlocking")
            .or_else(|| flag(body, "legacyNonBlocking"))
            .or_else(|| flag(v, "nonBlocking"))
            .or_else(|| flag(v, "legacyNonBlocking"))) == Some(true);
        if non_blocking && matches!(c.kind.as_str(), "custom_action" | "action_block" | "informational_dialog") {
            c.params.insert("non_blocking".into(), "true".into());
        }
        Ok(vec![Action::Do(c)])
    }

    pub fn navigate(&mut self, v: &Value, owner: Owner) -> Result<ActionCall, String> {
        let call = |id: &str| crate::action::def(id).map(crate::action::new_call).ok_or_else(|| format!("{id} isn't in the catalogue"));
        if flag(v, "isNavigateBack") == Some(true) { return call("navigate_back"); }
        if flag(v, "closeDialog") == Some(true) && text_of(v, "pageNodeKeyRef.key").is_none() { return call("dismiss_dialog"); }
        let mut c = call("navigate_to")?;
        match (text_of(v, "pageNodeKeyRef.key").and_then(|k| self.keys.pages.get(&k)), text_of(v, "pageNodeKeyRef.dependencyProjectId")) {
            (Some(page), _) => { c.params.insert("page".into(), page.to_string()); }
            (None, Some(library)) => {
                let page = text_of(v, "pageNodeKeyRef.key").unwrap_or_default();
                c.params.insert("page".into(), String::new());
                c.params.insert("library_page".into(), format!("{library}/{page}"));
                c.disabled = true;
                self.note(format!("Navigate To page {page} of the FlutterFlow library {library}, which isn't available outside FlutterFlow: kept, disabled, without a page"));
            }
            (None, None) => {
                let page = text_of(v, "pageNodeKeyRef.key").unwrap_or_default();
                c.params.insert("page".into(), String::new());
                c.disabled = true;
                self.note(format!("Navigate To page {page}, which the template doesn't hold: kept, disabled, without a page"));
            }
        }
        c.params.insert("allow_back".into(), (flag(v, "allowBack") != Some(false)).to_string());
        c.params.insert("replace".into(), (flag(v, "replaceRoute") == Some(true)).to_string());
        let (transition, ms) = match text_of(v, "transition.transitionType").as_deref() {
            None => ("None", 300),
            Some("INSTANT") => ("Fade", 0),
            Some("SLIDE_LEFT") => ("Right to Left", 300),
            Some("SLIDE_RIGHT") => ("Left to Right", 300),
            Some("SLIDE_UP") => ("Bottom to Top", 300),
            Some("SLIDE_DOWN") => ("Top to Bottom", 300),
            Some("SCALE") => ("Scale", 300),
            Some("RIGHT_TO_LEFT") => ("Right to Left", 300),
            Some("LEFT_TO_RIGHT") => ("Left to Right", 300),
            Some("TOP_TO_BOTTOM") => ("Top to Bottom", 300),
            Some("BOTTOM_TO_TOP") => ("Bottom to Top", 300),
            Some(_) => ("Fade", 300),
        };
        let ms = text_of(v, "transition.durationMillis").or_else(|| text_of(v, "transition.duration")).and_then(|d| d.parse::<f64>().ok()).map(|d| d as i64).unwrap_or(ms);
        c.params.insert("transition".into(), transition.into());
        c.params.insert("duration".into(), ms.to_string());
        self.passed(&mut c, v, owner);
        Ok(c)
    }

    pub fn passed(&mut self, c: &mut ActionCall, v: &Value, owner: Owner) {
        let scope = text_of(v, "passedParameters.widgetClassNodeKeyRef.key").or_else(|| text_of(v, "pageNodeKeyRef.key")).or_else(|| text_of(v, "componentClassNodeKeyRef.key"));
        for (key, pass) in v.pointer("/passedParameters/parameterPasses").and_then(Value::as_object).cloned().unwrap_or_default() {
            let name = pass.get("paramIdentifier").and_then(|i| self.parameter(scope.as_deref(), i)).or_else(|| self.parameter_by_key(scope.as_deref(), &key)).unwrap_or(key);
            let value = self.value(Some(&pass), owner, None);
            c.params.insert(format!("arg:{name}"), value);
        }
    }

    pub fn state_update(&mut self, v: &Value, owner: Owner, body: &Value) -> Result<Vec<Action>, String> {
        let app_field = |u: &Value| self.keys.state.get(&text_of(u, "fieldIdentifier.key").unwrap_or_default()).cloned().or_else(|| text_of(u, "fieldIdentifier.name"))
            .is_some_and(|n| self.project.app_state.iter().any(|x| x.name == n));
        let _ = app_field;
        let legacy = v.get("localStateField").filter(|f| f.is_object() && v.get("updates").is_none()).map(|field| {
            let mut u = v.as_object().cloned().unwrap_or_default();
            u.remove("localStateField");
            u.insert("fieldIdentifier".into(), field.clone());
            Value::Object(u)
        });
        let own = legacy.as_ref().and_then(|u| text_of(u, "fieldIdentifier.name")).filter(|n| !self.project.app_state.iter().any(|x| x.name == *n))
            .is_some_and(|n| match owner {
                Owner::Page(id) => self.project.pages.iter().find(|p| p.id == id).is_some_and(|p| p.state.iter().any(|x| x.name == n)),
                Owner::Component(id) => self.project.components.iter().find(|c| c.id == id).is_some_and(|c| c.root.inspector.component_state.iter().any(|x| x.name == n)),
                Owner::Block => false,
            });
        let kind = match (text_of(v, "stateVariableType").as_deref(), owner) {
            (None, Owner::Component(_)) if own => "update_component_state",
            (None, Owner::Page(_)) if own => "update_page_state",
            (Some("APP_STATE") | None, _) => "update_app_state",
            (_, Owner::Component(_)) => "update_component_state",
            _ => "update_page_state",
        };
        let updates = match legacy { Some(u) => vec![u], None => v.get("updates").and_then(Value::as_array).cloned().unwrap_or_default() };
        if updates.is_empty() {
            let mut c = crate::action::new_call(crate::action::def("rebuild").ok_or("no rebuild in the catalogue")?);
            let scope = match (text_of(v, "updateType").as_deref(), kind) { (Some("APPLICATION"), _) | (_, "update_app_state") => "All Pages", (_, "update_component_state") => "Containing Component", _ => "Current Page" };
            c.params.insert("scope".into(), scope.into());
            return Ok(vec![Action::Do(c)]);
        }
        let mut fields: Vec<BTreeMap<String, String>> = vec![];
        for u in &updates {
            let key = text_of(u, "fieldIdentifier.key").unwrap_or_default();
            let name = self.keys.state.get(&key).cloned().or_else(|| text_of(u, "fieldIdentifier.name")).or_else(|| self.state_names.get(&key).cloned()).ok_or("a state update without its field")?;
            let mut c = crate::action::new_call(crate::action::def(kind).ok_or("no state update in the catalogue")?);
            c.params.insert("variable".into(), name);
            let (op, value, index) = if let Some(x) = u.get("setValue") { (StateOp::Set, Some(x), None) }
                else if u.get("clearValue").is_some() { (StateOp::Clear, None, None) }
                else if let Some(x) = u.get("increment") { (StateOp::Increment, Some(x), None) }
                else if let Some(x) = u.get("decrement") { (StateOp::Decrement, Some(x), None) }
                else if u.get("toggle").is_some() { (StateOp::Toggle, None, None) }
                else if let Some(x) = u.get("addToList") { (StateOp::AddToList, Some(x), None) }
                else if let Some(x) = u.get("removeFromList") { (StateOp::RemoveFromList, Some(x), None) }
                else if let Some(x) = u.get("removeFromIndex").or_else(|| u.get("removeAtIndex")) { (StateOp::RemoveAtIndex, None, Some(x.get("index").unwrap_or(x))) }
                else if let Some(x) = u.get("insertAtIndex") { (StateOp::InsertAtIndex, x.get("value"), x.get("index")) }
                else if let Some(x) = u.get("updateAtIndex").or_else(|| u.get("setAtIndex")) { (StateOp::SetAtIndex, x.get("value"), x.get("index")) }
                else if u.get("clearList").is_some() { (StateOp::ClearList, None, None) }
                else if let Some(x) = u.get("removeFromListAtIndex") { (StateOp::RemoveAtIndex, None, Some(x)) }
                else if let Some(x) = u.get("dataStructUpdate") {
                    let base = self.state_dart(u, v, owner);
                    let value = base.and_then(|(code, args)| self.struct_update(code, args, x, owner));
                    match value { Some(value) => { c.params.insert("op".into(), StateOp::Set.label().into()); c.params.insert("value".into(), value); fields.push(c.params.into_iter().filter(|(k, _)| matches!(k.as_str(), "variable" | "op" | "value" | "index")).collect()); continue; }
                        None => return Err("a data struct's update that couldn't be read".into()) }
                }
                else if let Some(x) = u.get("updateItemAtIndex") {
                    let index = self.value(x.get("index"), owner, Some(VarType::Integer));
                    let update = x.get("update").cloned().unwrap_or(Value::Null);
                    let value = if let Some(d) = update.get("dataStructUpdate") {
                        let mut args = BTreeMap::new();
                        let item = self.state_dart(u, v, owner).and_then(|(list, a)| {
                            args = a;
                            let i = self.dart(x.get("index")?, owner, &mut args, &mut vec![])?;
                            Some(format!("(({list}) as List)[(num.tryParse(({i}).toString()) ?? 0).toInt()]"))
                        });
                        item.and_then(|code| self.struct_update(code, args, d, owner))
                    } else {
                        Some(self.value(update.get("setValue").or(Some(&update)), owner, None))
                    };
                    let Some(value) = value else { return Err("an update of a list item that couldn't be read".into()) };
                    c.params.insert("op".into(), StateOp::SetAtIndex.label().into());
                    c.params.insert("value".into(), value);
                    c.params.insert("index".into(), index);
                    fields.push(c.params.into_iter().filter(|(k, _)| matches!(k.as_str(), "variable" | "op" | "value" | "index")).collect());
                    continue;
                }
                else { return Err(format!("a state update of another kind ({})", u.as_object().map(|o| o.keys().cloned().collect::<Vec<_>>().join(", ")).unwrap_or_default())) };
            c.params.insert("op".into(), op.label().into());
            if let Some(x) = value { c.params.insert("value".into(), self.value(Some(x), owner, None)); }
            if let Some(x) = index { c.params.insert("index".into(), self.value(Some(x), owner, Some(VarType::Integer))); }
            fields.push(c.params.into_iter().filter(|(k, _)| matches!(k.as_str(), "variable" | "op" | "value" | "index")).collect());
        }
        let mut c = crate::action::new_call(crate::action::def(kind).ok_or("no state update in the catalogue")?);
        let mut rest = fields.into_iter();
        c.params.extend(rest.next().ok_or("a state update without fields")?);
        let more: Vec<_> = rest.collect();
        if !more.is_empty() { c.params.insert("more".into(), serde_json::to_string(&more).unwrap_or_default()); }
        if flag(body, "disableAction") == Some(true) { c.disabled = true; }
        Ok(vec![Action::Do(c)])
    }

    pub fn state_dart(&mut self, u: &Value, update: &Value, owner: Owner) -> Option<(String, BTreeMap<String, Input>)> {
        let var = serde_json::json!({ "source": "LOCAL_STATE", "baseVariable": { "localState": { "fieldIdentifier": u.get("fieldIdentifier").cloned().unwrap_or(Value::Null),
            "stateVariableType": text_of(update, "stateVariableType").unwrap_or_else(|| "WIDGET_CLASS_STATE".into()) } } });
        let mut args = BTreeMap::new();
        let code = self.dart(&var, owner, &mut args, &mut vec![])?;
        Some((code, args))
    }

    pub fn struct_update(&mut self, base: String, mut args: BTreeMap<String, Input>, update: &Value, owner: Owner) -> Option<String> {
        let code = self.struct_code(base, &mut args, update, owner)?;
        Some(self.expression(code, args, None))
    }

    pub fn struct_code(&mut self, base: String, args: &mut BTreeMap<String, Input>, update: &Value, owner: Owner) -> Option<String> {
        let mut body = String::new();
        let depth = args.len();
        for f in update.get("fieldUpdates").and_then(Value::as_array).cloned().unwrap_or_default() {
            let key = text_of(&f, "fieldIdentifier.key").unwrap_or_default();
            let name = self.struct_fields.get(&key).cloned().or_else(|| text_of(&f, "fieldIdentifier.name"))?;
            let field = format!("s.{}", crate::export::codegen::camel(&name));
            let mut operand = |this: &mut Self, x: &Value| this.dart(x, owner, args, &mut vec![]);
            let empty = |x: &Value| x.as_object().is_some_and(|o| o.is_empty());
            let statement = if let Some(x) = f.get("setValue").filter(|x| empty(x)) { let _ = x; format!("{field} = null;") }
                else if let Some(x) = f.get("setValue") { format!("{field} = {};", operand(self, x)?) }
                else if f.get("clearValue").is_some() { format!("{field} = null;") }
                else if let Some(x) = f.get("increment") { format!("{field} = ({field} ?? 0) + {};", number(operand(self, x)?)) }
                else if let Some(x) = f.get("decrement") { format!("{field} = ({field} ?? 0) - {};", number(operand(self, x)?)) }
                else if f.get("toggle").is_some() { format!("{field} = !({field} ?? false);") }
                else if let Some(x) = f.get("addToList") { format!("{field} = [...({field} ?? const []), {}];", operand(self, x)?) }
                else if let Some(x) = f.get("removeFromList") { format!("{field} = List.of({field} ?? const [])..remove({});", operand(self, x)?) }
                else if let Some(x) = f.get("removeFromListAtIndex") { format!("{field} = List.of({field} ?? const [])..removeAt((num.tryParse(({}).toString()) ?? 0).toInt());", operand(self, x)?) }
                else if let Some(x) = f.get("insertAtIndex") {
                    let (i, v) = (operand(self, x.get("index")?)?, operand(self, x.get("value")?)?);
                    format!("{field} = List.of({field} ?? const [])..insert((num.tryParse(({i}).toString()) ?? 0).toInt(), {v});")
                }
                else if let Some(x) = f.get("updateItemAtIndex") {
                    let i = operand(self, x.get("index")?)?;
                    let (list, index) = (format!("l{depth}"), format!("i{depth}"));
                    let update = x.get("update")?;
                    let item = match update.get("dataStructUpdate") {
                        Some(d) => self.struct_code(format!("{list}[{index}]"), args, d, owner)?,
                        None => self.dart(update.get("setValue").unwrap_or(update), owner, args, &mut vec![])?,
                    };
                    format!("{{ final {list} = List.of({field} ?? const []); final {index} = (num.tryParse(({i}).toString()) ?? 0).toInt(); if ({index} >= 0 && {index} < {list}.length) {{ {list}[{index}] = {item}; }} {field} = {list}; }}")
                }
                else if f.get("clearList").is_some() { format!("{field} = [];") }
                else { return None };
            body.push_str(&statement);
            body.push(' ');
        }
        Some(format!("(() {{ final dynamic s = {base}; {body}return s; }})()"))
    }

    pub fn json_path(&self, key: &str) -> Option<String> {
        for (path, text) in self.files.iter().filter(|(p, _)| p.contains("api-") && p.ends_with(".yaml")) {
            if !text.contains(key) { continue }
            let Some(v) = yaml(self.files, path) else { continue };
            for d in v.get("jsonPathDefinitions").and_then(Value::as_array).cloned().unwrap_or_default() {
                if text_of(&d, "identifier.key").as_deref() == Some(key) { return text_of(&d, "jsonPath.jsonPath").or_else(|| text_of(&d, "jsonPath")); }
            }
        }
        None
    }

    pub fn json_path_named(&self, name: &str) -> Option<String> {
        for (path, text) in self.files.iter().filter(|(p, _)| p.contains("api-") && p.ends_with(".yaml")) {
            if !text.contains(name) { continue }
            let Some(v) = yaml(self.files, path) else { continue };
            for d in v.get("jsonPathDefinitions").and_then(Value::as_array).cloned().unwrap_or_default() {
                if text_of(&d, "identifier.name").as_deref() == Some(name) { return text_of(&d, "jsonPath.jsonPath").or_else(|| text_of(&d, "jsonPath")); }
            }
        }
        None
    }

    pub fn enum_def(&self, key: &str) -> Option<Value> {
        if key.is_empty() { return None; }
        yaml(self.files, &format!("enums/id-{key}.yaml"))
    }

    pub fn design_token(&self, var: &Value) -> Option<String> {
        let t = var.pointer("/baseVariable/designToken")?;
        let kind = text_of(t, "tokenType")?.to_lowercase();
        let (key, name) = (text_of(t, "token.key"), text_of(t, "token.name"));
        let theme = yaml(self.files, "theme.yaml")?;
        let list = theme.get(&format!("{}Tokens", crate::export::codegen::camel(&kind)))?.as_array()?.clone();
        let token = list.iter().find(|x| key.is_some() && text_of(x, "identifier.key") == key)
            .or_else(|| list.iter().find(|x| name.is_some() && text_of(x, "identifier.name") == name))?;
        match token.get("value")? {
            Value::Number(n) => Some(n.to_string()),
            Value::String(s) if s.trim().parse::<f64>().is_ok() => Some(s.trim().to_string()),
            _ => None,
        }
    }

    pub fn endpoint_name(&self, key: &str) -> Option<String> {
        let suffix = format!("/id-{key}.yaml");
        let path = self.files.keys().find(|p| p.ends_with(&suffix) && (p.contains("/api-group-endpoint/") || p.starts_with("api-endpoint/")))?;
        text_of(&yaml(self.files, path)?, "identifier.name")
    }

    pub fn callback_block(&mut self, action: &str, param: &str, chain: &Value, inputs: Vec<String>, owner: Owner) -> String {
        let base = format!("{}{}", ident(action), crate::export::codegen::pascal(param));
        let mut name = base.clone();
        let mut i = 2;
        while self.blocks.iter().any(|b| b.name == name) || self.project.action_blocks.iter().any(|b| b.name == name) { name = format!("{base}{i}"); i += 1; }
        let saved = std::mem::replace(&mut self.inputs, inputs.clone());
        let saved_keys = std::mem::take(&mut self.input_keys);
        let actions = self.chain(chain.get("rootAction"), None, owner);
        self.inputs = saved;
        self.input_keys = saved_keys;
        let params = inputs.iter().map(|i| Variable::new(i, VarType::Json, "")).collect();
        let page = match owner { Owner::Page(id) | Owner::Component(id) => Some(id), Owner::Block => None };
        let description = if action == "periodic" { format!("The actions of the periodic action {param}.") } else { format!("The callback {param} given to the custom action {action}.") };
        self.blocks.push(ActionBlock { id: new_id(), name: name.clone(), description, params, actions, page, callback: true });
        name
    }

    pub fn action_blocks(&mut self) -> Vec<ActionBlock> {
        let paths: Vec<String> = self.files.keys().filter(|k| k.ends_with(".yaml") && ((k.starts_with("app-action-components/id-") && k.matches('/').count() == 1)
            || k.contains("/widget-class-action-components/id-"))).cloned().collect();
        let mut out = vec![];
        for path in paths {
            let Some(v) = yaml(self.files, &path) else { continue };
            let Some(name) = text_of(&v, "identifier.name") else { continue };
            let owner_key = path.split('/').nth(1).unwrap_or_default().trim_start_matches("id-").to_string();
            let (owner, page) = if path.starts_with("app-action-components/") { (Owner::Block, None) }
                else if let Some(id) = self.keys.components.get(&owner_key) { (Owner::Component(*id), Some(*id)) }
                else if let Some(id) = self.keys.pages.get(&owner_key) { (Owner::Page(*id), Some(*id)) }
                else { (Owner::Block, None) };
            self.at = format!("action block {name}");
            let params: Vec<Variable> = v.get("parameters").and_then(Value::as_array).cloned().unwrap_or_default().iter().filter_map(|p| {
                if let (Some(k), Some(n)) = (text_of(p, "identifier.key"), text_of(p, "identifier.name")) { self.block_params.insert(k, n); }
                let mut var = Variable::new(&text_of(p, "identifier.name")?, crate::import::flutterflow::var_type(&text_of(p, "dataType.scalarType").unwrap_or_default()), "");
                var.is_list = p.pointer("/dataType/listType").is_some();
                Some(var)
            }).collect();
            self.inputs = params_names(&params);
            self.input_keys.clear();
            self.trigger = "Action block".into();
            let actions = self.chain(v.pointer("/actions/rootAction"), None, owner);
            self.inputs.clear();
            out.push(ActionBlock { id: new_id(), name, description: text_of(&v, "description").unwrap_or_default(), params, actions, page, callback: false });
        }
        out
    }

    pub fn value(&mut self, v: Option<&Value>, owner: Owner, ty: Option<VarType>) -> String {
        let Some(v) = v else { return String::new() };
        if let Some(input) = v.get("inputValue") { return literal(input); }
        let var = v.get("variable").unwrap_or(v);
        if let Some(Value::Array(parts)) = var.pointer("/functionCall/values").filter(|_| var.pointer("/functionCall/stringInterpolation").is_some()) {
            if let Some(texts) = parts.iter().map(|p| p.get("inputValue").map(literal)).collect::<Option<Vec<_>>>() { return texts.concat(); }
        }
        if v.get("variable").is_none() && v.get("source").is_none() {
            return match v { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), Value::Bool(b) => b.to_string(), _ => String::new() };
        }
        if let Some((_, typed)) = builtin_constant(var).filter(|_| var.get("operations").is_none_or(|o| o.as_array().is_some_and(|a| a.is_empty()))) { return typed.to_string(); }
        match self.bound(v, owner, ty) {
            Some(b) => bound_value(&b),
            None => {
                self.outcome.values_unread += 1;
                let source = v.get("variable").and_then(|x| text_of(x, "source")).unwrap_or_default();
                self.note(format!("a value from {source} couldn't be read"));
                String::new()
            }
        }
    }

    pub fn text(&mut self, v: Option<&Value>, owner: Owner) -> String {
        let Some(v) = v else { return String::new() };
        if let Some(t) = text_of(v, "textValue.inputValue").or_else(|| text_of(v, "translatableText.textValue.inputValue")) { return t; }
        if let Some(var) = at(v, "textValue.variable") { return self.value(Some(&serde_json::json!({ "variable": var })), owner, Some(VarType::String)); }
        self.value(Some(v), owner, Some(VarType::String))
    }

    pub fn bound(&mut self, v: &Value, owner: Owner, ty: Option<VarType>) -> Option<Binding> {
        let var = v.get("variable").unwrap_or(v);
        let plain = var.get("operations").is_none_or(|o| o.as_array().is_some_and(|a| a.is_empty()));
        if plain {
            if let Some(mut b) = self.source(var, owner) {
                if b.ty.is_none() { b.ty = ty; }
                return Some(b);
            }
        }
        let mut args = BTreeMap::new();
        let code = self.dart(var, owner, &mut args, &mut vec![])?;
        args.insert("expression".into(), Input::literal(VarType::String, code));
        let mut b = Binding::new(Source::CustomExpression, crate::editor::data::variable_sources::DART);
        b.args = args;
        b.ty = ty.or(Some(VarType::Json));
        Some(b)
    }

    pub fn child_state(&self, var: &Value, owner: Owner) -> Option<Binding> {
        if text_of(var, "baseVariable.localState.stateVariableType").as_deref() != Some("WIDGET_CLASS_STATE") { return None; }
        let field_key = text_of(var, "baseVariable.localState.fieldIdentifier.key").unwrap_or_default();
        let named = text_of(var, "baseVariable.localState.fieldIdentifier.name");
        let path = var.pointer("/componentNodePath/keyPath").and_then(Value::as_array).and_then(|a| a.last()).and_then(|k| text_of(k, "key"));
        let own = named.as_deref().is_some_and(|n| self.declared_state(owner, n));
        let component_key = path.clone()
            .or_else(|| text_of(var, "nodeKeyRef.key").filter(|k| self.keys.components.contains_key(k)))
            .or_else(|| if own || field_key.is_empty() { None } else { declaring_component(self.files, &field_key) })?;
        let code = match self.keys.components.get(&component_key).copied() {
            Some(component) => {
                if owner == Owner::Component(component) || (own && path.is_none()) { return None; }
                let name = self.keys.state.get(&field_key).cloned().filter(|n| self.project.component(component).is_some_and(|c| c.root.inspector.component_state.iter().any(|v| v.name == *n)))
                    .or(named)?;
                crate::editor::data::variable_sources::component_state_dart(component, &name)
            }
            None if path.is_some() => "null".to_string(),
            None => return None,
        };
        let mut b = Binding::new(Source::CustomExpression, crate::editor::data::variable_sources::DART);
        b.args.insert("expression".into(), Input::literal(VarType::String, code));
        b.ty = Some(VarType::Json);
        Some(b)
    }

    pub fn source(&self, var: &Value, owner: Owner) -> Option<Binding> {
        let mut b = match text_of(var, "source")?.as_str() {
            "LOCAL_STATE" if self.child_state(var, owner).is_some() => self.child_state(var, owner)?,
            "LOCAL_STATE" => {
                let key = text_of(var, "baseVariable.localState.fieldIdentifier.key").unwrap_or_default();
                let named = text_of(var, "baseVariable.localState.fieldIdentifier.name").filter(|n| self.declared_state(owner, n));
                let name = named.or_else(|| self.keys.state.get(&key).cloned()).or_else(|| text_of(var, "baseVariable.localState.fieldIdentifier.name")).or_else(|| self.state_names.get(&key).cloned())?;
                let kind = text_of(var, "baseVariable.localState.stateVariableType");
                let app = kind.as_deref() == Some("APP_STATE") || (kind.is_none() && self.project.app_state.iter().any(|v| v.name == name));
                match (if app { Some("APP_STATE") } else { kind.as_deref() }, owner) {
                    (Some("APP_STATE"), _) => Binding::new(Source::AppState, name),
                    (_, Owner::Page(id)) => { let mut b = Binding::new(Source::PageState, name); b.page = Some(id); b }
                    (_, Owner::Component(id)) => { let mut b = Binding::new(Source::ComponentState, name); b.page = Some(id); b }
                    (_, Owner::Block) => return None,
                }
            }
            "WIDGET_CLASS_PARAMETER" => {
                let scope = text_of(var, "nodeKeyRef.key").filter(|k| self.keys.pages.contains_key(k) || self.keys.components.contains_key(k)).or_else(|| self.owner_key(owner));
                let name = var.pointer("/baseVariable/widgetClass/paramIdentifier").and_then(|i| self.parameter(scope.as_deref(), i))?;
                match owner {
                    Owner::Page(id) => { let mut b = Binding::new(Source::PageParameter, name); b.page = Some(id); b }
                    Owner::Component(id) => { let mut b = Binding::new(Source::ComponentParameter, name); b.page = Some(id); b }
                    Owner::Block => return None,
                }
            }
            "CONSTANTS" => Binding::new(Source::Constant, text_of(var, "baseVariable.constants.identifier.name").or_else(|| {
                let key = text_of(var, "baseVariable.constants.identifier.key")?;
                yaml(self.files, "app-constants.yaml")?.get("fields")?.as_array()?.iter()
                    .find(|f| text_of(f, "parameter.identifier.key").as_deref() == Some(key.as_str())).and_then(|f| text_of(f, "parameter.identifier.name"))
            })?),
            "CUSTOM_AUTH_USER" | "AUTHENTICATED_USER" => {
                let (name, field) = match text_of(var, "baseVariable.auth.property")?.as_str() {
                    "AUTH_TOKEN" => ("Auth Token", None),
                    "REFRESH_TOKEN" => ("Auth Refresh Token", None),
                    "USER_ID" | "UID" => ("Auth User ID", None),
                    "USERS_DATA_FIELD" => ("Auth User Data", Some(text_of(var, "baseVariable.auth.usersDataField.name")?)),
                    "USERS_DATA" | "USER_DATA" => ("Auth User Data", None),
                    _ => return None,
                };
                let mut b = Binding::new(Source::Global, name);
                if let Some(f) = field { b.args.insert("field".into(), Input::literal(VarType::String, f)); }
                b
            }
            "INTERNATIONALIZATION" if text_of(var, "baseVariable.internationalization.variableType").as_deref() == Some("CURRENT_LANGUAGE") =>
                Binding::new(Source::Internationalization, "Current Language Code"),
            "REVENUE_CAT" => {
                let (name, ty) = match text_of(var, "baseVariable.revenueCat.variableType")?.as_str() {
                    "CURRENT_OFFERING" => ("Current Offering", VarType::Json),
                    "ALL_OFFERINGS" => ("All Offerings", VarType::Json),
                    "ENTITLEMENT_IDS" | "ACTIVE_ENTITLEMENT_IDS" => ("Active Entitlement IDs", VarType::Json),
                    "CUSTOMER_INFO" => ("Customer Info", VarType::Json),
                    "ORIGINAL_APP_USER_ID" | "APP_USER_ID" => ("Original App User ID", VarType::String),
                    "HAS_ACTIVE_SUBSCRIPTION" | "IS_SUBSCRIBED" => ("Has Active Subscription", VarType::Boolean),
                    _ => return None,
                };
                let mut b = Binding::new(Source::RevenueCat, name);
                b.ty = Some(ty);
                b
            }
            "GLOBAL_PROPERTIES" if var.pointer("/baseVariable/globalProperties/fractionOfScreen").is_some() && text_of(var, "baseVariable.globalProperties.property").is_some_and(|p| p.starts_with("FRACTION_SCREEN_")) => return None,
            "GLOBAL_PROPERTIES" => Binding::new(Source::Global, global_property(&text_of(var, "baseVariable.globalProperties.property")?)?),
            _ => return None,
        };
        if b.ty.is_none() && b.source == Source::Global && b.name == "Current Time" { b.ty = Some(VarType::DateTime); }
        if b.ty.is_none() {
            let p = self.project;
            let declared = match b.source {
                Source::AppState => p.app_state.iter().find(|v| v.name == b.name),
                Source::Constant => p.constants.iter().find(|v| v.name == b.name),
                Source::PageState => p.pages.iter().filter(|x| Some(x.id) == b.page).flat_map(|x| &x.state).find(|v| v.name == b.name),
                Source::PageParameter => p.pages.iter().filter(|x| Some(x.id) == b.page).flat_map(|x| &x.params).find(|v| v.name == b.name),
                Source::ComponentState => p.components.iter().filter(|x| Some(x.id) == b.page).flat_map(|x| &x.root.inspector.component_state).find(|v| v.name == b.name),
                Source::ComponentParameter => p.components.iter().filter(|x| Some(x.id) == b.page).flat_map(|x| &x.root.inspector.component_parameters).find(|v| v.name == b.name),
                _ => None,
            };
            if let Some(v) = declared.filter(|v| !v.is_list) { b.ty = Some(v.ty); }
        }
        Some(b)
    }

    pub fn argument(&self, b: Binding, name: &str, args: &mut BTreeMap<String, Input>) -> String {
        let base: String = format!("v{}", crate::export::codegen::pascal(name)).chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        let mut key = base.clone();
        let mut i = 2;
        while let Some(existing) = args.get(&key) {
            if existing.variable.as_deref() == Some(&b) { return key; }
            key = format!("{base}{i}");
            i += 1;
        }
        args.insert(key.clone(), Input { ty: VarType::Json, value: String::new(), variable: Some(Box::new(b)) });
        key
    }

    pub fn dart(&mut self, v: &Value, owner: Owner, args: &mut BTreeMap<String, Input>, lambdas: &mut Vec<String>) -> Option<String> {
        if let Some(input) = v.get("inputValue") { return Some(literal_dart(input)); }
        if is_empty_value(v) { return Some("null".into()); }
        let var = v.get("variable").unwrap_or(v);
        let mut ops = var.get("operations").and_then(Value::as_array).cloned().unwrap_or_default();
        let source = text_of(var, "source")?;
        let builtin = builtin_constant(var).map(|(dart, _)| dart.to_string());
        if let Some(dart) = builtin.as_ref().filter(|_| ops.is_empty()) { return Some(dart.clone()); }
        let source = if var.get("functionCall").is_some() { "FUNCTION_CALL".to_string() } else if builtin.is_some() { "BUILTIN_CONSTANT".to_string() } else { source };
        let mut code = match source.as_str() {
            "BUILTIN_CONSTANT" => builtin.clone()?,
            "GLOBAL_PROPERTIES" if text_of(var, "baseVariable.globalProperties.property").is_some_and(|p| p.starts_with("FRACTION_SCREEN_")) => {
                let axis = if text_of(var, "baseVariable.globalProperties.property").is_some_and(|p| p.ends_with("HEIGHT")) { "Screen Height" } else { "Screen Width" };
                let fraction = match var.pointer("/baseVariable/globalProperties/fractionOfScreen") { Some(f) => self.dart(f, owner, args, lambdas)?, None => "1".into() };
                let mut b = Binding::new(Source::Global, axis);
                b.ty = Some(VarType::Double);
                let screen = self.argument(b, &crate::export::codegen::camel(axis), args);
                format!("(({screen}) * (num.tryParse(({fraction}).toString()) ?? 1))")
            }
            "CONSTANTS" if builtin_constant(var).is_some() => builtin_constant(var).map(|(dart, _)| dart.to_string())?,
            "LOCAL_STATE" | "WIDGET_CLASS_PARAMETER" | "CONSTANTS" | "CUSTOM_AUTH_USER" | "AUTHENTICATED_USER" | "INTERNATIONALIZATION" | "GLOBAL_PROPERTIES" | "REVENUE_CAT" => {
                let b = self.source(var, owner)?;
                let name = if b.source == Source::Global && b.name.starts_with("Auth ") { "auth".to_string() } else { b.name.clone() };
                self.argument(b, &name, args)
            }
            "ACTION_OUTPUTS" => ident(&self.output_name(var)?),
            "ACTION_INPUTS" if text_of(var, "baseVariable.actionInput.actionInput").as_deref().and_then(trigger_input).is_some() => {
                trigger_input(&text_of(var, "baseVariable.actionInput.actionInput")?)?.to_string()
            }
            "ACTION_INPUTS" => {
                let name = text_of(var, "baseVariable.actionInput.parameterIdentifier.name")
                    .or_else(|| text_of(var, "baseVariable.actionInput.actionInput").map(|s| crate::export::codegen::camel(&s.to_lowercase())))?;
                let key = text_of(var, "baseVariable.actionInput.parameterIdentifier.key").unwrap_or_default();
                let keyed: Vec<usize> = self.input_keys.iter().enumerate().filter(|(_, k)| **k == key).map(|(i, _)| i).collect();
                let by_key = (keyed.len() == 1).then(|| self.inputs.get(keyed[0]).cloned()).flatten();
                let name = if self.inputs.is_empty() || self.inputs.contains(&name) { name } else if let Some(renamed) = by_key { renamed } else if self.inputs.len() == 1 {
                    let only = self.inputs[0].clone();
                    self.note(format!("the action input {name} isn't one of this callback's: its only one, {only}, is read"));
                    only
                } else { self.note(format!("the action input {name} isn't one of this callback's ({})", self.inputs.join(", "))); return None };
                ident(&name)
            }
            "LIST_MAP" => lambdas.last()?.clone(),
            "GENERATOR_VARIABLE" => {
                let key = text_of(var, "nodeKeyRef.key")?;
                let (item, list) = self.generators.get(&key).cloned()?;
                if ops.first().is_some_and(|o| o.get("listItemAtIndex").is_some()) {
                    let list = list?;
                    self.argument(list, &format!("{item}List"), args)
                } else if ops.first().is_some_and(|o| o.get("indexInList").is_some()) {
                    ops.remove(0);
                    format!("{}Index", ident(&item))
                } else {
                    ident(&item)
                }
            }
            "WIDGET_STATE" if text_of(var, "baseVariable.widgetState.actionType").is_some() => {
                let named = |this: &Self, default: &str| text_of(var, "baseVariable.widgetState.actionKeyRef.key").and_then(|k| this.output_names.get(&k).cloned())
                    .filter(|n| !n.is_empty()).unwrap_or_else(|| default.to_string());
                match text_of(var, "baseVariable.widgetState.actionType")?.as_str() {
                    "DATE_PICKER" => ident(&named(self, "datePicked")),
                    "COLOR_PICKER" => ident(&named(self, "colorPicked")),
                    "STOP_RECORD_AUDIO" => ident(&named(self, "recordedAudio")),
                    "GENERATE_CURRENT_PAGE_LINK" => ident(&named(self, "currentPageLink")),
                    "UPLOAD_SIGNATURE" => ident(&named(self, "uploadedSignatureUrl")),
                    "UPLOAD_DATA" | "UPLOAD_DATA_URL" => format!("(uploadedFileUrls[{}] ?? '')", quote(&named(self, "uploadedFileUrl"))),
                    "UPLOADING_DATA_STATE" => "false".into(),
                    _ => return None,
                }
            }
            "WIDGET_STATE" => {
                let key = text_of(var, "nodeKeyRef.key")?;
                let id = *self.keys.widgets.get(&key)?;
                let n = crate::studio::find_node(self.project, id)?;
                match n.kind {
                    Kind::PageView => format!("((_pageControllers['{id}']?.hasClients ?? false) ? (_pageControllers['{id}']!.page ?? 0).round() : 0)"),
                    _ => {
                        let mut b = Binding::new(Source::WidgetState, id.to_string());
                        b.ty = crate::editor::data::variable_sources::value_type(n.kind);
                        self.argument(b, &format!("{}Value", n.kind.label()), args)
                    }
                }
            }
            "FUNCTION_CALL" => self.function(var.get("functionCall")?, owner, args, lambdas)?,
            "FIREBASE_AUTH_USER" | "SUPABASE_AUTH_USER" => {
                match text_of(var, "baseVariable.auth.property").as_deref() {
                    Some("USER_ID") | Some("UID") => "currentUserUid".into(),
                    Some("EMAIL") => "currentUserEmail".into(),
                    Some("USER_REFERENCE") => "currentUserReference".into(),
                    Some("DISPLAY_NAME") => "currentUserDisplayName".into(),
                    Some("PHOTO_URL") => "currentUserPhoto".into(),
                    Some("PHONE_NUMBER") => "currentUserPhoneNumber".into(),
                    Some("EMAIL_VERIFIED") => "currentUserEmailVerified".into(),
                    Some("JWT_TOKEN") => "(await currentJwtToken)".into(),
                    Some("USERS_DATA_FIELD") | Some("USER_DATA_FIELD") => match text_of(var, "baseVariable.auth.usersDataField.name").as_deref() {
                        Some("email") => "currentUserEmail".into(),
                        Some("uid") => "currentUserUid".into(),
                        Some("display_name") => "currentUserDisplayName".into(),
                        Some("photo_url") => "currentUserPhoto".into(),
                        Some("phone_number") => "currentUserPhoneNumber".into(),
                        Some(field) => format!("(currentUserDocument?[{}])", quote(field)),
                        None => return None,
                    },
                    _ => return None,
                }
            }
            "ENUMS" => {
                let e = var.pointer("/baseVariable/enumVariable")?;
                let enum_key = text_of(e, "enumIdentifier.key").unwrap_or_default();
                let enum_name = self.enum_def(&enum_key).and_then(|d| text_of(&d, "identifier.name")).or_else(|| text_of(e, "enumIdentifier.name"))?;
                let class = crate::export::codegen::pascal(&enum_name);
                if flag(e, "enumElementsList") == Some(true) { format!("{class}.values.toList()") } else {
                    let element = text_of(e, "enumElementIdentifier.name").or_else(|| {
                        let key = text_of(e, "enumElementIdentifier.key")?;
                        self.enum_def(&enum_key)?.get("elements")?.as_array()?.iter().find(|x| text_of(x, "identifier.key").as_deref() == Some(key.as_str())).and_then(|x| text_of(x, "identifier.name"))
                    })?;
                    format!("{class}.{element}")
                }
            }
            "FIRESTORE_REQUEST" | "API_CALL" | "POSTGRES_QUERY" | "SQLITE_QUERY" => {
                let key = text_of(var, "nodeKeyRef.key")?;
                if ops.first().is_some_and(|o| o.get("itemAtCurrentIndex").is_some()) {
                    ops.remove(0);
                    match self.generators.get(&key).cloned() { Some((item, _)) => ident(&item), None => {
                        let mut b = Binding::new(Source::BackendQuery, "query");
                        b.page = self.keys.widgets.get(&key).copied();
                        let list = self.argument(b, "query", args);
                        format!("({list} as dynamic)")
                    } }
                } else {
                    let id = self.keys.widgets.get(&key).copied()
                        .or_else(|| self.keys.pages.get(&key).and_then(|p| self.project.page(*p)).map(|p| p.root.id))?;
                    let mut b = Binding::new(Source::BackendQuery, "query");
                    b.page = Some(id);
                    self.argument(b, "query", args)
                }
            }
            "DATA_STRUCTS" => {
                let d = var.pointer("/baseVariable/createDataStruct")?;
                let name = d.get("dataStructIdentifier").and_then(|id| self.named("data-structs", id)).or_else(|| text_of(d, "dataStructIdentifier.name"))?;
                let struct_key = text_of(d, "dataStructIdentifier.key").unwrap_or_default();
                let mut fields = vec![];
                for f in d.get("fields").and_then(Value::as_array).cloned().unwrap_or_default() {
                    let key = text_of(&f, "fieldIdentifier.key").unwrap_or_default();
                    let field = self.struct_field_keys.get(&(struct_key.clone(), key.clone())).or_else(|| self.struct_fields.get(&key)).cloned()
                        .or_else(|| text_of(&f, "fieldIdentifier.name"))?;
                    let value = self.dart(f.get("value")?, owner, args, lambdas)?;
                    let field_def = self.project.data_types.iter().find(|t| t.name == name).and_then(|t| t.fields.iter().find(|x| x.name == field));
                    let literal = f.get("value").and_then(|v| v.get("inputValue")).map(literal);
                    let value = match (field_def, literal) {
                        (Some(x), Some(l)) if !x.is_list && x.ty == VarType::Integer && l.trim().parse::<i64>().is_ok() => l.trim().to_string(),
                        (Some(x), Some(l)) if !x.is_list && x.ty == VarType::Double && l.trim().parse::<f64>().is_ok() => l.trim().to_string(),
                        (Some(x), Some(l)) if !x.is_list && x.ty == VarType::Boolean && (l == "true" || l == "false") => l,
                        (Some(x), Some(l)) if !x.is_list && x.ty == VarType::DateTime => {
                            if let Ok(n) = l.trim().parse::<i64>() {
                                if n.abs() > 10_000_000_000_000 { format!("DateTime.fromMicrosecondsSinceEpoch({n})") }
                                else if n.abs() > 10_000_000_000 { format!("DateTime.fromMillisecondsSinceEpoch({n})") }
                                else { format!("DateTime.fromMillisecondsSinceEpoch({} * 1000)", n) }
                            } else {
                                format!("DateTime.tryParse({value})")
                            }
                        }
                        (Some(x), _) if !x.is_list && x.ty == VarType::Color => {
                            let iv = f.get("value").and_then(|v| v.get("inputValue"));
                            if let Some(tc) = iv.and_then(|v| text_of(v, "color.themeColor").or_else(|| text_of(v, "themeColor"))) {
                                format!("context.appColors.{}", crate::export::codegen::camel(&crate::import::flutterflow::words(&tc)))
                            } else if let Some(c) = iv.and_then(|v| text_of(v, "color.value").or_else(|| text_of(v, "value"))).and_then(|s| crate::import::flutterflow::argb(&s)) {
                                format!("const Color(0x{:02X}{:02X}{:02X}{:02X})", c[0], c[1], c[2], c[3])
                            } else if value.starts_with('\'') {
                                let clean = value.trim_matches('\'').trim();
                                if let Some(c) = crate::import::flutterflow::argb(clean) {
                                    format!("const Color(0x{:02X}{:02X}{:02X}{:02X})", c[0], c[1], c[2], c[3])
                                } else {
                                    "const Color(0x00000000)".into()
                                }
                            } else {
                                value
                            }
                        }
                        (Some(x), _) if x.is_list => match x.ty {
                            VarType::String | VarType::ImagePath | VarType::VideoPath | VarType::AudioPath =>
                                format!("((({value}) as List?) ?? const []).map((e) => e.toString()).toList()"),
                            VarType::Integer => format!("((({value}) as List?) ?? const []).map((e) => (e as num).toInt()).toList()"),
                            VarType::Double => format!("((({value}) as List?) ?? const []).map((e) => (e as num).toDouble()).toList()"),
                            VarType::Boolean => format!("((({value}) as List?) ?? const []).map((e) => e == true).toList()"),
                            VarType::DataType if !x.data_type.trim().is_empty() => {
                                let s = format!("{}Struct", crate::export::codegen::pascal(&x.data_type));
                                format!("((({value}) as List?) ?? const []).map((e) => e is {s} ? e : {s}.fromMap(Map<String, dynamic>.from(e as Map))).toList()")
                            }
                            _ => value,
                        },
                        _ => value,
                    };
                    fields.push(format!("{}: {value}", crate::export::codegen::camel(&field)));
                }
                format!("{}Struct({})", crate::export::codegen::pascal(&name), fields.join(", "))
            }
            "ACTION_COMPONENT_PARAMETER" => ident(&text_of(var, "baseVariable.actionComponentParameter.paramIdentifier.key").and_then(|k| self.block_params.get(&k).cloned())
                .or_else(|| text_of(var, "baseVariable.actionComponentParameter.paramIdentifier.name"))?),
            "RANDOM_DATA" | "SAMPLE_DATA" => {
                let r = var.pointer("/baseVariable/randomData")?;
                let input = |x: Option<&Value>, d: &str| Input::literal(VarType::Double, x.and_then(|x| text_of(x, "inputValue.serializedValue")).unwrap_or_else(|| d.to_string()));
                let whole = |x: Option<&Value>, d: &str| {
                    let t = x.and_then(|x| text_of(x, "inputValue.serializedValue")).unwrap_or_else(|| d.to_string());
                    Input::literal(VarType::Integer, t.trim().parse::<f64>().map(|v| (v.round() as i64).to_string()).unwrap_or_else(|_| d.to_string()))
                };
                let mut b = if let Some(i) = r.get("integer") {
                    let mut b = Binding::new(Source::Random, "Random Integer");
                    b.args.insert("min".into(), whole(i.get("min"), "0"));
                    b.args.insert("max".into(), whole(i.get("max"), "10"));
                    b
                } else if let Some(i) = r.get("double").or_else(|| r.get("doubleValue")) {
                    let mut b = Binding::new(Source::Random, "Random Double");
                    b.args.insert("min".into(), input(i.get("min"), "0"));
                    b.args.insert("max".into(), input(i.get("max"), "1"));
                    b
                } else if r.get("color").is_some() {
                    Binding::new(Source::Random, "Random Color")
                } else if let Some(i) = r.get("image") {
                    let mut b = Binding::new(Source::Random, "Random Image");
                    b.args.insert("width".into(), Input::literal(VarType::Integer, text_of(i, "width").unwrap_or_else(|| "100".into())));
                    b.args.insert("height".into(), Input::literal(VarType::Integer, text_of(i, "height").unwrap_or_else(|| "100".into())));
                    b
                } else if r.get("dateTime").is_some() || r.get("date").is_some() {
                    Binding::new(Source::Random, "Random Date")
                } else if r.get("name").is_some() {
                    Binding::new(Source::Random, "Random Name")
                } else {
                    let mut b = Binding::new(Source::Random, "Random String");
                    for (k, d) in [("min_length", "minLength"), ("max_length", "maxLength")] { b.args.insert(k.into(), whole(r.get(d), "8")); }
                    for k in ["lowercase", "uppercase", "digits"] { b.args.insert(k.into(), Input::literal(VarType::Boolean, "true")); }
                    b
                };
                b.ty = Some(VarType::Json);
                self.argument(b, "random", args)
            }
            "WIDGET_FOCUS_STATE" => {
                let id = *self.keys.widgets.get(&text_of(var, "nodeKeyRef.key")?)?;
                let mut b = Binding::new(Source::WidgetFocus, id.to_string());
                b.ty = Some(VarType::Boolean);
                self.argument(b, "focused", args)
            }
            "CUSTOM_CODE_EXPRESSION" => format!("({})", text_of(var, "baseVariable.customCodeExpression.code")?),
            "SIMPLE_SEARCH" | "ALGOLIA_SEARCH" => {
                let name = if source == "SIMPLE_SEARCH" { SEARCH_RESULTS.0 } else { ALGOLIA_RESULTS.0 };
                let mut b = match owner {
                    Owner::Page(id) => { let mut b = Binding::new(Source::PageState, name); b.page = Some(id); b }
                    Owner::Component(id) => { let mut b = Binding::new(Source::ComponentState, name); b.page = Some(id); b }
                    Owner::Block => return Some(if source == "SIMPLE_SEARCH" { SEARCH_RESULTS.1 } else { ALGOLIA_RESULTS.1 }.into()),
                };
                b.ty = Some(VarType::Json);
                self.argument(b, name, args)
            }
            "UPLOADED_MEDIA" => "(uploadedFileUrls['uploadedFileUrl'] ?? '')".into(),
            "LOOP_OVER_LIST" => {
                let l = var.pointer("/baseVariable/loopOverList")?;
                let index = format!("loopIndex{}", crate::export::codegen::pascal(&text_of(l, "loopOverListKeyRef.key")?));
                if ops.first().is_some_and(|o| o.get("indexInList").is_some()) {
                    ops.remove(0);
                    index
                } else {
                    let list = self.dart(l.get("listVariable")?, owner, args, lambdas)?;
                    format!("(({list}) as List)[{index}]")
                }
            }
            "CREATE_JSON_MAP" => {
                let entries = var.pointer("/baseVariable/createJsonMap/entries").and_then(Value::as_array).cloned().unwrap_or_default();
                let mut parts = vec![];
                for e in &entries {
                    let k = self.dart(e.get("key")?, owner, args, lambdas)?;
                    let x = self.dart(e.get("value")?, owner, args, lambdas)?;
                    parts.push(format!("{k}: {x}"));
                }
                format!("<String, dynamic>{{{}}}", parts.join(", "))
            }
            "DESIGN_TOKENS" => self.design_token(var)?,
            "LIBRARY_VALUE" => format!("LibraryValues().{}", crate::export::codegen::camel(&text_of(var, "baseVariable.libraryValue.identifier.name")?)),
            "PERMISSIONS" => {
                let permission = match text_of(var, "baseVariable.permissionState.permissionType")?.as_str() {
                    "CAMERA" => "camera", "MICROPHONE" => "microphone", "PHOTO_LIBRARY" => "photos", "LOCATION" => "locationWhenInUse",
                    "NOTIFICATIONS" => "notification", "CONTACTS" => "contacts", "BLUETOOTH" => "bluetoothConnect", "CALENDAR" => "calendarFullAccess",
                    "SPEECH_RECOGNITION" => "speech", "STORAGE" => "storage", "APP_TRACKING" => "appTrackingTransparency", _ => return None,
                };
                format!("(kIsWeb || (await Permission.{permission}.status).name == 'granted')")
            }
            "CUSTOM_INTERFACE_STATIC" => {
                let s = var.pointer("/baseVariable/customInterfaceStatic")?;
                let class = text_of(s, "customInterfaceIdentifier.name")?;
                if let Some(getter) = text_of(s, "getterIdentifier.name") { format!("{class}.{getter}") } else {
                    let method = text_of(s, "methodIdentifier.name")?;
                    let mut parts = vec![];
                    for (name, arg) in s.pointer("/parameterValues/arguments").and_then(Value::as_object).cloned().unwrap_or_default() {
                        let x = self.dart(arg.get("value").unwrap_or(&arg), owner, args, lambdas)?;
                        parts.push(format!("{name}: {x}"));
                    }
                    format!("{class}.{method}({})", parts.join(", "))
                }
            }
            _ => return None,
        };
        let inner = format!("e{}", lambdas.len() + 1);
        for op in ops.drain(..) {
            let field = |base: &str, name: &str| format!("(({base} as dynamic)?[{}])", quote(name));
            let struct_field = |this: &Self, o: &Value, path: &str| text_of(o, &format!("{path}.fieldIdentifier.key")).and_then(|k| this.struct_fields.get(&k).cloned())
                .or_else(|| text_of(o, &format!("{path}.fieldIdentifier.name")));
            code = if let Some(name) = struct_field(self, &op, "accessDataStructField") {
                field(&code, &name)
            } else if let Some(d) = op.get("accessDocumentField") {
                match text_of(d, "documentProperty").as_deref() {
                    Some("REFERENCE") => format!("({code} as dynamic).reference"),
                    Some("DOCUMENT_EXISTS") => format!("(({code}) != null)"),
                    _ => field(&code, &text_of(d, "fieldIdentifier.name")?),
                }
            } else if let Some(name) = text_of(&op, "accessPostgresRowField.fieldIdentifier.name").or_else(|| text_of(&op, "accessCustomInterfaceField.fieldIdentifier.name")) {
                if op.get("accessCustomInterfaceField").is_some() { format!("({code} as dynamic).{name}") } else { field(&code, &name) }
            } else if op.get("documentReferenceId").is_some() {
                format!("(({code} as dynamic)?.id ?? '')")
            } else if op.get("negate").is_some() {
                format!("!{}", truthy(&code))
            } else if op.get("dateTimeRangeStart").is_some() || op.get("dateTimeRangeEnd").is_some() {
                let end = op.get("dateTimeRangeEnd").is_some();
                format!("((x) => x is DateTimeRange ? x.{} : x as DateTime?)({code})", if end { "end" } else { "start" })
            } else if op.get("listHasValueOperation").is_some() {
                format!("((({code}) as List? ?? const []).isNotEmpty)")
            } else if let Some(t) = op.get("listTakeOperation") {
                let n = self.dart(t.get("count")?, owner, args, lambdas)?;
                format!("(({code}) as List? ?? const []).take((num.tryParse(({n}).toString()) ?? 0).toInt()).toList()")
            } else if let Some(m) = op.get("listMapOperation") {
                lambdas.push(inner.clone());
                let x = self.dart(m.get("listMapVariable")?, owner, args, lambdas);
                lambdas.pop();
                format!("(({code}) as List? ?? const []).map(({inner}) => {}).toList()", x?)
            } else if let Some(j) = op.get("jsonToDataStruct") {
                let name = crate::export::codegen::pascal(&text_of(j, "dataStructIdentifier.name")?);
                if flag(j, "isList") == Some(true) { format!("(({code}) as List? ?? const []).map((e) => {name}Struct.fromMap(e as Map<String, dynamic>)).toList()") }
                else { format!("{name}Struct.fromMap(({code}) as Map<String, dynamic>)") }
            } else if op.get("dataStructToJson").is_some() {
                format!("(({code}) as dynamic)?.toMap()")
            } else if let Some(f) = op.get("dateTimeFormat") {
                let format = text_of(f, "format").unwrap_or_else(|| "yMMMd".into());
                format!("((({code}) as DateTime?) == null ? '' : {}((({code}) as DateTime?)!, {}))", crate::export::codegen::Names::STANDARD.format_date, quote(&format))
            } else if op.get("numberFormat").is_some() {
                format!("({code}).toString()")
            } else if let Some(c) = op.get("checkHasField") {
                let name = text_of(c, "fieldIdentifier.name")?;
                format!("((({code}) as dynamic)?[{}] != null)", quote(&name))
            } else if op.get("itemAtCurrentIndex").is_some() {
                code
            } else if let Some(p) = op.get("predefinedJsonPathOperation") {
                let path = text_of(p, "definedPathIdentifier.key").and_then(|k| self.json_path(&k)).or_else(|| text_of(p, "definedPathIdentifier.name").map(|n| format!("$.{n}")))?;
                format!("{}({code}, {})", crate::export::codegen::Names::STANDARD.json_field, quote(&path))
            } else if let Some(path) = text_of(&op, "jsonPathOperation.jsonPath") {
                format!("{}({code}, {})", crate::export::codegen::Names::STANDARD.json_field, quote(&path))
            } else if let Some(p) = op.pointer("/jsonPathOperation/definedPathIdentifierValue/inputValue") {
                let path = text_of(p, "key").and_then(|k| self.json_path(&k)).or_else(|| text_of(p, "name").and_then(|n| self.json_path_named(&n)))
                    .or_else(|| text_of(p, "name").map(|n| format!("$.{n}")))?;
                format!("{}({code}, {})", crate::export::codegen::Names::STANDARD.json_field, quote(&path))
            } else if let Some(f) = text_of(&op, "accessGooglePlaceField.placeField") {
                let member = match f.as_str() { "LAT_LNG" => "latLng".to_string(), "ZIP_CODE" => "zipCode".to_string(), other => crate::export::codegen::camel(&other.to_lowercase()) };
                format!("(({code}) as dynamic)?.{member}")
            } else if op.get("uploadedOriginalFileName").is_some() {
                format!("Uri.decodeComponent(({code}).toString().split('?').first).split('/').last")
            } else if let Some(method) = text_of(&op, "accessCustomInterfaceMethod.methodIdentifier.name") {
                format!("({code} as dynamic).{method}()")
            } else if let Some(r) = op.get("revenueCat") {
                if let Some(kind) = text_of(r, "getOfferingAttribute.attribute") {
                    let id = match kind.as_str() {
                        "ANNUAL" => "$rc_annual", "MONTHLY" => "$rc_monthly", "WEEKLY" => "$rc_weekly", "SIX_MONTH" => "$rc_six_month",
                        "THREE_MONTH" => "$rc_three_month", "TWO_MONTH" => "$rc_two_month", "LIFETIME" => "$rc_lifetime", _ => return None,
                    };
                    revenue_package(&code, &quote(id))
                } else if let Some(id) = text_of(r, "getPackageById.id") {
                    revenue_package(&code, &quote(&id))
                } else if let Some(attribute) = text_of(r, "getPackageAttribute.attribute") {
                    match attribute.as_str() {
                        "PACKAGE_IDENTIFIER" | "IDENTIFIER" => field(&code, "identifier"),
                        "TITLE" => field(&field(&code, "storeProduct"), "title"),
                        "DESCRIPTION" => field(&field(&code, "storeProduct"), "description"),
                        "PRICE_STRING" => field(&field(&code, "storeProduct"), "priceString"),
                        "PRICE" => field(&field(&code, "storeProduct"), "price"),
                        "CURRENCY_CODE" => field(&field(&code, "storeProduct"), "currencyCode"),
                        _ => return None,
                    }
                } else {
                    let what = r.as_object().map(|o| o.keys().cloned().collect::<Vec<_>>().join(", ")).unwrap_or_default();
                    self.note(format!("RevenueCat operation {what} isn't one this build reads"));
                    return None;
                }
            } else if let Some(f) = op.get("apiResponseField") {
                match text_of(f, "responseField").as_deref() {
                    Some("STATUS_CODE") => format!("({code} as dynamic).statusCode"),
                    Some("SUCCEEDED") => format!("({code} as dynamic).succeeded"),
                    Some("HEADERS") => format!("({code} as dynamic).headers"),
                    _ => format!("({code} as dynamic).jsonBody"),
                }
            } else if let Some(unit) = text_of(&op, "dateTimeToInteger.unitType") {
                match unit.as_str() {
                    "MICROSECOND" => format!("({code} as DateTime).microsecondsSinceEpoch"),
                    "SECOND" => format!("(({code} as DateTime).millisecondsSinceEpoch ~/ 1000)"),
                    _ => format!("({code} as DateTime).millisecondsSinceEpoch"),
                }
            } else if let Some(at) = op.get("listItemAtIndex") {
                let list = format!("(({code}) as List? ?? const [])");
                match text_of(at, "type").as_deref() {
                    Some("FIRST") => format!("({list}.isEmpty ? null : {list}.first)"),
                    Some("LAST") => format!("({list}.isEmpty ? null : {list}.last)"),
                    _ => {
                        let index = self.dart(at.get("index")?, owner, args, lambdas)?;
                        format!("(() {{ final list = {list}; final i = (num.tryParse(({index}).toString()) ?? 0).toInt(); return i >= 0 && i < list.length ? list[i] : null; }})()")
                    }
                }
            } else if let Some(w) = op.get("listWhereOperation") {
                lambdas.push(inner.clone());
                let c = self.dart(w.get("conditionVariable")?, owner, args, lambdas);
                lambdas.pop();
                let list = if code.ends_with(".values.toList()") && !code.contains(' ') { code.trim_end_matches(".toList()").to_string() } else { format!("(({code}) as List? ?? const [])") };
                format!("{list}.where(({inner}) => {}).toList()", truthy(&c?))
            } else if let Some(s) = op.get("listSortOperation") {
                lambdas.push(inner.clone());
                let key = self.dart(s.get("sortKey")?, owner, args, lambdas);
                lambdas.pop();
                let key = key?;
                let desc = flag(s, "descending") == Some(true) || text_of(s, "sortOrder").as_deref() == Some("DESCENDING");
                let (a, b) = if desc { ("b", "a") } else { ("a", "b") };
                format!("(List.of(({code}) as List? ?? const [])..sort((a, b) => ((x, y) => x is num && y is num ? x.compareTo(y) : '$x'.compareTo('$y'))((({inner}) => {key})({a}), (({inner}) => {key})({b}))))")
            } else if let Some(u) = op.get("listUniqueOperation") {
                lambdas.push(inner.clone());
                let key = self.dart(u.get("uniqueKey")?, owner, args, lambdas);
                lambdas.pop();
                format!("(() {{ final seen = <String>{{}}; return (({code}) as List? ?? const []).where(({inner}) => seen.add(({}).toString())).toList(); }})()", key?)
            } else if let Some(contains) = op.get("listContains") {
                let element = self.dart(contains.get("element")?, owner, args, lambdas)?;
                format!("(({code}) as List? ?? const []).map((x) => x.toString()).contains(({element}).toString())")
            } else if op.get("listNumItems").is_some() || op.get("listLength").is_some() || op.get("numberOfItems").is_some() {
                format!("((({code}) as List? ?? const []).length)")
            } else if op.get("toString").is_some() || op.get("convertToString").is_some() {
                format!("({code}).toString()")
            } else {
                let what = op.as_object().map(|o| o.keys().cloned().collect::<Vec<_>>().join(", ")).unwrap_or_default();
                self.note(format!("operation {what} isn't one this build reads"));
                return None;
            };
        }
        Some(code)
    }

    pub fn function(&mut self, call: &Value, owner: Owner, args: &mut BTreeMap<String, Input>, lambdas: &mut Vec<String>) -> Option<String> {
        let values = call.get("values").and_then(Value::as_array).cloned().unwrap_or_default();
        let mut each = |this: &mut Self, values: &[Value]| -> Option<Vec<String>> {
            values.iter().map(|x| if x.as_object().is_some_and(|o| o.is_empty()) { Some("null".to_string()) } else { this.dart(x, owner, args, lambdas) }).collect()
        };
        if call.get("stringInterpolation").is_some() {
            let parts = each(self, &values)?;
            return Some(if parts.is_empty() { "''".into() } else { format!("[{}].join()", parts.join(", ")) });
        }
        if call.get("languageDependentText").is_some() {
            let texts: Vec<String> = values.iter().map(|x| text_of(x, "inputValue.serializedValue").unwrap_or_default()).collect();
            let first = quote(texts.first().map(String::as_str).unwrap_or(""));
            let mut b = Binding::new(Source::Internationalization, "Current Language Code");
            b.ty = Some(VarType::String);
            let language = self.argument(b, "language", args);
            let mut code = first;
            for (lang, text) in self.languages.iter().zip(&texts).skip(1).collect::<Vec<_>>().into_iter().rev() {
                code = format!("({language}.toString().split('_').first == {} ? {} : {code})", quote(lang), quote(text));
            }
            return Some(code);
        }
        if let Some(cv) = call.get("conditionalValue") {
            let typed = |code: String| match text_of(cv, "returnParameter.dataType.scalarType").as_deref() {
                Some("Boolean") => truthy(&code),
                Some("Integer") => format!("(num.tryParse(({code}).toString()) ?? 0).toInt()"),
                Some("Double") => format!("(num.tryParse(({code}).toString()) ?? 0).toDouble()"),
                _ => code,
            };
            let mut code = typed(self.dart(cv.get("elseValue")?, owner, args, lambdas)?);
            for case in cv.get("ifConditionalValues")?.as_array()?.iter().rev() {
                let c = self.dart(case.get("condition")?, owner, args, lambdas)?;
                let value = typed(self.dart(case.get("value")?, owner, args, lambdas)?);
                code = format!("({} ? {value} : {code})", truthy(&c));
            }
            return Some(code);
        }
        if let Some(op) = text_of(call, "combineConditions.operator") {
            let parts = each(self, &values)?;
            return Some(format!("({})", parts.iter().map(|p| truthy(p)).collect::<Vec<_>>().join(if op == "OR_OP" || op == "OR" { " || " } else { " && " })));
        }
        if let Some(relation) = text_of(call, "condition.relation") {
            let parts = each(self, &values)?;
            let a = parts.first()?.clone();
            let b = parts.get(1).cloned();
            let numeric = values.get(1).and_then(|x| text_of(x, "inputValue.serializedValue")).is_some_and(|s| s.trim().parse::<f64>().is_ok());
            let num = |x: &str| format!("(num.tryParse(({x}).toString()) ?? 0)");
            return Some(match (relation.as_str(), b) {
                ("EQUAL_TO", Some(b)) if numeric => format!("({} == {})", num(&a), num(&b)),
                ("NOT_EQUAL_TO", Some(b)) if numeric => format!("({} != {})", num(&a), num(&b)),
                ("EQUAL_TO", Some(b)) => format!("(({a}).toString() == ({b}).toString())"),
                ("NOT_EQUAL_TO", Some(b)) => format!("(({a}).toString() != ({b}).toString())"),
                ("LESS_THAN", Some(b)) => format!("({} < {})", num(&a), num(&b)),
                ("LESS_THAN_OR_EQUAL_TO", Some(b)) => format!("({} <= {})", num(&a), num(&b)),
                ("GREATER_THAN", Some(b)) => format!("({} > {})", num(&a), num(&b)),
                ("GREATER_THAN_OR_EQUAL_TO", Some(b)) => format!("({} >= {})", num(&a), num(&b)),
                ("EXISTS_AND_NON_EMPTY", _) => format!("!['', 'null', '[]', '{{}}'].contains(({a})?.toString() ?? '')"),
                ("DOES_NOT_EXIST_OR_IS_EMPTY", _) => format!("['', 'null', '[]', '{{}}'].contains(({a})?.toString() ?? '')"),
                ("IS_TRUE", _) => truthy(&a),
                ("IS_FALSE", _) => format!("!{}", truthy(&a)),
                (other, _) => { self.note(format!("condition {other} isn't one this build reads")); return None }
            });
        }
        if let Some(code) = call.get("codeExpression") {
            let parts = each(self, &values)?;
            let expression = text_of(code, "expression")?;
            let names: Vec<String> = code.get("arguments").and_then(Value::as_array).cloned().unwrap_or_default().iter().filter_map(|a| text_of(a, "identifier.name")).collect();
            let declarations: String = names.iter().zip(&parts)
                .map(|(n, v)| format!("{}dynamic {n} = {v}; ", if crate::editor::data::variable_sources::reassigned(&expression, n) { "" } else { "final " })).collect();
            return Some(format!("(() {{ {declarations}return ({expression}); }})()"));
        }
        if let Some(t) = call.get("dateTimeFromTimestamp") {
            let parts = each(self, &values)?;
            let x = format!("(num.tryParse(({}).toString()) ?? 0).toInt()", parts.first()?);
            return Some(match text_of(t, "timeUnitType").as_deref() {
                Some("SECOND") | Some("SECONDS") => format!("DateTime.fromMillisecondsSinceEpoch({x} * 1000)"),
                Some("MICROSECOND") | Some("MICROSECONDS") => format!("DateTime.fromMicrosecondsSinceEpoch({x})"),
                _ => format!("DateTime.fromMillisecondsSinceEpoch({x})"),
            });
        }
        if call.get("colorFromString").is_some() {
            let parts = each(self, &values)?;
            return Some(format!("((String s) {{ var h = s.trim().replaceAll('#', ''); if (h.length == 6) h = 'FF' + h; return Color(int.tryParse(h, radix: 16) ?? 0xFF000000); }})(({}).toString())", parts.first()?));
        }
        if let Some(name) = call.get("customFunction").and_then(|f| self.named("custom-functions", f)) {
            let parts = each(self, &values)?;
            let Some(function) = crate::editor::code::custom::find(self.project, "Functions", &name) else { self.note(format!("custom function {name} isn't in the project")); return None; };
            let parts: Vec<String> = parts.into_iter().enumerate().map(|(i, part)| {
                let literal = values.get(i).and_then(|v| v.get("inputValue")).map(literal);
                match (function.parameters.get(i).map(|p| p.ty.as_str()), literal) {
                    (Some("int"), Some(l)) if l.trim().parse::<i64>().is_ok() => l.trim().to_string(),
                    (Some("double" | "num"), Some(l)) if l.trim().parse::<f64>().is_ok() => l.trim().to_string(),
                    (Some("bool"), Some(l)) if l == "true" || l == "false" => l,
                    (Some(_), None) => crate::editor::code::custom::struct_argument(part, &function.parameters[i], self.project),
                    _ => part,
                }
            }).collect();
            return Some(format!("functions.{name}({})", parts.join(", ")));
        }
        self.note(format!("function {} isn't one this build reads", call.as_object().map(|o| o.keys().cloned().collect::<Vec<_>>().join(", ")).unwrap_or_default()));
        None
    }
}

pub fn params_names(params: &[Variable]) -> Vec<String> { params.iter().map(|p| p.name.clone()).collect() }

pub fn is_empty_value(v: &Value) -> bool {
    let empty = |x: &Value| x.as_object().is_some_and(|o| o.is_empty());
    empty(v) || (v.get("inputValue").is_none() && v.get("variable").is_some_and(empty) && v.as_object().is_some_and(|o| o.keys().all(|k| matches!(k.as_str(), "variable" | "mostRecentInputValue" | "defaultValue"))))
}

pub fn names_nothing(v: &Value) -> bool {
    let var = v.get("variable").unwrap_or(v);
    text_of(var, "source").as_deref() == Some("WIDGET_STATE") && var.get("nodeKeyRef").is_none()
        && var.pointer("/baseVariable/widgetState").is_none_or(|w| w.as_object().is_some_and(|o| o.is_empty()))
}

pub fn revenue_package(offering: &str, id: &str) -> String {
    format!("(((({offering}) as dynamic)?['availablePackages'] as List? ?? const []).cast<dynamic>().firstWhere((p) => p['identifier'] == {id}, orElse: () => null))")
}

pub fn truthy(code: &str) -> String {
    format!("(({code}).toString() == 'true')")
}

pub fn literal(input: &Value) -> String {
    if let Some(s) = text_of(input, "serializedValue") { return s; }
    if let Some(c) = input.get("color").or(Some(input)) {
        if let Some(theme) = text_of(c, "themeColor") { return theme; }
        if let Some(palette) = text_of(c, "paletteColorName").filter(|n| !n.trim().is_empty()) { return palette.trim().to_string(); }
        if let Some(v) = text_of(c, "value").and_then(|v| v.trim().parse::<u64>().ok()) { return format!("#{:08X}", v as u32); }
    }
    match input { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), Value::Bool(b) => b.to_string(), _ => String::new() }
}

pub fn number(code: String) -> String {
    let typed = code.trim_matches('\'');
    if code.starts_with('\'') && typed.parse::<f64>().is_ok() { return typed.to_string(); }
    if code.parse::<f64>().is_ok() { return code; }
    format!("(num.tryParse(({code}).toString()) ?? 0)")
}

pub const SEARCH_RESULTS: (&str, &str) = ("simpleSearchResults", "searchResults");
pub const ALGOLIA_RESULTS: (&str, &str) = ("algoliaSearchResults", "algoliaResults");

pub fn trigger_input(input: &str) -> Option<&'static str> {
    Some(match input {
        "ON_GESTURE_DETECTOR_LOCAL_POSITION_X" => "details.localPosition.dx",
        "ON_GESTURE_DETECTOR_LOCAL_POSITION_Y" => "details.localPosition.dy",
        "ON_GESTURE_DETECTOR_GLOBAL_POSITION_X" => "details.globalPosition.dx",
        "ON_GESTURE_DETECTOR_GLOBAL_POSITION_Y" => "details.globalPosition.dy",
        "ON_GESTURE_DETECTOR_DELTA_X" => "details.delta.dx",
        "ON_GESTURE_DETECTOR_DELTA_Y" => "details.delta.dy",
        "ON_REORDER_OLD_INDEX" => "reorderableOldIndex",
        "ON_REORDER_NEW_INDEX" => "reorderableNewIndex",
        "ON_DRAG_ACCEPT_DATA" => "details.data",
        _ => return None,
    })
}

pub fn shown_condition(v: &Value) -> Binding {
    let shown = flag(v, "mostRecentInputValue").or_else(|| flag(v, "variable.uiBuilderValue.serializedValue")).unwrap_or(false);
    let mut b = Binding::new(Source::CustomExpression, crate::editor::data::variable_sources::DART);
    b.args.insert("expression".into(), Input::literal(VarType::String, shown.to_string()));
    b.ty = Some(VarType::Boolean);
    b
}

pub fn literal_dart(input: &Value) -> String {
    match input {
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        _ => quote(&literal(input)),
    }
}

pub fn global_property(property: &str) -> Option<&'static str> {
    crate::import::flutterflow::global_property(property)
}

#[cfg(test)]
pub mod tests;
