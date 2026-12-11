use agentctl::{config, console, err, find_executable, project, runtime, workspace, Result};
use serde_json::json;
use std::path::PathBuf;

struct Args {
    json: bool,
    quiet: bool,
    command: Vec<String>,
}

fn print_help() {
    use agentctl::console::format::{self, Tone};
    const COMMAND_WIDTH: usize = 43;
    fn command(name: &str, description: &str) {
        use agentctl::console::format::{self, Tone};
        println!(
            "  {} {description}",
            format::paint(&format!("{name:<COMMAND_WIDTH$}"), Tone::Info, false)
        );
    }
    format::heading("agentctl");
    println!("  Manage project configurations and launch isolated coding agents.");
    format::heading("Usage");
    println!(
        "  {}",
        format::paint("agentctl [OPTIONS] <COMMAND>", Tone::Info, false)
    );
    format::heading("Project Configuration");
    command(
        "init [PROJECT_CONFIG_DIR]",
        "Create a project configuration template",
    );
    command(
        "config [PROJECT_CONFIG_DIR] [--target DIR]",
        "Edit project configuration and optionally apply it",
    );
    command(
        "setup [PROJECT_CONFIG_DIR] [--target DIR]",
        "Clone or bind and configure a code checkout",
    );
    format::heading("Project Status");
    command("doctor", "Check workspace configuration and managed files");
    command(
        "update [PROJECT_CONFIG_DIR] [--target DIR]",
        "Refresh or bootstrap a checkout from project configuration",
    );
    command(
        "start <codex|claude> [ARGS...]",
        "Launch an agent in the loaded or selected workspace target",
    );
    command(
        "upgrade [--tag TAG]",
        "Install the latest AgentCtl release or a selected tag",
    );
    format::heading("Workspaces");
    command(
        "workspace <COMMAND>",
        "List, inspect, clean up, load, or unload workspaces",
    );
    format::heading("Options");
    for (option, description) in [
        ("--json", "Print machine-readable JSON"),
        ("--quiet", "Suppress AgentCtl progress and results"),
        ("--help", "Show this help"),
        ("--version", "Show AgentCtl version"),
    ] {
        println!(
            "  {} {description}",
            format::paint(&format!("{option:<COMMAND_WIDTH$}"), Tone::Info, false)
        );
    }
    println!("\n  Without --target, setup opens a terminal directory browser. Use --target in scripts.\n");
}

fn parse() -> Result<Args> {
    let mut raw = std::env::args().skip(1).peekable();
    let mut json = false;
    let mut quiet = false;
    while let Some(value) = raw.peek() {
        match value.as_str() {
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
        print_help();
        std::process::exit(0);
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
    } else {
        cwd()
    }
}

fn selected() -> Result<workspace::Workspace> {
    workspace::discover(&cwd()?)
}

mod commands;
mod presentation;

fn run(args: &Args) -> Result<i32> {
    match args.command[0].as_str() {
        "init" => commands::init::run(args),
        "config" => commands::config::run(args),
        "setup" => commands::setup::run(args),
        "update" => commands::update::run(args),
        "upgrade" => commands::upgrade::run(args),
        "start" => commands::start::run(args),
        "doctor" => commands::doctor::run(args),
        "workspace" => commands::workspace::run(args),
        "_profile-hook" if args.command.len() >= 2 => {
            agentctl::profiles::execute(&args.command[1], &args.command[2..])
        }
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
