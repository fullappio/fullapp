//! The formats of what isn't a widget prop, described for the agent from the code itself (T7 bench, phase 6: the
//! agent learnt them from serde's errors, one round trip per field): actions and their triggers (`flows`, a page's
//! `on_load`), conditions, bindings to variables, generated (dynamic) children, a page's other fields, variables,
//! components' parameters and an instance's arguments.
//!
//! Every list here comes from the model (the enums' variants, the action catalogue, a new page's fields), and each
//! example is a value of the model written as the Dart reader reads it: tests check that every variant has its entry
//! and that every example reads back. Served by the MCP tool `get_formats`, written to `fullapp/dsl/FORMATS.md`, and
//! summed up in `dsl/README.md`.

use crate::action::{ActionDef, P};
use crate::core::bindings::{Binding, Input, Source};
use crate::core::model::{Action, ActionCall, CondOp, Condition, StateOp, Trigger, VarType, Variable};
use crate::editor::data::variable_sources::WIDGET_REF;
use serde_json::{json, Value};

/// The topics of `get_formats`, each with what it covers.
pub const TOPICS: [(&str, &str); 7] = [
    ("actions", "a widget's actions (flows) and a page's on_load: triggers, every action with its fields, conditions, values, a widget's value"),
    ("bindings", "a prop set from a variable (bindings): the sources, list operations, inputs"),
    ("dynamic", "generated children: a widget repeating its first child for each item of a list"),
    ("animations", "a widget's animations: triggers, every effect with its values, duration, delay, curve, looping and the other options"),
    ("page", "a page's other fields: parameters, state, on_load, app bar, navigation item"),
    ("components", "a component's parameters and state, and the values an instance gives them"),
    ("variables", "a variable (page parameters and state, component parameters and state, app state) and its types"),
];

/// One topic's text, or None for an unknown topic.
pub fn topic(name: &str) -> Option<String> {
    Some(match name.trim().to_ascii_lowercase().as_str() {
        "actions" | "action" | "flows" | "on_load" | "conditions" | "triggers" => actions(),
        "bindings" | "binding" | "sources" => bindings(),
        "dynamic" | "generated" | "children" => dynamic(),
        "animations" | "animation" | "effects" | "animationoptions" => animations(),
        "page" | "pages" => page(),
        "components" | "component" | "parameters" => components(),
        "variables" | "variable" | "types" => variables(),
        _ => return None,
    })
}

/// The topics, one line each (what get_formats says without one, or for an unknown one).
pub fn index() -> String {
    let mut out = String::from("Formats of what isn't a widget prop (widget props: get_schema). Topics:\n");
    for (name, what) in TOPICS {
        out.push_str(&format!("- {name}: {what}\n"));
    }
    out
}

/// Every topic, as `fullapp/dsl/FORMATS.md` holds them.
pub fn all() -> String {
    let mut out = String::from("# Formats\n\nWhat isn't a widget prop, as the Dart files write it (widget props: get_schema; the files: README.md).\nThe MCP tool get_formats gives each part (topics: ");
    out.push_str(&TOPICS.iter().map(|(n, _)| *n).collect::<Vec<_>>().join(", "));
    out.push_str(").\n");
    for (name, _) in TOPICS {
        out.push('\n');
        out.push_str(&topic(name).expect("every topic has its text"));
    }
    out
}

// ---------------------------------------------------------------- the model's lists

/// The variants serde knows for `T` (from its error on an unknown one), in declaration order.
pub fn variant_names<T: serde::de::DeserializeOwned>() -> Vec<String> {
    let Err(e) = serde_json::from_value::<T>(json!("\u{1}not a variant")) else { return vec![] };
    let text = e.to_string();
    let Some(rest) = text.split("expected").nth(1) else { return vec![] };
    rest.split('`').skip(1).step_by(2).map(str::to_string).collect()
}

fn quoted(names: &[String]) -> String {
    names.iter().map(|n| format!("'{n}'")).collect::<Vec<_>>().join(", ")
}

/// A value of the model as the Dart files write it, without the fields left at their defaults (`extra: []`,
/// `any: false`, `disabled: false`, `output: ''`, `else_ifs: []`, an empty `index`).
pub fn dart_of<T: serde::Serialize>(value: &T) -> String {
    let mut v = serde_json::to_value(value).expect("the model is JSON");
    trim(&mut v);
    super::inline(&v)
}

fn trim(v: &mut Value) {
    match v {
        Value::Object(o) => {
            o.retain(|k, x| {
                let empty_list = x.as_array().is_some_and(|a| a.is_empty()) && matches!(k.as_str(), "extra" | "else_ifs");
                let off = *x == Value::Bool(false) && matches!(k.as_str(), "any" | "disabled");
                let blank = x.as_str() == Some("") && matches!(k.as_str(), "output" | "index" | "operation" | "data_type");
                let usual = *x == Value::Bool(true) && k == "required";
                !(empty_list || off || blank || usual)
            });
            o.values_mut().for_each(trim);
        }
        Value::Array(a) => a.iter_mut().for_each(trim),
        _ => {}
    }
}

