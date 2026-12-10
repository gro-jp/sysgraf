//! Conversation orchestration. Durable proposal jobs own execution outcomes.
use crate::{
    refinement_history::{Conversation, Status, Store},
    *,
};

pub(crate) fn owner(app: &App) -> &str {
    projects::current_id(app).unwrap_or("demo")
}
fn error(detail: String) -> ApiError {
    match detail.as_str() {
        "conversation_pending" => {
            ApiError(StatusCode::CONFLICT, "conversation_pending", String::new())
        }
        "context_limit" => fail(
            "context_limit",
            "Start a new discussion; the complete history exceeds the context budget.",
        ),
        "conversation_id" | "conversation_input" => fail("invalid_arguments", detail),
        _ => io(detail),
    }
}
async fn stored<T: Send + 'static>(
    app: &App,
    action: impl FnOnce(Store) -> std::result::Result<T, String> + Send + 'static,
) -> Result<T> {
    let root = app.root.clone();
    let project = owner(app).to_owned();
    tokio::task::spawn_blocking(move || action(Store::new(&root, &project)?))
        .await
        .map_err(io)?
        .map_err(error)
}
pub(crate) async fn save(app: &App, conversation: &Conversation) -> Result<()> {
    let conversation = conversation.clone();
    stored(app, move |store| store.save(&conversation)).await
}
// Call under refinement_actions. Reconcile each transition separately so durable
// transcript validation still prevents stale writers from skipping ready review.
pub(crate) async fn read(app: &App, id: &str) -> Result<Conversation> {
    if !Uuid::parse_str(id).is_ok_and(|uuid| uuid.to_string() == id) {
        return Err(fail("invalid_arguments", "conversation"));
    }
    if !tokio::fs::try_exists(
        app.root
            .join(".sysgraf/refinements")
            .join(format!("{id}.json")),
    )
    .await
    .map_err(io)?
    {
        return Err(ApiError(StatusCode::NOT_FOUND, "not_found", String::new()));
    }
    let id = id.to_owned();
    let mut conversation = stored(app, move |store| store.read(&id)).await?;
    if let Some(turn) = conversation
        .turns
        .last()
        .cloned()
        .filter(|turn| matches!(turn.status, Status::Running | Status::Ready))
    {
        let job = match proposal_records::get(app, &turn.id).await {
            Ok(job) => job,
            Err(error) if error.1 == "not_found" && turn.status == Status::Running => {
                conversation.interrupt_running();
                save(app, &conversation).await?;
                return Ok(conversation);
            }
            Err(error) => return Err(error),
        };
        if job.conversation.as_deref() != Some(&conversation.id) {
            return Err(io("Proposal belongs to a different conversation"));
        }
        if turn.status == Status::Running {
            let status = match job.status.as_str() {
                "running" => return Ok(conversation),
                "ready" | "applied" | "discarded" => Status::Ready,
                "answered" => Status::Answered,
                "failed" if job.summary == "proposal_interrupted" => Status::Interrupted,
                "failed" => Status::Failed,
                _ => return Err(io("Invalid persisted proposal status")),
            };
            if status == Status::Interrupted {
                conversation.interrupt_running();
            } else {
                conversation
                    .finish(&turn.id, status, &job.summary)
                    .map_err(error)?;
            }
            save(app, &conversation).await?;
        }
        let resolved = match job.status.as_str() {
            "applied" => Some(Status::Applied),
            "discarded" => Some(Status::Discarded),
            _ => None,
        };
        if let Some(status) = resolved {
            conversation.resolve(&turn.id, status).map_err(error)?;
            save(app, &conversation).await?;
        }
    }
    Ok(conversation)
}
pub(crate) fn append(
    conversation: &mut Conversation,
    id: &str,
    revision: &str,
    request: &str,
    locale: &str,
    scope: scope::Request,
) -> Result<()> {
    conversation
        .append(id, revision, request, locale, scope)
        .map_err(error)
}
pub(crate) async fn create(State(app): State<App>) -> Result<Json<Conversation>> {
    tokio::spawn(create_owned(State(app))).await.map_err(io)?
}
async fn create_owned(State(app): State<App>) -> Result<Json<Conversation>> {
    let _guard = app.refinement_actions.lock().await;
    let conversation =
        Conversation::new(owner(&app), &Uuid::new_v4().to_string()).map_err(error)?;
    save(&app, &conversation).await?;
    Ok(Json(conversation))
}
pub(crate) async fn get(
    State(app): State<App>,
    Path(id): Path<String>,
) -> Result<Json<Conversation>> {
    tokio::spawn(get_owned(State(app), Path(id)))
        .await
        .map_err(io)?
}
async fn get_owned(State(app): State<App>, Path(id): Path<String>) -> Result<Json<Conversation>> {
    let _guard = app.refinement_actions.lock().await;
    Ok(Json(read(&app, &id).await?))
}
pub(crate) async fn list(State(app): State<App>) -> Result<Json<Value>> {
    tokio::spawn(list_owned(State(app))).await.map_err(io)?
}
async fn list_owned(State(app): State<App>) -> Result<Json<Value>> {
    let _guard = app.refinement_actions.lock().await;
    let records = stored(&app, |store| store.list()).await?;
    let mut conversations = Vec::new();
    for record in records {
        conversations.push(read(&app, &record.id).await?);
    }
    conversations.sort_by(|a, b| b.updated_at.cmp(&a.updated_at).then(a.id.cmp(&b.id)));
    Ok(Json(json!({"conversations":conversations})))
}
pub(crate) async fn discard(State(app): State<App>, Path(id): Path<String>) -> Result<Json<Job>> {
    tokio::spawn(discard_owned(State(app), Path(id)))
        .await
        .map_err(io)?
}
async fn discard_owned(State(app): State<App>, Path(id): Path<String>) -> Result<Json<Job>> {
    let _guard = app.refinement_actions.lock().await;
    let mut job = proposal_records::get(&app, &id).await?;
    if !matches!(job.status.as_str(), "ready" | "discarded")
        && !(job.status == "failed" && job.conversation.is_none())
    {
        return Err(fail("not_ready", ""));
    }
    job.status = "discarded".into();
    proposal_records::save(&app, &job).await?;
    if let Some(cached) = app.jobs.lock().await.get_mut(&id) {
        *cached = job.clone();
    }
    Ok(Json(job))
}
