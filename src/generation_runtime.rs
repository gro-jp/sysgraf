//! Isolated, resource-bounded execution of generated Rust/HARM sources.
use crate::generation::{self, Files, Phase, ProcessOutcome, TestObservation, TestPlan};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{path::PathBuf, process::Stdio, time::Duration};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWriteExt},
    process::Command,
};

const OUTPUT_LIMIT: usize = 1024 * 1024;
pub const DEFAULT_IMAGE: &str = "sysgraf-generator-rust-harm:1.100.1-v1";
#[derive(Clone, Debug)]
pub struct RuntimeConfig {
    pub program: PathBuf,
    pub image: String,
    pub timeout: Duration,
}
impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            program: "docker".into(),
            image: DEFAULT_IMAGE.into(),
            timeout: Duration::from_secs(300),
        }
    }
}
#[derive(Clone, Debug)]
pub struct Runtime {
    config: RuntimeConfig,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeImage {
    pub id: String,
    pub generator: String,
    pub rust: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Execution {
    pub phase: Phase,
    pub image: String,
    pub tests_hash: String,
    pub build: ProcessOutcome,
    pub listing: Option<ProcessOutcome>,
    pub tests: Option<ProcessOutcome>,
    pub all_tests: Option<ProcessOutcome>,
    pub cleanup: Option<ProcessOutcome>,
    pub observation: Option<TestObservation>,
    pub error: Option<String>,
}
impl Runtime {
    pub fn new(config: RuntimeConfig) -> Self {
        Self { config }
    }
    /// Resolve a mutable image name once for all phases of a generation job.
    pub async fn pin(&self) -> Result<Self, String> {
        let image = self.inspect().await?;
        let mut config = self.config.clone();
        config.image = image.id;
        Ok(Self::new(config))
    }
    pub async fn inspect(&self) -> Result<RuntimeImage, String> {
        let name = &self.config.image;
        if name.is_empty()
            || name.len() > 256
            || name.starts_with('-')
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._:/@-".contains(&b))
        {
            return Err("generation_runtime_image".into());
        }
        let result = self
            .command(&["image", "inspect", name], None, Duration::from_secs(15))
            .await;
        if !result.successful() {
            return Err("generation_runtime_unavailable".into());
        }
        let value: Value =
            serde_json::from_str(&result.stdout).map_err(|_| "generation_runtime_image")?;
        let image = &value[0];
        let id = image["Id"].as_str().ok_or("generation_runtime_image")?;
        let bare = id.strip_prefix("sha256:").unwrap_or(id);
        if bare.len() != 64 || !bare.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("generation_runtime_image".into());
        }
        let labels = &image["Config"]["Labels"];
        if labels["io.sysgraf.generator"] != "rust-harm-v1"
            || labels["io.sysgraf.rust"] != "1.100.1"
        {
            return Err("generation_runtime_image".into());
        }
        Ok(RuntimeImage {
            id: id.into(),
            generator: "rust-harm-v1".into(),
            rust: "1.100.1".into(),
        })
    }
    async fn command(
        &self,
        args: &[&str],
        input: Option<Vec<u8>>,
        timeout: Duration,
    ) -> ProcessOutcome {
        process(&self.config.program, args, input, timeout).await
    }
    async fn control(&self, args: &[&str], input: Option<Vec<u8>>) -> Result<(), String> {
        let result = self.command(args, input, Duration::from_secs(30)).await;
        if result.successful() {
            Ok(())
        } else {
            Err(format!(
                "generation_runtime_setup: {}",
                result.stderr.chars().take(4000).collect::<String>()
            ))
        }
    }
    pub async fn run_phase(
        &self,
        files: &Files,
        plan: &TestPlan,
        phase: Phase,
    ) -> Result<Execution, String> {
        if files.get(generation::ACCEPTANCE) != plan.files.get(generation::ACCEPTANCE) {
            return Err("generation_tests_changed".into());
        }
        let archive = project_archive(files)?;
        let image = self.inspect().await?;
        let name = format!(
            "sysgraf-gen-{}-{}",
            uuid::Uuid::new_v4(),
            if phase == Phase::Red { "red" } else { "green" }
        );
        let mut guard = ContainerGuard {
            program: self.config.program.clone(),
            name: name.clone(),
            armed: true,
        };
        let mut result: Result<Execution, String> = async {
            self.control(
                &[
                    "create",
                    "--name",
                    &name,
                    "--pull=never",
                    "--rm",
                    "--network=none",
                    "--read-only",
                    "--cap-drop=ALL",
                    "--security-opt=no-new-privileges",
                    "--pids-limit=256",
                    "--memory=2g",
                    "--cpus=2",
                    "--user=65534:65534",
                    "--tmpfs",
                    "/work:rw,exec,nosuid,nodev,size=2g,mode=1777",
                    "--tmpfs",
                    "/tmp:rw,noexec,nosuid,nodev,size=256m,mode=1777",
                    "--workdir",
                    "/work",
                    &image.id,
                    "sleep",
                    "1200",
                ],
                None,
            )
            .await?;
            self.control(&["start", &name], None).await?;
            self.control(
                &[
                    "exec",
                    &name,
                    "cp",
                    "-R",
                    "--preserve=timestamps",
                    "/opt/cargo",
                    "/work/cargo",
                ],
                None,
            )
            .await?;
            self.control(
                &[
                    "exec",
                    &name,
                    "cp",
                    "-R",
                    "--preserve=timestamps",
                    "/opt/target",
                    "/work/target",
                ],
                None,
            )
            .await?;
            self.control(
                &[
                    "exec",
                    "-i",
                    &name,
                    "tar",
                    "--no-same-owner",
                    "--no-same-permissions",
                    "-xf",
                    "-",
                    "-C",
                    "/work",
                ],
                Some(archive),
            )
            .await?;
            // Archive timestamps are deterministic. Never reuse the image's warm-up
            // package binary as evidence for newly supplied generated source.
            self.control(
                &[
                    "exec",
                    &name,
                    "cargo",
                    "clean",
                    "--package",
                    "sysgraf_generated",
                    "--offline",
                ],
                None,
            )
            .await?;
            let build = self
                .command(
                    &[
                        "exec",
                        &name,
                        "cargo",
                        "test",
                        "--locked",
                        "--offline",
                        "--all-targets",
                        "--no-run",
                    ],
                    None,
                    self.config.timeout,
                )
                .await;
            let mut execution = Execution {
                phase,
                image: image.id,
                tests_hash: format!(
                    "{:x}",
                    Sha256::digest(files[generation::ACCEPTANCE].as_bytes())
                ),
                build,
                listing: None,
                tests: None,
                all_tests: None,
                cleanup: None,
                observation: None,
                error: None,
            };
            if !execution.build.successful() {
                execution.error = Some("generation_compile".into());
                return Ok(execution);
            }
            let listing = self
                .command(
                    &[
                        "exec",
                        &name,
                        "cargo",
                        "test",
                        "--locked",
                        "--offline",
                        "--test",
                        "acceptance",
                        "--",
                        "--list",
                        "--color",
                        "never",
                    ],
                    None,
                    self.config.timeout,
                )
                .await;
            if !listing.successful() {
                execution.listing = Some(listing);
                execution.error = Some("generation_execution".into());
                return Ok(execution);
            }
            let tests = self
                .command(
                    &[
                        "exec",
                        &name,
                        "cargo",
                        "test",
                        "--locked",
                        "--offline",
                        "--test",
                        "acceptance",
                        "--",
                        "--test-threads=1",
                        "--color",
                        "never",
                    ],
                    None,
                    self.config.timeout,
                )
                .await;
            match generation::verify_tests(phase, plan, &execution.build, &listing, &tests) {
                Ok(observation) => execution.observation = Some(observation),
                Err(error) => execution.error = Some(error),
            }
            execution.listing = Some(listing);
            execution.tests = Some(tests);
            if phase == Phase::Green && execution.error.is_none() {
                let all = self
                    .command(
                        &[
                            "exec",
                            &name,
                            "cargo",
                            "test",
                            "--locked",
                            "--offline",
                            "--all-targets",
                            "--",
                            "--test-threads=1",
                            "--color",
                            "never",
                        ],
                        None,
                        self.config.timeout,
                    )
                    .await;
                if !all.successful() {
                    execution.error = Some("generation_all_tests".into());
                }
                execution.all_tests = Some(all);
            }
            Ok(execution)
        }
        .await;
        let cleanup = self
            .command(&["rm", "-f", &name], None, Duration::from_secs(15))
            .await;
        if cleanup.successful() {
            guard.armed = false;
        }
        if let Ok(execution) = &mut result {
            if !cleanup.successful() {
                execution
                    .error
                    .get_or_insert_with(|| "generation_cleanup".into());
            }
            execution.cleanup = Some(cleanup);
        }
        result
    }
}
struct ContainerGuard {
    program: PathBuf,
    name: String,
    armed: bool,
}
impl Drop for ContainerGuard {
    fn drop(&mut self) {
        if self.armed
            && let Ok(handle) = tokio::runtime::Handle::try_current()
        {
            let program = self.program.clone();
            let name = self.name.clone();
            handle.spawn(async move {
                let _ = process(
                    &program,
                    &["rm", "-f", &name],
                    None,
                    Duration::from_secs(15),
                )
                .await;
            });
        }
    }
}
async fn read_bounded(mut stream: impl AsyncRead + Unpin) -> (String, bool) {
    let mut result = Vec::new();
    let mut truncated = false;
    let mut buffer = [0u8; 8192];
    loop {
        match stream.read(&mut buffer).await {
            Ok(0) => break,
            Ok(n) => {
                let retain = n.min(OUTPUT_LIMIT.saturating_sub(result.len()));
                result.extend_from_slice(&buffer[..retain]);
                truncated |= retain < n;
            }
            Err(_) => {
                truncated = true;
                break;
            }
        }
    }
    (String::from_utf8_lossy(&result).into_owned(), truncated)
}
async fn collected(task: &mut tokio::task::JoinHandle<(String, bool)>) -> (String, bool) {
    match tokio::time::timeout(Duration::from_secs(2), &mut *task).await {
        Ok(Ok(value)) => value,
        _ => {
            task.abort();
            (String::new(), true)
        }
    }
}
async fn process(
    program: &std::path::Path,
    args: &[&str],
    input: Option<Vec<u8>>,
    timeout: Duration,
) -> ProcessOutcome {
    let mut child = match Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
    {
        Ok(child) => child,
        Err(error) => {
            return ProcessOutcome {
                code: None,
                stdout: String::new(),
                stderr: error.to_string(),
                timed_out: false,
                truncated: false,
            };
        }
    };
    let mut stdout = tokio::spawn(read_bounded(child.stdout.take().unwrap()));
    let mut stderr = tokio::spawn(read_bounded(child.stderr.take().unwrap()));
    let mut stdin = child.stdin.take().unwrap();
    let writer = tokio::spawn(async move {
        if let Some(input) = input {
            let _ = stdin.write_all(&input).await;
        }
    });
    let (code, timed_out) = match tokio::time::timeout(timeout, child.wait()).await {
        Ok(Ok(status)) => (status.code(), false),
        Ok(Err(_)) => (None, false),
        Err(_) => {
            let _ = child.kill().await;
            let _ = child.wait().await;
            (None, true)
        }
    };
    writer.abort();
    let (stdout, out_cut) = collected(&mut stdout).await;
    let (stderr, err_cut) = collected(&mut stderr).await;
    ProcessOutcome {
        code,
        stdout,
        stderr,
        timed_out,
        truncated: out_cut || err_cut,
    }
}
/// Fixed manifest, lockfile, entry point and local HTMX asset cannot be changed by a provider.
pub fn project_files(files: &Files) -> Result<Files, String> {
    if files.get(generation::ACCEPTANCE).is_none() || files.get("src/lib.rs").is_none() {
        return Err("generation_files".into());
    }
    generation::validate_runtime_files(files)?;
    let mut result = files.clone();
    for (name, content) in [
        (
            "Cargo.toml",
            include_str!("../generators/rust-harm/Cargo.toml"),
        ),
        (
            "Cargo.lock",
            include_str!("../generators/rust-harm/Cargo.lock"),
        ),
        (
            "src/main.rs",
            include_str!("../generators/rust-harm/src/main.rs"),
        ),
        (
            "static/htmx.min.js",
            include_str!("../static/vendor/htmx.min.js"),
        ),
        (
            "HTMX-LICENSE.txt",
            include_str!("../static/vendor/HTMX-LICENSE"),
        ),
        (
            "rust-toolchain.toml",
            "[toolchain]\nchannel = \"1.100.1\"\nprofile = \"minimal\"\n",
        ),
    ] {
        result.insert(name.into(), content.into());
    }
    Ok(result)
}
pub fn project_archive(files: &Files) -> Result<Vec<u8>, String> {
    let files = project_files(files)?;
    let mut archive = tar::Builder::new(Vec::new());
    for (path, source) in files {
        let mut header = tar::Header::new_gnu();
        header.set_size(source.len() as u64);
        header.set_mode(0o644);
        header.set_mtime(0);
        header.set_cksum();
        archive
            .append_data(&mut header, path, source.as_bytes())
            .map_err(|_| "generation_archive")?;
    }
    archive
        .into_inner()
        .map_err(|_| "generation_archive".into())
}
