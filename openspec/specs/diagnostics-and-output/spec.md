# Diagnostics and output

## Purpose

Make setup, start, and state inspection understandable and actionable in English. The inspection commands are `doctor`, `status`, `workspace list|info`, and `agent list|info`.

## Requirements

### Requirement: Report actions and remedies

All AgentCtl commands and messages SHALL be in English. Human-readable setup and start output SHALL identify selected private and code paths and significant actions. Errors SHALL name the affected path, value, or native operation and give a concrete correction where possible.

#### Scenario: Repository source is invalid

- **WHEN** `project.repository` uses `git@https://host/path`
- **THEN** the error explains valid HTTPS and SSH Git URL forms

### Requirement: Diagnose workspace drift

`doctor` SHALL check the manifest digest, code origin, module roots, managed links, local Git exclusions, marketplace state, plugin state, and managed Claude settings. It SHALL exit 0 when valid and 17 on drift. A failing check SHALL identify what to repair.

#### Scenario: A managed link is removed

- **WHEN** a module's managed `AGENTS.md` symlink disappears after setup
- **THEN** `doctor` reports the failed link check and exits 17

### Requirement: Support machine-readable inspection

`--json` SHALL emit AgentCtl JSON output with schema version 3 for AgentCtl commands. Native `start` output SHALL remain the native agent's output and native exit status.

#### Scenario: Inspect a workspace in automation

- **WHEN** a user runs `agentctl --json doctor`
- **THEN** the result contains structured checks and status suitable for a script

### Requirement: Keep the supported scope explicit

One private configuration binds one code repository. AgentCtl does not resolve organization policy, install a specification-tool version, or materialize Spec Kit files in the code repository. Native marketplace and plugin commands may require network access, authentication, or native confirmation. Windows symlinks require OS permission.

#### Scenario: Organization is present

- **WHEN** a manifest names an organization
- **THEN** setup reports that registry and policy resolution are not implemented
