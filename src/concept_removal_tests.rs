async fn removable_concept_fixture() -> (tempfile::TempDir, App) {
    let (dir, app) = fixture().await;
    let model = snapshot(&app).await.unwrap().model;
    let source = format!("# Keep this comment\n{}\n# Keep this tail\n", model::source(&json!({"nodes":{"unused":model["nodes"]["authenticate"]}})));
    tokio::fs::write(app.root.join("models/removable.k"), source).await.unwrap();
    (dir, app)
}
#[tokio::test]
async fn concept_removal_preview_save_history_and_stale_revision_are_atomic() {
    let (_dir, app) = removable_concept_fixture().await;
    let before = snapshot(&app).await.unwrap();
    let body = json!({"revision":before.revision,"id":"unused"});
    let (status, preview) = request(app.clone(), "POST", "/api/concepts/remove/preview", body.clone()).await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    let mut expected = before.model.clone(); expected["nodes"].as_object_mut().unwrap().remove("unused");
    assert_eq!(preview["model"], expected);
    assert_eq!(read_files(&app).await.unwrap(), before.files);
    let (status, saved) = request(app.clone(), "POST", "/api/concepts/remove/save", body.clone()).await;
    assert_eq!(status, StatusCode::OK, "{saved}"); assert_eq!(saved["model"], expected);
    for (file, source) in &before.files { if file != "removable.k" { assert_eq!(saved["files"][file], *source); } }
    for comment in ["# Keep this comment", "# Keep this tail"] { assert!(saved["files"]["removable.k"].as_str().unwrap().contains(comment)); }
    assert!(app.root.join(format!(".sysgraf/history/{}.json", before.revision)).exists());
    let (status, error) = request(app.clone(), "POST", "/api/concepts/remove/save", body).await;
    assert_eq!(status, StatusCode::CONFLICT); assert_eq!(error["error"], "conflict");
    assert_eq!(snapshot(&app).await.unwrap().revision, saved["revision"].as_str().unwrap());
}
#[tokio::test]
async fn concept_removal_reports_references_and_missing_ids_without_writes() {
    let (_dir, app) = removable_concept_fixture().await; let before = snapshot(&app).await.unwrap();
    for id in ["authenticate", "sign_in", "missing"] {
        let (status, error) = request(app.clone(), "POST", "/api/concepts/remove/preview", json!({"revision":before.revision,"id":id})).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{error}");
        assert_eq!(error["error"], if id == "missing" {"concept_missing"} else {"concept_referenced"});
        if id != "missing" { let refs:Value = serde_json::from_str(error["detail"].as_str().unwrap()).unwrap(); assert_eq!(refs,json!(concept_removal::references(&before.model,id))); assert!(!refs.as_array().unwrap().is_empty()); }
        assert_eq!(read_files(&app).await.unwrap(),before.files);
    }
}
#[tokio::test]
async fn concept_removal_catalog_and_queued_dispatch_match_http_behavior() {
    let (_dir, app) = removable_concept_fixture().await; let before=snapshot(&app).await.unwrap();
    let body=json!({"revision":before.revision,"id":"unused"});
    for (tool,read_only) in [("concept_remove_preview",true),("concept_remove_save",false)] {
        let catalog=automation::catalog();let definition=catalog.iter().find(|item|item["name"]==tool).expect("removal tool must be discoverable");
        assert_eq!(definition["annotations"]["readOnlyHint"],read_only);
        assert!(automation::validate(tool,&body).is_ok());
        for invalid in [json!({"id":"unused"}),json!({"revision":"base"}),json!({"revision":"base","id":"unused","cascade":true})] { assert!(automation::validate(tool,&invalid).is_err()); }
        let job=automation::dispatch(&app,"operation_start",json!({"tool":tool,"arguments":body})).await.unwrap();
        let result=tokio::time::timeout(Duration::from_secs(30),async { loop { let state=operations::get(&app,job["id"].as_str().unwrap()).await.unwrap();if !matches!(state["status"].as_str(),Some("queued"|"running")){break state;}tokio::time::sleep(Duration::from_millis(20)).await; } }).await.unwrap();
        assert_eq!(result["status"],"succeeded","{result}");assert!(result["result"]["model"]["nodes"].get("unused").is_none());
        if read_only { assert_eq!(read_files(&app).await.unwrap(),before.files); }
    }
}

