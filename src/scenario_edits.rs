//! Source-preserving scenario structure changes with an exact model-effect guard.
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub files: BTreeMap<String, String>,
    pub change: Change,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Change {
    StepCreate {
        scenario: String,
        id: String,
        step: Value,
    },
    StepRemove {
        scenario: String,
        id: String,
    },
    TransitionCreate {
        scenario: String,
        id: String,
        transition: Value,
    },
    TransitionRemove {
        scenario: String,
        id: String,
    },
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CandidateRequest {
    pub files: BTreeMap<String, String>,
    pub change: Change,
    pub incident: Vec<String>,
}

pub fn expected(mut expected: Value, change: &Change) -> Result<(Value, Vec<String>), String> {
    let mut incident_ids = Vec::new();
    let (scenario, id, collection, value) = match change.clone() {
        Change::StepCreate {
            scenario,
            id,
            mut step,
        } => {
            step.as_object_mut()
                .ok_or("invalid_scenario")?
                .entry("description")
                .or_insert_with(|| json!({"en":"","ja":""}));
            (scenario, id, "steps", Some(step))
        }
        Change::StepRemove { scenario, id } => (scenario, id, "steps", None),
        Change::TransitionCreate {
            scenario,
            id,
            transition,
        } => (scenario, id, "transitions", Some(transition)),
        Change::TransitionRemove { scenario, id } => (scenario, id, "transitions", None),
    };
    if [&scenario, &id]
        .iter()
        .any(|id| id.is_empty() || id.len() > 120)
    {
        return Err("scenario_action_id".into());
    }
    let target = expected
        .get_mut("scenarios")
        .and_then(|scenarios| scenarios.get_mut(&scenario))
        .ok_or("scenario_missing")?;
    let entries = target[collection]
        .as_object_mut()
        .ok_or("invalid_scenario")?;
    if let Some(value) = value {
        if entries.contains_key(&id) {
            return Err("scenario_item_exists".into());
        }
        entries.insert(id, value);
    } else {
        if entries.remove(&id).is_none() {
            return Err("scenario_item_missing".into());
        }
        if collection == "steps" {
            let transitions = target["transitions"]
                .as_object_mut()
                .ok_or("invalid_scenario")?;
            let incident: Vec<_> = transitions
                .iter()
                .filter(|(_, edge)| edge["from"] == id || edge["to"] == id)
                .map(|(id, _)| id.clone())
                .collect();
            for edge in incident {
                incident_ids.push(edge.clone());
                transitions.remove(&edge);
            }
        }
    }
    Ok((expected, incident_ids))
}

/// Compile only the candidate; callers compare its entire model with the plan.
pub fn candidate(request: CandidateRequest) -> Result<Value, String> {
    let mut files = request.files;
    let (scenario, id, collection, value) = match request.change {
        Change::StepCreate {
            scenario,
            id,
            mut step,
        } => {
            step.as_object_mut()
                .ok_or("invalid_scenario")?
                .entry("description")
                .or_insert_with(|| json!({"en":"","ja":""}));
            (scenario, id, "steps", Some(step))
        }
        Change::StepRemove { scenario, id } => (scenario, id, "steps", None),
        Change::TransitionCreate {
            scenario,
            id,
            transition,
        } => (scenario, id, "transitions", Some(transition)),
        Change::TransitionRemove { scenario, id } => (scenario, id, "transitions", None),
    };
    let path = ["scenarios", scenario.as_str(), collection, id.as_str()];
    if let Some(value) = value {
        files = crate::source_edits::set(&files, &path, &value)?;
    } else {
        files = crate::source_edits::remove(&files, &path)?;
        if collection == "steps" {
            for edge in request.incident {
                files = crate::source_edits::remove(
                    &files,
                    &["scenarios", &scenario, "transitions", &edge],
                )?;
            }
        }
    }
    let model = crate::model::evaluate(&files)?;
    crate::validate_model(&model).map_err(|error| error.1.to_string())?;
    Ok(json!({"files":files,"model":model}))
}

pub fn apply(request: Request) -> Result<Value, String> {
    let original = crate::model::evaluate(&request.files)?;
    crate::validate_model(&original).map_err(|error| error.1.to_string())?;
    let (expected, incident) = expected(original, &request.change)?;
    let result = candidate(CandidateRequest {
        files: request.files,
        change: request.change,
        incident,
    })?;
    if result["model"] != expected {
        return Err("scenario_effect".into());
    }
    Ok(result)
}
