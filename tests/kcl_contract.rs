use std::collections::BTreeMap;
fn files() -> BTreeMap<String, String> {
    BTreeMap::from([(
        "workspace.k".into(),
        r#"model: Project {
    version = 1
    name = {en = "Example", ja = "例"}
    description = {en = "Test", ja = "テスト"}
    contexts: {care = {en = "Care", ja = "診療"}}
    nodes: {}
    links: {}
}"#
        .into(),
    )])
}
#[test]
fn kcl_modules_compose_and_keep_bilingual_values() {
    let mut source = files();
    source.insert(
        "care.k".into(),
        r#"model: Project {
    nodes: {
        patient = {
            kind = "principal"
            name = {en = "Patient", ja = "患者"}
            description = {en = "Books"}
            context = "care"
            intent = ""
            x = 10
            y = 20
            properties = {}
        }
    }
}
"#
        .into(),
    );
    let result = sysgraf::model::evaluate(&source).unwrap();
    assert_eq!(result["nodes"]["patient"]["name"]["ja"], "患者");
    assert_eq!(result["name"]["en"], "Example");
}
#[test]
fn kcl_contract_cannot_be_replaced_by_project_source() {
    let mut source = files();
    source.insert("schema.k".into(), "schema Project:\n    [str]: any".into());
    source
        .get_mut("workspace.k")
        .unwrap()
        .push_str("\nmodel: Project {unexpected = 1}\n");
    let error = sysgraf::model::evaluate(&source).unwrap_err();
    assert!(error.contains("unexpected"), "{error}");
}
#[test]
fn model_source_cannot_read_host_files_or_load_plugins() {
    for import in ["file", "plugin.host", "net"] {
        let mut source = files();
        source.insert("host.k".into(), format!("import {import}\n"));
        let error = sysgraf::model::evaluate(&source).unwrap_err();
        assert!(error.contains("import"), "{error}");
    }
}
#[test]
fn generated_source_preserves_literal_interpolation_and_unicode() {
    let name = "Literal ${1 + 1} / 患者 / \"quote\" / \\slash\nnew line";
    let model = serde_json::json!({"version":1,"name":{"en":name},"description":{"en":"test"},"contexts":{},"nodes":{},"links":{},"scenarios":{},"behaviors":{}});
    let source = sysgraf::model::source(&model);
    let compiled =
        sysgraf::model::evaluate(&BTreeMap::from([("workspace.k".into(), source)])).unwrap();
    assert_eq!(compiled, model);
}
#[test]
fn import_restrictions_cannot_be_bypassed_by_a_conditional() {
    let mut source = files();
    source.insert("conditional.k".into(), "if True:\n    import file\n".into());
    assert!(sysgraf::model::evaluate(&source).is_err());
}
#[test]
fn generated_source_preserves_currency_without_interpolation() {
    let value = serde_json::json!({"version":1,"name":{"en":"Budget $100 / $200"},"description":{"en":"test"},"contexts":{},"nodes":{},"links":{},"scenarios":{},"behaviors":{}});
    let compiled = sysgraf::model::evaluate(&BTreeMap::from([(
        "workspace.k".into(),
        sysgraf::model::source(&value),
    )]))
    .unwrap();
    assert_eq!(compiled, value);
}
#[test]
fn event_models_distinguish_read_models_from_ui_views() {
    let mut source = files();
    source.insert(
        "read-model.k".into(),
        r#"model: Project {
    nodes: {
        available: {
            kind: "read_model"
            name: {en: "Available appointments", ja: "予約可能枠"}
            description: {en: "Projection from availability events"}
            context: "care"
            intent: ""
            x: 0
            y: 0
            properties: {source: "availability.changed"}
        }
    }
}
"#
        .into(),
    );
    let model = sysgraf::model::evaluate(&source).unwrap();
    assert_eq!(model["nodes"]["available"]["kind"], "read_model");
}

#[test]
fn ui_sketches_preserve_order_bilingual_examples_and_occurrence_overrides() {
    let mut source = files();
    source.insert("screen.k".into(), r#"model: Project {
        nodes: {
            screen: {
                kind: "view"
                name: {en: "Tasks", ja: "タスク"}
                description: {en: "Task board"}
                context: "care"
                intent: ""
                x: 0
                y: 0
                properties: {}
                sketch: {
                    title: {en: "My tasks", ja: "自分のタスク"}
                    elements: [
                        {id: "name", kind: "field", label: {en: "Task", ja: "タスク"}, value: {en: "Buy milk", ja: "牛乳を買う"}},
                        {id: "save", kind: "action", label: {en: "Add", ja: "追加"}}
                    ]
                }
            }
        }
        scenarios: {
            task: {
                name: {en: "Task flow"}
                description: {en: "Two states"}
                intent: "future_intent"
                steps: {
                    before: {node: "screen", order: 1}
                    after: {node: "screen", order: 2, sketch: {
                        title: {en: "Saved", ja: "保存済み"}
                        elements: [{id: "done", kind: "text", label: {en: "Task added", ja: "タスクを追加しました"}}]
                    }}
                }
                transitions: {}
            }
        }
}
"#.into());
    let result = sysgraf::model::evaluate(&source).unwrap();
    assert_eq!(
        result["nodes"]["screen"]["sketch"]["elements"][0]["value"]["ja"],
        "牛乳を買う"
    );
    assert_eq!(
        result["nodes"]["screen"]["sketch"]["elements"][1]["id"],
        "save"
    );
    assert!(
        result["scenarios"]["task"]["steps"]["before"]
            .get("sketch")
            .is_none()
    );
    assert_eq!(
        result["scenarios"]["task"]["steps"]["after"]["sketch"]["title"]["en"],
        "Saved"
    );
    let mut many = result.clone();
    let element = many["nodes"]["screen"]["sketch"]["elements"][0].clone();
    many["nodes"]["screen"]["sketch"]["elements"] = serde_json::json!(vec![element; 33]);
    assert!(
        sysgraf::model::evaluate(&BTreeMap::from([(
            "many.k".into(),
            sysgraf::model::source(&many)
        )]))
        .is_err()
    );
    for (from, to) in [
        ("kind: \"field\"", "kind: \"script\""),
        (
            "kind: \"action\"",
            "kind: \"action\", onclick: \"alert(1)\"",
        ),
    ] {
        let mut bad = source.clone();
        bad.get_mut("screen.k")
            .unwrap()
            .replace_range(.., &source["screen.k"].replace(from, to));
        assert!(sysgraf::model::evaluate(&bad).is_err());
    }
}