fn cond(left: &str, op: CondOp, right: &str) -> Condition {
    Condition { left: left.into(), op, right: right.into(), ..Default::default() }
}

fn call(kind: &str, params: &[(&str, &str)]) -> ActionCall {
    ActionCall { kind: kind.into(), params: params.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), ..Default::default() }
}

/// One example of each action variant, with what it does. `covers` makes a new variant a compile error until it has
/// its entry here (and `every_action_variant_is_described` checks the list against serde's).
pub fn action_examples() -> Vec<(Action, &'static str)> {
    let snack = || Action::ShowSnackBar { message: "Saved!".into(), millis: 4000 };
    vec![
        (Action::NavigateTo { page: 12 }, "open the page with this id (get_project lists the pages and their ids)"),
        (Action::NavigateBack, "back to the previous page"),
        (snack(), "a message at the bottom of the screen for millis ms (both fields are needed)"),
        (Action::UpdateAppState { variable: "count".into(), op: StateOp::Increment, value: "1".into(), index: String::new() },
            "change an app state variable (op below; value is the value as text, or {{name}} for another variable; index for the ops at an index)"),
        (Action::LaunchUrl { url: "https://example.com".into() }, "open a link (tel:…, mailto:… too)"),
        (Action::Wait { millis: 800 }, "wait millis ms"),
        (Action::CopyToClipboard { text: "Hello".into() }, "copy a text"),
        (Action::ShowAlertDialog { title: "Heads up".into(), message: "Something happened.".into() }, "a dialog with an Ok button"),
        (Action::ToggleDarkMode, "switch between light and dark mode (written as a plain string, no map)"),
        (Action::Do(call("navigate_to", &[("page", "12"), ("transition", "Fade")])),
            "any action of the catalogue below by its kind, its settings in params, every value written as text ('300', 'true')"),
        (Action::Conditional { condition: cond("isLoggedIn", CondOp::IsTrue, ""), then: vec![Action::NavigateTo { page: 12 }], else_ifs: vec![], otherwise: vec![snack()] },
            "if / else if / else: then and otherwise are action lists (both needed, [] for none); else_ifs: [{'condition': …, 'actions': […]}]"),
        (Action::Loop { condition: cond("count", CondOp::Less, "10"), body: vec![] }, "repeat body while the condition holds"),
        (Action::Parallel { branches: vec![vec![], vec![]] }, "run several action lists at once"),
        (Action::TryCatch { body: vec![], catch: vec![snack()] }, "run body; if an action fails, run catch"),
        (Action::Terminate, "stop the actions here"),
        (Action::LoopBreak, "leave the Loop it is in"),
    ]
}

/// Every variant of `Action` has its example in `action_examples` (a new one doesn't compile until it has).
#[allow(dead_code)]
fn covers(a: &Action) {
    match a {
        Action::NavigateTo { .. } | Action::NavigateBack | Action::ShowSnackBar { .. } | Action::UpdateAppState { .. }
        | Action::LaunchUrl { .. } | Action::Wait { .. } | Action::CopyToClipboard { .. } | Action::ShowAlertDialog { .. }
        | Action::ToggleDarkMode | Action::Do(_) | Action::Conditional { .. } | Action::Loop { .. } | Action::Parallel { .. }
        | Action::TryCatch { .. } | Action::Terminate | Action::LoopBreak => {}
    }
}

/// The name of an action's variant (`'UpdateAppState'`), as its key in the files.
pub fn action_variant(a: &Action) -> String {
    match serde_json::to_value(a) {
        Ok(Value::String(s)) => s,
        Ok(Value::Object(o)) => o.keys().next().cloned().unwrap_or_default(),
        _ => String::new(),
    }
}

/// The example of a variant by its name, written as the files write it.
pub fn action_example(variant: &str) -> Option<String> {
    action_examples().into_iter().find(|(a, _)| action_variant(a) == variant).map(|(a, _)| dart_of(&a))
}

/// The fields of a variant's map (`variable, op, value, index`), from its example; empty for a plain string one.
pub fn action_fields(variant: &str) -> Vec<String> {
    let Some((a, _)) = action_examples().into_iter().find(|(a, _)| action_variant(a) == variant) else { return vec![] };
    // Untrimmed: the fields a value of the variant has, those left at their default too.
    match serde_json::to_value(&a) {
        Ok(Value::Object(o)) => {
            let mut fields: Vec<String> = o.values().next().and_then(|x| x.as_object()).map(|m| m.keys().cloned().collect()).unwrap_or_default();
            // Not written while empty.
            if variant == "UpdateAppState" { fields.push("index".into()); }
            fields
        }
        _ => vec![],
    }
}

