#[tokio::test]
async fn concept_creation_is_reviewed_atomic_and_preserves_existing_model() {
    let (_dir, app) = fixture().await;
    let before = snapshot(&app).await.unwrap();
    let mut node = before.model["nodes"]["authenticate"].clone();
    node["kind"] = json!("command");
    node["name"] = json!({"en":"Verify passkey","ja":"パスキーを検証"});
    let body = json!({"revision":before.revision,"id":"verify_passkey","file":"passkeys.k","node":node,"links":{}});
    let (status, preview) = request(app.clone(), "POST", "/api/concepts/create/preview", body.clone()).await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    let mut expected = before.model.clone();
    expected["nodes"]["verify_passkey"] = node;
    assert_eq!(preview["model"], expected);
    assert_eq!(read_files(&app).await.unwrap(), before.files);
    let (status, saved) = request(app.clone(), "POST", "/api/concepts/create/save", body.clone()).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["model"], expected);
    for (file, source) in &before.files { assert_eq!(saved["files"][file], *source); }
    assert!(app.root.join(format!(".sysgraf/history/{}.json", before.revision)).exists());
    assert_eq!(request(app.clone(), "POST", "/api/concepts/create/save", body.clone()).await.0, StatusCode::CONFLICT);
    let mut duplicate=body; duplicate["revision"]=saved["revision"].clone();
    let rejected=request(app.clone(), "POST", "/api/concepts/create/save", duplicate).await;
    assert_eq!(rejected.1["error"], "concept_exists");
    assert_eq!(snapshot(&app).await.unwrap().revision, saved["revision"]);
}

#[tokio::test]
async fn concept_handler_creation_requires_atomic_subscription_and_rejects_unrelated_edges() {
    let (_dir, app) = fixture().await;
    let before = snapshot(&app).await.unwrap();
    let mut node = before.model["nodes"]["authenticate"].clone();
    node["kind"] = json!("event_handler");
    let event = before.model["nodes"].as_object().unwrap().iter().find(|(_, n)| n["kind"] == "event").unwrap().0.clone();
    let mut body = json!({"revision":before.revision,"id":"new_handler","file":"handlers.k","node":node,"links":{}});
    assert_ne!(request(app.clone(), "POST", "/api/concepts/create/save", body.clone()).await.0, StatusCode::OK);
    assert_eq!(read_files(&app).await.unwrap(), before.files);
    body["links"]["handler_subscription"] = json!({"from":event,"to":"new_handler","label":{"en":"Handles","ja":"処理"}});
    let (status, preview) = request(app.clone(), "POST", "/api/concepts/create/preview", body.clone()).await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(preview["model"]["nodes"]["new_handler"]["kind"], "event_handler");
    assert_eq!(preview["model"]["links"]["handler_subscription"], body["links"]["handler_subscription"]);
    body["links"]["unrelated"] = json!({"from":"patient","to":"authenticate","label":{"en":"Unrelated"}});
    let rejected = request(app.clone(), "POST", "/api/concepts/create/save", body).await;
    assert_eq!(rejected.1["error"], "concept_relationship");
    assert_eq!(read_files(&app).await.unwrap(), before.files);
}

#[tokio::test]
async fn concept_invalid_input_never_changes_source() {
    let (_dir, app) = fixture().await;
    let before = snapshot(&app).await.unwrap();
    let node = before.model["nodes"]["authenticate"].clone();
    let base = json!({"revision":before.revision,"id":"invalid_candidate","file":"concepts.k","node":node,"links":{}});
    let variants = [
        ("id", json!("")), ("id", json!("x".repeat(121))),
        ("file", json!("../outside.k")), ("file", json!("schema.k")),
        ("node", json!({"kind":"unknown"})),
    ];
    for (key, value) in variants {
        let mut body=base.clone(); body[key]=value;
        assert_ne!(request(app.clone(), "POST", "/api/concepts/create/save", body).await.0, StatusCode::OK);
        assert_eq!(read_files(&app).await.unwrap(), before.files);
    }
    let mut body=base;body["node"]["context"]=json!("missing_context");
    assert_ne!(request(app.clone(), "POST", "/api/concepts/create/save", body).await.0, StatusCode::OK);
    assert_eq!(read_files(&app).await.unwrap(), before.files);
}

