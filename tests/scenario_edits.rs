use serde_json::{Value, json};
use std::collections::BTreeMap;

fn files() -> BTreeMap<String, String> {
    BTreeMap::from([(
        "example.k".into(),
        include_str!("../docs/examples/task-scenario.k").into(),
    )])
}
fn apply(files: &BTreeMap<String, String>, change: Value) -> Result<Value, String> {
    sysgraf::scenario_edits::apply(
        serde_json::from_value(json!({"files": files, "change": change})).unwrap(),
    )
}
#[test]
fn creates_reused_occurrence_and_transition_without_changing_shared_concepts() {
    let original = files();
    let mut expected = sysgraf::model::evaluate(&original).unwrap();
    let step =
        json!({"node":"board","order":10,"description":{"en":"Again ${literal}","ja":"もう一度"}});
    let result = apply(
        &original,
        json!({"kind":"step_create","scenario":"task_lifecycle","id":"again","step":step}),
    )
    .unwrap();
    expected["scenarios"]["task_lifecycle"]["steps"]["again"] = step;
    assert_eq!(result["model"], expected);
    assert!(
        result["files"]["example.k"]
            .as_str()
            .unwrap()
            .contains("\\${literal}")
    );
    let files = serde_json::from_value(result["files"].clone()).unwrap();
    let edge = json!({"from":"after_finish","to":"again","label":{"en":"Revisit","ja":"再表示"}});
    let result = apply(&files, json!({"kind":"transition_create","scenario":"task_lifecycle","id":"revisit","transition":edge})).unwrap();
    expected["scenarios"]["task_lifecycle"]["transitions"]["revisit"] = edge;
    assert_eq!(result["model"], expected);
}
#[test]
fn removes_only_the_occurrence_and_its_incident_transitions() {
    let original = files();
    let mut expected = sysgraf::model::evaluate(&original).unwrap();
    let scenario = &mut expected["scenarios"]["task_lifecycle"];
    scenario["steps"]
        .as_object_mut()
        .unwrap()
        .remove("after_add");
    scenario["transitions"]
        .as_object_mut()
        .unwrap()
        .retain(|_, edge| edge["from"] != "after_add" && edge["to"] != "after_add");
    let result = apply(
        &original,
        json!({"kind":"step_remove","scenario":"task_lifecycle","id":"after_add"}),
    )
    .unwrap();
    assert_eq!(result["model"], expected);
    assert!(result["model"]["scenarios"]["task_lifecycle"]["steps"]["before"].is_object());
    assert!(result["model"]["nodes"]["board"].is_object());
}
#[test]
fn removes_a_transition_without_inventing_connections_or_reordering_steps() {
    let original = files();
    let mut expected = sysgraf::model::evaluate(&original).unwrap();
    expected["scenarios"]["task_lifecycle"]["transitions"]
        .as_object_mut()
        .unwrap()
        .remove("t1");
    let result = apply(
        &original,
        json!({"kind":"transition_remove","scenario":"task_lifecycle","id":"t1"}),
    )
    .unwrap();
    assert_eq!(result["model"], expected);
}
#[test]
fn rejects_missing_duplicate_and_invalid_targets() {
    let original = files();
    for change in [
        json!({"kind":"step_create","scenario":"missing","id":"a","step":{"node":"board","order":1}}),
        json!({"kind":"step_create","scenario":"task_lifecycle","id":"before","step":{"node":"board","order":1}}),
        json!({"kind":"step_create","scenario":"task_lifecycle","id":"","step":{"node":"board","order":1}}),
        json!({"kind":"step_create","scenario":"task_lifecycle","id":"new","step":{"node":"missing","order":1}}),
        json!({"kind":"step_create","scenario":"task_lifecycle","id":"new","step":{"node":"board","order":0}}),
        json!({"kind":"step_remove","scenario":"task_lifecycle","id":"missing"}),
        json!({"kind":"transition_remove","scenario":"task_lifecycle","id":"missing"}),
        json!({"kind":"transition_create","scenario":"task_lifecycle","id":"t1","transition":{"from":"before","to":"submit","label":{"en":"Duplicate"}}}),
        json!({"kind":"transition_create","scenario":"task_lifecycle","id":"new","transition":{"from":"before","to":"missing","label":{"en":"Invalid"}}}),
    ] {
        assert!(
            apply(&original, change.clone()).is_err(),
            "accepted {change}"
        );
    }
}
#[test]
fn dotted_last_occurrence_preserves_empty_maps_and_unrelated_source() {
    let mut original = files();
    original.insert("extra.k".into(), "# keep\nmodel: Project {scenarios.extra: {name: {en: \"Extra\"}, description: {en: \"Example\"}, intent: \"manage_tasks\", transitions: {}}}\nmodel: Project {scenarios.extra.steps.only: ScenarioStep {node: \"board\", order: 1}}\n".into());
    let mut expected = sysgraf::model::evaluate(&original).unwrap();
    expected["scenarios"]["extra"]["steps"] = json!({});
    let result = apply(
        &original,
        json!({"kind":"step_remove","scenario":"extra","id":"only"}),
    )
    .unwrap();
    assert_eq!(result["model"], expected);
    assert_eq!(result["files"]["example.k"], original["example.k"]);
    assert!(
        result["files"]["extra.k"]
            .as_str()
            .unwrap()
            .starts_with("# keep\n")
    );
}

