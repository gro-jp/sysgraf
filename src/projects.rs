use crate::*;
use axum::{extract::Request, http::Uri};
use tower::ServiceExt;

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Project {
    pub id: String,
    pub name: String,
    pub description: String,
}
#[derive(Deserialize)]
pub(crate) struct ProjectInput {
    pub name: String,
    #[serde(default)]
    pub description: String,
}
#[derive(Clone, Default)]
pub(crate) struct Runtime {
    pub jobs: Arc<Mutex<BTreeMap<String, Job>>>,
    pub writes: Arc<Mutex<()>>,
    pub interviews: interviews::Running,
    pub specifications: specification_jobs::Running,
    pub generations: generation_jobs::Running,
    pub refinement_actions: Arc<Mutex<()>>,
}
pub(crate) type Catalog = Arc<Mutex<BTreeMap<String, Runtime>>>;
fn home(app: &App) -> &std::path::Path {
    app.project_home.as_deref().unwrap_or(&app.root)
}
pub(crate) fn current_id(app: &App) -> Option<&str> {
    app.project_home.as_ref().map(|home| {
        if &app.root == home {
            "demo"
        } else {
            app.root
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("")
        }
    })
}
fn directory(app: &App) -> PathBuf {
    home(app).join(".sysgraf/projects")
}
fn valid_id(id: &str) -> bool {
    Uuid::parse_str(id).is_ok_and(|uuid| uuid.to_string() == id)
}

