//! The built-in project holding every widget and every action.

use super::*;

/// A project holding every widget and every action (used to check the export with a real Flutter SDK).
pub fn kitchen_sink() -> Project {
    let mut p = Project::blank("All Widgets");
    let custom_demo = crate::editor::code::custom::sample_project();
    p.custom_code = custom_demo.custom_code.clone();
    p.app_state.push(Variable::new("flag", VarType::Boolean, "true"));
    p.app_state.push(Variable::new("count", VarType::Integer, "0"));
    let comp = Component { id: new_id(), name: "SheetBody".into(), root: Node::new(Kind::Column).kids(vec![Node::new(Kind::Text)]) };
    let comp_id = comp.id;
    p.components.push(comp);
    let mut seen = std::collections::HashSet::new();
    let mut list = Node::new(Kind::Column);
    for cat in PALETTE {
        for k in cat.kinds {
            if seen.insert(*k) {
                let mut node = Node::new(*k);
                if *k == Kind::CustomWidget { node.props = custom_demo.pages[0].root.children[1].props.clone(); }
                list.children.push(node);
            }
        }
    }
    // The settings whose generated code only appears once set: a searchable multi-select menu
    // with a focus border and an offset, a Classic date-range calendar, a chart with axis names,
    // labels and a legend, and a bar chart.
    let with = |k: Kind, settings: &[(&str, &str)]| {
        let mut node = Node::new(k);
        for (key, value) in settings { node.props.spec.insert((*key).into(), (*value).into()); }
        node
    };
    list.children.push(with(Kind::DropDown, &[("multi", "true"), ("search", "true"), ("focus_border", "#e53935ff"), ("offset_x", "4"), ("offset_y", "8"), ("max_h", "240")]));
    list.children.push(with(Kind::DropDown, &[("focus_border", "#e53935ff"), ("offset_y", "8")]));
    list.children.push(with(Kind::Calendar, &[("style", "Material"), ("selection", "Date Range"), ("months", "2"), ("fixed", "true")]));
    list.children.push(with(Kind::Chart, &[("x_title", "Month"), ("y_title", "Sales"), ("x_labels", "true"), ("y_labels", "true"), ("x_title_size", "16"), ("legend_on", "true"), ("legend", "2026"), ("grid", "true"), ("border", "true")]));
    list.children.push(with(Kind::Chart, &[("type", "Bar"), ("legend_on", "true"), ("legend", "Bars")]));
    let page_id = p.pages[0].id;
    let mut calls: Vec<Action> = crate::action::CATALOG
        .iter()
        .map(|d| {
            let mut c = crate::action::new_call(d);
            if c.params.contains_key("page") {
                c.params.insert("page".into(), page_id.to_string());
            }
            if c.params.contains_key("component") {
                c.params.insert("component".into(), comp_id.to_string());
            }
            if c.kind == "update_app_state" {
                c.params.insert("variable".into(), "count".into());
                c.params.insert("op".into(), "Increment Value".into());
            }
            if c.kind == "custom_action" {
                c.params.insert("name".into(), "uppercaseMessage".into());
                c.params.insert("arg:message".into(), "All widgets".into());
            }
            if c.kind == "custom_function" {
                c.params.insert("name".into(), "greeting".into());
                c.params.insert("arg:name".into(), "Ada".into());
            }
            if c.kind.starts_with("update_page_state") || c.kind.starts_with("update_component_state") {
                c.params.insert("variable".into(), "pageCount".into());
                c.params.insert("op".into(), "Increment Value".into());
            }
            Action::Do(c)
        })
        .collect();
    calls.push(Action::Conditional {
        condition: Condition { left: "flag".into(), op: CondOp::IsTrue, right: String::new(), extra: vec![Condition { left: "count".into(), op: CondOp::Greater, right: "1".into(), ..Default::default() }], any: true },
        then: vec![Action::NavigateBack],
        else_ifs: vec![ElseIf { condition: Condition { left: "count".into(), op: CondOp::Equal, right: "0".into(), ..Default::default() }, actions: vec![Action::Wait { millis: 10 }] }],
        otherwise: vec![Action::Terminate],
    });
    calls.push(Action::Loop { condition: Condition { left: "count".into(), op: CondOp::Less, right: "3".into(), ..Default::default() }, body: vec![Action::LoopBreak] });
    calls.push(Action::Parallel { branches: vec![vec![Action::Wait { millis: 1 }], vec![]] });
    calls.push(Action::TryCatch { body: vec![Action::Wait { millis: 1 }], catch: vec![] });
    let mut button = Node::new(Kind::Button);
    button.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: calls });
    list.children.push(button);
    let pg = &mut p.pages[0];
    pg.state.push(Variable::new("pageCount", VarType::Integer, "0"));
    pg.drawer = true;
    pg.end_drawer = true;
    pg.fab = Some("add".into());
    pg.root = Node::new(Kind::ListView).kids(vec![list]);
    crate::editor::data::schema::fill_sample(&mut p);
    p.test_parameters.push(crate::editor::data::schema::KeyValue { key: "email".into(), value: "shared@example.com".into() });
    p
}
