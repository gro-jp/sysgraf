use serde_json::{Value, json};
use std::collections::BTreeMap;

fn files() -> BTreeMap<String, String> {
    BTreeMap::from([(
        "example.k".into(),
        include_str!("../docs/examples/event-modeling.k").into(),
    )])
}
fn apply(files: &BTreeMap<String, String>, change: Value) -> Result<Value, String> {
    sysgraf::relationship_edits::apply(
        serde_json::from_value(json!({"files":files,"change":change})).unwrap(),
    )
}
fn link() -> Value {
    json!({"from":"task_form","to":"add_task","label":{"en":"Manual ${literal}","ja":"手動の関係"}})
}
#[test]
fn create_and_remove_relationships_preserve_other_source_and_model_content() {
    let original = files();
    let mut expected = sysgraf::model::evaluate(&original).unwrap();
    expected["links"]["manual"] = link();
    let created = apply(
        &original,
        json!({"kind":"create","id":"manual","file":"relationships.k","link":link()}),
    )
    .unwrap();
    assert_eq!(created["model"], expected);
    assert_eq!(created["files"]["example.k"], original["example.k"]);
    assert!(
        created["files"]["relationships.k"]
            .as_str()
            .unwrap()
            .contains("\\${literal}")
    );
    let created_files = serde_json::from_value(created["files"].clone()).unwrap();
    let removed = apply(&created_files, json!({"kind":"remove","id":"manual"})).unwrap();
    assert_eq!(
        removed["model"],
        sysgraf::model::evaluate(&original).unwrap()
    );
    assert_eq!(removed["files"]["example.k"], original["example.k"]);
}
#[test]
fn removal_preserves_comments_and_neighbor_relationships_in_inline_and_multiline_maps() {
    let value = r#"{from: "task_form", to: "add_task", label: {en: "Manual"}}"#;
    for source in [
        format!(
            "# before\nmodel: Project {{links: {{selected: {value}, other: {value}}}}}\n# after\n"
        ),
        format!("model: Project {{links: {{other: {value}, selected: {value}}}}}\n"),
        format!(
            "model: Project {{links: {{\n selected: {value}, # keep , comma\n other: {value}\n}}}}\n"
        ),
        format!("model: Project {{links.selected: {value}, links.other: {value}}}\n"),
    ] {
        let mut original = files();
        original.insert("manual.k".into(), source.clone());
        let mut expected = sysgraf::model::evaluate(&original).unwrap();
        expected["links"]
            .as_object_mut()
            .unwrap()
            .remove("selected");
        let result = apply(&original, json!({"kind":"remove","id":"selected"})).unwrap();
        assert_eq!(result["model"], expected);
        let changed = result["files"]["manual.k"].as_str().unwrap();
        assert!(changed.contains(&format!("other: {value}")));
        for comment in ["# before", "# after", "# keep , comma"] {
            if source.contains(comment) {
                assert!(changed.contains(comment));
            }
        }
        assert_eq!(result["files"]["example.k"], original["example.k"]);
    }
}
#[test]
fn duplicates_missing_relationships_invalid_endpoints_and_protected_files_are_rejected() {
    let original = files();
    let model = sysgraf::model::evaluate(&original).unwrap();
    let existing = model["links"].as_object().unwrap().keys().next().unwrap();
    assert!(
        apply(
            &original,
            json!({"kind":"create","id":existing,"file":"relationships.k","link":link()})
        )
        .is_err()
    );
    assert!(apply(&original, json!({"kind":"remove","id":"missing"})).is_err());
    for file in [
        "schema.k",
        "../escape.k",
        "sysgraf_contract.k",
        "invalid.txt",
    ] {
        assert!(
            apply(
                &original,
                json!({"kind":"create","id":"manual","file":file,"link":link()})
            )
            .is_err(),
            "accepted {file}"
        );
    }
    let mut invalid = link();
    invalid["to"] = json!("missing");
    assert!(
        apply(
            &original,
            json!({"kind":"create","id":"manual","file":"relationships.k","link":invalid})
        )
        .is_err()
    );
}
#[test]
fn ambiguous_and_computed_relationship_owners_are_not_rewritten() {
    let value = r#"{from: "task_form", to: "add_task", label: {en: "Manual"}}"#;
    let mut ambiguous = files();
    for file in ["a.k", "b.k"] {
        ambiguous.insert(
            file.into(),
            format!("model: Project {{links: {{manual: {value}}}}}"),
        );
    }
    assert!(apply(&ambiguous, json!({"kind":"remove","id":"manual"})).is_err());
    let mut computed = files();
    computed.insert(
        "manual.k".into(),
        format!("_edges = {{manual: {value}}}\nmodel: Project {{links: _edges}}"),
    );
    assert!(apply(&computed, json!({"kind":"remove","id":"manual"})).is_err());
    assert!(
        apply(
            &computed,
            json!({"kind":"create","id":"new","file":"manual.k","link":link()})
        )
        .is_err()
    );
}

#[test]
fn relationship_changes_reject_unrelated_computed_effects() {
    let mut original = files();
    let source = original["example.k"].replace("model: Project {", "model: ObservedProject {");
    let start = source.find("    \"description\": {").unwrap();
    let end = source[start..].find("    \"contexts\": {").unwrap() + start;
    let source = format!(
        "schema ObservedProject(Project):\n    description: Text = {{en: str(len(links))}}\n\n{}{}",
        &source[..start],
        &source[end..]
    );
    original.insert("example.k".into(), source);
    let before = sysgraf::model::evaluate(&original).unwrap();
    assert_eq!(
        before["description"]["en"],
        before["links"].as_object().unwrap().len().to_string()
    );
    assert_eq!(
        apply(
            &original,
            json!({"kind":"create","id":"manual","file":"example.k","link":link()})
        )
        .unwrap_err(),
        "relationship_effect"
    );
}

#[test]
fn removing_the_last_event_subscription_preserves_the_ddd_validation_boundary() {
    let mut model = sysgraf::model::evaluate(&files()).unwrap();
    let event = model["nodes"]
        .as_object()
        .unwrap()
        .iter()
        .find(|(_, node)| node["kind"] == "event")
        .unwrap()
        .0
        .clone();
    model["nodes"]["handler"] = json!({"kind":"event_handler","name":{"en":"Handler","ja":"ハンドラー"},"description":{"en":""},"context":"tasks","intent":"","x":0,"y":0,"properties":{}});
    model["links"]["subscription"] =
        json!({"from":event,"to":"handler","label":{"en":"Subscribes"}});
    let source = BTreeMap::from([("all.k".into(), sysgraf::model::source(&model))]);
    assert_eq!(
        apply(&source, json!({"kind":"remove","id":"subscription"})).unwrap_err(),
        "invalid_event_handler"
    );
}
