//! Persistent project-owned specification jobs. Polling never sends captured source files.
use crate::*;
use specifications::{CapturedSource, Draft};
use std::collections::BTreeSet;
pub(crate) type Running = Arc<Mutex<BTreeSet<String>>>;

#[derive(Serialize, Deserialize)]
struct Record {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    engine: Option<providers::Engine>,
    id: String,
    status: String,
    created_at: u64,
    error: String,
    source: CapturedSource,
    drafts: Vec<Draft>,
    #[serde(default)]
    reviewed_at: Option<u64>,
}
impl Record {
    fn artifact_hash(&self) -> String {
        specifications::artifact_hash(&self.source, &self.drafts)
    }
    fn bundle(&self) -> Value {
        let mut bundle = json!({"id":self.id,"status":if self.reviewed_at.is_some(){"reviewed"}else{"unreviewed"},"reviewed_at":self.reviewed_at,"artifact_hash":self.artifact_hash(),"source":self.source,"drafts":self.drafts});
        if let Some(engine) = self.engine {
            bundle["engine"] = json!(engine);
        }
        bundle
    }
    fn summary(&self) -> Value {
        json!({"id":self.id,"engine":self.engine,"status":self.status,"created_at":self.created_at,
            "error":self.error,"project":self.source.project,"revision":self.source.revision,
            "input_hash":self.source.input_hash,"artifact_hash":self.artifact_hash(),"reviewed_at":self.reviewed_at,"batches":self.drafts.len()})
    }
}
fn project(app: &App) -> Result<&str> {
    projects::current_id(app).ok_or_else(|| fail("project_required", ""))
}
fn directory(app: &App) -> Result<PathBuf> {
    project(app)?;
    Ok(app.root.join(".sysgraf/specifications"))
}
fn path(app: &App, id: &str) -> Result<PathBuf> {
    if !Uuid::parse_str(id).is_ok_and(|uuid| uuid.to_string() == id) {
        return Err(fail("spec_id", ""));
    }
    Ok(directory(app)?.join(format!("{id}.json")))
}
async fn save_record(app: &App, record: &Record) -> Result<()> {
    let path = path(app, &record.id)?;
    let bytes = serde_json::to_vec(record).map_err(io)?;
    tokio::task::spawn_blocking(move || -> Result<()> {
        use std::io::Write;
        let parent = path.parent().unwrap();
        std::fs::create_dir_all(parent).map_err(io)?;
        let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(io)?;
        temp.write_all(&bytes).map_err(io)?;
        temp.as_file().sync_all().map_err(io)?;
        temp.persist(&path).map_err(io)?;
        Ok(())
    })
    .await
    .map_err(io)?
}
async fn record(app: &App, id: &str) -> Result<Record> {
    let _guard = app.writes.lock().await;
    record_unlocked(app, id).await
}
async fn record_unlocked(app: &App, id: &str) -> Result<Record> {
    let bytes = tokio::fs::read(path(app, id)?).await.map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            ApiError(StatusCode::NOT_FOUND, "not_found", String::new())
        } else {
            io(error)
        }
    })?;
    let mut record: Record = serde_json::from_slice(&bytes).map_err(io)?;
    if record.id != id || record.source.project != project(app)? {
        return Err(fail("spec_source", ""));
    }
    if record.status == "generating" && !app.specification_jobs.lock().await.contains(id) {
        record.status = "interrupted".into();
        record.error = "spec_interrupted".into();
    }
    Ok(record)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Input {
    pub revision: String,
}

pub(crate) async fn start(app: &App, input: Input) -> Result<Value> {
    let captured = providers::capture(app, None).await?;
    let app = &captured;
    let project = project(app)?.to_owned();
    let _guard = app.writes.lock().await;
    if !app.specification_jobs.lock().await.is_empty() {
        return Err(ApiError(StatusCode::CONFLICT, "busy", String::new()));
    }
    let files = read_files_unlocked(app).await?;
    check_revision(&files, &input.revision)?;
    let model = compile(app, &files).await?;
    let decisions = decisions::capture_unlocked(app).await?;
    let source = specifications::capture(&project, files, model, decisions)
        .map_err(|error| fail("spec_source", error))?;
    // Fail oversize inputs before creating a job or launching a provider.
    specifications::batches::plan(&source, 100_000)
        .map_err(|error| fail("spec_context_limit", error))?;
    let record = Record {
        engine: app.assistant.captured,
        id: Uuid::new_v4().to_string(),
        status: "generating".into(),
        created_at: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
        error: String::new(),
        source,
        drafts: Vec::new(),
        reviewed_at: None,
    };
    save_record(app, &record).await?;
    let summary = record.summary();
    app.specification_jobs
        .lock()
        .await
        .insert(record.id.clone());
    let app = app.clone();
    tokio::spawn(async move {
        let mut record = record;
        let result = specifications::generate(&record.source, 100_000, |batch, schema| {
            let prompt = batch.prompt();
            let schema = schema.clone();
            let app = app.clone();
            async move {
                run_codex_json(&app, &schema, &prompt?)
                    .await
                    .map_err(|error| error.1.to_owned())
            }
        })
        .await;
        match result {
            Ok(generated) => {
                record.drafts = generated.drafts;
                record.status = "ready".into();
            }
            Err(error) => {
                record.error = error;
                record.status = "failed".into();
            }
        }
        // A failed publication leaves the durable generating record; reads identify it as interrupted.
        let _ = save_record(&app, &record).await;
        app.specification_jobs.lock().await.remove(&record.id);
    });
    Ok(summary)
}
pub(crate) async fn get(app: &App, id: &str) -> Result<Value> {
    Ok(record(app, id).await?.summary())
}
pub(crate) async fn list(app: &App) -> Result<Value> {
    let dir = directory(app)?;
    let mut entries = match tokio::fs::read_dir(dir).await {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(json!({"specifications":[]}));
        }
        Err(error) => return Err(io(error)),
    };
    let mut records = Vec::new();
    while let Some(entry) = entries.next_entry().await.map_err(io)? {
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Some(id) = name.strip_suffix(".json")
            && Uuid::parse_str(id).is_ok_and(|uuid| uuid.to_string() == id)
        {
            records.push(get(app, id).await?);
        }
    }
    records.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    Ok(json!({"specifications":records}))
}
pub(crate) async fn bundle(app: &App, id: &str) -> Result<Value> {
    let record = record(app, id).await?;
    if record.status != "ready" {
        return Err(fail("not_ready", ""));
    }
    Ok(record.bundle())
}

