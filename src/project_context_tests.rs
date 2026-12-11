#[cfg(unix)]
#[tokio::test]
async fn large_project_discussion_starts_from_catalog_and_retains_read_evidence() {
    let (_dir, mut app) = fixture().await;
    tokio::fs::write(
        app.root.join("models/large.k"),
        format!("# UNREAD_SOURCE_{}", "x".repeat(2_100_000)),
    )
    .await
    .unwrap();
    let before = snapshot(&app).await.unwrap();
    fake_codex(&mut app, r#"python3 - <<'PY'
import json
prompt = open('prompt.txt').read()
assert 'UNREAD_SOURCE_' not in prompt
bundle = json.loads(prompt.split('SCOPED KCL CONTEXT:\n')[1])
assert list(bundle['files']) == ['schema.k']
assert 'identity.k' in bundle['module_catalog']
assert 'large.k' in bundle['manifest']['omitted']
json.dump({'summary':'The catalog contains authentication and scheduling. Details require source reads.', 'changes':[], 'context_files':[]}, open('response.json','w'))
PY"#).await;
    let (_, conversation) = request(app.clone(), "POST", "/api/refinements", json!({})).await;
    let (status, started) = request(app.clone(), "POST", "/api/proposals/scoped", json!({"conversation":conversation["id"],"scope":{"kind":"project","id":""},"revision":before.revision,"prompt":"Describe the project catalog only","locale":"en"})).await;
    assert_eq!(status, StatusCode::OK, "{started}");
    let id = started["id"].as_str().unwrap();
    let job = wait_for_proposal(&app, id).await;
    assert_eq!(job["status"], "answered", "{job}");
    assert_eq!(job["context_reads"].as_array().unwrap().len(), 1);
    assert_eq!(job["context_reads"][0]["read_only"], json!(["schema.k"]));
    assert!(
        job["context_reads"][0]["editable"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(
        job["context_reads"][0]["omitted"]
            .as_array()
            .unwrap()
            .contains(&json!("large.k"))
    );
    app.jobs = Default::default();
    let (_, restored) = request(app.clone(), "GET", &format!("/api/jobs/{id}"), Value::Null).await;
    assert_eq!(restored["context_reads"], job["context_reads"]);
    assert_eq!(read_files(&app).await.unwrap(), before.files);
}

#[cfg(unix)]
#[tokio::test]
async fn large_project_retrieves_complete_draft_source_and_applies_only_reviewed_changes() {
    let (_dir, mut app) = fixture().await;
    tokio::fs::write(
        app.root.join("models/large.k"),
        format!("# {}", "x".repeat(2_100_000)),
    )
    .await
    .unwrap();
    let before = snapshot(&app).await.unwrap();
    let draft = format!("{}\n# DRAFT_PRESERVED", before.files["identity.k"]);
    fake_codex(&mut app, r#"python3 - <<'PY'
import json
prompt = open('prompt.txt').read()
bundle = json.loads(prompt.split('SCOPED KCL CONTEXT:\n')[1])
assert 'PROJECT DISCUSSION' in prompt
assert 'Improve authentication' in prompt
if 'identity.k' not in bundle['files']:
    result = {'summary':'', 'changes':[], 'context_files':['identity.k']}
else:
    assert 'DRAFT_PRESERVED' in bundle['files']['identity.k']
    assert 'identity.k' in bundle['manifest']['editable']
    assert 'large.k' in bundle['manifest']['omitted']
    result = {'summary':'Reviewed authentication source', 'context_files':[], 'changes':[{'file':'identity.k','source':bundle['files']['identity.k']+'\n# assistant refinement'}]}
json.dump(result, open('response.json','w'))
PY"#).await;
    let (_, conversation) = request(app.clone(), "POST", "/api/refinements", json!({})).await;
    let (status, started) = request(app.clone(), "POST", "/api/proposals/scoped", json!({"conversation":conversation["id"],"scope":{"kind":"project","id":""},"revision":before.revision,"drafts":{"identity.k":draft},"prompt":"Improve authentication","locale":"en-ja"})).await;
    assert_eq!(status, StatusCode::OK, "{started}");
    let id = started["id"].as_str().unwrap();
    let job = wait_for_proposal(&app, id).await;
    assert_eq!(job["status"], "ready", "{job}");
    assert_eq!(job["context_reads"].as_array().unwrap().len(), 2);
    assert_eq!(job["context_reads"][1]["editable"], json!(["identity.k"]));
    assert_eq!(job["originals"]["identity.k"], before.files["identity.k"]);
    assert_eq!(read_files(&app).await.unwrap(), before.files);
    let (status, applied) = request(
        app.clone(),
        "POST",
        &format!("/api/jobs/{id}/accept"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    let saved = read_files(&app).await.unwrap();
    assert_eq!(
        saved["identity.k"],
        format!("{draft}\n# assistant refinement")
    );
    for (name, source) in &before.files {
        if name != "identity.k" {
            assert_eq!(&saved[name], source);
        }
    }
}

#[cfg(unix)]
#[tokio::test]
async fn large_project_rejects_unread_edits_and_invalid_or_over_budget_reads() {
    let (_dir, mut app) = fixture().await;
    tokio::fs::write(
        app.root.join("models/large.k"),
        format!("# {}", "x".repeat(2_100_000)),
    )
    .await
    .unwrap();
    let before = snapshot(&app).await.unwrap();
    for (response, error) in [
        (
            json!({"summary":"Unread edit","changes":[{"file":"identity.k","source":before.files["identity.k"]}],"context_files":[]}),
            "scope_escape",
        ),
        (
            json!({"summary":"","changes":[],"context_files":["../identity.k"]}),
            "context_request",
        ),
        (
            json!({"summary":"","changes":[],"context_files":["identity.k","identity.k"]}),
            "context_request",
        ),
        (
            json!({"summary":"","changes":[],"context_files":["schema.k"]}),
            "context_request",
        ),
        (
            json!({"summary":"Cannot mix replies","changes":[],"context_files":["identity.k"]}),
            "context_request",
        ),
        (
            json!({"summary":"","changes":[],"context_files":["large.k"]}),
            "context_limit",
        ),
    ] {
        fake_codex(
            &mut app,
            &format!("cat > response.json <<'RESULT'\n{response}\nRESULT"),
        )
        .await;
        let (status, started) = request(app.clone(), "POST", "/api/proposals/scoped", json!({"scope":{"kind":"project","id":""},"revision":before.revision,"prompt":"Review","locale":"en"})).await;
        assert_eq!(status, StatusCode::OK, "{started}");
        let job = wait_for_proposal(&app, started["id"].as_str().unwrap()).await;
        assert_eq!(job["status"], "failed", "{job}");
        assert_eq!(job["summary"], error, "{job}");
        assert_eq!(
            job["context_reads"].as_array().unwrap().len(),
            1,
            "Only prompts actually sent are recorded"
        );
        assert_eq!(read_files(&app).await.unwrap(), before.files);
    }
}

#[cfg(unix)]
#[tokio::test]
async fn large_project_read_rounds_are_bounded_and_checkpoint_failure_stops_provider() {
    let (_dir, mut app) = fixture().await;
    tokio::fs::write(
        app.root.join("models/large.k"),
        format!("# {}", "x".repeat(2_100_000)),
    )
    .await
    .unwrap();
    for n in 0..9 {
        tokio::fs::write(
            app.root.join(format!("models/extra{n}.k")),
            "# A separate source module",
        )
        .await
        .unwrap();
    }
    let before = snapshot(&app).await.unwrap();
    fake_codex(
        &mut app,
        r#"python3 - <<'PY'
import json
bundle = json.loads(open('prompt.txt').read().split('SCOPED KCL CONTEXT:\n')[1])
name = next(name for name in bundle['manifest']['omitted'] if name != 'large.k')
json.dump({'summary':'','changes':[],'context_files':[name]}, open('response.json','w'))
PY"#,
    )
    .await;
    let input = json!({"scope":{"kind":"project","id":""},"revision":before.revision,"prompt":"Review","locale":"en"});
    let (status, started) =
        request(app.clone(), "POST", "/api/proposals/scoped", input.clone()).await;
    assert_eq!(status, StatusCode::OK, "{started}");
    let job = wait_for_proposal(&app, started["id"].as_str().unwrap()).await;
    assert_eq!(job["summary"], "context_limit");
    assert_eq!(job["context_reads"].as_array().unwrap().len(), 8);
    let record_dir = app.root.join(".sysgraf/proposals");
    let marker = app.root.join("provider-called");
    fake_codex(
        &mut app,
        &format!(
            r#"python3 - <<'PY'
import json, pathlib, shutil
marker = pathlib.Path({marker:?})
assert not marker.exists(), 'Provider must not run again after checkpoint failure'
marker.write_text('one invocation')
directory = pathlib.Path({record_dir:?})
shutil.rmtree(directory)
directory.write_text('simulate storage becoming unavailable')
json.dump({{'summary':'','changes':[],'context_files':['identity.k']}}, open('response.json','w'))
PY"#
        ),
    )
    .await;
    let (status, started) = request(app.clone(), "POST", "/api/proposals/scoped", input).await;
    assert_eq!(status, StatusCode::OK, "{started}");
    let job = wait_for_proposal(&app, started["id"].as_str().unwrap()).await;
    assert_eq!(job["status"], "failed");
    assert_eq!(job["summary"], "proposal_storage");
    assert_eq!(job["context_reads"].as_array().unwrap().len(), 1);
    assert!(marker.exists());
    assert_eq!(read_files(&app).await.unwrap(), before.files);
}
