# DevForge AgentCtl

**A command-line toolkit for reproducible, governed, and extensible AI-assisted software development environments.**

DevForge AgentCtl is the intended reference implementation of the [DevForge Framework](https://github.com/bechte/devforge-framework).

It enables developers and organizations to assemble, configure, validate, and maintain consistent AI coding agent environments based on organizational standards, approved plugins, and project-specific configurations.

AgentCtl integrates with existing coding agents rather than replacing them.

## DevForge AgentCtl — Big Picture

![DevForge AgentCtl — Workspace & Environment Setup](assets/devforge-agentctl-big-picture.png)

AgentCtl connects organizational standards, private project configurations, and deliverable project repositories to assemble reproducible, governed, and workspace-specific AI coding agent environments.

The [Technical Specification](docs/SPECIFICATION.md) defines the underlying architecture, configuration contracts, and implementation requirements.

## Motivation

Scaling AI-assisted software development across engineering teams introduces several challenges:

- Inconsistent agent configurations and capabilities.
- Fragmented engineering knowledge and reusable practices.
- Inconsistent application of architectural and security standards.
- Manual installation and maintenance of plugins, skills, hooks, and integrations.
- Unintended mixing of personal and professional AI configurations.

AgentCtl addresses these challenges through declarative configuration, automated environment assembly, centralized plugin distribution, and continuous environment validation.

## Core Capabilities

| Capability | Description |
|---|---|
| Configuration Management | Combine organizational, project, and repository-level configuration. |
| Workspace Management | Register and discover managed development environments across repositories. |
| Plugin Management | Resolve, install, and update approved, versioned plugins. |
| Configuration Isolation | Separate personal and managed agent configurations. |
| Filesystem Mapping | Connect private engineering configuration with project repositories. |
| Governance | Compose applicable policies, hooks, and validators. |
| Diagnostics | Detect configuration drift, missing dependencies, and policy violations. |
| Managed Execution | Start coding agents within validated project environments. |

## Workspace Architecture

AgentCtl implements the three-layer configuration model defined by the DevForge Framework.

```text
workspace/
├── organization-devforge/        # Layer 1
│   ├── organization.yaml
│   ├── policies/
│   ├── instructions/
│   ├── hooks/
│   └── marketplace/
│
├── customer-project-config/      # Layer 2
│   ├── project.yaml
│   ├── devforge.lock.yaml
│   ├── instructions/
│   ├── hooks/
│   ├── integrations/
│   └── mappings/
│
└── customer-project/             # Layer 3
    ├── frontend/
    ├── backend/
    ├── tests/
    ├── specs/
    └── README.md
```

The private project configuration repository serves as the primary configuration root of the managed workspace.

Repositories remain independently managed and do not need to share a common parent directory. A single private configuration repository may manage multiple deliverable project repositories.

Mandatory organizational requirements cannot be weakened by project-level configuration.

**Further reading:**

- [Repository Architecture](docs/SPECIFICATION.md#6-repository-architecture)
- [Configuration Resolution and Rule Composition](docs/SPECIFICATION.md#11-configuration-resolution-and-rule-composition)

## Clean Agent Environments

AgentCtl establishes dedicated, workspace-specific configuration environments while preserving existing personal agent configurations.

Each workspace is identified by the SHA-256 hash of the canonical absolute path of its private project configuration repository.

```text
workspaceHash = SHA256(
    canonicalAbsolutePath(privateProjectConfigRoot)
)
```

The resulting identity determines the managed configuration directories.

```text
~/
├── .codex/                       # Personal Codex
├── .claude/                      # Personal Claude Code
│
├── .codex-home/
│   ├── <workspace-a-hash>/
│   └── <workspace-b-hash>/
│
├── .claude-home/
│   ├── <workspace-a-hash>/
│   └── <workspace-b-hash>/
│
└── .devforge/
    ├── workspaces/
    └── cache/
```

AgentCtl selects the appropriate configuration directory through agent-specific mechanisms.

| Coding Agent | Configuration Mechanism |
|---|---|
| OpenAI Codex | `CODEX_HOME` |
| Claude Code | `CLAUDE_CONFIG_DIR` |

These variables are applied to the managed child process. The developer's global `HOME` variable and shell configuration remain unchanged.

All associated project repositories and subprojects can share the same managed agent environments.

Native development environments are supported. Docker is not required.

**Further reading:**

- [Workspace Identity](docs/SPECIFICATION.md#7-workspace-identity)
- [Local Filesystem Architecture](docs/SPECIFICATION.md#8-local-filesystem-architecture)
- [Agent Adapter Architecture](docs/SPECIFICATION.md#15-agent-adapter-architecture)

## Connecting Private Configuration and Project Repositories

AgentCtl uses declarative filesystem mappings to make internal engineering configuration available at locations recognized by native coding agents.

An assembled project workspace may look like this:

```text
customer-project/
├── frontend/
│   ├── src/
│   ├── AGENTS.md  -> managed Codex instructions
│   └── CLAUDE.md  -> managed Claude instructions
│
├── backend/
│   ├── src/
│   ├── AGENTS.md  -> managed Codex instructions
│   └── CLAUDE.md  -> managed Claude instructions
│
├── tests/
├── specs/
└── README.md
```

Depending on agent capabilities, AgentCtl uses symbolic links, generated files, managed copies, or native configuration references.

Existing project-owned files are preserved. Local-only mappings are managed independently of deliverable software artifacts and should be excluded from Git using repository-local exclusion mechanisms.

See [Filesystem Mapping Architecture](docs/SPECIFICATION.md#14-filesystem-mapping-architecture).

## Plugin Marketplace

AgentCtl consumes approved, independently versioned plugins from trusted DevForge marketplaces.

Plugins provide reusable engineering capabilities, including technology-specific instructions, skills, agents, hooks, validators, and MCP integrations.

Resolved plugin versions and artifact identities are recorded in a project lockfile, establishing a reproducible configuration baseline.

Publishing a new plugin release does not automatically modify installed project environments. Updates are resolved, validated, and applied through controlled operations.

**Further reading:**

- [Plugin Management](docs/SPECIFICATION.md#12-plugin-management)
- [Marketplace Integration](docs/SPECIFICATION.md#13-marketplace-integration)

## Getting Started

> AgentCtl is currently in the architecture and specification phase. The following examples describe the intended setup workflow and proposed command-line interface.

### 1. Configure the Project

The private project configuration repository declares the desired development environment.

Example `project.yaml`:

```yaml
apiVersion: devforge.io/v1alpha1
kind: Project

metadata:
  id: customer-project

spec:
  organization:
    source: organization-devforge

  repositories:
    - id: application
      path: ../customer-project

  agents:
    - codex
    - claude-code

  plugins:
    - id: engineering/frontend-react
      version: "^1.4.0"

    - id: engineering/backend-spring
      version: "^2.1.0"

    - id: quality/playwright
      version: "^1.0.0"

  specifications:
    source: repository
    repository: application
    path: specs/
```

Organizational configuration and marketplace sources must be established through trusted bootstrap configuration.

See [Configuration Contracts](docs/SPECIFICATION.md#10-configuration-contracts).

### 2. Initialize and Assemble the Workspace

```bash
cd customer-project-config

agentctl init
agentctl setup
agentctl doctor
```

AgentCtl registers the workspace, resolves dependencies, installs approved plugins, generates dedicated agent configurations, establishes filesystem mappings, and validates the resulting environment.

### 3. Start a Coding Agent

Navigate to an associated project repository or subdirectory.

```bash
cd ../customer-project/frontend

agentctl start codex
```

Alternatively:

```bash
agentctl start claude
```

AgentCtl automatically discovers the associated workspace, performs mandatory preflight validation, selects the managed configuration home, and starts the native coding agent within the requested working directory.

## Daily Development Workflow

```mermaid
flowchart TD
    A["Start Working"]
    B["agentctl doctor"]
    C["agentctl update --dry-run"]
    D["agentctl update"]
    E["agentctl start"]
    F["AI-Assisted Development"]
    G["Local Hooks & Validators"]
    H["Commit & Pull Request"]
    I["Independent CI & Human Review"]
    R["Resolve Blocking Issues"]

    A --> B
    B -->|Environment valid| C
    B -->|Blocking issues| R
    R --> B
    C -->|Authorized update required or selected| D
    D --> B
    C -->|No update required or selected| E
    E --> F --> G --> H --> I
```

Developers regularly validate their environment, review available updates, and start their preferred coding agent through AgentCtl.

Routine setup and repair preserve valid locked dependency versions. Dependency upgrades require an explicit update operation.

Managed agent startup is blocked when applicable mandatory requirements cannot be satisfied.

**Further reading:**

- [Diagnostics — Doctor](docs/SPECIFICATION.md#24-diagnostics--doctor)
- [Update Management](docs/SPECIFICATION.md#25-update-management)
- [Managed Agent Runtime](docs/SPECIFICATION.md#18-managed-agent-runtime)

## Command-Line Interface

| Command | Description |
|---|---|
| `agentctl init` | Register and initialize a workspace. |
| `agentctl setup` | Assemble or reconcile the managed environment. |
| `agentctl doctor` | Validate environment integrity and compliance. |
| `agentctl status` | Display the current environment state. |
| `agentctl update` | Resolve and apply authorized updates. |
| `agentctl rollback` | Restore a previously valid and still authorized configuration. |
| `agentctl start <agent>` | Start a managed coding agent. |

Additional command groups provide dedicated management capabilities for workspaces, plugins, marketplaces, hooks, policies, configurations, and agent adapters.

See the [Command-Line Interface Specification](docs/SPECIFICATION.md#28-command-line-interface) for the complete proposed command structure and execution semantics.

## Supported Coding Agents

AgentCtl uses an extensible adapter architecture to integrate native coding agents.

| Coding Agent | Integration Status |
|---|---|
| [OpenAI Codex](https://developers.openai.com/codex/) | Planned initial adapter |
| [Claude Code](https://code.claude.com/docs/en/overview) | Planned initial adapter |
| Additional coding agents | Future extension |

Native agent compatibility is subject to version-specific integration testing.

## Security and Governance

AgentCtl provides configuration management, governance integration, and environment validation. It is not an operating-system sandbox.

Dedicated configuration homes, symbolic links, Git exclusions, agent instructions, and local hooks do not inherently establish security or confidentiality boundaries.

Security-critical requirements must be supported by appropriate independent enforcement mechanisms, such as operating-system access controls, repository protections, and server-side validation.

Unsupported or unverified mandatory enforcement requirements must prevent compliant managed execution.

See [Security and Trust](docs/SPECIFICATION.md#27-security-and-trust).

## Documentation

| Resource | Description |
|---|---|
| [Technical Specification](docs/SPECIFICATION.md) | Detailed architecture, implementation contracts, and technical requirements. |
| [DevForge Framework](https://github.com/bechte/devforge-framework) | Framework architecture, principles, and governance model. |
| [Framework Specification](https://github.com/bechte/devforge-framework/blob/main/docs/SPECIFICATION.md) | Normative framework contracts and requirements. |
| [Implementation Roadmap](docs/SPECIFICATION.md#35-implementation-roadmap) | Planned implementation phases. |
| [Open Architecture Decisions](docs/SPECIFICATION.md#36-open-architecture-decisions) | Outstanding technical decisions. |

## Project Status

DevForge AgentCtl is currently in the architecture and specification phase.

The initial implementation focuses on native macOS and Linux development environments, workspace management, configuration isolation, and Codex and Claude Code integration.

Governance capabilities, marketplace integration, transactional updates, and Software Factory integration will be introduced progressively.

The documented CLI commands and configuration examples represent proposed implementation contracts.

Contributions to the architecture, implementation, adapters, and technical contracts are welcome.

## License

Copyright © 2026 Stefan Bechtold.

Licensed under the [Apache License, Version 2.0](https://www.apache.org/licenses/LICENSE-2.0).

SPDX-License-Identifier: Apache-2.0

---

**DevForge AgentCtl — One framework. Consistent environments. Your preferred coding agent.**