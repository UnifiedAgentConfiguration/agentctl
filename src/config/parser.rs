use super::source::{canonical, git_source, private_path, safe_relative};
use super::types::*;
use crate::{err, Result};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn validate_vars(vars: &[EnvVar], location: &str) -> Result<()> {
    let mut keys = BTreeSet::new();
    for var in vars {
        let mut chars = var.key.chars();
        if !matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
            || !chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
            || !keys.insert(&var.key)
        {
            return Err(err(
                11,
                format!(
                    "Invalid or duplicate environment variable key '{}' in {location}",
                    var.key
                ),
            ));
        }
        var.string_value()?;
    }
    Ok(())
}

fn validate_agent_scope(agents: &[String], declared: &[String], label: &str) -> Result<()> {
    let mut seen = BTreeSet::new();
    for agent in agents {
        if !declared.contains(agent) || !seen.insert(agent) {
            return Err(err(
                11,
                format!("{label} names unsupported or duplicate agent '{agent}'"),
            ));
        }
    }
    Ok(())
}

pub fn load(root: &Path) -> Result<Config> {
    let root = canonical(root)?;
    let path = root.join("project.yaml");
    let bytes = fs::read(&path).map_err(|e| {
        err(
            11,
            format!(
                "Cannot read {}: {e}. Run 'agentctl init {}' to create a template.",
                path.display(),
                root.display()
            ),
        )
    })?;
    let manifest: Manifest = serde_yaml::from_slice(&bytes).map_err(|e| {
        err(
            11,
            format!(
                "Invalid {}: {e}. Correct the YAML syntax and try again.",
                path.display()
            ),
        )
    })?;
    if manifest.kind != "project" || manifest.api_version != "devforge@v0.0.1" {
        return Err(err(
            11,
            "project.yaml must use kind: project and apiVersion: devforge@v0.0.1",
        ));
    }
    if manifest.id.trim().is_empty() || manifest.name.trim().is_empty() {
        return Err(err(11, "project.yaml requires nonempty id and name"));
    }
    git_source(&manifest.project.repository).map_err(|e| {
        err(
            e.code,
            format!(
                "Invalid project.repository: {} Fill in the repository URL in project.yaml.",
                e.message
            ),
        )
    })?;
    if manifest.agents.is_empty() {
        return Err(err(11, "project.yaml requires at least one agent"));
    }
    let mut agent_ids = BTreeSet::new();
    for agent in &manifest.agents {
        if !matches!(agent.as_str(), "codex" | "claude-code") || !agent_ids.insert(agent) {
            return Err(err(
                11,
                format!("Unsupported or duplicate agent '{agent}'. Use codex and/or claude-code."),
            ));
        }
    }
    let mut marketplace_sources = BTreeSet::new();
    for entry in &manifest.marketplaces {
        if !marketplace_sources.insert((entry.source_type.clone(), entry.source.clone())) {
            return Err(err(
                11,
                format!(
                    "Duplicate marketplace source '{}'. Remove the duplicate entry.",
                    entry.source
                ),
            ));
        }
        validate_agent_scope(
            &entry.agents,
            &manifest.agents,
            &format!("Marketplace {}", entry.source),
        )?;
        match entry.source_type {
            MarketplaceType::Local => {
                if entry.reference.is_some() || entry.sparse.is_some() {
                    return Err(err(
                        11,
                        format!(
                            "Local marketplace '{}' cannot set ref or sparse",
                            entry.source
                        ),
                    ));
                }
                if entry.source.trim().is_empty() {
                    return Err(err(
                        11,
                        format!("Local marketplace '{}' needs a source path", entry.source),
                    ));
                }
            }
            MarketplaceType::Github => {
                let parsed = git_source(&entry.source)?;
                if !parsed.source.contains('/')
                    || parsed.source.contains("://")
                    || parsed.source.starts_with("git@")
                {
                    return Err(err(
                        11,
                        format!("GitHub marketplace '{}' must use owner/repo", entry.source),
                    ));
                }
            }
            MarketplaceType::Remote => {
                git_source(&entry.source)?;
            }
        }
        if entry.source_type != MarketplaceType::Local
            && entry.reference.is_some()
            && git_source(&entry.source)?.reference.is_some()
        {
            return Err(err(11, format!("Marketplace '{}' specifies a Git ref in both source and ref. Use one notation.", entry.source)));
        }
        if entry.reference.as_deref().is_some_and(str::is_empty) {
            return Err(err(
                11,
                format!("Marketplace '{}' has an empty ref", entry.source),
            ));
        }
        if let Some(sparse) = &entry.sparse {
            safe_relative(sparse, "marketplace.sparse")?;
        }
    }
    validate_vars(
        &manifest.project.environment_variables,
        "project.environmentVariables",
    )?;
    let mut module_paths = BTreeSet::new();
    for module in &manifest.project.modules {
        let path = safe_relative(&module.path, "module.path")?;
        if !module_paths.insert(path) {
            return Err(err(11, format!("Duplicate module path '{}'.", module.path)));
        }
        validate_vars(
            &module.environment_variables,
            &format!("module {}", module.path),
        )?;
        for plugin in &module.plugins {
            let mut parts = plugin.id.split('@');
            let name = parts.next().unwrap_or("");
            let marketplace = parts.next().unwrap_or("");
            if name.is_empty()
                || marketplace.is_empty()
                || parts.next().is_some()
                || plugin.id.chars().any(char::is_whitespace)
            {
                return Err(err(11, format!("Plugin '{}' in module '{}' must use the native selector plugin@marketplace in id. Find the marketplace name with the native plugin marketplace list command.", plugin.id, module.path)));
            }
            validate_agent_scope(
                &plugin.agents,
                &manifest.agents,
                &format!("Plugin {}", plugin.id),
            )?;
            if plugin.version.as_deref().is_some_and(str::is_empty) {
                return Err(err(
                    11,
                    format!("Plugin '{}' has an empty version", plugin.id),
                ));
            }
        }
    }
    let spec_dir = private_path(&root, &manifest.project.specification.path, true)?;
    if manifest.project.specification.system == SpecSystem::Speckit
        && manifest.project.specification.path != ".specify"
    {
        return Err(err(11, "Spec Kit requires project.specification.path: .specify in the private project root. Create that directory or select type: openspec."));
    }
    if safe_relative(&manifest.project.specification.path, "specification.path")?
        .components()
        .count()
        != 1
    {
        return Err(err(11, "project.specification.path must name one directory in the private project root, such as openspec or .specify"));
    }
    let agents_file = private_path(&root, "AGENTS.md", false)?;
    let claude_file = private_path(&root, "CLAUDE.md", false)?;
    let digest = format!("{:x}", Sha256::digest(&bytes));
    Ok(Config {
        root,
        manifest,
        digest,
        agents_file,
        claude_file,
        spec_dir,
    })
}
