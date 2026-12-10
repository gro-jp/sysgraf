//! Structured, traceable specification drafts generated from a captured project revision.

pub mod batches;
pub mod document;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReferenceKind {
    Context,
    Node,
    Link,
    Scenario,
    Behavior,
    Decision,
    Module,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    pub kind: ReferenceKind,
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Text {
    pub en: String,
    pub ja: String,
}
impl Text {
    fn complete(&self) -> bool {
        [&self.en, &self.ja]
            .into_iter()
            .all(|value| !value.trim().is_empty() && value.len() <= 100_000)
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    SourceBased,
    Proposed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SectionKind {
    Requirements,
    Architecture,
    Data,
    Api,
    Ui,
    Events,
    BehaviorTests,
    OpenQuestions,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    pub id: String,
    pub kind: SectionKind,
    pub status: Status,
    pub title: Text,
    pub content: Text,
    pub sources: Vec<Reference>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub title: Text,
    pub summary: Text,
    pub sections: Vec<Section>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapturedSource {
    pub project: String,
    pub revision: String,
    pub input_hash: String,
    pub files: std::collections::BTreeMap<String, String>,
    pub model: Value,
    pub decisions: Vec<Value>,
    pub catalog: BTreeSet<Reference>,
}

/// Capture an already-validated workspace and its decisions before provider execution.
/// Sorting decision IDs keeps filesystem enumeration order out of the input fingerprint.
pub fn capture(
    project: &str,
    files: std::collections::BTreeMap<String, String>,
    model: Value,
    mut decisions: Vec<Value>,
) -> Result<CapturedSource, String> {
    use sha2::{Digest, Sha256};
    if project != "demo"
        && !uuid::Uuid::parse_str(project).is_ok_and(|id| id.to_string() == project)
    {
        return Err("spec_project".into());
    }
    let catalog = source_catalog(&model, &files, &decisions)?;
    decisions.sort_by(|left, right| left["id"].as_str().cmp(&right["id"].as_str()));
    let revision = crate::revision(&files);
    let bytes =
        serde_json::to_vec(&(project, &revision, &model, &decisions)).map_err(|_| "spec_source")?;
    let input_hash = format!("{:x}", Sha256::digest(bytes));
    Ok(CapturedSource {
        project: project.into(),
        revision,
        input_hash,
        files,
        model,
        decisions,
        catalog,
    })
}

/// Enumerate captured source IDs without creating implied contracts or test results.
pub fn source_catalog(
    model: &Value,
    files: &std::collections::BTreeMap<String, String>,
    decisions: &[Value],
) -> Result<BTreeSet<Reference>, String> {
    let mut catalog = BTreeSet::new();
    for (key, kind) in [
        ("contexts", ReferenceKind::Context),
        ("nodes", ReferenceKind::Node),
        ("links", ReferenceKind::Link),
        ("scenarios", ReferenceKind::Scenario),
        ("behaviors", ReferenceKind::Behavior),
    ] {
        if key == "behaviors" && model.get(key).is_none() {
            continue;
        }
        let entries = model[key].as_object().ok_or("spec_source")?;
        for id in entries.keys() {
            if id.is_empty() {
                return Err("spec_source".into());
            }
            catalog.insert(Reference {
                kind: kind.clone(),
                id: id.clone(),
            });
        }
    }
    for name in files.keys() {
        if name != "schema.k" && !crate::valid_file(name) {
            return Err("spec_source".into());
        }
        catalog.insert(Reference {
            kind: ReferenceKind::Module,
            id: name.clone(),
        });
    }
    for decision in decisions {
        let id = decision["id"]
            .as_str()
            .filter(|id| !id.trim().is_empty())
            .ok_or("spec_source")?;
        if !catalog.insert(Reference {
            kind: ReferenceKind::Decision,
            id: id.into(),
        }) {
            return Err("spec_source".into());
        }
    }
    Ok(catalog)
}

/// Check structure and traceability, not the truth of generated prose.
/// Project/revision metadata belongs to the application and is absent from provider output.
pub fn validate(
    value: Value,
    allowed: &BTreeSet<Reference>,
    required: &BTreeSet<Reference>,
) -> Result<Draft, String> {
    let draft: Draft = serde_json::from_value(value).map_err(|_| "spec_output")?;
    if !draft.title.complete()
        || !draft.summary.complete()
        || draft.sections.is_empty()
        || draft.sections.len() > 512
    {
        return Err("spec_output".into());
    }
    if !required.is_subset(allowed) {
        return Err("spec_reference".into());
    }
    let mut ids = BTreeSet::new();
    let mut covered = BTreeSet::new();
    for section in &draft.sections {
        if section.id.is_empty()
            || section.id.len() > 120
            || !section
                .id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
            || !ids.insert(&section.id)
            || !section.title.complete()
            || !section.content.complete()
        {
            return Err("spec_output".into());
        }
        let sources: BTreeSet<_> = section.sources.iter().cloned().collect();
        if sources.len() != section.sources.len()
            || !sources.is_subset(allowed)
            || (section.status == Status::SourceBased && sources.is_empty())
        {
            return Err("spec_reference".into());
        }
        covered.extend(sources);
    }
    if !required.is_subset(&covered) {
        return Err("spec_coverage".into());
    }
    Ok(draft)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    use std::collections::BTreeSet;

    fn source(kind: &str, id: &str) -> Value {
        json!({"kind":kind,"id":id})
    }
    fn catalog() -> BTreeSet<Reference> {
        [
            source("node", "authenticate"),
            source("decision", "ADR-story-0001"),
        ]
        .into_iter()
        .map(|value| serde_json::from_value(value).unwrap())
        .collect()
    }
    fn draft() -> Value {
        json!({"title":{"en":"Sign-in specification","ja":"ログイン仕様"},
        "summary":{"en":"Reviewed model and proposed behaviors","ja":"確認済みモデルと振る舞いの提案"},
        "sections":[
            {"id":"authentication","kind":"architecture","status":"source_based","title":{"en":"Authentication","ja":"認証"},"content":{"en":"The command verifies credentials.","ja":"コマンドは認証情報を検証する。"},"sources":[source("node","authenticate"),source("decision","ADR-story-0001")]},
            {"id":"retry-test","kind":"behavior_tests","status":"proposed","title":{"en":"Retry test","ja":"再試行テスト"},"content":{"en":"Given a failed attempt, when retrying, then verify again. Not executed.","ja":"認証に失敗した場合、再試行すると再検証する。未実行。"},"sources":[]}
        ]})
    }
    #[test]
    fn captured_inputs_bind_project_revision_and_decision_content() {
        let files =
            std::collections::BTreeMap::from([("workspace.k".into(), "model: Project {}".into())]);
        let model = json!({"contexts":{},"nodes":{},"links":{},"scenarios":{}});
        let decisions = vec![
            json!({"id":"ADR-b","selected":{"answer":"Retry"}}),
            json!({"id":"ADR-a","selected":{"answer":"Keep"}}),
        ];
        let captured = capture("demo", files.clone(), model.clone(), decisions.clone()).unwrap();
        assert_eq!(captured.revision, crate::revision(&files));
        assert_eq!(captured.input_hash.len(), 64);
        let reversed = capture(
            "demo",
            files.clone(),
            model.clone(),
            decisions.iter().cloned().rev().collect(),
        )
        .unwrap();
        assert_eq!(captured.input_hash, reversed.input_hash);
        assert_eq!(captured.decisions[0]["id"], "ADR-a");
        let mut changed_decisions = decisions.clone();
        changed_decisions[0]["selected"]["answer"] = json!("Stop");
        assert_ne!(
            captured.input_hash,
            capture("demo", files.clone(), model.clone(), changed_decisions)
                .unwrap()
                .input_hash
        );
        let other = capture(
            "11111111-1111-4111-8111-111111111111",
            files.clone(),
            model.clone(),
            decisions.clone(),
        )
        .unwrap();
        assert_ne!(captured.input_hash, other.input_hash);
        assert!(
            capture(
                "../outside",
                files.clone(),
                model.clone(),
                decisions.clone()
            )
            .is_err()
        );
        let mut changed_files = files;
        changed_files
            .get_mut("workspace.k")
            .unwrap()
            .push_str("\n# change");
        let changed = capture("demo", changed_files, model, decisions).unwrap();
        assert_ne!(captured.revision, changed.revision);
        assert_ne!(captured.input_hash, changed.input_hash);
        assert_eq!(captured.files["workspace.k"], "model: Project {}");
    }
    #[test]
    fn captures_only_existing_model_decision_and_module_references() {
        let model = json!({"contexts":{"identity":{}},"nodes":{"authenticate":{}},"links":{"calls":{}},"scenarios":{"sign_in":{}}});
        let files =
            std::collections::BTreeMap::from([("identity.k".into(), "model: Project {}".into())]);
        let decisions = vec![json!({"id":"ADR-story-0001"})];
        let result = source_catalog(&model, &files, &decisions).unwrap();
        assert_eq!(result.len(), 6);
        for reference in [
            source("context", "identity"),
            source("node", "authenticate"),
            source("link", "calls"),
            source("scenario", "sign_in"),
            source("module", "identity.k"),
            source("decision", "ADR-story-0001"),
        ] {
            assert!(result.contains(&serde_json::from_value(reference).unwrap()));
        }
        assert!(source_catalog(&json!({}), &files, &decisions).is_err());
        assert!(source_catalog(&model, &files, &[json!({"id":""})]).is_err());
        assert!(
            source_catalog(
                &model,
                &files,
                &[decisions[0].clone(), decisions[0].clone()]
            )
            .is_err()
        );
    }
    #[test]
    fn validates_bilingual_sections_and_complete_traceability() {
        let references = catalog();
        let result = validate(draft(), &references, &references).unwrap();
        assert_eq!(result.sections.len(), 2);
        assert_eq!(result.sections[1].status, Status::Proposed);
    }
    #[test]
    fn rejects_invented_sources_omitted_coverage_and_unattributed_claims() {
        let references = catalog();
        let mut invalid = draft();
        invalid["sections"][0]["sources"][0] = source("node", "invented");
        assert_eq!(
            validate(invalid, &references, &references).unwrap_err(),
            "spec_reference"
        );
        let mut invalid = draft();
        invalid["sections"][0]["sources"] = json!([source("node", "authenticate")]);
        assert_eq!(
            validate(invalid, &references, &references).unwrap_err(),
            "spec_coverage"
        );
        let mut invalid = draft();
        invalid["sections"][0]["sources"] = json!([]);
        assert_eq!(
            validate(invalid, &references, &BTreeSet::new()).unwrap_err(),
            "spec_reference"
        );
    }
    #[test]
    fn rejects_ambiguous_structure_incomplete_languages_and_duplicate_sections() {
        let references = catalog();
        for modify in [
            |value: &mut Value| {
                value["sections"][0]["content"]["ja"] = json!("");
            },
            |value: &mut Value| {
                value["sections"][1]["id"] = json!("authentication");
            },
            |value: &mut Value| {
                value["sections"][0]["id"] = json!("../unsafe");
            },
            |value: &mut Value| {
                value["sections"][0]["status"] = json!("verified_test_pass");
            },
            |value: &mut Value| {
                value["sections"][0]["sources"] = json!([
                    source("node", "authenticate"),
                    source("node", "authenticate")
                ]);
            },
            |value: &mut Value| {
                value["unexpected"] = json!(true);
            },
            |value: &mut Value| {
                value["sections"] = json!([]);
            },
        ] {
            let mut invalid = draft();
            modify(&mut invalid);
            assert!(validate(invalid, &references, &references).is_err());
        }
    }
}

/// A generated draft is unreviewed. Its complete captured inputs are application-owned.
#[derive(Debug, Clone, Serialize)]
pub struct Generated {
    pub source: CapturedSource,
    pub drafts: Vec<Draft>,
}

pub fn response_schema() -> Value {
    use serde_json::json;
    let text = json!({"type":"object","additionalProperties":false,"required":["en","ja"],"properties":{"en":{"type":"string"},"ja":{"type":"string"}}});
    let reference = json!({"type":"object","additionalProperties":false,"required":["kind","id"],"properties":{"kind":{"type":"string","enum":["context","node","link","scenario","behavior","decision","module"]},"id":{"type":"string"}}});
    let section = json!({"type":"object","additionalProperties":false,"required":["id","kind","status","title","content","sources"],"properties":{
        "id":{"type":"string"},"kind":{"type":"string","enum":["requirements","architecture","data","api","ui","events","behavior_tests","open_questions"]},
        "status":{"type":"string","enum":["source_based","proposed"]},"title":text,"content":text,"sources":{"type":"array","items":reference}
    }});
    json!({"type":"object","additionalProperties":false,"required":["title","summary","sections"],"properties":{"title":text,"summary":text,"sections":{"type":"array","items":section}}})
}

/// Bind review and exports to the exact captured inputs and validated output.
pub fn artifact_hash(source: &CapturedSource, drafts: &[Draft]) -> String {
    use sha2::{Digest, Sha256};
    format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&(&source.input_hash, drafts)).unwrap())
    )
}

/// Provider calls are sequential and every batch must pass reference/coverage validation.
/// Failure returns no partial artifact; the caller decides how to persist job diagnostics.
pub async fn generate<F, Fut>(
    source: &CapturedSource,
    byte_limit: usize,
    mut provider: F,
) -> Result<Generated, String>
where
    F: FnMut(&batches::Batch, &Value) -> Fut,
    Fut: std::future::Future<Output = Result<Value, String>>,
{
    let batches = batches::plan(source, byte_limit)?;
    let schema = response_schema();
    let mut drafts = Vec::new();
    for batch in batches {
        let output = provider(&batch, &schema).await?;
        let mut draft = validate(output, &batch.allowed(), &batch.required)?;
        for (index, section) in draft.sections.iter_mut().enumerate() {
            section.id = format!("batch-{}-section-{}", batch.number, index + 1);
        }
        drafts.push(draft);
    }
    Ok(Generated {
        source: source.clone(),
        drafts,
    })
}

#[cfg(test)]
mod generation_tests {
    use super::*;
    use serde_json::json;
    use std::{cell::Cell, collections::BTreeMap};

