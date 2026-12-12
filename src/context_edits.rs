//! Add one bounded context without rewriting existing declarations.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Create {
    pub id: String,
    pub file: String,
    pub name: Value,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub files: BTreeMap<String, String>,
    pub create: Create,
}
pub fn expected(mut model: Value, create: &Create) -> Result<Value, String> {
    // The browser reserves this ID for its unfiltered context view.
    if create.id.is_empty() || create.id == "all" || create.id.len() > 120 {
        return Err("context_id".into());
    }
    if !crate::valid_file(&create.file) {
        return Err("filename".into());
    }
    let name = create.name.as_object().ok_or("context_name")?;
    if name
        .get("en")
        .and_then(Value::as_str)
        .is_none_or(|text| text.trim().is_empty())
        || name.values().any(|value| !value.is_string())
    {
        return Err("context_name".into());
    }
    let contexts = model["contexts"].as_object_mut().ok_or("invalid_model")?;
    if contexts.contains_key(&create.id) {
        return Err("context_exists".into());
    }
    contexts.insert(create.id.clone(), create.name.clone());
    Ok(model)
}
pub fn candidate(request: Request) -> Result<Value, String> {
    let Create { id, file, name } = request.create;
    if !crate::valid_file(&file) {
        return Err("filename".into());
    }
    let mut files = request.files;
    let source = files
        .get(&file)
        .cloned()
        .unwrap_or_else(|| "model: Project {contexts: {}}\n".into());
    let target = crate::source_edits::set_collection_entry(
        &BTreeMap::from([(file.clone(), source)]),
        "contexts",
        &id,
        &name,
    )?;
    files.insert(file.clone(), target[&file].clone());
    let model = crate::model::evaluate(&files)?;
    crate::validate_model(&model).map_err(|error| error.1.to_string())?;
    Ok(serde_json::json!({"files":files,"model":model}))
}
