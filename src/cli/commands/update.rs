use super::super::*;

pub(crate) fn run(args: &Args) -> Result<i32> {
    let mut dry_run = false;
    let mut private = None;
    let mut target_arg = None;
    let mut values = args.command[1..].iter();
    while let Some(value) = values.next() {
        match value.as_str() {
            "--dry-run" => dry_run = true,
            "--target" => {
                target_arg = Some(PathBuf::from(
                    values
                        .next()
                        .ok_or_else(|| err(2, "--target needs a path"))?,
                ))
            }
            value if value.starts_with('-') => {
                return Err(err(2, format!("Unknown update option {value}")))
            }
            value if private.is_none() => private = Some(PathBuf::from(value)),
            _ => {
                return Err(err(
                    2,
                    "Usage: agentctl update [PROJECT_CONFIG_DIR] [--target PROJECT_REPOSITORY_DIR] [--dry-run]",
                ))
            }
        }
    }
    let registered = if private.is_none() {
        selected().ok()
    } else {
        None
    };
    let private = private
        .or_else(|| registered.as_ref().map(|w| w.config_root.clone()))
        .unwrap_or(cwd()?);
    let config = config::load(&private)?;
    let target_arg = target_arg.or_else(|| registered.as_ref().and_then(|w| w.target_root.clone()));
    if args.json && target_arg.is_none() {
        return Err(err(
            2,
            "JSON update requires a registered workspace or --target PROJECT_REPOSITORY_DIR.",
        ));
    }
    let target = match target_arg {
        Some(path) => path,
        None => console::browse_target(&config.root, &config::repository_source(&config)?)?,
    };
    let (target, mut changes) = if dry_run {
        if !target.exists() {
            return Err(err(11, "Update dry run requires an existing checkout."));
        }
        (config::canonical(&target)?, Vec::new())
    } else {
        project::checkout::ensure_checkout(&target, &config::repository_source(&config)?)?
    };
    detail(
        args,
        format!(
            "Updating checkout {} from {}",
            target.display(),
            config.root.display()
        ),
    );
    let current = workspace::preview(&config.root)?;
    let (updated, copy_changes) = workspace::setup(&current, &target, dry_run)?;
    changes.extend(copy_changes);
    if dry_run {
        for marketplace in config
            .manifest
            .marketplaces
            .iter()
            .filter(|entry| entry.plugins)
        {
            changes.push(format!(
                "Would reconcile native Marketplace source '{}' for {} (refresh unpinned Git registrations)",
                marketplace.source,
                target.display()
            ));
        }
        for marketplace in config
            .manifest
            .marketplaces
            .iter()
            .filter(|entry| entry.agentctl)
        {
            changes.push(format!(
                "Would merge agent defaults from Marketplace '{}' into local agent homes",
                marketplace.source
            ));
        }
        for plugin in &config.manifest.project.plugins {
            changes.push(format!(
                "Would install or verify project-wide plugin '{}'",
                plugin.id
            ));
        }
    } else {
        changes.extend(runtime::prepare_workspace(&updated, &config, true)?);
        let (checks, code) = workspace::doctor_installed(&updated)?;
        if code != 0 {
            return Err(err(code, format!("Update completed with diagnostic failures: {}. Run 'agentctl doctor' for details.",
                checks.iter().filter(|check| check.status == "FAIL").map(|check| check.id.as_str()).collect::<Vec<_>>().join(", "))));
        }
        detail(
            args,
            format!("Validated {} diagnostic checks", checks.len()),
        );
    }
    emit(
        args,
        "update",
        json!({"workspace": updated.project_id, "target": updated.target_root,
        "dryRun": dry_run, "changes": changes}),
        0,
    );
    Ok(0)
}
