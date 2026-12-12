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

#[tokio::test]
async fn literal_module_grows_context_concept_and_subscription_without_rewriting_neighbors() {
    let (_dir, app) = fixture().await;
    let source = "# Keep this module comment\nmodel: Project {}\n";
    tokio::fs::write(app.root.join("models/fragment.k"), source).await.unwrap();
    let before = snapshot(&app).await.unwrap();
    let context = json!({"revision":before.revision,"id":"new_boundary","file":"fragment.k","name":{"en":"New boundary","ja":"新しい境界"}});
    let (status, preview) = request(app.clone(), "POST", "/api/contexts/create/preview", context.clone()).await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(read_files(&app).await.unwrap(), before.files);
    let (status, context_saved) = request(app.clone(), "POST", "/api/contexts/create/save", context.clone()).await;
    assert_eq!(status, StatusCode::OK, "{context_saved}");
    assert_eq!(context_saved["model"], preview["model"]);
    assert_eq!(request(app.clone(), "POST", "/api/contexts/create/save", context).await.0, StatusCode::CONFLICT);
    let mut node = before.model["nodes"]["authenticate"].clone();
    node["kind"] = json!("event_handler");
    node["context"] = json!("new_boundary");
    node["intent"] = json!("");
    let event = before.model["nodes"].as_object().unwrap().iter().find(|(_, n)| n["kind"] == "event").unwrap().0.clone();
    let input = json!({"revision":context_saved["revision"],"id":"added_handler","file":"fragment.k","node":node,"links":{"added_subscription":{"from":event,"to":"added_handler","label":{"en":"Handles","ja":"処理する"}}}});
    let saved_files = read_files(&app).await.unwrap();
    let (status, preview) = request(app.clone(), "POST", "/api/concepts/create/preview", input.clone()).await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(read_files(&app).await.unwrap(), saved_files);
    let (status, saved) = request(app.clone(), "POST", "/api/concepts/create/save", input.clone()).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let mut expected = context_saved["model"].clone();
    expected["nodes"]["added_handler"] = node;
    expected["links"]["added_subscription"] = input["links"]["added_subscription"].clone();
    assert_eq!(saved["model"], expected);
    assert_eq!(preview["model"], expected);
    assert!(saved["files"]["fragment.k"].as_str().unwrap().starts_with("# Keep this module comment\nmodel: Project {"));
    for (file, text) in before.files.iter().filter(|(file, _)| file.as_str() != "fragment.k") {
        assert_eq!(saved["files"][file], *text);
    }
    assert_eq!(request(app.clone(), "POST", "/api/concepts/create/save", input).await.0, StatusCode::CONFLICT);
}

#[tokio::test]
async fn literal_context_module_accepts_first_relationship_without_other_changes() {
    let (_dir, app) = fixture().await;
    let source = "# Keep context declarations\nmodel: Project {contexts: {}}\n";
    tokio::fs::write(app.root.join("models/links-fragment.k"), source).await.unwrap();
    let before = snapshot(&app).await.unwrap();
    let input = json!({"revision":before.revision,"id":"added_link","file":"links-fragment.k","from":"patient","to":"authenticate","label":{"en":"Requests","ja":"依頼する"}});
    let (status, preview) = request(app.clone(), "POST", "/api/relationships/create/preview", input.clone()).await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(read_files(&app).await.unwrap(), before.files);
    let (status, saved) = request(app.clone(), "POST", "/api/relationships/create/save", input).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let mut expected = before.model.clone();
    expected["links"]["added_link"] = json!({"from":"patient","to":"authenticate","label":{"en":"Requests","ja":"依頼する"}});
    assert_eq!(saved["model"], expected);
    assert_eq!(preview["model"], expected);
    assert!(saved["files"]["links-fragment.k"].as_str().unwrap().contains("contexts: {}"));
    for (file, text) in before.files.iter().filter(|(file, _)| file.as_str() != "links-fragment.k") {
        assert_eq!(saved["files"][file], *text);
    }
}
