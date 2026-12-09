use super::super::*;

pub(crate) fn run(args: &Args) -> Result<i32> {
    if args.command.len() != 1 {
        return Err(err(2, "Usage: agentctl doctor"));
    }
    let workspace = selected(args)?;
    let (checks, code) = workspace::doctor(&workspace)?;
    emit(
        args,
        "doctor",
        json!({"workspace": workspace.project_id,
                "status": if code == 0 { "valid" } else { "drift" }, "checks": checks}),
        code,
    );
    Ok(code)
}
