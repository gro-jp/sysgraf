//! Local assistant identities and structured result protocols.
//! CLI metadata is not model content; downstream model validation remains shared.
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    #[default]
    Codex,
    Agy,
    Claude,
}

pub fn decode(engine: Engine, bytes: &[u8]) -> Result<Value, &'static str> {
    let mut envelope: Value = serde_json::from_slice(bytes).map_err(|_| "provider_output")?;
    if !envelope.is_object() {
        return Err("provider_output");
    }
    match engine {
        Engine::Codex => Ok(envelope),
        Engine::Claude => {
            if envelope["type"] != "result"
                || envelope["subtype"] != "success"
                || envelope["is_error"] != false
            {
                return Err("provider_failed");
            }
            structured(&mut envelope)
        }
        Engine::Agy => {
            if envelope["status"] != "SUCCESS" {
                return Err("provider_failed");
            }
            structured(&mut envelope)
        }
    }
}

fn structured(envelope: &mut Value) -> Result<Value, &'static str> {
    let value = envelope["structured_output"].take();
    if value.is_object() {
        Ok(value)
    } else {
        Err("provider_output")
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Preferences {
    engine: Engine,
}

#[derive(Clone, Debug, Serialize)]
pub struct PreferenceSnapshot {
    pub engine: Engine,
    pub revision: String,
}

/// Application-owned settings. Callers serialize updates with the shared app lock.
pub struct PreferenceStore {
    file: std::path::PathBuf,
}

impl PreferenceStore {
    pub fn new(root: &std::path::Path) -> Self {
        Self {
            file: root.join(".sysgraf/preferences.json"),
        }
    }
    pub fn read(&self) -> Result<PreferenceSnapshot, &'static str> {
        let preferences = match std::fs::read(&self.file) {
            Ok(bytes) => {
                serde_json::from_slice::<Preferences>(&bytes).map_err(|_| "preferences_invalid")?
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Preferences {
                engine: Engine::default(),
            },
            Err(_) => return Err("preferences_io"),
        };
        Ok(preference_snapshot(preferences.engine))
    }
    pub fn set(&self, engine: Engine, revision: &str) -> Result<PreferenceSnapshot, &'static str> {
        use std::io::Write;
        if self.read()?.revision != revision {
            return Err("preferences_conflict");
        }
        let directory = self.file.parent().ok_or("preferences_io")?;
        std::fs::create_dir_all(directory).map_err(|_| "preferences_io")?;
        let mut staging =
            tempfile::NamedTempFile::new_in(directory).map_err(|_| "preferences_io")?;
        let bytes =
            serde_json::to_vec(&Preferences { engine }).map_err(|_| "preferences_invalid")?;
        staging.write_all(&bytes).map_err(|_| "preferences_io")?;
        staging.as_file().sync_all().map_err(|_| "preferences_io")?;
        staging.persist(&self.file).map_err(|_| "preferences_io")?;
        Ok(preference_snapshot(engine))
    }
}
fn preference_snapshot(engine: Engine) -> PreferenceSnapshot {
    use sha2::{Digest, Sha256};
    let bytes = serde_json::to_vec(&Preferences { engine }).expect("engine serialization");
    PreferenceSnapshot {
        engine,
        revision: format!("{:x}", Sha256::digest(bytes)),
    }
}

pub struct Invocation {
    pub arguments: Vec<String>,
    pub input: Vec<u8>,
    pub response_file: Option<&'static str>,
}

