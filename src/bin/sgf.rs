use serde_json::{Value, json};
use sysgraf::automation::{Client, catalog, serve_mcp};

#[tokio::main]
async fn main() {
    if let Err(error) = run().await {
        eprintln!("{}", json!({"error":error}));
        std::process::exit(1);
    }
}
async fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1).collect::<Vec<_>>();
    let mut url = std::env::var("SYSGRAF_URL").unwrap_or_else(|_| "http://127.0.0.1:3000".into());
    if let Some(index) = args.iter().position(|s| s == "--url") {
        if index + 1 >= args.len() {
            return Err("--url requires a value".into());
        }
        url = args.remove(index + 1);
        args.remove(index);
    }
    let mut project = std::env::var("SYSGRAF_PROJECT").ok();
    if let Some(index) = args.iter().position(|s| s == "--project") {
        if index + 1 >= args.len() {
            return Err("--project requires a project ID".into());
        }
        project = Some(args.remove(index + 1));
        args.remove(index);
    }
    let command = args.first().map(String::as_str).unwrap_or("help");
    if matches!(command, "help" | "--help" | "-h") {
        println!(
            "sgf — SysGraf local domain modeling\n\nsgf serve                          Start the local app (PORT, SYSGRAF_ROOT)\nsgf tools                          List every tool and its JSON input schema\nsgf <tool> [--json JSON | --file PATH | --stdin]\nsgf call <tool> [--json JSON | --file PATH | --stdin]\nsgf mcp                            Serve MCP over stdio\n\n--url http://127.0.0.1:3000          Server URL (or SYSGRAF_URL)\n--project PROJECT_ID               Project scope (or SYSGRAF_PROJECT)\n\nRead workspace_get before editing. Writes require its revision.\nBrowser tools require an open tab; use browser_list to find its client ID."
        );
        return Ok(());
    }
    match command {
        "serve" if args.len() == 1 => {
            sysgraf::run().await;
            Ok(())
        }
        "tools" if args.len() == 1 => print(json!({"tools":catalog()})),
        "mcp" if args.len() == 1 => {
            serve_mcp(Client::new(&url)?.with_project(project.clone())).await
        }
        _ => {
            let offset = if command == "call" { 1 } else { 0 };
            let name = args.get(offset).ok_or("Missing tool name")?;
            let tail = &args[offset + 1..];
            let input = match tail {
                [] => "{}".into(),
                [flag, text] if flag == "--json" => text.clone(),
                [flag, path] if flag == "--file" => {
                    std::fs::read_to_string(path).map_err(|e| e.to_string())?
                }
                [flag] if flag == "--stdin" => {
                    use std::io::Read;
                    let mut input = String::new();
                    std::io::stdin()
                        .take(16 * 1024 * 1024 + 1)
                        .read_to_string(&mut input)
                        .map_err(|e| e.to_string())?;
                    input
                }
                _ => return Err("Use --json JSON, --file PATH, or --stdin. See sgf help.".into()),
            };
            if input.len() > 16 * 1024 * 1024 {
                return Err("Input exceeds 16 MiB".into());
            }
            let args = serde_json::from_str(&input).map_err(|e| e.to_string())?;
            print(
                Client::new(&url)?
                    .with_project(project.clone())
                    .call(name, args)
                    .await?,
            )
        }
    }
}
fn print(value: Value) -> Result<(), String> {
    println!(
        "{}",
        serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?
    );
    Ok(())
}
