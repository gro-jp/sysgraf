//! Native KCL evaluation. The server calls this in a bounded worker process.
use kcl_ast::walker::MutSelfWalker;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

const CONTRACT: &str = include_str!("../models/schema.k");
pub(crate) static EVALUATOR: Mutex<()> = Mutex::new(());

fn execute(
    files: &BTreeMap<String, String>,
    options: Vec<kcl_ast::ast::Argument>,
) -> Result<Value, String> {
    let directory = tempfile::tempdir().map_err(|e| e.to_string())?;
    let args = kcl_runner::ExecProgramArgs {
        work_dir: Some(directory.path().to_string_lossy().into()),
        k_filename_list: files.keys().cloned().collect(),
        k_code_list: files.values().cloned().collect(),
        args: options,
        disable_yaml_result: true,
        format: Some("json".into()),
        fast_eval: true,
        ..Default::default()
    };
    // The upstream API requires Arc; this session never crosses threads.
    #[allow(clippy::arc_with_non_send_sync)]
    let session = Arc::new(kcl_parser::ParseSession::default());
    let result = kcl_runner::exec_program(session, &args).map_err(|e| e.to_string())?;
    if !result.err_message.is_empty() {
        return Err(result.err_message);
    }
    serde_json::from_str(&result.json_result).map_err(|e| e.to_string())
}

pub fn evaluate(files: &BTreeMap<String, String>) -> Result<Value, String> {
    // KCL's evaluator has shared process state. Workers handle one request; this
    // also serializes direct contract tests and other library callers.
    let _guard = EVALUATOR
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut source = files.clone();
    source.insert("schema.k".into(), CONTRACT.into());
    for (file, code) in &source {
        if !file.ends_with(".k") || file.contains(['/', '\\']) || file.contains("..") {
            return Err(format!("Invalid KCL module filename: {file}"));
        }
        let module = kcl_parser::parse_file_force_errors(file, Some(code.clone()))
            .map_err(|e| e.to_string())?;
        let mut imports = ModelImports::default();
        for statement in &module.body {
            imports.walk_stmt(&statement.node);
        }
        if let Some(path) = imports.denied {
            return Err(format!(
                "KCL import '{path}' is unavailable in model evaluation"
            ));
        }
    }
    let output = execute(&source, vec![])?;
    let candidate = output.get("model").ok_or("KCL source must define model")?;
    // Validate again in a separate program containing only the immutable app
    // contract and a JSON option, never interpolated executable source.
    let validator = BTreeMap::from([
        ("schema.k".into(), CONTRACT.into()),
        (
            "validate.k".into(),
            "model: Project {**option(\"candidate\")}\n".into(),
        ),
    ]);
    let validated = execute(
        &validator,
        vec![kcl_ast::ast::Argument {
            name: "candidate".into(),
            value: candidate.to_string(),
        }],
    )?;
    validated
        .get("model")
        .cloned()
        .ok_or_else(|| "KCL validation produced no model".into())
}

/// Serialize data as native KCL without allowing string interpolation.
pub fn source(model: &Value) -> String {
    fn literal(value: &Value) -> String {
        match value {
            Value::Null => "None".into(),
            Value::Bool(true) => "True".into(),
            Value::Bool(false) => "False".into(),
            Value::String(text) => serde_json::to_string(text).unwrap().replace("${", "\\${"),
            Value::Number(number) => number.to_string(),
            Value::Array(items) => format!(
                "[{}]",
                items.iter().map(literal).collect::<Vec<_>>().join(", ")
            ),
            Value::Object(fields) => format!(
                "{{{}}}",
                fields
                    .iter()
                    .map(|(key, value)| format!(
                        "{}: {}",
                        literal(&Value::String(key.clone())),
                        literal(value)
                    ))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        }
    }
    format!("model: Project {}\n", literal(model))
}

#[derive(Default)]
struct ModelImports {
    denied: Option<String>,
}
impl MutSelfWalker for ModelImports {
    fn walk_import_stmt(&mut self, import: &kcl_ast::ast::ImportStmt) {
        if ![
            "json", "yaml", "math", "regex", "base64", "units", "strings",
        ]
        .contains(&import.path.node.as_str())
        {
            self.denied = Some(import.path.node.clone());
        }
    }
}
