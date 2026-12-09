use super::super::*;

pub(crate) fn run(args: &Args) -> Result<i32> {
    if args.command.len() != 1 {
        return Err(err(2, "Usage: agentctl status"));
    }
    emit(args, "status", json!({"workspace": selected(args)?}), 0);
    Ok(0)
}