fn param_text(p: &crate::action::ParamDef) -> String {
    let what = match p.kind {
        P::Text | P::Multiline => "text".to_string(),
        P::Number => "number".to_string(),
        P::Bool => "bool".to_string(),
        P::Page => "page id".to_string(),
        P::Component => "component id".to_string(),
        P::AppVar => "app state name".to_string(),
        P::PageVar => "page state name".to_string(),
        P::Choice(c) => c.iter().map(|x| format!("'{x}'")).collect::<Vec<_>>().join("|"),
        P::Widget(kinds) if kinds.is_empty() || kinds.len() > 2 => "widget id".to_string(),
        P::Widget(kinds) => format!("{} id", kinds.iter().map(|k| format!("{k:?}")).collect::<Vec<_>>().join("/")),
    };
    match p.default {
        "" => format!("{}: {what}", p.key),
        d => format!("{}: {what} = '{d}'", p.key),
    }
}

fn catalogue_line(d: &ActionDef) -> String {
    let mut s = format!("- {} ({})", d.id, d.label);
    // Their arguments are params of their own, one per parameter of the custom code (`arguments` isn't read).
    if matches!(d.id, "custom_action" | "custom_function") {
        s.push_str(": name: the custom code's name; arg:<parameter>: each parameter's value, e.g. 'arg:oldIndex': '{{reorderableOldIndex}}'");
    } else if d.id == "cloud_function_call" {
        s.push_str(": name: a Firebase Cloud Function of the project (category 'Cloud Functions'); arg:<parameter>: each parameter's value. Its output has succeeded, errorCode, resultAsString, jsonBody and data ({{x.succeeded}}…). Needs Firebase (Settings › Firebase)");
    } else if d.id == "supabase_edge_function_call" {
        s.push_str(": name: a Supabase Edge Function of the project (category 'Edge Functions'); arg:<parameter>: each body value. Needs Supabase");
    } else if d.id == "supabase_rpc_call" {
        s.push_str(": function: a Postgres function of the Supabase schema (Settings › Supabase › Get Schema); arg:<argument>: each argument's value (one with a default in Postgres may be left out). Needs Supabase");
    } else if !d.params.is_empty() {
        s.push_str(": ");
        s.push_str(&d.params.iter().map(param_text).collect::<Vec<_>>().join("; "));
    }
    if d.id == "api_call" {
        s.push_str("; or call: an API call of the API Calls tab (then method, url, headers and body aren't read), arg:<variable>: each of its variables' value; for a call processing a streaming response (Process Streaming Response): on_message, on_error, on_close: action block names run with the message (or error) as their data ({{data.serverSentEvent.data}}), key: the Stream Subscription Key that cancel_streaming_response cancels");
    }
    if d.id == "group_chat" {
        s.push_str(" (users: a variable holding the users' document references, or one user's with users_mode 'Single User'; chat: the chat document's variable for 'Add Group Members' / 'Remove Group Members'; needs Firebase Auth and the 'chats' and 'chat_messages' collections)");
    }
    if d.id == "generate_current_page_link" {
        s.push_str(" (short 'false': the app's deep link to the page, from App Details › Routing & Deep Linking; short links need FlutterFlow Dynamic Links)");
    }
    if d.id == "update_app_state" {
        s.push_str(&format!("; index: number or {{{{name}}}}, for {}", StateOp::ALL.iter().filter(|o| o.needs_index()).map(|o| format!("'{}'", o.label())).collect::<Vec<_>>().join(", ")));
    }
    if let Some(out) = d.output.filter(|o| !o.is_empty()) {
        s.push_str(&format!(" → {{{{{out}}}}}"));
        // crate::action::new_output_name: the editor's name for a new one; one written here keeps 'output' or this.
        match d.id {
            "cloud_function_call" | "api_call" => s.push_str(&format!(" without 'output' (the editor names a new one {out} + 3 random letters or digits and adds a Conditional on its succeeded after it)")),
            "supabase_edge_function_call" => s.push_str(&format!(" without 'output' (the editor names a new one {out} + 3 random letters or digits)")),
            "supabase_rpc_call" => s.push_str(" without 'output' (the editor names a new one <function in camelCase>Result, e.g. getUserStatsResult)"),
            _ => {}
        }
    }
    s
}

// ---------------------------------------------------------------- topics

