# Marketplaces and plugins

## Purpose

Apply declared marketplaces, repository root plugins, and project path plugins through each native agent CLI in each applicable managed home.

## Requirements

### Requirement: Register applicable marketplaces

Setup SHALL register each applicable marketplace with the native agent CLI and record the native name returned by that CLI. It SHALL NOT invent a marketplace ID in `project.yaml`. Codex SHALL receive supported `--ref` and `--sparse` options; Claude SHALL receive `source#ref`, `--sparse`, and `--scope user` as applicable. A marketplace restricted by `agents` SHALL not be installed for another agent.

#### Scenario: Marketplace name comes from its own manifest

- **WHEN** a configured source registers as `team-catalog`
- **THEN** a project path plugin selects it with `id: formatter@team-catalog`

### Requirement: Install root and project path plugins with explicit version checks

Setup SHALL invoke `codex plugin add` or `claude plugin install` for plugins applicable to the repository root or a configured project path and agent. `project.plugins` SHALL apply to the root managed home; `project.paths[].plugins` SHALL apply to that path's managed home. AgentCtl SHALL NOT automatically approve native confirmation prompts. Neither native install command selects a plugin version. An optional exact or caret Semver constraint SHALL be checked against the installed native version after installation and during diagnostics. A mismatch SHALL fail with guidance to update the plugin or marketplace, pin a compatible marketplace ref, or change the constraint. The native CLI may already have installed the incompatible version.

#### Scenario: Catalog supplies an incompatible version

- **WHEN** a project path requests `^1.4.0` and the native CLI installs `2.0.0`
- **THEN** setup fails and reports the requested and installed versions

#### Scenario: Plugin has no version constraint

- **WHEN** a project path declares `id: formatter@team-catalog` without `version`
- **THEN** setup installs the plugin without requiring the native CLI to report a version

### Requirement: Keep registration retryable

AgentCtl SHALL record marketplace and plugin state by managed agent home and directory hash. Repeating setup SHALL avoid reinstalling a verified declaration. A partial failure SHALL allow the next setup to retry unfinished work. Source changes or removals SHALL be surfaced rather than silently ignored.

#### Scenario: Run setup twice

- **WHEN** the same manifest is set up again after a successful native registration
- **THEN** AgentCtl reuses the recorded compatible registration without adding the plugin again
