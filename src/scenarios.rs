//! Explicit scenario occurrences reference shared domain concepts.
use super::*;
pub(super) fn validate(model: &Value) -> Result<()> {
    if let Some(nodes) = model["nodes"].as_object() {
        for (id, node) in nodes {
            validate_sketch(node.get("sketch"), node, id)?;
        }
    }
    let Some(value) = model.get("scenarios") else {
        return Ok(());
    };
    let invalid = |detail: String| fail("invalid_scenario", detail);
    let scenarios = value
        .as_object()
        .ok_or_else(|| invalid("scenarios".into()))?;
    let nodes = model["nodes"]
        .as_object()
        .ok_or_else(|| invalid("nodes".into()))?;
    let valid_id = |id: &str| !id.is_empty() && id.len() <= 120;
    for (id, scenario) in scenarios {
        let intent = scenario["intent"].as_str().unwrap_or("");
        if !valid_id(id)
            || nodes
                .get(intent)
                .is_none_or(|node| node["kind"] != "intent")
        {
            return Err(invalid(format!("{id}: intent")));
        }
        let steps = scenario["steps"]
            .as_object()
            .ok_or_else(|| invalid(format!("{id}: steps")))?;
        for (step, occurrence) in steps {
            if !valid_id(step)
                || !nodes.contains_key(occurrence["node"].as_str().unwrap_or(""))
                || occurrence["order"]
                    .as_u64()
                    .is_none_or(|order| !(1..=100000).contains(&order))
            {
                return Err(invalid(format!("{id}/{step}: node or order")));
            }
        }
        for (step, occurrence) in steps {
            validate_sketch(
                occurrence.get("sketch"),
                &nodes[occurrence["node"].as_str().unwrap()],
                &format!("{id}/{step}"),
            )?;
        }
        let links = scenario["transitions"]
            .as_object()
            .ok_or_else(|| invalid(format!("{id}: transitions")))?;
        for (link, edge) in links {
            if !valid_id(link)
                || ["from", "to"]
                    .iter()
                    .any(|key| !steps.contains_key(edge[*key].as_str().unwrap_or("")))
            {
                return Err(invalid(format!("{id}/{link}: transition")));
            }
        }
    }
    Ok(())
}

