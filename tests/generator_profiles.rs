use std::sync::Arc;
use sysgraf::generator_profiles::{
    GeneratorProfile, ProfileDescriptor, Registry, RuntimeContract, SourcePolicy,
};

#[test]
fn installed_generators_are_discoverable_with_bilingual_capabilities() {
    let registry = Registry::builtin();
    let catalog = registry.catalog();
    assert_eq!(catalog.len(), 1);
    let profile = &catalog[0];
    assert_eq!(profile.id, "rust-harm-v1");
    assert_eq!(profile.language, "Rust");
    assert_eq!(profile.toolchain, "1.100.1");
    assert_eq!(profile.frameworks, ["Axum", "Maud", "HTMX"]);
    for text in [&profile.name, &profile.description] {
        assert!(!text.en.trim().is_empty());
        assert!(!text.ja.trim().is_empty());
    }
    assert!(registry.get("rust-harm-v1").is_some());
    assert!(registry.get("unknown-generator").is_none());
}

struct Alternate(ProfileDescriptor);
impl GeneratorProfile for Alternate {
    fn descriptor(&self) -> ProfileDescriptor {
        self.0.clone()
    }
    fn source_policy(&self) -> SourcePolicy {
        SourcePolicy {
            acceptance: "checks/behavior.case".into(),
            required: vec!["app/model.alt".into()],
            writable: vec![
                ("app".into(), ".alt".into()),
                ("checks".into(), ".case".into()),
            ],
            reserved: vec!["app/entry.alt".into()],
        }
    }
    fn scaffold(&self) -> sysgraf::generation::Files {
        [
            ("app/bootstrap.alt".into(), "fixed entry point".into()),
            ("package.lock".into(), "fixed dependencies".into()),
        ]
        .into()
    }
    fn runtime_contract(&self) -> RuntimeContract {
        let command = |action: &str| vec!["sample-driver".into(), action.into()];
        RuntimeContract {
            default_image: "sample-image".into(),
            compile_failure_code: 2,
            test_failure_code: 1,
            image_labels: [("io.sysgraf.sample".into(), "test-1".into())].into(),
            prepare: vec![command("prepare")],
            reset: vec![command("reset")],
            build: command("build"),
            inventory: command("inventory"),
            acceptance: command("acceptance"),
            all_tests: command("all"),
        }
    }
    fn test_evidence(
        &self,
        listing: &str,
        run: &str,
    ) -> Result<sysgraf::generator_profiles::TestEvidence, String> {
        Ok(sysgraf::generator_profiles::TestEvidence {
            inventory: serde_json::from_str(listing).map_err(|_| "generation_inventory")?,
            observation: serde_json::from_str(run).map_err(|_| "generation_results")?,
        })
    }
    fn authoring_contract(&self) -> serde_json::Value {
        serde_json::json!({"instructions":"Use Sample source files.","module":"app/model.alt"})
    }
    fn readme(&self) -> String {
        "# Sample / サンプル\n".into()
    }
}

#[test]
fn alternate_test_protocol_cannot_bypass_inventory_phase_or_process_checks() {
    use serde_json::json;
    use sysgraf::generation::{Phase, ProcessOutcome, validate_test_plan_for, verify_tests_for};
    let profile = Alternate(
        Registry::builtin()
            .get("rust-harm-v1")
            .unwrap()
            .descriptor(),
    );
    let plan = validate_test_plan_for(json!({"summary":{"en":"Test","ja":"テスト"},"files":[
        {"path":"app/model.alt","content":"stub"},{"path":"checks/behavior.case","content":"assert behavior"}
    ],"cases":[{"name":"requested_behavior","sections":["behavior"],"expectation":{"en":"Behavior","ja":"動作"}}]}),
        &["behavior".into()].into(), &profile).unwrap();
    let output = |code, value: serde_json::Value| ProcessOutcome {
        code: Some(code),
        stdout: value.to_string(),
        stderr: String::new(),
        timed_out: false,
        truncated: false,
    };
    let built = output(0, json!(null));
    let inventory = output(0, json!(["requested_behavior"]));
    let red = output(1, json!({"passed":[],"failed":["requested_behavior"]}));
    let green = output(0, json!({"passed":["requested_behavior"],"failed":[]}));
    assert!(verify_tests_for(Phase::Red, &plan, &built, &inventory, &red, &profile).is_ok());
    assert!(verify_tests_for(Phase::Green, &plan, &built, &inventory, &green, &profile).is_ok());
    assert!(verify_tests_for(Phase::Red, &plan, &built, &inventory, &green, &profile).is_err());
    assert!(verify_tests_for(Phase::Green, &plan, &built, &inventory, &red, &profile).is_err());
    for invalid in [
        json!([]),
        json!(["other"]),
        json!(["requested_behavior", "requested_behavior"]),
    ] {
        assert!(
            verify_tests_for(
                Phase::Green,
                &plan,
                &built,
                &output(0, invalid),
                &green,
                &profile
            )
            .is_err()
        );
    }
    for invalid in [
        json!({"passed":[],"failed":[]}),
        json!({"passed":["other"],"failed":[]}),
        json!({"passed":["requested_behavior","requested_behavior"],"failed":[]}),
        json!({"passed":["requested_behavior"],"failed":["requested_behavior"]}),
        json!({"passed":["requested_behavior"],"failed":[],"ignored":["other"]}),
    ] {
        assert!(
            verify_tests_for(
                Phase::Green,
                &plan,
                &built,
                &inventory,
                &output(0, invalid),
                &profile
            )
            .is_err()
        );
    }
    let mut interrupted = green.clone();
    interrupted.timed_out = true;
    assert!(
        verify_tests_for(
            Phase::Green,
            &plan,
            &built,
            &inventory,
            &interrupted,
            &profile
        )
        .is_err()
    );
    interrupted.timed_out = false;
    interrupted.truncated = true;
    assert!(
        verify_tests_for(
            Phase::Green,
            &plan,
            &built,
            &inventory,
            &interrupted,
            &profile
        )
        .is_err()
    );
    assert!(
        verify_tests_for(
            Phase::Red,
            &plan,
            &output(1, json!(null)),
            &inventory,
            &red,
            &profile
        )
        .is_err()
    );
}