/// Prompts travel on stdin, never through a shell or a command-line argument.
pub fn invocation(engine: Engine, prompt: &str, schema: &Value) -> Invocation {
    use serde_json::json;
    let arguments: Vec<String> =
        match engine {
            Engine::Codex => [
                "exec",
                "--ignore-user-config",
                "--ephemeral",
                "--skip-git-repo-check",
                "--sandbox",
                "read-only",
                "--color",
                "never",
                "--output-schema",
                "response.schema.json",
                "--output-last-message",
                "response.json",
                "-",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect(),
            Engine::Claude => vec![
                "--print".into(),
                "--output-format".into(),
                "json".into(),
                "--json-schema".into(),
                schema.to_string(),
                "--tools".into(),
                "".into(),
                "--permission-mode".into(),
                "dontAsk".into(),
                "--no-session-persistence".into(),
                "--setting-sources".into(),
                "".into(),
                "--settings".into(),
                json!({"disableAllHooks":true}).to_string(),
                "--strict-mcp-config".into(),
                "--mcp-config".into(),
                json!({"mcpServers":{}}).to_string(),
            ],
            Engine::Agy => vec!["--print=".into(), "--input-format".into(), "stream-json".into(),
            "--output-format".into(), "stream-json".into(), "--json-schema".into(),
            "response.schema.json".into(), "--mode".into(), "plan".into(), "--sandbox".into(),
            "--disable-slash-commands".into(), "--settings".into(),
            json!({"toolPermission":"request-review","permissions":{"allow":[],"deny":[
                "command(*)","read_file(*)","write_file(*)","read_url(*)","execute_url(*)","mcp(*)"
            ]}}).to_string()],
        };
    let input = if engine == Engine::Agy {
        let mut line =
            json!({"event":"user","message":{"role":"user","content":prompt}}).to_string();
        line.push('\n');
        line.into_bytes()
    } else {
        prompt.as_bytes().to_vec()
    };
    Invocation {
        arguments,
        input,
        response_file: (engine == Engine::Codex).then_some("response.json"),
    }
}

/// AGY progress is not an answer. Require exactly one terminal structured result.
pub fn decode_stream(bytes: &[u8]) -> Result<Value, &'static str> {
    let mut result = None;
    for line in bytes
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.iter().all(u8::is_ascii_whitespace))
    {
        let event: Value = serde_json::from_slice(line).map_err(|_| "provider_output")?;
        if !event.is_object() {
            return Err("provider_output");
        }
        if event["event"] == "result" {
            if result.is_some() {
                return Err("provider_output");
            }
            result = Some(decode(Engine::Agy, event["result"].to_string().as_bytes())?);
        }
    }
    result.ok_or("provider_output")
}

/// Execute a single isolated provider call. Diagnostics are deliberately not
/// returned: providers may echo prompts or credential metadata on stderr.
pub async fn run(
    program: &std::path::Path,
    engine: Engine,
    schema: &Value,
    prompt: &str,
    timeout: std::time::Duration,
) -> Result<Value, &'static str> {
    use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};
    const LIMIT: u64 = 8 * 1024 * 1024;
    async fn bounded(reader: impl AsyncRead + Unpin) -> Result<Vec<u8>, &'static str> {
        let mut bytes = Vec::new();
        reader
            .take(LIMIT + 1)
            .read_to_end(&mut bytes)
            .await
            .map_err(|_| "provider_io")?;
        if bytes.len() as u64 > LIMIT {
            return Err("provider_output_limit");
        }
        Ok(bytes)
    }
    let directory = tempfile::tempdir().map_err(|_| "provider_io")?;
    tokio::fs::write(
        directory.path().join("response.schema.json"),
        schema.to_string(),
    )
    .await
    .map_err(|_| "provider_io")?;
    let request = invocation(engine, prompt, schema);
    let mut command = tokio::process::Command::new(program);
    command
        .args(&request.arguments)
        .current_dir(directory.path())
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true);
    if engine == Engine::Codex
        && let Ok(model) = std::env::var("SYSGRAF_CODEX_MODEL")
    {
        command.args(["--model", &model]);
    }
    let mut child = command.spawn().map_err(|_| "provider_unavailable")?;
    let mut input = child.stdin.take().ok_or("provider_io")?;
    let stdout = child.stdout.take().ok_or("provider_io")?;
    let stderr = child.stderr.take().ok_or("provider_io")?;
    let operation = async {
        let send = async {
            input
                .write_all(&request.input)
                .await
                .map_err(|_| "provider_io")?;
            drop(input);
            Ok(())
        };
        let wait = async { child.wait().await.map_err(|_| "provider_io") };
        let (_, output, _, status) =
            tokio::try_join!(send, bounded(stdout), bounded(stderr), wait)?;
        if !status.success() {
            return Err("provider_failed");
        }
        if let Some(file) = request.response_file {
            let file = tokio::fs::File::open(directory.path().join(file))
                .await
                .map_err(|_| "provider_io")?;
            decode(engine, &bounded(file).await?)
        } else if engine == Engine::Agy {
            decode_stream(&output)
        } else {
            decode(engine, &output)
        }
    };
    tokio::time::timeout(timeout, operation)
        .await
        .map_err(|_| "provider_timeout")?
}

