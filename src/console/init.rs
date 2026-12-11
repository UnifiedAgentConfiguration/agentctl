use super::format::{self, Tone};
use super::input::{ask, ask_default, is_interactive};
use super::picker::select;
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
    pub marketplaces: Vec<MarketplaceAnswer>,
}

pub struct MarketplaceAnswer {
    pub source_type: String,
    pub source: String,
    pub reference: Option<String>,
    pub agentctl: bool,
    pub plugins: bool,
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
        marketplaces: Vec::new(),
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
    let repository_types = [
        "github — owner/repo",
        "remote — Git URL",
        "local — directory",
    ];
    answers.repository_type = ["github", "remote", "local"][select(
        "Repository source type",
        &repository_types.map(str::to_owned),
        false,
    )?[0]]
        .into();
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
        let rows = ["codex", "claude-code"].map(str::to_owned);
        let choices = select("Select coding agents (Space toggles)", &rows, true)?;
        if !choices.is_empty() {
            answers.agents = choices
                .into_iter()
                .map(|index| rows[index].clone())
                .collect();
            break;
        }
        format::warning("Select at least one agent.");
    }
    let systems = ["openspec", "speckit"].map(str::to_owned);
    match select("Specification system", &systems, false)?[0] {
        0 => {
            answers.specification_type = "openspec".into();
            answers.specification_path = "openspec".into();
        }
        _ => {
            answers.specification_type = "speckit".into();
            answers.specification_path = ".specify".into();
        }
    }
    loop {
        let actions =
            ["Add a marketplace", "Continue without another marketplace"].map(str::to_owned);
        if select("Marketplace registration", &actions, false)?[0] == 1 {
            break;
        }
        let kinds = [
            "github — owner/repo",
            "remote — Git URL",
            "local — directory",
        ]
        .map(str::to_owned);
        let source_type = ["github", "remote", "local"]
            [select("Marketplace source type", &kinds, false)?[0]]
            .to_owned();
        let source = loop {
            let value = ask("Marketplace source: ")?;
            let valid = if source_type == "local" {
                !value.is_empty() && !value.chars().any(char::is_control)
            } else if let Ok(parsed) = git_source(&value) {
                let shorthand =
                    !parsed.source.contains("://") && !parsed.source.starts_with("git@");
                shorthand == (source_type == "github")
            } else {
                false
            };
            if valid {
                break value;
            }
            format::warning(
                "Use owner/repo, a Git URL, or a local directory matching the selected type.",
            );
        };
        let reference = if source_type == "local" {
            None
        } else {
            let value = ask("Git branch, tag, or commit (empty for default): ")?;
            (!value.is_empty()).then_some(value)
        };
        let options = [
            "Plugins and .agentctl profiles",
            "Plugins only",
            ".agentctl profiles only",
        ]
        .map(str::to_owned);
        let capability = select("Marketplace capabilities", &options, false)?[0];
        answers.marketplaces.push(MarketplaceAnswer {
            source_type,
            source,
            reference,
            agentctl: capability != 1,
            plugins: capability != 2,
        });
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
