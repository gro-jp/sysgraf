//! App-owned contracts for test-first code generation. Provider claims are not execution evidence.
use crate::generator_profiles::{GeneratorProfile, RustHarm, SourcePolicy};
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
#[serde(deny_unknown_fields)]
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
fn safe_path(path: &str) -> bool {
    if path.len() > 160 || path.contains("..") {
        return false;
    }
    let parts: Vec<_> = path.split('/').collect();
    (1..=5).contains(&parts.len())
        && parts.iter().all(|part| {
            !part.is_empty()
                && !part.starts_with('.')
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
        })
}
fn protected_policy(profile: &dyn GeneratorProfile) -> Result<SourcePolicy, String> {
    let mut policy = profile.source_policy();
    let scaffold = profile.scaffold();
    if scaffold.contains_key(&policy.acceptance)
        || scaffold.iter().any(|(path, content)| {
            !safe_path(path) || content.trim().is_empty() || content.contains('\0')
        })
        || scaffold.values().map(String::len).sum::<usize>() > MAX_SOURCE_BYTES
    {
        return Err("generation_profile".into());
    }
    policy.reserved.extend(scaffold.into_keys());
    Ok(policy)
}
fn files(
    values: Vec<SourceFile>,
    allow_tests: bool,
    policy: &SourcePolicy,
) -> Result<Files, String> {
    if values.is_empty() || values.len() > 128 {
        return Err("generation_files".into());
    }
    let mut files = Files::new();
    let mut bytes = 0;
    for file in values {
        bytes += file.content.len();
        let permitted = if file.path == policy.acceptance {
            allow_tests
        } else {
            !policy.reserved.contains(&file.path)
                && policy.writable.iter().any(|(directory, extension)| {
                    file.path
                        .strip_prefix(directory)
                        .is_some_and(|rest| rest.starts_with('/'))
                        && file.path.ends_with(extension)
                })
        };
        if !safe_path(&file.path)
            || !permitted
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
    validate_test_plan_for(value, allowed, &RustHarm)
}
pub fn validate_test_plan_for(
    value: Value,
    allowed: &BTreeSet<String>,
    profile: &dyn GeneratorProfile,
) -> Result<TestPlan, String> {
    let policy = protected_policy(profile)?;
    let plan: PlanResponse = serde_json::from_value(value).map_err(|_| "generation_output")?;
    if !complete(&plan.summary)
        || plan.cases.is_empty()
        || plan.cases.len() > 128
        || allowed.is_empty()
    {
        return Err("generation_cases".into());
    }
    let files = files(plan.files, true, &policy)?;
    if policy.required.iter().any(|path| !files.contains_key(path))
        || !files.contains_key(&policy.acceptance)
    {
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
    validate_implementation_for(value, tests, &RustHarm)
}
pub fn validate_implementation_for(
    value: Value,
    tests: &TestPlan,
    profile: &dyn GeneratorProfile,
) -> Result<Implementation, String> {
    let policy = protected_policy(profile)?;
    if !tests.files.contains_key(&policy.acceptance) {
        return Err("generation_files".into());
    }
    let implementation: ImplementationResponse =
        serde_json::from_value(value).map_err(|_| "generation_output")?;
    if !complete(&implementation.summary) {
        return Err("generation_output".into());
    }
    let changes = files(implementation.files, false, &policy)?;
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
    verify_tests_for(phase, plan, build, listing, run, &RustHarm)
}
pub fn verify_tests_for(
    phase: Phase,
    plan: &TestPlan,
    build: &ProcessOutcome,
    listing: &ProcessOutcome,
    run: &ProcessOutcome,
    profile: &dyn GeneratorProfile,
) -> Result<TestObservation, String> {
    if !build.successful() {
        return Err("generation_compile".into());
    }
    if !listing.successful() || !run.completed() {
        return Err("generation_execution".into());
    }
    let evidence = profile.test_evidence(&listing.stdout, &run.stdout)?;
    let expected: BTreeSet<_> = plan.cases.iter().map(|case| case.name.clone()).collect();
    let inventory: BTreeSet<_> = evidence.inventory.iter().cloned().collect();
    if inventory.len() != evidence.inventory.len() || inventory != expected {
        return Err("generation_inventory".into());
    }
    let passed: BTreeSet<_> = evidence.observation.passed.iter().cloned().collect();
    let failed: BTreeSet<_> = evidence.observation.failed.iter().cloned().collect();
    if passed.len() != evidence.observation.passed.len()
        || failed.len() != evidence.observation.failed.len()
        || !passed.is_disjoint(&failed)
        || passed.union(&failed).cloned().collect::<BTreeSet<_>>() != expected
    {
        return Err("generation_results".into());
    }
    if (phase == Phase::Red
        && (run.code == Some(0)
            || run.code != Some(profile.runtime_contract().test_failure_code)
            || failed.is_empty()))
        || (phase == Phase::Green && (run.code != Some(0) || !failed.is_empty()))
    {
        return Err("generation_phase".into());
    }
    Ok(TestObservation {
        passed: passed.into_iter().collect(),
        failed: failed.into_iter().collect(),
    })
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

pub(crate) fn validate_runtime_files_for(
    values: &Files,
    profile: &dyn GeneratorProfile,
) -> Result<(), String> {
    files(
        values
            .iter()
            .map(|(path, content)| SourceFile {
                path: path.clone(),
                content: content.clone(),
            })
            .collect(),
        true,
        &protected_policy(profile)?,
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
