use super::super::*;

pub(crate) fn run(args: &Args) -> Result<i32> {
    if args.command.len() > 2 {
        return Err(err(2, "Usage: agentctl init [PROJECT_CONFIG_DIR]"));
    }
    let root = if args.command.len() == 1 && !args.json && console::is_interactive() {
        console::browse_private(&cwd()?)?
    } else {
        private_arg(args, 1)?
    };
    detail(
        args,
        format!("Creating a private project template in {}", root.display()),
    );
    let mut changes = project::template::init(&root, !args.json)?;
    changes.push("Next: review project.yaml, set project.repository.source if empty, then run 'agentctl setup [PROJECT_CONFIG_DIR]'.".into());
    emit(
        args,
        "init",
        json!({"directory": root, "changes": changes}),
        0,
    );
    Ok(0)
}
