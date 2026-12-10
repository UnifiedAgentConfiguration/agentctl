use super::format;
use crate::{err, Result};
use std::io::{self, IsTerminal, Write};

pub fn is_interactive() -> bool {
    io::stdin().is_terminal() && io::stdout().is_terminal()
}

pub fn ask(message: &str) -> Result<String> {
    print!("{}", format::prompt(message));
    io::stdout()
        .flush()
        .map_err(|e| err(2, format!("Cannot write prompt: {e}")))?;
    let mut answer = String::new();
    io::stdin()
        .read_line(&mut answer)
        .map_err(|e| err(2, format!("Cannot read terminal input: {e}")))?;
    if answer.is_empty() {
        return Err(err(
            2,
            "Input stream closed. Rerun with explicit command arguments in a noninteractive shell.",
        ));
    }
    Ok(answer.trim().to_string())
}

pub fn ask_default(label: &str, default: &str) -> Result<String> {
    let answer = ask(&format!("{label} [{default}]: "))?;
    Ok(if answer.is_empty() {
        default.to_string()
    } else {
        answer
    })
}
