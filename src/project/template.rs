use crate::config::canonical;
use crate::{err, Result};
use std::fs;
use std::path::Path;

pub fn init(directory: &Path, interactive: bool) -> Result<Vec<String>> {
    fs::create_dir_all(directory).map_err(|e| {
        err(
            11,
            format!(
                "Cannot create project configuration directory {}: {e}. Check permissions.",
                directory.display()
            ),
        )
    })?;
    let root = canonical(directory)?;
    let manifest = root.join("project.yaml");
    if manifest.exists() {
        return Err(err(14, format!("{} already exists. AgentCtl will not overwrite a private project. Edit it directly or choose a new directory.", manifest.display())));
    }
    let name = root
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("new-project");
    let id: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let answers = crate::console::collect_init_answers(&id, name, interactive)?;
    let id = answers.id;
    let name = answers.name;
    let repository_type = answers.repository_type;
    let repository = answers.repository;
    let agents_yaml = answers
        .agents
        .iter()
        .map(|agent| format!("  - {agent}\n"))
        .collect::<String>()
        .trim_end()
        .to_string();
    let paths_yaml = if answers.paths.is_empty() {
        "[]".to_string()
    } else {
        format!(
            "\n{}",
            answers
                .paths
                .iter()
                .map(|path| format!(
                    "    - path: {path:?}\n      # skills:\n      #   - type: github\n      #     source: owner/skills\n      #     name: frontend-workflow"
                ))
                .collect::<Vec<_>>()
                .join("\n")
        )
    };
    let specification_type = answers.specification_type;
    let specification_path = answers.specification_path;
    let marketplaces_yaml = if answers.marketplaces.is_empty() {
        "[]".to_owned()
    } else {
        format!(
            "\n{}",
            answers
                .marketplaces
                .iter()
                .map(|market| {
                    let mut item = format!(
                        "  - type: {}\n    source: {:?}\n",
                        market.source_type, market.source
                    );
                    if let Some(reference) = &market.reference {
                        item.push_str(&format!("    ref: {reference:?}\n"));
                    }
                    if market.agentctl {
                        item.push_str("    agentctl: true\n");
                    }
                    if !market.plugins {
                        item.push_str("    plugins: false\n");
                    }
                    item.trim_end().to_owned()
                })
                .collect::<Vec<_>>()
                .join("\n")
        )
    };
    let template = format!(
        r#"# DevForge AgentCtl private project configuration
# Set project.repository before running setup. Paths are relative to this project configuration directory
# or to the checked-out code repository as indicated below.
kind: project
apiVersion: devforge@v0.0.1
id: {id}
name: {name:?}

agents:
{agents_yaml}

marketplaces: {marketplaces_yaml}
# Add entries like:
# - type: local                # local | github | remote
#   source: ../devforge-marketplace
#   agents: [codex]            # Optional; omit for both agents
# - type: github
#   source: engineering/marketplace
#   ref: main                  # Optional Git branch, tag, or commit
#   sparse: .agents/plugins    # Optional Git sparse path
#   agentctl: true             # Load .agentctl/config.yaml and profiles from this marketplace
#   plugins: false             # Optional: profile-only marketplace, skip plugin registration

project:
  repository:
    type: {repository_type}      # github | remote | local
    source: {repository:?}       # Required: owner/repo for github, Git URL for remote, local path for local
    # ref: main                  # Optional for Git-backed sources; can also be included as #ref in source
  environmentVariables: []     # Optional key/value pairs applied to both agents
  # - key: DISABLE_TELEMETRY
  #   value: 1
  specification:
    path: {specification_path}  # Directory in this private project
    type: {specification_type}  # openspec | speckit
    # version: 1.15.0          # Informational until tool-version provisioning is defined
  plugins: []                  # Optional project-wide plugins
  # - id: spring-boot@native-marketplace-name
  #   version: ^2.1.0          # Optional local check after native installation
  #   agents: [codex]          # Optional; omit for both agents
  skills: []
  # - type: local
  #   source: ./skills
  #   name: domain-context
  # Empty paths means a single project at the repository root.
  paths: {paths_yaml}
  # - path: frontend           # Directory relative to the code repository root
  #   environmentVariables: []
  #   skills:
  #     - type: github
  #       source: owner/skills
  #       name: frontend-workflow
"#
    );
    let mut changes = Vec::new();
    let instructions = root.join("instructions");
    match fs::symlink_metadata(&instructions) {
        Ok(meta) if meta.is_dir() => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => fs::create_dir(&instructions)
            .map_err(|e| err(14, format!("Cannot create {}: {e}", instructions.display())))?,
        _ => {
            return Err(err(
                14,
                format!("{} must be a regular directory.", instructions.display()),
            ))
        }
    }
    let agents = instructions.join("AGENTS.md");
    if fs::symlink_metadata(&agents).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound) {
        fs::write(
            &agents,
            "# Project instructions\n\nAdd the shared project rules here.\n",
        )
        .map_err(|e| err(14, format!("Cannot create {}: {e}", agents.display())))?;
        changes.push(format!("Created shared instructions {}", agents.display()));
    }
    let specs = root.join(&specification_path);
    if !specs.exists() {
        fs::create_dir(&specs)
            .map_err(|e| err(14, format!("Cannot create {}: {e}", specs.display())))?;
        if specification_type == "openspec" {
            fs::create_dir(specs.join("specs"))
                .map_err(|e| err(14, format!("Cannot create OpenSpec specs directory: {e}")))?;
            fs::write(specs.join("config.yaml"), "schema: spec-driven\n")
                .map_err(|e| err(14, format!("Cannot create OpenSpec config.yaml: {e}")))?;
        }
        changes.push(format!(
            "Created specification directory {}",
            specs.display()
        ));
    }
    let skills = root.join("skills");
    if !skills.is_dir() {
        fs::create_dir_all(&skills)
            .map_err(|e| err(14, format!("Cannot create {}: {e}", skills.display())))?;
        changes.push(format!(
            "Created private skills directory {}",
            skills.display()
        ));
    }
    fs::write(&manifest, template)
        .map_err(|e| err(14, format!("Cannot write {}: {e}", manifest.display())))?;
    changes.insert(
        0,
        format!("Created project template {}", manifest.display()),
    );
    Ok(changes)
}
