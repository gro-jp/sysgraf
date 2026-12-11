//! Native KCL evaluation. The server calls this in a bounded worker process.
use kcl_ast::walker::MutSelfWalker;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// Shared guidance for every Codex path that authors model source.
pub(crate) const AUTHORING_RULES: &str = "For complete new records, prefer explicit app schema constructors: DomainNode {...}, DomainLink {...}, Scenario {...}, ScenarioStep {...}, BehaviorCase {...}, UISketch {...}, SketchElement {...}, and Text {...} within model: Project {...}. Explicit constructors avoid expensive inference across large heterogeneous record maps. Preserve existing authored declarations, expressions and comments. Keep intentional partial augmentations as partial configs; do not wrap them in constructors that require fields owned by another module. Reuse existing shared concepts instead of copying them to create complete records. This guidance does not change the immutable schema or validation requirements.";

/// Maximum serialized input accepted by the isolated model worker.
pub const INPUT_LIMIT: usize = 16 * 1024 * 1024;

const CONTRACT: &str = include_str!("../models/schema.k");
pub(crate) static EVALUATOR: Mutex<()> = Mutex::new(());

// Source execution serves the independent validator and legacy import diagnostics.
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
    let mut modules = Vec::new();
    let mut imports = ModelImports::default();
    for (file, code) in &source {
        if !file.ends_with(".k") || file.contains(['/', '\\']) || file.contains("..") {
            return Err(format!("Invalid KCL module filename: {file}"));
        }
        let module = kcl_parser::parse_file_force_errors(file, Some(code.clone()))
            .map_err(|e| e.to_string())?;
        for statement in &module.body {
            imports.walk_stmt(&statement.node);
        }
        if let Some(path) = &imports.denied {
            return Err(format!(
                "KCL import '{path}' is unavailable in model evaluation"
            ));
        }
        modules.push(module);
    }
    // Gather imports across the complete package before checking uses. Module
    // values must not escape through aliases, containers, or dynamic indexing.
    let mut uses = PureSerializationUses {
        aliases: imports.serialization_aliases,
        denied: None,
    };
    for module in &modules {
        if module.filename == "schema.k" {
            continue;
        }
        for statement in &module.body {
            uses.walk_stmt(&statement.node);
        }
    }
    if let Some(name) = uses.denied {
        return Err(format!(
            "KCL serialization reference '{name}' is unavailable in model evaluation; use named encode/decode functions"
        ));
    }
    let output = if imports.requires_source_loader {
        execute(&source, vec![])?
    } else {
        execute_prepared(modules)?
    };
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
pub(crate) fn literal(value: &Value) -> String {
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

pub fn source(model: &Value) -> String {
    format!("model: Project {}\n", literal(model))
}

#[derive(Default)]
struct ModelImports {
    requires_source_loader: bool,
    denied: Option<String>,
    serialization_aliases: BTreeMap<String, String>,
}
impl MutSelfWalker for ModelImports {
    fn walk_import_stmt(&mut self, import: &kcl_ast::ast::ImportStmt) {
        // Historical allowlist entry absent from the pinned KCL built-ins.
        // Keep its source-loader diagnostics; do not broaden import permissions.
        self.requires_source_loader |= import.path.node == "strings";
        if ["json", "yaml"].contains(&import.path.node.as_str()) {
            let alias = import
                .asname
                .as_ref()
                .map_or(&import.name, |name| &name.node);
            self.serialization_aliases
                .insert(alias.clone(), import.path.node.clone());
        }
        if ![
            "json", "yaml", "math", "regex", "base64", "units", "strings",
        ]
        .contains(&import.path.node.as_str())
        {
            self.denied = Some(import.path.node.clone());
        }
    }
}

struct PureSerializationUses {
    aliases: BTreeMap<String, String>,
    denied: Option<String>,
}
impl PureSerializationUses {
    fn permits(module: &str, member: &str) -> bool {
        matches!(member, "encode" | "decode" | "validate")
            || (module == "json" && member == "merge")
            || (module == "yaml" && matches!(member, "encode_all" | "decode_all"))
    }
}
impl MutSelfWalker for PureSerializationUses {
    fn walk_selector_expr(&mut self, selector: &kcl_ast::ast::SelectorExpr) {
        if let kcl_ast::ast::Expr::Identifier(identifier) = &selector.value.node {
            let names = identifier.get_names();
            if names.len() == 1
                && let Some(module) = self.aliases.get(&names[0])
                && Self::permits(module, &selector.attr.node.get_name())
            {
                return;
            }
        }
        self.walk_expr(&selector.value.node);
        self.walk_identifier(&selector.attr.node);
    }

    fn walk_identifier(&mut self, identifier: &kcl_ast::ast::Identifier) {
        let names = identifier.get_names();
        let Some(module) = names.first().and_then(|name| self.aliases.get(name)) else {
            return;
        };
        let pure = names.len() == 2 && Self::permits(module, &names[1]);
        if !pure {
            self.denied = Some(identifier.get_name());
        }
    }
}

/// Execute the owned trees already inspected by the import and alias guards.
/// No source loader or package/filesystem resolution runs on this path.
fn execute_prepared(modules: Vec<kcl_ast::ast::Module>) -> Result<Value, String> {
    let directory = tempfile::tempdir().map_err(|e| e.to_string())?;
    let filenames = modules
        .iter()
        .map(|module| module.filename.clone())
        .collect();
    let program = kcl_ast::ast::Program {
        root: directory.path().to_string_lossy().into(),
        pkgs: std::collections::HashMap::from([(kcl_ast::MAIN_PKG.to_string(), filenames)]),
        modules: modules
            .into_iter()
            .map(|module| {
                (
                    module.filename.clone(),
                    Arc::new(std::sync::RwLock::new(module)),
                )
            })
            .collect(),
        ..Default::default()
    };
    let args = kcl_runner::ExecProgramArgs {
        work_dir: Some(directory.path().to_string_lossy().into()),
        disable_yaml_result: true,
        format: Some("json".into()),
        fast_eval: true,
        ..Default::default()
    };
    #[allow(clippy::arc_with_non_send_sync)]
    let session = Arc::new(kcl_parser::ParseSession::default());
    let result = kcl_runner::execute(session, program, &args).map_err(|e| e.to_string())?;
    if !result.err_message.is_empty() {
        return Err(result.err_message);
    }
    serde_json::from_str(&result.json_result).map_err(|e| e.to_string())
}

#[cfg(test)]
mod prepared_tests {
    use super::*;
    fn prepared(files: &[(&str, &str)]) -> Result<Value, String> {
        let _guard = EVALUATOR.lock().unwrap_or_else(|e| e.into_inner());
        let modules = files
            .iter()
            .map(|(file, code)| {
                kcl_parser::parse_file_force_errors(file, Some((*code).into())).unwrap()
            })
            .collect();
        execute_prepared(modules)
    }
    #[test]
    fn executes_prepared_modules_without_source_files() {
        let output = prepared(&[("a.k", "shared = 7\n"), ("b.k", "answer = shared\n")]).unwrap();
        assert_eq!(output["answer"], 7);
    }
    #[test]
    fn resolves_allowed_builtin_aliases_in_prepared_modules() {
        let output = prepared(&[(
            "a.k",
            "import json as codec\nanswer = codec.decode(\"7\")\n",
        )])
        .unwrap();
        assert_eq!(output["answer"], 7);
    }
    #[test]
    fn prepared_builtins_match_the_source_runner() {
        for source in [
            "import math as m\nresult = m.floor(3.2)\n",
            "import regex as r\nresult = r.match(\"abc\", \"a.*\")\n",
            "import base64 as b\nresult = b.decode(b.encode(\"日本語\"))\n",
            "import units as u\nresult = u.to_K(1000)\n",
        ] {
            let files = BTreeMap::from([("builtins.k".into(), source.into())]);
            let expected = {
                let _guard = EVALUATOR.lock().unwrap_or_else(|e| e.into_inner());
                execute(&files, vec![]).unwrap()
            };
            assert_eq!(prepared(&[("builtins.k", source)]).unwrap(), expected);
        }
    }

    #[test]
    fn unresolved_allowed_import_retains_source_loader_diagnostics() {
        let files = BTreeMap::from([("unresolved.k".into(), "import strings\n".into())]);
        let mut original = files.clone();
        original.insert("schema.k".into(), CONTRACT.into());
        let expected = {
            let _guard = EVALUATOR.lock().unwrap_or_else(|e| e.into_inner());
            execute(&original, vec![]).unwrap_err()
        };
        assert_eq!(evaluate(&files).unwrap_err(), expected);
    }

    #[test]
    fn retains_native_type_errors_with_source_locations() {
        let files = BTreeMap::from([("bad.k".into(), "value: int = \"invalid\"\n".into())]);
        let expected = {
            let _guard = EVALUATOR.lock().unwrap_or_else(|e| e.into_inner());
            execute(&files, vec![]).unwrap_err()
        };
        let actual = prepared(&[("bad.k", &files["bad.k"])]).unwrap_err();
        assert_eq!(actual, expected);
    }
}
