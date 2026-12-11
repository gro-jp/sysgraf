use axum::{Json, Router, routing::post};
use serde_json::{Value, json};
use std::sync::Arc;
use tokio::sync::Mutex;

async fn fixture(
    failed: bool,
) -> (
    sysgraf::automation::Client,
    Arc<Mutex<Vec<Value>>>,
    tokio::task::JoinHandle<()>,
) {
    let calls = Arc::new(Mutex::new(Vec::<Value>::new()));
    let log = calls.clone();
    let router = Router::new().route("/api/tools/call", post(move |Json(input): Json<Value>| {
        let log = log.clone();
        async move {
            log.lock().await.push(input.clone());
            Json(match input["name"].as_str().unwrap() {
                "operation_start" => json!({"id":"work","status":"queued"}),
                "operation_get" if failed => json!({"id":"work","status":"failed","error":{"error":"conflict","detail":"stale","status":409}}),
                "operation_get" => json!({"id":"work","status":"succeeded","result":{"revision":"result"}}),
                _ => json!({"wrong_transport":true}),
            })
        }
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async { axum::serve(listener, router).await.unwrap() });
    (
        sysgraf::automation::Client::new(&url)
            .unwrap()
            .with_project(Some("demo".into())),
        calls,
        server,
    )
}

#[tokio::test]
async fn cli_and_mcp_poll_one_project_scoped_operation_without_resubmitting() {
    let (client, calls, server) = fixture(false).await;
    let result = client
        .call(
            "model_preview",
            json!({"file":"a.k","source":"model = {}","revision":"r"}),
        )
        .await
        .unwrap();
    server.abort();
    assert_eq!(result, json!({"revision":"result"}));
    let calls = calls.lock().await;
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0]["name"], "operation_start");
    assert_eq!(calls[0]["arguments"]["project"], "demo");
    assert_eq!(calls[0]["arguments"]["tool"], "model_preview");
    assert!(calls[0]["arguments"]["arguments"].get("project").is_none());
    assert_eq!(calls[1]["arguments"], json!({"project":"demo","id":"work"}));
}

#[tokio::test]
async fn queued_conflicts_are_reported_to_cli_and_mcp() {
    let (client, _, server) = fixture(true).await;
    let result = client
        .call(
            "model_save",
            json!({"file":"a.k","source":"invalid","revision":"stale"}),
        )
        .await;
    server.abort();
    let error: Value = serde_json::from_str(&result.unwrap_err()).unwrap();
    assert_eq!(error["error"], "conflict");
    assert_eq!(error["detail"], "stale");
}