#[test]
fn serialization_imports_cannot_write_host_files() {
    let directory = tempfile::tempdir().unwrap();
    let destination = directory.path().join("must-not-exist");
    let path = serde_json::to_string(&destination.to_string_lossy()).unwrap();
    for (import, expression) in [
        ("import json", "json.dump_to_file({}, PATH)"),
        ("import yaml", "yaml.dump_to_file({}, PATH)"),
        ("import yaml", "yaml.dump_all_to_file([{}], PATH)"),
        ("import json as codec", "codec.dump_to_file({}, PATH)"),
        ("import json", "(json).dump_to_file({}, PATH)"),
        ("import json", "[json][0].dump_to_file({}, PATH)"),
        ("import json", "json[\"dump_to_file\"]({}, PATH)"),
        ("import json", "[json.dump_to_file][0]({}, PATH)"),
        ("import json", "(lambda {json.dump_to_file({}, PATH)})()"),
    ] {
        let mut source = files();
        source.insert(
            "effects.k".into(),
            format!(
                "{import}\n_result = {}\n",
                expression.replace("PATH", &path)
            ),
        );
        let result = sysgraf::model::evaluate(&source);
        assert!(
            !destination.exists(),
            "model wrote a host file: {expression}"
        );
        assert!(result.is_err(), "writer was accepted: {expression}");
    }
}

#[test]
fn serialization_imports_allow_pure_functions_and_aliases() {
    let mut source = files();
    source.insert(
        "codec.k".into(),
        r#"import json as j
import yaml as y
_decode = j.decode
_json = _decode(j.encode({value: "Example"}))
_yaml = y.decode(y.encode({value: "Example"}))
_stream = y.decode_all(y.encode_all([{value: "Example"}]))
assert _json.value == "Example"
assert _yaml.value == "Example"
assert _stream[0].value == "Example"
assert j.validate(j.encode(_json))
assert y.validate(y.encode(_yaml))
assert j.merge({value: "Before"}, {value: "After"}).value == "After"
"#
        .into(),
    );
    assert_eq!(
        sysgraf::model::evaluate(&source).unwrap()["name"]["en"],
        "Example"
    );
}

#[test]
fn kcl_contract_has_explicit_value_objects_external_systems_and_handlers() {
    let mut source = files();
    for kind in ["value_object", "external_system", "event_handler"] {
        source.insert(format!("{kind}.k"), format!("model: Project {}\n", serde_json::json!({"nodes":{(kind):{
            "kind":kind,"name":{"en":"Concept","ja":"概念"},"description":{"en":"Description","ja":"説明"},"context":"care","intent":"","x":0,"y":0,"properties":{}
        }}})));
    }
    let model = sysgraf::model::evaluate(&source).unwrap();
    for kind in ["value_object", "external_system", "event_handler"] {
        assert_eq!(model["nodes"][kind]["kind"], kind);
    }
}

#[test]
fn explicit_records_compile_and_allow_source_preserving_sketch_edits() {
    let source = include_str!("../docs/examples/explicit-records.k");
    let files = BTreeMap::from([("workspace.k".into(), source.into())]);
    let before = sysgraf::model::evaluate(&files).unwrap();
    let indexed = sysgraf::scope::index(&files).unwrap();
    assert!(!indexed.modules["workspace.k"].opaque);
    let result = sysgraf::source_edits::apply(sysgraf::source_edits::Request {
        files,
        edits: vec![sysgraf::source_edits::Edit::Set {
            path: ["nodes", "screen", "sketch", "elements", "0", "value", "ja"]
                .into_iter()
                .map(str::to_string)
                .collect(),
            value: serde_json::json!("次の作業を確認する"),
        }],
    })
    .unwrap();
    let mut expected = before;
    expected["nodes"]["screen"]["sketch"]["elements"][0]["value"]["ja"] =
        serde_json::json!("次の作業を確認する");
    assert_eq!(result["model"], expected);
    assert_eq!(
        result["files"]["workspace.k"],
        source.replacen("計画を確認する", "次の作業を確認する", 1)
    );
}
