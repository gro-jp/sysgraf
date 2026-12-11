use std::{path::PathBuf, time::Duration};
use sysgraf::generation_runtime::{Runtime, RuntimeConfig};

#[tokio::test]
async fn missing_runtime_fails_without_running_generated_source_on_the_host() {
    let runtime = Runtime::new(RuntimeConfig {
        program: PathBuf::from("/sysgraf-missing-runtime"),
        image: "sysgraf-generator-rust-harm:1.100.1-v1".into(),
        timeout: Duration::from_secs(2),
    });
    assert!(runtime.inspect().await.unwrap_err().contains("runtime"));
}
#[tokio::test]
async fn runtime_identifiers_reject_cli_options_and_unbounded_input() {
    for image in ["--privileged", "", "image\nname"] {
        let runtime = Runtime::new(RuntimeConfig {
            program: PathBuf::from("/sysgraf-missing-runtime"),
            image: image.into(),
            timeout: Duration::from_secs(2),
        });
        assert_eq!(
            runtime.inspect().await.unwrap_err(),
            "generation_runtime_image"
        );
    }
}

#[tokio::test]
#[ignore = "requires the prepared Rust/HARM runtime image; exercised by the generator CI job"]
async fn real_runtime_observes_red_then_green_with_the_same_acceptance_tests() {
    use serde_json::json;
    use std::collections::BTreeSet;
    use sysgraf::generation::{Phase, validate_implementation, validate_test_plan};
    let program = std::env::var("SYSGRAF_GENERATOR_RUNTIME").unwrap_or_else(|_| "docker".into());
    let image = std::env::var("SYSGRAF_GENERATOR_IMAGE")
        .unwrap_or_else(|_| "sysgraf-generator-rust-harm:1.100.1-v1".into());
    let runtime = Runtime::new(RuntimeConfig {
        program: program.into(),
        image,
        timeout: Duration::from_secs(300),
    });
    let runtime = runtime.pin().await.unwrap();
    let names = [
        "renders_task_form",
        "rejects_blank_title",
        "stores_trimmed_title_and_escapes_html",
    ];
    let plan=validate_test_plan(json!({"summary":{"en":"Task app","ja":"タスクアプリ"},"files":[
        {"path":"src/lib.rs","content":"pub fn router() -> axum::Router { axum::Router::new() }"},
        {"path":"tests/acceptance.rs","content":include_str!("fixtures/generation/acceptance.rs")}
    ],"cases":names.iter().map(|name|json!({"name":name,"sections":[name],"expectation":{"en":name,"ja":"期待する動作"}})).collect::<Vec<_>>()}),&names.iter().map(|s|s.to_string()).collect::<BTreeSet<_>>()).unwrap();
    let red = runtime
        .run_phase(&plan.files, &plan, Phase::Red)
        .await
        .unwrap();
    assert!(red.build.successful(), "{:?}", red.build);
    assert!(red.error.is_none(), "{red:#?}");
    assert_eq!(red.observation.as_ref().unwrap().failed.len(), 3);
    let implemented=validate_implementation(json!({"summary":{"en":"Implemented","ja":"実装済み"},"files":[{"path":"src/lib.rs","content":include_str!("fixtures/generation/implementation.rs")}]}),&plan).unwrap();
    let green = runtime
        .run_phase(&implemented.files, &plan, Phase::Green)
        .await
        .unwrap();
    assert!(green.error.is_none(), "{:?}", green);
    assert_eq!(green.observation.as_ref().unwrap().passed.len(), 3);
    assert!(green.all_tests.as_ref().unwrap().successful());
    assert_eq!(red.tests_hash, green.tests_hash);
    assert_eq!(red.image, green.image);
}