pub(crate) async fn list(app: &App) -> Result<Vec<Project>> {
    let mut projects = Vec::new();
    if home(app).join("models").is_dir() {
        projects.push(Project {
            id: "demo".into(),
            name: "Care, connected".into(),
            description: "Example domain model / サンプルドメインモデル".into(),
        });
    }
    let path = directory(app);
    if !path.exists() {
        return Ok(projects);
    }
    let mut entries = tokio::fs::read_dir(path).await.map_err(io)?;
    while let Some(entry) = entries.next_entry().await.map_err(io)? {
        let id = entry.file_name().to_string_lossy().into_owned();
        if valid_id(&id) && entry.file_type().await.map_err(io)?.is_dir() {
            let bytes = tokio::fs::read(entry.path().join("project.json"))
                .await
                .map_err(io)?;
            projects.push(serde_json::from_slice(&bytes).map_err(io)?);
        }
    }
    projects.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(projects)
}
pub(crate) async fn create(app: &App, input: ProjectInput) -> Result<Project> {
    let name = input.name.trim();
    if name.is_empty() || name.chars().count() > 120 || input.description.chars().count() > 4000 {
        return Err(fail(
            "project_name",
            "Name: 1–120 characters; description: up to 4000 characters",
        ));
    }
    let project = Project {
        id: Uuid::new_v4().to_string(),
        name: name.into(),
        description: input.description,
    };
    let base = directory(app);
    tokio::fs::create_dir_all(&base).await.map_err(io)?;
    let staging = tempfile::tempdir_in(&base).map_err(io)?;
    tokio::fs::create_dir(staging.path().join("models"))
        .await
        .map_err(io)?;
    tokio::fs::write(
        staging.path().join("project.json"),
        serde_json::to_vec_pretty(&project).map_err(io)?,
    )
    .await
    .map_err(io)?;
    tokio::fs::write(
        staging.path().join("models/schema.k"),
        include_str!("../models/schema.k"),
    )
    .await
    .map_err(io)?;
    let model = json!({"version":1,"name":{"en":project.name},"description":{"en":project.description},"contexts":{},"nodes":{},"links":{}});
    tokio::fs::write(
        staging.path().join("models/workspace.k"),
        model::source(&model),
    )
    .await
    .map_err(io)?;
    tokio::fs::rename(staging.path(), base.join(&project.id))
        .await
        .map_err(io)?;
    Ok(project)
}
pub(crate) async fn resolve(app: &App, id: &str) -> Result<App> {
    let root = if id == "demo" && home(app).join("models").is_dir() {
        home(app).to_path_buf()
    } else {
        if !valid_id(id) {
            return Err(fail("project_not_found", ""));
        }
        let root = directory(app).join(id);
        let metadata = tokio::fs::symlink_metadata(&root)
            .await
            .map_err(|_| fail("project_not_found", ""))?;
        if !metadata.is_dir() {
            return Err(fail("project_not_found", ""));
        }
        let bytes = tokio::fs::read(root.join("project.json"))
            .await
            .map_err(io)?;
        let project: Project = serde_json::from_slice(&bytes).map_err(io)?;
        if project.id != id {
            return Err(fail("project_not_found", ""));
        }
        root
    };
    let runtime = {
        let mut catalog = app.projects.lock().await;
        // Register the root runtime before resolving any project, so returning
        // to the demo from a scoped tool call shares the legacy API's locks/jobs.
        if app.project_home.is_none() {
            catalog.entry("demo".into()).or_insert_with(|| Runtime {
                jobs: app.jobs.clone(),
                writes: app.writes.clone(),
                interviews: app.interview_jobs.clone(),
                specifications: app.specification_jobs.clone(),
                generations: app.generation_jobs.clone(),
                refinement_actions: app.refinement_actions.clone(),
            });
        }
        catalog.entry(id.into()).or_default().clone()
    };
    let mut scoped = app.clone();
    scoped.project_home = Some(home(app).to_path_buf());
    scoped.root = root;
    scoped.jobs = runtime.jobs;
    scoped.writes = runtime.writes;
    scoped.interview_jobs = runtime.interviews;
    scoped.specification_jobs = runtime.specifications;
    scoped.generation_jobs = runtime.generations;
    scoped.refinement_actions = runtime.refinement_actions;
    Ok(scoped)
}
pub(crate) async fn index(State(app): State<App>) -> Result<Json<Value>> {
    Ok(Json(json!({"projects":list(&app).await?})))
}
pub(crate) async fn new(
    State(app): State<App>,
    Json(input): Json<ProjectInput>,
) -> Result<Json<Project>> {
    Ok(Json(create(&app, input).await?))
}
pub(crate) async fn page(State(app): State<App>, Path(id): Path<String>) -> Result<maud::Markup> {
    resolve(&app, &id).await?;
    Ok(ui::index().await)
}
pub(crate) async fn routed(
    State(app): State<App>,
    Path((id, route)): Path<(String, String)>,
    mut request: Request,
) -> Response {
    let scoped = match resolve(&app, &id).await {
        Ok(scoped) => scoped,
        Err(error) => return error.into_response(),
    };
    let query = request
        .uri()
        .query()
        .map(|q| format!("?{q}"))
        .unwrap_or_default();
    let uri = match format!("/api/{route}{query}").parse::<Uri>() {
        Ok(uri) => uri,
        Err(e) => return fail("invalid_arguments", e).into_response(),
    };
    *request.uri_mut() = uri;
    // The inner router must extract only its own route parameters.
    let (mut parts, body) = request.into_parts();
    parts.extensions.clear();
    router(scoped)
        .oneshot(Request::from_parts(parts, body))
        .await
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(root: PathBuf) -> App {
        App {
            model_worker: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/debug/sgf-model"),
            root,
            codex: PathBuf::from("codex"),
            process_timeout: Duration::from_secs(1),
            jobs: Default::default(),
            writes: Default::default(),
            bridge: Default::default(),
            projects: Default::default(),
            project_home: None,
            interview_jobs: Default::default(),
            specification_jobs: Default::default(),
            generation_jobs: Default::default(),
            generator: Default::default(),
            generation_slot: Default::default(),
            refinement_actions: Default::default(),
            model_cache: Default::default(),
            operations: Default::default(),
            model_timeout: Duration::from_secs(30),
            assistant: Default::default(),
        }
    }
    #[tokio::test]
    async fn projects_are_isolated_and_survive_server_restart() {
        let dir = tempfile::tempdir().unwrap();
        let app = fixture(dir.path().into());
        let first = create(
            &app,
            ProjectInput {
                name: "Care 医療".into(),
                description: "Booking stories".into(),
            },
        )
        .await
        .unwrap();
        let second = create(
            &app,
            ProjectInput {
                name: "Commerce".into(),
                description: String::new(),
            },
        )
        .await
        .unwrap();
        assert_ne!(first.id, second.id);
        let a = resolve(&app, &first.id).await.unwrap();
        let b = resolve(&app, &second.id).await.unwrap();
        let before = snapshot(&a).await.unwrap();
        assert_eq!(before.model["name"]["en"], "Care 医療");
        persist(
            &a,
            Edit {
                file: "appointments.k".into(),
                source: "model: Project {}".into(),
                revision: before.revision,
            },
        )
        .await
        .unwrap();
        assert!(!read_files(&b).await.unwrap().contains_key("appointments.k"));
        assert!(!Arc::ptr_eq(&a.jobs, &b.jobs));
        assert!(Arc::ptr_eq(
            &a.jobs,
            &resolve(&app, &first.id).await.unwrap().jobs
        ));
        let restarted = fixture(dir.path().into());
        assert_eq!(list(&restarted).await.unwrap().len(), 2);
        assert!(
            read_files(&resolve(&restarted, &first.id).await.unwrap())
                .await
                .unwrap()
                .contains_key("appointments.k")
        );
    }
    #[tokio::test]
    async fn demo_runtime_is_shared_across_nested_project_resolution() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("models")).unwrap();
        let app = fixture(dir.path().into());
        let project = create(
            &app,
            ProjectInput {
                name: "Other".into(),
                description: String::new(),
            },
        )
        .await
        .unwrap();
        let other = resolve(&app, &project.id).await.unwrap();
        let nested = resolve(&other, "demo").await.unwrap();
        let demo = resolve(&app, "demo").await.unwrap();
        assert!(Arc::ptr_eq(&demo.jobs, &nested.jobs));
        assert!(Arc::ptr_eq(&app.jobs, &nested.jobs));
        assert!(Arc::ptr_eq(&app.writes, &nested.writes));
        assert!(Arc::ptr_eq(&app.interview_jobs, &nested.interview_jobs));
    }
    #[tokio::test]
    async fn project_boundaries_reject_invalid_names_and_paths() {
        let dir = tempfile::tempdir().unwrap();
        let app = fixture(dir.path().into());
        assert!(
            create(
                &app,
                ProjectInput {
                    name: " ".into(),
                    description: String::new()
                }
            )
            .await
            .is_err()
        );
        for id in ["../outside", "/tmp", "missing", "a/b"] {
            assert!(resolve(&app, id).await.is_err());
        }
        assert!(!dir.path().join("models").exists());
    }
    #[tokio::test]
    async fn scoped_http_routes_keep_project_data_and_path_parameters_separate() {
        let dir = tempfile::tempdir().unwrap();
        let app = fixture(dir.path().into());
        let project = create(
            &app,
            ProjectInput {
                name: "Scoped".into(),
                description: String::new(),
            },
        )
        .await
        .unwrap();
        let scoped = resolve(&app, &project.id).await.unwrap();
        scoped.jobs.lock().await.insert(
            "job-one".into(),
            Job {
                id: "job-one".into(),
                status: "ready".into(),
                summary: String::new(),
                detail: String::new(),
                file: "workspace.k".into(),
                source: String::new(),
                revision: String::new(),
                model: None,
                ..Default::default()
            },
        );
        for endpoint in ["workspace", "jobs/job-one"] {
            let request = axum::http::Request::builder()
                .uri(format!("/api/projects/{}/{endpoint}", project.id))
                .header("host", "localhost")
                .body(axum::body::Body::empty())
                .unwrap();
            let response = router(app.clone()).oneshot(request).await.unwrap();
            assert_eq!(response.status(), StatusCode::OK, "{endpoint}");
            let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
                .await
                .unwrap();
            let data: Value = serde_json::from_slice(&bytes).unwrap();
            if endpoint == "workspace" {
                assert_eq!(data["model"]["name"]["en"], "Scoped");
            } else {
                assert_eq!(data["id"], "job-one");
            }
        }
    }
}
