use crate::core::model::*;
use crate::core::project_setting as setting;

pub fn nav_bar_contract(c: &Component) -> Vec<String> {
    let params = &c.root.inspector.component_parameters;
    let mut problems = Vec::new();
    match params.iter().find(|v| v.name == "selectedIndex") {
        None => problems.push("missing parameter `selectedIndex`".to_string()),
        Some(v) => {
            if v.ty != VarType::Integer || v.is_list { problems.push("parameter `selectedIndex` must be Integer".into()); }
            if !v.required { problems.push("parameter `selectedIndex` must be non-nullable".into()); }
        }
    }
    match params.iter().find(|v| v.name == "onItemTapped") {
        None => problems.push("missing parameter `onItemTapped`".to_string()),
        Some(v) if v.ty != VarType::Action => problems.push("parameter `onItemTapped` must be an Action".into()),
        Some(v) => {
            if !v.required { problems.push("parameter `onItemTapped` must be non-nullable".into()); }
            match v.action_args.as_slice() {
                [arg] => {
                    if arg.ty != VarType::Integer || arg.is_list { problems.push("parameter `onItemTapped`'s argument must be Integer".into()); }
                    if !arg.required { problems.push("parameter `onItemTapped`'s argument must be non-nullable".into()); }
                }
                _ => problems.push("parameter `onItemTapped` must take exactly one Integer argument".into()),
            }
        }
    }
    let extra: Vec<&str> = params.iter()
        .filter(|v| v.required && v.ty != VarType::ChildWidget && !matches!(v.name.as_str(), "selectedIndex" | "onItemTapped"))
        .map(|v| v.name.as_str()).collect();
    if !extra.is_empty() { problems.push(format!("extra required parameters not allowed: {}", extra.join(", "))); }
    let slots: Vec<&str> = params.iter().filter(|v| v.required && v.ty == VarType::ChildWidget).map(|v| v.name.as_str()).collect();
    if !slots.is_empty() { problems.push(format!("required child slots not allowed: {}", slots.join(", "))); }
    problems
}

pub fn nav_bar_component(project: &Project) -> Option<&Component> {
    if setting::navbar::STYLE.get(project) != "Custom Nav Bar Component" { return None; }
    let id: u64 = setting::navbar::COMPONENT.get(project).parse().ok()?;
    project.components.iter().find(|c| c.id == id).filter(|c| nav_bar_contract(c).is_empty())
}

pub fn create_nav_bar_component(project: &mut Project) -> Result<u64, String> {
    use crate::core::bindings::{Binding, Input, Source};
    let pages: Vec<(String, String)> = crate::setting::visual::nav_pages(project).iter()
        .filter_map(|p| p.nav_item.as_ref().map(|i| (i.icon.clone(), i.label.clone()))).collect();
    if pages.is_empty() { return Err("no Nav Bar pages".into()); }
    let id = new_id();
    let mut name = "NavBar".to_string();
    let mut n = 1;
    while project.components.iter().any(|c| c.name == name) { n += 1; name = format!("NavBar{n}"); }
    let selected = crate::setting::visual::color(project, &setting::navbar::SELECTED, "#4B39EF").to_srgba_unmultiplied();
    let unselected = crate::setting::visual::color(project, &setting::navbar::UNSELECTED, "#57636C").to_srgba_unmultiplied();
    let hex = |c: [u8; 4]| format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]);
    let tint = |i: usize| {
        let mut parameter = Binding::new(Source::ComponentParameter, "selectedIndex");
        parameter.page = Some(id);
        let mut comparison = Binding::new(Source::CustomExpression, "__comparison");
        comparison.args.insert("left".into(), Input { ty: VarType::Integer, value: "0".into(), variable: Some(Box::new(parameter)) });
        comparison.args.insert("operator".into(), Input::literal(VarType::String, "=="));
        comparison.args.insert("right".into(), Input::literal(VarType::Integer, i.to_string()));
        let mut conditional = Binding::new(Source::Conditional, "Conditional Value");
        conditional.ty = Some(VarType::Color);
        conditional.args.insert("if0".into(), Input { ty: VarType::Boolean, value: "false".into(), variable: Some(Box::new(comparison)) });
        conditional.args.insert("then0".into(), Input::literal(VarType::Color, hex(selected)));
        conditional.args.insert("else".into(), Input::literal(VarType::Color, hex(unselected)));
        conditional
    };
    let tabs: Vec<Node> = pages.iter().enumerate().map(|(i, (icon, label))| {
        let mut call = crate::action::new_call(crate::action::def("execute_callback").expect("execute_callback"));
        call.params.insert("name".into(), "onItemTapped".into());
        call.params.insert("arg:index".into(), i.to_string());
        let mut icon_node = Node::new(Kind::Icon).with(|p| { *p.icon_mut() = icon.clone(); *p.icon_size_mut() = 24.0; });
        icon_node.props.bindings.insert("color".into(), tint(i));
        let mut text = Node::new(Kind::Text).with(|p| { *p.text_mut() = label.clone(); *p.style_mut() = "Label Small".into(); *p.font_size_mut() = 12.0; });
        text.props.bindings.insert("color".into(), tint(i));
        let mut tab = Node::new(Kind::Column).with(|p| { p.flex = 0; p.padding = [12.0, 8.0, 12.0, 8.0]; *p.main_axis_mut() = MainAxis::Center; *p.cross_axis_mut() = CrossAxis::Center; }).kids(vec![icon_node, text]);
        crate::widget::field::write(&mut tab.props, "mainAxisSize", crate::core::bindings::Input::literal(VarType::String, "min"));
        tab.on_tap(Action::Do(call))
    }).collect();
    let row = Node::new(Kind::Row).with(|p| { *p.main_axis_mut() = MainAxis::SpaceAround; *p.cross_axis_mut() = CrossAxis::Center; }).kids(tabs);
    let root = Node::new(Kind::Container).with(|p| { *p.fill_mut() = ColorRef::theme("Secondary Background"); p.width_mode = SizeMode::Fill; p.height_mode = SizeMode::Auto; }).kids(vec![row]);
    let mut component = Component { id, name, root };
    let mut index = Variable::new("selectedIndex", VarType::Integer, "0");
    index.required = true;
    let mut tapped = Variable::new("onItemTapped", VarType::Action, "");
    tapped.required = true;
    let mut arg = Variable::new("index", VarType::Integer, "");
    arg.required = true;
    tapped.action_args.push(arg);
    component.root.inspector.component_parameters = vec![index, tapped];
    let problems = nav_bar_contract(&component);
    if !problems.is_empty() { return Err(problems.join(", ")); }
    project.components.push(component);
    setting::navbar::COMPONENT.set(project, id.to_string());
    Ok(id)
}


