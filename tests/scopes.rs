use serde_json::json;
use std::collections::BTreeMap;
use sysgraf::scope::{Request, index, plan};

fn files() -> BTreeMap<String, String> {
    BTreeMap::from([
        ("schema.k".into(), include_str!("../models/schema.k").into()),
        ("workspace.k".into(), "model: Project {name: {en: \"Example\"}, contexts: {sales: {en: \"Sales\"}, stock: {en: \"Stock\"}}}".into()),
        ("sales.k".into(), "# untouched authored comment\nmodel: Project {nodes: {buy: {kind: \"intent\"}, order: {kind: \"command\"}}, links: {reserve: {from: \"order\", to: \"inventory\"}}}".into()),
        ("stock.k".into(), "model: Project {nodes: {inventory: {kind: \"service\"}}}".into()),
        ("other.k".into(), "model: Project {nodes: {other: {kind: \"command\"}}}".into()),
    ])
}
fn model() -> serde_json::Value {
    json!({"contexts":{"sales":{"en":"Sales"},"stock":{"en":"Stock"}},"nodes":{
        "buy":{"kind":"intent","context":"sales","intent":"buy"},
        "order":{"kind":"command","context":"sales","intent":"buy"},
        "inventory":{"kind":"service","context":"stock","intent":""},
        "other":{"kind":"command","context":"stock","intent":""}
    },"links":{"reserve":{"from":"order","to":"inventory"}}})
}
#[test]
fn parser_indexes_literal_ids_without_treating_comments_or_descriptions_as_owners() {
    let mut files = files();
    files.insert(
        "notes.k".into(),
        "# nodes: {order: fake}\nmodel: Project {description: {en: 'nodes: {order: fake}'}}".into(),
    );
    let index = index(&files).unwrap();
    assert_eq!(
        index.modules["sales.k"]
            .nodes
            .iter()
            .cloned()
            .collect::<Vec<_>>(),
        vec!["buy", "order"]
    );
    assert!(index.modules["sales.k"].links.contains("reserve"));
    assert!(index.modules["workspace.k"].contexts.contains("sales"));
    assert!(index.modules["notes.k"].nodes.is_empty());
    assert!(index.modules.values().all(|module| !module.opaque));
}
#[test]
fn scope_includes_owned_modules_and_boundary_neighbors_but_omits_unrelated_source() {
    let files = files();
    let scope = plan(
        &files,
        &model(),
        &index(&files).unwrap(),
        Request {
            kind: "intent".into(),
            id: "buy".into(),
        },
    )
    .unwrap();
    assert_eq!(scope.editable, vec!["sales.k"]);
    assert_eq!(scope.read_only, vec!["schema.k", "stock.k", "workspace.k"]);
    assert_eq!(scope.omitted, vec!["other.k"]);
    assert_eq!(scope.focus_nodes, vec!["buy", "order"]);
    assert_eq!(scope.neighboring_nodes, vec!["inventory"]);
    assert!(!scope.fallback);
    assert_eq!(
        scope.source_bytes,
        files
            .iter()
            .filter(|(name, _)| name.as_str() != "other.k")
            .map(|(_, source)| source.len())
            .sum::<usize>()
    );
}
#[test]
fn dynamic_kcl_falls_back_explicitly_instead_of_claiming_a_complete_partial_scope() {
    let mut files = files();
    files.insert(
        "computed.k".into(),
        "items = {dynamic: {kind: \"command\"}}\nmodel: Project {nodes: items}".into(),
    );
    let index = index(&files).unwrap();
    assert!(index.modules["computed.k"].opaque);
    let scope = plan(
        &files,
        &model(),
        &index,
        Request {
            kind: "module".into(),
            id: "sales.k".into(),
        },
    )
    .unwrap();
    assert!(scope.fallback);
    assert!(scope.omitted.is_empty());
    assert!(scope.read_only.contains(&"computed.k".to_string()));
    assert_eq!(scope.editable, vec!["sales.k"]);
}
#[test]
fn scope_rejects_missing_targets_and_invalid_source_and_project_scope_is_explicit() {
    let mut files = files();
    let index = index(&files).unwrap();
    for (kind, id) in [
        ("node", "missing"),
        ("intent", "order"),
        ("context", "missing"),
        ("module", "schema.k"),
        ("unknown", ""),
    ] {
        assert!(
            plan(
                &files,
                &model(),
                &index,
                Request {
                    kind: kind.into(),
                    id: id.into()
                }
            )
            .is_err()
        );
    }
    let scope = plan(
        &files,
        &model(),
        &index,
        Request {
            kind: "project".into(),
            id: String::new(),
        },
    )
    .unwrap();
    assert_eq!(scope.editable.len(), 4);
    assert_eq!(scope.read_only, vec!["schema.k"]);
    assert!(scope.omitted.is_empty());
    files.insert("broken.k".into(), "model: {".into());
    assert!(sysgraf::scope::index(&files).is_err());
}

