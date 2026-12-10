# Workspace setup

## Purpose

Connect one private project to one local Git checkout without copying private instructions into the public repository. The CLI syntax is `agentctl setup [PRIVATE_DIR] [--target CODE_DIR] [--dry-run]`.

## Requirements

### Requirement: Select and validate a code checkout

Setup SHALL read the named private directory or the current directory. With no `--target` in an interactive terminal, it SHALL provide a text directory browser supporting navigation, folder creation, existing checkout selection, and a new checkout directory name. Noninteractive or JSON setup SHALL require `--target`. A missing or empty target SHALL be cloned from `project.repository`; an existing Git worktree SHALL have a matching `origin` and be its root.

#### Scenario: Choose a new checkout folder

- **WHEN** a user selects a parent directory and enters a new folder name
- **THEN** setup clones the declared repository into that folder

#### Scenario: Existing checkout points elsewhere

- **WHEN** an existing checkout's `origin` does not match `project.repository`
- **THEN** setup fails, names both repository sources, and explains how to select or correct the checkout

### Requirement: Link shared private files

Setup SHALL create direct symlinks to the private root's `AGENTS.md` and `CLAUDE.md` at the code root and each root listed in `project.paths`. For `specification.type: openspec`, it SHALL also link the private specification directory at `specification.path` in each root. It SHALL preserve tracked files, existing files, and changed symlinks. Each generated link SHALL be excluded by an exact anchored entry in the checkout's Git-local `info/exclude`.

#### Scenario: Update an instruction in a monorepo

- **WHEN** a private `AGENTS.md` changes after setup
- **THEN** the code root and every configured project path immediately read the changed content through their symlinks

#### Scenario: Public project owns the destination

- **WHEN** a destination `AGENTS.md` is tracked or already exists as a project-owned file
- **THEN** setup fails without replacing it and names the conflicting path

### Requirement: Keep Spec Kit private

For `specification.type: speckit`, `specification.path` SHALL be `.specify` in the private root. Setup SHALL NOT create a `.specify` symlink in the code checkout. Agent start SHALL set `SPECIFY_INIT_DIR` to the private root.

#### Scenario: Set up a Spec Kit project

- **WHEN** setup reads a Spec Kit project with private `.specify/`
- **THEN** instruction links are created, `.specify` remains private, and later agent launches receive `SPECIFY_INIT_DIR`

### Requirement: Record only machine-local checkout paths

Setup SHALL store canonical absolute private and code paths, the manifest digest, project roots, and managed links in machine-local workspace state under `~/.agentctl/workspaces/`. The private manifest SHALL contain only source references and repository-relative project paths. `AGENTCTL_USER_HOME` MAY override the user home for isolated runs.

#### Scenario: Two developers use one private manifest

- **WHEN** they run setup into different local checkout paths
- **THEN** each machine records its own absolute path without changing `project.yaml`

### Requirement: Preview existing checkout changes

`--dry-run` SHALL inspect an existing checkout and report planned links and marketplace registration without changing the workspace. It SHALL reject a target that does not exist.

#### Scenario: Preview before linking

- **WHEN** the user runs `agentctl setup PRIVATE_DIR --target CODE_DIR --dry-run`
- **THEN** AgentCtl reports planned work and leaves the checkout unchanged
