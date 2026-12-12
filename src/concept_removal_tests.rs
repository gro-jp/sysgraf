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
