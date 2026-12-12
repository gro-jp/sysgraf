//! Add a concept and its incident relationships without changing other declarations.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Create {
    pub id: String,
    pub file: String,
    pub node: Value,
    #[serde(default)]
    pub links: BTreeMap<String, Value>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub files: BTreeMap<String, String>,
    pub create: Create,
}
fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 120
}
pub fn expected(mut model: Value, create: &Create) -> Result<Value, String> {
    if !valid_id(&create.id) {
        return Err("concept_id".into());
    }
    if !crate::valid_file(&create.file) {
        return Err("filename".into());
    }
    let nodes = model["nodes"].as_object_mut().ok_or("invalid_model")?;
    if nodes.contains_key(&create.id) {
        return Err("concept_exists".into());
    }
    // KCL materializes the app-owned example default for each sketch element.
    // Normalize only that declared default; never derive permitted effects from output.
    let mut node = create.node.clone();
    if let Some(elements) = node
        .get_mut("sketch")
        .and_then(|sketch| sketch.get_mut("elements"))
        .and_then(Value::as_array_mut)
    {
        for element in elements {
            if let Some(fields) = element.as_object_mut() {
                fields
                    .entry("value")
                    .or_insert_with(|| serde_json::json!({"en":"","ja":""}));
            }
        }
    }
    nodes.insert(create.id.clone(), node);
    let links = model["links"].as_object_mut().ok_or("invalid_model")?;
    for (id, link) in &create.links {
        if !valid_id(id) {
            return Err("relationship_id".into());
        }
        if links.contains_key(id) {
            return Err("relationship_exists".into());
        }
        if link["from"].as_str() != Some(&create.id) && link["to"].as_str() != Some(&create.id) {
            return Err("concept_relationship".into());
        }
        links.insert(id.clone(), link.clone());
    }
    Ok(model)
}
pub fn candidate(request: Request) -> Result<Value, String> {
    let Create {
        id,
        file,
        node,
        links,
    } = request.create;
    if !crate::valid_file(&file) {
        return Err("filename".into());
    }
    let mut files = request.files;
    let source = files
        .get(&file)
        .cloned()
        .unwrap_or_else(|| "model: Project {nodes: {}, links: {}}\n".into());
    let mut target = BTreeMap::from([(file.clone(), source)]);
    target = crate::source_edits::set_collection_entry(&target, "nodes", &id, &node)?;
    for (id, link) in links {
        target = crate::source_edits::set_collection_entry(&target, "links", &id, &link)?;
    }
    files.insert(file.clone(), target[&file].clone());
    let model = crate::model::evaluate(&files)?;
    crate::validate_model(&model).map_err(|error| error.1.to_string())?;
    Ok(serde_json::json!({"files":files,"model":model}))
}
