//! Authored-source ownership and explicit context selection for modeling proposals.
use kcl_ast::ast::{Expr, SchemaExpr, Stmt};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

type Files = BTreeMap<String, String>;
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Module {
    pub nodes: BTreeSet<String>,
    pub links: BTreeSet<String>,
    pub contexts: BTreeSet<String>,
    pub scenarios: BTreeSet<String>,
    #[serde(default)]
    pub behaviors: BTreeSet<String>,
    pub project: bool,
    pub opaque: bool,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Index {
    pub modules: BTreeMap<String, Module>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Request {
    pub kind: String,
    pub id: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Plan {
    pub target: Request,
    pub editable: Vec<String>,
    pub read_only: Vec<String>,
    pub omitted: Vec<String>,
    pub focus_nodes: Vec<String>,
    pub focus_scenarios: Vec<String>,
    #[serde(default)]
    pub focus_behaviors: Vec<String>,
    pub scenario_intents: BTreeSet<String>,
    pub neighboring_nodes: Vec<String>,
    pub fallback: bool,
    pub source_bytes: usize,
    pub context_ids: BTreeSet<String>,
    pub project_fields: bool,
}
fn key(expression: &Expr) -> Option<String> {
    match expression {
        Expr::StringLit(text) => Some(text.value.clone()),
        Expr::Identifier(identifier) if identifier.names.len() == 1 => Some(identifier.get_name()),
        _ => None,
    }
}
fn literal(expression: &Expr) -> bool {
    match expression {
        Expr::StringLit(_) | Expr::NumberLit(_) | Expr::NameConstantLit(_) => true,
        Expr::List(list) => list.elts.iter().all(|item| literal(&item.node)),
        Expr::Schema(schema) => {
            matches!(
                schema.name.node.get_name().as_str(),
                "Text"
                    | "DomainNode"
                    | "DomainLink"
                    | "Scenario"
                    | "ScenarioStep"
                    | "BehaviorCase"
                    | "UISketch"
                    | "SketchElement"
            ) && schema.args.is_empty()
                && schema.kwargs.is_empty()
                && literal(&schema.config.node)
        }
        Expr::Config(config) => config.items.iter().all(|item| {
            item.node
                .key
                .as_ref()
                .is_some_and(|name| key(&name.node).is_some())
                && literal(&item.node.value.node)
        }),
        _ => false,
    }
}
fn record(schema: &SchemaExpr, module: &mut Module) {
    if schema.name.node.get_name() != "Project"
        || !schema.args.is_empty()
        || !schema.kwargs.is_empty()
    {
        module.opaque = true;
        return;
    }
    let Expr::Config(config) = &schema.config.node else {
        module.opaque = true;
        return;
    };
    if !literal(&schema.config.node) {
        module.opaque = true;
    }
    for entry in &config.items {
        let Some(name) = entry.node.key.as_ref().and_then(|value| key(&value.node)) else {
            module.opaque = true;
            continue;
        };
        let destination = match name.as_str() {
            "nodes" => &mut module.nodes,
            "links" => &mut module.links,
            "contexts" => &mut module.contexts,
            "scenarios" => &mut module.scenarios,
            "behaviors" => &mut module.behaviors,
            "version" | "name" | "description" => {
                module.project = true;
                continue;
            }
            _ => {
                module.opaque = true;
                continue;
            }
        };
        if let Expr::Config(entries) = &entry.node.value.node {
            for item in &entries.items {
                if let Some(id) = item.node.key.as_ref().and_then(|value| key(&value.node)) {
                    destination.insert(id);
                } else {
                    module.opaque = true;
                }
            }
        } else {
            module.opaque = true;
        }
    }
}
pub fn index(files: &Files) -> Result<Index, String> {
    let _guard = crate::model::EVALUATOR
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut index = Index::default();
    for (name, source) in files {
        if name != "schema.k" && !crate::valid_file(name) {
            return Err(format!("Invalid module filename: {name}"));
        }
        let mut module = Module::default();
        if name != "schema.k" {
            let parsed = kcl_parser::parse_file_force_errors(name, Some(source.clone()))
                .map_err(|error| error.to_string())?;
            for statement in &parsed.body {
                match &statement.node {
                    Stmt::Unification(union) if union.target.node.get_name() == "model" => {
                        record(&union.value.node, &mut module)
                    }
                    Stmt::Assign(assign)
                        if assign.targets.len() == 1
                            && assign.targets[0].node.name.node == "model"
                            && assign.targets[0].node.paths.is_empty() =>
                    {
                        if let Expr::Schema(schema) = &assign.value.node {
                            record(schema, &mut module);
                        } else {
                            module.opaque = true;
                        }
                    }
                    _ => module.opaque = true,
                }
            }
        }
        index.modules.insert(name.clone(), module);
    }
    Ok(index)
}

pub fn plan(files: &Files, model: &Value, index: &Index, target: Request) -> Result<Plan, String> {
    let nodes = model["nodes"].as_object().ok_or("invalid_model")?;
    let links = model["links"].as_object().ok_or("invalid_model")?;
    let mut focus = BTreeSet::new();
    match target.kind.as_str() {
        "project" if target.id.is_empty() => focus.extend(nodes.keys().cloned()),
        "context" if model["contexts"].get(&target.id).is_some() => {
            focus.extend(
                nodes
                    .iter()
                    .filter(|(_, node)| node["context"] == target.id)
                    .map(|(id, _)| id.clone()),
            );
        }
        "intent"
            if nodes
                .get(&target.id)
                .is_some_and(|node| node["kind"] == "intent") =>
        {
            focus.extend(
                nodes
                    .iter()
                    .filter(|(id, node)| **id == target.id || node["intent"] == target.id)
                    .map(|(id, _)| id.clone()),
            );
        }
        "node" if nodes.contains_key(&target.id) => {
            focus.insert(target.id.clone());
        }
        "module" if crate::valid_file(&target.id) && files.contains_key(&target.id) => {
            focus.extend(
                index
                    .modules
                    .get(&target.id)
                    .ok_or("scope_index")?
                    .nodes
                    .iter()
                    .filter(|id| nodes.contains_key(*id))
                    .cloned(),
            );
        }
        _ => return Err("scope_target".into()),
    }
    let empty_behaviors = serde_json::Map::new();
    let behaviors = model["behaviors"].as_object().unwrap_or(&empty_behaviors);
    let focused_behaviors: BTreeSet<String> = behaviors
        .iter()
        .filter(|(id, case)| match target.kind.as_str() {
            "project" => true,
            "context" => case["context"] == target.id,
            "intent" => case["intent"] == target.id,
            "module" => index.modules[&target.id].behaviors.contains(*id),
            "node" => {
                case["intent"] == target.id
                    || case["nodes"]
                        .as_array()
                        .is_some_and(|nodes| nodes.iter().any(|id| id == &target.id))
            }
            _ => false,
        })
        .map(|(id, _)| id.clone())
        .collect();
    let behavior_scenarios: BTreeSet<String> = focused_behaviors
        .iter()
        .flat_map(|id| {
            behaviors[id]["scenarios"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
        })
        .collect();
    let empty_scenarios = serde_json::Map::new();
    let scenarios = model["scenarios"].as_object().unwrap_or(&empty_scenarios);
    let focused_scenarios: BTreeSet<String> = scenarios
        .iter()
        .filter(|(id, scenario)| {
            let intent = scenario["intent"].as_str().unwrap_or("");
            match target.kind.as_str() {
                "project" => true,
                "intent" => intent == target.id,
                "context" => nodes
                    .get(intent)
                    .is_some_and(|node| node["context"] == target.id),
                "module" => index.modules[&target.id].scenarios.contains(*id),
                _ => false,
            }
        })
        .map(|(id, _)| id.clone())
        .collect();
    let mut scenario_intents: BTreeSet<String> = focused_scenarios
        .iter()
        .filter_map(|id| scenarios[id]["intent"].as_str().map(str::to_owned))
        .collect();
    scenario_intents.extend(
        focus
            .iter()
            .filter(|id| nodes[*id]["kind"] == "intent")
            .cloned(),
    );
    let mut related_scenarios: BTreeSet<String> = scenarios
        .iter()
        .filter(|(_, scenario)| {
            scenario["steps"].as_object().is_some_and(|steps| {
                steps
                    .values()
                    .any(|step| step["node"].as_str().is_some_and(|id| focus.contains(id)))
            })
        })
        .map(|(id, _)| id.clone())
        .collect();
    related_scenarios.extend(behavior_scenarios.iter().cloned());
    let mut neighbors = BTreeSet::new();
    for id in &focused_behaviors {
        let case = &behaviors[id];
        neighbors.extend(
            case["nodes"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .chain(case["intent"].as_str())
                .filter(|id| !focus.contains(*id))
                .map(str::to_owned),
        );
    }
    for id in focused_scenarios.iter().chain(behavior_scenarios.iter()) {
        let scenario = &scenarios[id];
        if let Some(intent) = scenario["intent"]
            .as_str()
            .filter(|id| !focus.contains(*id))
        {
            neighbors.insert(intent.to_owned());
        }
        if let Some(steps) = scenario["steps"].as_object() {
            neighbors.extend(
                steps
                    .values()
                    .filter_map(|step| step["node"].as_str())
                    .filter(|id| !focus.contains(*id))
                    .map(str::to_owned),
            );
        }
    }
    let mut related_links = BTreeSet::new();
    for (id, link) in links {
        let from = link["from"].as_str().ok_or("invalid_model")?;
        let to = link["to"].as_str().ok_or("invalid_model")?;
        if focus.contains(from) || focus.contains(to) {
            related_links.insert(id.clone());
            for endpoint in [from, to] {
                if !focus.contains(endpoint) {
                    neighbors.insert(endpoint.to_string());
                }
            }
        }
    }
    for id in &focus {
        if let Some(intent) = nodes[id]["intent"]
            .as_str()
            .filter(|id| !id.is_empty() && !focus.contains(*id))
        {
            neighbors.insert(intent.to_string());
        }
    }
    let contexts: BTreeSet<_> = focus
        .iter()
        .chain(neighbors.iter())
        .filter_map(|id| nodes.get(id).and_then(|node| node["context"].as_str()))
        .collect();
    let fallback = index.modules.values().any(|module| module.opaque);
    let mut editable = Vec::new();
    let mut read_only = Vec::new();
    let mut omitted = Vec::new();
    for name in files.keys() {
        let module = index.modules.get(name).ok_or("scope_index")?;
        let owned = match target.kind.as_str() {
            "project" => crate::valid_file(name),
            "module" => *name == target.id,
            "context" => {
                module.contexts.contains(&target.id)
                    || !module.nodes.is_disjoint(&focus)
                    || !module.links.is_disjoint(&related_links)
                    || !module.scenarios.is_disjoint(&focused_scenarios)
                    || !module.behaviors.is_disjoint(&focused_behaviors)
            }
            _ => {
                !module.nodes.is_disjoint(&focus)
                    || !module.links.is_disjoint(&related_links)
                    || !module.scenarios.is_disjoint(&focused_scenarios)
                    || !module.behaviors.is_disjoint(&focused_behaviors)
            }
        };
        if owned {
            editable.push(name.clone());
        } else if name == "schema.k"
            || fallback
            || module.project
            || !module.scenarios.is_disjoint(&related_scenarios)
            || !module.nodes.is_disjoint(&neighbors)
            || module
                .contexts
                .iter()
                .any(|id| contexts.contains(id.as_str()))
        {
            read_only.push(name.clone());
        } else {
            omitted.push(name.clone());
        }
    }
    if target.kind != "project"
        && focus.iter().any(|id| {
            !index
                .modules
                .values()
                .any(|module| module.nodes.contains(id))
        })
    {
        return Err("scope_unresolved".into());
    }
    if target.kind != "project"
        && focused_scenarios.iter().any(|id| {
            !index
                .modules
                .values()
                .any(|module| module.scenarios.contains(id))
        })
    {
        return Err("scope_unresolved".into());
    }
    if target.kind != "project"
        && focused_behaviors.iter().any(|id| {
            !index
                .modules
                .values()
                .any(|module| module.behaviors.contains(id))
        })
    {
        return Err("scope_unresolved".into());
    }
    let source_bytes = editable
        .iter()
        .chain(read_only.iter())
        .map(|name| files[name].len())
        .sum();
    let mut context_ids: BTreeSet<String> = focus
        .iter()
        .filter_map(|id| nodes[id]["context"].as_str().map(str::to_owned))
        .collect();
    context_ids.extend(scenario_intents.iter().filter_map(|id| {
        nodes
            .get(id)
            .and_then(|node| node["context"].as_str())
            .map(str::to_owned)
    }));
    if target.kind == "context" {
        context_ids.insert(target.id.clone());
    }
    let project_fields =
        target.kind == "project" || (target.kind == "module" && index.modules[&target.id].project);
    if target.kind == "module" {
        context_ids.extend(index.modules[&target.id].contexts.iter().cloned());
    }
    Ok(Plan {
        context_ids,
        focus_scenarios: focused_scenarios.into_iter().collect(),
        focus_behaviors: focused_behaviors.into_iter().collect(),
        scenario_intents,
        project_fields,
        target,
        editable,
        read_only,
        omitted,
        focus_nodes: focus.into_iter().collect(),
        neighboring_nodes: neighbors.into_iter().collect(),
        fallback,
        source_bytes,
    })
}

/// Enforce source permissions and semantic focus after full candidate validation.
pub fn check_proposal(
    files: &Files,
    before: &Value,
    after: &Value,
    plan: &Plan,
    changes: &BTreeMap<String, Option<String>>,
) -> Result<(), String> {
    if changes.is_empty() {
        return Err("empty_changes".into());
    }
    for (file, source) in changes {
        if !crate::valid_file(file)
            || (files.contains_key(file) && !plan.editable.contains(file))
            || (source.is_none() && !files.contains_key(file))
        {
            return Err(format!("scope_escape: {file}"));
        }
    }
    if plan.target.kind == "project" {
        return Ok(());
    }
    let focus: BTreeSet<_> = plan.focus_nodes.iter().map(String::as_str).collect();
    let old_nodes = before["nodes"].as_object().ok_or("invalid_model")?;
    let new_nodes = after["nodes"].as_object().ok_or("invalid_model")?;
    let mut affected = focus.clone();
    for id in old_nodes
        .keys()
        .chain(new_nodes.keys())
        .collect::<BTreeSet<_>>()
    {
        let old = old_nodes.get(id);
        let new = new_nodes.get(id);
        if old == new {
            continue;
        }
        if old.is_some() && !focus.contains(id.as_str()) {
            return Err(format!("scope_escape: nodes/{id}"));
        }
        if let Some(node) = new {
            let context = node["context"].as_str().ok_or("invalid_model")?;
            let new_context = plan.project_fields && before["contexts"].get(context).is_none();
            if (!plan.context_ids.contains(context) && !new_context)
                || (plan.target.kind == "intent"
                    && node["intent"] != plan.target.id
                    && !(id == &plan.target.id && node["kind"] == "intent"))
            {
                return Err(format!("scope_escape: nodes/{id}"));
            }
            affected.insert(id.as_str());
        }
    }
    let old_links = before["links"].as_object().ok_or("invalid_model")?;
    let new_links = after["links"].as_object().ok_or("invalid_model")?;
    for id in old_links
        .keys()
        .chain(new_links.keys())
        .collect::<BTreeSet<_>>()
    {
        let old = old_links.get(id);
        let new = new_links.get(id);
        if old == new {
            continue;
        }
        for link in [old, new].into_iter().flatten() {
            if !["from", "to"]
                .iter()
                .any(|key| link[*key].as_str().is_some_and(|id| affected.contains(id)))
            {
                return Err(format!("scope_escape: links/{id}"));
            }
        }
    }
    let old_contexts = before["contexts"].as_object().ok_or("invalid_model")?;
    let new_contexts = after["contexts"].as_object().ok_or("invalid_model")?;
    for id in old_contexts
        .keys()
        .chain(new_contexts.keys())
        .collect::<BTreeSet<_>>()
    {
        let allowed = (plan.target.kind == "context" && *id == plan.target.id)
            || (plan.target.kind == "module"
                && (plan.context_ids.contains(id) || plan.project_fields));
        if old_contexts.get(id) != new_contexts.get(id) && !allowed {
            return Err(format!("scope_escape: contexts/{id}"));
        }
    }
    let empty_scenarios = serde_json::Map::new();
    let old_scenarios = before["scenarios"].as_object().unwrap_or(&empty_scenarios);
    let new_scenarios = after["scenarios"].as_object().unwrap_or(&empty_scenarios);
    for id in old_scenarios
        .keys()
        .chain(new_scenarios.keys())
        .collect::<BTreeSet<_>>()
    {
        if old_scenarios.get(id) == new_scenarios.get(id) {
            continue;
        }
        if old_scenarios.contains_key(id) && !plan.focus_scenarios.contains(id) {
            return Err(format!("scope_escape: scenarios/{id}"));
        }
        if let Some(scenario) = new_scenarios.get(id) {
            let intent = scenario["intent"].as_str().ok_or("invalid_model")?;
            if !plan.scenario_intents.contains(intent)
                && !(affected.contains(intent)
                    && new_nodes
                        .get(intent)
                        .is_some_and(|node| node["kind"] == "intent"))
            {
                return Err(format!("scope_escape: scenarios/{id}/intent"));
            }
        }
    }
    let empty_behaviors = serde_json::Map::new();
    let old_behaviors = before["behaviors"].as_object().unwrap_or(&empty_behaviors);
    let new_behaviors = after["behaviors"].as_object().unwrap_or(&empty_behaviors);
    for id in old_behaviors
        .keys()
        .chain(new_behaviors.keys())
        .collect::<BTreeSet<_>>()
    {
        let old = old_behaviors.get(id);
        let new = new_behaviors.get(id);
        if old == new {
            continue;
        }
        if old.is_some() && !plan.focus_behaviors.contains(id) {
            return Err(format!("scope_escape: behaviors/{id}"));
        }
        if let Some(case) = new {
            let context = case["context"].as_str().ok_or("invalid_model")?;
            let intent = case["intent"].as_str().ok_or("invalid_model")?;
            let references_focus = case["nodes"].as_array().is_some_and(|nodes| {
                nodes
                    .iter()
                    .any(|id| id.as_str().is_some_and(|id| affected.contains(id)))
            });
            let ownership_preserved = old.is_none_or(|old| {
                old["context"] == case["context"] && old["intent"] == case["intent"]
            });
            let target_allowed = match plan.target.kind.as_str() {
                "intent" => intent == plan.target.id,
                "node" => references_focus || intent == plan.target.id,
                "module" => {
                    plan.focus_behaviors.contains(id)
                        || plan
                            .focus_behaviors
                            .iter()
                            .any(|id| old_behaviors[id]["intent"] == intent)
                        || plan.scenario_intents.contains(intent)
                        || references_focus
                }
                "context" => context == plan.target.id,
                _ => false,
            };
            let case_context = plan.context_ids.contains(context)
                || plan
                    .focus_behaviors
                    .iter()
                    .any(|id| old_behaviors[id]["context"] == context);
            if !case_context || !ownership_preserved || !target_allowed {
                return Err(format!("scope_escape: behaviors/{id}"));
            }
        }
    }
    let old = before.as_object().ok_or("invalid_model")?;
    let new = after.as_object().ok_or("invalid_model")?;
    for field in old.keys().chain(new.keys()).collect::<BTreeSet<_>>() {
        if !["nodes", "links", "contexts", "scenarios", "behaviors"].contains(&field.as_str())
            && old.get(field) != new.get(field)
            && !plan.project_fields
        {
            return Err(format!("scope_escape: {field}"));
        }
    }
    Ok(())
}
