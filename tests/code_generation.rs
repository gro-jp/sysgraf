use serde_json::{Value, json};
use std::collections::BTreeSet;
use sysgraf::generation::{
    Files, Phase, ProcessOutcome, validate_implementation, validate_test_plan, verify_tests,
};

fn sections() -> BTreeSet<String> {
    BTreeSet::from(["batch-1-section-1".into(), "batch-1-section-2".into()])
}
fn plan() -> Value {
    json!({"summary":{"en":"Task app","ja":"タスクアプリ"},"files":[
        {"path":"src/lib.rs","content":"pub fn router() -> axum::Router { axum::Router::new() }"},
        {"path":"tests/acceptance.rs","content":"#[test] fn rejects_blank_title() { assert!(false); }\n#[test] fn shows_tasks() { assert!(false); }"}
    ],"cases":[
        {"name":"rejects_blank_title","sections":["batch-1-section-1"],"expectation":{"en":"Reject blank title","ja":"空の名前を拒否する"}},
        {"name":"shows_tasks","sections":["batch-1-section-2"],"expectation":{"en":"Show tasks","ja":"タスクを表示する"}}
    ]})
}
fn observed(code: i32, stdout: &str) -> ProcessOutcome {
    ProcessOutcome {
        code: Some(code),
        stdout: stdout.into(),
        stderr: String::new(),
        timed_out: false,
        truncated: false,
    }
}
#[test]
fn test_plan_requires_safe_files_bilingual_expectations_and_complete_spec_coverage() {
    let valid = validate_test_plan(plan(), &sections()).unwrap();
    assert_eq!(valid.cases.len(), 2);
    for path in [
        "../outside.rs",
        "/tmp/code.rs",
        "src/../outside.rs",
        ".cargo/config.toml",
        "Cargo.toml",
        "build.rs",
        "tests/other.rs",
        "static/app.jsx",
        "static/htmx.min.js",
        "src/.hidden.rs",
        "src/a\\b.rs",
    ] {
        let mut bad = plan();
        bad["files"][0]["path"] = json!(path);
        assert!(
            validate_test_plan(bad, &sections()).is_err(),
            "accepted {path}"
        );
    }
    let mut missing = plan();
    missing["cases"].as_array_mut().unwrap().pop();
    assert!(validate_test_plan(missing, &sections()).is_err());
    let mut foreign = plan();
    foreign["cases"][0]["sections"] = json!(["unknown"]);
    assert!(validate_test_plan(foreign, &sections()).is_err());
    let mut translated = plan();
    translated["cases"][0]["expectation"]["ja"] = json!("");
    assert!(validate_test_plan(translated, &sections()).is_err());
    let mut duplicate = plan();
    duplicate["cases"][1]["name"] = json!("rejects_blank_title");
    assert!(validate_test_plan(duplicate, &sections()).is_err());
}
#[test]
fn implementation_preserves_test_bytes_and_refuses_manifest_or_test_overrides() {
    let tests = validate_test_plan(plan(), &sections()).unwrap();
    let value = json!({"summary":{"en":"Implemented","ja":"実装済み"},"files":[{"path":"src/lib.rs","content":"pub fn router() -> axum::Router { axum::Router::new().route(\"/\", axum::routing::get(|| async { \"Tasks\" })) }"}]});
    let result = validate_implementation(value.clone(), &tests).unwrap();
    assert_eq!(
        result.files["tests/acceptance.rs"],
        tests.files["tests/acceptance.rs"]
    );
    for path in [
        "tests/acceptance.rs",
        "Cargo.toml",
        "Cargo.lock",
        "src/main.rs",
        "static/htmx.min.js",
    ] {
        let mut bad = value.clone();
        bad["files"][0]["path"] = json!(path);
        assert!(
            validate_implementation(bad, &tests).is_err(),
            "accepted {path}"
        );
    }
    let _: Files = result.files;
}
#[test]
fn red_requires_compiled_executed_tests_and_green_requires_every_named_case() {
    let tests = validate_test_plan(plan(), &sections()).unwrap();
    let compiled = observed(0, "");
    let listed = observed(
        0,
        "rejects_blank_title: test\nshows_tasks: test\n\n2 tests, 0 benchmarks\n",
    );
    let red = observed(
        101,
        "running 2 tests\ntest rejects_blank_title ... FAILED\ntest shows_tasks ... ok\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s\n",
    );
    let green = observed(
        0,
        "running 2 tests\ntest rejects_blank_title ... ok\ntest shows_tasks ... ok\n\ntest result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s\n",
    );
    assert!(verify_tests(Phase::Red, &tests, &compiled, &listed, &red).is_ok());
    assert!(verify_tests(Phase::Green, &tests, &compiled, &listed, &green).is_ok());
    assert!(
        verify_tests(
            Phase::Red,
            &tests,
            &observed(101, "compiler error"),
            &listed,
            &red
        )
        .is_err()
    );
    assert!(verify_tests(Phase::Red, &tests, &compiled, &listed, &green).is_err());
    assert!(verify_tests(Phase::Green, &tests, &compiled, &listed, &red).is_err());
    assert!(
        verify_tests(
            Phase::Green,
            &tests,
            &compiled,
            &observed(0, "shows_tasks: test"),
            &green
        )
        .is_err()
    );
    for output in [
        "test shows_tasks ... ok\n",
        "test rejects_blank_title ... ignored\ntest shows_tasks ... ok\n",
        "test rejects_blank_title ... ok\ntest shows_tasks ... ok\ntest shows_tasks ... ok\n",
    ] {
        assert!(
            verify_tests(
                Phase::Green,
                &tests,
                &compiled,
                &listed,
                &observed(0, output)
            )
            .is_err()
        );
    }
    let mut timed = red.clone();
    timed.timed_out = true;
    assert!(verify_tests(Phase::Red, &tests, &compiled, &listed, &timed).is_err());
    let mut cut = green.clone();
    cut.truncated = true;
    assert!(verify_tests(Phase::Green, &tests, &compiled, &listed, &cut).is_err());
}

#[test]
fn rejected_provider_output_is_inspectable_but_large_candidates_are_not_persisted() {
    use sysgraf::generation::{MAX_SOURCE_BYTES, RejectionStage, capture_rejection};
    let candidate = serde_json::json!({"files":[{"path":"Cargo.toml","content":"[package]"}]});
    let rejected = capture_rejection(
        RejectionStage::TestPlan,
        "generation_files",
        candidate.clone(),
    );
    assert_eq!(rejected.candidate, Some(candidate));
    assert!(!rejected.omitted);
    assert_eq!(rejected.files, vec!["Cargo.toml"]);
    let rejected = capture_rejection(
        RejectionStage::Implementation,
        "generation_files",
        serde_json::json!({"files":[{"path":"src/large.rs","content":"x".repeat(MAX_SOURCE_BYTES*3)}]}),
    );
    assert!(rejected.candidate.is_none());
    assert!(rejected.omitted);
    assert_eq!(rejected.files, vec!["src/large.rs"]);
}
