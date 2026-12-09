use super::super::*;

pub(crate) fn run(args: &Args) -> Result<i32> {
    let agent = args.command.get(1).ok_or_else(|| {
        err(
            2,
            "Usage: agentctl start <codex|claude> [native arguments...]",
        )
    })?;
    let invocation = cwd()?;
    let (root, reason) = project::checkout::project_root(&invocation)?;
    detail(
        args,
        format!("Selected project root {} via {reason}", root.display()),
    );
    let workspace = match workspace::discover(args.workspace.as_deref(), &root) {
        Ok(value) => Some(value),
        Err(error)
            if args.workspace.is_none()
                && error.message == "No workspace associated with this directory" =>
        {
            None
        }
        Err(error) => return Err(error),
    };
    runtime::launch(
        agent,
        &args.command[2..],
        &root,
        &invocation,
        workspace.as_ref(),
        !args.quiet && !args.json,
    )
}
