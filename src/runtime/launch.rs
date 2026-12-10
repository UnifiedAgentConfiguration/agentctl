use super::home::{claude_home_clean, ensure_home};
use super::marketplaces::sync_marketplaces;
use super::plugins::{path_for, sync_plugins};
use crate::config::{canonical, Config, SpecSystem};
use crate::workspace::{self, Workspace};
use crate::{err, Result};
use std::path::Path;
use std::process::Command;

pub fn prepare_workspace(workspace: &Workspace, config: &Config) -> Result<Vec<String>> {
    let root = workspace
        .target_root
        .as_ref()
        .ok_or_else(|| err(10, "Workspace has no code checkout. Run setup first."))?;
    let mut changes = Vec::new();
    for directory in &workspace.project_roots {
        for agent in &config.manifest.agents {
            let native = if agent == "claude-code" {
                "claude"
            } else {
                "codex"
            };
            ensure_home(native, directory)?;
            let (names, market_changes) = sync_marketplaces(native, directory, config)?;
            changes.extend(market_changes);
            changes.extend(sync_plugins(native, directory, root, config, &names)?);
        }
    }
    Ok(changes)
}

pub fn launch(
    agent: &str,
    args: &[String],
    project_root: &Path,
    invocation_dir: &Path,
    workspace: Option<&Workspace>,
    verbose: bool,
) -> Result<i32> {
    let native = match agent {
        "codex" => "codex",
        "claude" | "claude-code" => "claude",
        _ => {
            return Err(err(
                2,
                "Agent must be codex or claude. Example: agentctl start codex resume",
            ))
        }
    };
    let root = canonical(project_root)?;
    let invocation = canonical(invocation_dir)?;
    let mut config = None;
    if let Some(workspace) = workspace {
        if !workspace
            .target_root
            .as_ref()
            .is_some_and(|target| root == *target)
        {
            return Err(err(10, format!("Project root {} is not bound to the selected workspace. Run 'agentctl setup --target {}'.", root.display(), root.display())));
        }
        let loaded = crate::config::load(&workspace.config_root)?;
        if !loaded
            .manifest
            .agents
            .iter()
            .any(|a| a == agent || (native == "claude" && a == "claude-code"))
        {
            return Err(err(15, format!("Agent {native} is not declared in {}. Add it to agents in project.yaml and rerun setup.", loaded.root.display())));
        }
        prepare_workspace(workspace, &loaded)?;
        let (names, _) = sync_marketplaces(native, &invocation, &loaded)?;
        sync_plugins(native, &invocation, &root, &loaded, &names)?;
        let (_, code) = workspace::doctor(workspace)?;
        if code != 0 {
            return Err(err(code, "Managed workspace has drift. Run 'agentctl doctor' for failing checks, then rerun setup."));
        }
        config = Some(loaded);
    }
    let managed_home = ensure_home(native, &invocation)?;
    if native == "claude" && config.is_none() && managed_home.join("settings.json").exists() {
        return Err(err(15, format!("Unregistered Claude home {} contains settings.json. Remove it or register a private project that declares the required marketplace/plugins.", managed_home.display())));
    }
    if native == "claude"
        && config
            .as_ref()
            .is_some_and(|c| !claude_home_clean(&invocation, &root, c))
    {
        return Err(err(15, "Managed Claude home contains unexpected settings. Remove settings.json from the managed home and retry."));
    }
    let executable = crate::find_executable(native).ok_or_else(|| err(15, format!("Native {native} executable not found on PATH. Install it before running 'agentctl start {native}'.")))?;
    if verbose {
        crate::console::format::info(format!("Project root: {}", root.display()));
        crate::console::format::info(format!("Invocation directory: {}", invocation.display()));
        crate::console::format::info(format!("Managed {native} home: {}", managed_home.display()));
        crate::console::format::info(format!(
            "Passing {} argument(s) to native {native}",
            args.len()
        ));
        if config.is_none() {
            crate::console::format::info("No registered workspace; starting without project-specific marketplaces, plugins, or environment variables");
        }
    }
    let mut command = Command::new(executable);
    command
        .current_dir(&root)
        .env("PWD", &root)
        .env_remove("CODEX_HOME")
        .env_remove("CLAUDE_CONFIG_DIR");
    if let Some(config) = &config {
        for var in &config.manifest.project.environment_variables {
            command.env(&var.key, var.string_value()?);
        }
        if let Some(project_path) = path_for(config, &root, &invocation) {
            if verbose {
                crate::console::format::info(format!(
                    "Selected project path '{}'",
                    project_path.path
                ));
            }
            for var in &project_path.environment_variables {
                command.env(&var.key, var.string_value()?);
            }
        }
        if config.manifest.project.specification.system == SpecSystem::Speckit {
            command.env(
                "SPECIFY_INIT_DIR",
                config.spec_dir.parent().unwrap_or(&config.root),
            );
        }
    }
    if native == "codex" {
        command
            .env("CODEX_HOME", managed_home)
            .args(["--no-daemon", "--disable", "daemon_auto_start"])
            .args(args);
    } else {
        command
            .env("CLAUDE_CONFIG_DIR", managed_home)
            .env("ENABLE_CLAUDEAI_MCP_SERVERS", "false")
            .env("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1")
            .args(["--strict-mcp-config", "--setting-sources", "user"])
            .args(args);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let cause = command.exec();
        Err(err(
            1,
            format!("Cannot launch {native}: {cause}. Check the executable and permissions."),
        ))
    }
    #[cfg(windows)]
    {
        let status = command
            .status()
            .map_err(|e| err(1, format!("Cannot launch {native}: {e}")))?;
        Ok(status.code().unwrap_or(1))
    }
}
