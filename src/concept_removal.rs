//! Remove an unreferenced concept without rewriting neighboring authored source.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub files: BTreeMap<String, String>,
    pub id: String,
}

/// Stable model paths to references that would survive removal of this concept.
/// Text and arbitrary properties are user content, not semantic references.
pub fn references(model: &Value, id: &str) -> Vec<Vec<String>> {
    let mut paths = Vec::new();
    let records = |section: &str| model[section].as_object().into_iter().flatten();
    for (key, node) in records("nodes") {
        if key != id && node["intent"].as_str() == Some(id) {
            paths.push(vec!["nodes".into(), key.clone(), "intent".into()]);
        }
    }
    for (key, link) in records("links") {
        for endpoint in ["from", "to"] {
            if link[endpoint].as_str() == Some(id) {
                paths.push(vec!["links".into(), key.clone(), endpoint.into()]);
            }
        }
    }
    for (key, scenario) in records("scenarios") {
        if scenario["intent"].as_str() == Some(id) {
            paths.push(vec!["scenarios".into(), key.clone(), "intent".into()]);
        }
        for (step, value) in scenario["steps"].as_object().into_iter().flatten() {
            if value["node"].as_str() == Some(id) {
                paths.push(vec![
                    "scenarios".into(),
                    key.clone(),
                    "steps".into(),
                    step.clone(),
                    "node".into(),
                ]);
            }
        }
    }
    for (key, behavior) in records("behaviors") {
        if behavior["intent"].as_str() == Some(id) {
            paths.push(vec!["behaviors".into(), key.clone(), "intent".into()]);
        }
        for (index, node) in behavior["nodes"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
        {
            if node.as_str() == Some(id) {
                paths.push(vec![
                    "behaviors".into(),
                    key.clone(),
                    "nodes".into(),
                    index.to_string(),
                ]);
            }
        }
    }
    paths.sort();
    paths
}

/// A valid JSON prefix for bounded error diagnostics. Use the paginated read
/// endpoint to inspect the complete reference set at the same revision.
pub fn reference_diagnostic(paths: &[Vec<String>]) -> String {
    let mut result = String::from("[");
    for path in paths {
        let entry = serde_json::to_string(path).expect("string paths serialize");
        let comma = usize::from(result.len() > 1);
        if result.len() + comma + entry.len() + 1 > 16 * 1024 {
            break;
        }
        if comma != 0 {
            result.push(',');
        }
        result.push_str(&entry);
    }
    result.push(']');
    result
}

pub fn expected(mut model: Value, id: &str) -> Result<Value, String> {
    if model["nodes"].get(id).is_none() {
        return Err("concept_missing".into());
    }
    if !references(&model, id).is_empty() {
        return Err("concept_referenced".into());
    }
    model["nodes"]
        .as_object_mut()
        .ok_or("invalid_model")?
        .remove(id);
    Ok(model)
}

/// The server checks the full expected effect against its validated baseline.
pub fn candidate(request: Request) -> Result<Value, String> {
    let files = crate::source_edits::remove(&request.files, &["nodes", &request.id])?;
    let model = crate::model::evaluate(&files)?;
    crate::validate_model(&model).map_err(|error| error.1.to_string())?;
    Ok(serde_json::json!({"files":files,"model":model}))
}

pub fn apply(request: Request) -> Result<Value, String> {
    let original = crate::model::evaluate(&request.files)?;
    crate::validate_model(&original).map_err(|error| error.1.to_string())?;
    let permitted = expected(original, &request.id)?;
    let result = candidate(request)?;
    if result["model"] != permitted {
        return Err("concept_effect".into());
    }
    Ok(result)
}
