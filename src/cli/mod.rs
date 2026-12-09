use devforge_agentctl::{
    config, console, err, find_executable, project, runtime, workspace, AppError, Result,
};
use serde_json::{json, Value};
use std::path::PathBuf;

struct Args {
    workspace: Option<PathBuf>,
    json: bool,
    quiet: bool,
    command: Vec<String>,
}

fn usage() -> &'static str {
    "DevForge AgentCtl\n\nUsage: agentctl [--workspace PRIVATE_DIR] [--json] [--quiet] <command>\n\nCommands:\n  init [PRIVATE_DIR]                 Create a commented private project template\n  setup [PRIVATE_DIR] [--target DIR] Clone or bind the code repository and install the project\n  start <codex|claude> [ARGS...]     Find the project root and launch the native CLI\n  doctor                            Check the bound workspace and managed configuration\n  status                            Show workspace state\n  workspace list|info               Inspect registrations\n  agent list|info NAME              Inspect native CLIs\n\nIf setup has no --target, it opens a terminal directory browser. Use --target in scripts.\n"
}

fn parse() -> Result<Args> {
    let mut raw = std::env::args().skip(1).peekable();
    let mut workspace = None;
    let mut json = false;
    let mut quiet = false;
    while let Some(value) = raw.peek() {
        match value.as_str() {
            "--workspace" => {
                raw.next();
                workspace =
                    Some(PathBuf::from(raw.next().ok_or_else(|| {
                        err(2, "--workspace needs a private directory path")
                    })?));
            }
            "--json" => {
                json = true;
                raw.next();
            }
            "--quiet" => {
                quiet = true;
                raw.next();
            }
            "--help" | "-h" => {
                println!("{}", usage());
                std::process::exit(0);
            }
            "--version" => {
                println!("{}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            _ => break,
        }
    }
    let mut command: Vec<String> = raw.collect();
    if command.is_empty() {
        return Err(err(2, usage()));
    }
    if command[0] != "start" {
        command.retain(|value| {
            if value == "--json" {
                json = true;
                false
            } else if value == "--quiet" {
                quiet = true;
                false
            } else {
                true
            }
        });
    }
    Ok(Args {
        workspace,
        json,
        quiet,
        command,
    })
}

fn detail(args: &Args, message: impl AsRef<str>) {
    if !args.json && !args.quiet {
        eprintln!("AgentCtl: {}", message.as_ref());
    }
}

fn emit(args: &Args, command: &str, data: Value, code: i32) {
    if args.json {
        let mut result = json!({"schemaVersion": 3, "command": command, "exitCode": code});
        result
            .as_object_mut()
            .expect("object")
            .extend(data.as_object().expect("object").clone());
        println!(
            "{}",
            serde_json::to_string_pretty(&result).expect("serialize output")
        );
    } else if !args.quiet {
        if let Some(changes) = data.get("changes").and_then(Value::as_array) {
            if changes.is_empty() {
                println!("Already up to date.");
            }
            for change in changes {
                println!("{}", change.as_str().unwrap_or(""));
            }
        } else if command == "doctor" {
            for check in data["checks"].as_array().expect("checks") {
                println!(
                    "{:<5} {} — {}",
                    check["status"].as_str().unwrap_or("?"),
                    check["id"].as_str().unwrap_or("?"),
                    check["message"].as_str().unwrap_or("")
                );
            }
            println!("Result: {}", data["status"].as_str().unwrap_or("unknown"));
        } else {
            println!(
                "{}",
                serde_json::to_string_pretty(&data).expect("serialize output")
            );
        }
    }
}

fn cwd() -> Result<PathBuf> {
    std::env::current_dir().map_err(|e| err(10, format!("Cannot read current directory: {e}")))
}

fn private_arg(args: &Args, position: usize) -> Result<PathBuf> {
    if let Some(path) = args.command.get(position) {
        Ok(PathBuf::from(path))
    } else if let Some(path) = &args.workspace {
        Ok(path.clone())
    } else {
        cwd()
    }
}

fn selected(args: &Args) -> Result<workspace::Workspace> {
    workspace::discover(args.workspace.as_deref(), &cwd()?)
}

mod commands;

fn run(args: &Args) -> Result<i32> {
    match args.command[0].as_str() {
        "init" => commands::init::run(args),
        "setup" => commands::setup::run(args),
        "start" => commands::start::run(args),
        "doctor" => commands::doctor::run(args),
        "status" => commands::status::run(args),
        "workspace" => commands::workspace::run(args),
        "agent" => commands::agent::run(args),
        cmd => Err(err(
            2,
            format!("Unknown command '{cmd}'. Run 'agentctl --help' to see available commands."),
        )),
    }
}

pub fn main() {
    let args = match parse() {
        Ok(args) => args,
        Err(error) => {
            eprintln!("agentctl: {error}");
            std::process::exit(error.code);
        }
    };
    match run(&args) {
        Ok(code) => std::process::exit(code),
        Err(AppError { code, message }) => {
            if args.json {
                println!(
                    "{}",
                    json!({"schemaVersion": 3, "command": args.command.first(), "exitCode": code,
                "status": "error", "message": message})
                );
            } else {
                eprintln!("agentctl error [{code}]: {message}");
            }
            std::process::exit(code);
        }
    }
}
