//! Revision-checked authored-field edits through the isolated model worker.
use super::*;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Input {
    revision: String,
    edits: Vec<source_edits::Edit>,
}
async fn prepare(app: &App, input: Input) -> Result<(BatchEdit, Value)> {
    let files = read_files(app).await?;
    check_revision(&files, &input.revision)?;
    let request = source_edits::Request {
        files: files.clone(),
        edits: input.edits,
    };
    let result = run_model_worker(
        app,
        serde_json::to_vec(&request).map_err(io)?,
        Some("--edit"),
    )
    .await?;
    let candidate: Files = serde_json::from_value(result["files"].clone()).map_err(io)?;
    validate_model(&result["model"])?;
    let changes = candidate
        .into_iter()
        .filter(|(name, source)| files.get(name) != Some(source))
        .map(|(name, source)| (name, Some(source)))
        .collect();
    let edit = BatchEdit {
        changes,
        revision: input.revision,
    };
    // Enforce the same protected filenames and non-empty mutation rules as source edits.
    changed_files(&files, &edit)?;
    Ok((edit, result["model"].clone()))
}
pub(crate) async fn preview(
    State(app): State<App>,
    Json(input): Json<Input>,
) -> Result<Json<Value>> {
    let (edit, model) = prepare(&app, input).await?;
    Ok(Json(
        json!({"revision":edit.revision,"changes":edit.changes,"model":model}),
    ))
}
pub(crate) async fn persist(app: &App, input: Input) -> Result<Snapshot> {
    let (edit, _) = prepare(app, input).await?;
    // Recheck revision under the transaction lock after preparation and validation.
    persist_changes(app, edit).await
}
pub(crate) async fn save(
    State(app): State<App>,
    Json(input): Json<Input>,
) -> Result<Json<Snapshot>> {
    Ok(Json(persist(&app, input).await?))
}
