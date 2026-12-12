//! Single-request native KCL evaluator. Keep evaluator state outside the server.
use std::collections::BTreeMap;
use std::io::{Read, Write};

fn run() -> Result<(), String> {
    const LIMIT: u64 = sysgraf::model::INPUT_LIMIT as u64;
    let mut input = Vec::new();
    std::io::stdin()
        .take(LIMIT + 1)
        .read_to_end(&mut input)
        .map_err(|e| e.to_string())?;
    if input.len() as u64 > LIMIT {
        return Err("Model source exceeds 16 MiB".into());
    }
    let mode = std::env::args().nth(1);
    let model = if mode.as_deref() == Some("--edit") {
        let request = serde_json::from_slice(&input).map_err(|e| e.to_string())?;
        sysgraf::source_edits::apply(request)?
    } else if mode.as_deref() == Some("--context-candidate") {
        let request = serde_json::from_slice(&input).map_err(|e| e.to_string())?;
        sysgraf::context_edits::candidate(request)?
    } else if mode.as_deref() == Some("--concept-remove-candidate") {
        let request = serde_json::from_slice(&input).map_err(|e| e.to_string())?;
        sysgraf::concept_removal::candidate(request)?
    } else if mode.as_deref() == Some("--concept-candidate") {
        let request = serde_json::from_slice(&input).map_err(|e| e.to_string())?;
        sysgraf::concept_edits::candidate(request)?
    } else if mode.as_deref() == Some("--relationship-candidate") {
        let request = serde_json::from_slice(&input).map_err(|e| e.to_string())?;
        sysgraf::relationship_edits::candidate(request)?
    } else if mode.as_deref() == Some("--scenario-candidate") {
        let request = serde_json::from_slice(&input).map_err(|e| e.to_string())?;
        sysgraf::scenario_edits::candidate(request)?
    } else if mode.as_deref() == Some("--relationships") {
        let request = serde_json::from_slice(&input).map_err(|e| e.to_string())?;
        sysgraf::relationship_edits::apply(request)?
    } else if mode.as_deref() == Some("--scenarios") {
        let request = serde_json::from_slice(&input).map_err(|e| e.to_string())?;
        sysgraf::scenario_edits::apply(request)?
    } else {
        let files: BTreeMap<String, String> =
            serde_json::from_slice(&input).map_err(|e| e.to_string())?;
        if mode.as_deref() == Some("--index") {
            serde_json::to_value(sysgraf::scope::index(&files)?)
                .map_err(|error| error.to_string())?
        } else {
            sysgraf::model::evaluate(&files)?
        }
    };
    let output = serde_json::to_vec(&model).map_err(|e| e.to_string())?;
    std::io::stdout()
        .write_all(&output)
        .map_err(|e| e.to_string())
}

fn main() {
    match std::panic::catch_unwind(run) {
        Ok(Ok(())) => {}
        Ok(Err(error)) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
        Err(_) => {
            eprintln!("KCL evaluation failed");
            std::process::exit(1);
        }
    }
}
