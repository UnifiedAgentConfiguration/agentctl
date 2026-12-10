use super::super::*;

pub(crate) fn run(args: &Args) -> Result<i32> {
    let dry_run = match args.command.as_slice() {
        [command] if command == "update" => false,
        [command, option] if command == "update" && option == "--dry-run" => true,
        _ => return Err(err(2, "Usage: agentctl update [--dry-run]")),
    };
    let current = selected()?;
    let target = current
        .target_root
        .as_ref()
        .ok_or_else(|| err(10, "Workspace has no code checkout. Run setup first."))?;
    detail(
        args,
        format!("Updating registered checkout {}", target.display()),
    );
    let config = config::load(&current.config_root)?;
    let (updated, mut changes) = workspace::setup(&current, target, dry_run)?;
    if dry_run {
        for marketplace in &config.manifest.marketplaces {
            changes.push(format!(
                "Would register or verify native Marketplace source '{}' for {}",
                marketplace.source,
                target.display()
            ));
        }
        for plugin in &config.manifest.project.plugins {
            changes.push(format!(
                "Would install or verify project-wide plugin '{}'",
                plugin.id
            ));
        }
    } else {
        changes.extend(runtime::prepare_workspace(&updated, &config)?);
        let (checks, code) = workspace::doctor(&updated)?;
        if code != 0 {
            return Err(err(
                code,
                format!(
                    "Update completed with diagnostic failures: {}. Run 'agentctl doctor' for details.",
                    checks
                        .iter()
                        .filter(|check| check.status == "FAIL")
                        .map(|check| check.id.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ));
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
