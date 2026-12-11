use axum::{body::{Body,to_bytes},http::{Request,StatusCode}};
use tower::ServiceExt;
#[tokio::test]
async fn renders_task_form() {
    let response=sysgraf_generated::router().oneshot(Request::builder().uri("/").body(Body::empty()).unwrap()).await.unwrap();
    assert_eq!(response.status(),StatusCode::OK);
    let body=String::from_utf8(to_bytes(response.into_body(),100_000).await.unwrap().to_vec()).unwrap();
    assert!(body.contains("hx-post=\"/tasks\""));
    assert!(body.contains("タスク"));
    assert!(body.contains("/static/htmx.min.js"));
}
#[tokio::test]
async fn rejects_blank_title() {
    let response=sysgraf_generated::router().oneshot(Request::builder().method("POST").uri("/tasks").header("content-type","application/x-www-form-urlencoded").body(Body::from("title=+++ ")).unwrap()).await.unwrap();
    assert_eq!(response.status(),StatusCode::UNPROCESSABLE_ENTITY);
}
#[tokio::test]
async fn stores_trimmed_title_and_escapes_html() {
    let app=sysgraf_generated::router();
    let response=app.clone().oneshot(Request::builder().method("POST").uri("/tasks").header("content-type","application/x-www-form-urlencoded").body(Body::from("title=++%3Cb%3ETask%3C%2Fb%3E++")).unwrap()).await.unwrap();
    assert_eq!(response.status(),StatusCode::CREATED);
    let response=app.oneshot(Request::builder().uri("/").body(Body::empty()).unwrap()).await.unwrap();
    let body=String::from_utf8(to_bytes(response.into_body(),100_000).await.unwrap().to_vec()).unwrap();
    assert!(body.contains("&lt;b&gt;Task&lt;/b&gt;"));
    assert!(!body.contains("<b>Task</b>"));
    assert!(!body.contains("  &lt;b&gt;"));
}
