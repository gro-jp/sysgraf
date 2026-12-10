//! Targeted changes to authored KCL, preserving text outside the selected value.
use kcl_ast::ast::{Expr, NodeRef, Stmt};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Edit {
    pub path: Vec<String>,
    #[serde(deserialize_with = "required_value")]
    pub value: Value,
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

/// Produce a validated candidate in the isolated worker; never write source files.
pub fn apply(request: Request) -> Result<Value, String> {
    if request.edits.is_empty() || request.edits.len() > 100 {
        return Err("edit_count".into());
    }
    let mut files = request.files;
    for edit in request.edits {
        let path: Vec<&str> = edit.path.iter().map(String::as_str).collect();
        files = set(&files, &path, &edit.value)?;
    }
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
    optional_description: bool,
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
            optional_description,
        )?,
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
                        optional_description,
                    )?;
                }
            }
            if !owns_leaf
                && (path.len() == 1
                    || (optional_description && path.len() == 2 && path[0] == "description"))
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
    if path.is_empty() {
        return Err("edit_target".into());
    }
    let _guard = crate::model::EVALUATOR
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let optional_description = matches!(
        path,
        ["scenarios", _, "steps", _, "description", "en" | "ja"]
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
        let module = kcl_parser::parse_file_force_errors(file, Some(source.clone()))
            .map_err(|error| error.to_string())?;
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
                    optional_description,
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
                        optional_description,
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
        return Ok(result);
    }
    if matches.len() != 1 {
        return Err(if matches.is_empty() {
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
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::BTreeMap;
    fn files() -> BTreeMap<String, String> {
        BTreeMap::from([
            ("schema.k".into(),include_str!("../models/schema.k").into()),
            ("domain.k".into(),"# Keep this comment\nmodel: Project {nodes: {\"node-a\": {name: {ja: \"前\", en: \"Before\"}, properties: {note: \"keep\"}}}}\n# And this comment\n".into()),
            ("other.k".into(),"# Unrelated authored source\n".into()),
        ])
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
