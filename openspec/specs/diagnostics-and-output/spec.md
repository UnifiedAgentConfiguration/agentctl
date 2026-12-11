# Diagnostics and output

## Purpose

Make setup, update, start, and state inspection understandable and actionable in English. The inspection commands are `doctor` and `workspace list|info|cleanup`.

### Requirement: Organize command help

Running `agentctl` without arguments SHALL display help and exit successfully. Help SHALL group `init` and `setup` under Project Configuration; `doctor`, `update`, `start`, and `upgrade` under Project Status; and `workspace` under Workspaces. The redundant `status` and `agent` commands and global `--workspace` option SHALL not be offered. Workspace selection for context-sensitive commands SHALL follow the current directory.

#### Scenario: Inspect configured agents

- **WHEN** a user runs `agentctl workspace info`
- **THEN** the output includes Codex and Claude executable availability and whether each agent is configured for the selected workspace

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

#### Scenario: Legacy plugin in the second project path

- **WHEN** `project.paths[1].plugins[0].id` is declared
- **THEN** the error points to that plugin entry's line and explains the project-wide migration

### Requirement: Diagnose workspace drift

`doctor` SHALL check the manifest digest, code origin, configured project roots, managed links and generated files, local Git exclusions, Marketplace state, project-wide plugin state, resolved standalone skill identities, copied skill assets, generated instructions, and managed Claude settings. It SHALL exit 0 when valid and 17 on drift. A failing check SHALL identify what to repair. Configuration errors such as an ambiguous or conflicting skill name SHALL identify the specific manifest field.

#### Scenario: A managed link is removed

- **WHEN** a configured project path's managed `AGENTS.md` copy disappears after setup
- **THEN** `doctor` reports the failed link check and exits 17

### Requirement: Update an existing workspace

`update` SHALL use the registered checkout and private project configuration to reconcile managed instructions, standalone skills, specification links, local Git exclusions, Marketplace registrations, and project-wide plugins. It SHALL not prompt for a checkout or clone one. It SHALL run diagnostics after applying changes and report remaining failures. `update --dry-run` SHALL preview checkout changes without mutating the workspace. It SHALL preserve the existing ownership checks: modified managed files and unowned destinations SHALL not be overwritten automatically.

#### Scenario: An instruction copy is missing

- **WHEN** `doctor` reports a missing managed `AGENTS.md` copy
- **THEN** `update` restores it in the registered checkout and subsequent `doctor` passes

#### Scenario: A managed file was edited in the checkout

- **WHEN** the current contents differ from AgentCtl's recorded copy
- **THEN** `update` stops without replacing that file

### Requirement: Support machine-readable inspection

`--json` SHALL emit AgentCtl JSON output with schema version 3 for AgentCtl commands. Native `start` output SHALL remain the native agent's output and native exit status.

#### Scenario: Inspect a workspace in automation

- **WHEN** a user runs `agentctl --json doctor`
- **THEN** the result contains structured checks and status suitable for a script

#### Scenario: Inspect a configuration error in automation

- **WHEN** `agentctl --json setup` rejects `project.yaml`
- **THEN** the JSON error contains a title, message, and structured context without ANSI formatting

### Requirement: Show and prune workspace registrations

`workspace list` SHALL show each registration's private project and public checkout paths and indicate when either directory is missing. `workspace cleanup` SHALL remove registrations whose private project or registered checkout no longer exists. It SHALL preserve healthy registrations, project directories, checkout contents, and managed agent homes. `workspace cleanup --dry-run` SHALL report candidates without removing them. JSON output SHALL include both paths and their presence status.

#### Scenario: Private project was removed

- **WHEN** a registered project configuration directory no longer exists
- **THEN** `workspace cleanup` removes its machine-local registration even when the checkout still exists

#### Scenario: Checkout was removed

- **WHEN** a registered checkout directory no longer exists
- **THEN** `workspace list` marks it missing and `workspace cleanup` removes its registration

### Requirement: Enter and leave a workspace shell

AgentCtl SHALL provide shell initializers for bash, zsh, and PowerShell. `workspace shell-init` without a shell name SHALL display setup instructions for all three shells; with a shell name it SHALL emit only code suitable for evaluation by that shell. Once evaluated in a shell, `workspace load [PROJECT_ID]` SHALL change that shell's directory to the selected registered checkout, export root-level project environment variables, and set `AGENTCTL_WORKSPACE_NAME`. `workspace unload` SHALL restore the prior directory and prior values or unset status of those variables. Loading a different workspace SHALL unload the current one before applying the next. The underlying workspace selection and environment data SHALL be independent of the host operating system. Without a project ID, load SHALL present a terminal selector navigable with Up, Down, and Enter. The current workspace SHALL be first; other entries SHALL be sorted alphabetically. A missing private project or checkout SHALL not be loadable.

#### Scenario: Switch between workspaces

- **WHEN** a shell has one workspace loaded and `workspace load` selects another
- **THEN** the first workspace's variables and directory are restored before the next workspace is applied

#### Scenario: Leave a workspace

- **WHEN** `workspace unload` runs in a shell initialized by AgentCtl
- **THEN** the workspace marker and project variables are restored to their pre-load values and the shell returns to its previous directory

### Requirement: Keep the supported scope explicit

One private configuration binds one code repository. Organization-wide profile settings come from declared AgentCtl Marketplaces. AgentCtl does not install a specification-tool version or materialize Spec Kit files in the code repository. Native marketplace and plugin commands may require network access, authentication, or native confirmation. Windows symlinks require OS permission.

AgentCtl SHALL distinguish configuration enforcement from model behavior. It SHALL NOT claim that standalone skill selection, `AGENTS.md`, or descriptions provide a hard path boundary. A separately constrained process or environment is required for hard isolation. Machine-wide personal skills discovered by a native agent SHALL not be reported as project-selected or governed merely because AgentCtl uses a managed agent home.

#### Scenario: Organization-wide profile is declared

- **WHEN** a configured Marketplace has `agentctl: true` and a forced profile
- **THEN** setup applies the profile across the project
