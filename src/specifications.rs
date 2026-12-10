//! Structured, traceable specification drafts generated from a captured project revision.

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
    ] {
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