/// Immutable, project-checked input for code generation. Provider output cannot
/// supply its own review marker or substitute another specification revision.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct ReviewedSpecification {
    pub id: String,
    pub artifact_hash: String,
    pub reviewed_at: u64,
    pub source: CapturedSource,
    pub drafts: Vec<Draft>,
}
pub(crate) async fn capture_reviewed(
    app: &App,
    id: &str,
    artifact_hash: &str,
) -> Result<ReviewedSpecification> {
    let _guard = app.writes.lock().await;
    let record = record_unlocked(app, id).await?;
    if record.status != "ready" {
        return Err(fail("not_ready", ""));
    }
    let reviewed_at = record
        .reviewed_at
        .ok_or_else(|| fail("spec_review_required", ""))?;
    let captured_hash = record.artifact_hash();
    if artifact_hash != captured_hash {
        return Err(ApiError(
            StatusCode::CONFLICT,
            "spec_artifact_conflict",
            String::new(),
        ));
    }
    Ok(ReviewedSpecification {
        id: record.id,
        artifact_hash: captured_hash,
        reviewed_at,
        source: record.source,
        drafts: record.drafts,
    })
}
pub(crate) async fn index(State(app): State<App>) -> Result<Json<Value>> {
    Ok(Json(list(&app).await?))
}
pub(crate) async fn new(State(app): State<App>, Json(input): Json<Input>) -> Result<Json<Value>> {
    Ok(Json(start(&app, input).await?))
}
pub(crate) async fn read_http(
    State(app): State<App>,
    Path(id): Path<String>,
) -> Result<Json<Value>> {
    Ok(Json(get(&app, &id).await?))
}
pub(crate) async fn bundle_http(
    State(app): State<App>,
    Path(id): Path<String>,
) -> Result<Json<Value>> {
    Ok(Json(bundle(&app, &id).await?))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReviewInput {
    pub artifact_hash: String,
}
pub(crate) async fn review(app: &App, id: &str, input: ReviewInput) -> Result<Value> {
    let _guard = app.writes.lock().await;
    let mut record = record_unlocked(app, id).await?;
    if record.status != "ready" {
        return Err(fail("not_ready", ""));
    }
    if input.artifact_hash != record.artifact_hash() {
        return Err(ApiError(
            StatusCode::CONFLICT,
            "spec_artifact_conflict",
            String::new(),
        ));
    }
    if record.reviewed_at.is_none() {
        record.reviewed_at = Some(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
        );
        save_record(app, &record).await?;
    }
    Ok(record.summary())
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ExportInput {
    pub format: String,
    pub locale: String,
}
pub(crate) async fn export(app: &App, id: &str, input: ExportInput) -> Result<Value> {
    if !["en", "ja", "en-ja", "ja-en"].contains(&input.locale.as_str()) {
        return Err(fail("invalid_arguments", "locale"));
    }
    let record = record(app, id).await?;
    if record.status != "ready" {
        return Err(fail("not_ready", ""));
    }
    let (extension, mime, content) = match input.format.as_str() {
        "json" => (
            "json",
            "application/json",
            serde_json::to_string_pretty(&record.bundle()).map_err(io)?,
        ),
        "markdown" => (
            "md",
            "text/markdown",
            specifications::document::markdown(
                &record.source,
                &record.drafts,
                record.reviewed_at,
                &input.locale,
            )
            .map_err(|error| fail("spec_document", error))?,
        ),
        _ => return Err(fail("invalid_arguments", "format")),
    };
    Ok(json!({"file":format!("specification-{id}.{extension}"),"mime":mime,"content":content}))
}
pub(crate) async fn review_http(
    State(app): State<App>,
    Path(id): Path<String>,
    Json(input): Json<ReviewInput>,
) -> Result<Json<Value>> {
    Ok(Json(review(&app, &id, input).await?))
}
pub(crate) async fn export_http(
    State(app): State<App>,
    Path(id): Path<String>,
    Json(input): Json<ExportInput>,
) -> Result<Json<Value>> {
    Ok(Json(export(&app, &id, input).await?))
}
