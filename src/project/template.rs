use crate::config::canonical;
use crate::{err, Result};
use std::fs;
use std::path::Path;

pub fn init(directory: &Path, interactive: bool) -> Result<(std::path::PathBuf, Vec<String>)> {
    let name = directory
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
    let answers = crate::console::collect_init_answers(directory, &id, name, interactive)?;
    fs::create_dir_all(&answers.root).map_err(|e| {
        err(
            11,
            format!(
                "Cannot create project configuration directory {}: {e}. Check permissions.",
                answers.root.display()
            ),
        )
    })?;
    let root = canonical(&answers.root)?;
    let manifest = root.join("project.yaml");
    if manifest.exists() {
        return Err(err(14, format!("{} already exists. AgentCtl will not overwrite a private project. Run 'agentctl config' to edit it.", manifest.display())));
    }
    let mut progress = if interactive {
        crate::console::tui::Progress::start(
            "INIT",
            &answers.id,
            &[
                "Create shared instructions",
                "Create specification directory",
                "Create skills directory",
                "Write project manifest",
            ],
        )?
    } else {
        None
    };
    let id = answers.id;
    let name = answers.name;
    let repository_type = answers.repository_type;
    let repository = answers.repository;
    let agents_yaml = answers
        .agents
        .iter()
        .map(|agent| format!("  - id: {agent}\n"))
        .collect::<String>()
        .trim_end()
        .to_string();
    let specification_type = answers.specification_type;
    let specification_path = answers.specification_path;
    let template = format!(
        r#"# agentctl private project configuration
# Set project.repository before running setup. Paths are relative to this project configuration directory
# or to the checked-out code repository as indicated below.
kind: project
apiVersion: uac@v1.0.0
id: {id}
name: {name:?}
version: 0.1.0

agents:
{agents_yaml}

environmentVariables: []

specification:
  - arc42: true
    path: docs/arc42
  - adrs: true
    path: docs/adrs
  - spec-driven: true
    framework: {specification_type}

marketplaces: []
# Add entries like:
# - type: local                # local | github | remote
#   source: ../uac-marketplace
#   agents: [codex]            # Optional; omit for both agents
# - type: github
#   source: engineering/marketplace
#   ref: main                  # Optional Git branch, tag, or commit
#   sparse: .agents/plugins    # Optional Git sparse path
#   agentctl: true             # Load .agentctl/config.yaml and profiles from this marketplace
#   artefacts:
#     - agents: true
#     - plugins: true
#     - mcp: true
#     - skills: true

plugins: []
# - id: spring-boot@native-marketplace-name
#   version: ^2.1.0

project:
  repository:
    type: {repository_type}      # github | remote | local
    source: {repository:?}       # Required: owner/repo for github, Git URL for remote, local path for local
    # ref: main                  # Optional for Git-backed sources; can also be included as #ref in source
  profiles: []
  # - id: base@marketplace-name
  skills: []
  # - type: local
  #   source: ./skills
  #   name: domain-context
  # Empty paths means a single project at the repository root.
  paths: []
  # - path: frontend           # Directory relative to the code repository root
  #   profiles: []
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
    if let Some(view) = &mut progress {
        view.note(format!("Instructions: {}", agents.display()))?;
        view.advance()?;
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
    if let Some(view) = &mut progress {
        view.note(format!("Specification: {}", specs.display()))?;
        view.advance()?;
    }
    for relative in ["docs/arc42", "docs/adrs"] {
        let directory = root.join(relative);
        fs::create_dir_all(&directory)
            .map_err(|e| err(14, format!("Cannot create {}: {e}", directory.display())))?;
        let marker = directory.join(".gitkeep");
        if !marker.exists() {
            fs::write(&marker, "")
                .map_err(|e| err(14, format!("Cannot create {}: {e}", marker.display())))?;
        }
        changes.push(format!(
            "Prepared documentation directory {}",
            directory.display()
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
    if let Some(view) = &mut progress {
        view.note(format!("Skills: {}", skills.display()))?;
        view.advance()?;
    }
    fs::write(&manifest, template)
        .map_err(|e| err(14, format!("Cannot write {}: {e}", manifest.display())))?;
    if let Some(view) = &mut progress {
        view.note(format!("Manifest: {}", manifest.display()))?;
        view.complete()?;
    }
    drop(progress);
    changes.insert(
        0,
        format!("Created project template {}", manifest.display()),
    );
    Ok((root, changes))
}
