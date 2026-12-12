//! Revision-checked context creation using the shared publication boundary.
use super::*;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Input {
    revision: String,
    id: String,
    file: String,
    name: Value,
}
fn command_error(error: ApiError) -> ApiError {
    if error.1 != "invalid_kcl" {
        return error;
    }
    let code = match error.2.trim() {
        "context_id" => "context_id",
        "context_exists" => "context_exists",
        "context_name" => "context_name",
        "edit_target" | "edit_ambiguous" => "context_owner",
        "filename" => "filename",
        _ => return error,
    };
    fail(code, "")
}
async fn prepare(app: &App, input: Input) -> Result<(BatchEdit, Value)> {
    let files = read_files(app).await?;
    check_revision(&files, &input.revision)?;
    let create = context_edits::Create {
        id: input.id,
        file: input.file,
        name: input.name,
    };
    let expected = context_edits::expected(compile(app, &files).await?, &create)
        .map_err(|detail| command_error(fail("invalid_kcl", &detail)))?;
    let request = context_edits::Request {
        files: files.clone(),
        create,
    };
    let result = run_model_worker(
        app,
        serde_json::to_vec(&request).map_err(io)?,
        Some("--context-candidate"),
    )
    .await
    .map_err(command_error)?;
    let candidate: Files = serde_json::from_value(result["files"].clone()).map_err(io)?;
    validate_model(&result["model"])?;
    if result["model"] != expected {
        return Err(fail("context_effect", ""));
    }
    let edit = BatchEdit {
        revision: input.revision,
        changes: candidate
            .into_iter()
            .filter(|(file, source)| files.get(file) != Some(source))
            .map(|(file, source)| (file, Some(source)))
            .collect(),
    };
    changed_files(&files, &edit)?;
    Ok((edit, result["model"].clone()))
}
pub(crate) async fn create_preview(
    State(app): State<App>,
    Json(input): Json<Input>,
) -> Result<Json<Value>> {
    let (edit, model) = prepare(&app, input).await?;
    Ok(Json(
        json!({"revision":edit.revision,"changes":edit.changes,"model":model}),
    ))
}
pub(crate) async fn create_save(
    State(app): State<App>,
    Json(input): Json<Input>,
) -> Result<Json<Snapshot>> {
    let (edit, _) = prepare(&app, input).await?;
    Ok(Json(persist_changes(&app, edit).await?))
}
