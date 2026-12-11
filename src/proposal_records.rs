//! Durable proposal artifacts shared by legacy and scoped refinement endpoints.
use crate::*;
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    project: String,
    job: Job,
}
fn owner(app: &App) -> &str {
    projects::current_id(app).unwrap_or("demo")
}
fn path(app: &App, id: &str) -> Result<PathBuf> {
    if !Uuid::parse_str(id).is_ok_and(|uuid| uuid.to_string() == id) {
        return Err(ApiError(StatusCode::NOT_FOUND, "not_found", String::new()));
    }
    Ok(app
        .root
        .join(".sysgraf/proposals")
        .join(format!("{id}.json")))
}
pub(crate) async fn save(app: &App, job: &Job) -> Result<()> {
    let path = path(app, &job.id)?;
    let bytes = serde_json::to_vec(&Record {
        project: owner(app).into(),
        job: job.clone(),
    })
    .map_err(io)?;
    tokio::task::spawn_blocking(move || -> Result<()> {
        use std::io::Write;
        let parent = path.parent().unwrap();
        std::fs::create_dir_all(parent).map_err(io)?;
        let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(io)?;
        temp.write_all(&bytes).map_err(io)?;
        temp.as_file().sync_all().map_err(io)?;
        temp.persist(&path).map_err(io)?;
        std::fs::File::open(parent)
            .and_then(|file| file.sync_all())
            .map_err(io)?;
        Ok(())
    })
    .await
    .map_err(io)?
}
pub(crate) async fn get(app: &App, id: &str) -> Result<Job> {
    // A live owner is always in this project-local registry. Hold it through recovery.
    let jobs = app.jobs.lock().await;
    if let Some(job) = jobs.get(id) {
        return Ok(job.clone());
    }
    let bytes = tokio::fs::read(path(app, id)?).await.map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            ApiError(StatusCode::NOT_FOUND, "not_found", String::new())
        } else {
            io(error)
        }
    })?;
    let mut record: Record = serde_json::from_slice(&bytes).map_err(io)?;
    if record.project != owner(app) || record.job.id != id {
        return Err(ApiError(StatusCode::NOT_FOUND, "not_found", String::new()));
    }
    if record.job.status == "running" {
        record.job.status = "failed".into();
        record.job.summary = "proposal_interrupted".into();
        record.job.detail.clear();
        save(app, &record.job).await?;
    }
    Ok(record.job)
}
/// Publish the completed artifact before callers can observe ready status.
pub(crate) async fn complete(app: &App, id: &str, update: impl FnOnce(&mut Job) + Send) {
    let mut jobs = app.jobs.lock().await;
    if let Some(job) = jobs.get_mut(id) {
        let mut completed = job.clone();
        update(&mut completed);
        match save(app, &completed).await {
            Ok(()) => *job = completed,
            Err(error) => {
                job.status = "failed".into();
                job.summary = "proposal_storage".into();
                job.detail = error.2;
            }
        }
    }
}

/// Persist read provenance before the provider sees a prompt; storage failure stops execution.
pub(crate) async fn context_read(app: &App, id: &str, plan: scope::Plan) -> Result<()> {
    let mut jobs = app.jobs.lock().await;
    let job = jobs
        .get_mut(id)
        .ok_or_else(|| fail("not_found", "Proposal job"))?;
    let mut next = job.clone();
    next.context_reads.push(plan);
    save(app, &next)
        .await
        .map_err(|error| fail("proposal_storage", error.2))?;
    *job = next;
    Ok(())
}
