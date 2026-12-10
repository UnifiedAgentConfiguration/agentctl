use super::super::*;
use super::{workspace_selector, workspace_shell};

fn shell_arg(args: &Args, start: usize) -> Result<(Vec<&str>, workspace_shell::Shell)> {
    let tail = &args.command[start..];
    let Some(index) = tail.iter().position(|part| part == "--shell") else {
        return Err(err(2, "Workspace load and unload need shell integration. Run 'agentctl workspace shell-init' for setup instructions."));
    };
    if index + 2 != tail.len() {
        return Err(err(
            2,
            "Usage: agentctl workspace load [NAME] --shell bash|zsh|powershell",
        ));
    }
    let shell = workspace_shell::Shell::parse(&tail[index + 1])?;
    Ok((tail[..index].iter().map(String::as_str).collect(), shell))
}

fn load(args: &Args) -> Result<i32> {
    if args.json {
        return Err(err(2, "Workspace load emits shell commands. Use the shell-init integration instead of --json."));
    }
    let (names, shell) = shell_arg(args, 2)?;
    if names.len() > 1 {
        return Err(err(2, "Usage: agentctl workspace load [NAME]"));
    }
    let mut entries = workspace::list()?
        .into_iter()
        .filter(|entry| entry.target_root.is_some())
        .filter(|entry| {
            workspace::path_status(entry)
                .is_ok_and(|status| status.private_exists && status.checkout_exists == Some(true))
        })
        .collect::<Vec<_>>();
    let current_id = std::env::var("AGENTCTL_WORKSPACE_ID").ok();
    let current_dir = cwd().ok().and_then(|path| config::canonical(&path).ok());
    entries.sort_by_key(|entry| {
        let current = current_id.as_deref() == Some(&entry.id)
            || (current_id.is_none()
                && current_dir.as_ref().is_some_and(|path| {
                    path.starts_with(&entry.config_root)
                        || entry
                            .target_root
                            .as_ref()
                            .is_some_and(|root| path.starts_with(root))
                }));
        (
            !current,
            entry.project_id.to_lowercase(),
            entry.config_root.clone(),
        )
    });
    if entries.is_empty() {
        return Err(err(
            10,
            "No loadable workspaces found. Run 'agentctl workspace list' to inspect registrations.",
        ));
    }
    let selected = match names.first() {
        Some(name) => {
            let matches = entries
                .iter()
                .filter(|entry| entry.project_id == *name || entry.id == *name)
                .collect::<Vec<_>>();
            match matches.as_slice() {
                [entry] => *entry,
                [] => return Err(err(10, format!("Workspace '{name}' is not loadable. Run 'agentctl workspace list'."))),
                _ => return Err(err(10, format!("Workspace name '{name}' is ambiguous. Use its ID from 'agentctl workspace list'."))),
            }
        }
        None => &entries[workspace_selector::pick(&entries)?],
    };
    let config = config::load(&selected.config_root)?;
    let checkout = selected.target_root.as_ref().expect("loadable checkout");
    print!(
        "{}",
        workspace_shell::load(shell, selected, &config, checkout)?
    );
    Ok(0)
}

fn unload(args: &Args) -> Result<i32> {
    if args.json {
        return Err(err(2, "Workspace unload emits shell commands. Use the shell-init integration instead of --json."));
    }
    let (names, shell) = shell_arg(args, 2)?;
    if !names.is_empty() {
        return Err(err(2, "Usage: agentctl workspace unload"));
    }
    print!("{}", workspace_shell::unload(shell)?);
    Ok(0)
}

pub(crate) fn run(args: &Args) -> Result<i32> {
    match args.command.get(1).map(String::as_str) {
        Some("shell-init") if args.command.len() == 2 && !args.json => {
            print!("{}", workspace_shell::instructions());
            Ok(0)
        }
        Some("shell-init") if args.command.len() == 3 && !args.json => {
            let shell = workspace_shell::Shell::parse(&args.command[2])?;
            print!("{}", workspace_shell::init(shell));
            Ok(0)
        }
        Some("load") => load(args),
        Some("unload") => unload(args),
        Some("list") if args.command.len() == 2 => {
            let entries = workspace::list()?
                .into_iter()
                .map(|entry| {
                    let status = workspace::path_status(&entry)?;
                    let mut value = serde_json::to_value(entry)
                        .map_err(|error| err(1, format!("Cannot serialize workspace: {error}")))?;
                    value.as_object_mut().expect("workspace object").extend(
                        serde_json::to_value(status)
                            .expect("path status object")
                            .as_object()
                            .expect("path status object")
                            .clone(),
                    );
                    Ok(value)
                })
                .collect::<Result<Vec<_>>>()?;
            emit(args, "workspace list", json!({"workspaces": entries}), 0);
            Ok(0)
        }
        Some("cleanup")
            if args.command.len() == 2
                || (args.command.len() == 3 && args.command[2] == "--dry-run") =>
        {
            let dry_run = args.command.len() == 3;
            let removed = workspace::cleanup(dry_run)?;
            let changes = removed
                .iter()
                .map(|entry| {
                    let action = if dry_run { "Would remove" } else { "Removed" };
                    format!(
                        "{action} stale workspace registration '{}' (private: {}; checkout: {})",
                        entry.project_id,
                        entry.config_root.display(),
                        entry
                            .target_root
                            .as_ref()
                            .map(|path| path.display().to_string())
                            .unwrap_or_else(|| "not set up".to_owned())
                    )
                })
                .collect::<Vec<_>>();
            emit(
                args,
                "workspace cleanup",
                json!({"dryRun": dry_run, "changes": changes, "workspaces": removed}),
                0,
            );
            Ok(0)
        }
        Some("info") if args.command.len() == 2 => {
            let current = selected()?;
            let declared = config::load(&current.config_root)
                .ok()
                .map(|config| config.manifest.agents);
            let agents = ["codex", "claude"]
                .into_iter()
                .map(|native| {
                    let configured = declared.as_ref().map(|agents| {
                        agents.iter().any(|agent| {
                            agent == native || (native == "claude" && agent == "claude-code")
                        })
                    });
                    json!({"id": native, "configured": configured,
                        "executable": find_executable(native)})
                })
                .collect::<Vec<_>>();
            emit(
                args,
                "workspace info",
                json!({"workspace": current, "agents": agents}),
                0,
            );
            Ok(0)
        }
        _ => Err(err(
            2,
            "Use 'agentctl workspace list|info|cleanup|load|unload|shell-init'.",
        )),
    }
}
