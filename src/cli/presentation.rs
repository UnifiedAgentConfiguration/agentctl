use super::Args;
use agentctl::console::format::{self, Tone};
use agentctl::AppError;
use serde_json::{json, Value};

pub(super) fn detail(args: &Args, message: impl AsRef<str>) {
    if !args.json && !args.quiet && !agentctl::console::tui::active() {
        format::info(message);
    }
}

pub(super) fn emit(args: &Args, command: &str, data: Value, code: i32) {
    if args.json {
        let mut result = json!({"schemaVersion": "1.0.0", "command": command, "exitCode": code});
        result
            .as_object_mut()
            .expect("object")
            .extend(data.as_object().expect("object").clone());
        println!(
            "{}",
            serde_json::to_string_pretty(&result).expect("serialize output")
        );
        return;
    }
    if args.quiet {
        return;
    }
    match command {
        "init" | "config" | "setup" | "update" | "workspace cleanup" => changes(command, &data),
        "doctor" => doctor(&data),
        "workspace info" => workspace(&data),
        "workspace list" => workspace_list(&data),
        _ => println!(
            "{}",
            serde_json::to_string_pretty(&data).expect("serialize output")
        ),
    }
}

fn changes(command: &str, data: &Value) {
    let title = match (command, data["dryRun"].as_bool()) {
        ("init", _) => "Private project initialized",
        ("config", _) => "Project configuration saved",
        ("setup", Some(true)) => "Workspace setup preview",
        ("update", Some(true)) => "Workspace update preview",
        ("update", _) => "Workspace update complete",
        ("workspace cleanup", Some(true)) => "Workspace cleanup preview",
        ("workspace cleanup", _) => "Workspace cleanup complete",
        _ => "Workspace setup complete",
    };
    format::heading(title);
    if let Some(directory) = data["directory"].as_str().or(data["target"].as_str()) {
        format::labeled("Location", directory, false);
    }
    println!();
    let changes = data["changes"].as_array().expect("changes");
    if changes.is_empty() {
        format::success("Already up to date.");
    }
    for change in changes {
        let value = change.as_str().unwrap_or("");
        if value.starts_with("Would ") || value.starts_with("Skipped ") {
            format::warning(value);
        } else if let Some(next) = value.strip_prefix("Next: ") {
            println!();
            format::labeled("Next", next, false);
        } else if let Some(link) = value.strip_prefix("link ") {
            format::success(format!("Linked {link}"));
        } else if let Some(path) = value.strip_prefix("exclude ") {
            format::success(format!("Added Git exclusion {path}"));
        } else {
            format::success(value);
        }
    }
    println!();
}

fn doctor(data: &Value) {
    format::heading("Workspace diagnostics");
    format::labeled(
        "Workspace",
        data["workspace"].as_str().unwrap_or("unknown"),
        false,
    );
    println!();
    let checks = data["checks"].as_array().expect("checks");
    let mut failures = 0;
    for check in checks {
        let status = check["status"].as_str().unwrap_or("?");
        if status == "FAIL" {
            failures += 1;
        }
        let tone = match status {
            "PASS" => Tone::Success,
            "SKIP" => Tone::Warning,
            _ => Tone::Error,
        };
        println!(
            "  {}  {}",
            format::paint(status, tone, false),
            check["id"].as_str().unwrap_or("?")
        );
        if status != "PASS" {
            println!("        {}", check["message"].as_str().unwrap_or(""));
        }
    }
    println!();
    format::labeled(
        "Checks",
        &format!("{} total, {failures} failed", checks.len()),
        false,
    );
    let valid = data["status"].as_str() == Some("valid");
    let result = if valid {
        "Workspace is valid"
    } else {
        "Workspace needs attention"
    };
    println!(
        "  {}",
        format::paint(
            result,
            if valid { Tone::Success } else { Tone::Error },
            false
        )
    );
    println!();
}

fn workspace(data: &Value) {
    format::heading("Workspace");
    let value = &data["workspace"];
    for (label, key) in [
        ("Project", "projectId"),
        ("Config Dir", "configRoot"),
        ("Repository", "repositorySource"),
        ("Target Dir", "targetRoot"),
    ] {
        if let Some(text) = value[key].as_str() {
            format::labeled(label, text, false);
        }
    }
    if let Some(roots) = value["projectRoots"].as_array() {
        format::labeled("Paths", &roots.len().saturating_sub(1).to_string(), false);
    }
    if let Some(agents) = data["agents"].as_array() {
        format::heading("Native agents");
        for agent in agents {
            let name = agent["id"].as_str().unwrap_or("unknown");
            let configured = match agent["configured"].as_bool() {
                Some(true) => "configured",
                Some(false) => "not configured",
                None => "configuration unavailable",
            };
            let executable = agent["executable"].as_str().unwrap_or("not found on PATH");
            format::labeled(name, &format!("{configured}; {executable}"), false);
        }
    }
    println!();
}

fn workspace_list(data: &Value) {
    format::heading("Registered workspaces");
    let entries = data["workspaces"].as_array().expect("workspaces");
    if entries.is_empty() {
        format::warning("No workspaces registered. Run 'agentctl setup' to register one.");
    }
    for entry in entries {
        let name = entry["projectId"].as_str().unwrap_or("unknown");
        let private = entry["configRoot"].as_str().unwrap_or("unknown");
        let target = entry["targetRoot"].as_str().unwrap_or("not set up");
        format::success(name);
        format::labeled("ID", entry["id"].as_str().unwrap_or("unknown"), false);
        format::labeled("Private", private, false);
        if entry["privateExists"] == false {
            format::warning("Private directory is missing");
        }
        format::labeled("Checkout", target, false);
        if entry["checkoutExists"] == false {
            format::warning("Checkout directory is missing");
        }
    }
    println!();
}

pub(super) fn error(error: &AppError, command: Option<&str>, json_mode: bool) {
    if json_mode {
        let mut result = json!({
            "schemaVersion": "1.0.0",
            "command": command,
            "exitCode": error.code,
            "status": "error",
            "message": error.message,
            "title": format::error_title(error, command),
        });
        if let Some(context) = &error.context {
            result.as_object_mut().expect("object").insert(
                "context".into(),
                serde_json::to_value(context).expect("serialize error context"),
            );
        }
        println!("{result}");
    } else {
        format::render_error(error, command);
    }
}
