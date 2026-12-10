use super::format::{self, Tone};
use super::input::{ask, ask_default, is_interactive};
use crate::config::{git_source, safe_relative};
use crate::Result;

pub struct InitAnswers {
    pub id: String,
    pub name: String,
    pub repository_type: String,
    pub repository: String,
    pub agents: Vec<String>,
    pub specification_type: String,
    pub specification_path: String,
    pub paths: Vec<String>,
}

pub fn collect_init_answers(
    default_id: &str,
    default_name: &str,
    interactive: bool,
) -> Result<InitAnswers> {
    let mut answers = InitAnswers {
        id: default_id.to_string(),
        name: default_name.to_string(),
        repository_type: "github".into(),
        repository: String::new(),
        agents: vec!["codex".into(), "claude-code".into()],
        specification_type: "openspec".into(),
        specification_path: "openspec".into(),
        paths: Vec::new(),
    };
    if !interactive || !is_interactive() {
        return Ok(answers);
    }
    format::heading("New private project");
    println!(
        "  {}\n",
        format::paint(
            "Press Enter to accept a default. You can fill in the repository later.",
            Tone::Muted,
            false
        )
    );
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
        format::warning("Use lowercase letters, digits, and hyphens for the project ID.");
    }
    loop {
        let name = ask_default("Project name", &answers.name)?;
        if !name.trim().is_empty() {
            answers.name = name;
            break;
        }
        format::warning("Project name cannot be empty.");
    }
    loop {
        let kind = ask_default("Repository type (github, remote, local)", "github")?;
        if matches!(kind.as_str(), "github" | "remote" | "local") {
            answers.repository_type = kind;
            break;
        }
        format::warning("Choose github, remote, or local.");
    }
    loop {
        let repo = ask("Repository source (optional for now): ")?;
        let valid = if repo.is_empty() {
            true
        } else if answers.repository_type == "local" {
            repo.trim() == repo && !repo.chars().any(char::is_control)
        } else if let Ok(parsed) = git_source(&repo) {
            let shorthand = !parsed.source.contains("://") && !parsed.source.starts_with("git@");
            shorthand == (answers.repository_type == "github")
        } else {
            false
        };
        if valid {
            answers.repository = repo;
            break;
        }
        format::warning("Source does not match the repository type. Use owner/repo for github, a Git URL for remote, or a directory path for local.");
    }
    loop {
        let agents = ask_default("Agents (both, codex, claude)", "both")?;
        answers.agents = match agents.to_ascii_lowercase().as_str() {
            "both" => vec!["codex".into(), "claude-code".into()],
            "codex" => vec!["codex".into()],
            "claude" | "claude-code" => vec!["claude-code".into()],
            _ => {
                format::warning("Choose both, codex, or claude.");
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
            _ => format::warning("Choose openspec or speckit."),
        }
    }
    loop {
        let input = ask("Project paths relative to the code repository root (comma-separated; empty for a root project): ")?;
        if input.is_empty() {
            break;
        }
        let paths: Vec<String> = input.split(',').map(|s| s.trim().to_string()).collect();
        if paths
            .iter()
            .any(|path| path.is_empty() || safe_relative(path, "project path").is_err())
        {
            format::warning(
                "Use nonempty relative paths inside the code repository, separated by commas.",
            );
            continue;
        }
        if paths
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            != paths.len()
        {
            format::warning("Project paths must be unique.");
            continue;
        }
        answers.paths = paths;
        break;
    }
    Ok(answers)
}
