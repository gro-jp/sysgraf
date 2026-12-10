//! Domain-role validation beyond the structural KCL schema.
use crate::*;

pub(crate) const MODEL_RULES: &str = "Use value_object for identity-free domain values, external_system for outside dependencies, and event_handler for event subscribers/listeners. Every event_handler must have at least one incoming model link from a node of kind event. The link is the subscription; reuse it in scenarios and do not duplicate subscriptions in properties. Ordinary services may remain service nodes. Do not claim delivery guarantees, runtime immutability or typed payload validation merely from these roles.";

pub(crate) fn validate(
    nodes: &serde_json::Map<String, Value>,
    links: &serde_json::Map<String, Value>,
) -> Result<()> {
    let subscribed: std::collections::BTreeSet<&str> = links
        .values()
        .filter(|link| {
            nodes
                .get(link["from"].as_str().unwrap_or(""))
                .is_some_and(|node| node["kind"] == "event")
        })
        .filter_map(|link| link["to"].as_str())
        .collect();
    for (id, node) in nodes {
        if node["kind"] == "event_handler" && !subscribed.contains(id.as_str()) {
            return Err(fail("invalid_event_handler", id));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn model() -> Value {
        json!({"contexts":{"orders":{"en":"Orders"},"delivery":{"en":"Delivery"}},"nodes":{
            "placed":{"kind":"event","context":"orders","intent":""},
            "paid":{"kind":"event","context":"orders","intent":""},
            "dispatch":{"kind":"command","context":"delivery","intent":""},
            "handler":{"kind":"event_handler","context":"delivery","intent":""},
            "address":{"kind":"value_object","context":"delivery","intent":""},
            "carrier":{"kind":"external_system","context":"delivery","intent":""}
        },"links":{}})
    }
    #[test]
    fn scoped_handler_edits_retrieve_event_source_without_granting_edit_permission() {
        let model = model::evaluate(&BTreeMap::from([(
            "workspace.k".into(),
            include_str!("../docs/examples/shipping-events.k").into(),
        )]))
        .unwrap();
        let mut files = BTreeMap::new();
        for (id, node) in model["nodes"].as_object().unwrap() {
            files.insert(
                format!("{id}.k"),
                format!("model: Project {}", json!({"nodes":{(id):node}})),
            );
        }
        files.insert("project.k".into(), format!("model: Project {}", json!({"version":1,"name":model["name"],"description":model["description"],"contexts":model["contexts"]})));
        files.insert(
            "links.k".into(),
            format!("model: Project {}", json!({"links":model["links"]})),
        );
        let index = scope::index(&files).unwrap();
        let plan = scope::plan(
            &files,
            &model,
            &index,
            scope::Request {
                kind: "node".into(),
                id: "handler".into(),
            },
        )
        .unwrap();
        assert!(plan.editable.contains(&"handler.k".into()));
        assert!(plan.read_only.contains(&"requested.k".into()));
        assert!(plan.neighboring_nodes.contains(&"requested".into()));
        assert!(!plan.editable.contains(&"requested.k".into()));
    }
    #[test]
    fn handler_specification_batches_include_subscription_evidence() {
        use specifications::{Reference, ReferenceKind};
        let mut model = model::evaluate(&BTreeMap::from([(
            "workspace.k".into(),
            include_str!("../docs/examples/shipping-events.k").into(),
        )]))
        .unwrap();
        model["scenarios"] = json!({});
        // Force separate batches without making the subscription itself large.
        model["links"]["a"]["label"]["en"] = json!("Context ".repeat(500));
        let files = BTreeMap::from([("workspace.k".into(), model::source(&model))]);
        let captured = specifications::capture("demo", files, model, vec![]).unwrap();
        let batches = specifications::batches::plan(&captured, 7000).unwrap();
        assert!(batches.len() > 1);
        let handler = Reference {
            kind: ReferenceKind::Node,
            id: "handler".into(),
        };
        let batch = batches
            .iter()
            .find(|batch| batch.required.contains(&handler))
            .unwrap();
        for reference in [
            Reference {
                kind: ReferenceKind::Link,
                id: "subscription".into(),
            },
            Reference {
                kind: ReferenceKind::Node,
                id: "requested".into(),
            },
        ] {
            assert!(
                batch.allowed().contains(&reference),
                "Missing subscription evidence: {reference:?}"
            );
        }
    }
    #[test]
    fn event_handlers_require_an_incoming_domain_event() {
        let mut m = model();
        assert_eq!(validate_model(&m).unwrap_err().1, "invalid_event_handler");
        m["links"]["wrong"] = json!({"from":"dispatch","to":"handler"});
        assert_eq!(validate_model(&m).unwrap_err().1, "invalid_event_handler");
        m["links"]["reversed"] = json!({"from":"handler","to":"placed"});
        assert_eq!(validate_model(&m).unwrap_err().1, "invalid_event_handler");
        m["links"]["self"] = json!({"from":"handler","to":"handler"});
        assert_eq!(validate_model(&m).unwrap_err().1, "invalid_event_handler");
    }
    #[test]
    fn event_handlers_allow_multiple_cross_context_subscriptions_and_outputs() {
        let mut m = model();
        m["links"] = json!({"a":{"from":"placed","to":"handler"},"b":{"from":"paid","to":"handler"},"c":{"from":"handler","to":"dispatch"}});
        validate_model(&m).unwrap();
        m["nodes"]["second"] = json!({"kind":"event_handler","context":"delivery","intent":""});
        assert_eq!(validate_model(&m).unwrap_err().1, "invalid_event_handler");
        m["links"]["d"] = json!({"from":"paid","to":"second"});
        validate_model(&m).unwrap();
        m["nodes"].as_object_mut().unwrap().remove("paid");
        assert_eq!(validate_model(&m).unwrap_err().1, "dangling_link");
    }
    #[test]
    fn ordinary_services_and_existing_disconnected_concepts_remain_valid() {
        let mut m = model();
        m["nodes"]["handler"]["kind"] = json!("service");
        validate_model(&m).unwrap();
    }
}
