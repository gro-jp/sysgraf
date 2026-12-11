use std::io::Write;
use std::process::{Command, Stdio};
#[test]
fn isolated_worker_compiles_kcl_and_reports_invalid_input() {
    let input = serde_json::json!({"workspace.k":"model: Project {version=1, name={en=\"Test\"}, description={en=\"Model\"}, contexts={}, nodes={}, links={}}\n"});
    let mut child = Command::new(env!("CARGO_BIN_EXE_sgf-model"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.to_string().as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let model: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(model["name"]["en"], "Test");
    let out = Command::new(env!("CARGO_BIN_EXE_sgf-model"))
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
}

#[test]
fn isolated_indexer_parses_ownership_without_executing_configuration() {
    let input =
        serde_json::json!({"dynamic.k":"assert False\nmodel: Project {nodes: computed_nodes}"});
    let mut child = Command::new(env!("CARGO_BIN_EXE_sgf-model"))
        .arg("--index")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.to_string().as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let index: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(index["modules"]["dynamic.k"]["opaque"], true);
}

#[test]
fn isolated_editor_returns_validated_source_and_rejects_invalid_batches() {
    fn edit(value: serde_json::Value) -> std::process::Output {
        let mut child = Command::new(env!("CARGO_BIN_EXE_sgf-model"))
            .arg("--edit")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(value.to_string().as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }
    let files = serde_json::json!({"workspace.k":"# authored comment\nmodel: Project {version: 1, name: {en: \"Test\"}, description: {en: \"Model\"}, contexts: {}, nodes: {}, links: {}}\n"});
    let output =
        edit(serde_json::json!({"files":files,"edits":[{"path":["name","ja"],"value":"テスト"}]}));
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["model"]["name"]["ja"], "テスト");
    assert!(
        result["files"]["workspace.k"]
            .as_str()
            .unwrap()
            .starts_with("# authored comment\n")
    );
    for edits in [
        serde_json::json!([]),
        serde_json::json!([{"path":["name","en"],"value":42}]),
        serde_json::json!([{"path":["name","ja"],"value":"新"},{"path":["links","bad"],"value":{"from":"missing","to":"missing","label":{"en":"bad"}}}]),
        serde_json::json!([{"path":["name","ja"]}]),
        serde_json::json!([{"path":[],"value":{}}]),
    ] {
        let output = edit(serde_json::json!({"files":files,"edits":edits}));
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
    }
}

#[test]
fn candidate_modes_compile_only_the_result_while_standalone_modes_validate_the_baseline() {
    for (candidate, standalone, source, change) in [
        (
            "--relationship-candidate",
            "--relationships",
            "model: Project {links.invalid: {from: \"missing\", to: \"board\", label: {en: \"Invalid\"}}}\n",
            serde_json::json!({"kind":"remove","id":"invalid"}),
        ),
        (
            "--scenario-candidate",
            "--scenarios",
            "model: Project {scenarios.task_lifecycle.steps.invalid: {node: \"missing\", order: 99}}\n",
            serde_json::json!({"kind":"step_remove","scenario":"task_lifecycle","id":"invalid"}),
        ),
    ] {
        let files = serde_json::json!({"example.k":include_str!("../docs/examples/task-scenario.k"),"extra.k":source});
        for mode in [standalone, candidate] {
            let mut input = serde_json::json!({"files":files,"change":change});
            if mode == "--scenario-candidate" {
                input["incident"] = serde_json::json!([]);
            }
            let mut child = Command::new(env!("CARGO_BIN_EXE_sgf-model"))
                .arg(mode)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            child
                .stdin
                .take()
                .unwrap()
                .write_all(input.to_string().as_bytes())
                .unwrap();
            let output = child.wait_with_output().unwrap();
            assert_eq!(
                output.status.success(),
                mode == candidate,
                "{mode}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            if mode == candidate {
                let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
                let expected = sysgraf::model::evaluate(&std::collections::BTreeMap::from([(
                    "example.k".into(),
                    include_str!("../docs/examples/task-scenario.k").into(),
                )]))
                .unwrap();
                assert_eq!(result["model"], expected);
            } else {
                assert!(output.stdout.is_empty());
            }
        }
    }
}