pub fn actions() -> String {
    let mut out = String::from("## Actions\n\n");
    out.push_str("The common actions are Flutter callbacks of these calls, which the files write the same way: `onTap: () => context.pushNamed('Details')`, `onPressed: () async {\n  context.read<AppState>().count++;\n  ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text('Saved!')));\n}`, `onChanged: (value) => context.read<AppState>().email = value`, `final users = await http.get(Uri.parse('https://…'))` (the calls: README.md, « Actions and variables »). The rest is below.\n\n");
    out.push_str("A widget's actions are its `flows`, a list of {'trigger': …, 'actions': [ … ]}; a page's `on_load` is a list of actions run when it opens.\n\n```dart\nButton(\n  text: 'Save',\n  flows: [{'trigger': 'OnTap', 'actions': [");
    out.push_str(&dart_of(&Action::ShowSnackBar { message: "Saved!".into(), millis: 4000 }));
    out.push_str(", ");
    out.push_str(&dart_of(&Action::NavigateBack));
    out.push_str("]}],\n)\n```\n\n");
    out.push_str(&format!("Triggers: {}.\n", Trigger::ALL.iter().map(|t| format!("'{t:?}'")).collect::<Vec<_>>().join(", ")));
    out.push_str("A trigger exists only where the widget has it (a TextField's 'OnChanged' and 'OnSubmit', a Switch's 'OnToggledOn' / 'OnToggledOff', a reorderable ListView's 'OnReorder'…).\n\n");
    out.push_str("### Each action\n\nAn action is a map with one key, its kind, holding its fields; one without fields is just its name as a string:\n\n");
    for (a, what) in action_examples() {
        out.push_str(&format!("- `{}`: {what}\n", dart_of(&a)));
    }
    out.push_str(&format!("\nUpdateAppState's op: {} (variable lists: {}).\n",
        StateOp::ALL.iter().filter(|o| !o.is_list_op()).map(|o| format!("'{o:?}'")).collect::<Vec<_>>().join(", "),
        StateOp::ALL.iter().filter(|o| o.is_list_op()).map(|o| format!("'{o:?}'{}", if o.needs_index() { " (with index)" } else { "" })).collect::<Vec<_>>().join(", ")));
    out.push_str(&format!("- `{}` adds an item to an app state list; `{}` replaces the item at index 0.\n",
        dart_of(&Action::UpdateAppState { variable: "items".into(), op: StateOp::AddToList, value: "{{newItem}}".into(), index: String::new() }),
        dart_of(&Action::UpdateAppState { variable: "items".into(), op: StateOp::SetAtIndex, value: "Milk".into(), index: "0".into() })));
    out.push_str("\nValues: a field holding a value is text: '42', 'true', 'Hello'. In text, {{name}} inserts a variable: an app state or page state variable, a constant, an earlier action's result, an action input of the trigger ('reorderableOldIndex' and 'reorderableNewIndex' on 'OnReorder'). The whole value '{{name}}' is that variable itself.\n\n");
    out.push_str("**A code expression** (Code Expression in the builder) computes a value: `{{= …}}` with names of variables (as in {{name}}), numbers, 'text', true / false, `+ - * / %`, comparisons, `&& || !`, `cond ? a : b`, parentheses, an item of a list `items[i]` and `.length`; no calls. For example `{{= count * 2}}`, `{{= items[items.length - 1]}}`.\n\n");
    out.push_str(&format!("**Moving an item of a reorderable list** (its 'OnReorder', no custom action needed): insert the item at the new index, then remove it from its old place, which moved by one when it was after the new index:\n`{}`\n\n",
        reorder_example("tasks").iter().map(dart_of).collect::<Vec<_>>().join(", ")));
    out.push_str(&format!("**A widget's value** (what the person typed or chose: a TextField's text, a Switch's or Checkbox's state, a Slider's value, a DropDown's choice…) is `{{{{{WIDGET_REF}57}}}}`, 57 being the widget's id, or `{{{{{WIDGET_REF}emailField}}}}` with the widget's name (`name: 'emailField'` on it: a new widget has no id yet); a widget of the same page or component. For example `{}` and, in a condition, left `'{WIDGET_REF}emailField'`. The files write the id back.\n\n",
        dart_of(&Action::UpdateAppState { variable: "userEmail".into(), op: StateOp::Set, value: format!("{{{{{WIDGET_REF}emailField}}}}"), index: String::new() })));
    out.push_str("### Conditions (Conditional, Loop)\n\n");
    out.push_str(&format!("`{}`: left is a variable's name (app state, page state, a constant; `base.field` for a field; `{WIDGET_REF}57` for a widget's value), right the value compared, as text ('' when op needs none). op: {}. extra: more conditions, all of them true (or any of them, with 'any': true): `{}`.\n\n",
        dart_of(&cond("count", CondOp::Greater, "0")),
        CondOp::ALL.iter().map(|o| format!("'{o:?}'")).collect::<Vec<_>>().join(", "),
        dart_of(&Condition { extra: vec![cond("isAdmin", CondOp::IsTrue, "")], any: true, ..cond("isLoggedIn", CondOp::IsFalse, "") })));
    out.push_str("### The catalogue (`{'Do': {'kind': …, 'params': {…}}}`)\n\nEvery action of the builder: `kind (label): param: what = 'default'`. Every param is text ('300', 'true', '12' for an id; {{name}} inserts a variable); one left out takes its default. `→ {{x}}`: its result, which the actions after it read as {{x}} ('output' renames it). 'disabled': true turns an action off.\n");
    let mut category = "";
    for d in crate::action::CATALOG {
        if d.category != category {
            category = d.category;
            out.push_str(&format!("\n{category}:\n"));
        }
        out.push_str(&catalogue_line(d));
        out.push('\n');
    }
    out
}

