pub use fullapp_build_core::action::code_expr::*;
#[cfg(test)]
use std::collections::HashMap;

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    fn reorder_project() -> (crate::core::model::Project, u64) {
        use crate::core::model::{ActionFlow, Kind, Node, Project, Trigger, VarType, Variable};
        let mut p = Project::blank("Reorder");
        let mut tasks = Variable::new("tasks", VarType::String, "Wash, Cook, Read");
        tasks.is_list = true;
        p.app_state.push(tasks);
        let mut list = Node::new(Kind::ListView);
        list.props.list_view_mut().reorderable = true;
        list.props.height_mode = crate::core::model::SizeMode::Fixed;
        list.props.height = 300.0;
        list.children = vec![Node::new(Kind::Text)];
        list.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: "task".into(), value: Some(crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "tasks")), max_items: 0 });
        list.flows.push(ActionFlow { trigger: Trigger::OnReorder, actions: crate::ai::dsl::formats::reorder_example("tasks").to_vec() });
        let list_id = list.id;
        p.pages[0].root.children.push(list);
        (p, list_id)
    }

    #[test]
    #[ignore = "writes a project for flutter analyze (FULLAPP_T2_OUT)"]
    fn reorder_t2_project() {
        let out = std::env::var("FULLAPP_T2_OUT").expect("FULLAPP_T2_OUT=<file.json>");
        std::fs::write(out, crate::core::model::project_to_json(&reorder_project().0)).unwrap();
    }

    #[test]
    fn a_reorderable_list_moves_its_item_with_update_app_state() {
        use crate::core::model::{Action, VarType};
        let (mut p, list_id) = reorder_project();
        let code = crate::export::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("appState.tasks = appState.tasks.toList()..insert(reorderableNewIndex, appState.tasks[reorderableOldIndex]);"), "{code}");
        assert!(code.contains("appState.tasks = appState.tasks.toList()..removeAt(((reorderableOldIndex < reorderableNewIndex) ? reorderableOldIndex : (reorderableOldIndex + 1)));"), "{code}");
        assert!(crate::core::diagnostics::of_project(&p).iter().all(|d| !d.message.contains("code expression")));
        let moved = |old: usize, new: usize| {
            let mut vars: HashMap<String, String> = HashMap::new();
            vars.insert("tasks".into(), r#"["a","b","c","d"]"#.into());
            vars.insert("reorderableOldIndex".into(), old.to_string());
            vars.insert("reorderableNewIndex".into(), new.to_string());
            for a in crate::ai::dsl::formats::reorder_example("tasks") {
                let Action::UpdateAppState { op, value, index, .. } = a else { unreachable!() };
                let cur = vars["tasks"].clone();
                let next = crate::action::list_update(&cur, VarType::String, op, &crate::studio::resolve_vars(&value, &vars), &crate::studio::resolve_vars(&index, &vars));
                vars.insert("tasks".into(), next);
            }
            vars["tasks"].clone()
        };
        assert_eq!(moved(0, 3), r#"["b","c","a","d"]"#);
        assert_eq!(moved(3, 1), r#"["a","d","b","c"]"#);
        assert_eq!(moved(1, 1), r#"["a","b","c","d"]"#);
        let Action::UpdateAppState { index, .. } = &mut p.pages[0].root.find_mut(list_id).unwrap().flows[0].actions[1] else { unreachable!() };
        *index = "{{= reorderableOldIndex +}}".into();
        let d = crate::core::diagnostics::of_project(&p);
        assert!(d.iter().any(|d| d.blocks_export && d.at == Some((p.pages[0].id, list_id)) && d.message == "code expression {{= reorderableOldIndex +}}: expected a value at the end"), "{:?}", d.iter().map(|d| &d.message).collect::<Vec<_>>());
    }

    #[test]
    fn expressions_are_read_written_and_computed() {
        let e = parse("reorderableOldIndex < reorderableNewIndex ? reorderableOldIndex : reorderableOldIndex + 1").unwrap();
        let name = |n: &str| if n == "tasks" { "AppState().tasks".to_string() } else { n.to_string() };
        assert_eq!(dart(&e, &name), "((reorderableOldIndex < reorderableNewIndex) ? reorderableOldIndex : (reorderableOldIndex + 1))");
        let v = vars(&[("reorderableOldIndex", "3"), ("reorderableNewIndex", "1"), ("tasks", r#"["a","b","c","d"]"#)]);
        assert_eq!(eval(&e, &v).as_deref(), Some("4"));
        let item = parse("tasks[reorderableOldIndex]").unwrap();
        assert_eq!(dart(&item, &name), "AppState().tasks[reorderableOldIndex]");
        assert_eq!(eval(&item, &v).as_deref(), Some("d"));
        assert_eq!(eval(&parse("tasks.length - 1").unwrap(), &v).as_deref(), Some("3"));
        assert_eq!(eval(&parse("'n' + tasks.length").unwrap(), &v).as_deref(), Some("n4"));
        assert_eq!(eval(&parse("!(1 > 2) && true").unwrap(), &v).as_deref(), Some("true"));
        assert_eq!(dart(&parse("user.name").unwrap(), &|n: &str| format!("<{n}>")), "<user.name>");
        assert_eq!(parse("f(1, 2)").unwrap_err(), ", isn't part of a code expression (no calls)");
        assert_eq!(parse("a +").unwrap_err(), "expected a value at the end");
        assert_eq!(parse("a b").unwrap_err(), "unexpected b");
        assert_eq!(parse("tasks[1").unwrap_err(), "expected ] at the end");
        assert!(error("1 # 2").unwrap().contains("# isn't part of a code expression"));
    }

    #[test]
    fn list_operations_are_computed_and_written() {
        let items = r#"[{"id":1,"name":"b","type":"x","tags":["a"]},{"id":2,"name":"a","type":"y","tags":[]},{"id":1,"name":"c","type":"x","tags":["a"]}]"#;
        let v = vars(&[("items", items), ("menu", "x"), ("mine", "[1]")]);
        let names = |code: &str| {
            let out = eval(&parse(code).unwrap(), &v).unwrap();
            serde_json::from_str::<Vec<serde_json::Value>>(&out).unwrap().iter().map(|i| i["name"].as_str().unwrap().to_string()).collect::<Vec<_>>().join(",")
        };
        assert_eq!(names("items.where(e => e.type == menu)"), "b,c");
        assert_eq!(names("items.sortBy(e => e.name)"), "a,b,c");
        assert_eq!(names("items.sortByDesc(e => e.name)"), "c,b,a");
        assert_eq!(names("items.uniqueBy(e => e.id)"), "b,a");
        assert_eq!(names("items.where(e => mine.contains(e.id))"), "b,c");
        assert_eq!(names("items.where(e => e.tags.contains('a')).sortBy(e => e.name)"), "b,c");
        assert_eq!(names("(menu == 'all') ? items : items.where(e => (e.type == menu))"), "b,c");
        let dart = dart_dynamic(&parse("items.uniqueBy(e => e.id).where(e => mine.contains(e.id)).sortBy(e => e.name)").unwrap());
        for part in ["seen.add(", ".where((e) =>", ".contains(", "..sort("] { assert!(dart.contains(part), "{dart}"); }
    }
}
