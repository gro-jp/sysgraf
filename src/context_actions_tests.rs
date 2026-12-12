#[tokio::test]
async fn bounded_context_creation_previews_then_saves_only_the_new_context() {
    let (_dir, app) = fixture().await;
    let before = snapshot(&app).await.unwrap();
    let name = json!({"en":"Clinical records","ja":"診療記録"});
    let input = json!({"revision":before.revision,"id":"clinical_records","file":"clinical-context.k","name":name});
    let (status, preview) = request(app.clone(), "POST", "/api/contexts/create/preview", input.clone()).await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    let mut expected = before.model.clone();
    expected["contexts"]["clinical_records"] = name;
    assert_eq!(preview["model"], expected);
    assert_eq!(read_files(&app).await.unwrap(), before.files);
    let (status, saved) = request(app.clone(), "POST", "/api/contexts/create/save", input.clone()).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["model"], expected);
    for (file, source) in &before.files { assert_eq!(saved["files"][file], *source); }
    assert!(app.root.join(format!(".sysgraf/history/{}.json", before.revision)).exists());
    assert_eq!(request(app.clone(), "POST", "/api/contexts/create/save", input.clone()).await.0, StatusCode::CONFLICT);
    let mut duplicate = input;
    duplicate["revision"] = saved["revision"].clone();
    let rejected = request(app.clone(), "POST", "/api/contexts/create/save", duplicate).await;
    assert_eq!(rejected.1["error"], "context_exists");
    assert_eq!(snapshot(&app).await.unwrap().revision, saved["revision"]);
}

