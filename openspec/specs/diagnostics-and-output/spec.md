# Diagnostics and output

## Purpose

Make setup, start, and state inspection understandable and actionable in English. The inspection commands are `doctor`, `status`, `workspace list|info`, and `agent list|info`.

## Requirements

### Requirement: Report actions and remedies

All AgentCtl commands and messages SHALL be in English. Human-readable setup and start output SHALL identify selected private and code paths and significant actions. Errors SHALL name the affected path, value, or native operation and give a concrete correction where possible.

#### Scenario: Repository source is invalid

- **WHEN** `project.repository.source` uses `git@https://host/path`
- **THEN** the error explains valid HTTPS and SSH Git URL forms

### Requirement: Present readable terminal output

Human-readable output SHALL use headings, spacing, aligned labels, and clear success, warning, and failure markers. On a capable terminal AgentCtl SHALL use color to distinguish these states. Color SHALL be omitted when output is redirected or `NO_COLOR` is set; `CLICOLOR_FORCE=1` MAY enable color for redirected output. JSON output SHALL contain no terminal escape sequences.

#### Scenario: Terminal is configured without color

- **WHEN** `NO_COLOR` is set
- **THEN** the same headings and labels remain readable without ANSI color codes

### Requirement: Explain project configuration errors first

A human-readable configuration error SHALL begin with `Project configuration error`, followed by its details and, where available, the `project.yaml` path and line, field, expected value or form, actual value, and a corrective action. YAML parser errors SHALL use the parser's source location. Semantic validation errors SHALL use the corresponding manifest field and list item.

#### Scenario: Invalid repository value

- **WHEN** `project.repository.source` contains `git@https://host/path`
- **THEN** the error names `project.repository.source`, its line in `project.yaml`, a valid Git source form, the invalid value, and a fix

#### Scenario: Invalid plugin in the second project path

- **WHEN** `project.paths[1].plugins[0].id` lacks a native marketplace name
- **THEN** the error points to that plugin entry's line rather than the first project path

### Requirement: Diagnose workspace drift

`doctor` SHALL check the manifest digest, code origin, configured project roots, managed links, local Git exclusions, marketplace state, plugin state, and managed Claude settings. It SHALL exit 0 when valid and 17 on drift. A failing check SHALL identify what to repair.

#### Scenario: A managed link is removed

- **WHEN** a configured project path's managed `AGENTS.md` symlink disappears after setup
- **THEN** `doctor` reports the failed link check and exits 17

### Requirement: Support machine-readable inspection

`--json` SHALL emit AgentCtl JSON output with schema version 3 for AgentCtl commands. Native `start` output SHALL remain the native agent's output and native exit status.

#### Scenario: Inspect a workspace in automation

- **WHEN** a user runs `agentctl --json doctor`
- **THEN** the result contains structured checks and status suitable for a script

#### Scenario: Inspect a configuration error in automation

- **WHEN** `agentctl --json setup` rejects `project.yaml`
- **THEN** the JSON error contains a title, message, and structured context without ANSI formatting

### Requirement: Keep the supported scope explicit

One private configuration binds one code repository. AgentCtl does not resolve organization policy, install a specification-tool version, or materialize Spec Kit files in the code repository. Native marketplace and plugin commands may require network access, authentication, or native confirmation. Windows symlinks require OS permission.

#### Scenario: Organization is present

- **WHEN** a manifest names an organization
- **THEN** setup reports that registry and policy resolution are not implemented
