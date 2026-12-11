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

pub fn apply(request: Request) -> Result<Value, String> {
    let mut files = request.files;
    let mut expected = crate::model::evaluate(&files)?;
    crate::validate_model(&expected).map_err(|error| error.1.to_string())?;
    let links = expected["links"].as_object_mut().ok_or("invalid_model")?;
    match request.change {
        Change::Create { id, file, link } => {
            if id.is_empty() || id.len() > 120 {
                return Err("relationship_id".into());
            }
            if !crate::valid_file(&file) {
                return Err("filename".into());
            }
            if links.contains_key(&id) {
                return Err("relationship_exists".into());
            }
            let source = files
                .get(&file)
                .cloned()
                .unwrap_or_else(|| "model: Project {links: {}}\n".into());
            let target = BTreeMap::from([(file.clone(), source)]);
            let changed = crate::source_edits::set(&target, &["links", &id], &link)?;
            files.insert(file.clone(), changed[&file].clone());
            links.insert(id, link);
        }
        Change::Remove { id } => {
            if links.remove(&id).is_none() {
                return Err("relationship_missing".into());
            }
            files = crate::source_edits::remove(&files, &["links", &id])?;
        }
    }
    let model = crate::model::evaluate(&files)?;
    crate::validate_model(&model).map_err(|error| error.1.to_string())?;
    if model != expected {
        return Err("relationship_effect".into());
    }
    Ok(serde_json::json!({"files":files,"model":model}))
}
