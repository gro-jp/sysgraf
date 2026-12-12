use serde_json::json;

#[test]
fn catalog_is_unique_and_validates_inputs() {
    let tools = sysgraf::automation::catalog();
    let names: std::collections::BTreeSet<_> =
        tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names.len(), tools.len());
    for name in [
        "workspace_get",
        "model_preview",
        "model_save",
        "proposal_create",
        "proposal_get",
        "proposal_apply",
        "proposal_discard",
        "history_list",
        "history_get",
        "browser_list",
        "browser_control",
    ] {
        assert!(names.contains(name), "missing {name}");
    }
    assert!(sysgraf::automation::validate("workspace_get", &json!({})).is_ok());
    assert!(sysgraf::automation::validate("workspace_get", &json!({"typo":1})).is_err());
    assert!(sysgraf::automation::validate("model_save", &json!({"file":"x.k"})).is_err());
    assert!(sysgraf::automation::validate("missing", &json!({})).is_err());
    assert!(
        sysgraf::automation::validate(
            "browser_control",
            &json!({"action":"javascript","value":"alert(1)"})
        )
        .is_err()
    );
}

#[tokio::test]
async fn client_restricts_transport_and_reports_connection_errors() {
    assert!(sysgraf::automation::Client::new("https://example.com").is_err());
    assert!(sysgraf::automation::Client::new("http://127.0.0.1.evil.test:3000").is_err());
    let client = sysgraf::automation::Client::new("http://127.0.0.1:1").unwrap();
    assert!(client.call("workspace_get", json!({})).await.is_err());
}

#[test]
fn cli_catalog_help_and_errors_are_machine_readable() {
    let bin = env!("CARGO_BIN_EXE_sgf");
    let output = std::process::Command::new(bin)
        .arg("tools")
        .output()
        .unwrap();
    assert!(output.status.success());
    let data: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        data["tools"].as_array().unwrap().len(),
        sysgraf::automation::catalog().len()
    );
    let output = std::process::Command::new(bin)
        .args(["model_save", "--json", "{}"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(
        serde_json::from_slice::<serde_json::Value>(&output.stderr).unwrap()["error"]
            .as_str()
            .unwrap()
            .contains("Missing")
    );
    let output = std::process::Command::new(bin)
        .args(["--url", "https://example.com", "workspace_get"])
        .output()
        .unwrap();
    assert!(!output.status.success());
}

#[tokio::test]
async fn mcp_stdio_discovers_catalog_and_returns_tool_failures_in_both_protocols() {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    for legacy in [false, true] {
        let mut child = tokio::process::Command::new(env!("CARGO_BIN_EXE_sgf"))
            .args(["--url", "http://127.0.0.1:1", "mcp"])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let mut input = child.stdin.take().unwrap();
        let mut output = BufReader::new(child.stdout.take().unwrap()).lines();
        if legacy {
            input.write_all(b"{\"jsonrpc\":\"2.0\",\"id\":0,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-11-25\",\"capabilities\":{},\"clientInfo\":{\"name\":\"test\",\"version\":\"1\"}}}\n").await.unwrap();
            let line = tokio::time::timeout(std::time::Duration::from_secs(10), output.next_line())
                .await
                .unwrap()
                .unwrap()
                .unwrap();
            let response: serde_json::Value = serde_json::from_str(&line).unwrap();
            assert_eq!(response["result"]["serverInfo"]["name"], "sysgraf");
            input
                .write_all(b"{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n")
                .await
                .unwrap();
        }
        let meta = if legacy {
            json!({})
        } else {
            json!({"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientInfo":{"name":"test","version":"1"},"io.modelcontextprotocol/clientCapabilities":{}}})
        };
        for (id, method, mut params) in [
            (1, "tools/list", meta.clone()),
            (2, "tools/call", meta.clone()),
            (3, "tools/call", meta),
        ] {
            if id > 1 {
                params["name"] = json!(if id == 2 {
                    "workspace_get"
                } else {
                    "nonexistent"
                });
                params["arguments"] = json!({});
            }
            let request = json!({"jsonrpc":"2.0","id":id,"method":method,"params":params});
            input
                .write_all(format!("{request}\n").as_bytes())
                .await
                .unwrap();
            let line = tokio::time::timeout(std::time::Duration::from_secs(10), output.next_line())
                .await
                .unwrap()
                .unwrap()
                .unwrap();
            let response: serde_json::Value = serde_json::from_str(&line).unwrap();
            assert_eq!(response["id"], id, "{response}");
            if id == 1 {
                assert_eq!(
                    response["result"]["tools"].as_array().unwrap().len(),
                    sysgraf::automation::catalog().len()
                );
            } else {
                assert_eq!(response["result"]["isError"], true, "{response}");
            }
        }
        drop(input);
        child.kill().await.unwrap();
    }
}

