//! Reviewed concept removal with explicit reference diagnostics and atomic publication.
use super::*;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Input {
    revision: String,
    id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReferenceInput {
    revision: String,
    id: String,
    #[serde(default)]
    offset: usize,
    #[serde(default = "reference_page_limit")]
    limit: usize,
}
fn reference_page_limit() -> usize {
    50
}
pub(crate) async fn references(
    State(app): State<App>,
    Json(input): Json<ReferenceInput>,
) -> Result<Json<Value>> {
    if input.limit == 0 || input.limit > 100 {
        return Err(fail("invalid_arguments", ""));
    }
    let files = read_files(&app).await?;
    check_revision(&files, &input.revision)?;
    let model = compile(&app, &files).await?;
    if model["nodes"].get(&input.id).is_none() {
        return Err(fail("concept_missing", ""));
    }
    let paths = concept_removal::references(&model, &input.id);
    let total = paths.len();
    if input.offset > total {
        return Err(fail("invalid_arguments", ""));
    }
    let page: Vec<_> = paths
        .into_iter()
        .skip(input.offset)
        .take(input.limit)
        .collect();
    Ok(Json(
        json!({"revision":input.revision,"id":input.id,"offset":input.offset,"limit":input.limit,"total":total,"paths":page}),
    ))
}
fn command_error(error: ApiError) -> ApiError {
    if error.1 != "invalid_kcl" {
        return error;
    }
    match error.2.trim() {
        "edit_target" | "edit_ambiguous" => fail("concept_remove_owner", ""),
        "concept_missing" => fail("concept_missing", ""),
        "filename" => fail("filename", ""),
        _ => error,
    }
}
async fn prepare(app: &App, input: Input) -> Result<(BatchEdit, Value)> {
    let files = read_files(app).await?;
    check_revision(&files, &input.revision)?;
    let baseline = compile(app, &files).await?;
    let refs = concept_removal::references(&baseline, &input.id);
    let expected = concept_removal::expected(baseline, &input.id).map_err(|code| {
        if code == "concept_referenced" {
            fail(
                "concept_referenced",
                concept_removal::reference_diagnostic(&refs),
            )
        } else {
            command_error(fail("invalid_kcl", code))
        }
    })?;
    let request = concept_removal::Request {
        files: files.clone(),
        id: input.id,
    };
    let result = run_model_worker(
        app,
        serde_json::to_vec(&request).map_err(io)?,
        Some("--concept-remove-candidate"),
    )
    .await
    .map_err(command_error)?;
    let candidate: Files = serde_json::from_value(result["files"].clone()).map_err(io)?;
    validate_model(&result["model"])?;
    if result["model"] != expected {
        return Err(fail("concept_effect", ""));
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
pub(crate) async fn preview(
    State(app): State<App>,
    Json(input): Json<Input>,
) -> Result<Json<Value>> {
    let (edit, model) = prepare(&app, input).await?;
    Ok(Json(
        json!({"revision":edit.revision,"changes":edit.changes,"model":model}),
    ))
}
pub(crate) async fn save(
    State(app): State<App>,
    Json(input): Json<Input>,
) -> Result<Json<Snapshot>> {
    let (edit, _) = prepare(&app, input).await?;
    Ok(Json(persist_changes(&app, edit).await?))
}
