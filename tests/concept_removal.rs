use serde_json::{Value, json};
use std::collections::BTreeMap;
use sysgraf::concept_removal::{expected, references};
fn fixture() -> BTreeMap<String, String> {
    BTreeMap::from([(
        "example.k".into(),
        include_str!("../docs/examples/event-modeling.k").into(),
    )])
}
fn apply(files: &BTreeMap<String, String>, id: &str) -> Result<Value, String> {
    sysgraf::concept_removal::apply(serde_json::from_value(json!({"files":files,"id":id})).unwrap())
}
#[test]
fn reference_paths_identify_every_semantic_owner_without_parsing_user_text() {
    let model = json!({"nodes":{"target":{"intent":""},"owner":{"intent":"target"},"literal":{"intent":"","name":{"en":"target"},"properties":{"note":"target"}}},"links":{"edge":{"from":"target","to":"owner"}},"scenarios":{"flow":{"intent":"target","steps":{"one":{"node":"target"},"two":{"node":"owner"}}}},"behaviors":{"case":{"intent":"target","nodes":["owner","target"]}}});
    assert_eq!(
        serde_json::to_value(references(&model, "target")).unwrap(),
        json!([
            ["behaviors", "case", "intent"],
            ["behaviors", "case", "nodes", "1"],
            ["links", "edge", "from"],
            ["nodes", "owner", "intent"],
            ["scenarios", "flow", "intent"],
            ["scenarios", "flow", "steps", "one", "node"]
        ])
    );
    assert_eq!(expected(model, "target").unwrap_err(), "concept_referenced");
}
#[test]
fn missing_or_referenced_concepts_cannot_be_removed() {
    let files = fixture();
    let model = sysgraf::model::evaluate(&files).unwrap();
    assert_eq!(
        expected(model.clone(), "missing").unwrap_err(),
        "concept_missing"
    );
    assert_eq!(
        expected(model, "task_form").unwrap_err(),
        "concept_referenced"
    );
    assert_eq!(
        apply(&files, "task_form").unwrap_err(),
        "concept_referenced"
    );
}
#[test]
fn each_reference_category_independently_prevents_removal() {
    for fragment in [
        json!({"nodes":{"owner":{"intent":"target"}}}),
        json!({"links":{"edge":{"from":"other","to":"target"}}}),
        json!({"scenarios":{"flow":{"intent":"target","steps":{}}}}),
        json!({"scenarios":{"flow":{"intent":"other","steps":{"s":{"node":"target"}}}}}),
        json!({"behaviors":{"case":{"intent":"target","nodes":[]}}}),
        json!({"behaviors":{"case":{"intent":"other","nodes":["target"]}}}),
    ] {
        let mut model =
            json!({"nodes":{"target":{"intent":""}},"links":{},"scenarios":{},"behaviors":{}});
        for (section, entries) in fragment.as_object().unwrap() {
            model[section]
                .as_object_mut()
                .unwrap()
                .extend(entries.as_object().unwrap().clone());
        }
        assert_eq!(expected(model, "target").unwrap_err(), "concept_referenced");
    }
}
#[test]
fn removal_preserves_inline_dotted_and_multiline_neighbors_and_comments() {
    let files = fixture();
    let model = sysgraf::model::evaluate(&files).unwrap();
    let node = serde_json::to_string(&model["nodes"]["add_task"]).unwrap();
    for source in [
        format!(
            "# before\nmodel: Project {{nodes: {{selected: {node}, other: {node}}}}}\n# after\n"
        ),
        format!("model: Project {{nodes.selected: {node}, nodes.other: {node}}}\n"),
        format!(
            "model: Project {{nodes: {{\n selected: {node}, # preserve comma ,\n other: {node}\n}}}}\n"
        ),
    ] {
        let mut input = files.clone();
        input.insert("manual.k".into(), source.clone());
        let before = sysgraf::model::evaluate(&input).unwrap();
        let permitted = expected(before, "selected").unwrap();
        let result = apply(&input, "selected").unwrap();
        assert_eq!(result["model"], permitted);
        assert_eq!(result["files"]["example.k"], files["example.k"]);
        let output = result["files"]["manual.k"].as_str().unwrap();
        assert!(output.contains(&format!("other: {node}")));
        for comment in ["# before", "# after", "# preserve comma ,"] {
            if source.contains(comment) {
                assert!(output.contains(comment));
            }
        }
    }
}
#[test]
fn ambiguous_declarations_require_source_editing() {
    let mut files = fixture();
    let model = sysgraf::model::evaluate(&files).unwrap();
    let node = serde_json::to_string(&model["nodes"]["add_task"]).unwrap();
    for name in ["first.k", "second.k"] {
        files.insert(
            name.into(),
            format!("model: Project {{nodes: {{selected: {node}}}}}"),
        );
    }
    assert_eq!(apply(&files, "selected").unwrap_err(), "edit_ambiguous");
}

#[test]
fn removing_a_concept_rejects_unrelated_computed_metadata_changes() {
    let mut files = fixture();
    let model = sysgraf::model::evaluate(&files).unwrap();
    let node = serde_json::to_string(&model["nodes"]["add_task"]).unwrap();
    files.insert(
        "manual.k".into(),
        format!("model: ObservedProject {{nodes: {{unused: {node}}}}}"),
    );
    let source = files["example.k"].replace("model: Project {", "model: ObservedProject {");
    let start = source.find("    \"description\": {").unwrap();
    let end = source[start..].find("    \"contexts\": {").unwrap() + start;
    files.insert("example.k".into(),format!("schema ObservedProject(Project):\n    description: Text = {{en: str(len(nodes))}}\n\n{}{}",&source[..start],&source[end..]));
    let before = sysgraf::model::evaluate(&files).unwrap();
    assert_eq!(
        before["description"]["en"],
        before["nodes"].as_object().unwrap().len().to_string()
    );
    assert_eq!(apply(&files, "unused").unwrap_err(), "concept_effect");
}

#[test]
fn diagnostic_samples_preserve_complete_paths_and_unicode_with_a_byte_bound() {
    let paths: Vec<Vec<String>> = (0..400)
        .map(|index| {
            vec![
                "links".into(),
                format!("{index}_{}\"quoted", "参照".repeat(15)),
                "from".into(),
            ]
        })
        .collect();
    let text = sysgraf::concept_removal::reference_diagnostic(&paths);
    assert!(text.len() <= 16 * 1024);
    let sample: Vec<Vec<String>> = serde_json::from_str(&text).unwrap();
    assert!(!sample.is_empty() && sample.len() < paths.len());
    assert_eq!(sample, paths[..sample.len()]);
    assert_eq!(sysgraf::concept_removal::reference_diagnostic(&[]), "[]");
    assert_eq!(
        sysgraf::concept_removal::reference_diagnostic(&[vec!["x".repeat(20_000)]]),
        "[]"
    );
}
