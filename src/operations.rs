//! Bounded background execution for local model operations.
use super::*;
use std::{collections::VecDeque, future::Future, time::Instant};
use tokio::{sync::Semaphore, task::AbortHandle};

const CAPACITY: usize = 8;
const RESULT_LIMIT: usize = 32 * 1024 * 1024;
const DIAGNOSTIC_LIMIT: usize = 64 * 1024;
const UNREAD_RETENTION: Duration = Duration::from_secs(300);

#[derive(Clone, Debug, Serialize)]
pub(crate) struct Record {
    id: String,
    tool: String,
    status: String,
    can_cancel: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<Value>,
}
struct Entry {
    root: PathBuf,
    record: Record,
    abort: Option<AbortHandle>,
    completed_at: Option<Instant>,
    terminal_observed: bool,
}
impl Entry {
    fn can_evict_at(&self, now: Instant) -> bool {
        !matches!(self.record.status.as_str(), "queued" | "running")
            && (self.terminal_observed
                || self.completed_at.is_some_and(|finished| {
                    now.saturating_duration_since(finished) >= UNREAD_RETENTION
                }))
    }
}
#[derive(Clone)]
pub(crate) struct Registry {
    entries: Arc<Mutex<VecDeque<Entry>>>,
    slots: Arc<Semaphore>,
}
impl Default for Registry {
    fn default() -> Self {
        Self {
            entries: Default::default(),
            slots: Arc::new(Semaphore::new(2)),
        }
    }
}
impl Registry {
    async fn enqueue<F>(
        &self,
        root: PathBuf,
        tool: String,
        read_only: bool,
        work: F,
    ) -> Result<Record>
    where
        F: Future<Output = Result<Value>> + Send + 'static,
    {
        let mut entries = self.entries.lock().await;
        if entries.len() == CAPACITY {
            let now = Instant::now();
            let index = entries
                .iter()
                .position(|e| e.can_evict_at(now))
                .ok_or_else(|| fail("operation_busy", ""))?;
            entries.remove(index);
        }
        let record = Record {
            id: Uuid::new_v4().to_string(),
            tool,
            status: "queued".into(),
            can_cancel: true,
            result: None,
            error: None,
        };
        let id = record.id.clone();
        entries.push_back(Entry {
            root,
            record: record.clone(),
            abort: None,
            completed_at: None,
            terminal_observed: false,
        });
        let registry = self.clone();
        let handle = tokio::spawn(async move {
            let _slot = registry
                .slots
                .clone()
                .acquire_owned()
                .await
                .expect("operation slots stay open");
            {
                let mut entries = registry.entries.lock().await;
                let Some(entry) = entries.iter_mut().find(|e| e.record.id == id) else {
                    return;
                };
                if entry.record.status != "queued" {
                    return;
                }
                entry.record.status = "running".into();
                entry.record.can_cancel = read_only;
            }
            // Dropping the controller also aborts its work, including a child
            // worker's kill-on-drop guard. A panic becomes a terminal failure.
            let task = tokio::spawn(work);
            let _abort = AbortOnDrop(task.abort_handle());
            let result = match task.await {
                Ok(result) => result,
                Err(_) => Err(fail("operation_failed", "")),
            }
            .and_then(|value| {
                if value.to_string().len() > RESULT_LIMIT {
                    Err(fail("operation_result_limit", ""))
                } else {
                    Ok(value)
                }
            });
            let mut entries = registry.entries.lock().await;
            let Some(entry) = entries.iter_mut().find(|e| e.record.id == id) else {
                return;
            };
            if entry.record.status != "running" {
                return;
            }
            entry.record.can_cancel = false;
            entry.abort = None;
            entry.completed_at = Some(Instant::now());
            match result {
                Ok(value) => {
                    entry.record.status = "succeeded".into();
                    entry.record.result = Some(value);
                }
                Err(mut error) => {
                    if error.2.len() > DIAGNOSTIC_LIMIT {
                        let mut end = DIAGNOSTIC_LIMIT - "…".len();
                        while !error.2.is_char_boundary(end) {
                            end -= 1;
                        }
                        error.2.truncate(end);
                        error.2.push('…');
                    }
                    entry.record.status = "failed".into();
                    entry.record.error =
                        Some(json!({"status":error.0.as_u16(),"error":error.1,"detail":error.2}));
                }
            }
        });
        entries.back_mut().unwrap().abort = Some(handle.abort_handle());
        Ok(record)
    }
    async fn get(&self, root: &std::path::Path, id: &str) -> Result<Record> {
        let mut entries = self.entries.lock().await;
        let entry = entries
            .iter_mut()
            .find(|e| e.root == root && e.record.id == id)
            .ok_or_else(|| fail("operation_missing", ""))?;
        if !matches!(entry.record.status.as_str(), "queued" | "running") {
            entry.terminal_observed = true;
        }
        Ok(entry.record.clone())
    }
    async fn cancel(&self, root: &std::path::Path, id: &str) -> Result<Record> {
        let mut entries = self.entries.lock().await;
        let entry = entries
            .iter_mut()
            .find(|e| e.root == root && e.record.id == id)
            .ok_or_else(|| fail("operation_missing", ""))?;
        if !entry.record.can_cancel {
            return Err(fail("operation_not_cancellable", ""));
        }
        entry.record.status = "cancelled".into();
        entry.record.can_cancel = false;
        entry.completed_at = Some(Instant::now());
        // Cancellation returns the terminal record to its caller directly.
        entry.terminal_observed = true;
        if let Some(abort) = entry.abort.take() {
            abort.abort();
        }
        Ok(entry.record.clone())
    }
}