#[test]
fn empty_contexts_allow_new_modules_but_unknown_dynamic_ownership_requires_project_scope() {
    let mut files = files();
    let mut model = model();
    model["contexts"]["empty"] = json!({"en":"Empty"});
    let empty = plan(
        &files,
        &model,
        &index(&files).unwrap(),
        Request {
            kind: "context".into(),
            id: "empty".into(),
        },
    )
    .unwrap();
    assert!(empty.editable.is_empty());
    assert!(empty.read_only.contains(&"workspace.k".to_string()));
    files.insert(
        "dynamic.k".into(),
        "model: Project {nodes: computed_nodes}".into(),
    );
    model["nodes"]["dynamic"] = json!({"context":"sales","kind":"command","intent":""});
    assert_eq!(
        plan(
            &files,
            &model,
            &index(&files).unwrap(),
            Request {
                kind: "node".into(),
                id: "dynamic".into()
            }
        )
        .unwrap_err(),
        "scope_unresolved"
    );
}

#[test]
fn proposal_guard_allows_coordinated_focused_changes_and_rejects_scope_escapes() {
    let files = files();
    let before = model();
    let scope = plan(
        &files,
        &before,
        &index(&files).unwrap(),
        Request {
            kind: "intent".into(),
            id: "buy".into(),
        },
    )
    .unwrap();
    let changes = BTreeMap::from([
        ("sales.k".into(), Some("replacement".into())),
        ("events.k".into(), Some("new module".into())),
    ]);
    let mut after = before.clone();
    after["nodes"]["placed"] = json!({"kind":"event","context":"sales","intent":"buy"});
    after["links"]["placed_event"] = json!({"from":"order","to":"placed"});
    assert!(sysgraf::scope::check_proposal(&files, &before, &after, &scope, &changes).is_ok());
    let mut outside = after.clone();
    outside["nodes"]["inventory"]["kind"] = json!("command");
    assert!(sysgraf::scope::check_proposal(&files, &before, &outside, &scope, &changes).is_err());
    outside = after.clone();
    outside["nodes"]["placed"]["context"] = json!("stock");
    assert!(sysgraf::scope::check_proposal(&files, &before, &outside, &scope, &changes).is_err());
    outside = after.clone();
    outside["nodes"]["placed"]["intent"] = json!("other_intent");
    assert!(sysgraf::scope::check_proposal(&files, &before, &outside, &scope, &changes).is_err());
    outside = after.clone();
    outside["name"] = json!({"en":"Unrelated rename"});
    assert!(sysgraf::scope::check_proposal(&files, &before, &outside, &scope, &changes).is_err());
    outside = after.clone();
    outside["links"]["unrelated"] = json!({"from":"inventory","to":"other"});
    assert!(sysgraf::scope::check_proposal(&files, &before, &outside, &scope, &changes).is_err());
    outside = after.clone();
    outside["contexts"]["sales"] = json!({"en":"Unrelated boundary rename"});
    assert!(sysgraf::scope::check_proposal(&files, &before, &outside, &scope, &changes).is_err());
    for name in ["stock.k", "schema.k", "../escape.k"] {
        let forbidden = BTreeMap::from([(name.into(), Some("replacement".into()))]);
        assert!(
            sysgraf::scope::check_proposal(&files, &before, &before, &scope, &forbidden).is_err()
        );
    }
}

#[test]
fn context_scope_can_edit_its_boundary_without_renaming_other_boundaries() {
    let files = files();
    let before = model();
    let scope = plan(
        &files,
        &before,
        &index(&files).unwrap(),
        Request {
            kind: "context".into(),
            id: "sales".into(),
        },
    )
    .unwrap();
    assert_eq!(scope.editable, vec!["sales.k", "workspace.k"]);
    let changes = BTreeMap::from([("workspace.k".into(), Some("replacement".into()))]);
    let mut after = before.clone();
    after["contexts"]["sales"] = json!({"en":"Orders"});
    assert!(sysgraf::scope::check_proposal(&files, &before, &after, &scope, &changes).is_ok());
    after["contexts"]["stock"] = json!({"en":"Unrelated"});
    assert!(sysgraf::scope::check_proposal(&files, &before, &after, &scope, &changes).is_err());
}

#[test]
fn intent_scope_can_refine_its_own_intent_without_self_membership() {
    let files = files();
    let mut before = model();
    before["nodes"]["buy"]["intent"] = json!("");
    let scope = plan(
        &files,
        &before,
        &index(&files).unwrap(),
        Request {
            kind: "intent".into(),
            id: "buy".into(),
        },
    )
    .unwrap();
    let changes = BTreeMap::from([("sales.k".into(), Some("replacement".into()))]);
    let mut after = before.clone();
    after["nodes"]["buy"]["name"] = json!({"en":"Buy with confirmation"});
    assert!(sysgraf::scope::check_proposal(&files, &before, &after, &scope, &changes).is_ok());
    after["nodes"]["order"]["intent"] = json!("");
    assert!(sysgraf::scope::check_proposal(&files, &before, &after, &scope, &changes).is_err());
}
