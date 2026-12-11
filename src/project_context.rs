//! Explicit source retrieval for project discussions that exceed the full-source budget.
use crate::*;

pub(crate) struct Retrieval {
    pub index: scope::Index,
    pub plan: scope::Plan,
}

impl Retrieval {
    pub fn new(index: scope::Index, full: &scope::Plan, files: &Files) -> Result<Self> {
        // Dynamic ownership cannot support an honest catalog-only editing boundary.
        if index.modules.values().any(|module| module.opaque) {
            return Err(fail(
                "context_limit",
                "Dynamic source requires complete context; narrow the requested scope.",
            ));
        }
        let mut plan = full.clone();
        plan.editable.clear();
        plan.read_only = vec!["schema.k".into()];
        plan.omitted = files
            .keys()
            .filter(|name| *name != "schema.k")
            .cloned()
            .collect();
        plan.source_bytes = files["schema.k"].len();
        Ok(Self { index, plan })
    }

    pub fn expand(&mut self, response: &Value, files: &Files) -> Result<bool> {
        let requested = response["context_files"]
            .as_array()
            .ok_or_else(|| fail("context_request", "context_files must be an array"))?;
        if requested.is_empty() {
            return Ok(false);
        }
        if response["summary"] != "" || response["changes"] != json!([]) {
            return Err(fail(
                "context_request",
                "A source read cannot contain a summary or proposed changes",
            ));
        }
        let mut names = std::collections::BTreeSet::new();
        for name in requested {
            let name = name
                .as_str()
                .ok_or_else(|| fail("context_request", "Module filename expected"))?;
            if !self.plan.omitted.iter().any(|file| file == name) || !names.insert(name.to_owned())
            {
                return Err(fail(
                    "context_request",
                    "Request distinct, previously unread project modules",
                ));
            }
        }
        self.plan.editable.extend(names.iter().cloned());
        self.plan.editable.sort();
        self.plan.omitted.retain(|file| !names.contains(file));
        self.plan.source_bytes = self
            .plan
            .editable
            .iter()
            .chain(&self.plan.read_only)
            .map(|file| files[file].len())
            .sum();
        Ok(true)
    }

    /// A new/loaded module must not override declarations owned by unread source.
    pub fn check_model(&self, before: &Value, after: &Value) -> Result<()> {
        for name in &self.plan.omitted {
            let module = &self.index.modules[name];
            for (field, ids) in [
                ("nodes", &module.nodes),
                ("links", &module.links),
                ("contexts", &module.contexts),
                ("scenarios", &module.scenarios),
                ("behaviors", &module.behaviors),
            ] {
                for id in ids {
                    if before[field][id] != after[field][id] {
                        return Err(fail(
                            "scope_escape",
                            format!("Unread declaration: {name}/{field}/{id}"),
                        ));
                    }
                }
            }
            if module.project
                && ["version", "name", "description"]
                    .iter()
                    .any(|field| before[*field] != after[*field])
            {
                return Err(fail(
                    "scope_escape",
                    format!("Unread project metadata: {name}"),
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (Files, scope::Index, scope::Plan, Value) {
        let files = Files::from([
            ("schema.k".into(), "contract".into()),
            ("owned.k".into(), "source".into()),
            ("other.k".into(), "other source".into()),
        ]);
        let index = scope::Index {
            modules: BTreeMap::from([
                ("schema.k".into(), scope::Module::default()),
                (
                    "owned.k".into(),
                    scope::Module {
                        nodes: ["a".into()].into(),
                        ..Default::default()
                    },
                ),
                (
                    "other.k".into(),
                    scope::Module {
                        nodes: ["b".into()].into(),
                        links: ["edge".into()].into(),
                        contexts: ["sales".into()].into(),
                        scenarios: ["flow".into()].into(),
                        behaviors: ["case".into()].into(),
                        project: true,
                        ..Default::default()
                    },
                ),
            ]),
        };
        let model = json!({"version":1,"name":"Example","description":"Description","nodes":{"a":{"kind":"intent"},"b":{"kind":"command"}},"links":{"edge":{}},"contexts":{"sales":{}},"scenarios":{"flow":{}},"behaviors":{"case":{}}});
        let plan: scope::Plan = serde_json::from_value(json!({"target":{"kind":"project","id":""},"editable":["owned.k","other.k"],"read_only":["schema.k"],"omitted":[],"focus_nodes":[],"focus_scenarios":[],"scenario_intents":[],"neighboring_nodes":[],"fallback":false,"source_bytes":26,"context_ids":[],"project_fields":true})).unwrap();
        (files, index, plan, model)
    }

    #[test]
    fn unread_semantics_remain_protected_after_reading_another_module() {
        let (files, index, plan, before) = fixture();
        let mut retrieval = Retrieval::new(index, &plan, &files).unwrap();
        assert!(
            retrieval
                .expand(
                    &json!({"context_files":["owned.k"],"summary":"","changes":[]}),
                    &files
                )
                .unwrap()
        );
        let mut allowed = before.clone();
        allowed["nodes"]["a"]["description"] = json!("Changed");
        assert!(retrieval.check_model(&before, &allowed).is_ok());
        for (field, id) in [
            ("nodes", "b"),
            ("links", "edge"),
            ("contexts", "sales"),
            ("scenarios", "flow"),
            ("behaviors", "case"),
        ] {
            let mut after = allowed.clone();
            after[field][id] = Value::Null;
            assert_eq!(
                retrieval.check_model(&before, &after).unwrap_err().1,
                "scope_escape"
            );
        }
        for field in ["version", "name", "description"] {
            let mut after = allowed.clone();
            after[field] = json!("Changed metadata");
            assert_eq!(
                retrieval.check_model(&before, &after).unwrap_err().1,
                "scope_escape"
            );
        }
        assert!(
            retrieval
                .expand(
                    &json!({"context_files":["other.k"],"summary":"","changes":[]}),
                    &files
                )
                .unwrap()
        );
        assert!(
            retrieval.check_model(&before, &json!({})).is_ok(),
            "Full-source project scope can intentionally change all declarations; compilation validates it separately"
        );
    }

    #[test]
    fn invalid_reads_are_atomic_and_dynamic_ownership_requires_full_source() {
        let (files, mut index, plan, _) = fixture();
        let mut retrieval = Retrieval::new(index.clone(), &plan, &files).unwrap();
        let initial = serde_json::to_value(&retrieval.plan).unwrap();
        for response in [
            json!({}),
            json!({"context_files":null}),
            json!({"context_files":["owned.k", "missing.k"],"summary":"","changes":[]}),
            json!({"context_files":["owned.k", 3],"summary":"","changes":[]}),
        ] {
            assert_eq!(
                retrieval.expand(&response, &files).unwrap_err().1,
                "context_request"
            );
            assert_eq!(serde_json::to_value(&retrieval.plan).unwrap(), initial);
        }
        index.modules.get_mut("other.k").unwrap().opaque = true;
        assert!(matches!(
            Retrieval::new(index, &plan, &files),
            Err(ApiError(_, "context_limit", _))
        ));
    }
}