fn fixture_plan() -> sysgraf::generation::TestPlan {
    use serde_json::json;
    let names = [
        "renders_task_form",
        "rejects_blank_title",
        "stores_trimmed_title_and_escapes_html",
    ];
    sysgraf::generation::validate_test_plan(json!({"summary":{"en":"Task app","ja":"タスクアプリ"},"files":[
        {"path":"src/lib.rs","content":"pub fn router() -> axum::Router { axum::Router::new() }"},
        {"path":"tests/acceptance.rs","content":include_str!("fixtures/generation/acceptance.rs")}
    ],"cases":names.iter().map(|name|json!({"name":name,"sections":[name],"expectation":{"en":name,"ja":"期待する動作"}})).collect::<Vec<_>>()}),&names.iter().map(|s|s.to_string()).collect()).unwrap()
}
fn fixture_runtime(mode: &str) -> (tempfile::TempDir, Runtime) {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let program = dir.path().join("runtime.py");
    std::fs::write(&program, include_str!("fixtures/generation/runtime.py")).unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
    std::fs::write(dir.path().join("mode"), mode).unwrap();
    let timeout = if mode == "timeout" {
        Duration::from_millis(100)
    } else {
        Duration::from_secs(5)
    };
    (
        dir,
        Runtime::new(RuntimeConfig {
            program,
            image: "test-image".into(),
            timeout,
        }),
    )
}
#[tokio::test]
async fn runtime_uses_fixed_isolation_flags_safe_archives_and_cleanup_on_failure() {
    use sysgraf::generation::Phase;
    let plan = fixture_plan();
    for mode in ["normal", "timeout", "flood", "cleanup_failure"] {
        let (dir, runtime) = fixture_runtime(mode);
        let result = runtime
            .run_phase(&plan.files, &plan, Phase::Red)
            .await
            .unwrap();
        let calls: Vec<Vec<String>> = std::fs::read_to_string(dir.path().join("calls.jsonl"))
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert!(calls.iter().any(|args| {
            args.windows(4)
                .any(|a| a == ["cargo", "clean", "--package", "sysgraf_generated"])
        }));
        let create = calls.iter().find(|args| args[0] == "create").unwrap();
        for flag in [
            "--pull=never",
            "--network=none",
            "--read-only",
            "--cap-drop=ALL",
            "--security-opt=no-new-privileges",
            "--user=65534:65534",
            "--memory=2g",
            "--pids-limit=256",
        ] {
            assert!(create.iter().any(|v| v == flag), "missing {flag}");
        }
        assert!(
            create.windows(2).any(|args| {
                args[0] == "--tmpfs"
                    && args[1].starts_with("/work:")
                    && args[1].split([':', ',']).any(|option| option == "exec")
            }),
            "generated binaries and compiler macros require executable work storage"
        );
        assert!(
            create.windows(2).any(|args| {
                args[0] == "--tmpfs"
                    && args[1].starts_with("/tmp:")
                    && args[1].split([':', ',']).any(|option| option == "noexec")
            }),
            "temporary scratch storage must remain non-executable"
        );
        assert!(
            !create.iter().any(|v| v.starts_with("--volume")
                || v.starts_with("--mount")
                || v == "--privileged")
        );
        assert!(calls.iter().any(|args| args[0] == "rm" && args[1] == "-f"));
        let archive: Vec<serde_json::Value> =
            serde_json::from_slice(&std::fs::read(dir.path().join("archive.json")).unwrap())
                .unwrap();
        assert!(archive.iter().all(|entry| entry["regular"] == true));
        for path in [
            "Cargo.toml",
            "Cargo.lock",
            "src/main.rs",
            "src/lib.rs",
            "tests/acceptance.rs",
            "static/htmx.min.js",
            "HTMX-LICENSE.txt",
        ] {
            assert!(archive.iter().any(|e| e["path"] == path));
        }
        match mode {
            "normal" => assert!(result.error.is_none(), "{result:?}"),
            "timeout" => {
                assert!(result.build.timed_out);
                assert!(result.error.is_some());
            }
            "flood" => {
                assert!(result.build.truncated);
                assert!(result.build.stdout.len() <= 1024 * 1024);
                assert!(result.error.is_some());
            }
            "cleanup_failure" => assert_eq!(result.error.as_deref(), Some("generation_cleanup")),
            _ => unreachable!(),
        }
    }
}
#[tokio::test]
async fn changed_tests_or_wrong_runtime_profile_never_start_a_container() {
    use sysgraf::generation::Phase;
    let plan = fixture_plan();
    let (dir, runtime) = fixture_runtime("normal");
    let mut changed = plan.files.clone();
    changed.insert("tests/acceptance.rs".into(), "fn ignored(){}".into());
    assert_eq!(
        runtime
            .run_phase(&changed, &plan, Phase::Green)
            .await
            .unwrap_err(),
        "generation_tests_changed"
    );
    assert!(!dir.path().join("calls.jsonl").exists());
    let (dir, runtime) = fixture_runtime("old_image");
    assert_eq!(
        runtime
            .run_phase(&plan.files, &plan, Phase::Red)
            .await
            .unwrap_err(),
        "generation_runtime_image"
    );
    let calls = std::fs::read_to_string(dir.path().join("calls.jsonl")).unwrap();
    assert!(!calls.contains("create"));
}

#[tokio::test]
async fn pinned_runtime_keeps_the_same_image_when_a_tag_moves() {
    use sysgraf::generation::Phase;
    let (dir, runtime) = fixture_runtime("normal");
    let pinned = runtime.pin().await.unwrap();
    std::fs::write(dir.path().join("mode"), "moved_tag").unwrap();
    let plan = fixture_plan();
    for phase in [Phase::Red, Phase::Green] {
        let execution = pinned.run_phase(&plan.files, &plan, phase).await.unwrap();
        assert_eq!(execution.image, format!("sha256:{}", "a".repeat(64)));
    }
    let calls: Vec<Vec<String>> = std::fs::read_to_string(dir.path().join("calls.jsonl"))
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let inspections: Vec<_> = calls.iter().filter(|args| args[0] == "image").collect();
    assert_eq!(inspections[0][2], "test-image");
    assert!(
        inspections[1..]
            .iter()
            .all(|args| args[2] == format!("sha256:{}", "a".repeat(64)))
    );
}