#[tokio::test]
async fn alternate_runtime_uses_its_commands_and_preserves_core_isolation() {
    use serde_json::json;
    use std::{os::unix::fs::PermissionsExt, time::Duration};
    use sysgraf::generation::{Phase, validate_test_plan_for};
    use sysgraf::generation_runtime::{Runtime, RuntimeConfig};
    let temp = tempfile::tempdir().unwrap();
    let program = temp.path().join("runtime.py");
    std::fs::write(
        &program,
        include_str!("fixtures/generation/alternate_runtime.py"),
    )
    .unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
    let mut descriptor = Registry::builtin()
        .get("rust-harm-v1")
        .unwrap()
        .descriptor();
    descriptor.id = "sample-v1".into();
    descriptor.toolchain = "test-1".into();
    let profile = Arc::new(Alternate(descriptor));
    let plan = validate_test_plan_for(json!({"summary":{"en":"Test","ja":"テスト"},"files":[
        {"path":"app/model.alt","content":"stub"},{"path":"checks/behavior.case","content":"assert behavior"}
    ],"cases":[{"name":"requested_behavior","sections":["behavior"],"expectation":{"en":"Behavior","ja":"動作"}}]}),
        &["behavior".into()].into(), profile.as_ref()).unwrap();
    let runtime = Runtime::with_profile(
        RuntimeConfig {
            program,
            image: "sample-image".into(),
            timeout: Duration::from_secs(5),
        },
        profile,
    )
    .unwrap()
    .pin()
    .await
    .unwrap();
    let red = runtime
        .run_phase(&plan.files, &plan, Phase::Red)
        .await
        .unwrap();
    assert!(red.error.is_none(), "{red:#?}");
    let mut implemented = plan.files.clone();
    implemented.insert("app/model.alt".into(), "implementation".into());
    let green = runtime
        .run_phase(&implemented, &plan, Phase::Green)
        .await
        .unwrap();
    assert!(green.error.is_none(), "{green:#?}");
    assert_eq!(red.tests_hash, green.tests_hash);
    assert_eq!(red.image, green.image);
    let calls: Vec<Vec<String>> = std::fs::read_to_string(temp.path().join("calls.jsonl"))
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert!(!calls.iter().flatten().any(|arg| arg == "cargo"));
    for action in [
        "prepare",
        "reset",
        "build",
        "inventory",
        "acceptance",
        "all",
    ] {
        assert!(
            calls.iter().any(|args| args
                .windows(2)
                .any(|pair| pair == ["sample-driver", action])),
            "missing {action}"
        );
    }
    for create in calls.iter().filter(|args| args[0] == "create") {
        for flag in [
            "--network=none",
            "--read-only",
            "--cap-drop=ALL",
            "--user=65534:65534",
            "--memory=2g",
        ] {
            assert!(create.iter().any(|arg| arg == flag));
        }
        assert!(
            !create
                .iter()
                .any(|arg| arg.starts_with("--volume") || arg.starts_with("--mount"))
        );
    }
    assert_eq!(calls.iter().filter(|args| args[0] == "rm").count(), 2);
    let archive: serde_json::Value =
        serde_json::from_slice(&std::fs::read(temp.path().join("archive.json")).unwrap()).unwrap();
    assert_eq!(archive["app/bootstrap.alt"], "fixed entry point");
    assert!(archive.get("Cargo.toml").is_none());
}

