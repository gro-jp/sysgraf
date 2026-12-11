//! Project-scoped relationship commands sharing the existing publication boundary.
use super::*;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Create {
    revision: String,
    id: String,
    file: String,
    from: String,
    to: String,
    label: BTreeMap<String, String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Remove {
    revision: String,
    id: String,
}
impl Create {
    fn change(self) -> (String, relationship_edits::Change) {
        (
            self.revision,
            relationship_edits::Change::Create {
                id: self.id,
                file: self.file,
                link: json!({"from":self.from,"to":self.to,"label":self.label}),
            },
        )
    }
}
impl Remove {
    fn change(self) -> (String, relationship_edits::Change) {
        (
            self.revision,
            relationship_edits::Change::Remove { id: self.id },
        )
    }
}
fn command_error(error: ApiError) -> ApiError {
    if error.1 != "invalid_kcl" {
        return error;
    }
    let code = match error.2.trim() {
        "relationship_id" => "relationship_id",
        "relationship_exists" => "relationship_exists",
        "relationship_missing" => "relationship_missing",
        "relationship_effect" => "relationship_effect",
        "edit_target" | "edit_ambiguous" => "relationship_owner",
        "filename" => "filename",
        _ => return error,
    };
    fail(code, "")
}
async fn prepare(
    app: &App,
    revision: String,
    change: relationship_edits::Change,
) -> Result<(BatchEdit, Value)> {
    let files = read_files(app).await?;
    check_revision(&files, &revision)?;
    let expected = relationship_edits::expected(compile(app, &files).await?, &change)
        .map_err(|detail| command_error(fail("invalid_kcl", &detail)))?;
    let request = relationship_edits::Request {
        files: files.clone(),
        change,
    };
    let result = run_model_worker(
        app,
        serde_json::to_vec(&request).map_err(io)?,
        Some("--relationship-candidate"),
    )
    .await
    .map_err(command_error)?;
    let candidate: Files = serde_json::from_value(result["files"].clone()).map_err(io)?;
    validate_model(&result["model"])?;
    if result["model"] != expected {
        return Err(fail("relationship_effect", ""));
    }
    let edit = BatchEdit {
        revision,
        changes: candidate
            .into_iter()
            .filter(|(file, source)| files.get(file) != Some(source))
            .map(|(file, source)| (file, Some(source)))
            .collect(),
    };
    changed_files(&files, &edit)?;
    Ok((edit, result["model"].clone()))
}
async fn preview(app: &App, input: (String, relationship_edits::Change)) -> Result<Json<Value>> {
    let (edit, model) = prepare(app, input.0, input.1).await?;
    Ok(Json(
        json!({"revision":edit.revision,"changes":edit.changes,"model":model}),
    ))
}
async fn persist(app: &App, input: (String, relationship_edits::Change)) -> Result<Json<Snapshot>> {
    let (edit, _) = prepare(app, input.0, input.1).await?;
    Ok(Json(persist_changes(app, edit).await?))
}
pub(crate) async fn create_preview(
    State(app): State<App>,
    Json(input): Json<Create>,
) -> Result<Json<Value>> {
    preview(&app, input.change()).await
}
pub(crate) async fn create_save(
    State(app): State<App>,
    Json(input): Json<Create>,
) -> Result<Json<Snapshot>> {
    persist(&app, input.change()).await
}
pub(crate) async fn remove_preview(
    State(app): State<App>,
    Json(input): Json<Remove>,
) -> Result<Json<Value>> {
    preview(&app, input.change()).await
}
pub(crate) async fn remove_save(
    State(app): State<App>,
    Json(input): Json<Remove>,
) -> Result<Json<Snapshot>> {
    persist(&app, input.change()).await
}
