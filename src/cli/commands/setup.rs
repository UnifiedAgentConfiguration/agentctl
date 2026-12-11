use super::super::*;

fn already_connected(workspace: &workspace::Workspace) -> agentctl::AppError {
    err(
        10,
        format!(
            "Warning: Workspace '{}' is already connected to {}. Setup was cancelled. Run 'agentctl update' to apply changes.",
            workspace.project_id,
            workspace.target_root.as_ref().expect("connected target").display()
        ),
    )
}

pub(crate) fn run(args: &Args) -> Result<i32> {
    let mut root = None;
    let mut target = None;
    let mut dry_run = false;
    let mut values = args.command[1..].iter();
    while let Some(value) = values.next() {
        match value.as_str() {
            "--target" => {
                target = Some(PathBuf::from(
                    values
                        .next()
                        .ok_or_else(|| err(2, "--target needs a path"))?,
                ))
            }
            "--dry-run" => dry_run = true,
            other if other.starts_with('-') => {
                return Err(err(
                    2,
                    format!("Unknown setup option '{other}'. Use --target DIR or --dry-run."),
                ))
            }
            other if root.is_none() => root = Some(PathBuf::from(other)),
            _ => {
                return Err(err(
                    2,
                    "Usage: agentctl setup [PROJECT_CONFIG_DIR] [--target PROJECT_REPOSITORY_DIR] [--dry-run]",
                ))
            }
        }
    }
    let root = root
        .or_else(|| selected().ok().map(|workspace| workspace.config_root))
        .unwrap_or(cwd()?);
    if root.is_dir() {
        if let Some(registered) = workspace::get(&root)? {
            if registered.target_root.is_some() {
                return Err(already_connected(&registered));
            }
        }
    }
    detail(
        args,
        format!(
            "Reading private project configuration from {}",
            root.display()
        ),
    );
    let config = config::load(&root)?;
    detail(
        args,
        format!(
            "Project '{}' ({}) declares repository {} and {} project path(s)",
            config.manifest.name,
            config.manifest.id,
            config.manifest.project.repository.source,
            config.manifest.project.paths.len()
        ),
    );
    let old = workspace::preview(&config.root)?;
    if old.target_root.is_some() {
        return Err(already_connected(&old));
    }
    if args.json && target.is_none() {
        return Err(err(2, "JSON setup requires --target PROJECT_REPOSITORY_DIR; interactive prompts cannot be represented in JSON output."));
    }
    let target = match target {
        Some(path) => path,
        None => console::browse_target(&config.root, &config::repository_source(&config)?)?,
    };
    let (target, mut changes) = if dry_run {
        if !target.exists() {
            return Err(err(11, format!("Dry run cannot inspect a checkout that does not exist: {}. Create it first or run setup without --dry-run to clone it.", target.display())));
        }
        (config::canonical(&target)?, Vec::new())
    } else {
        project::checkout::ensure_checkout(&target, &config::repository_source(&config)?)?
    };
    detail(args, format!("Using code checkout {}", target.display()));
    if !dry_run && !args.json && console::is_interactive() {
        changes.extend(agentctl::profiles::configure(&config)?);
    }
    let mut progress = if !args.json && !args.quiet {
        console::tui::Progress::start(
            "SETUP",
            &config.manifest.id,
            if dry_run {
                &[
                    "Preview managed files",
                    "Preview marketplaces and plugins",
                    "Summarize preview",
                ]
            } else {
                &[
                    "Reconcile managed files",
                    "Prepare agent homes and marketplaces",
                    "Verify workspace",
                ]
            },
        )?
    } else {
        None
    };
    let (new, link_changes) = workspace::setup(&old, &target, dry_run)?;
    changes.extend(link_changes);
    if let Some(view) = &mut progress {
        view.note(format!("{} managed changes", changes.len()))?;
        view.advance()?;
    }
    if dry_run {
        for entry in config
            .manifest
            .marketplaces
            .iter()
            .filter(|entry| entry.plugin_enabled())
        {
            changes.push(format!(
                "Would register or verify native Marketplace source '{}' for {}",
                entry.source,
                target.display(),
            ));
        }
        for entry in config
            .manifest
            .marketplaces
            .iter()
            .filter(|entry| entry.agentctl)
        {
            changes.push(format!(
                "Would merge agent defaults from Marketplace '{}' into local agent homes",
                entry.source
            ));
        }
        for plugin in &config.manifest.project.plugins {
            changes.push(format!(
                "Would install or verify project-wide plugin '{}'",
                plugin.id
            ));
        }
        if let Some(view) = &mut progress {
            view.note(format!("{} planned changes", changes.len()))?;
            view.advance()?;
        }
    } else {
        detail(
            args,
            "Preparing isolated agent homes, marketplaces, and configured plugins",
        );
        changes.extend(runtime::prepare_workspace(&new, &config, false)?);
        if let Some(view) = &mut progress {
            view.note("Agent homes and marketplaces prepared")?;
            view.advance()?;
        }
        let (checks, code) = workspace::doctor_installed(&new)?;
        if code != 0 {
            return Err(err(code, format!("Setup completed with diagnostic failures: {}. Run 'agentctl doctor' for details, then 'agentctl update' to retry managed repairs.",
                    checks.iter().filter(|c| c.status == "FAIL").map(|c| c.id.as_str()).collect::<Vec<_>>().join(", "))));
        }
        detail(
            args,
            format!("Validated {} diagnostic checks", checks.len()),
        );
        if let Some(view) = &mut progress {
            view.note(format!("{} diagnostic checks passed", checks.len()))?;
        }
    }
    if let Some(view) = &mut progress {
        view.complete()?;
    }
    drop(progress);
    emit(
        args,
        "setup",
        json!({"workspace": new.project_id, "target": new.target_root,
                "dryRun": dry_run, "changes": changes}),
        0,
    );
    Ok(0)
}
