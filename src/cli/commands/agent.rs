use super::super::*;

pub(crate) fn run(args: &Args) -> Result<i32> {
    let names: Vec<&str> = match args.command.as_slice() {
        [_, action] if action == "list" => vec!["codex", "claude"],
        [_, action, name]
            if action == "info" && matches!(name.as_str(), "codex" | "claude" | "claude-code") =>
        {
            vec![if name == "claude-code" {
                "claude"
            } else {
                name
            }]
        }
        _ => {
            return Err(err(
                2,
                "Use 'agentctl agent list' or 'agentctl agent info <codex|claude>'.",
            ))
        }
    };
    let agents: Vec<_> = names
        .into_iter()
        .map(|name| json!({"id": name, "executable": find_executable(name)}))
        .collect();
    emit(args, "agent", json!({"agents": agents}), 0);
    Ok(0)
}
