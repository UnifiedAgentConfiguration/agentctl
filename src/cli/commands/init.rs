use super::super::*;

pub(crate) fn run(args: &Args) -> Result<i32> {
    if args.command.len() > 2 {
        return Err(err(2, "Usage: agentctl init [PRIVATE_DIR]"));
    }
    let root = private_arg(args, 1)?;
    detail(
        args,
        format!("Creating a private project template in {}", root.display()),
    );
    let mut changes = project::template::init(&root, !args.json)?;
    changes.push("Next: review project.yaml, set project.repository.source if empty, then run 'agentctl setup [PRIVATE_DIR]'.".into());
    emit(
        args,
        "init",
        json!({"directory": root, "changes": changes}),
        0,
    );
    Ok(0)
}
