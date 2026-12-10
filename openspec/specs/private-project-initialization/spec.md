# Private project initialization

## Purpose

Create an editable private project configuration with shared instructions and a chosen specification system. The CLI syntax is `agentctl init [PRIVATE_DIR]`; the current directory is the default.

## Requirements

### Requirement: Safe template creation

AgentCtl SHALL create a `project.yaml` in the selected private directory and SHALL NOT overwrite an existing manifest. It SHALL preserve any existing private instruction files.

#### Scenario: Initialize an empty directory

- **WHEN** a user runs `agentctl init PRIVATE_DIR` for a directory without `project.yaml`
- **THEN** AgentCtl creates the directory if needed, writes `project.yaml`, and reports each created path in English

#### Scenario: Preserve an existing manifest

- **WHEN** `project.yaml` already exists
- **THEN** AgentCtl exits with a specific error and leaves that file unchanged

### Requirement: Fill known fields and prepare unknown fields

In an interactive terminal, `init` SHALL ask for project ID, name, repository type (`github`, `remote`, or `local`), optional repository source, agents, specification system, and optional repository-relative project paths. Enter SHALL accept a shown default. Optional marketplaces, environment variables, and plugins SHALL be documented as commented examples for later editing. A repository omitted at `init` time SHALL have an empty `project.repository.source` and SHALL be required by `setup`.

#### Scenario: Interactive monorepo initialization

- **WHEN** the user supplies `frontend, backend` as project paths and selects OpenSpec
- **THEN** the manifest contains those relative `project.paths` entries and selects `specification.type: openspec` with `path: openspec`

#### Scenario: Noninteractive initialization

- **WHEN** standard input or output is not a terminal, or `--json` is selected
- **THEN** AgentCtl uses directory-derived ID/name defaults, both agents, OpenSpec, an empty repository source, and an empty project paths list without prompting

### Requirement: Minimal private instructions and specification source

AgentCtl SHALL create `AGENTS.md` and a `CLAUDE.md` containing `@AGENTS.md` if they are absent. For OpenSpec it SHALL create `openspec/config.yaml` and `openspec/specs/`. For Spec Kit it SHALL create the private `.specify/` directory. These files stay in the private project.

#### Scenario: Initialize a Claude and Codex project

- **WHEN** the private directory has no instruction files
- **THEN** `AGENTS.md` is the shared source and `CLAUDE.md` imports it
