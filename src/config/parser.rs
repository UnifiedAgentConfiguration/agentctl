use super::diagnostics::ConfigSource;
use super::source::{canonical, git_source, private_path, safe_relative};
use super::types::*;
use super::version::valid_constraint;
use crate::{err, ErrorContext, Result};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn validate_vars(vars: &[EnvVar], location: &str, source: &ConfigSource<'_>) -> Result<()> {
    let mut keys = BTreeSet::new();
    for (index, var) in vars.iter().enumerate() {
        let mut chars = var.key.chars();
        if !matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
            || !chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
            || !keys.insert(&var.key)
        {
            return Err(source.issue(
                &format!("{location}[{index}].key"),
                &var.key,
                "a unique environment variable name starting with a letter or underscore",
                format!(
                    "Invalid or duplicate environment variable key '{}' in {location}",
                    var.key
                ),
                "Rename or remove the environment variable entry.",
            ));
        }
        var.string_value().map_err(|error| {
            source.issue(
                &format!("{location}[{index}].value"),
                format!("{:?}", var.value),
                "a string, number, or boolean",
                error.message,
                "Replace the value with a YAML scalar.",
            )
        })?;
    }
    Ok(())
}

fn validate_agent_scope(
    agents: &[String],
    declared: &[String],
    label: &str,
    field: &str,
    source: &ConfigSource<'_>,
) -> Result<()> {
    let mut seen = BTreeSet::new();
    for (index, agent) in agents.iter().enumerate() {
        if !declared.contains(agent) || !seen.insert(agent) {
            return Err(source.issue(
                &format!("{field}[{index}]"),
                agent,
                "a unique agent from the top-level agents list",
                format!("{label} names unsupported or duplicate agent '{agent}'"),
                "Use codex and/or claude-code, and avoid duplicate entries.",
            ));
        }
    }
    Ok(())
}

fn validate_plugins(
    plugins: &[Plugin],
    prefix: &str,
    scope: &str,
    agents: &[String],
    source: &ConfigSource<'_>,
) -> Result<()> {
    let mut scoped_ids = BTreeSet::new();
    for (index, plugin) in plugins.iter().enumerate() {
        let plugin_prefix = format!("{prefix}[{index}]");
        let mut parts = plugin.id.split('@');
        let name = parts.next().unwrap_or("");
        let marketplace = parts.next().unwrap_or("");
        if name.is_empty()
            || marketplace.is_empty()
            || parts.next().is_some()
            || plugin.id.chars().any(char::is_whitespace)
        {
            return Err(source.issue(
                &format!("{plugin_prefix}.id"),
                plugin.id.as_str(),
                "plugin@native-marketplace-name",
                format!(
                    "Plugin '{}' in {scope} must use the native selector plugin@marketplace in id.",
                    plugin.id
                ),
                "Find the marketplace name with the native plugin marketplace list command.",
            ));
        }
        validate_agent_scope(
            &plugin.agents,
            agents,
            &format!("Plugin {}", plugin.id),
            &format!("{plugin_prefix}.agents"),
            source,
        )?;
        let applicable = if plugin.agents.is_empty() {
            agents
        } else {
            &plugin.agents
        };
        for agent in applicable {
            if !scoped_ids.insert((plugin.id.as_str(), agent.as_str())) {
                return Err(source.issue(
                    &format!("{plugin_prefix}.id"),
                    plugin.id.as_str(),
                    "one declaration of a plugin per applicable agent",
                    format!("Plugin '{}' already applies to {agent}", plugin.id),
                    "Merge the plugin declarations or select disjoint agents.",
                ));
            }
        }
        if let Some(version) = &plugin.version {
            if !valid_constraint(version) {
                return Err(source.issue(
                    &format!("{plugin_prefix}.version"),
                    version.as_str(),
                    "an exact or caret SemVer constraint",
                    format!("Plugin '{}' has an invalid version constraint", plugin.id),
                    "Use a version such as 1.4.0 or ^1.4.0, or remove the optional field.",
                ));
            }
        }
    }
    Ok(())
}

pub fn valid_identifier(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
}

fn validate_skills(
    skills: &[SkillDeclaration],
    prefix: &str,
    source: &ConfigSource<'_>,
) -> Result<()> {
    for (index, skill) in skills.iter().enumerate() {
        let field = format!("{prefix}.skills[{index}]");
        if !valid_identifier(&skill.name) {
            return Err(source.issue(
                &format!("{field}.name"),
                &skill.name,
                "a skill name with letters, digits, hyphens or underscores",
                "Invalid skill name.",
                "Use the name from SKILL.md frontmatter.",
            ));
        }
        let valid = match skill.source_type {
            MarketplaceType::Local => {
                !skill.source.trim().is_empty() && !skill.source.chars().any(char::is_control)
            }
            MarketplaceType::Github | MarketplaceType::Remote => git_source(&skill.source)
                .is_ok_and(|git| {
                    let shorthand = !git.source.contains("://") && !git.source.starts_with("git@");
                    (skill.source_type == MarketplaceType::Github) == shorthand
                }),
        };
        if !valid {
            return Err(source.issue(
                &format!("{field}.source"),
                &skill.source,
                "a source matching its type",
                "Invalid skill source.",
                "Use owner/repo for github, a Git URL for remote, or a directory path for local.",
            ));
        }
    }
    Ok(())
}