struct AbortOnDrop(AbortHandle);
impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

pub(crate) const TOOLS: &[&str] = &[
    "workspace_get",
    "model_export",
    "model_preview",
    "model_save",
    "model_changes_preview",
    "model_changes_save",
    "model_edits_preview",
    "model_edits_save",
    "scope_preview",
    "context_create_preview",
    "context_create_save",
    "concept_create_preview",
    "concept_create_save",
    "concept_remove_preview",
    "concept_references",
    "concept_remove_save",
    "relationship_create_preview",
    "relationship_create_save",
    "relationship_remove_preview",
    "relationship_remove_save",
    "scenario_step_create_preview",
    "scenario_step_create_save",
    "scenario_step_remove_preview",
    "scenario_step_remove_save",
    "scenario_transition_create_preview",
    "scenario_transition_create_save",
    "scenario_transition_remove_preview",
    "scenario_transition_remove_save",
];
pub(crate) async fn start(app: &App, tool: String, arguments: Value) -> Result<Value> {
    if !TOOLS.contains(&tool.as_str()) {
        return Err(fail("operation_tool", ""));
    }
    if arguments.get("project").is_some() {
        return Err(fail(
            "invalid_arguments",
            "Choose the project on the outer operation request",
        ));
    }
    automation::validate(&tool, &arguments).map_err(|e| fail("invalid_arguments", e))?;
    if arguments.to_string().len() > model::INPUT_LIMIT {
        return Err(fail("model_input_limit", ""));
    }
    let mut worker_app = app.clone();
    worker_app.model_timeout = Duration::from_secs(240);
    let name = tool.clone();
    let read_only = !tool.ends_with("_save");
    let record = app
        .operations
        .enqueue(app.root.clone(), tool, read_only, async move {
            automation::dispatch(&worker_app, &name, arguments).await
        })
        .await?;
    serde_json::to_value(record).map_err(io)
}
pub(crate) async fn get(app: &App, id: &str) -> Result<Value> {
    serde_json::to_value(app.operations.get(&app.root, id).await?).map_err(io)
}
pub(crate) async fn cancel(app: &App, id: &str) -> Result<Value> {
    serde_json::to_value(app.operations.cancel(&app.root, id).await?).map_err(io)
}
pub(crate) async fn list(app: &App) -> Value {
    let entries = app.operations.entries.lock().await;
    json!({"operations": entries.iter().filter(|e| e.root == app.root).map(|e| json!({
        "id":e.record.id,"tool":e.record.tool,"status":e.record.status,
        "can_cancel":e.record.can_cancel,"error":e.record.error,
    })).collect::<Vec<_>>()})
}

