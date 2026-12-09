use super::super::*;

pub(crate) fn run(args: &Args) -> Result<i32> {
    match args.command.get(1).map(String::as_str) {
        Some("list") if args.command.len() == 2 => {
            emit(
                args,
                "workspace list",
                json!({"workspaces": workspace::list()?}),
                0,
            );
            Ok(0)
        }
        Some("info") if args.command.len() == 2 => {
            emit(
                args,
                "workspace info",
                json!({"workspace": selected(args)?}),
                0,
            );
            Ok(0)
        }
        _ => Err(err(
            2,
            "Use 'agentctl workspace list' or 'agentctl workspace info'.",
        )),
    }
}