#[test]
fn browser_actions_publish_and_enforce_specific_arguments() {
    assert!(sysgraf::automation::validate("browser_locale", &json!({})).is_err());
    assert!(sysgraf::automation::validate("browser_locale", &json!({"value":"fr"})).is_err());
    assert!(
        sysgraf::automation::validate("browser_control", &json!({"action":"pan","x":1})).is_err()
    );
    assert!(sysgraf::automation::validate("browser_locale", &json!({"value":"ja-en"})).is_ok());
    assert!(sysgraf::automation::validate("browser_pan", &json!({"x":10,"y":-20})).is_ok());
}

#[test]
fn projects_are_discoverable_and_model_tools_accept_explicit_project_scope() {
    let names = sysgraf::automation::catalog()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap().to_string())
        .collect::<Vec<_>>();
    assert!(names.contains(&"project_list".into()));
    assert!(names.contains(&"project_create".into()));
    assert!(sysgraf::automation::validate("workspace_get", &json!({"project":"demo"})).is_ok());
    assert!(
        sysgraf::automation::validate(
            "project_create",
            &json!({"name":"Bookings","description":"Appointments"})
        )
        .is_ok()
    );
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_sgf"))
        .args(["--project", "demo", "tools"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn interview_lifecycle_is_discoverable_through_every_automation_transport() {
    let tools = sysgraf::automation::catalog();
    for name in [
        "interview_list",
        "interview_start",
        "interview_get",
        "interview_answer",
        "interview_retry",
        "interview_apply",
        "browser_story_open",
        "browser_new_story",
    ] {
        assert!(
            tools.iter().any(|tool| tool["name"] == name),
            "missing {name}"
        );
    }
    assert!(
        sysgraf::automation::validate(
            "interview_start",
            &json!({"project":"demo","story":"Book care","locale":"ja-en"})
        )
        .is_ok()
    );
    assert!(
        sysgraf::automation::validate(
            "interview_answer",
            &json!({"id":"session","version":2,"option":"patients"})
        )
        .is_ok()
    );
    assert!(sysgraf::automation::validate("interview_answer", &json!({"id":"session"})).is_err());
}

#[test]
fn scenario_tools_enforce_bounded_whole_orders() {
    let input = json!({"revision":"base","scenario":"journey","id":"extra","node":"portal","order":1,"description":{"en":"Again","ja":"再表示"}});
    for order in [json!(1), json!(1.0), json!(100000)] {
        let mut args = input.clone();
        args["order"] = order;
        assert!(sysgraf::automation::validate("scenario_step_create_preview", &args).is_ok());
    }
    for order in [
        json!(0),
        json!(-1),
        json!(1.5),
        json!(100001),
        json!("1"),
        json!(null),
    ] {
        let mut args = input.clone();
        args["order"] = order;
        assert!(sysgraf::automation::validate("scenario_step_create_save", &args).is_err());
    }
}

#[test]
fn scenario_search_is_a_discoverable_browser_action_with_required_text() {
    let tool = sysgraf::automation::catalog()
        .into_iter()
        .find(|tool| tool["name"] == "browser_scenario_search")
        .expect("missing scenario search tool");
    assert_eq!(tool["inputSchema"]["properties"]["value"]["type"], "string");
    for value in ["", "認証", "<script>"] {
        assert!(
            sysgraf::automation::validate("browser_scenario_search", &json!({"value":value}))
                .is_ok()
        );
        assert!(
            sysgraf::automation::validate(
                "browser_control",
                &json!({"action":"scenario_search","value":value})
            )
            .is_ok()
        );
    }
    assert!(sysgraf::automation::validate("browser_scenario_search", &json!({})).is_err());
    assert!(sysgraf::automation::validate("browser_scenario_search", &json!({"value":1})).is_err());
}

#[test]
fn scenario_search_can_be_closed_through_the_same_catalog() {
    assert!(
        sysgraf::automation::catalog()
            .iter()
            .any(|tool| tool["name"] == "browser_scenario_search_close")
    );
    assert!(sysgraf::automation::validate("browser_scenario_search_close", &json!({})).is_ok());
}
