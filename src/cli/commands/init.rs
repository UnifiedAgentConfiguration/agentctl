use super::super::*;

pub(crate) fn run(args: &Args) -> Result<i32> {
    if args.command.len() > 2 {
        return Err(err(2, "Usage: agentctl init [PROJECT_CONFIG_DIR]"));
    }
    let root = private_arg(args, 1)?;
    detail(
        args,
        format!("Creating a private project template in {}", root.display()),
    );
    let (root, mut changes) = project::template::init(&root, !args.json)?;
    changes.push("Next: run 'agentctl config [PROJECT_CONFIG_DIR]' to set marketplaces, project paths, and other settings.".into());
    emit(
        args,
        "init",
        json!({"directory": root, "changes": changes}),
        0,
    );
    Ok(0)
}
