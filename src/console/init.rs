use super::input::{ask, ask_default, is_interactive};
use crate::config::{git_source, safe_relative};
use crate::Result;

pub struct InitAnswers {
    pub id: String,
    pub name: String,
    pub repository: String,
    pub agents: Vec<String>,
    pub specification_type: String,
    pub specification_path: String,
    pub modules: Vec<String>,
}

pub fn collect_init_answers(
    default_id: &str,
    default_name: &str,
    interactive: bool,
) -> Result<InitAnswers> {
    let mut answers = InitAnswers {
        id: default_id.to_string(),
        name: default_name.to_string(),
        repository: String::new(),
        agents: vec!["codex".into(), "claude-code".into()],
        specification_type: "openspec".into(),
        specification_path: "openspec".into(),
        modules: Vec::new(),
    };
    if !interactive || !is_interactive() {
        return Ok(answers);
    }
    println!("Create private project configuration. Press Enter to accept a default; the repository may be filled in later.");
    loop {
        let id = ask_default("Project ID", &answers.id)?;
        if !id.is_empty()
            && id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            answers.id = id;
            break;
        }
        println!("Use lowercase letters, digits, and hyphens for the project ID.");
    }
    loop {
        let name = ask_default("Project name", &answers.name)?;
        if !name.trim().is_empty() {
            answers.name = name;
            break;
        }
        println!("Project name cannot be empty.");
    }
    loop {
        let repo = ask("Git repository URL (optional for now): ")?;
        if repo.is_empty() || git_source(&repo).is_ok() {
            answers.repository = repo;
            break;
        }
        println!("Invalid Git source. Use owner/repo, https://host/path/repo.git, or git@host:path/repo.git.");
    }
    loop {
        let agents = ask_default("Agents (both, codex, claude)", "both")?;
        answers.agents = match agents.to_ascii_lowercase().as_str() {
            "both" => vec!["codex".into(), "claude-code".into()],
            "codex" => vec!["codex".into()],
            "claude" | "claude-code" => vec!["claude-code".into()],
            _ => {
                println!("Choose both, codex, or claude.");
                continue;
            }
        };
        break;
    }
    loop {
        let system = ask_default("Specification system (openspec, speckit)", "openspec")?;
        match system.to_ascii_lowercase().as_str() {
            "openspec" => {
                answers.specification_type = "openspec".into();
                answers.specification_path = "openspec".into();
                break;
            }
            "speckit" => {
                answers.specification_type = "speckit".into();
                answers.specification_path = ".specify".into();
                break;
            }
            _ => println!("Choose openspec or speckit."),
        }
    }
    loop {
        let modules = ask("Module directories relative to the code repository root (comma-separated; empty for a root project): ")?;
        if modules.is_empty() {
            break;
        }
        let paths: Vec<String> = modules.split(',').map(|s| s.trim().to_string()).collect();
        if paths
            .iter()
            .any(|path| path.is_empty() || safe_relative(path, "module path").is_err())
        {
            println!(
                "Use nonempty relative paths inside the code repository, separated by commas."
            );
            continue;
        }
        if paths
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            != paths.len()
        {
            println!("Module paths must be unique.");
            continue;
        }
        answers.modules = paths;
        break;
    }
    Ok(answers)
}