/// The On Reorder actions that move the item of the app state list `list` (crate::action::code_expr): Insert at Index at the new
/// index the item at the old one, then Remove from Index its old place (one further when it was after the new index).
pub fn reorder_example(list: &str) -> [Action; 2] {
    [
        Action::UpdateAppState { variable: list.into(), op: StateOp::InsertAtIndex, value: format!("{{{{= {list}[reorderableOldIndex]}}}}"), index: "{{reorderableNewIndex}}".into() },
        Action::UpdateAppState { variable: list.into(), op: StateOp::RemoveAtIndex, value: String::new(), index: "{{= reorderableOldIndex < reorderableNewIndex ? reorderableOldIndex : reorderableOldIndex + 1}}".into() },
    ]
}

fn binding(source: Source, name: &str, page: Option<u64>) -> Binding {
    Binding { page, ..Binding::new(source, name) }
}

/// The example of a binding, written as the files write it.
pub fn binding_example() -> String {
    dart_of(&binding(Source::PageState, "showDetails", Some(12)))
}

/// The example of an input (the value of a binding's args, a component instance's argument…).
pub fn input_example() -> String {
    dart_of(&Input::literal(VarType::Integer, "3"))
}

/// The example of generated children's settings (`inspector: {'dynamic': …}`).
pub fn dynamic_example() -> String {
    dart_of(&crate::editor::property::inspector::DynamicChildren { variable: "task".into(), value: Some(Binding::new(Source::AppState, "tasks")), max_items: 0 })
}

/// The example of a variable.
pub fn variable_example() -> String {
    dart_of(&Variable::new("count", VarType::Integer, "0"))
}

fn source_name(s: Source) -> String {
    format!("{s:?}")
}

pub fn bindings() -> String {
    let mut out = String::from("## Bindings: a prop set from a variable\n\n");
    out.push_str("A widget's `bindings` sets props from variables: a map from the prop's binding key to where its value comes from. get_schema gives each prop's key as \"bindable\" (a ListTile's title is 'text', its subtitle 'label'); every widget also has 'visible', 'width', 'height' and 'flex'. A key the widget doesn't have is refused: it would do nothing. The prop's own value stays as the fallback.\n\n```dart\n");
    out.push_str(&format!("Text(text: 'Guest', bindings: {{'text': {}}})\n", dart_of(&Binding::new(Source::AppState, "userName"))));
    out.push_str(&format!("Container(bindings: {{'visible': {}}})\n```\n\n", binding_example()));
    out.push_str("A binding: source and name, then as needed:\n- page: PageState / PageParameter: the page's id; ComponentState / ComponentParameter: the component's id; DynamicItem: the id of the widget generating the children (left out, FullApp sets it to the nearest one with that variable).\n- ty: the value's type when it isn't text, e.g. 'Integer' for a DynamicItem or WidgetState number.\n- operation: on a list or JSON value: 'Number of Items', 'Is Set and Not Empty', 'First Item', 'Last Item', 'Item at Index' (args: {'index': input}), 'Get JSON Field' (args: {'path': input}), 'To String'.\n");
    out.push_str(&format!("- args: inputs by name. An input is `{}`: ty, the value as text, and variable (null, or a binding instead of the value).\n\n", input_example()));
    out.push_str("Sources (name is):\n");
    let named: [(Source, &str); 12] = [
        (Source::AppState, "an app state variable"),
        (Source::PageState, "a page state variable (page: the page's id)"),
        (Source::PageParameter, "a page parameter (page: the page's id)"),
        (Source::ComponentParameter, "a parameter of the component the widget is in (page: the component's id)"),
        (Source::ComponentState, "a component state variable (page: the component's id)"),
        (Source::DynamicItem, "the item of generated children: the dynamic variable ('task'), its index ('taskIndex'), a field of a query's row ('task.title') — see dynamic"),
        (Source::Constant, "a constant of the project"),
        (Source::Environment, "an environment value"),
        (Source::WidgetState, "a widget's value: the widget's id ('57'), e.g. a TextField's text or a Switch's state (ty: its type)"),
        (Source::Global, "'Screen Width', 'Screen Height', 'Is Dark Mode', 'Current Time', 'Is User Logged In'…"),
        (Source::Conditional, "if / then / else: args 'if0', 'then0' (more pairs: 'if1', 'then1'…), 'else'"),
        (Source::CombineText, "texts joined: args 'text0', 'text1'…"),
    ];
    for (s, what) in named {
        out.push_str(&format!("- '{}': {what}\n", source_name(s)));
    }
    let rest: Vec<String> = variant_names::<Source>().into_iter().filter(|n| !named.iter().any(|(s, _)| source_name(*s) == *n)).collect();
    out.push_str(&format!("Also: {} (as the builder's Set from Variable menu has them).\n", quoted(&rest)));
    out
}

