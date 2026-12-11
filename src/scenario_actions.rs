//! Scenario commands use the shared validated, revision-checked publication path.
use super::*;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StepCreate {
    revision: String,
    scenario: String,
    id: String,
    node: String,
    #[serde(deserialize_with = "step_order")]
    order: u64,
    description: BTreeMap<String, String>,
}
fn step_order<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<u64, D::Error> {
    let value = f64::deserialize(deserializer)?;
    if !(1.0..=100000.0).contains(&value) || value.fract() != 0.0 {
        return Err(serde::de::Error::custom(
            "Step order must be a whole number from 1 to 100000",
        ));
    }
    Ok(value as u64)
}
impl StepCreate {
    fn change(self) -> (String, scenario_edits::Change) {
        (
            self.revision,
            scenario_edits::Change::StepCreate {
                scenario: self.scenario,
                id: self.id,
                step: json!({"node":self.node,"order":self.order,"description":self.description}),
            },
        )
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TransitionCreate {
    revision: String,
    scenario: String,
    id: String,
    from: String,
    to: String,
    label: BTreeMap<String, String>,
}
impl TransitionCreate {
    fn change(self) -> (String, scenario_edits::Change) {
        (
            self.revision,
            scenario_edits::Change::TransitionCreate {
                scenario: self.scenario,
                id: self.id,
                transition: json!({"from":self.from,"to":self.to,"label":self.label}),
            },
        )
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Remove {
    revision: String,
    scenario: String,
    id: String,
}
impl Remove {
    fn step_change(self) -> (String, scenario_edits::Change) {
        (
            self.revision,
            scenario_edits::Change::StepRemove {
                scenario: self.scenario,
                id: self.id,
            },
        )
    }
    fn transition_change(self) -> (String, scenario_edits::Change) {
        (
            self.revision,
            scenario_edits::Change::TransitionRemove {
                scenario: self.scenario,
                id: self.id,
            },
        )
    }
}
fn command_error(error: ApiError) -> ApiError {
    if error.1 != "invalid_kcl" {
        return error;
    }
    let code = match error.2.trim() {
        "scenario_action_id" => "scenario_action_id",
        "scenario_missing" => "scenario_missing",
        "scenario_item_exists" => "scenario_item_exists",
        "scenario_item_missing" => "scenario_item_missing",
        "scenario_effect" => "scenario_effect",
        "edit_target" | "edit_ambiguous" => "scenario_owner",
        _ => return error,
    };
    fail(code, "")
}
async fn prepare(
    app: &App,
    revision: String,
    change: scenario_edits::Change,
) -> Result<(BatchEdit, Value)> {
    let files = read_files(app).await?;
    check_revision(&files, &revision)?;
    let (expected, incident) = scenario_edits::expected(compile(app, &files).await?, &change)
        .map_err(|detail| command_error(fail("invalid_kcl", &detail)))?;
    let request = scenario_edits::CandidateRequest {
        incident,
        files: files.clone(),
        change,
    };
    let result = run_model_worker(
        app,
        serde_json::to_vec(&request).map_err(io)?,
        Some("--scenario-candidate"),
    )
    .await
    .map_err(command_error)?;
    let candidate: Files = serde_json::from_value(result["files"].clone()).map_err(io)?;
    validate_model(&result["model"])?;
    if result["model"] != expected {
        return Err(fail("scenario_effect", ""));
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
async fn preview(app: &App, input: (String, scenario_edits::Change)) -> Result<Json<Value>> {
    let (edit, model) = prepare(app, input.0, input.1).await?;
    Ok(Json(
        json!({"revision":edit.revision,"changes":edit.changes,"model":model}),
    ))
}
async fn persist(app: &App, input: (String, scenario_edits::Change)) -> Result<Json<Snapshot>> {
    let (edit, _) = prepare(app, input.0, input.1).await?;
    Ok(Json(persist_changes(app, edit).await?))
}
pub(crate) async fn step_create_preview(
    State(app): State<App>,
    Json(input): Json<StepCreate>,
) -> Result<Json<Value>> {
    preview(&app, input.change()).await
}
pub(crate) async fn step_create_save(
    State(app): State<App>,
    Json(input): Json<StepCreate>,
) -> Result<Json<Snapshot>> {
    persist(&app, input.change()).await
}
pub(crate) async fn step_remove_preview(
    State(app): State<App>,
    Json(input): Json<Remove>,
) -> Result<Json<Value>> {
    preview(&app, input.step_change()).await
}
pub(crate) async fn step_remove_save(
    State(app): State<App>,
    Json(input): Json<Remove>,
) -> Result<Json<Snapshot>> {
    persist(&app, input.step_change()).await
}
pub(crate) async fn transition_create_preview(
    State(app): State<App>,
    Json(input): Json<TransitionCreate>,
) -> Result<Json<Value>> {
    preview(&app, input.change()).await
}
pub(crate) async fn transition_create_save(
    State(app): State<App>,
    Json(input): Json<TransitionCreate>,
) -> Result<Json<Snapshot>> {
    persist(&app, input.change()).await
}
pub(crate) async fn transition_remove_preview(
    State(app): State<App>,
    Json(input): Json<Remove>,
) -> Result<Json<Value>> {
    preview(&app, input.transition_change()).await
}
pub(crate) async fn transition_remove_save(
    State(app): State<App>,
    Json(input): Json<Remove>,
) -> Result<Json<Snapshot>> {
    persist(&app, input.transition_change()).await
}