    fn captured() -> CapturedSource {
        capture("demo", BTreeMap::from([("project.k".into(), "model: Project {}".into())]),
            json!({"name":{"en":"Project","ja":"プロジェクト"},"description":{"en":"Example","ja":"例"},"contexts":{},"nodes":{},"links":{},"scenarios":{}}),
            (0..50).map(|i| json!({"id":format!("ADR-{i}"),"selected":{"answer":"A".repeat(100)}})).collect()).unwrap()
    }
    fn reply(batch: &batches::Batch) -> Value {
        json!({"title":{"en":"Specs","ja":"仕様"},"summary":{"en":"Summary","ja":"概要"},"sections":[{"id":"decisions","kind":"requirements","status":"source_based","title":{"en":"Decisions","ja":"決定"},"content":{"en":"Recorded choices","ja":"記録した選択"},"sources":batch.required}]})
    }
    #[tokio::test]
    async fn generates_all_batches_with_application_owned_provenance_and_unique_section_ids() {
        let source = captured();
        let calls = Cell::new(0);
        let result = generate(&source, 3_000, |batch, schema| {
            assert_eq!(schema["additionalProperties"], false);
            assert!(schema["properties"]["sections"].is_object());
            calls.set(calls.get() + 1);
            std::future::ready(Ok(reply(batch)))
        })
        .await
        .unwrap();
        assert!(calls.get() > 1);
        assert_eq!(result.source.input_hash, source.input_hash);
        assert_eq!(result.source.files, source.files);
        assert_eq!(result.drafts.len(), calls.get());
        let ids: BTreeSet<_> = result
            .drafts
            .iter()
            .flat_map(|draft| draft.sections.iter().map(|section| section.id.clone()))
            .collect();
        assert_eq!(ids.len(), calls.get());
        let covered: BTreeSet<_> = result
            .drafts
            .iter()
            .flat_map(|draft| {
                draft
                    .sections
                    .iter()
                    .flat_map(|section| section.sources.clone())
            })
            .collect();
        assert_eq!(
            covered,
            source
                .catalog
                .iter()
                .filter(|reference| reference.kind != ReferenceKind::Module)
                .cloned()
                .collect()
        );
    }
    #[tokio::test]
    async fn generation_stops_on_provider_failure_or_uncovered_sources_without_partial_success() {
        let source = captured();
        let calls = Cell::new(0);
        let error = generate(&source, 3_000, |batch, _| {
            calls.set(calls.get() + 1);
            std::future::ready(if calls.get() == 2 {
                Err("codex_failed".into())
            } else {
                Ok(reply(batch))
            })
        })
        .await
        .unwrap_err();
        assert_eq!(error, "codex_failed");
        assert_eq!(calls.get(), 2);
        let error = generate(&source, 3_000, |batch, _| {
            let mut value = reply(batch);
            value["sections"][0]["sources"] = json!([]);
            std::future::ready(Ok(value))
        })
        .await
        .unwrap_err();
        assert_eq!(error, "spec_reference");
    }
}
