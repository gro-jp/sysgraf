//! App-owned contracts for test-first code generation. Provider claims are not execution evidence.
use crate::specifications::Text;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub type Files = BTreeMap<String, String>;
pub const MAX_SOURCE_BYTES: usize = 1024 * 1024;
pub const ACCEPTANCE: &str = "tests/acceptance.rs";
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceFile {
    pub path: String,
    pub content: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    pub name: String,
    pub sections: Vec<String>,
    pub expectation: Text,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PlanResponse {
    summary: Text,
    files: Vec<SourceFile>,
    cases: Vec<Case>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ImplementationResponse {
    summary: Text,
    files: Vec<SourceFile>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestPlan {
    pub summary: Text,
    pub files: Files,
    pub cases: Vec<Case>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Implementation {
    pub summary: Text,
    pub files: Files,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Red,
    Green,
}
/// Filled only by the process runner, never deserialized from provider output.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessOutcome {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
    pub truncated: bool,
}
impl ProcessOutcome {
    pub fn successful(&self) -> bool {
        self.code == Some(0) && !self.timed_out && !self.truncated
    }
    fn completed(&self) -> bool {
        self.code.is_some() && !self.timed_out && !self.truncated
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestObservation {
    pub passed: Vec<String>,
    pub failed: Vec<String>,
}
fn complete(text: &Text) -> bool {
    [&text.en, &text.ja]
        .into_iter()
        .all(|v| !v.trim().is_empty() && v.len() <= 10_000)
}
fn test_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 120
        && name.split("::").all(|part| {
            part.bytes()
                .next()
                .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
                && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        })
}
fn writable(path: &str) -> bool {
    if path.len() > 160
        || path.contains("..")
        || ["src/main.rs", "static/htmx.min.js"].contains(&path)
    {
        return false;
    }
    let parts: Vec<_> = path.split('/').collect();
    if !(2..=5).contains(&parts.len())
        || !parts.iter().all(|part| {
            !part.is_empty()
                && !part.starts_with('.')
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
        })
    {
        return false;
    }
    match parts[0] {
        "src" => path.ends_with(".rs"),
        "static" => path.ends_with(".js") || path.ends_with(".css"),
        _ => false,
    }
}
fn files(values: Vec<SourceFile>, allow_tests: bool) -> Result<Files, String> {
    if values.is_empty() || values.len() > 128 {
        return Err("generation_files".into());
    }
    let mut files = Files::new();
    let mut bytes = 0;
    for file in values {
        bytes += file.content.len();
        if !(writable(&file.path) || allow_tests && file.path == ACCEPTANCE)
            || file.content.trim().is_empty()
            || file.content.contains('\0')
            || bytes > MAX_SOURCE_BYTES
            || files.insert(file.path, file.content).is_some()
        {
            return Err("generation_files".into());
        }
    }
    Ok(files)
}
pub fn validate_test_plan(value: Value, allowed: &BTreeSet<String>) -> Result<TestPlan, String> {
    let plan: PlanResponse = serde_json::from_value(value).map_err(|_| "generation_output")?;
    if !complete(&plan.summary)
        || plan.cases.is_empty()
        || plan.cases.len() > 128
        || allowed.is_empty()
    {
        return Err("generation_cases".into());
    }
    let files = files(plan.files, true)?;
    if !files.contains_key("src/lib.rs") || !files.contains_key(ACCEPTANCE) {
        return Err("generation_files".into());
    }
    let mut names = BTreeSet::new();
    let mut covered = BTreeSet::new();
    for case in &plan.cases {
        if !test_name(&case.name)
            || !names.insert(case.name.clone())
            || !complete(&case.expectation)
            || case.sections.is_empty()
            || case.sections.len() > 512
        {
            return Err("generation_cases".into());
        }
        let unique: BTreeSet<_> = case.sections.iter().cloned().collect();
        if unique.len() != case.sections.len() || !unique.is_subset(allowed) {
            return Err("generation_coverage".into());
        }
        covered.extend(unique);
    }
    if &covered != allowed {
        return Err("generation_coverage".into());
    }
    Ok(TestPlan {
        summary: plan.summary,
        files,
        cases: plan.cases,
    })
}
pub fn validate_implementation(value: Value, tests: &TestPlan) -> Result<Implementation, String> {
    let implementation: ImplementationResponse =
        serde_json::from_value(value).map_err(|_| "generation_output")?;
    if !complete(&implementation.summary) {
        return Err("generation_output".into());
    }
    let changes = files(implementation.files, false)?;
    if changes
        .iter()
        .all(|(path, content)| tests.files.get(path) == Some(content))
    {
        return Err("generation_unchanged".into());
    }
    let mut files = tests.files.clone();
    files.extend(changes);
    if files.values().map(String::len).sum::<usize>() > MAX_SOURCE_BYTES {
        return Err("generation_files".into());
    }
    Ok(Implementation {
        summary: implementation.summary,
        files,
    })
}
/// Verify a compiled, inventoried acceptance suite. Captured failure details are
/// excluded from parsing so printed application output is not mistaken for test names.
pub fn verify_tests(
    phase: Phase,
    plan: &TestPlan,
    build: &ProcessOutcome,
    listing: &ProcessOutcome,
    run: &ProcessOutcome,
) -> Result<TestObservation, String> {
    if !build.successful() {
        return Err("generation_compile".into());
    }
    if !listing.successful() || !run.completed() {
        return Err("generation_execution".into());
    }
    let expected: BTreeSet<_> = plan.cases.iter().map(|c| c.name.clone()).collect();
    let mut names = BTreeSet::new();
    for name in listing
        .stdout
        .lines()
        .filter_map(|line| line.strip_suffix(": test"))
    {
        if !names.insert(name.to_owned()) {
            return Err("generation_inventory".into());
        }
    }
    if names != expected {
        return Err("generation_inventory".into());
    }
    let mut statuses = BTreeMap::new();
    for line in run
        .stdout
        .split("\nfailures:")
        .next()
        .unwrap_or_default()
        .lines()
    {
        let Some(rest) = line.strip_prefix("test ") else {
            continue;
        };
        let Some((name, status)) = rest.split_once(" ... ") else {
            continue;
        };
        if !expected.contains(name)
            || !["ok", "FAILED"].contains(&status)
            || statuses
                .insert(name.to_owned(), status.to_owned())
                .is_some()
        {
            return Err("generation_results".into());
        }
    }
    if statuses.keys().cloned().collect::<BTreeSet<_>>() != expected {
        return Err("generation_results".into());
    }
    let passed: Vec<_> = statuses
        .iter()
        .filter(|(_, s)| s.as_str() == "ok")
        .map(|(n, _)| n.clone())
        .collect();
    let failed: Vec<_> = statuses
        .iter()
        .filter(|(_, s)| s.as_str() == "FAILED")
        .map(|(n, _)| n.clone())
        .collect();
    if (phase == Phase::Red && (run.code != Some(101) || failed.is_empty()))
        || (phase == Phase::Green && (run.code != Some(0) || !failed.is_empty()))
    {
        return Err("generation_phase".into());
    }
    let summary = format!(
        "test result: {}. {} passed; {} failed; 0 ignored; 0 measured; 0 filtered out;",
        if phase == Phase::Red { "FAILED" } else { "ok" },
        passed.len(),
        failed.len()
    );
    if !run.stdout.lines().any(|line| line.starts_with(&summary)) {
        return Err("generation_results".into());
    }
    Ok(TestObservation { passed, failed })
}
fn text_schema() -> Value {
    json!({"type":"object","additionalProperties":false,"required":["en","ja"],"properties":{"en":{"type":"string"},"ja":{"type":"string"}}})
}
fn file_schema() -> Value {
    json!({"type":"array","items":{"type":"object","additionalProperties":false,"required":["path","content"],"properties":{"path":{"type":"string"},"content":{"type":"string"}}}})
}
pub fn test_plan_schema() -> Value {
    json!({"type":"object","additionalProperties":false,"required":["summary","files","cases"],"properties":{"summary":text_schema(),"files":file_schema(),"cases":{"type":"array","items":{"type":"object","additionalProperties":false,"required":["name","sections","expectation"],"properties":{"name":{"type":"string"},"sections":{"type":"array","items":{"type":"string"}},"expectation":text_schema()}}}}})
}
pub fn implementation_schema() -> Value {
    json!({"type":"object","additionalProperties":false,"required":["summary","files"],"properties":{"summary":text_schema(),"files":file_schema()}})
}

pub(crate) fn validate_runtime_files(values: &Files) -> Result<(), String> {
    files(
        values
            .iter()
            .map(|(path, content)| SourceFile {
                path: path.clone(),
                content: content.clone(),
            })
            .collect(),
        true,
    )
    .map(|_| ())
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RejectionStage {
    TestPlan,
    Implementation,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RejectedOutput {
    pub stage: RejectionStage,
    pub error: String,
    pub files: Vec<String>,
    pub candidate: Option<Value>,
    pub omitted: bool,
}
/// Keep rejected output as inert project evidence, never as executable files.
/// Oversized candidates retain only bounded filenames and the validation code.
pub fn capture_rejection(stage: RejectionStage, error: &str, value: Value) -> RejectedOutput {
    struct Budget(usize);
    impl std::io::Write for Budget {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            if bytes.len() > self.0 {
                return Err(std::io::Error::other(
                    "rejected output exceeds evidence budget",
                ));
            }
            self.0 -= bytes.len();
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let files = value
        .get("files")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .take(128)
        .filter_map(|file| file.get("path").and_then(Value::as_str))
        .map(|path| path.chars().take(160).collect())
        .collect();
    let omitted = serde_json::to_writer(&mut Budget(MAX_SOURCE_BYTES * 2), &value).is_err();
    RejectedOutput {
        stage,
        error: error.chars().take(160).collect(),
        files,
        candidate: if omitted { None } else { Some(value) },
        omitted,
    }
}
