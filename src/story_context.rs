//! Read context for story interviews; catalog-first and explicit expansion.
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Manifest {
    pub contexts: Vec<String>,
    #[serde(default)]
    pub editable: Vec<String>,
    pub read_only: Vec<String>,
    pub omitted: Vec<String>,
    pub fallback: bool,
    pub source_bytes: usize,
    pub catalog_bytes: usize,
}
#[derive(Serialize)]
pub(crate) struct Bundle {
    pub manifest: Manifest,
    pub files: BTreeMap<String, String>,
    pub reference_catalog: Value,
}

pub(crate) fn build(
    files: &BTreeMap<String, String>,
    model: &Value,
    index: Option<&crate::scope::Index>,
    contexts: &[String],
) -> Result<Bundle, String> {
    let contexts: BTreeSet<_> = contexts.iter().cloned().collect();
    let mut included = BTreeSet::from(["schema.k".to_owned()]);
    let mut fallback = false;
    let mut editable = BTreeSet::new();
    for id in &contexts {
        let plan = crate::scope::plan(
            files,
            model,
            index.ok_or("scope_index")?,
            crate::scope::Request {
                kind: "context".into(),
                id: id.clone(),
            },
        )?;
        editable.extend(plan.editable.iter().cloned());
        included.extend(plan.editable);
        included.extend(plan.read_only);
        fallback |= plan.fallback;
    }
    let nodes = model["nodes"].as_object().ok_or("invalid_model")?.iter()
        .map(|(id, node)| (id.clone(), json!({"name":node["name"],"kind":node["kind"],"context":node["context"],"intent":node["intent"]})))
        .collect::<BTreeMap<_,_>>();
    let scenarios = model["scenarios"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(id, scenario)| {
            (
                id.clone(),
                json!({"name":scenario["name"],"intent":scenario["intent"]}),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let reference_catalog = json!({"name":model["name"],"contexts":model["contexts"],"nodes":nodes,"scenarios":scenarios,"behaviors":crate::behaviors::catalog(model)});
    let selected = included
        .iter()
        .map(|name| {
            files
                .get(name)
                .map(|source| (name.clone(), source.clone()))
                .ok_or_else(|| format!("Missing context module: {name}"))
        })
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    let manifest = Manifest {
        contexts: contexts.into_iter().collect(),
        editable: editable.iter().cloned().collect(),
        read_only: included.difference(&editable).cloned().collect(),
        omitted: files
            .keys()
            .filter(|name| !included.contains(*name))
            .cloned()
            .collect(),
        fallback,
        source_bytes: selected.values().map(String::len).sum(),
        catalog_bytes: serde_json::to_vec(&reference_catalog)
            .map_err(|error| error.to_string())?
            .len(),
    };
    Ok(Bundle {
        manifest,
        files: selected,
        reference_catalog,
    })
}

/// Check the compiled result as source unions can alter declarations in other files.
pub(crate) fn check_proposal(
    before: &Value,
    after: &Value,
    contexts: &[String],
) -> Result<(), String> {
    let old = before.as_object().ok_or("invalid_model")?;
    let new = after.as_object().ok_or("invalid_model")?;
    let readable = |context: &str| {
        before["contexts"].get(context).is_none() || contexts.iter().any(|id| id == context)
    };
    let node_readable = |id: &str| {
        before["nodes"]
            .get(id)
            .is_none_or(|node| node["context"].as_str().is_some_and(&readable))
    };
    for field in old.keys().chain(new.keys()).collect::<BTreeSet<_>>() {
        if !["nodes", "links", "contexts", "scenarios", "behaviors"].contains(&field.as_str()) {
            if old.get(field) != new.get(field) {
                return Err(format!("scope_escape: {field}"));
            }
            continue;
        }
        let empty = serde_json::Map::new();
        let left = before[field].as_object().unwrap_or(&empty);
        let right = after[field].as_object().unwrap_or(&empty);
        for id in left.keys().chain(right.keys()).collect::<BTreeSet<_>>() {
            if left.get(id) == right.get(id) {
                continue;
            }
            let allowed = match field.as_str() {
                "contexts" => readable(id),
                "nodes" => [left.get(id), right.get(id)]
                    .into_iter()
                    .flatten()
                    .all(|node| {
                        node["context"].as_str().is_some_and(&readable)
                            && node["intent"]
                                .as_str()
                                .is_none_or(|id| id.is_empty() || node_readable(id))
                    }),
                "links" => [left.get(id), right.get(id)]
                    .into_iter()
                    .flatten()
                    .all(|link| {
                        ["from", "to"]
                            .iter()
                            .all(|key| link[key].as_str().is_some_and(&node_readable))
                    }),
                "behaviors" => [left.get(id), right.get(id)]
                    .into_iter()
                    .flatten()
                    .all(|case| {
                        case["context"].as_str().is_some_and(&readable)
                            && case["intent"].as_str().is_some_and(&node_readable)
                            && case["nodes"].as_array().is_some_and(|nodes| {
                                nodes
                                    .iter()
                                    .all(|id| id.as_str().is_some_and(&node_readable))
                            })
                    }),
                "scenarios" => {
                    [left.get(id), right.get(id)]
                        .into_iter()
                        .flatten()
                        .all(|scenario| {
                            scenario["intent"].as_str().is_some_and(&node_readable)
                                && scenario["steps"].as_object().is_some_and(|steps| {
                                    steps.values().all(|step| {
                                        step["node"].as_str().is_some_and(&node_readable)
                                    })
                                })
                        })
                }
                _ => unreachable!(),
            };
            if !allowed {
                return Err(format!("context_required: {field}/{id}"));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::BTreeMap;

    fn model() -> serde_json::Value {
        json!({"name":{"en":"Example"},"description":{"en":"Example project"},"contexts":{"sales":{"en":"Sales"},"stock":{"en":"Stock"}},"nodes":{"buy":{"kind":"intent","context":"sales","intent":"","name":{"en":"Buy"}},"order":{"kind":"command","context":"sales","intent":"buy","name":{"en":"Order"},"description":{"en":"FULL_DETAILS_NOT_IN_CATALOG"}},"inventory":{"kind":"service","context":"stock","intent":"","name":{"en":"Inventory"}}},"links":{"reserve":{"from":"order","to":"inventory"}},"scenarios":{}})
    }
    fn files() -> BTreeMap<String, String> {
        BTreeMap::from([
            ("schema.k".into(),include_str!("../models/schema.k").into()),
            ("workspace.k".into(),"model: Project {name: {en: \"Example\"}, contexts: {sales: {en: \"Sales\"}, stock: {en: \"Stock\"}}}".into()),
            ("sales.k".into(),"model: Project {nodes: {buy: {kind: \"intent\"}, order: {kind: \"command\"}}, links: {reserve: {from: \"order\", to: \"inventory\"}}}".into()),
            ("stock.k".into(),"model: Project {nodes: {inventory: {kind: \"service\"}}}".into()),
            ("other.k".into(),"model: Project {description: {en: \"UNRELATED_SOURCE\"}}".into()),
        ])
    }
    #[test]
    fn proposals_require_read_context_and_preserve_unrelated_concepts() {
        let before = model();
        let mut after = before.clone();
        after["nodes"]["new"] = json!({"kind":"command","context":"sales","intent":"buy"});
        assert!(check_proposal(&before, &after, &[]).is_err());
        assert!(check_proposal(&before, &after, &["sales".into()]).is_ok());
        after["nodes"]["inventory"]["name"] = json!({"en":"Changed"});
        assert!(check_proposal(&before, &after, &["sales".into()]).is_err());
        after = before.clone();
        after["contexts"]["new"] = json!({"en":"New"});
        after["nodes"]["new"] = json!({"kind":"intent","context":"new","intent":""});
        assert!(check_proposal(&before, &after, &[]).is_ok());
        after["nodes"]["new"]["intent"] = json!("buy");
        assert!(check_proposal(&before, &after, &[]).is_err());
        after["nodes"]["new"]["intent"] = json!("");
        after["links"]["new"] = json!({"from":"new","to":"inventory"});
        assert!(check_proposal(&before, &after, &[]).is_err());
        assert!(check_proposal(&before, &after, &["stock".into()]).is_ok());
        after["name"] = json!({"en":"Silent rename"});
        assert!(check_proposal(&before, &after, &["stock".into()]).is_err());
    }
    #[test]
    fn catalog_starts_large_project_interviews_without_sending_unrelated_source() {
        let mut files = files();
        files.insert(
            "large.k".into(),
            format!("# {}", "unrelated ".repeat(250000)),
        );
        let before = files.clone();
        let bundle = build(&files, &model(), None, &[]).unwrap();
        assert_eq!(bundle.files.keys().collect::<Vec<_>>(), vec!["schema.k"]);
        let encoded = serde_json::to_string(&bundle).unwrap();
        assert!(encoded.len() < 20000);
        assert!(!encoded.contains("FULL_DETAILS_NOT_IN_CATALOG"));
        assert!(!encoded.contains("UNRELATED_SOURCE"));
        assert_eq!(
            bundle.reference_catalog["nodes"]["order"]["context"],
            "sales"
        );
        assert!(bundle.manifest.omitted.contains(&"large.k".into()));
        assert_eq!(files, before);
    }
    #[test]
    fn explicit_context_expansion_includes_source_dependencies_and_tracks_omissions() {
        let files = files();
        let index = crate::scope::index(&files).unwrap();
        let bundle = build(
            &files,
            &model(),
            Some(&index),
            &["sales".into(), "sales".into()],
        )
        .unwrap();
        assert_eq!(bundle.manifest.contexts, vec!["sales"]);
        assert!(bundle.files.contains_key("sales.k"));
        assert!(bundle.files.contains_key("stock.k"));
        let manifest = serde_json::to_value(&bundle.manifest).unwrap();
        assert!(
            manifest["editable"]
                .as_array()
                .unwrap()
                .contains(&json!("sales.k"))
        );
        assert!(!bundle.manifest.read_only.contains(&"sales.k".into()));
        assert!(bundle.manifest.read_only.contains(&"stock.k".into()));
        assert!(!bundle.manifest.fallback);
        assert!(build(&files, &model(), Some(&index), &["missing".into()]).is_err());
        assert!(build(&files, &model(), None, &["sales".into()]).is_err());
    }
    #[test]
    fn dynamic_context_fallback_is_explicit_and_never_silently_truncates_source() {
        let mut files = files();
        files.insert(
            "dynamic.k".into(),
            "dynamic = {}\nmodel: Project {nodes: dynamic}".into(),
        );
        let index = crate::scope::index(&files).unwrap();
        let bundle = build(&files, &model(), Some(&index), &["sales".into()]).unwrap();
        assert!(bundle.manifest.fallback);
        assert_eq!(bundle.files, files);
        assert!(bundle.manifest.omitted.is_empty());
    }
}