pub fn dynamic() -> String {
    let kinds: Vec<String> = variant_names::<crate::core::model::Kind>().into_iter()
        .filter(|k| serde_json::from_value::<crate::core::model::Kind>(json!(k)).is_ok_and(crate::editor::property::inspector::dynamic_supported)).collect();
    let mut out = String::from("## Generated (dynamic) children\n\n");
    out.push_str(&format!("{} can repeat their first child for each item of a list:\n\n```dart\nListView(\n  inspector: {{'dynamic': {}}},\n  children: [\n    Text(bindings: {{'text': {}}}),\n  ],\n)\n```\n\n",
        kinds.join(", "), dynamic_example(), dart_of(&Binding::new(Source::DynamicItem, "task"))));
    out.push_str("- variable: the item's name in the child (a Dart name of 2 letters or more); its index is `<variable>Index`.\n- value: a binding to a list: an app state list, a page state list, a query's rows ('BackendQuery').\n- max_items: show at most this many (left out: all).\n- The first child is the template, repeated: bind its props to the item with source 'DynamicItem' (see bindings). A ListView with reorderable: true needs generated children; its 'OnReorder' actions read {{reorderableOldIndex}} and {{reorderableNewIndex}} (moving the item: see 'actions', « Moving an item of a reorderable list »).\n");
    out
}

/// An animation as the files write it (`short_animations`).
fn animation_dart(a: &crate::core::model::Animation) -> String {
    let mut list = Value::Array(vec![serde_json::to_value(a).expect("an animation is JSON")]);
    super::short_animations(&mut list);
    super::inline(&list[0])
}

fn effect_with(effect: crate::core::model::Effect, trigger: crate::core::model::AnimTrigger, values: &[(&str, &str)], curve: Option<&str>) -> crate::core::model::Animation {
    let mut a = crate::editor::property::inspector::new_animation(effect, trigger);
    for (k, v) in values {
        let ty = if *k == "color" { VarType::Color } else { VarType::Double };
        a.settings.values.insert(k.to_string(), Input::literal(ty, *v));
    }
    if let Some(c) = curve { a.settings.curve = c.into(); }
    a
}

/// The example of an animation, written as the files write it.
pub fn animation_example() -> String {
    use crate::core::model::{AnimTrigger, Effect};
    animation_dart(&effect_with(Effect::Fade, AnimTrigger::OnPageLoad, &[("begin", "0.2")], None))
}

pub fn animations() -> String {
    use crate::core::model::{AnimTrigger, Effect};
    let triggers = super::animation_triggers();
    let mut out = String::from("## Animations\n\n");
    out.push_str(&format!("A widget's `animations` are its effects, each played when the page opens ('{}') or when an action starts it ('{}'); `{}` sets how they play, by trigger. A spinning loader:\n\n```dart\nIcon(\n  icon: 'refresh',\n",
        triggers[0], triggers[1], super::OPTIONS_ARG));
    let mut spin = effect_with(Effect::Rotate, AnimTrigger::OnPageLoad, &[], Some("Linear"));
    spin.duration_ms = 1200;
    out.push_str(&format!("  animations: [{}],\n  {}: {{'OnPageLoad': {{'looping': true}}}},\n)\n```\n\n", animation_dart(&spin), super::OPTIONS_ARG));
    out.push_str(&format!("An effect is `{}`: what is left out is a new effect's.\n", animation_example()));
    out.push_str(&format!("- trigger: {}. An '{}' effect plays when the catalogue's widget_animation action starts it: `{}`.\n", quoted(&triggers), triggers[1],
        dart_of(&Action::Do(call("widget_animation", &[("widget", "57"), ("action", "Start")])))));
    out.push_str("- delay_ms, duration_ms: whole milliseconds (left out: 0 and 600; 1000 for Shake).\n");
    out.push_str(&format!("- settings.curve: {} (left out: 'Ease In Out').\n", crate::editor::property::inspector::ANIMATION_CURVES.iter().map(|c| format!("'{c}'")).collect::<Vec<_>>().join(", ")));
    out.push_str("- settings.values: the effect's values by name, a number each (left out: its default); 'color' is a colour '#AARRGGBB'. A value may read a variable as a whole input: `{'ty': 'Double', 'value': '0', 'variable': {'source': 'PageState', 'name': 'angle'}}`.\n\n");
    out.push_str("Effects and their values (= default):\n");
    for effect in Effect::ALL {
        let a = crate::editor::property::inspector::new_animation(effect, AnimTrigger::OnPageLoad);
        let mut values: Vec<String> = crate::editor::property::inspector::animation_fields_for(&a).iter().map(|(k, label, d, min, max)| format!("{k} = {d} ({label}, {min} to {max})")).collect();
        if matches!(effect, Effect::Tint | Effect::Shimmer) {
            values.insert(0, format!("color = '{}'", crate::editor::property::animation::default_color(effect)));
        }
        out.push_str(&format!("- '{}': {}\n", serde_json::to_value(effect).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default(), values.join("; ")));
    }
    let options = serde_json::to_value(crate::editor::property::inspector::AnimationOptions::default()).expect("options are JSON");
    out.push_str(&format!("\n`{}`: for each trigger, the options that differ from a new widget's ({}):\n", super::OPTIONS_ARG,
        options.as_object().into_iter().flatten().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join(", ")));
    out.push_str("- looping: play again from the start, endlessly ('OnPageLoad');\n- reverse: play backwards once done; with looping, back and forth ('OnPageLoad');\n- hide_before: hidden until its first effect starts (with a delay);\n- apply_same: every effect takes the first one's duration and delay;\n- apply_initial: ('OnActionTrigger') show the effects' first state until the action starts them.\n");
    out
}

