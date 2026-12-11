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
#[derive(Deserialize, Serialize)]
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

pub fn apply(request: Request) -> Result<Value, String> {
    let mut files = request.files;
    let mut expected = crate::model::evaluate(&files)?;
    crate::validate_model(&expected).map_err(|error| error.1.to_string())?;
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
    let path = ["scenarios", scenario.as_str(), collection, id.as_str()];
    if let Some(value) = value {
        if entries.contains_key(&id) {
            return Err("scenario_item_exists".into());
        }
        files = crate::source_edits::set(&files, &path, &value)?;
        entries.insert(id, value);
    } else {
        if entries.remove(&id).is_none() {
            return Err("scenario_item_missing".into());
        }
        files = crate::source_edits::remove(&files, &path)?;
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
                files = crate::source_edits::remove(
                    &files,
                    &["scenarios", &scenario, "transitions", &edge],
                )?;
                transitions.remove(&edge);
            }
        }
    }
    let model = crate::model::evaluate(&files)?;
    crate::validate_model(&model).map_err(|error| error.1.to_string())?;
    if model != expected {
        return Err("scenario_effect".into());
    }
    Ok(json!({"files":files,"model":model}))
}