#[test]
fn runtime_packaging_uses_profile_scaffold_and_never_accepts_provider_overrides() {
    use serde_json::json;
    use sysgraf::generation::{Files, validate_test_plan_for};
    use sysgraf::generation_runtime::project_files_for;
    let profile = Alternate(
        Registry::builtin()
            .get("rust-harm-v1")
            .unwrap()
            .descriptor(),
    );
    let files = Files::from([
        ("app/model.alt".into(), "implementation".into()),
        ("checks/behavior.case".into(), "assert behavior".into()),
    ]);
    let packaged = project_files_for(&files, &profile).unwrap();
    assert_eq!(packaged["app/bootstrap.alt"], "fixed entry point");
    assert_eq!(packaged["package.lock"], "fixed dependencies");
    assert_eq!(
        packaged["checks/behavior.case"],
        files["checks/behavior.case"]
    );
    assert!(!packaged.contains_key("Cargo.toml"));
    let mut overridden = files.clone();
    overridden.insert("app/bootstrap.alt".into(), "provider override".into());
    assert!(project_files_for(&overridden, &profile).is_err());
    let source = json!({"summary":{"en":"Plan","ja":"計画"},"files":overridden.iter().map(|(path,content)|json!({"path":path,"content":content})).collect::<Vec<_>>(),
        "cases":[{"name":"requested_behavior","sections":["behavior"],"expectation":{"en":"Behavior","ja":"動作"}}]});
    assert!(
        validate_test_plan_for(
            source,
            &std::collections::BTreeSet::from(["behavior".into()]),
            &profile
        )
        .is_err()
    );
    for path in ["checks/behavior.case", "app/model.alt"] {
        let mut missing = files.clone();
        missing.remove(path);
        assert!(project_files_for(&missing, &profile).is_err());
    }
}

#[test]
fn profile_specific_files_keep_core_safety_and_immutable_tests() {
    use serde_json::json;
    use std::collections::BTreeSet;
    use sysgraf::generation::{validate_implementation_for, validate_test_plan_for};
    let builtin = Registry::builtin().get("rust-harm-v1").unwrap();
    let profile = Alternate(builtin.descriptor());
    let sections = BTreeSet::from(["behavior".into()]);
    let source = json!({"summary":{"en":"Alternate","ja":"別の言語"},"files":[
        {"path":"app/model.alt","content":"stub"},
        {"path":"checks/behavior.case","content":"assert requested behavior"}
    ],"cases":[{"name":"requested_behavior","sections":["behavior"],"expectation":{"en":"Requested behavior","ja":"要求された動作"}}]});
    let plan = validate_test_plan_for(source.clone(), &sections, &profile).unwrap();
    assert!(validate_test_plan_for(source.clone(), &sections, builtin.as_ref()).is_err());
    let implementation = json!({"summary":{"en":"Implemented","ja":"実装済み"},"files":[{"path":"app/model.alt","content":"implementation"}]});
    let result = validate_implementation_for(implementation.clone(), &plan, &profile).unwrap();
    assert_eq!(
        result.files["checks/behavior.case"],
        plan.files["checks/behavior.case"]
    );
    assert_eq!(result.files["app/model.alt"], "implementation");
    for path in [
        "checks/behavior.case",
        "app/entry.alt",
        "app/../outside.alt",
        "/app/model.alt",
        "app/.hidden.alt",
        "app/a\\b.alt",
        "src/lib.rs",
    ] {
        let mut invalid = implementation.clone();
        invalid["files"][0]["path"] = json!(path);
        assert!(
            validate_implementation_for(invalid, &plan, &profile).is_err(),
            "accepted {path}"
        );
    }
    let mut oversized = implementation;
    oversized["files"][0]["content"] = json!("x".repeat(sysgraf::generation::MAX_SOURCE_BYTES + 1));
    assert!(validate_implementation_for(oversized, &plan, &profile).is_err());
    let mut missing_tests = source;
    missing_tests["files"].as_array_mut().unwrap().pop();
    assert!(validate_test_plan_for(missing_tests, &sections, &profile).is_err());
}

#[test]
fn another_profile_can_be_registered_without_replacing_the_builtin() {
    let builtin = Registry::builtin().get("rust-harm-v1").unwrap();
    let mut descriptor = builtin.descriptor();
    descriptor.id = "test-language-v1".into();
    descriptor.language = "Test language".into();
    descriptor.toolchain = "test-1".into();
    descriptor.frameworks = vec!["Test framework".into()];
    let registry = Registry::new(vec![Arc::new(Alternate(descriptor)), builtin]).unwrap();
    let catalog = registry.catalog();
    assert_eq!(
        catalog.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(),
        ["rust-harm-v1", "test-language-v1"]
    );
    let alternate = registry.get("test-language-v1").unwrap().descriptor();
    assert_eq!(alternate.language, "Test language");
    assert_eq!(alternate.frameworks, ["Test framework"]);
}

#[test]
fn duplicate_identity_and_incomplete_metadata_cannot_enter_the_catalog() {
    let builtin = Registry::builtin().get("rust-harm-v1").unwrap();
    assert!(Registry::new(vec![builtin.clone(), builtin.clone()]).is_err());
    for id in ["", "../plugin", "--profile", "profile\nname"] {
        let mut descriptor = builtin.descriptor();
        descriptor.id = id.into();
        assert!(Registry::new(vec![Arc::new(Alternate(descriptor))]).is_err());
    }
    let mut descriptor = builtin.descriptor();
    descriptor.description.ja.clear();
    assert!(Registry::new(vec![Arc::new(Alternate(descriptor))]).is_err());
}
