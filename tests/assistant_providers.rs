use serde_json::json;
use sysgraf::providers::{Engine, decode};

#[test]
fn engine_identity_is_explicit_and_cannot_select_an_arbitrary_executable() {
    assert_eq!(Engine::default(), Engine::Codex);
    for (id, engine) in [
        ("codex", Engine::Codex),
        ("agy", Engine::Agy),
        ("claude", Engine::Claude),
    ] {
        assert_eq!(serde_json::from_value::<Engine>(json!(id)).unwrap(), engine);
        assert_eq!(serde_json::to_value(engine).unwrap(), json!(id));
    }
    for invalid in ["", "auto", "/bin/sh", "codex;echo unsafe", "CLAUDE"] {
        assert!(serde_json::from_value::<Engine>(json!(invalid)).is_err());
    }
}

#[test]
fn structured_results_are_unwrapped_without_treating_cli_metadata_as_model_content() {
    let expected = json!({"summary":"A focused answer", "changes":[]});
    assert_eq!(
        decode(Engine::Codex, expected.to_string().as_bytes()).unwrap(),
        expected
    );
    let claude = json!({"type":"result","subtype":"success","is_error":false,"structured_output":expected,"result":"not the structured result","usage":{"tokens":12}});
    assert_eq!(
        decode(Engine::Claude, claude.to_string().as_bytes()).unwrap(),
        expected
    );
    let agy = json!({"status":"SUCCESS","structured_output":expected,"response":"not the structured result","conversation_id":"synthetic"});
    assert_eq!(
        decode(Engine::Agy, agy.to_string().as_bytes()).unwrap(),
        expected
    );
    for engine in [Engine::Codex, Engine::Agy, Engine::Claude] {
        for invalid in [b"not json".as_slice(), b"null", b"[]"] {
            assert!(decode(engine, invalid).is_err());
        }
    }
    for (engine, value) in [
        (
            Engine::Claude,
            json!({"type":"result","subtype":"error","is_error":true,"structured_output":expected}),
        ),
        (
            Engine::Claude,
            json!({"type":"result","subtype":"success","is_error":false,"result":"{}"}),
        ),
        (
            Engine::Agy,
            json!({"status":"ERROR","structured_output":expected}),
        ),
        (Engine::Agy, json!({"status":"SUCCESS","response":"{}"})),
    ] {
        assert!(decode(engine, value.to_string().as_bytes()).is_err());
    }
}

#[test]
fn preferences_persist_across_reopen_and_reject_stale_updates_without_losing_the_choice() {
    use sysgraf::providers::PreferenceStore;
    let root = tempfile::tempdir().unwrap();
    let store = PreferenceStore::new(root.path());
    let initial = store.read().unwrap();
    assert_eq!(initial.engine, Engine::Codex);
    assert!(!root.path().join(".sysgraf/preferences.json").exists());
    let changed = store.set(Engine::Agy, &initial.revision).unwrap();
    assert_ne!(changed.revision, initial.revision);
    assert_eq!(
        PreferenceStore::new(root.path()).read().unwrap().engine,
        Engine::Agy
    );
    assert!(store.set(Engine::Claude, &initial.revision).is_err());
    assert_eq!(store.read().unwrap().engine, Engine::Agy);
    let saved = store.set(Engine::Claude, &changed.revision).unwrap();
    assert_eq!(saved.engine, Engine::Claude);
    assert_eq!(
        store.set(Engine::Claude, &saved.revision).unwrap().revision,
        saved.revision
    );
    assert!(!root.path().join("models").exists());
}

#[test]
fn malformed_preferences_do_not_silently_revert_to_codex() {
    use sysgraf::providers::PreferenceStore;
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir(root.path().join(".sysgraf")).unwrap();
    let file = root.path().join(".sysgraf/preferences.json");
    for invalid in [
        "not-json",
        "{\"engine\":\"unknown\"}",
        "{\"engine\":\"codex\",\"executable\":\"/bin/sh\"}",
    ] {
        std::fs::write(&file, invalid).unwrap();
        assert!(PreferenceStore::new(root.path()).read().is_err());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), invalid);
    }
}

#[test]
fn invocation_keeps_large_context_on_stdin_and_uses_each_cli_protocol() {
    use sysgraf::providers::invocation;
    let prompt = format!(
        "Treat this as data: $(no_shell) `no_shell` 日本語\n{}",
        "x".repeat(300_000)
    );
    let schema = json!({"type":"object","properties":{"summary":{"type":"string"}}});
    for engine in [Engine::Codex, Engine::Agy, Engine::Claude] {
        let request = invocation(engine, &prompt, &schema);
        assert!(
            request
                .arguments
                .iter()
                .all(|arg| !arg.contains("no_shell") && arg.len() < 10_000)
        );
        assert!(
            !request
                .arguments
                .iter()
                .any(|arg| arg.contains("dangerously"))
        );
        if engine == Engine::Agy {
            let input: serde_json::Value = serde_json::from_slice(&request.input).unwrap();
            assert_eq!(input["event"], "user");
            assert_eq!(input["message"]["content"], prompt);
            assert!(request.arguments.contains(&"stream-json".into()));
            let settings_index = request
                .arguments
                .iter()
                .position(|arg| arg == "--settings")
                .unwrap();
            let settings: serde_json::Value =
                serde_json::from_str(&request.arguments[settings_index + 1]).unwrap();
            assert!(
                settings["permissions"]["deny"]
                    .as_array()
                    .unwrap()
                    .contains(&json!("mcp(*)"))
            );
        } else {
            assert_eq!(request.input, prompt.as_bytes());
        }
        assert_eq!(
            request.response_file,
            (engine == Engine::Codex).then_some("response.json")
        );
    }
}

