//! Targeted changes to authored KCL, preserving text outside the selected value.
use kcl_ast::ast::{Expr, NodeRef, Stmt};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum Edit {
    Set {
        path: Vec<String>,
        #[serde(deserialize_with = "required_value")]
        value: Value,
    },
    Remove {
        path: Vec<String>,
        remove: bool,
    },
}
fn required_value<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Value, D::Error> {
    serde::Deserialize::deserialize(deserializer)
}
#[derive(serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub files: BTreeMap<String, String>,
    pub edits: Vec<Edit>,
}

#[cfg(test)]
thread_local! {
    static EDIT_PARSE_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn parse_edit_module(file: &str, source: &str) -> Result<kcl_ast::ast::Module, String> {
    #[cfg(test)]
    EDIT_PARSE_CALLS.with(|calls| calls.set(calls.get() + 1));
    kcl_parser::parse_file_force_errors(file, Some(source.to_owned()))
        .map_err(|error| error.to_string())
}

/// Produce a validated candidate in the isolated worker; never write source files.
pub fn apply(request: Request) -> Result<Value, String> {
    if request.edits.is_empty() || request.edits.len() > 256 {
        return Err("edit_count".into());
    }
    let mut files = request.files;
    let mut modules = BTreeMap::new();
    for edit in request.edits {
        match edit {
            Edit::Set { path, value } => {
                let path: Vec<&str> = path.iter().map(String::as_str).collect();
                files = set_cached(&files, &path, &value, &mut modules, false)?;
            }
            Edit::Remove { path, remove: true } => {
                let path: Vec<&str> = path.iter().map(String::as_str).collect();
                if !sketch_path(&path) {
                    return Err("edit_target".into());
                }
                files = remove(&files, &path)?;
                // Deletion shifts source positions used by subsequent edits.
                modules.clear();
            }
            Edit::Remove { remove: false, .. } => return Err("edit_target".into()),
        }
    }
    // Validation builds its own AST; release edit-only trees before that work.
    drop(modules);
    let model = crate::model::evaluate(&files)?;
    crate::validate_model(&model).map_err(|error| error.1.to_string())?;
    Ok(serde_json::json!({"files":files,"model":model}))
}

fn offset(source: &str, line: u64, column: u64) -> Result<usize, String> {
    let start: usize = source
        .split_inclusive('\n')
        .take(line.checked_sub(1).ok_or("source_position")? as usize)
        .map(str::len)
        .sum();
    let rest = source.get(start..).ok_or("source_position")?;
    let row = rest.split('\n').next().ok_or("source_position")?;
    let column = column as usize;
    row.char_indices()
        .nth(column)
        .map(|(byte, _)| start + byte)
        .or_else(|| (row.chars().count() == column).then_some(start + row.len()))
        .ok_or_else(|| "source_position".into())
}
fn locate(
    source: &str,
    expression: &NodeRef<Expr>,
    path: &[&str],
    found: &mut Vec<(usize, usize)>,
    insertions: &mut Vec<(usize, String, usize)>,
    optional_text: bool,
) -> Result<(), String> {
    if path.is_empty() {
        found.push((
            offset(source, expression.line, expression.column)?,
            offset(source, expression.end_line, expression.end_column)?,
        ));
        return Ok(());
    }
    match &expression.node {
        Expr::Schema(schema) => locate(
            source,
            &schema.config,
            path,
            found,
            insertions,
            optional_text,
        )?,
        Expr::List(list)
            if list.elts.iter().all(|item| match &item.node {
                Expr::Config(_) => true,
                Expr::Schema(schema) => {
                    schema.name.node.get_name() == "SketchElement"
                        && schema.args.is_empty()
                        && schema.kwargs.is_empty()
                        && matches!(schema.config.node, Expr::Config(_))
                }
                _ => false,
            }) =>
        {
            if let Some(index) = path.first().and_then(|key| key.parse::<usize>().ok())
                && index.to_string() == path[0]
                && let Some(item) = list.elts.get(index)
            {
                locate(source, item, &path[1..], found, insertions, optional_text)?;
            }
        }
        Expr::Config(config) => {
            let mut owns_leaf = false;
            for entry in &config.items {
                let keys: Vec<String> = match entry.node.key.as_ref().map(|key| &key.node) {
                    Some(Expr::StringLit(text)) => vec![text.value.clone()],
                    Some(Expr::Identifier(id)) => {
                        id.get_name().split('.').map(str::to_owned).collect()
                    }
                    _ => continue,
                };
                if keys.len() <= path.len()
                    && keys.iter().zip(path).all(|(left, right)| left == right)
                {
                    owns_leaf = true;
                    locate(
                        source,
                        &entry.node.value,
                        &path[keys.len()..],
                        found,
                        insertions,
                        optional_text,
                    )?;
                }
            }
            if !owns_leaf
                && (path.len() == 1
                    || (optional_text
                        && path.len() == 2
                        && matches!(path[0], "description" | "value")))
            {
                let close = offset(source, expression.end_line, expression.end_column)?
                    .checked_sub(1)
                    .ok_or("source_position")?;
                if source.get(close..close + 1) != Some("}") {
                    return Err("source_position".into());
                }
                if let Some(first) = config.items.first() {
                    let key = first.node.key.as_ref().ok_or("edit_target")?;
                    let start = offset(source, key.line, key.column)?;
                    let separator = if key.line == expression.line {
                        ", ".into()
                    } else {
                        format!(",\n{}", " ".repeat(key.column as usize))
                    };
                    insertions.push((start, separator, path.len()));
                } else {
                    insertions.push((close, String::new(), path.len()));
                }
            }
        }
        _ => {}
    }
    Ok(())
}

pub(crate) fn set(
    files: &BTreeMap<String, String>,
    path: &[&str],
    value: &Value,
) -> Result<BTreeMap<String, String>, String> {
    set_cached(files, path, value, &mut BTreeMap::new(), false)
}

// Creation commands may add a missing collection to one literal model declaration.
// An existing computed collection must never be replaced by this fallback.
pub(crate) fn set_collection_entry(
    files: &BTreeMap<String, String>,
    collection: &str,
    id: &str,
    value: &Value,
) -> Result<BTreeMap<String, String>, String> {
    if !matches!(collection, "contexts" | "nodes" | "links") {
        return Err("edit_target".into());
    }
    match set(files, &[collection, id], value) {
        Err(error) if error == "edit_target" => set_cached(
            files,
            &[collection],
            &serde_json::json!({id: value}),
            &mut BTreeMap::new(),
            true,
        ),
        result => result,
    }
}

// Cache only within one edit request. Changed modules are invalidated so later
// edits resolve against their current text, including inserted UTF-8 labels.
fn set_cached(
    files: &BTreeMap<String, String>,
    path: &[&str],
    value: &Value,
    modules: &mut BTreeMap<String, kcl_ast::ast::Module>,
    insert_only: bool,
) -> Result<BTreeMap<String, String>, String> {
    if path.is_empty() {
        return Err("edit_target".into());
    }
    let _guard = crate::model::EVALUATOR
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let optional_text = matches!(
        path,
        ["scenarios", _, "steps", _, "description", "en" | "ja"]
            | ["nodes", _, "sketch", "elements", _, "value", "en" | "ja"]
            | [
                "scenarios",
                _,
                "steps",
                _,
                "sketch",
                "elements",
                _,
                "value",
                "en" | "ja"
            ]
    );
    let mut matches = Vec::new();
    let mut additions = Vec::new();
    for (file, source) in files {
        if file == "schema.k" {
            continue;
        }
        if !crate::valid_file(file) {
            return Err("filename".into());
        }
        let module = match modules.entry(file.clone()) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(parse_edit_module(file, source)?)
            }
        };
        let mut found = Vec::new();
        let mut insertions = Vec::new();
        for statement in &module.body {
            match &statement.node {
                Stmt::Unification(union) if union.target.node.get_name() == "model" => locate(
                    source,
                    &union.value.node.config,
                    path,
                    &mut found,
                    &mut insertions,
                    optional_text,
                )?,
                Stmt::Assign(assign)
                    if assign.targets.len() == 1
                        && assign.targets[0].node.name.node == "model"
                        && assign.targets[0].node.paths.is_empty() =>
                {
                    locate(
                        source,
                        &assign.value,
                        path,
                        &mut found,
                        &mut insertions,
                        optional_text,
                    )?
                }
                _ => {}
            }
        }
        matches.extend(found.into_iter().map(|range| (file, range)));
        additions.extend(insertions.into_iter().map(|position| (file, position)));
    }
    if matches.is_empty() && !additions.is_empty() {
        if additions.len() != 1 {
            return Err("edit_ambiguous".into());
        }
        let (file, (position, separator, depth)) = &additions[0];
        let file = *file;
        let mut result = files.clone();
        let key = crate::model::literal(&Value::String(path[path.len() - depth].into()));
        let nested;
        let value = if *depth == 2 {
            nested = serde_json::json!({path[path.len() - 1]: value});
            &nested
        } else {
            value
        };
        let value = crate::model::literal(value);
        result
            .get_mut(file)
            .ok_or("edit_target")?
            .insert_str(*position, &format!("{key}: {value}{separator}"));
        modules.remove(file);
        return Ok(result);
    }
    if matches.len() != 1 || insert_only {
        return Err(if matches.len() <= 1 {
            "edit_target"
        } else {
            "edit_ambiguous"
        }
        .into());
    }
    let (file, (start, end)) = matches[0];
    let mut result = files.clone();
    let source = result.get_mut(file).ok_or("edit_target")?;
    if source.get(start..end).is_none() {
        return Err("source_position".into());
    }
    source.replace_range(start..end, &crate::model::literal(value));
    modules.remove(file);
    Ok(result)
}