#[cfg(test)]
mod app_tests {
    use super::*;
    use crate::*;
    use axum::{
        body::{Body, to_bytes},
        http::Request,
    };
    use tower::ServiceExt;

    #[tokio::test]
    async fn preference_http_persists_globally_and_rejects_stale_or_invalid_choices() {
        let directory = tempfile::tempdir().unwrap();
        let mut app = crate::tests::app();
        app.root = directory.path().into();
        let router = crate::router(app);
        async fn call(router: &Router, method: &str, body: Value) -> (StatusCode, Value) {
            let response = router
                .clone()
                .oneshot(
                    Request::builder()
                        .method(method)
                        .uri("/api/preferences")
                        .header("host", "127.0.0.1:3000")
                        .header("content-type", "application/json")
                        .body(Body::from(body.to_string()))
                        .unwrap(),
                )
                .await
                .unwrap();
            let status = response.status();
            let bytes = to_bytes(response.into_body(), 1_000_000).await.unwrap();
            (
                status,
                serde_json::from_slice(&bytes).unwrap_or(Value::Null),
            )
        }
        let (status, initial) = call(&router, "GET", json!({})).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(initial["engine"], "codex");
        assert_eq!(initial["engines"].as_array().unwrap().len(), 3);
        let (status, changed) = call(
            &router,
            "POST",
            json!({"engine":"claude","revision":initial["revision"]}),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(changed["engine"], "claude");
        assert_eq!(
            call(
                &router,
                "POST",
                json!({"engine":"agy","revision":initial["revision"]})
            )
            .await
            .0,
            StatusCode::CONFLICT
        );
        assert_eq!(
            call(
                &router,
                "POST",
                json!({"engine":"/bin/sh","revision":changed["revision"]})
            )
            .await
            .0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(call(&router, "GET", json!({})).await.1["engine"], "claude");
        assert_eq!(
            PreferenceStore::new(directory.path())
                .read()
                .unwrap()
                .engine,
            Engine::Claude
        );
    }
}

#[derive(Clone)]
pub(crate) struct Configuration {
    pub agy: std::path::PathBuf,
    pub claude: std::path::PathBuf,
    pub captured: Option<Engine>,
    pub writes: std::sync::Arc<tokio::sync::Mutex<()>>,
}
impl Default for Configuration {
    fn default() -> Self {
        Self {
            agy: std::env::var_os("SYSGRAF_AGY")
                .unwrap_or_else(|| "agy".into())
                .into(),
            claude: std::env::var_os("SYSGRAF_CLAUDE")
                .unwrap_or_else(|| "claude".into())
                .into(),
            captured: None,
            writes: Default::default(),
        }
    }
}
fn preference_error(code: &'static str) -> crate::ApiError {
    crate::ApiError(
        if code == "preferences_conflict" {
            axum::http::StatusCode::CONFLICT
        } else {
            axum::http::StatusCode::UNPROCESSABLE_ENTITY
        },
        code,
        String::new(),
    )
}
fn store(app: &crate::App) -> PreferenceStore {
    PreferenceStore::new(app.project_home.as_deref().unwrap_or(&app.root))
}
fn available(program: &std::path::Path) -> bool {
    fn executable(path: &std::path::Path) -> bool {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            path.metadata()
                .is_ok_and(|info| info.is_file() && info.permissions().mode() & 0o111 != 0)
        }
        #[cfg(not(unix))]
        {
            path.is_file()
        }
    }
    if program.components().count() > 1 {
        return executable(program);
    }
    std::env::var_os("PATH").is_some_and(|paths| {
        std::env::split_paths(&paths).any(|path| executable(&path.join(program)))
    })
}
pub(crate) async fn preferences(app: &crate::App) -> crate::Result<Value> {
    let _guard = app.assistant.writes.lock().await;
    let snapshot = store(app).read().map_err(preference_error)?;
    Ok(
        serde_json::json!({"engine":snapshot.engine,"revision":snapshot.revision,"engines":[
            {"id":"codex","name":"Codex CLI","available":available(&app.codex)},
            {"id":"agy","name":"AGY CLI","available":available(&app.assistant.agy)},
            {"id":"claude","name":"Claude Code CLI","available":available(&app.assistant.claude)}
        ]}),
    )
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PreferenceInput {
    pub engine: Engine,
    pub revision: String,
}
pub(crate) async fn set_preferences(
    app: &crate::App,
    input: PreferenceInput,
) -> crate::Result<Value> {
    {
        let _guard = app.assistant.writes.lock().await;
        store(app)
            .set(input.engine, &input.revision)
            .map_err(preference_error)?;
    }
    preferences(app).await
}
pub(crate) async fn get_http(
    axum::extract::State(app): axum::extract::State<crate::App>,
) -> crate::Result<axum::Json<Value>> {
    Ok(axum::Json(preferences(&app).await?))
}
pub(crate) async fn set_http(
    axum::extract::State(app): axum::extract::State<crate::App>,
    axum::Json(input): axum::Json<PreferenceInput>,
) -> crate::Result<axum::Json<Value>> {
    Ok(axum::Json(set_preferences(&app, input).await?))
}

#[cfg(all(test, unix))]
mod routing_tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[tokio::test]
    async fn session_override_routes_to_selected_cli_without_changing_the_default() {
        let directory = tempfile::tempdir().unwrap();
        let mut app = crate::tests::app();
        app.root = directory.path().into();
        for (engine, filename) in [
            (Engine::Codex, "codex"),
            (Engine::Agy, "agy"),
            (Engine::Claude, "claude"),
        ] {
            let program = directory.path().join(filename);
            let script = format!(
                r#"#!/usr/bin/env python3
import json,sys
prompt=sys.stdin.read()
assert 'route this request' in prompt
answer={{'engine':'{filename}'}}
if '{filename}'=='codex':
 open('response.json','w').write(json.dumps(answer))
elif '{filename}'=='agy':
 print(json.dumps({{'event':'result','result':{{'status':'SUCCESS','structured_output':answer}}}}))
else:
 print(json.dumps({{'type':'result','subtype':'success','is_error':False,'structured_output':answer}}))
"#
            );
            std::fs::write(&program, script).unwrap();
            std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
            match engine {
                Engine::Codex => app.codex = program,
                Engine::Agy => app.assistant.agy = program,
                Engine::Claude => app.assistant.claude = program,
            }
        }
        let settings = PreferenceStore::new(directory.path());
        settings
            .set(Engine::Claude, &settings.read().unwrap().revision)
            .unwrap();
        let schema = serde_json::json!({"type":"object"});
        let default = crate::run_codex_json(&app, &schema, "route this request")
            .await
            .unwrap();
        assert_eq!(default["engine"], "claude");
        for (engine, name) in [
            (Engine::Codex, "codex"),
            (Engine::Agy, "agy"),
            (Engine::Claude, "claude"),
        ] {
            let mut session = app.clone();
            session.assistant.captured = Some(engine);
            let answer = crate::run_codex_json(&session, &schema, "route this request")
                .await
                .unwrap();
            assert_eq!(answer["engine"], name);
            assert_eq!(settings.read().unwrap().engine, Engine::Claude);
        }
        app.assistant.captured = Some(Engine::Agy);
        app.assistant.agy = directory.path().join("unavailable");
        assert_eq!(
            crate::run_codex_json(&app, &schema, "route this request")
                .await
                .unwrap_err()
                .1,
            "provider_unavailable"
        );
    }
}

pub(crate) async fn capture(
    app: &crate::App,
    selected: Option<Engine>,
) -> crate::Result<crate::App> {
    let _guard = app.assistant.writes.lock().await;
    let engine = match selected.or(app.assistant.captured) {
        Some(engine) => engine,
        None => store(app).read().map_err(preference_error)?.engine,
    };
    let mut captured = app.clone();
    captured.assistant.captured = Some(engine);
    Ok(captured)
}
pub(crate) async fn run_for_app(
    app: &crate::App,
    schema: &Value,
    prompt: &str,
) -> crate::Result<Value> {
    let captured = capture(app, None).await?;
    let engine = captured.assistant.captured.expect("captured provider");
    let program = match engine {
        Engine::Codex => &captured.codex,
        Engine::Agy => &captured.assistant.agy,
        Engine::Claude => &captured.assistant.claude,
    };
    run(program, engine, schema, prompt, captured.process_timeout)
        .await
        .map_err(|code| {
            // Preserve established error IDs for existing Codex clients.
            let code = if engine == Engine::Codex {
                match code {
                    "provider_unavailable" => "codex_unavailable",
                    "provider_failed" => "codex_failed",
                    "provider_timeout" => "codex_timeout",
                    "provider_output" => "codex_output",
                    "provider_io" => "io",
                    other => other,
                }
            } else {
                code
            };
            crate::fail(code, "")
        })
}

#[cfg(all(test, unix))]
mod proposal_tests {
    use super::*;
    use crate::*;
    use std::os::unix::fs::PermissionsExt;