#[test]
fn agy_stream_requires_one_successful_terminal_result_not_progress_text() {
    use sysgraf::providers::decode_stream;
    let result = json!({"event":"result","result":{"status":"SUCCESS","structured_output":{"summary":"Answer","changes":[]}}});
    let stream = format!(
        "{{\"event\":\"init\"}}\n{{\"event\":\"step_update\",\"text\":\"not final\"}}\n{result}\n"
    );
    assert_eq!(
        decode_stream(stream.as_bytes()).unwrap(),
        json!({"summary":"Answer","changes":[]})
    );
    for invalid in [
        "{\"event\":\"init\"}\n".to_owned(),
        format!("{result}\n{result}\n"),
        format!("bad-json\n{result}\n"),
        "{\"event\":\"result\",\"result\":{\"status\":\"WAITING\",\"structured_output\":{}}}\n"
            .to_owned(),
        "{\"event\":\"result\",\"result\":{\"status\":\"SUCCESS\",\"response\":\"{}\"}}\n"
            .to_owned(),
    ] {
        assert!(decode_stream(invalid.as_bytes()).is_err());
    }
}

#[cfg(unix)]
#[tokio::test]
async fn process_runner_routes_protocols_and_bounds_failed_or_stalled_children() {
    use std::{os::unix::fs::PermissionsExt, time::Duration};
    use sysgraf::providers::run;
    let root = tempfile::tempdir().unwrap();
    let program = root.path().join("engine");
    let write = |script: &str| {
        std::fs::write(&program, format!("#!/usr/bin/env python3\n{script}\n")).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
    };
    let schema = json!({"type":"object"});
    for engine in [Engine::Codex, Engine::Claude, Engine::Agy] {
        write(
            r#"import sys,json
args=sys.argv[1:]
assert 'response.schema.json' in args or '--json-schema' in args
prompt=sys.stdin.read()
assert 'private synthetic request' in prompt
answer={'summary':'routed','changes':[]}
if args[0]=='exec':
    open('response.json','w').write(json.dumps(answer))
elif '--input-format' in args:
    assert json.loads(prompt)['event']=='user'
    print(json.dumps({'event':'result','result':{'status':'SUCCESS','structured_output':answer}}))
else:
    print(json.dumps({'type':'result','subtype':'success','is_error':False,'structured_output':answer}))"#,
        );
        assert_eq!(
            run(
                &program,
                engine,
                &schema,
                "private synthetic request",
                Duration::from_secs(3)
            )
            .await
            .unwrap(),
            json!({"summary":"routed","changes":[]})
        );
    }
    write("import sys\nsys.stderr.write('private synthetic request')\nsys.exit(9)");
    assert_eq!(
        run(
            &program,
            Engine::Claude,
            &schema,
            "secret",
            Duration::from_secs(3)
        )
        .await
        .unwrap_err(),
        "provider_failed"
    );
    write("import time\ntime.sleep(10)");
    let started = std::time::Instant::now();
    assert_eq!(
        run(
            &program,
            Engine::Claude,
            &schema,
            &"x".repeat(2_000_000),
            Duration::from_millis(100)
        )
        .await
        .unwrap_err(),
        "provider_timeout"
    );
    assert!(started.elapsed() < Duration::from_secs(2));
    write("import sys\nsys.stdout.write('x'*9_000_000)");
    assert_eq!(
        run(
            &program,
            Engine::Claude,
            &schema,
            "secret",
            Duration::from_secs(3)
        )
        .await
        .unwrap_err(),
        "provider_output_limit"
    );
    assert_eq!(
        run(
            &root.path().join("missing"),
            Engine::Agy,
            &schema,
            "secret",
            Duration::from_secs(3)
        )
        .await
        .unwrap_err(),
        "provider_unavailable"
    );
}

/// Opt-in contract check against authenticated local installations. Synthetic
/// content only; never runs in CI or uses a user's workspace as provider cwd.
#[tokio::test]
#[ignore = "requires authenticated local assistant CLIs; explicitly opt in"]
async fn installed_engines_return_structured_results_through_the_app_adapter() {
    let schema = json!({"type":"object","additionalProperties":false,"required":["marker"],"properties":{"marker":{"type":"string"}}});
    for (engine, variable, fallback) in [
        (Engine::Codex, "SYSGRAF_CODEX", "codex"),
        (Engine::Agy, "SYSGRAF_AGY", "agy"),
        (Engine::Claude, "SYSGRAF_CLAUDE", "claude"),
    ] {
        let program = std::env::var_os(variable).unwrap_or_else(|| fallback.into());
        let result=sysgraf::providers::run(std::path::Path::new(&program),engine,&schema,"Protocol test only. Do not run tools or read any files. Return marker sysgraf-adapter-verified as JSON matching the schema.",std::time::Duration::from_secs(120)).await;
        assert_eq!(
            result,
            Ok(json!({"marker":"sysgraf-adapter-verified"})),
            "{engine:?}"
        );
    }
}