// Separators between parsed entries contain only whitespace, comments and a comma.
fn separator(source: &str) -> Option<usize> {
    let mut comment = false;
    for (index, character) in source.char_indices() {
        if comment {
            if character == '\n' {
                comment = false;
            }
            continue;
        }
        if character == '#' {
            comment = true;
        } else if character == ',' {
            return Some(index);
        } else if !character.is_whitespace() {
            return None;
        }
    }
    None
}

#[derive(Clone)]
struct Removal {
    start: usize,
    end: usize,
    replacement: String,
    comma: Option<usize>,
}
fn locate_removal(
    source: &str,
    expression: &NodeRef<Expr>,
    path: &[&str],
    found: &mut Vec<Removal>,
) -> Result<(), String> {
    if let Expr::Schema(schema) = &expression.node {
        return locate_removal(source, &schema.config, path, found);
    }
    let Expr::Config(config) = &expression.node else {
        return Ok(());
    };
    for (index, entry) in config.items.iter().enumerate() {
        let Some(key) = &entry.node.key else {
            continue;
        };
        let keys: Vec<String> = match &key.node {
            Expr::StringLit(text) => vec![text.value.clone()],
            Expr::Identifier(id) => id.get_name().split('.').map(str::to_owned).collect(),
            _ => continue,
        };
        if keys.len() > path.len() || !keys.iter().zip(path).all(|(left, right)| left == right) {
            continue;
        }
        if keys.len() < path.len() {
            locate_removal(source, &entry.node.value, &path[keys.len()..], found)?;
            continue;
        }
        let start = offset(source, key.line, key.column)?;
        let end = offset(
            source,
            entry.node.value.end_line,
            entry.node.value.end_column,
        )?;
        // Retain every dotted parent so removing the final entry preserves the
        // required map (including scenario steps/transitions contributed here).
        if keys.len() > 1 {
            let parent = crate::model::literal(&Value::String(keys[0].clone()));
            let mut value = serde_json::json!({});
            for key in keys[1..keys.len() - 1].iter().rev() {
                value = Value::Object(serde_json::Map::from_iter([(key.clone(), value)]));
            }
            found.push(Removal {
                start,
                end,
                replacement: format!("{parent}: {}", crate::model::literal(&value)),
                comma: None,
            });
            continue;
        }
        let next = if let Some(next) = config.items.get(index + 1) {
            let key = next.node.key.as_ref().ok_or("edit_ambiguous")?;
            offset(source, key.line, key.column)?
        } else {
            offset(source, expression.end_line, expression.end_column)?
                .checked_sub(1)
                .ok_or("source_position")?
        };
        let previous = if index > 0 {
            let previous = &config.items[index - 1].node.value;
            offset(source, previous.end_line, previous.end_column)?
        } else {
            offset(source, expression.line, expression.column)? + 1
        };
        let following = source.get(end..next).ok_or("source_position")?;
        let preceding = source.get(previous..start).ok_or("source_position")?;
        let comma = separator(following)
            .map(|index| end + index)
            .or_else(|| separator(preceding).map(|index| previous + index));
        found.push(Removal {
            start,
            end,
            replacement: String::new(),
            comma,
        });
    }
    Ok(())
}