#[tokio::test]
async fn concept_creation_tools_expose_and_dispatch_the_same_commands() {
    let (_dir, app) = fixture().await;
    let before=snapshot(&app).await.unwrap();
    let body=json!({"revision":before.revision,"id":"tool_concept","file":"concepts.k","node":before.model["nodes"]["authenticate"],"links":{}});
    for stage in ["preview","save"] {
        let name=format!("concept_create_{stage}");
        assert!(automation::validate(&name,&body).is_ok(),"{name} missing from catalog");
        let (status,result)=request(app.clone(),"POST","/api/tools/call",json!({"name":name,"arguments":body})).await;
        assert_eq!(status,StatusCode::OK,"{result}");
        assert_eq!(result["model"]["nodes"]["tool_concept"],body["node"]);
        if stage=="preview" { assert_eq!(read_files(&app).await.unwrap(),before.files); }
    }
}

#[tokio::test]
async fn concept_creation_is_available_to_queued_operations() {
    let (_dir, app) = fixture().await;
    let before = snapshot(&app).await.unwrap();
    let body=json!({"revision":before.revision,"id":"queued_concept","file":"concepts.k","node":before.model["nodes"]["authenticate"]});
    for name in ["concept_create_preview", "concept_create_save"] {
        let record=automation::dispatch(&app,"operation_start",json!({"tool":name,"arguments":body})).await.unwrap();
        let id=record["id"].as_str().unwrap();
        let result=tokio::time::timeout(Duration::from_secs(30),async {
            loop {
                let state=operations::get(&app,id).await.unwrap();
                if !matches!(state["status"].as_str(),Some("queued"|"running")) { break state; }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        }).await.unwrap();
        assert_eq!(result["status"],"succeeded","{result}");
        assert_eq!(result["result"]["model"]["nodes"]["queued_concept"],body["node"]);
        if name.ends_with("preview") { assert_eq!(read_files(&app).await.unwrap(),before.files); }
    }
    assert!(snapshot(&app).await.unwrap().model["nodes"].get("queued_concept").is_some());
}

#[tokio::test]
async fn concept_creation_accepts_schema_default_sketch_examples() {
    let (_dir, app) = fixture().await;
    let before=snapshot(&app).await.unwrap();
    let mut node=before.model["nodes"]["authenticate"].clone();
    node["kind"]=json!("view");
    node["sketch"]=json!({"title":{"en":"Passkey prompt","ja":"パスキー画面"},"elements":[{"id":"confirm","kind":"action","label":{"en":"Continue","ja":"続ける"}}]});
    let body=json!({"revision":before.revision,"id":"passkey_screen","file":"screens.k","node":node});
    let (status,result)=request(app.clone(),"POST","/api/concepts/create/preview",body).await;
    assert_eq!(status,StatusCode::OK,"{result}");
    assert_eq!(result["model"]["nodes"]["passkey_screen"]["sketch"]["elements"][0]["value"],json!({"en":"","ja":""}));
    assert_eq!(read_files(&app).await.unwrap(),before.files);
}

#[tokio::test]
async fn concept_creation_rejects_computed_changes_to_existing_metadata() {
    let (_dir, app)=fixture().await;
    for name in ["workspace.k","identity.k","scheduling.k"] { tokio::fs::remove_file(app.root.join("models").join(name)).await.unwrap(); }
    let source=include_str!("../docs/examples/task-scenario.k").replace("model: Project {","model: ObservedProject {");
    let start=source.find("    \"description\": {").unwrap();
    let end=source[start..].find("    \"contexts\": {").unwrap()+start;
    let source=format!("schema ObservedProject(Project):\n    description: Text = {{en: str(len(nodes))}}\n\n{}{}",&source[..start],&source[end..]);
    tokio::fs::write(app.root.join("models/example.k"),source).await.unwrap();
    let before=snapshot(&app).await.unwrap();
    let node=before.model["nodes"]["add"].clone();
    let body=json!({"revision":before.revision,"id":"new_command","file":"concepts.k","node":node});
    let (status,result)=request(app.clone(),"POST","/api/concepts/create/preview",body).await;
    assert_eq!(status,StatusCode::UNPROCESSABLE_ENTITY,"{result}");
    assert_eq!(result["error"],"concept_effect");
    assert_eq!(read_files(&app).await.unwrap(),before.files);
}