#[tokio::test]
async fn concept_removal_ownership_errors_direct_users_to_source_without_modifying_files() {
    for computed in [false, true] {
        let (_dir, app) = removable_concept_fixture().await;
        if computed {
            let node = snapshot(&app).await.unwrap().model["nodes"]["unused"].clone();
            tokio::fs::write(app.root.join("models/removable.k"), format!("_owned = {{unused: {node}}}\nmodel: Project {{nodes: _owned}}\n")).await.unwrap();
        } else {
            let source = tokio::fs::read(app.root.join("models/removable.k")).await.unwrap();
            tokio::fs::write(app.root.join("models/duplicate.k"),source).await.unwrap();
        }
        let before = snapshot(&app).await.unwrap();
        let (status,error)=request(app.clone(),"POST","/api/concepts/remove/preview",json!({"revision":before.revision,"id":"unused"})).await;
        assert_eq!(status,StatusCode::UNPROCESSABLE_ENTITY,"{error}");
        assert_eq!(error["error"],"concept_remove_owner");
        assert_eq!(read_files(&app).await.unwrap(),before.files);
    }
}

#[tokio::test]
async fn large_concept_reference_errors_stay_machine_readable_without_publication() {
    let (_dir, app) = fixture().await;
    let links: serde_json::Map<String, Value> = (0..800)
        .map(|index| (format!("edge_{index:04}_{}", "x".repeat(90)), json!({"from":"authenticate","to":"identity_service","label":{"en":"Uses identity"}})))
        .collect();
    tokio::fs::write(app.root.join("models/many-references.k"), model::source(&json!({"links":links}))).await.unwrap();
    let before = snapshot(&app).await.unwrap();
    let refs = concept_removal::references(&before.model, "authenticate");
    assert!(serde_json::to_vec(&refs).unwrap().len() > 65_536, "Fixture must cross the queued diagnostic boundary");
    let job = automation::dispatch(&app, "operation_start", json!({"tool":"concept_remove_preview","arguments":{"revision":before.revision,"id":"authenticate"}})).await.unwrap();
    let result = tokio::time::timeout(Duration::from_secs(30), async {
        loop {
            let record = operations::get(&app, job["id"].as_str().unwrap()).await.unwrap();
            if !matches!(record["status"].as_str(), Some("queued"|"running")) { break record; }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }).await.unwrap();
    assert_eq!(result["status"], "failed");
    assert_eq!(result["error"]["error"], "concept_referenced");
    let detail = result["error"]["detail"].as_str().unwrap();
    assert!(detail.len() <= 65_536);
    let paths: Vec<Vec<String>> = serde_json::from_str(detail).expect("Large reference errors must remain valid structured paths");
    assert!(!paths.is_empty());
    assert!(paths.iter().all(|path| refs.contains(path)));
    assert_eq!(read_files(&app).await.unwrap(), before.files);
    assert!(!app.root.join(".sysgraf/history").exists());
}

#[tokio::test]
async fn concept_reference_pages_enumerate_all_paths_with_revision_and_input_guards() {
    let (_dir, app) = removable_concept_fixture().await;
    let links: serde_json::Map<String, Value> = (0..130)
        .map(|index| (format!("reference_{index:03}"), json!({"from":"authenticate","to":"identity_service","label":{"en":"Uses identity"}})))
        .collect();
    tokio::fs::write(app.root.join("models/references.k"), model::source(&json!({"links":links}))).await.unwrap();
    let before = snapshot(&app).await.unwrap();
    let expected = concept_removal::references(&before.model, "authenticate");
    let input = json!({"revision":before.revision,"id":"authenticate"});
    let (status, first) = request(app.clone(), "POST", "/api/concepts/references", input.clone()).await;
    assert_eq!(status, StatusCode::OK, "{first}");
    assert_eq!(first["revision"], before.revision);
    assert_eq!(first["id"], "authenticate");
    assert_eq!(first["offset"], 0); assert_eq!(first["limit"], 50);
    assert_eq!(first["total"], expected.len()); assert_eq!(first["paths"], json!(&expected[..50]));
    let mut collected = Vec::new();
    for offset in (0..expected.len()).step_by(100) {
        let page = automation::dispatch(&app, "concept_references", json!({"revision":before.revision,"id":"authenticate","offset":offset,"limit":100})).await.unwrap();
        assert_eq!(page["offset"], offset); assert_eq!(page["total"], expected.len());
        collected.extend(serde_json::from_value::<Vec<Vec<String>>>(page["paths"].clone()).unwrap());
    }
    assert_eq!(collected, expected);
    let empty = automation::dispatch(&app, "concept_references", json!({"revision":before.revision,"id":"unused"})).await.unwrap();
    assert_eq!(empty["total"], 0); assert_eq!(empty["paths"], json!([]));
    for (body, status, code) in [
        (json!({"revision":"stale","id":"authenticate"}), StatusCode::CONFLICT, "conflict"),
        (json!({"revision":before.revision,"id":"missing"}), StatusCode::UNPROCESSABLE_ENTITY, "concept_missing"),
        (json!({"revision":before.revision,"id":"authenticate","limit":0}), StatusCode::UNPROCESSABLE_ENTITY, "invalid_arguments"),
        (json!({"revision":before.revision,"id":"authenticate","limit":101}), StatusCode::UNPROCESSABLE_ENTITY, "invalid_arguments"),
        (json!({"revision":before.revision,"id":"authenticate","offset":expected.len()+1}), StatusCode::UNPROCESSABLE_ENTITY, "invalid_arguments"),
    ] {
        let (actual, error) = request(app.clone(), "POST", "/api/concepts/references", body).await;
        assert_eq!(actual, status, "{error}"); assert_eq!(error["error"], code);
    }
    let catalog=automation::catalog();let tool=catalog.iter().find(|tool|tool["name"]=="concept_references").unwrap();
    assert_eq!(tool["annotations"]["readOnlyHint"],true);
    for args in [json!({"revision":"r","id":"x","limit":0}),json!({"revision":"r","id":"x","offset":-1}),json!({"revision":"r","id":"x","cascade":true})] {assert!(automation::validate("concept_references",&args).is_err());}
    assert_eq!(read_files(&app).await.unwrap(), before.files);
    assert!(!app.root.join(".sysgraf/history").exists());
}

#[tokio::test]
async fn concept_removal_http_rejects_computed_side_effects_before_preview_or_publication() {
    let (_dir, app) = removable_concept_fixture().await;
    let original = snapshot(&app).await.unwrap();
    for (file, source) in &original.files {
        if file == "schema.k" { continue; }
        let source = if file == "workspace.k" {
            format!("schema ObservedProject(Project):\n    description: Text = {{en: str(len(nodes))}}\n\n{}", model::source(&json!({"version":original.model["version"],"name":original.model["name"],"contexts":original.model["contexts"]})))
        } else { source.clone() };
        tokio::fs::write(app.root.join("models").join(file), source.replace("model: Project", "model: ObservedProject")).await.unwrap();
    }
    let before = snapshot(&app).await.unwrap();
    assert_eq!(before.model["description"]["en"], before.model["nodes"].as_object().unwrap().len().to_string());
    for action in ["preview", "save"] {
        let (status,error)=request(app.clone(),"POST",&format!("/api/concepts/remove/{action}"),json!({"revision":before.revision,"id":"unused"})).await;
        assert_eq!(status,StatusCode::UNPROCESSABLE_ENTITY,"{error}");assert_eq!(error["error"],"concept_effect");
        assert_eq!(read_files(&app).await.unwrap(),before.files);
        assert!(!app.root.join(".sysgraf/history").exists());
    }
}

#[cfg(unix)]
#[tokio::test]
async fn concept_removal_candidate_worker_failures_preserve_source_and_history() {
    use std::os::unix::fs::PermissionsExt;
    for (mode, expected) in [("failure","invalid_kcl"),("json","invalid_kcl"),("timeout","validation_timeout"),("missing","kcl_unavailable")] {
        let (_dir, mut app) = removable_concept_fixture().await;
        let executable=app.model_worker.canonicalize().unwrap();
        let wrapper=app.root.join("candidate-fault-worker");let attempts=app.root.join("candidate-attempts");
        let script=format!("#!/usr/bin/env python3\nimport os,sys,time\nif sys.argv[1:]==['--concept-remove-candidate']:\n sys.stdin.buffer.read()\n with open({},'a') as output:output.write('candidate\\n')\n mode={}\n if mode=='timeout':time.sleep(5)\n if mode=='failure':sys.stderr.write('synthetic candidate failure');sys.exit(7)\n print('{{incomplete')\n sys.exit(0)\nos.execv({},[{}]+sys.argv[1:])\n",serde_json::to_string(&attempts).unwrap(),serde_json::to_string(mode).unwrap(),serde_json::to_string(&executable).unwrap(),serde_json::to_string(&executable).unwrap());
        tokio::fs::write(&wrapper,script).await.unwrap();std::fs::set_permissions(&wrapper,std::fs::Permissions::from_mode(0o755)).unwrap();app.model_worker=wrapper.clone();
        let before=snapshot(&app).await.unwrap();
        if mode=="timeout" {app.model_timeout=Duration::from_millis(500);}
        if mode=="missing" {tokio::fs::remove_file(&wrapper).await.unwrap();}
        for action in ["preview","save"] {
            let (status,error)=request(app.clone(),"POST",&format!("/api/concepts/remove/{action}"),json!({"revision":before.revision,"id":"unused"})).await;
            assert_eq!(status,StatusCode::UNPROCESSABLE_ENTITY,"{mode}: {error}");assert_eq!(error["error"],expected,"{mode}: {error}");
            if mode=="failure" {assert!(error["detail"].as_str().unwrap().contains("synthetic candidate failure"));}
            assert_eq!(read_files(&app).await.unwrap(),before.files);assert!(!app.root.join(".sysgraf/history").exists());
        }
        if mode!="missing" {assert_eq!(tokio::fs::read_to_string(attempts).await.unwrap(),"candidate\ncandidate\n");}
    }
}
