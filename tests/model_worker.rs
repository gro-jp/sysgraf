use std::io::Write;
use std::process::{Command, Stdio};
#[test]
fn isolated_worker_compiles_kcl_and_reports_invalid_input() {
    let input = serde_json::json!({"workspace.k":"model: Project {version=1, name={en=\"Test\"}, description={en=\"Model\"}, contexts={}, nodes={}, links={}}\n"});
    let mut child = Command::new(env!("CARGO_BIN_EXE_sgf-model"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.to_string().as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let model: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(model["name"]["en"], "Test");
    let out = Command::new(env!("CARGO_BIN_EXE_sgf-model"))
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
}
