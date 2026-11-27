use super::*;

#[test]
fn the_persons_changes_during_a_turn_are_kept() {
    let base = crate::export::codegen::kitchen_sink();
    let mut person = base.clone();
    person.pages[0].name = "Renamed by the person".into();
    let mut agent = base.clone();
    agent.pages.push(crate::core::model::Page::new("AddedByAgent"));
    let (merged, was_merged) = merge_agent(Some(&base), &person, &agent).unwrap();
    assert!(was_merged);
    assert_eq!(merged.pages[0].name, "Renamed by the person");
    assert!(merged.pages.iter().any(|p| p.name == "AddedByAgent"));
}

#[test]
fn the_same_value_changed_by_both_is_a_conflict() {
    let base = crate::export::codegen::kitchen_sink();
    let mut person = base.clone();
    person.pages[0].name = "Person".into();
    let mut agent = base.clone();
    agent.pages[0].name = "Agent".into();
    let at = merge_agent(Some(&base), &person, &agent).unwrap_err();
    assert!(at.contains("name"), "{at}");
}

#[test]
fn without_changes_from_the_person_the_agents_project_is_taken() {
    let base = crate::export::codegen::kitchen_sink();
    let mut agent = base.clone();
    agent.pages[0].name = "Agent".into();
    let (merged, was_merged) = merge_agent(Some(&base), &base, &agent).unwrap();
    assert!(!was_merged);
    assert_eq!(merged, agent);
}