#[cfg(test)]
mod integration_tests {
    use super::*;
    #[test]
    fn notice_dismissal_is_discoverable_and_requires_an_id() {
        assert!(automation::validate("browser_operation_dismiss", &json!({})).is_err());
        assert!(automation::validate("browser_operation_dismiss", &json!({"id":"notice"})).is_ok());
        assert!(
            automation::catalog()
                .iter()
                .any(|tool| tool["name"] == "browser_operation_dismiss")
        );
    }

    #[tokio::test]
    async fn cancelling_a_model_read_terminates_its_native_worker() {
        use std::os::unix::fs::PermissionsExt;
        let temp = tempfile::tempdir().unwrap();
        let worker = temp.path().join("worker.py");
        std::fs::write(&worker, "#!/usr/bin/env python3\nimport os,pathlib,sys,time\nsys.stdin.read()\nready=pathlib.Path(__file__).with_suffix('.ready')\nready.write_text(str(os.getpid()))\nready.replace(pathlib.Path(__file__).with_suffix('.pid'))\ntime.sleep(30)\n").unwrap();
        std::fs::set_permissions(&worker, std::fs::Permissions::from_mode(0o700)).unwrap();
        let mut app = crate::tests::app();
        app.model_worker = worker.clone();
        let record = start(&app, "workspace_get".into(), json!({}))
            .await
            .unwrap();
        let pid = tokio::time::timeout(Duration::from_secs(10), async {
            loop {
                if let Ok(value) = tokio::fs::read_to_string(worker.with_extension("pid")).await {
                    break value.parse::<u32>().unwrap().to_string();
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .unwrap();
        assert_eq!(
            cancel(&app, record["id"].as_str().unwrap()).await.unwrap()["status"],
            "cancelled"
        );
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                let alive = Command::new("kill")
                    .args(["-0", &pid])
                    .stderr(std::process::Stdio::null())
                    .status()
                    .await
                    .unwrap()
                    .success();
                if !alive {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .expect("cancelled model worker must terminate");
    }

    #[tokio::test]
    async fn public_operation_transport_accepts_nested_typed_arguments() {
        let app = crate::tests::app();
        let record = automation::dispatch(&app, "operation_start", json!({
            "tool":"relationship_create_preview",
            "arguments":{"revision":"stale","id":"new","file":"links.k","from":"a","to":"b","label":{"en":"Next","ja":"次へ"}}
        })).await.unwrap();
        assert_eq!(record["status"], "queued");
        let id = record["id"].as_str().unwrap();
        tokio::time::timeout(Duration::from_secs(20), async {
            loop {
                let state = get(&app, id).await.unwrap();
                if state["status"] == "failed" {
                    assert_eq!(state["error"]["error"], "conflict");
                    break;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
    }
    #[tokio::test]
    async fn queued_calls_share_the_existing_validation_and_project_boundary() {
        let app = crate::tests::app();
        assert_eq!(
            start(&app, "operation_start".into(), json!({}))
                .await
                .unwrap_err()
                .1,
            "operation_tool"
        );
        assert_eq!(
            start(&app, "workspace_get".into(), json!({"project":"demo"}))
                .await
                .unwrap_err()
                .1,
            "invalid_arguments"
        );
        assert_eq!(
            start(&app, "model_preview".into(), json!({}))
                .await
                .unwrap_err()
                .1,
            "invalid_arguments"
        );
        let job = start(
            &app,
            "model_save".into(),
            json!({"file":"unused.k","source":"invalid","revision":"stale"}),
        )
        .await
        .unwrap();
        let result = tokio::time::timeout(Duration::from_secs(20), async {
            loop {
                let record = app
                    .operations
                    .get(&app.root, job["id"].as_str().unwrap())
                    .await
                    .unwrap();
                if record.status == "failed" {
                    break record;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        assert_eq!(result.error.unwrap()["error"], "conflict");
        assert!(!app.root.join("models/unused.k").exists());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    async fn terminal_without_get(registry: &Registry, id: &str) {
        tokio::time::timeout(Duration::from_secs(3), async {
            loop {
                if registry.entries.lock().await.iter().any(|entry| {
                    entry.record.id == id
                        && !matches!(entry.record.status.as_str(), "queued" | "running")
                }) {
                    return;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn unread_results_and_failures_survive_other_project_traffic() {
        let registry = Registry::default();
        let result = registry
            .enqueue("delayed".into(), "model_save".into(), false, async {
                Ok(json!({"revision":"published-once"}))
            })
            .await
            .unwrap();
        let failure = registry
            .enqueue("delayed".into(), "model_save".into(), false, async {
                Err(ApiError(StatusCode::CONFLICT, "conflict", "stale".into()))
            })
            .await
            .unwrap();
        terminal_without_get(&registry, &result.id).await;
        terminal_without_get(&registry, &failure.id).await;
        for _ in 0..CAPACITY * 3 {
            let next = registry
                .enqueue("project".into(), "workspace_get".into(), true, async {
                    Ok(json!("read"))
                })
                .await
                .unwrap();
            status(&registry, &next.id, "succeeded").await;
        }
        assert_eq!(
            registry
                .get(std::path::Path::new("delayed"), &result.id)
                .await
                .unwrap()
                .result,
            Some(json!({"revision":"published-once"}))
        );
        assert_eq!(
            registry
                .get(std::path::Path::new("delayed"), &failure.id)
                .await
                .unwrap()
                .error,
            Some(json!({"status":409,"error":"conflict","detail":"stale"}))
        );
        assert_eq!(registry.entries.lock().await.len(), CAPACITY);
    }

    #[tokio::test]
    async fn unread_capacity_rejects_new_work_until_a_scoped_terminal_get() {
        let registry = Registry::default();
        let mut ids = Vec::new();
        for _ in 0..CAPACITY {
            let record = registry
                .enqueue("project".into(), "workspace_get".into(), true, async {
                    Ok(json!("retained"))
                })
                .await
                .unwrap();
            terminal_without_get(&registry, &record.id).await;
            ids.push(record.id);
        }
        assert_eq!(
            registry
                .get(std::path::Path::new("other"), &ids[0])
                .await
                .unwrap_err()
                .1,
            "operation_missing"
        );
        let result = registry
            .enqueue("project".into(), "model_save".into(), false, async {
                panic!("Rejected work must never execute")
            })
            .await;
        assert_eq!(result.unwrap_err().1, "operation_busy");
        assert_eq!(
            registry
                .get(std::path::Path::new("project"), &ids[0])
                .await
                .unwrap()
                .result,
            Some(json!("retained"))
        );
        let accepted = registry
            .enqueue("project".into(), "workspace_get".into(), true, async {
                Ok(json!("accepted"))
            })
            .await
            .unwrap();
        assert_eq!(
            status(&registry, &accepted.id, "succeeded").await.result,
            Some(json!("accepted"))
        );
        assert!(
            registry
                .get(std::path::Path::new("project"), &ids[0])
                .await
                .is_err()
        );
        for id in &ids[1..] {
            assert_eq!(
                registry
                    .get(std::path::Path::new("project"), id)
                    .await
                    .unwrap()
                    .result,
                Some(json!("retained"))
            );
        }
    }

    #[test]
    fn unread_expiry_starts_at_completion_and_never_evicts_active_work() {
        let finished = std::time::Instant::now();
        let mut entry = Entry {
            root: "project".into(),
            record: Record {
                id: "id".into(),
                tool: "workspace_get".into(),
                status: "succeeded".into(),
                can_cancel: false,
                result: Some(json!("result")),
                error: None,
            },
            abort: None,
            completed_at: Some(finished),
            terminal_observed: false,
        };
        for state in ["succeeded", "failed", "cancelled"] {
            entry.record.status = state.into();
            assert!(!entry.can_evict_at(finished + Duration::from_secs(299)));
            assert!(entry.can_evict_at(finished + Duration::from_secs(300)));
            entry.terminal_observed = true;
            assert!(entry.can_evict_at(finished));
            entry.terminal_observed = false;
        }
        for state in ["queued", "running"] {
            entry.record.status = state.into();
            entry.terminal_observed = true;
            assert!(!entry.can_evict_at(finished + Duration::from_secs(600)));
        }
        entry.record.status = "succeeded".into();
        entry.terminal_observed = false;
        entry.completed_at = None;
        assert!(!entry.can_evict_at(finished + Duration::from_secs(600)));
    }

    #[tokio::test]
    async fn polling_active_work_and_listing_results_does_not_acknowledge_completion() {
        let registry = Registry::default();
        let (finish, wait) = tokio::sync::oneshot::channel();
        let record = registry
            .enqueue("project".into(), "workspace_get".into(), true, async {
                wait.await.unwrap();
                Ok(json!("unread"))
            })
            .await
            .unwrap();
        status(&registry, &record.id, "running").await;
        finish.send(()).unwrap();
        terminal_without_get(&registry, &record.id).await;
        let mut app = crate::tests::app();
        app.root = "project".into();
        app.operations = registry.clone();
        assert_eq!(list(&app).await["operations"][0]["status"], "succeeded");
        for _ in 0..CAPACITY * 2 {
            let next = registry
                .enqueue("project".into(), "workspace_get".into(), true, async {
                    Ok(json!("read"))
                })
                .await
                .unwrap();
            status(&registry, &next.id, "succeeded").await;
        }
        assert_eq!(
            registry.get(&app.root, &record.id).await.unwrap().result,
            Some(json!("unread"))
        );
    }

    #[tokio::test]
    async fn abandoned_results_expire_under_pressure_without_growing_the_registry() {
        let registry = Registry::default();
        let mut first = None;
        for _ in 0..CAPACITY {
            let record = registry
                .enqueue("project".into(), "workspace_get".into(), true, async {
                    Ok(json!("unread"))
                })
                .await
                .unwrap();
            terminal_without_get(&registry, &record.id).await;
            first.get_or_insert(record.id);
        }
        registry.entries.lock().await[0].completed_at = Some(Instant::now() - UNREAD_RETENTION);
        let accepted = registry
            .enqueue("project".into(), "workspace_get".into(), true, async {
                Ok(json!("accepted"))
            })
            .await
            .unwrap();
        status(&registry, &accepted.id, "succeeded").await;
        assert_eq!(registry.entries.lock().await.len(), CAPACITY);
        assert_eq!(
            registry
                .get(std::path::Path::new("project"), &first.unwrap())
                .await
                .unwrap_err()
                .1,
            "operation_missing"
        );
    }

    async fn status(registry: &Registry, id: &str, expected: &str) -> Record {
        tokio::time::timeout(Duration::from_secs(3), async {
            loop {
                let record = registry
                    .get(std::path::Path::new("project"), id)
                    .await
                    .unwrap();
                if record.status == expected {
                    return record;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap()
    }
    #[tokio::test]
    async fn cancellation_drops_the_running_work_and_releases_its_slot() {
        struct Dropped(Option<tokio::sync::oneshot::Sender<()>>);
        impl Drop for Dropped {
            fn drop(&mut self) {
                let _ = self.0.take().unwrap().send(());
            }
        }
        let registry = Registry {
            slots: Arc::new(Semaphore::new(1)),
            ..Default::default()
        };
        let (started, running) = tokio::sync::oneshot::channel();
        let (dropped, observed) = tokio::sync::oneshot::channel();
        let guard = Dropped(Some(dropped));
        let job = registry
            .enqueue("project".into(), "workspace_get".into(), true, async move {
                let _guard = guard;
                started.send(()).unwrap();
                std::future::pending().await
            })
            .await
            .unwrap();
        running.await.unwrap();
        let next = registry
            .enqueue("project".into(), "workspace_get".into(), true, async {
                Ok(json!("next"))
            })
            .await
            .unwrap();
        registry
            .cancel(std::path::Path::new("project"), &job.id)
            .await
            .unwrap();
        tokio::time::timeout(Duration::from_secs(3), observed)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            status(&registry, &next.id, "succeeded").await.result,
            Some(json!("next"))
        );
    }

    #[tokio::test]
    async fn panic_and_oversized_results_become_terminal_failures() {
        let registry = Registry::default();
        let panic = registry
            .enqueue("project".into(), "workspace_get".into(), true, async {
                panic!("synthetic worker failure");
            })
            .await
            .unwrap();
        assert_eq!(
            status(&registry, &panic.id, "failed").await.error.unwrap()["error"],
            "operation_failed"
        );
        let large = registry
            .enqueue("project".into(), "workspace_get".into(), true, async {
                Ok(json!("x".repeat(RESULT_LIMIT)))
            })
            .await
            .unwrap();
        assert_eq!(
            status(&registry, &large.id, "failed").await.error.unwrap()["error"],
            "operation_result_limit"
        );
    }

    #[tokio::test]
    async fn failure_diagnostics_are_bounded_without_losing_error_identity() {
        let registry = Registry::default();
        let record = registry
            .enqueue("project".into(), "model_save".into(), false, async {
                Err(ApiError(
                    StatusCode::CONFLICT,
                    "conflict",
                    "診断".repeat(100_000),
                ))
            })
            .await
            .unwrap();
        let error = status(&registry, &record.id, "failed").await.error.unwrap();
        assert_eq!(error["status"], 409);
        assert_eq!(error["error"], "conflict");
        let detail = error["detail"].as_str().unwrap();
        assert!(detail.len() <= 65_536);
        assert!(detail.ends_with("…"));
    }

    #[tokio::test]
    async fn response_and_failure_survive_the_start_request_and_are_project_scoped() {
        let registry = Registry::default();
        let good = registry
            .enqueue("project".into(), "workspace_get".into(), true, async {
                Ok(json!({"revision":"captured"}))
            })
            .await
            .unwrap();
        assert_eq!(
            status(&registry, &good.id, "succeeded")
                .await
                .result
                .unwrap()["revision"],
            "captured"
        );
        assert_eq!(
            registry
                .get(std::path::Path::new("other"), &good.id)
                .await
                .unwrap_err()
                .1,
            "operation_missing"
        );
        let bad = registry
            .enqueue("project".into(), "model_save".into(), false, async {
                Err(ApiError(StatusCode::CONFLICT, "conflict", "stale".into()))
            })
            .await
            .unwrap();
        assert_eq!(
            status(&registry, &bad.id, "failed").await.error.unwrap(),
            json!({"status":409,"error":"conflict","detail":"stale"})
        );
    }
    #[tokio::test]
    async fn running_reads_cancel_but_running_publications_do_not() {
        let registry = Registry::default();
        let read = registry
            .enqueue(
                "project".into(),
                "workspace_get".into(),
                true,
                std::future::pending(),
            )
            .await
            .unwrap();
        status(&registry, &read.id, "running").await;
        assert_eq!(
            registry
                .cancel(std::path::Path::new("project"), &read.id)
                .await
                .unwrap()
                .status,
            "cancelled"
        );
        let (send, receive) = tokio::sync::oneshot::channel();
        let save = registry
            .enqueue("project".into(), "model_save".into(), false, async {
                receive.await.unwrap();
                Ok(json!({"saved":true}))
            })
            .await
            .unwrap();
        status(&registry, &save.id, "running").await;
        assert_eq!(
            registry
                .cancel(std::path::Path::new("project"), &save.id)
                .await
                .unwrap_err()
                .1,
            "operation_not_cancellable"
        );
        send.send(()).unwrap();
        status(&registry, &save.id, "succeeded").await;
    }
    #[tokio::test]
    async fn queued_saves_can_cancel_and_capacity_never_evicts_live_work() {
        let registry = Registry {
            slots: Arc::new(Semaphore::new(0)),
            ..Default::default()
        };
        let mut records = Vec::new();
        for _ in 0..CAPACITY {
            records.push(
                registry
                    .enqueue(
                        "project".into(),
                        "model_save".into(),
                        false,
                        std::future::pending(),
                    )
                    .await
                    .unwrap(),
            );
        }
        assert_eq!(
            registry
                .enqueue(
                    "project".into(),
                    "workspace_get".into(),
                    true,
                    std::future::pending()
                )
                .await
                .unwrap_err()
                .1,
            "operation_busy"
        );
        registry
            .cancel(std::path::Path::new("project"), &records[0].id)
            .await
            .unwrap();
        registry
            .enqueue(
                "project".into(),
                "workspace_get".into(),
                true,
                std::future::pending(),
            )
            .await
            .unwrap();
        assert_eq!(
            registry
                .get(std::path::Path::new("project"), &records[1].id)
                .await
                .unwrap()
                .status,
            "queued"
        );
        for record in records.into_iter().skip(1) {
            registry
                .cancel(std::path::Path::new("project"), &record.id)
                .await
                .unwrap();
        }
    }
}