pub fn nav_component_sides(project: &Project, key: &setting::Key) -> [f32; 4] {
    let mut sides = [0.0; 4];
    for (i, v) in key.get(project).split(',').take(4).enumerate() {
        sides[i] = v.trim().parse::<f32>().ok().filter(|v| v.is_finite()).unwrap_or(0.0);
    }
    sides
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_nav_bar_component_follows_the_contract_and_exports() {
        let mut p = Project::blank("Nav Component");
        p.pages[0].nav_item = Some(NavItem { label: "Home".into(), icon: "home".into() });
        let mut second = Page::new("SavedPage");
        second.nav_item = Some(NavItem { label: "Saved".into(), icon: "favorite".into() });
        p.pages.push(second);
        p.show_nav_bar = true;
        setting::navbar::STYLE.set(&mut p, "Custom Nav Bar Component");
        let empty = Component { id: new_id(), name: "Plain".into(), root: Node::new(Kind::Column) };
        assert_eq!(nav_bar_contract(&empty), ["missing parameter `selectedIndex`", "missing parameter `onItemTapped`"]);
        let mut wrong = empty.clone();
        let mut index = Variable::new("selectedIndex", VarType::String, "");
        index.required = false;
        let mut extra = Variable::new("title", VarType::String, "");
        extra.required = true;
        let mut slot = Variable::new("body", VarType::ChildWidget, "");
        slot.required = true;
        let mut tapped = Variable::new("onItemTapped", VarType::Action, "");
        tapped.action_args = vec![Variable::new("a", VarType::Integer, ""), Variable::new("b", VarType::Integer, "")];
        wrong.root.inspector.component_parameters = vec![index, tapped, extra, slot];
        assert_eq!(nav_bar_contract(&wrong), [
            "parameter `selectedIndex` must be Integer", "parameter `selectedIndex` must be non-nullable",
            "parameter `onItemTapped` must take exactly one Integer argument",
            "extra required parameters not allowed: title", "required child slots not allowed: body",
        ]);
        let id = create_nav_bar_component(&mut p).unwrap();
        assert_eq!(setting::navbar::COMPONENT.get(&p), id.to_string());
        let component = p.components.iter().find(|c| c.id == id).unwrap().clone();
        assert!(nav_bar_contract(&component).is_empty());
        assert_eq!(component.name, "NavBar");
        assert!(nav_bar_component(&p).is_some());
        let code = crate::export::codegen::widgets_component_file(&p, &component).text;
        assert!(code.contains("final Future Function(int index)? onItemTapped;"), "{code}");
        assert!(code.contains("await widget.onItemTapped?.call(0);"), "{code}");
        assert!(code.contains("await widget.onItemTapped?.call(1);"), "{code}");
        assert!(code.contains("widget.selectedIndex"), "{code}");
        let main = crate::export::codegen::main_file(&p).text;
        assert!(main.contains("NavBar(selectedIndex: tabs.keys.toList().indexOf(_currentPageName), onItemTapped: (i) async"), "{main}");
        assert!(main.contains("if (i < 0 || i >= tabs.length) return;"));
        let call = crate::action::new_call(crate::action::def("execute_callback").unwrap());
        assert!(crate::action::dart_lines(&call, &crate::export::codegen::Gen::new(&p))[0].starts_with("// Execute Callback"));
        setting::navbar::COMPONENT.set(&mut p, empty.id.to_string());
        assert!(nav_bar_component(&p).is_none());
        assert!(crate::export::codegen::main_file(&p).text.contains("BottomNavigationBar("));
    }
}