#[test]
fn ambiguous_and_computed_ownership_are_rejected_without_rebuilding_source() {
    let mut ambiguous = files();
    ambiguous.insert(
        "duplicate.k".into(),
        "model: Project {scenarios.task_lifecycle.steps.before: {node: \"board\", order: 1}}"
            .into(),
    );
    assert_eq!(
        apply(
            &ambiguous,
            json!({"kind":"step_remove","scenario":"task_lifecycle","id":"before"})
        )
        .unwrap_err(),
        "edit_ambiguous"
    );
    let mut computed = files();
    computed.insert("computed.k".into(), "items = {only: {node: \"board\", order: 1}}\nmodel: Project {scenarios.extra: {name: {en: \"Extra\"}, description: {en: \"Computed\"}, intent: \"manage_tasks\", steps: items, transitions: {}}}\n".into());
    assert_eq!(
        apply(
            &computed,
            json!({"kind":"step_remove","scenario":"extra","id":"only"})
        )
        .unwrap_err(),
        "edit_target"
    );
    assert_eq!(apply(&computed,json!({"kind":"step_create","scenario":"extra","id":"new","step":{"node":"board","order":2}})).unwrap_err(),"edit_target");
}
#[test]
fn rejects_valid_computed_changes_outside_the_requested_scenario_effect() {
    let mut original = files();
    let source = original["example.k"].replace("model: Project {", "model: ObservedProject {");
    let start = source.find("    \"description\": {").unwrap();
    let end = source[start..].find("    \"contexts\": {").unwrap() + start;
    original.insert("example.k".into(), format!(
        "schema ObservedProject(Project):\n    description: Text = {{en: str(len(scenarios.task_lifecycle.steps))}}\n\n{}{}",
        &source[..start], &source[end..]
    ));
    let before = sysgraf::model::evaluate(&original).unwrap();
    assert_eq!(before["description"]["en"], "9");
    assert_eq!(apply(&original,json!({"kind":"step_create","scenario":"task_lifecycle","id":"new","step":{"node":"board","order":10}})).unwrap_err(),"scenario_effect");
}
#[test]
fn removal_handles_self_loops_and_preserves_other_scenarios_using_the_same_step_id() {
    let mut original = files();
    original.insert("extra.k".into(), "model: Project {scenarios.task_lifecycle.transitions.loop: {from: \"before\", to: \"before\", label: {en: \"Loop\"}}}\nmodel: Project {scenarios.extra: {name: {en: \"Extra\"}, description: {en: \"Unrelated\"}, intent: \"manage_tasks\", steps: {before: {node: \"board\", order: 1}}, transitions: {}}}\n".into());
    let mut expected = sysgraf::model::evaluate(&original).unwrap();
    let scenario = &mut expected["scenarios"]["task_lifecycle"];
    scenario["steps"].as_object_mut().unwrap().remove("before");
    scenario["transitions"]
        .as_object_mut()
        .unwrap()
        .retain(|_, edge| edge["from"] != "before" && edge["to"] != "before");
    let result = apply(
        &original,
        json!({"kind":"step_remove","scenario":"task_lifecycle","id":"before"}),
    )
    .unwrap();
    assert_eq!(result["model"], expected);
    assert!(
        result["files"]["extra.k"]
            .as_str()
            .unwrap()
            .contains("description: {en: \"Unrelated\"}")
    );
}
