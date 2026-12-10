# Marketplaces and project-wide plugins

## Purpose

Register declared Marketplace sources and install plugins once per managed project and native agent. Plugins may contain MCP servers, hooks, and bundled skills; all of these are project-wide. Standalone skills and path scope are specified in [Standalone skills](../standalone-skills/spec.md).

## Requirements

### Requirement: Register applicable marketplaces

Setup SHALL register each applicable Marketplace with the native agent CLI and record the native name returned by that CLI. Codex SHALL receive supported `--ref` and `--sparse` options. Claude SHALL receive `source#ref`, `--sparse`, and `--scope user` as applicable. A Marketplace restricted by `agents` SHALL apply only to those agents.

#### Scenario: Native Marketplace name

- **WHEN** a configured source registers natively as `team-catalog`
- **THEN** `formatter@team-catalog` selects its native plugin

### Requirement: Install plugins once per project and agent

Setup SHALL invoke `codex plugin add` or `claude plugin install` for plugins in `project.plugins`, using one managed home per code repository and agent. The same managed home SHALL be used when starting from any configured project path. `project.paths[].plugins` SHALL be rejected with a migration diagnostic; AgentCtl SHALL NOT promote it to project scope automatically. Bundled plugin skills SHALL remain project-wide.

AgentCtl SHALL NOT automatically approve native confirmation prompts. Neither native install command selects a plugin version. An optional exact or caret Semver constraint SHALL be checked against the installed native version after installation and during diagnostics. A mismatch SHALL fail with guidance to update the plugin or Marketplace, pin a compatible Marketplace ref, or change the constraint. The native CLI may already have installed the incompatible version.

#### Scenario: Legacy path plugin

- **WHEN** `project.paths[0].plugins` declares `frontend-react@team-catalog`
- **THEN** configuration fails and explains that this plugin would become project-wide if moved to `project.plugins`

#### Scenario: Catalog supplies an incompatible version

- **WHEN** a project requests `^1.4.0` and the native CLI installs `2.0.0`
- **THEN** setup fails and reports the requested and installed versions

### Requirement: Keep registration retryable

AgentCtl SHALL record Marketplace and plugin state by managed project home. Repeating setup SHALL avoid reinstalling a verified declaration. A partial failure SHALL allow the next setup to retry unfinished work. Source changes or removals SHALL be surfaced rather than silently ignored.

#### Scenario: Run setup twice

- **WHEN** the same manifest is set up again after successful native registration
- **THEN** AgentCtl reuses the recorded compatible registration without adding the plugin again
