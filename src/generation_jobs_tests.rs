#[cfg(unix)]
#[tokio::test]
async fn generation_jobs_preserve_reviewed_inputs_and_red_green_evidence() {
    use std::os::unix::fs::PermissionsExt;
    let (_dir, mut app) = fixture().await;
    app.assistant.claude = app.root.join("missing-claude-must-not-run");
    let before = snapshot(&app).await.unwrap();
    let source =
        specifications::capture("demo", before.files.clone(), before.model.clone(), vec![])
            .unwrap();
    let text = json!({"en":"Task app", "ja":"タスクアプリ"});
    let drafts: Vec<specifications::Draft> = serde_json::from_value(json!([{
        "title":text,"summary":text,"sections":[{"id":"tasks","kind":"behavior_tests","status":"proposed","title":text,"content":text,"sources":[]}]
    }])).unwrap();
    let hash = specifications::artifact_hash(&source, &drafts);
    let spec_id = Uuid::new_v4().to_string();
    let spec_path = app
        .root
        .join(format!(".sysgraf/specifications/{spec_id}.json"));
    tokio::fs::create_dir_all(spec_path.parent().unwrap())
        .await
        .unwrap();
    let mut stored = json!({"id":spec_id,"status":"ready","created_at":1,"error":"","source":source,"drafts":drafts,"reviewed_at":null});
    tokio::fs::write(&spec_path, stored.to_string())
        .await
        .unwrap();
    let runtime_path = app.root.join("runtime.py");
    tokio::fs::write(
        &runtime_path,
        include_str!("../tests/fixtures/generation/runtime.py"),
    )
    .await
    .unwrap();
    tokio::fs::set_permissions(&runtime_path, std::fs::Permissions::from_mode(0o700))
        .await
        .unwrap();
    app.generator.program = runtime_path;
    app.generator.image = "test-image".into();
    let names = [
        "renders_task_form",
        "rejects_blank_title",
        "stores_trimmed_title_and_escapes_html",
    ];
    let plan = json!({"summary":text,"files":[
        {"path":"src/lib.rs","content":"pub fn router() -> axum::Router { axum::Router::new() }"},
        {"path":"tests/acceptance.rs","content":include_str!("../tests/fixtures/generation/acceptance.rs")}
    ],"cases":names.iter().map(|name|json!({"name":name,"sections":["tasks"],"expectation":text})).collect::<Vec<_>>()});
    let implementation = json!({"summary":text,"files":[{"path":"src/lib.rs","content":include_str!("../tests/fixtures/generation/implementation.rs")},{"path":"src/helper.rs","content":"// retained implementation module"}]});
    // Exact fixture responses are JSON strings in Python, never shell substitutions.
    let script = format!(
        "python3 - <<'PYCODE'\nimport json\nprompt=open('prompt.txt').read()\nschema=json.load(open('response.schema.json'))\nassert 'SYSGRAF_CODE_GENERATION' in prompt\nplan=json.loads({})\nimplementation=json.loads({})\nif 'COMPILER_REPAIR' in prompt:\n assert 'missing lifetime specifier' in prompt\n plan['files'][1]['content']+='\\n// compiler repair'\nif 'IMPLEMENTATION_REPAIR' in prompt:\n assert 'generation_phase' in prompt\n implementation['files']=implementation['files'][:1]\n implementation['files'][0]['content']+='\\n// implementation repair '+str(len(prompt))\njson.dump(plan if 'cases' in schema['properties'] else implementation,open('response.json','w'))\nPYCODE",
        serde_json::to_string(&plan.to_string()).unwrap(),
        serde_json::to_string(&implementation.to_string()).unwrap()
    );
    tokio::fs::write(app.root.join("mode"), "repair_both").await.unwrap();
    fake_codex(&mut app, &script).await;
    let input = json!({"specification":spec_id,"artifact_hash":hash,"generator":"rust-harm-v1"});
    let (status, error) = request(
        app.clone(),
        "POST",
        "/api/projects/demo/generations",
        input.clone(),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{error}");
    assert_eq!(error["error"], "spec_review_required");
    assert!(!app.root.join("calls.jsonl").exists());
    stored["reviewed_at"] = json!(2);
    tokio::fs::write(&spec_path, stored.to_string())
        .await
        .unwrap();
    let slot = app.generation_slot.lock().await;
    let (status, created) = request(
        app.clone(),
        "POST",
        "/api/projects/demo/generations",
        input.clone(),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{created}");
    assert_eq!(created["engine"], "codex");
    let preferences = providers::PreferenceStore::new(&app.root);
    preferences.set(providers::Engine::Claude, &preferences.read().unwrap().revision).unwrap();
    assert!(created.get("source").is_none());
    let id = created["id"].as_str().unwrap();
    let route = format!("/api/projects/demo/generations/{id}");
    let (status, busy) = request(
        app.clone(),
        "POST",
        "/api/projects/demo/generations",
        input.clone(),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{busy}");
    drop(slot);
    let mut finished = false;
    for _ in 0..800 {
        let (_, state) = request(app.clone(), "GET", &route, Value::Null).await;
        if ["ready", "failed", "interrupted"].contains(&state["status"].as_str().unwrap()) {
            assert_eq!(state["status"], "ready", "{state}");
            finished = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(finished);
    preferences.set(providers::Engine::Codex, &preferences.read().unwrap().revision).unwrap();
    let (_, bundle) = request(app.clone(), "GET", &format!("{route}/bundle"), Value::Null).await;
    let attempts = bundle["planning_attempts"].as_array().unwrap();
    assert_eq!(attempts.len(), 2);
    assert_eq!(attempts[0]["execution"]["error"], "generation_compile");
    assert!(attempts[0]["execution"]["build"]["stderr"].as_str().unwrap().contains("missing lifetime specifier"));
    assert_eq!(attempts[1]["execution"], bundle["red"]);
    assert_ne!(attempts[0]["plan"]["files"], bundle["plan"]["files"]);
    assert_eq!(attempts[0]["plan"]["cases"], bundle["plan"]["cases"]);
    let implementations = bundle["implementation_attempts"].as_array().unwrap();
    assert_eq!(implementations.len(), 2);
    assert_eq!(implementations[0]["execution"]["error"], "generation_phase");
    assert_eq!(implementations[1]["execution"], bundle["green"]);
    assert_eq!(bundle["implementation"]["files"]["src/helper.rs"], "// retained implementation module");
    for attempt in implementations {
        assert_eq!(attempt["implementation"]["files"]["tests/acceptance.rs"], bundle["plan"]["files"]["tests/acceptance.rs"]);
        assert_eq!(attempt["execution"]["tests_hash"], bundle["red"]["tests_hash"]);
    }
    assert_eq!(bundle["source"]["artifact_hash"], hash);
    assert_eq!(bundle["source"]["source"]["revision"], before.revision);
    assert_eq!(
        bundle["red"]["observation"]["failed"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    assert_eq!(
        bundle["green"]["observation"]["passed"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    assert_eq!(bundle["red"]["tests_hash"], bundle["green"]["tests_hash"]);
    assert_eq!(bundle["red"]["image"], bundle["green"]["image"]);
    assert_eq!(
        bundle["plan"]["files"]["tests/acceptance.rs"],
        bundle["implementation"]["files"]["tests/acceptance.rs"]
    );
    assert!(bundle["reviewed_at"].is_null());
    assert_eq!(read_files(&app).await.unwrap(), before.files);
    app.projects = Default::default();
    app.generation_jobs = Default::default();
    let (_, persisted) = request(app.clone(), "GET", &format!("{route}/bundle"), Value::Null).await;
    assert_eq!(persisted, bundle);
    let fingerprint = bundle["artifact_hash"].as_str().unwrap();
    let (status, rejected) = request(
        app.clone(),
        "POST",
        &format!("{route}/export"),
        json!({"artifact_hash":fingerprint,"format":"tar"}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{rejected}");
    assert_eq!(rejected["error"], "generation_review_required");
    let (status, _) = request(
        app.clone(),
        "POST",
        &format!("{route}/review"),
        json!({"artifact_hash":"stale"}),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, reviewed) = request(
        app.clone(),
        "POST",
        &format!("{route}/review"),
        json!({"artifact_hash":fingerprint}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{reviewed}");
    assert!(reviewed["reviewed_at"].as_u64().is_some());
    assert_eq!(reviewed["artifact_hash"], fingerprint);
    let (_, again) = request(
        app.clone(),
        "POST",
        &format!("{route}/review"),
        json!({"artifact_hash":fingerprint}),
    )
    .await;
    assert_eq!(again, reviewed);
    let (status, _) = request(
        app.clone(),
        "POST",
        &format!("{route}/export"),
        json!({"artifact_hash":"stale","format":"json"}),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, exported) = request(
        app.clone(),
        "POST",
        &format!("{route}/export"),
        json!({"artifact_hash":fingerprint,"format":"json"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{exported}");
    let download: Value = serde_json::from_str(exported["content"].as_str().unwrap()).unwrap();
    assert_eq!(download["evidence"]["artifact_hash"], fingerprint);
    assert_eq!(download["evidence"]["reviewed_at"], reviewed["reviewed_at"]);
    assert_eq!(
        download["files"]["tests/acceptance.rs"],
        bundle["plan"]["files"]["tests/acceptance.rs"]
    );
    assert!(
        download["files"]["Cargo.lock"]
            .as_str()
            .unwrap()
            .contains("axum")
    );
    let (status, exported) = request(
        app.clone(),
        "POST",
        &format!("{route}/export"),
        json!({"artifact_hash":fingerprint,"format":"tar"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{exported}");
    assert_eq!(exported["encoding"], "base64");
    assert_eq!(exported["mime"], "application/x-tar");
    use base64::Engine as _;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(exported["content"].as_str().unwrap())
        .unwrap();
    let mut archive = tar::Archive::new(bytes.as_slice());
    let mut files = BTreeMap::new();
    for entry in archive.entries().unwrap() {
        use std::io::Read;
        let mut entry = entry.unwrap();
        assert!(entry.header().entry_type().is_file());
        let path = entry.path().unwrap().to_string_lossy().into_owned();
        assert!(!path.starts_with('/') && !path.contains(".."));
        let mut content = String::new();
        entry.read_to_string(&mut content).unwrap();
        files.insert(path, content);
    }
    for path in [
        "src/main.rs",
        "src/lib.rs",
        "tests/acceptance.rs",
        "Cargo.toml",
        "Cargo.lock",
        "static/htmx.min.js",
        "HTMX-LICENSE.txt",
        "SYSGRAF-SCAFFOLD-LICENSE-MIT",
        "SYSGRAF-SCAFFOLD-LICENSE-APACHE",
        "SYSGRAF-GENERATION.json",
        "README.md",
    ] {
        assert!(files.contains_key(path), "missing {path}");
    }
    let evidence: Value = serde_json::from_str(&files["SYSGRAF-GENERATION.json"]).unwrap();
    assert_eq!(evidence["artifact_hash"], fingerprint);
    assert!(files["README.md"].contains("cargo test --locked"));
    let (status, _) = request(
        app.clone(),
        "POST",
        &format!("{route}/export"),
        json!({"artifact_hash":fingerprint,"format":"zip"}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (_, listed) = request(
        app.clone(),
        "GET",
        "/api/projects/demo/generations",
        Value::Null,
    )
    .await;
    assert_eq!(listed["generations"].as_array().unwrap().len(), 1);
    let (_, other) = request(
        app.clone(),
        "POST",
        "/api/projects",
        json!({"name":"Other"}),
    )
    .await;
    let (status, _) = request(
        app.clone(),
        "GET",
        &format!(
            "/api/projects/{}/generations/{id}",
            other["id"].as_str().unwrap()
        ),
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // A durable nonterminal checkpoint without a live owner is interrupted;
    // reads must not replay provider or container work after restart.
    let interrupted_id = Uuid::new_v4().to_string();
    let mut interrupted = bundle.clone();
    interrupted["id"] = json!(interrupted_id);
    interrupted["status"] = json!("testing_green");
    interrupted.as_object_mut().unwrap().remove("artifact_hash");
    tokio::fs::write(
        app.root
            .join(format!(".sysgraf/generations/{interrupted_id}.json")),
        interrupted.to_string(),
    )
    .await
    .unwrap();
    let calls_before = tokio::fs::read(app.root.join("calls.jsonl")).await.unwrap();
    let (_, state) = request(
        app.clone(),
        "GET",
        &format!("/api/projects/demo/generations/{interrupted_id}"),
        Value::Null,
    )
    .await;
    assert_eq!(state["status"], "interrupted");
    assert_eq!(state["error"], "generation_interrupted");
    assert_eq!(
        tokio::fs::read(app.root.join("calls.jsonl")).await.unwrap(),
        calls_before
    );
    tokio::fs::write(app.root.join("mode"), "compile_always").await.unwrap();
    let (_, exhausted) = request(app.clone(), "POST", "/api/projects/demo/generations", input.clone()).await;
    let exhausted_route = format!("/api/projects/demo/generations/{}/bundle", exhausted["id"].as_str().unwrap());
    let mut exhausted_done = false;
    for _ in 0..800 {
        let (_, state) = request(app.clone(), "GET", &exhausted_route, Value::Null).await;
        if state["status"] == "failed" {
            assert_eq!(state["error"], "generation_compile");
            assert_eq!(state["planning_attempts"].as_array().unwrap().len(), 3);
            assert!(state["implementation"].is_null());
            assert!(state["green"].is_null());
            exhausted_done = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(exhausted_done);
    tokio::fs::write(app.root.join("mode"), "green_always").await.unwrap();
    let (_, exhausted) = request(app.clone(), "POST", "/api/projects/demo/generations", input.clone()).await;
    let exhausted_route = format!("/api/projects/demo/generations/{}/bundle", exhausted["id"].as_str().unwrap());
    let mut exhausted_done = false;
    for _ in 0..800 {
        let (_, state) = request(app.clone(), "GET", &exhausted_route, Value::Null).await;
        if state["status"] == "failed" {
            assert_eq!(state["error"], "generation_phase");
            let attempts = state["implementation_attempts"].as_array().unwrap();
            assert_eq!(attempts.len(), 3);
            for attempt in attempts {
                assert_eq!(attempt["implementation"]["files"]["tests/acceptance.rs"], state["plan"]["files"]["tests/acceptance.rs"]);
                assert_eq!(attempt["execution"]["tests_hash"], state["red"]["tests_hash"]);
            }
            exhausted_done = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(exhausted_done);
    // A compiler repair cannot trade away an original expectation.
    tokio::fs::write(app.root.join("mode"), "compile_once").await.unwrap();
    tokio::fs::write(app.root.join("build_count"), "0").await.unwrap();
    let weakening = script.replace(" assert 'missing lifetime specifier' in prompt", " assert 'missing lifetime specifier' in prompt\n plan['cases'][0]['expectation']['en']='Weakened requirement'");
    fake_codex(&mut app, &weakening).await;
    let (_, changed) = request(app.clone(), "POST", "/api/projects/demo/generations", input.clone()).await;
    let changed_route = format!("/api/projects/demo/generations/{}/bundle", changed["id"].as_str().unwrap());
    let mut changed_done = false;
    for _ in 0..800 {
        let (_, state) = request(app.clone(), "GET", &changed_route, Value::Null).await;
        if state["status"] == "failed" {
            assert_eq!(state["error"], "generation_tests_changed");
            assert_eq!(state["planning_attempts"].as_array().unwrap().len(), 1);
            assert_eq!(state["rejected"]["stage"], "test_plan");
            assert_eq!(state["plan"]["cases"], state["planning_attempts"][0]["plan"]["cases"]);
            assert!(state["implementation"].is_null());
            changed_done = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(changed_done);
    fake_codex(&mut app, "echo '{}' > response.json").await;
    let (_, failed) = request(app.clone(), "POST", "/api/projects/demo/generations", input).await;
    let failed_id = failed["id"].as_str().unwrap();
    let mut failed_done = false;
    for _ in 0..400 {
        let (_, state) = request(
            app.clone(),
            "GET",
            &format!("/api/projects/demo/generations/{failed_id}/bundle"),
            Value::Null,
        )
        .await;
        if state["status"] == "failed" {
            assert!(state["red"].is_null());
            assert_eq!(state["rejected"]["stage"], "test_plan");
            assert_eq!(state["rejected"]["candidate"], json!({}));
            assert_eq!(state["rejected"]["omitted"], false);
            assert!(state["implementation"].is_null());
            assert!(state["green"].is_null());
            assert!(!state["error"].as_str().unwrap().is_empty());
            failed_done = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(failed_done);
    assert_eq!(read_files(&app).await.unwrap(), before.files);
}
