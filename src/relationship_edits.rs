//! Structural relationship commands, validated against their complete expected effect.
use serde::{Deserialize, Serialize};
use serde_json::Value;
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
    Create {
        id: String,
        file: String,
        link: Value,
    },
    Remove {
        id: String,
    },
}

/// Derive the exact permitted effect from a validated baseline.
pub fn expected(mut model: Value, change: &Change) -> Result<Value, String> {
    let links = model["links"].as_object_mut().ok_or("invalid_model")?;
    match change {
        Change::Create { id, file, link } => {
            if id.is_empty() || id.len() > 120 {
                return Err("relationship_id".into());
            }
            if !crate::valid_file(file) {
                return Err("filename".into());
            }
            if links.contains_key(id) {
                return Err("relationship_exists".into());
            }
            links.insert(id.clone(), link.clone());
        }
        Change::Remove { id } => {
            if links.remove(id).is_none() {
                return Err("relationship_missing".into());
            }
        }
    }
    Ok(model)
}

/// Compile a source candidate. The caller must enforce the expected-effect guard.
pub fn candidate(request: Request) -> Result<Value, String> {
    let mut files = request.files;
    match request.change {
        Change::Create { id, file, link } => {
            if !crate::valid_file(&file) {
                return Err("filename".into());
            }
            let source = files
                .get(&file)
                .cloned()
                .unwrap_or_else(|| "model: Project {links: {}}\n".into());
            let target = BTreeMap::from([(file.clone(), source)]);
            let changed = crate::source_edits::set_collection_entry(&target, "links", &id, &link)?;
            files.insert(file.clone(), changed[&file].clone());
        }
        Change::Remove { id } => {
            files = crate::source_edits::remove(&files, &["links", &id])?;
        }
    }
    let model = crate::model::evaluate(&files)?;
    crate::validate_model(&model).map_err(|error| error.1.to_string())?;
    Ok(serde_json::json!({"files":files,"model":model}))
}

pub fn apply(request: Request) -> Result<Value, String> {
    let original = crate::model::evaluate(&request.files)?;
    crate::validate_model(&original).map_err(|error| error.1.to_string())?;
    let expected = expected(original, &request.change)?;
    let result = candidate(request)?;
    if result["model"] != expected {
        return Err("relationship_effect".into());
    }
    Ok(result)
}
