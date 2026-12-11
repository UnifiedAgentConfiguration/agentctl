# Private project initialization

**Contract version:** 1.0.0

## Purpose

Create an editable private project configuration with shared instructions and a chosen specification system. The CLI syntax is `agentctl init [PROJECT_CONFIG_DIR]`; the current directory is the default.

## Requirements

### Requirement: Safe template creation

AgentCtl SHALL create a `project.yaml` in the selected project configuration directory and SHALL NOT overwrite an existing manifest. It SHALL preserve any existing private instruction files.

#### Scenario: Initialize an empty directory

- **WHEN** a user runs `agentctl init PROJECT_CONFIG_DIR` for a directory without `project.yaml`
- **THEN** AgentCtl creates the directory if needed, writes `project.yaml`, and reports each created path in English

#### Scenario: Preserve an existing manifest

- **WHEN** `project.yaml` already exists
- **THEN** AgentCtl exits with a specific error and leaves that file unchanged

### Requirement: Fill known fields and prepare unknown fields

In an interactive terminal, `init` SHALL start with a project-details overview and ask for project ID, name, repository type (`github`, `remote`, or `local`), repository source, agents, and specification system. Marketplace and project-path editing belong to `agentctl config` after initialization. Enter SHALL accept a shown default. Optional native Marketplaces, project-wide plugins, root skills, and path skills SHALL be documented as commented examples for later editing. The template SHALL NOT suggest path plugins. Noninteractive init MAY leave `project.repository.source` empty and require config before setup.

#### Scenario: Interactive project initialization

- **WHEN** the user selects OpenSpec during init
- **THEN** the manifest selects `specification.type: openspec` with `path: openspec` and initializes empty project paths for later editing in config

#### Scenario: Noninteractive initialization

- **WHEN** standard input or output is not a terminal, or `--json` is selected
- **THEN** AgentCtl uses directory-derived ID/name defaults, both agents, OpenSpec, an empty repository source, and an empty project paths list without prompting

### Requirement: Minimal private instructions and specification source

AgentCtl SHALL create `instructions/AGENTS.md` if it is absent and prepare `skills/` for optional local skill sources. For OpenSpec it SHALL create `openspec/config.yaml` and `openspec/specs/`. For Spec Kit it SHALL create the private `.specify/` directory.

#### Scenario: Initialize a Claude and Codex project

- **WHEN** the project configuration directory has no instruction templates
- **THEN** it receives `instructions/AGENTS.md`, which setup can copy and augment later