#[tokio::test]
async fn bounded_context_tools_dispatch_and_queue_the_same_creation() {
    let (_dir, app) = fixture().await;
    let before = snapshot(&app).await.unwrap();
    let input = json!({"revision":before.revision,"id":"tool_context","file":"contexts.k","name":{"en":"Tool context","ja":"ツールのコンテキスト"}});
    for tool in ["context_create_preview", "context_create_save"] {
        assert!(automation::validate(tool, &input).is_ok(), "Missing catalog tool {tool}");
        let job = automation::dispatch(&app, "operation_start", json!({"tool":tool,"arguments":input})).await.unwrap();
        let result = tokio::time::timeout(Duration::from_secs(30), async {
            loop {
                let state = operations::get(&app, job["id"].as_str().unwrap()).await.unwrap();
                if !matches!(state["status"].as_str(), Some("queued" | "running")) { break state; }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        }).await.unwrap();
        assert_eq!(result["status"], "succeeded", "{result}");
        assert_eq!(result["result"]["model"]["contexts"]["tool_context"], input["name"]);
        if tool.ends_with("preview") { assert_eq!(read_files(&app).await.unwrap(), before.files); }
    }
}

#[tokio::test]
async fn bounded_context_invalid_input_does_not_change_source() {
    let (_dir, app) = fixture().await;
    let before = snapshot(&app).await.unwrap();
    let base = json!({"revision":before.revision,"id":"new_context","file":"contexts.k","name":{"en":"New context"}});
    for (field, value, error) in [
        ("id", json!(""), "context_id"),
        ("id", json!("all"), "context_id"),
        ("id", json!("x".repeat(121)), "context_id"),
        ("file", json!("../escape.k"), "filename"),
        ("file", json!("schema.k"), "filename"),
        ("name", json!({"en":"  "}), "context_name"),
        ("name", json!({"ja":"名前"}), "context_name"),
        ("name", json!({"en":"Name","ja":42}), "context_name"),
    ] {
        let mut input = base.clone(); input[field] = value;
        let (status, result) = request(app.clone(), "POST", "/api/contexts/create/save", input).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{result}");
        assert_eq!(result["error"], error);
        assert_eq!(read_files(&app).await.unwrap(), before.files);
    }
}

#[tokio::test]
async fn bounded_context_rejects_computed_side_effects() {
    let (_dir, app) = fixture().await;
    for name in ["workspace.k", "identity.k", "scheduling.k"] { tokio::fs::remove_file(app.root.join("models").join(name)).await.unwrap(); }
    let source = include_str!("../docs/examples/task-scenario.k").replace("model: Project {", "model: ObservedProject {");
    let start = source.find("    \"description\": {").unwrap();
    let end = source[start..].find("    \"contexts\": {").unwrap() + start;
    let source = format!("schema ObservedProject(Project):\n    description: Text = {{en: str(len(contexts))}}\n\n{}{}", &source[..start], &source[end..]);
    tokio::fs::write(app.root.join("models/example.k"), source).await.unwrap();
    let before = snapshot(&app).await.unwrap();
    let (status, result) = request(app.clone(), "POST", "/api/contexts/create/preview", json!({"revision":before.revision,"id":"new_context","file":"contexts.k","name":{"en":"New context"}})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{result}");
    assert_eq!(result["error"], "context_effect");
    assert_eq!(read_files(&app).await.unwrap(), before.files);
}

#[tokio::test]
async fn bounded_context_creation_preserves_literal_module_comments_and_escapes_values() {
    let (_dir, app) = fixture().await;
    let file = "contexts.k";
    let source = "# Preserve module comments\nmodel: Project {contexts: {}}\n# Preserve trailing comments\n";
    tokio::fs::write(app.root.join("models").join(file), source).await.unwrap();
    let before = snapshot(&app).await.unwrap();
    let name = json!({"en":"<script>alert(1)</script> \"quoted\"","ja":"日本語\n次の行"});
    let (status, result) = request(app.clone(), "POST", "/api/contexts/create/preview", json!({"revision":before.revision,"id":"quoted\"context","file":file,"name":name})).await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["model"]["contexts"]["quoted\"context"], name);
    let changed = result["changes"][file].as_str().unwrap();
    assert!(changed.starts_with("# Preserve module comments\n"));
    assert!(changed.ends_with("# Preserve trailing comments\n"));
    assert_eq!(read_files(&app).await.unwrap(), before.files);
}

#[tokio::test]
async fn bounded_context_creation_does_not_rewrite_computed_ownership() {
    let (_dir, app) = fixture().await;
    let file = "computed-contexts.k";
    let source = "known_contexts = {}\nmodel: Project {contexts: known_contexts}\n";
    tokio::fs::write(app.root.join("models").join(file), source).await.unwrap();
    let before = snapshot(&app).await.unwrap();
    let (status, result) = request(app.clone(), "POST", "/api/contexts/create/preview", json!({"revision":before.revision,"id":"new_context","file":file,"name":{"en":"New context"}})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{result}");
    assert_eq!(result["error"], "context_owner");
    assert_eq!(read_files(&app).await.unwrap(), before.files);
}

#[tokio::test]
async fn bounded_context_name_edits_preserve_identity_references_and_other_translations() {
    let (_dir, app) = fixture().await;
    let path = app.root.join("models/workspace.k");
    let source = tokio::fs::read_to_string(&path).await.unwrap();
    let source = format!("# Keep context ownership comments\n{}", source.replace("\"en\": \"Appointments\"", "\"en\": \"Appointments\", \"fr\": \"Rendez-vous\""));
    tokio::fs::write(path, &source).await.unwrap();
    let before = snapshot(&app).await.unwrap();
    let input = json!({"revision":before.revision,"edits":[{"path":["contexts","scheduling","en"],"value":"Care coordination"},{"path":["contexts","scheduling","ja"],"value":"診療の調整"}]});
    let preview = automation::dispatch(&app, "model_edits_preview", input.clone()).await.unwrap();
    let mut expected = before.model.clone();
    expected["contexts"]["scheduling"]["en"] = json!("Care coordination");
    expected["contexts"]["scheduling"]["ja"] = json!("診療の調整");
    assert_eq!(preview["model"], expected);
    assert_eq!(preview["model"]["contexts"]["scheduling"]["fr"], "Rendez-vous");
    assert_eq!(read_files(&app).await.unwrap(), before.files);
    assert!(preview["changes"]["workspace.k"].as_str().unwrap().starts_with("# Keep context ownership comments\n"));
    let saved = automation::dispatch(&app, "model_edits_save", input.clone()).await.unwrap();
    assert_eq!(saved["model"], expected);
    for (file, source) in &before.files {
        if file != "workspace.k" { assert_eq!(saved["files"][file], *source); }
    }
    assert_eq!(automation::dispatch(&app, "model_edits_save", input).await.unwrap_err().0, StatusCode::CONFLICT);
    assert!(automation::validate("browser_context_edit_open", &json!({"value":"scheduling"})).is_ok());
    assert!(automation::validate("browser_context_edit_open", &json!({})).is_err());
}
