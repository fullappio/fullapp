use crate::core::bindings::BindingDart;
use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, WidgetProps};
use serde_json::json;
use super::{PropSpec, PropType, SpecValue, WidgetSpec, from, set_spec_lines, spec_lines, spec_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::ConditionalBuilder,
    label: "ConditionalBuilder",
    new: new_props,
    children: new_children,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &["spec.cb_branches"],
    description: "Shows one of its children: the first while condition (a Boolean app state variable) holds, else the next for the first of elseIfConditions that holds, else the last (ELSE). One child per condition, then the ELSE child; the panel keeps that many (spec \"cb_branches\").",
    props: &PROPS,
    rules: |_, n| {
        let mut v = vec![];
        if n.props.label().trim().is_empty() { v.push((2, "Widget Configuration: ConditionalBuilder condition is not set.".into())); }
        if n.children.first().is_none_or(|c| c.kind == Kind::PlaceholderWidget && c.children.is_empty()) { v.push((2, "Widget Configuration: ConditionalBuilder branch widget is empty.".into())); }
        v
    },
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e98c}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fill;
    *p.label_mut() = String::new();
}

fn new_children() -> Vec<crate::core::model::Node> {
    #[allow(unused_imports)]
    use crate::core::model::*;
    vec![Node::new(Kind::PlaceholderWidget), Node::new(Kind::PlaceholderWidget)]
}

static PROPS: [PropSpec; 3] = [
    PropSpec { name: "condition", label: "First Condition", ty: PropType::Text, optional: false, help: "the Boolean app state variable of the first branch (IF); \"\": always true",
        binding: Some("condition"), fields: &["label"], get: |p| json!(p.label()), set: |p, v| { *p.label_mut() = from("condition", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "elseIfConditions", label: "Else If", ty: PropType::Object, optional: true,
        help: "the Else If conditions in order, each a Boolean app state variable (\"\": always true); null: none", binding: None, fields: &["spec.else_if"],
        get: |p| spec_lines(p, "else_if"), set: |p, v| set_spec_lines(p, "else_if", "elseIfConditions", v), ff: None, dart: None },
    spec_prop!("shownBranch", "Show in UI Builder", PropType::Integer, SpecValue::Number, "cb_show", None,
        "the branch the editor's canvas shows, 0 for the first (the ELSE branch is the last); null: the first; not exported"),
];

pub(crate) fn else_branch(conditions: usize, children: usize) -> usize {
    conditions.max(children.saturating_sub(1))
}

pub(crate) fn condition_key(i: usize) -> String {
    if i == 0 { "condition".into() } else { format!("condition@{i}") }
}

pub(crate) fn conditions(p: &WidgetProps) -> Vec<String> {
    std::iter::once(p.label().clone()).chain(p.spec.get("else_if").into_iter().flat_map(|s| s.split('\n').map(str::to_string))).collect()
}

pub fn fit_branches(n: &mut Node) {
    let want: usize = n.props.spec.get("cb_branches").and_then(|v| v.parse().ok()).unwrap_or(2);
    if let Some(i) = n.props.spec.remove("cb_remove").and_then(|v| v.parse::<usize>().ok()) { if i < n.children.len() && n.children.len() > want { n.children.remove(i); } }
    if n.props.spec.remove("cb_add").is_some() && want >= 2 && n.children.len() >= want { n.children.insert(want - 2, Node::new(Kind::PlaceholderWidget)); }
    while n.children.len() < want { let at = if n.children.len() >= 2 { n.children.len() - 1 } else { n.children.len() }; n.children.insert(at, Node::new(Kind::PlaceholderWidget)); }
}

fn condition_dart(project: &crate::core::model::Project, name: &str) -> String {
    use crate::core::bindings::{Binding, Source};
    let has = |vars: &[crate::core::model::Variable]| vars.iter().any(|v| v.name == name);
    let env = name.strip_prefix("env.").filter(|e| project.env_values.iter().any(|v| v.name == *e && !v.private));
    let binding = if has(&project.app_state) { Binding::new(Source::AppState, name) }
        else if has(&project.constants) { Binding::new(Source::Constant, name) }
        else if project.pages.iter().any(|p| has(&p.state)) { Binding::new(Source::PageState, name) }
        else if let Some(e) = env { Binding::new(Source::Environment, e) }
        else if name == "condition" { return "false".into() }
        else { Binding::new(Source::AppState, name) };
    binding.dart(project)
}

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let conditions = conditions(&n.props);
    let else_index = else_branch(conditions.len(), n.children.len());
    let branches = g.block(ind + 1, |g, at| {
        for i in (0..conditions.len()).chain([else_index]) {
            match n.children.get(i) {
                Some(c) => g.node(c, at),
                None => g.line(at, "const SizedBox(),"),
            }
        }
    });
    let mut pick = format!("{}", conditions.len());
    for (i, c) in conditions.iter().enumerate().rev() {
        if let Some(value) = crate::core::bindings::dart_value(g.project, &n.props, &condition_key(i)) {
            pick = format!("({value}) == true ? {i} : {pick}");
            continue;
        }
        pick = if c.is_empty() { i.to_string() } else { format!("{} ? {i} : {pick}", condition_dart(g.project, c)) };
    }
    Call::picked(branches, pick)
}