pub fn page() -> String {
    let mut template = serde_json::to_value(crate::core::model::Page::new("MyPage")).expect("a page is JSON");
    let o = template.as_object_mut().expect("a page is a map");
    o.remove("root");
    let fields: Vec<String> = o.keys().filter(|k| !["id", "name", "route"].contains(&k.as_str())).cloned().collect();
    let mut out = String::from("## A page's other fields\n\n");
    out.push_str("`Page(id:, name:, route:, root:)`. The app bar, the background, the floating button and resizeToAvoidBottomInset are the page's `root: Scaffold(appBar: AppBar(title: Text('…'), backgroundColor: …, foregroundColor: …, centerTitle: …, elevation: …, toolbarHeight: …, automaticallyImplyLeading: …), backgroundColor: …, floatingActionButton: FloatingActionButton(onPressed: () {}, child: Icon(Icons.add)), body: …)`, as the files write them (an app bar of its own height: `appBar: PreferredSize(preferredSize: Size.fromHeight(0), child: AppBar(…))`). The page's other fields, when they differ from a new page, are written under these names: ");
    out.push_str(&fields.join(", "));
    out.push_str(".\n\n");
    out.push_str(&format!("- params: the page's parameters, a list of variables (see variables): `params: [{}]`. Read them with a binding {{'source': 'PageParameter', 'name': …, 'page': <page id>}}.\n", dart_of(&Variable::new("productId", VarType::String, ""))));
    out.push_str(&format!("- state: the page's state variables, same form; change one with `{}`.\n", dart_of(&Action::Do(call("update_page_state", &[("variable", "selected"), ("op", "Set Value"), ("value", "2")])))));
    out.push_str(&format!("- on_load: actions run when the page opens (see actions): `on_load: [{}]`.\n", dart_of(&Action::UpdateAppState { variable: "visits".into(), op: StateOp::Increment, value: "1".into(), index: String::new() })));
    out.push_str(&format!("- app_bar: what the Scaffold's AppBar says, also accepted as a map: `{}`.\n", dart_of(&crate::core::model::AppBar::default())));
    out.push_str("- nav_item: the page's item in the bottom navigation bar (null: not in it); the bar itself is the project's show_nav_bar setting (project.json).\n");
    out.push_str("- bindings: the page's own settings set from variables (background…), as a widget's (see bindings).\n");
    out
}

pub fn components() -> String {
    let mut out = String::from("## Components\n\n");
    out.push_str("A component file is `Component(id:, name:, params: [ … ], state: [ … ], root: …)`. params are its parameters and state its state variables, lists of variables (see variables); a parameter of type 'ChildWidget' is a slot for a widget, 'Action' a callback.\n\n```dart\nfinal destinationCard = Component(\n  name: 'DestinationCard',\n");
    out.push_str(&format!("  params: [{}, {}],\n", dart_of(&Variable::new("title", VarType::String, "")), dart_of(&Variable::new("nights", VarType::Integer, "1"))));
    out.push_str(&format!("  root: Column(children: [Text(bindings: {{'text': {}}})]),\n);\n```\n\n", dart_of(&Binding::new(Source::ComponentParameter, "title"))));
    out.push_str("Inside the component, read a parameter with source 'ComponentParameter' (page: the component's id, or left out) and change its state with the catalogue's update_component_state.\n\n");
    out.push_str("An instance is a ComponentRef: `component:` is the component's id (or its name, for one just made), `arguments:` the values it gives the parameters, by name:\n\n```dart\n");
    out.push_str(&format!("ComponentRef(component: 'DestinationCard', arguments: {{'title': 'Alpine lodge', 'nights': '5', 'image': {}}})\n```\n\n", dart_of(&Binding::new(Source::AppState, "coverImage"))));
    out.push_str(&format!("An argument is the value as text (or a number, true, a list), a binding (the value of a variable), or a whole input (`{}`). A parameter given no argument takes its default. (`parameters:` holds the values an import left, as text; arguments win over them.) A ChildWidget parameter is filled by the instance's PlaceholderWidget child named after it.\n", input_example()));
    out
}