    #[tokio::test]
    async fn proposal_override_is_recorded_and_reused_for_followups() {
        let directory = tempfile::tempdir().unwrap();
        let mut app = crate::tests::app();
        app.root = directory.path().into();
        std::fs::create_dir(app.root.join("models")).unwrap();
        let model = json!({"version":1,"name":{"en":"Synthetic routing"},"description":{"en":""},"contexts":{},"nodes":{},"links":{}});
        std::fs::write(
            app.root.join("models/workspace.k"),
            crate::model::source(&model),
        )
        .unwrap();
        for (engine, name) in [(Engine::Codex, "codex"), (Engine::Claude, "claude")] {
            let program = app.root.join(name);
            std::fs::write(&program,format!(r#"#!/usr/bin/env python3
import sys,json
sys.stdin.read()
answer={{'summary':'Response from {name}','changes':[]}}
if '{name}'=='codex': open('response.json','w').write(json.dumps(answer))
else: print(json.dumps({{'type':'result','subtype':'success','is_error':False,'structured_output':answer}}))
"#)).unwrap();
            std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
            if engine == Engine::Codex {
                app.codex = program;
            } else {
                app.assistant.claude = program;
            }
        }
        let revision = crate::snapshot(&app).await.unwrap().revision;
        let conversation = crate::refinements::create(State(app.clone()))
            .await
            .unwrap()
            .0
            .id;
        for selected in [Some(Engine::Claude), None] {
            let mut input = json!({"scope":{"kind":"project","id":""},"revision":revision,"prompt":"Explain without changing the model","locale":"en","conversation":conversation});
            if let Some(engine) = selected {
                input["engine"] = json!(engine);
            }
            let response = crate::proposals::create(
                State(app.clone()),
                Json(serde_json::from_value(input).unwrap()),
            )
            .await
            .unwrap()
            .0;
            let id = response["id"].as_str().unwrap();
            // Observe the operation for its configured provider deadline. A
            // shorter polling window tests host scheduling, not CLI routing.
            let completed =
                tokio::time::timeout(app.process_timeout + Duration::from_secs(5), async {
                    loop {
                        let job = crate::proposal_records::get(&app, id).await.unwrap();
                        if job.status != "running" {
                            break job;
                        }
                        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                    }
                })
                .await
                .unwrap();
            assert_eq!(completed.status, "answered");
            assert_eq!(completed.summary, "Response from claude");
            let record = crate::refinements::get(State(app.clone()), Path(conversation.clone()))
                .await
                .unwrap()
                .0;
            assert_eq!(record.turns.last().unwrap().engine, Some(Engine::Claude));
            assert_eq!(
                PreferenceStore::new(directory.path())
                    .read()
                    .unwrap()
                    .engine,
                Engine::Codex
            );
        }
    }
}
