use devforge_agentctl::{
    config, console, err, find_executable, project, runtime, workspace, Result,
};
use serde_json::json;
use std::path::PathBuf;

struct Args {
    workspace: Option<PathBuf>,
    json: bool,
    quiet: bool,
    command: Vec<String>,
}

fn print_help() {
    use devforge_agentctl::console::format::{self, Tone};
    format::heading("DevForge AgentCtl");
    println!("  Configure private projects and launch isolated coding agents.");
    format::heading("Usage");
    println!(
        "  {}",
        format::paint("agentctl [OPTIONS] <COMMAND>", Tone::Info, false)
    );
    format::heading("Commands");
    for (command, description) in [
        ("init [PRIVATE_DIR]", "Create a private project template"),
        (
            "setup [PRIVATE_DIR] [--target DIR]",
            "Clone or bind and configure a code checkout",
        ),
        (
            "start <codex|claude> [ARGS...]",
            "Launch the native agent at the project root",
        ),
        ("doctor", "Check workspace configuration and managed files"),
        ("status", "Show the current workspace"),
        ("workspace list|info", "Inspect registered workspaces"),
        ("agent list|info NAME", "Inspect native agent executables"),
    ] {
        println!(
            "  {} {description}",
            format::paint(&format!("{command:<36}"), Tone::Info, false)
        );
    }
    format::heading("Options");
    for (option, description) in [
        ("--workspace PRIVATE_DIR", "Select a private project"),
        ("--json", "Print machine-readable JSON"),
        ("--quiet", "Suppress AgentCtl progress and results"),
        ("--help", "Show this help"),
        ("--version", "Show AgentCtl version"),
    ] {
        println!(
            "  {} {description}",
            format::paint(&format!("{option:<36}"), Tone::Info, false)
        );
    }
    println!("\n  Without --target, setup opens a terminal directory browser. Use --target in scripts.\n");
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
                print_help();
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
        return Err(err(
            2,
            "No command provided. Run 'agentctl --help' to see available commands.",
        ));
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

use presentation::{detail, emit};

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
mod presentation;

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
            let json_mode = std::env::args().any(|arg| arg == "--json");
            presentation::error(&error, None, json_mode);
            std::process::exit(error.code);
        }
    };
    match run(&args) {
        Ok(code) => std::process::exit(code),
        Err(error) => {
            presentation::error(&error, args.command.first().map(String::as_str), args.json);
            std::process::exit(error.code);
        }
    }
}
