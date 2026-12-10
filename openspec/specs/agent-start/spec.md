# Isolated agent start

## Purpose

Wrap native Codex and Claude CLI calls while selecting the code root, directory-specific home, and project environment. The syntax is `agentctl start <codex|claude> [NATIVE_ARGS...]`.

## Requirements

### Requirement: Resolve root and invocation identity separately

AgentCtl SHALL find the Git worktree root from the invocation directory. Without a Git worktree it SHALL use the nearest instruction directory, then the invocation directory. The native process SHALL run at that root. The canonical absolute invocation directory SHALL determine the matching project path and `dir_hash`, computed as lowercase hexadecimal MD5 of its UTF-8 path.

#### Scenario: Start from a monorepo project path

- **WHEN** `agentctl start codex resume` runs from `frontend/`
- **THEN** Codex runs at the Git root, receives `resume`, and uses the managed home for the absolute `frontend/` path

### Requirement: Wrap Codex with fixed isolation arguments

AgentCtl SHALL set `CODEX_HOME=$HOME/.agentctl/codex/$dir_hash` and prepend `--no-daemon --disable daemon_auto_start` before all native arguments.

#### Scenario: Forward Codex arguments

- **WHEN** the user runs `agentctl start codex resume --last`
- **THEN** the native argument sequence is `--no-daemon --disable daemon_auto_start resume --last`

### Requirement: Wrap Claude with isolated settings

AgentCtl SHALL set `CLAUDE_CONFIG_DIR=$HOME/.agentctl/claude/$dir_hash`, `ENABLE_CLAUDEAI_MCP_SERVERS=false`, and `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`. It SHALL prepend `--strict-mcp-config --setting-sources user` before all native arguments. A fresh managed Claude home SHALL contain no settings file, MCP servers, or plugins unless the manifest explicitly requires native marketplace or plugin registration. Unexpected managed Claude settings SHALL fail diagnostics.

#### Scenario: Start Claude without configured integrations

- **WHEN** a project declares no marketplaces or plugins
- **THEN** Claude starts from a clean managed home with claude.ai connectors and nonessential syncing disabled

### Requirement: Apply project and path environment

Project environment variables SHALL apply first. Variables from the nearest configured project path containing the invocation directory SHALL override them. AgentCtl's isolation variables SHALL take precedence over manifest values. Native exit status SHALL be propagated. `start` MAY run without a registered workspace using the same root lookup and isolated home, without project-specific configuration.

#### Scenario: Module overrides project variable

- **WHEN** both project and selected path declare the same variable
- **THEN** the native agent receives the path value
