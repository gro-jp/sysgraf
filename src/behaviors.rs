//! Structured behavior expectations; never evidence of executed tests.
use crate::*;

pub(crate) const MODEL_RULES: &str = "Author structured behavior expectations in model.behaviors with stable IDs, owning context/intent, existing node and optional scenario references, acceptance/unit/integration level, bilingual name/description, given conditions, one when trigger and then outcomes. Use status proposed for generated cases; accepted means a user-agreed expectation, never an executed or passing test. Derive cases from the actual interview choices, not unselected alternatives; include invalid and boundary expectations where justified, and identify unresolved behavior rather than inventing a decision. For expectations derived from recorded interview choices, set decision_ids to the supplied exact ADR IDs that justify each case. Preserve existing decision_ids. Never invent an ID, cite an unanswered question, or substitute a recommended option for the actual choice. Leave decision_ids empty for source-derived or otherwise unlinked expectations.";

pub(crate) fn catalog(model: &Value) -> Value {
    Value::Object(
        model["behaviors"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(id, case)| {
                (
                    id.clone(),
                    json!({"name":case["name"],"context":case["context"],"intent":case["intent"]}),
                )
            })
            .collect(),
    )
}

pub(crate) fn validate(model: &Value) -> Result<()> {
    let Some(value) = model.get("behaviors") else {
        return Ok(());
    };
    let invalid = |id: &str| fail("invalid_behavior", id);
    let cases = value.as_object().ok_or_else(|| invalid("behaviors"))?;
    for (id, case) in cases {
        let intent = case["intent"].as_str().unwrap_or("");
        let context = case["context"].as_str().unwrap_or("");
        if id.is_empty()
            || id.len() > 120
            || model["contexts"].get(context).is_none()
            || model["nodes"]
                .get(intent)
                .is_none_or(|n| n["kind"] != "intent" || n["context"] != context)
            || !matches!(case["status"].as_str(), Some("proposed" | "accepted"))
            || !matches!(
                case["level"].as_str(),
                Some("acceptance" | "unit" | "integration")
            )
        {
            return Err(invalid(id));
        }
        for (key, collection, min, max) in [
            ("nodes", "nodes", 1, 128),
            ("scenarios", "scenarios", 0, 32),
        ] {
            let entries = case[key].as_array().ok_or_else(|| invalid(id))?;
            let mut seen = std::collections::BTreeSet::new();
            if !(min..=max).contains(&entries.len()) {
                return Err(invalid(id));
            }
            for entry in entries {
                let reference = entry.as_str().ok_or_else(|| invalid(id))?;
                if !seen.insert(reference)
                    || model[collection].get(reference).is_none()
                    || (key == "scenarios" && model[collection][reference]["intent"] != intent)
                {
                    return Err(invalid(id));
                }
            }
        }
        if let Some(value) = case.get("decision_ids") {
            let ids = value.as_array().ok_or_else(|| invalid(id))?;
            let mut seen = std::collections::BTreeSet::new();
            if ids.len() > 32 {
                return Err(invalid(id));
            }
            for reference in ids {
                let reference = reference.as_str().ok_or_else(|| invalid(id))?;
                if decisions::reference(reference).is_none() || !seen.insert(reference) {
                    return Err(invalid(id));
                }
            }
        }
        let complete = |text: &Value| text["en"].as_str().is_some_and(|s| !s.trim().is_empty());
        for key in ["name", "when"] {
            if !complete(&case[key]) {
                return Err(invalid(id));
            }
        }
        for key in ["given", "then"] {
            let entries = case[key].as_array().ok_or_else(|| invalid(id))?;
            if !(1..=32).contains(&entries.len()) || !entries.iter().all(complete) {
                return Err(invalid(id));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn model() -> Value {
        model::evaluate(&BTreeMap::from([(
            "workspace.k".into(),
            include_str!("../docs/examples/task-scenario.k").into(),
        )]))
        .unwrap()
    }
    fn case() -> Value {
        json!({"name":{"en":"Add a task","ja":"タスクを追加"},"description":{"en":"Record the user's request","ja":"要求を記録する"},"intent":"manage_tasks","context":"tasks","nodes":["add"],"scenarios":["task_lifecycle"],"level":"acceptance","status":"proposed","given":[{"en":"The task is absent","ja":"タスクは未登録"}],"when":{"en":"The user submits a title","ja":"利用者がタイトルを送信"},"then":[{"en":"The task appears as pending","ja":"未完了のタスクが表示される"}]})
    }
    #[test]
    fn scoped_case_refinement_includes_dependencies_and_preserves_unrelated_cases() {
        let mut m = model();
        m["behaviors"] = json!({"add":case()});
        let mut unrelated = case();
        unrelated["intent"] = json!("other");
        unrelated["nodes"] = json!(["other"]);
        unrelated["scenarios"] = json!([]);
        m["behaviors"]["unrelated"] = unrelated;
        m["nodes"]["other"] = m["nodes"]["manage_tasks"].clone();
        let mut core = m.clone();
        core.as_object_mut().unwrap().remove("behaviors");
        let files = BTreeMap::from([
            ("workspace.k".into(), model::source(&core)),
            (
                "cases.k".into(),
                format!(
                    "model: Project {}",
                    model::literal(&json!({"behaviors":{"add":case()}}))
                ),
            ),
            (
                "unrelated.k".into(),
                format!(
                    "model: Project {}",
                    model::literal(&json!({"behaviors":{"unrelated":m["behaviors"]["unrelated"]}}))
                ),
            ),
        ]);
        let index = scope::index(&files).unwrap();
        let plan = scope::plan(
            &files,
            &m,
            &index,
            scope::Request {
                kind: "intent".into(),
                id: "manage_tasks".into(),
            },
        )
        .unwrap();
        assert!(plan.editable.contains(&"cases.k".into()));
        assert!(!plan.editable.contains(&"unrelated.k".into()));
        let mut changed = m.clone();
        changed["behaviors"]["add"]["when"]["en"] = json!("Submit a new title");
        let changes = BTreeMap::from([("cases.k".into(), Some("candidate source".into()))]);
        scope::check_proposal(&files, &m, &changed, &plan, &changes).unwrap();
        changed["behaviors"]["unrelated"]["when"]["en"] = json!("Escaped");
        assert!(scope::check_proposal(&files, &m, &changed, &plan, &changes).is_err());
        let only_case = scope::plan(
            &files,
            &m,
            &index,
            scope::Request {
                kind: "module".into(),
                id: "cases.k".into(),
            },
        )
        .unwrap();
        assert!(only_case.read_only.contains(&"workspace.k".into()));
        assert!(only_case.neighboring_nodes.contains(&"add".into()));
        let mut extended = m.clone();
        extended["behaviors"]["another"] = case();
        scope::check_proposal(&files, &m, &extended, &only_case, &changes).unwrap();
        extended["behaviors"]["another"]["intent"] = json!("other");
        assert!(scope::check_proposal(&files, &m, &extended, &only_case, &changes).is_err());
    }
    #[test]
    fn related_cases_do_not_grant_node_creation_in_another_context() {
        let mut m = model();
        m["contexts"]["external"] = json!({"en":"External"});
        m["nodes"]["other"] = m["nodes"]["manage_tasks"].clone();
        m["nodes"]["other"]["context"] = json!("external");
        let mut other = case();
        other["intent"] = json!("other");
        other["context"] = json!("external");
        other["scenarios"] = json!([]);
        m["behaviors"] = json!({"cross_context":other});
        validate_model(&m).unwrap();
        let files = BTreeMap::from([("workspace.k".into(), model::source(&m))]);
        let index = scope::index(&files).unwrap();
        let plan = scope::plan(
            &files,
            &m,
            &index,
            scope::Request {
                kind: "node".into(),
                id: "add".into(),
            },
        )
        .unwrap();
        let mut changed = m.clone();
        changed["nodes"]["new_external"] = m["nodes"]["other"].clone();
        let changes = BTreeMap::from([("workspace.k".into(), Some(model::source(&changed)))]);
        assert!(scope::check_proposal(&files, &m, &changed, &plan, &changes).is_err());
        let mut changed_case = m.clone();
        changed_case["behaviors"]["cross_context"]["when"]["en"] = json!("Refined trigger");
        scope::check_proposal(&files, &m, &changed_case, &plan, &changes).unwrap();
    }
    #[test]
    fn interview_catalog_exposes_case_identity_without_sending_omitted_conditions() {
        let mut m = model();
        m["behaviors"] = json!({"add":case()});
        let files = BTreeMap::from([
            ("workspace.k".into(), model::source(&m)),
            ("schema.k".into(), include_str!("../models/schema.k").into()),
        ]);
        let bundle = story_context::build(&files, &m, None, &[]).unwrap();
        assert_eq!(
            bundle.reference_catalog["behaviors"]["add"]["intent"],
            "manage_tasks"
        );
        assert!(
            bundle.reference_catalog["behaviors"]["add"]
                .get("when")
                .is_none()
        );
        assert!(!bundle.files.contains_key("workspace.k"));
    }
    #[test]
    fn story_context_allows_cases_only_after_their_context_is_retrieved() {
        let m = model();
        let mut changed = m.clone();
        changed["behaviors"] = json!({"add":case()});
        assert!(story_context::check_proposal(&m, &changed, &[]).is_err());
        story_context::check_proposal(&m, &changed, &["tasks".into()]).unwrap();
    }
    #[test]
    fn behavior_cases_validate_ownership_references_and_expectations() {
        let mut m = model();
        m["behaviors"] = json!({"add":case()});
        validate_model(&m).unwrap();
        for (path, value) in [
            ("/behaviors/add/intent", json!("add")),
            ("/behaviors/add/context", json!("missing")),
            ("/behaviors/add/nodes", json!(["missing"])),
            ("/behaviors/add/nodes", json!(["add", "add"])),
            ("/behaviors/add/scenarios", json!(["missing"])),
            ("/behaviors/add/given", json!([])),
            ("/behaviors/add/then", json!([])),
            ("/behaviors/add/when/en", json!("  ")),
            ("/behaviors/add/status", json!("passed")),
        ] {
            let mut bad = m.clone();
            *bad.pointer_mut(path).unwrap() = value;
            assert!(validate_model(&bad).is_err(), "accepted {path}");
        }
        let mut bad = m.clone();
        let c = bad["behaviors"]
            .as_object_mut()
            .unwrap()
            .remove("add")
            .unwrap();
        bad["behaviors"][""] = c;
        assert!(validate_model(&bad).is_err());
    }
    #[test]
    fn structured_cases_compile_and_enter_specification_dependency_batches() {
        let mut m = model();
        let mut large = case();
        large["scenarios"] = json!([]);
        large["given"][0]["en"] = json!("Independent condition ".repeat(800));
        m["behaviors"] = json!({"aa_large":large,"zz_add":case()});
        let files = BTreeMap::from([("workspace.k".into(), model::source(&m))]);
        let compiled = model::evaluate(&files).unwrap();
        assert_eq!(compiled["behaviors"]["zz_add"]["when"], case()["when"]);
        let captured = specifications::capture("demo", files, compiled, vec![]).unwrap();
        let batches = specifications::batches::plan(&captured, 23_000).unwrap();
        let reference = serde_json::from_value::<specifications::Reference>(
            json!({"kind":"behavior","id":"zz_add"}),
        )
        .unwrap();
        assert!(batches.len() > 1);
        assert!(captured.catalog.contains(&reference));
        let batch = batches
            .iter()
            .find(|b| b.required.contains(&reference))
            .unwrap();
        for (kind, id) in [
            ("node", "add"),
            ("node", "manage_tasks"),
            ("scenario", "task_lifecycle"),
            ("context", "tasks"),
        ] {
            assert!(
                batch
                    .allowed()
                    .contains(&serde_json::from_value(json!({"kind":kind,"id":id})).unwrap())
            );
        }
    }
    #[test]
    fn decision_links_compile_but_reject_duplicate_or_malformed_references() {
        let mut m = model();
        let id = "ADR-81fe84a7-4db1-4aa3-a5f3-83de4de874f1-0001";
        let mut linked = case();
        linked["decision_ids"] = json!([id]);
        m["behaviors"] = json!({"add":linked});
        let files = BTreeMap::from([("workspace.k".into(), model::source(&m))]);
        let compiled = model::evaluate(&files).unwrap();
        assert_eq!(compiled["behaviors"]["add"]["decision_ids"], json!([id]));
        validate_model(&compiled).unwrap();
        for ids in [
            json!([id, id]),
            json!([""]),
            json!(["ADR-../other-0001"]),
            json!(["ADR-81fe84a7-4db1-4aa3-a5f3-83de4de874f1-0000"]),
            json!(vec![id; 33]),
        ] {
            let mut bad = compiled.clone();
            bad["behaviors"]["add"]["decision_ids"] = ids;
            assert!(validate_model(&bad).is_err());
        }
    }
    #[test]
    fn behavior_batches_retain_the_exact_linked_decision_as_dependency() {
        let mut m = model();
        let id = "ADR-81fe84a7-4db1-4aa3-a5f3-83de4de874f1-0001";
        let mut linked = case();
        linked["decision_ids"] = json!([id]);
        m["behaviors"] = json!({"aa_linked":linked});
        for n in 0..40 {
            m["behaviors"][format!("zz_{n:03}")] = case();
        }
        let decision = json!({"id":id,"question":{"en":"Who adds?","ja":"誰が追加？"},"selected":{"answer":"Staff"},"alternatives":[{"id":"patient","recommended":true},{"id":"staff","recommended":false}]});
        let captured =
            specifications::capture("demo", BTreeMap::new(), m, vec![decision.clone()]).unwrap();
        let batches = specifications::batches::plan(&captured, 10_000).unwrap();
        let reference: specifications::Reference =
            serde_json::from_value(json!({"kind":"behavior","id":"aa_linked"})).unwrap();
        assert!(batches.len() > 1);
        let batch = batches
            .iter()
            .find(|batch| batch.required.contains(&reference))
            .unwrap();
        assert!(batch.records.iter().any(|record| record.reference.kind
            == specifications::ReferenceKind::Decision
            && record.value == decision));
        let mut missing = captured.clone();
        missing.decisions.clear();
        assert!(specifications::batches::plan(&missing, 10_000).is_err());
    }
}