fn sketch_path(path: &[&str]) -> bool {
    matches!(
        path,
        ["nodes", _, "sketch"] | ["scenarios", _, "steps", _, "sketch"]
    )
}

pub(crate) fn remove(
    files: &BTreeMap<String, String>,
    path: &[&str],
) -> Result<BTreeMap<String, String>, String> {
    if !matches!(
        path,
        ["nodes" | "links", _] | ["scenarios", _, "steps" | "transitions", _]
    ) && !sketch_path(path)
    {
        return Err("edit_target".into());
    }
    let _guard = crate::model::EVALUATOR
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut matches = Vec::new();
    for (file, source) in files {
        if file == "schema.k" {
            continue;
        }
        if !crate::valid_file(file) {
            return Err("filename".into());
        }
        let module = kcl_parser::parse_file_force_errors(file, Some(source.clone()))
            .map_err(|error| error.to_string())?;
        let mut found = Vec::new();
        for statement in &module.body {
            match &statement.node {
                Stmt::Unification(union) if union.target.node.get_name() == "model" => {
                    locate_removal(source, &union.value.node.config, path, &mut found)?
                }
                Stmt::Assign(assign)
                    if assign.targets.len() == 1
                        && assign.targets[0].node.name.node == "model"
                        && assign.targets[0].node.paths.is_empty() =>
                {
                    locate_removal(source, &assign.value, path, &mut found)?
                }
                _ => {}
            }
        }
        matches.extend(found.into_iter().map(|range| (file, range)));
    }
    if matches.len() != 1 {
        return Err(if matches.is_empty() {
            "edit_target"
        } else {
            "edit_ambiguous"
        }
        .into());
    }
    let (file, removal) = &matches[0];
    let mut result = files.clone();
    let source = result.get_mut(*file).ok_or("edit_target")?;
    let mut replacements = vec![(removal.start, removal.end, removal.replacement.as_str())];
    if let Some(comma) = removal.comma {
        replacements.push((comma, comma + 1, ""));
    }
    replacements.sort_by_key(|range| std::cmp::Reverse(range.0));
    for (start, end, replacement) in replacements {
        if source.get(start..end).is_none() {
            return Err("source_position".into());
        }
        source.replace_range(start..end, replacement);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::BTreeMap;
    #[test]
    fn sketch_removal_is_explicit_and_preserves_required_set_values() {
        for invalid in [
            json!({"path":["nodes","board","sketch"]}),
            json!({"path":["nodes","board","sketch"],"remove":true,"value":null}),
            json!({"path":["nodes","board","sketch"],"remove":"true"}),
        ] {
            assert!(serde_json::from_value::<Edit>(invalid).is_err());
        }
        assert!(matches!(
            serde_json::from_value::<Edit>(json!({"path":["name"],"value":null})).unwrap(),
            Edit::Set {
                value: Value::Null,
                ..
            }
        ));
        for (path, flag) in [
            (json!(["nodes", "board"]), true),
            (json!(["nodes", "board", "sketch"]), false),
        ] {
            let edit = serde_json::from_value(json!({"path":path,"remove":flag})).unwrap();
            assert_eq!(
                apply(Request {
                    files: BTreeMap::new(),
                    edits: vec![edit]
                })
                .unwrap_err(),
                "edit_target"
            );
        }
    }

    #[test]
    fn sketch_removal_preserves_neighbors_and_rejects_ambiguous_ownership() {
        let source = "# Keep\nmodel: Project {nodes: {screen: {name: {en: \"Screen\"}, sketch: {title: {en: \"Before\"}, elements: []}, properties: {note: \"Keep\"}}}}\n";
        let files = BTreeMap::from([
            ("screen.k".into(), source.into()),
            ("notes.k".into(), "# Unrelated\n".into()),
        ]);
        let path = ["nodes", "screen", "sketch"];
        let removed = remove(&files, &path).unwrap();
        assert_eq!(
            removed["screen.k"],
            source.replace("sketch: {title: {en: \"Before\"}, elements: []},", "")
        );
        assert_eq!(removed["notes.k"], files["notes.k"]);
        assert_eq!(remove(&removed, &path).unwrap_err(), "edit_target");
        let mut ambiguous = files.clone();
        ambiguous.insert("duplicate.k".into(), source.into());
        assert_eq!(remove(&ambiguous, &path).unwrap_err(), "edit_ambiguous");
    }

    fn files() -> BTreeMap<String, String> {
        BTreeMap::from([
            ("schema.k".into(),include_str!("../models/schema.k").into()),
            ("domain.k".into(),"# Keep this comment\nmodel: Project {nodes: {\"node-a\": {name: {ja: \"前\", en: \"Before\"}, properties: {note: \"keep\"}}}}\n# And this comment\n".into()),
            ("other.k".into(),"# Unrelated authored source\n".into()),
        ])
    }
    #[test]
    fn batch_reparses_only_changed_modules_and_keeps_sequential_utf8_positions() {
        let files = BTreeMap::from([
            ("base.k".into(), "# Preserve base\nmodel: Project {version: 1, name: {en: \"Original\"}, description: {en: \"Model\"}, nodes: {}, links: {}}\n".into()),
            ("contexts.k".into(), "# Preserve context\nmodel: Project {contexts: {care: {en: \"Care\"}}}\n".into()),
            ("unrelated.k".into(), "# No edit owns this module\n".into()),
        ]);
        let original: BTreeMap<String, String> = files.clone();
        let edits = serde_json::from_value(json!([
            {"path":["contexts","care","ja"],"value":"診療の流れ"},
            {"path":["name","en"],"value":"Updated project"},
            {"path":["contexts","care","en"],"value":"Care pathway"},
            {"path":["contexts","care","ja"],"value":"患者の診療経路"}
        ]))
        .unwrap();
        EDIT_PARSE_CALLS.with(|calls| calls.set(0));
        let result = apply(Request { files, edits }).unwrap();
        assert_eq!(result["model"]["name"]["en"], "Updated project");
        assert_eq!(
            result["model"]["contexts"]["care"],
            json!({"en":"Care pathway","ja":"患者の診療経路"})
        );
        assert_eq!(result["files"]["unrelated.k"], original["unrelated.k"]);
        assert_eq!(
            result["files"]["base.k"],
            original["base.k"].replace("Original", "Updated project")
        );
        assert_eq!(
            result["files"]["contexts.k"],
            original["contexts.k"].replace(
                "en: \"Care\"",
                "\"ja\": \"患者の診療経路\", en: \"Care pathway\""
            )
        );
        assert_eq!(
            EDIT_PARSE_CALLS.with(|calls| calls.get()),
            6,
            "Three initial modules plus the previously changed module before each later edit"
        );
    }

    #[test]
    fn a_full_bilingual_sketch_can_be_edited_in_one_validated_batch() {
        let mut model = crate::model::evaluate(&BTreeMap::from([(
            "example.k".into(),
            include_str!("../docs/examples/task-scenario.k").into(),
        )]))
        .unwrap();
        model["nodes"]["board"]["sketch"]["elements"] = Value::Array((0..32).map(|i| json!({"id":format!("field_{i}"),"kind":"field","label":{"en":"Old","ja":"旧"},"value":{"en":"Old","ja":"旧"}})).collect());
        let files = BTreeMap::from([("screen.k".into(), crate::model::source(&model))]);
        let mut edits = Vec::new();
        for index in 0..32 {
            for key in ["label", "value"] {
                for lang in ["en", "ja"] {
                    edits.push(Edit::Set {
                        path: vec![
                            "nodes".into(),
                            "board".into(),
                            "sketch".into(),
                            "elements".into(),
                            index.to_string(),
                            key.into(),
                            lang.into(),
                        ],
                        value: json!(format!("{lang}-{key}-{index}")),
                    });
                }
            }
        }
        let result = apply(Request {
            files: files.clone(),
            edits,
        })
        .unwrap();
        for (index, element) in result["model"]["nodes"]["board"]["sketch"]["elements"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
        {
            for key in ["label", "value"] {
                for lang in ["en", "ja"] {
                    assert_eq!(element[key][lang], format!("{lang}-{key}-{index}"));
                }
            }
        }
        for count in [0, 257] {
            let edits = (0..count)
                .map(|_| Edit::Set {
                    path: vec!["name".into(), "en".into()],
                    value: json!("No"),
                })
                .collect();
            assert_eq!(
                apply(Request {
                    files: files.clone(),
                    edits
                })
                .unwrap_err(),
                "edit_count"
            );
        }
    }

    #[test]
    fn sketch_element_edits_preserve_surrounding_source_and_literal_list_positions() {
        let source = "# keep\nmodel: Project {nodes: {screen: {sketch: {title: {en: \"Screen\"}, elements: [\n {id: \"first\", kind: \"text\", label: {en: \"Before\"}}, # first\n {id: \"second\", kind: \"text\", label: {en: \"Other\"}} # second\n]}}}}\n";
        let files = BTreeMap::from([("screen.k".into(), source.into())]);
        let path = ["nodes", "screen", "sketch", "elements", "0", "label", "en"];
        let changed = set(&files, &path, &json!("After 日本語")).unwrap();
        assert_eq!(
            changed["screen.k"],
            source.replacen("Before", "After 日本語", 1)
        );
        let value_path = ["nodes", "screen", "sketch", "elements", "1", "value", "ja"];
        let added = set(&files, &value_path, &json!("入力値")).unwrap();
        assert_eq!(
            added["screen.k"].replacen("\"value\": {\"ja\": \"入力値\"}, ", "", 1),
            source
        );
        for index in ["-1", "01", "2", "not-an-index"] {
            let mut bad = path;
            bad[4] = index;
            assert!(set(&files, &bad, &json!("No")).is_err(), "accepted {index}");
        }
        for items in [
            "[{label: {en: \"Before\"}} for x in [1]]",
            "[item]",
            "[*items, {label: {en: \"Before\"}}]",
        ] {
            let source =
                format!("model: Project {{nodes: {{screen: {{sketch: {{elements: {items}}}}}}}}}");
            assert!(
                set(
                    &BTreeMap::from([("computed.k".into(), source)]),
                    &path,
                    &json!("No")
                )
                .is_err()
            );
        }
    }

    #[test]
    fn explicit_sketch_elements_preserve_source_during_text_edits() {
        let source = "# keep\nmodel: Project {nodes: {screen: DomainNode {sketch: UISketch {title: Text {en: \"Screen\"}, elements: [SketchElement {id: \"first\", kind: \"text\", label: Text {en: \"Before\"}}]}}}}\n";
        let files = BTreeMap::from([("screen.k".into(), source.into())]);
        let path = ["nodes", "screen", "sketch", "elements", "0", "label", "en"];
        let changed = set(&files, &path, &json!("After 日本語")).unwrap();
        assert_eq!(
            changed["screen.k"],
            source.replacen("Before", "After 日本語", 1)
        );
    }

    #[test]
    fn inserts_optional_step_description_without_rewriting_other_fields() {
        let source = "# keep\nmodel: Project {scenarios: {journey: {steps: {before: {node: \"screen\", order: 1}}}}}\n";
        let before = BTreeMap::from([("journey.k".into(), source.into())]);
        let after = set(
            &before,
            &[
                "scenarios",
                "journey",
                "steps",
                "before",
                "description",
                "ja",
            ],
            &json!("入力画面"),
        )
        .unwrap();
        assert_eq!(
            after["journey.k"].replacen("\"description\": {\"ja\": \"入力画面\"}, ", "", 1),
            source
        );
        let both = set(
            &after,
            &[
                "scenarios",
                "journey",
                "steps",
                "before",
                "description",
                "en",
            ],
            &json!("Input screen"),
        )
        .unwrap();
        assert!(both["journey.k"].contains("入力画面"));
        assert!(both["journey.k"].contains("Input screen"));
        assert!(
            set(
                &before,
                &[
                    "scenarios",
                    "journey",
                    "steps",
                    "missing",
                    "description",
                    "en"
                ],
                &json!("No")
            )
            .is_err()
        );
        let dynamic = BTreeMap::from([("journey.k".into(), "labels = {en: \"Keep\"}\nmodel: Project {scenarios: {journey: {steps: {before: {description: labels}}}}}".into())]);
        assert!(
            set(
                &dynamic,
                &[
                    "scenarios",
                    "journey",
                    "steps",
                    "before",
                    "description",
                    "en"
                ],
                &json!("No")
            )
            .is_err()
        );
    }
    #[test]
    fn adds_missing_leaf_to_literal_parent_without_reformatting() {
        for parent in [
            "{}",
            "{en: \"前\"}",
            "{en: \"前\",}",
            "{\n en: \"前\" # keep comment\n}",
            "{\r\n en: \"前\"\r\n}",
        ] {
            let source =
                format!("# preserve\nmodel: Project {{nodes: {{n: {{name: {parent}}}}}}}\n");
            let before = BTreeMap::from([("domain.k".into(), source.clone())]);
            let after = set(&before, &["nodes", "n", "name", "ja"], &json!("日本語")).unwrap();
            assert!(after["domain.k"].contains("\"ja\": \"日本語\""));
            let insertion = if parent == "{}" {
                "\"ja\": \"日本語\""
            } else if parent.contains('\n') {
                "\"ja\": \"日本語\",\n "
            } else {
                "\"ja\": \"日本語\", "
            };
            assert_eq!(after["domain.k"].replacen(insertion, "", 1), source);
            assert!(
                kcl_parser::parse_file_force_errors("domain.k", Some(after["domain.k"].clone()))
                    .is_ok(),
                "{}",
                after["domain.k"]
            );
        }
    }
    #[test]
    fn collection_creation_preserves_literal_source_and_prefers_existing_maps() {
        for collection in ["contexts", "nodes", "links"] {
            let source = "# Keep\nmodel: Project {\n    name: {en: \"Keep\"} # comment\n}\n";
            let files = BTreeMap::from([("domain.k".into(), source.into())]);
            let changed =
                set_collection_entry(&files, collection, "added", &json!({"en":"追加"})).unwrap();
            let insertion = format!("\"{collection}\": {{\"added\": {{\"en\": \"追加\"}}}},\n    ");
            assert!(changed["domain.k"].contains(&insertion));
            assert_eq!(changed["domain.k"].replacen(&insertion, "", 1), source);
            assert!(
                kcl_parser::parse_file_force_errors("domain.k", Some(changed["domain.k"].clone()))
                    .is_ok()
            );
            let source = format!("model: Project {{{collection}: {{}}}}\nmodel: Project {{}}\n");
            let files = BTreeMap::from([("domain.k".into(), source)]);
            let changed =
                set_collection_entry(&files, collection, "added", &json!({"en":"追加"})).unwrap();
            assert!(changed["domain.k"].ends_with("\nmodel: Project {}\n"));
        }
    }
    #[test]
    fn collection_creation_rejects_computed_and_ambiguous_parents() {
        for collection in ["contexts", "nodes", "links"] {
            for source in [
                format!("values = {{}}\nmodel: Project {{{collection}: values}}\n"),
                format!(
                    "values = {{}}\nmodel: Project {{{collection}: values}}\nmodel: Project {{}}\n"
                ),
                "model: Project {}\nmodel: Project {}\n".into(),
                "value = Project {}\nmodel = value\n".into(),
            ] {
                let files = BTreeMap::from([("domain.k".into(), source.clone())]);
                assert!(
                    set_collection_entry(&files, collection, "added", &json!({"en":"No"})).is_err(),
                    "{source}"
                );
            }
        }
        let files = BTreeMap::from([("domain.k".into(), "model: Project {}\n".into())]);
        assert!(set_collection_entry(&files, "scenarios", "added", &json!({})).is_err());
        assert!(set(&files, &["nodes", "missing", "name", "en"], &json!("No")).is_err());
    }
    #[test]
    fn existing_leaf_wins_over_other_partial_parent_declarations() {
        let mut before = files();
        before.insert(
            "partial.k".into(),
            "model: Project {nodes: {\"node-a\": {name: {}}}}".into(),
        );
        let after = set(&before, &["nodes", "node-a", "name", "en"], &json!("After")).unwrap();
        assert_eq!(after["partial.k"], before["partial.k"]);
        before.insert("domain.k".into(), before["partial.k"].clone());
        assert_eq!(
            set(&before, &["nodes", "node-a", "name", "en"], &json!("After")).unwrap_err(),
            "edit_ambiguous"
        );
    }
    #[test]
    fn replaces_only_the_selected_value_with_unicode_columns_and_quoted_keys() {
        let before = files();
        let after = set(&before, &["nodes", "node-a", "name", "en"], &json!("After")).unwrap();
        assert_eq!(
            after["domain.k"],
            before["domain.k"].replacen("\"Before\"", "\"After\"", 1)
        );
        assert_eq!(after["other.k"], before["other.k"]);
        assert_eq!(after["schema.k"], before["schema.k"]);
    }
    #[test]
    fn ambiguous_and_dynamic_ownership_do_not_rewrite_authored_source() {
        let mut source = files();
        source.insert("duplicate.k".into(), source["domain.k"].clone());
        assert!(set(&source, &["nodes", "node-a", "name", "en"], &json!("After")).is_err());
        source.remove("duplicate.k");
        source.insert(
            "domain.k".into(),
            "computed = {}\nmodel: Project {nodes: computed}".into(),
        );
        assert!(set(&source, &["nodes", "node-a", "name", "en"], &json!("After")).is_err());
    }
    #[test]
    fn expressions_can_be_replaced_without_changing_their_shared_definition() {
        let mut source = files();
        source.insert(
            "domain.k".into(),
            "label = \"Before\"\nmodel: Project {nodes: {\"node-a\": {name: {en: label}}}}\n"
                .into(),
        );
        let after = set(&source, &["nodes", "node-a", "name", "en"], &json!("After")).unwrap();
        assert_eq!(
            after["domain.k"],
            "label = \"Before\"\nmodel: Project {nodes: {\"node-a\": {name: {en: \"After\"}}}}\n"
        );
    }
    #[test]
    fn source_payloads_are_escaped_as_data() {
        let before = files();
        let after = set(
            &before,
            &["nodes", "node-a", "name", "en"],
            &json!("${1 + 1}\n\"quoted\""),
        )
        .unwrap();
        assert!(after["domain.k"].contains("\\${1 + 1}\\n\\\"quoted\\\""));
        assert!(
            kcl_parser::parse_file_force_errors("domain.k", Some(after["domain.k"].clone()))
                .is_ok()
        );
    }
}