pub fn variables() -> String {
    let mut out = String::from("## Variables\n\n");
    out.push_str(&format!("A variable (page params and state, component params and state, data type fields; app state too, with the MCP tool update_app_state) is `{}`.\n", variable_example()));
    out.push_str("- ty: its type; is_list: a list of them; default: its first value as text ('0', 'true', 'Hello'; a list's as JSON text '[\"a\",\"b\"]'); persisted: kept between launches (app state only).\n- data_type: for 'DataType', the data type's name; for 'Enum', the enum's name.\n- Left out in the Dart files: is_list false, default '', persisted false.\n");
    out.push_str(&format!("Types: {}.\n", quoted(&variant_names::<VarType>())));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::{Page, Project};

    /// A value written in Dart, read as the files are.
    fn read_value<T: serde::de::DeserializeOwned>(text: &str) -> T {
        let call = super::super::parse::Parser::new(&format!("X(v: {text})")).unwrap().file("X").unwrap();
        let v = super::super::expr_json(&call.args[0].value).unwrap_or_else(|| panic!("{text}"));
        serde_json::from_value(v).unwrap_or_else(|e| panic!("{text}: {e}"))
    }

    /// Each variant serde knows has its example (`covers` makes a new one a compile error; this checks the names).
    #[test]
    fn every_action_variant_is_described() {
        let described: Vec<String> = action_examples().iter().map(|(a, _)| action_variant(a)).collect();
        let all = variant_names::<Action>();
        assert!(all.len() >= 16, "{all:?}");
        assert_eq!(described, all);
        // The enums listed come from the model: all their variants, in the files' spelling.
        // The gestures, then the callbacks (`Callback(n)`) and the shortcuts (`OnShortcut(n)`), not gestures: not in ALL.
        assert_eq!(Trigger::ALL.iter().map(|t| format!("{t:?}")).chain(["Callback".to_string(), "OnShortcut".to_string()]).collect::<Vec<_>>(), variant_names::<Trigger>());
        assert_eq!(CondOp::ALL.iter().map(|t| format!("{t:?}")).collect::<Vec<_>>(), variant_names::<CondOp>());
        assert_eq!(StateOp::ALL.iter().map(|t| format!("{t:?}")).collect::<Vec<_>>(), variant_names::<StateOp>());
        let mut sources: Vec<String> = Source::ALL.iter().map(|s| format!("{s:?}")).collect();
        sources.sort();
        let mut serde_sources = variant_names::<Source>();
        serde_sources.sort();
        assert_eq!(sources, serde_sources);
        // Every catalogue action is in the actions topic, and every action variant's example.
        let text = actions();
        for d in crate::action::CATALOG {
            assert!(text.contains(&format!("- {} ({})", d.id, d.label)), "{}", d.id);
        }
        for (a, _) in action_examples() {
            assert!(text.contains(&dart_of(&a)), "{a:?}");
        }
    }

    /// Every example of every topic is a Dart value the reader takes: each page of examples reads back.
    #[test]
    fn every_example_reads_back() {
        let mut p = Project::blank("Formats");
        p.app_state.push(Variable::new("count", VarType::Integer, "0"));
        let mut page = Page::new("Target");
        page.id = 12;
        p.pages.push(page);
        let mut actions = vec![];
        for (a, _) in action_examples() {
            let back: Action = read_value(&dart_of(&a));
            assert_eq!(back, a);
            actions.push(dart_of(&a));
        }
        // All of them in one flow of a widget, and as a page's on_load.
        let text = format!("Page(name: 'Examples', on_load: [{}], root: Column(children: [Button(text: 'Go', flows: [{{'trigger': 'OnTap', 'actions': [{}]}}])]))", actions.join(", "), actions.join(", "));
        let (read, _) = crate::ai::dsl::page_from_dart(&text, &p, None).unwrap_or_else(|e| panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
        assert_eq!(read.on_load.len(), action_examples().len());
        assert_eq!(read.root.children[0].flows[0].actions, read.on_load);
        let b: Binding = read_value(&binding_example());
        assert_eq!(b.page, Some(12));
        let _: Input = read_value(&input_example());
        let _: crate::editor::property::inspector::DynamicChildren = read_value(&dynamic_example());
        let _: Variable = read_value(&variable_example());
        let _: crate::core::model::AppBar = read_value(&dart_of(&crate::core::model::AppBar::default()));
        // The animations' examples, on a widget.
        let text = format!("Page(name: 'Moving', root: Column(children: [Text(animations: [{}], {}: {{'OnPageLoad': {{'looping': true}}}})]))", animation_example(), super::super::OPTIONS_ARG);
        let (moving, _) = crate::ai::dsl::page_from_dart(&text, &p, None).unwrap_or_else(|e| panic!("{}", e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
        assert_eq!(moving.root.children[0].animations[0].settings.values["begin"].value, "0.2");
        assert!(moving.root.children[0].inspector.animation_options[0].looping);
        assert!(animations().contains(&animation_example()));
        // Every topic is there, and the index names them all.
        for (name, _) in TOPICS {
            assert!(topic(name).is_some_and(|t| t.starts_with("## ")), "{name}");
            assert!(index().contains(&format!("- {name}: ")));
        }
        assert!(all().contains("## Generated (dynamic) children") && topic("bogus").is_none());
    }
}