pub fn load(root: &Path) -> Result<Config> {
    let root = canonical(root).map_err(|error| {
        err(11, error.message)
            .titled("Project configuration error")
            .with_context(ErrorContext {
                file: Some(root.join("project.yaml")),
                line: None,
                field: None,
                expected: Some("an existing project configuration directory".into()),
                found: Some(root.display().to_string()),
                help: Some("Create the directory with agentctl init, or pass the correct project configuration path.".into()),
            })
    })?;
    let path = root.join("project.yaml");
    let bytes = fs::read(&path).map_err(|e| {
        err(11, format!("Cannot read project.yaml: {e}."))
            .titled("Project configuration error")
            .with_context(ErrorContext {
                file: Some(path.clone()),
                line: None,
                field: None,
                expected: Some("a readable private project.yaml file".into()),
                found: Some(e.to_string()),
                help: Some(format!(
                    "Run 'agentctl init {}' to create a template, or check file permissions.",
                    root.display()
                )),
            })
    })?;
    let text = String::from_utf8_lossy(&bytes);
    let diagnostic = ConfigSource::new(&path, &text);
    let manifest: Manifest = serde_yaml::from_slice(&bytes).map_err(|e| diagnostic.syntax(e))?;
    if manifest.kind != "project" {
        return Err(diagnostic.issue(
            "kind",
            &manifest.kind,
            "project",
            "project.yaml must use kind: project",
            "Set kind: project in project.yaml.",
        ));
    }
    if manifest.api_version != "devforge@v0.0.1" {
        return Err(diagnostic.issue(
            "apiVersion",
            &manifest.api_version,
            "devforge@v0.0.1",
            "project.yaml has an unsupported apiVersion",
            "Set apiVersion: devforge@v0.0.1 in project.yaml.",
        ));
    }
    if manifest.id.trim().is_empty() {
        return Err(diagnostic.issue(
            "id",
            "(empty)",
            "a nonempty project ID",
            "project.yaml requires a nonempty id",
            "Fill in id in project.yaml.",
        ));
    }
    if manifest.name.trim().is_empty() {
        return Err(diagnostic.issue(
            "name",
            "(empty)",
            "a nonempty project name",
            "project.yaml requires a nonempty name",
            "Fill in name in project.yaml.",
        ));
    }
    let repository = &manifest.project.repository;
    match repository.source_type {
        MarketplaceType::Local => {
            if repository.source.trim().is_empty() {
                return Err(diagnostic.issue("project.repository.source", "(empty)", "a local directory path", "Local repository source is empty", "Set source to a path relative to the private project, an absolute path, or a home-relative path."));
            }
            if repository.reference.is_some() {
                return Err(diagnostic.issue(
                    "project.repository.ref",
                    repository.reference.as_deref().unwrap_or(""),
                    "no ref for a local repository",
                    "Local repository cannot set ref",
                    "Remove ref or use a Git-backed repository type.",
                ));
            }
        }
        MarketplaceType::Github | MarketplaceType::Remote => {
            let parsed = git_source(&repository.source).map_err(|e| {
                diagnostic.issue(
                    "project.repository.source",
                    &repository.source,
                    if repository.source_type == MarketplaceType::Github {
                        "owner/repo"
                    } else {
                        "a Git URL"
                    },
                    format!("Invalid project.repository.source: {}", e.message),
                    "Set source to a valid Git source for the selected type.",
                )
            })?;
            let shorthand = !parsed.source.contains("://") && !parsed.source.starts_with("git@");
            if (repository.source_type == MarketplaceType::Github && !shorthand)
                || (repository.source_type == MarketplaceType::Remote && shorthand)
            {
                return Err(diagnostic.issue(
                    "project.repository.source",
                    &repository.source,
                    if repository.source_type == MarketplaceType::Github {
                        "owner/repo"
                    } else {
                        "a Git URL"
                    },
                    "Repository source does not match its type",
                    "Use type: github for owner/repo or type: remote for a Git URL.",
                ));
            }
            if let Some(reference) = &repository.reference {
                if reference.is_empty() || parsed.reference.is_some() {
                    return Err(diagnostic.issue(
                        "project.repository.ref",
                        reference,
                        "a nonempty Git ref specified in source or ref, but not both",
                        "Repository ref is empty or duplicated",
                        "Keep one nonempty ref in either source or ref.",
                    ));
                }
            }
        }
    }
    if manifest.agents.is_empty() {
        return Err(diagnostic.issue(
            "agents",
            "[]",
            "codex, claude-code, or both",
            "project.yaml requires at least one agent",
            "Add an agent under agents in project.yaml.",
        ));
    }
    let mut agent_ids = BTreeSet::new();
    for (index, agent) in manifest.agents.iter().enumerate() {
        if !matches!(agent.as_str(), "codex" | "claude-code") || !agent_ids.insert(agent) {
            return Err(diagnostic.issue(
                &format!("agents[{index}]"),
                agent,
                "unique codex and/or claude-code values",
                format!("Unsupported or duplicate agent '{agent}'. Use codex and/or claude-code."),
                "Correct the agents list in project.yaml.",
            ));
        }
    }
    let mut marketplace_sources = BTreeSet::new();
    for (index, entry) in manifest.marketplaces.iter().enumerate() {
        let prefix = format!("marketplaces[{index}]");
        if !entry.plugins && !entry.agentctl {
            return Err(diagnostic.issue(
                &format!("{prefix}.plugins"),
                "false",
                "plugins: true or agentctl: true",
                "Marketplace disables both plugin registration and AgentCtl profiles",
                "Enable at least one capability or remove the Marketplace entry.",
            ));
        }
        if !marketplace_sources.insert((entry.source_type.clone(), entry.source.clone())) {
            return Err(diagnostic.issue(
                &format!("{prefix}.source"),
                entry.source.as_str(),
                "a marketplace source declared only once",
                format!("Duplicate marketplace source '{}'.", entry.source),
                "Remove the duplicate marketplace entry.",
            ));
        }
        validate_agent_scope(
            &entry.agents,
            &manifest.agents,
            &format!("Marketplace {}", entry.source),
            &format!("{prefix}.agents"),
            &diagnostic,
        )?;
        match entry.source_type {
            MarketplaceType::Local => {
                if entry.reference.is_some() || entry.sparse.is_some() {
                    let field = if entry.reference.is_some() {
                        "ref"
                    } else {
                        "sparse"
                    };
                    let found = entry
                        .reference
                        .as_deref()
                        .or(entry.sparse.as_deref())
                        .unwrap_or("");
                    return Err(diagnostic.issue(
                        &format!("{prefix}.{field}"),
                        found,
                        "no ref or sparse option for a local marketplace",
                        format!(
                            "Local marketplace '{}' cannot set ref or sparse",
                            entry.source
                        ),
                        "Remove ref and sparse, or use a Git-backed marketplace type.",
                    ));
                }
                if entry.source.trim().is_empty() {
                    return Err(diagnostic.issue(
                        &format!("{prefix}.source"),
                        "(empty)",
                        "a local directory path",
                        format!("Local marketplace '{}' needs a source path", entry.source),
                        "Set source to a directory in the private project or an absolute path.",
                    ));
                }
            }
            MarketplaceType::Github => {
                let parsed = git_source(&entry.source).map_err(|error| {
                    diagnostic.issue(
                        &format!("{prefix}.source"),
                        entry.source.as_str(),
                        "owner/repo",
                        error.message,
                        "Use GitHub owner/repo syntax for this marketplace.",
                    )
                })?;
                if !parsed.source.contains('/')
                    || parsed.source.contains("://")
                    || parsed.source.starts_with("git@")
                {
                    return Err(diagnostic.issue(
                        &format!("{prefix}.source"),
                        entry.source.as_str(),
                        "owner/repo",
                        format!("GitHub marketplace '{}' must use owner/repo", entry.source),
                        "Change source to a GitHub owner/repo value.",
                    ));
                }
            }
            MarketplaceType::Remote => {
                let parsed = git_source(&entry.source).map_err(|error| {
                    diagnostic.issue(
                        &format!("{prefix}.source"),
                        entry.source.as_str(),
                        "a Git URL",
                        error.message,
                        "Set source to a valid Git URL.",
                    )
                })?;
                if !parsed.source.contains("://") && !parsed.source.starts_with("git@") {
                    return Err(diagnostic.issue(
                        &format!("{prefix}.source"),
                        entry.source.as_str(),
                        "a Git URL",
                        "Remote Marketplace source must use a Git URL",
                        "Use type: github for owner/repo or provide an HTTPS, SSH, or file Git URL.",
                    ));
                }
            }
        }
        if entry.source_type != MarketplaceType::Local
            && entry.reference.is_some()
            && git_source(&entry.source)
                .expect("validated Git source")
                .reference
                .is_some()
        {
            return Err(diagnostic.issue(
                &format!("{prefix}.ref"),
                entry.reference.as_deref().unwrap_or(""),
                "a Git ref in source or ref, but not both",
                format!(
                    "Marketplace '{}' specifies a Git ref in both source and ref.",
                    entry.source
                ),
                "Keep the ref in one place.",
            ));
        }
        if entry.reference.as_deref().is_some_and(str::is_empty) {
            return Err(diagnostic.issue(
                &format!("{prefix}.ref"),
                "(empty)",
                "a branch, tag, or commit",
                format!("Marketplace '{}' has an empty ref", entry.source),
                "Fill in ref or remove it.",
            ));
        }
        if let Some(sparse) = &entry.sparse {
            safe_relative(sparse, "marketplace.sparse").map_err(|error| {
                diagnostic.issue(
                    &format!("{prefix}.sparse"),
                    sparse.as_str(),
                    "a safe repository-relative path",
                    error.message,
                    "Remove absolute or parent-directory components from sparse.",
                )
            })?;
        }
    }
    validate_vars(
        &manifest.project.environment_variables,
        "project.environmentVariables",
        &diagnostic,
    )?;
    validate_plugins(
        &manifest.project.plugins,
        "project.plugins",
        "project root",
        &manifest.agents,
        &diagnostic,
    )?;
    validate_skills(&manifest.project.skills, "project", &diagnostic)?;
    let mut project_paths = BTreeSet::new();
    for (index, project_path) in manifest.project.paths.iter().enumerate() {
        let prefix = format!("project.paths[{index}]");
        let path = safe_relative(&project_path.path, "project path").map_err(|error| {
            diagnostic.issue(
                &format!("{prefix}.path"),
                project_path.path.as_str(),
                "a safe path relative to the code repository root",
                error.message,
                "Remove absolute or parent-directory components from the project path.",
            )
        })?;
        if !project_paths.insert(path) {
            return Err(diagnostic.issue(
                &format!("{prefix}.path"),
                project_path.path.as_str(),
                "a unique project path",
                format!("Duplicate project path '{}'.", project_path.path),
                "Remove or rename the duplicate project path entry.",
            ));
        }
        if safe_relative(&project_path.path, "project path")?
            .components()
            .all(|part| matches!(part, std::path::Component::CurDir))
        {
            return Err(diagnostic.issue(
                &format!("{prefix}.path"),
                ".",
                "a subdirectory of the code repository",
                "The repository root is configured through project",
                "Remove this path entry and configure the repository root under project.",
            ));
        }
        validate_vars(
            &project_path.environment_variables,
            &format!("{prefix}.environmentVariables"),
            &diagnostic,
        )?;
        if let Some(plugins) = &project_path.plugins {
            let item = plugins.as_sequence().and_then(|entries| entries.first());
            let id = item
                .and_then(|entry| entry.get("id"))
                .and_then(serde_yaml::Value::as_str);
            let field = if id.is_some() {
                format!("{prefix}.plugins[0].id")
            } else if item.is_some() {
                format!("{prefix}.plugins[0]")
            } else {
                format!("{prefix}.plugins")
            };
            return Err(diagnostic.issue(
                &field,
                id.unwrap_or("plugins"),
                "project.plugins for project-wide plugins",
                "Path-scoped plugins are no longer supported.",
                "Remove this path entry. Moving the plugin to project.plugins makes it project-wide for every start. Use Skill Profiles or standalone skills for path-specific guidance.",
            ));
        }
        validate_skills(&project_path.skills, &prefix, &diagnostic)?;
    }
    let spec_path = &manifest.project.specification.path;
    let relative_spec = safe_relative(spec_path, "specification.path").map_err(|error| {
        diagnostic.issue(
            "project.specification.path",
            spec_path.as_str(),
            "one private-root directory name",
            error.message,
            "Use openspec or .specify as a single directory name.",
        )
    })?;
    if relative_spec.components().count() != 1 {
        return Err(diagnostic.issue(
            "project.specification.path",
            spec_path.as_str(),
            "one private-root directory name",
            "project.specification.path must name one directory in the private project root",
            "Use openspec or .specify as a single directory name.",
        ));
    }
    if manifest.project.specification.system == SpecSystem::Speckit && spec_path != ".specify" {
        return Err(diagnostic.issue(
            "project.specification.path",
            spec_path.as_str(),
            ".specify",
            "Spec Kit requires project.specification.path: .specify in the private project root.",
            "Set path: .specify and create that directory.",
        ));
    }
    let spec_dir = private_path(&root, spec_path, true).map_err(|error| {
        diagnostic.issue(
            "project.specification.path",
            spec_path.as_str(),
            "an existing private specification directory",
            error.message,
            "Create the directory inside the private project or correct specification.path.",
        )
    })?;
    let digest = format!("{:x}", Sha256::digest(&bytes));
    Ok(Config {
        root,
        manifest,
        digest,
        spec_dir,
    })
}