fn validate_sketch(sketch: Option<&Value>, node: &Value, id: &str) -> Result<()> {
    let Some(sketch) = sketch else {
        return Ok(());
    };
    let invalid = || fail("invalid_sketch", id);
    if node["kind"] != "view" {
        return Err(invalid());
    }
    let elements = sketch["elements"].as_array().ok_or_else(invalid)?;
    if elements.len() > 32 {
        return Err(invalid());
    }
    let mut ids = std::collections::BTreeSet::new();
    for element in elements {
        let key = element["id"].as_str().unwrap_or("");
        if key.is_empty() || key.len() > 120 || !ids.insert(key) {
            return Err(invalid());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::*;

    fn base() -> Value {
        model::evaluate(&BTreeMap::from([
            (
                "workspace.k".into(),
                include_str!("../models/workspace.k").into(),
            ),
            (
                "identity.k".into(),
                include_str!("../models/identity.k").into(),
            ),
            (
                "scheduling.k".into(),
                include_str!("../models/scheduling.k").into(),
            ),
        ]))
        .unwrap()
    }
    fn scenario() -> Value {
        json!({"name":{"en":"Sign in twice","ja":"2回ログイン"},"description":{"en":"One screen, two occurrences","ja":"同じ画面を2回表示"},"intent":"sign_in","steps":{
            "before":{"node":"portal","order":1,"description":{"en":"Before sign in","ja":"ログイン前"}},
            "submit":{"node":"authenticate","order":2,"description":{"en":"Submit","ja":"送信"}},
            "after":{"node":"portal","order":4,"description":{"en":"After sign in","ja":"ログイン後"}}
        },"transitions":{"send":{"from":"before","to":"submit","label":{"en":"Sends","ja":"送信"}},"display":{"from":"submit","to":"after","label":{"en":"Displays","ja":"表示"}}}})
    }
    #[test]
    fn sketches_belong_to_views_and_have_unique_element_ids() {
        let sketch = json!({"title":{"en":"Sign in"},"elements":[{"id":"name","kind":"field","label":{"en":"Name"},"value":{"en":"Ada"}}]});
        let mut value = base();
        value["nodes"]["portal"]["sketch"] = sketch.clone();
        value["scenarios"] = json!({"login":scenario()});
        value["scenarios"]["login"]["steps"]["after"]["sketch"] = sketch.clone();
        validate_model(&value).unwrap();
        let mut bad = value.clone();
        bad["nodes"]["authenticate"]["sketch"] = sketch.clone();
        assert!(
            validate_model(&bad).is_err(),
            "command accepted a UI sketch"
        );
        let mut bad = value.clone();
        bad["scenarios"]["login"]["steps"]["submit"]["sketch"] = sketch.clone();
        assert!(
            validate_model(&bad).is_err(),
            "command occurrence accepted a UI sketch"
        );
        for path in [
            "/nodes/portal/sketch/elements",
            "/scenarios/login/steps/after/sketch/elements",
        ] {
            let mut bad = value.clone();
            let elements = bad.pointer_mut(path).unwrap().as_array_mut().unwrap();
            elements.push(elements[0].clone());
            assert!(
                validate_model(&bad).is_err(),
                "duplicate element IDs accepted at {path}"
            );
        }
    }

    #[test]
    fn authored_scenarios_repeat_concepts_without_copying_them_and_legacy_models_still_compile() {
        let mut value = base();
        let mut legacy = value.clone();
        legacy.as_object_mut().unwrap().remove("scenarios");
        let legacy = model::evaluate(&BTreeMap::from([(
            "legacy.k".into(),
            model::source(&legacy),
        )]))
        .unwrap();
        assert_eq!(legacy["scenarios"], json!({}));
        let count = value["nodes"].as_object().unwrap().len();
        value["scenarios"] = json!({"login":scenario()});
        let result =
            model::evaluate(&BTreeMap::from([("flow.k".into(), model::source(&value))])).unwrap();
        validate_model(&result).unwrap();
        assert_eq!(result["nodes"].as_object().unwrap().len(), count);
        assert_eq!(
            result["scenarios"]["login"]["steps"]["before"]["node"],
            result["scenarios"]["login"]["steps"]["after"]["node"]
        );
    }
    #[test]
    fn scenario_references_and_identifiers_are_validated() {
        let mut value = base();
        value["scenarios"] = json!({"login":scenario()});
        for (pointer, bad) in [
            ("/scenarios/login/intent", json!("missing")),
            ("/scenarios/login/intent", json!("authenticate")),
            ("/scenarios/login/steps/before/node", json!("missing")),
            ("/scenarios/login/transitions/send/to", json!("missing")),
        ] {
            let mut invalid = value.clone();
            *invalid.pointer_mut(pointer).unwrap() = bad;
            assert!(validate_model(&invalid).is_err(), "accepted {pointer}");
        }
        let mut invalid = value.clone();
        invalid["scenarios"][""] = scenario();
        assert!(validate_model(&invalid).is_err());
        let mut invalid = value.clone();
        invalid["scenarios"]["login"]["steps"][""] =
            invalid["scenarios"]["login"]["steps"]["before"].clone();
        assert!(validate_model(&invalid).is_err());
        let mut invalid = value;
        invalid["scenarios"]["login"]["transitions"][""] =
            invalid["scenarios"]["login"]["transitions"]["send"].clone();
        assert!(validate_model(&invalid).is_err());
    }
    #[test]
    fn schema_rejects_invalid_orders_and_allows_parallel_and_return_transitions() {
        let mut value = base();
        value["scenarios"] = json!({"login":scenario()});
        value["scenarios"]["login"]["steps"]["after"]["order"] = json!(2);
        value["scenarios"]["login"]["transitions"]["return"] =
            json!({"from":"after","to":"before","label":{"en":"Retry"}});
        let evaluated =
            model::evaluate(&BTreeMap::from([("flow.k".into(), model::source(&value))])).unwrap();
        validate_model(&evaluated).unwrap();
        for order in [json!(0), json!(-1), json!(1.5), json!(100001)] {
            value["scenarios"]["login"]["steps"]["before"]["order"] = order;
            assert!(
                model::evaluate(&BTreeMap::from([("flow.k".into(), model::source(&value))]))
                    .is_err()
            );
        }
    }
    #[test]
    fn public_task_scenario_compiles_and_reuses_three_board_occurrences() {
        let result = model::evaluate(&BTreeMap::from([(
            "task.k".into(),
            include_str!("../docs/examples/task-scenario.k").into(),
        )]))
        .unwrap();
        validate_model(&result).unwrap();
        let steps = result["scenarios"]["task_lifecycle"]["steps"]
            .as_object()
            .unwrap();
        assert_eq!(steps.len(), 9);
        assert_eq!(
            steps
                .values()
                .filter(|step| step["node"] == "board")
                .count(),
            3
        );
        assert_eq!(result["nodes"].as_object().unwrap().len(), 7);
    }
    #[test]
    fn bundled_example_includes_an_authored_sign_in_scenario() {
        let value = base();
        let steps = value["scenarios"]["sign_in_journey"]["steps"]
            .as_object()
            .expect("bundled scenario");
        assert_eq!(
            steps
                .values()
                .filter(|step| step["node"] == "portal")
                .count(),
            2
        );
        validate_model(&value).unwrap();
    }
}
