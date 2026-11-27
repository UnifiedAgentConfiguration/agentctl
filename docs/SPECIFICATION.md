# DevForge AgentCtl — Technical Specification

## 1. Purpose and Scope

DevForge AgentCtl is a command-line toolkit for assembling, configuring, validating, and maintaining reproducible AI-assisted software development environments.

AgentCtl implements the configuration model, plugin architecture, governance principles, and environment management requirements defined by the [DevForge Framework](https://github.com/bechte/devforge-framework).

The framework defines the architectural contracts. AgentCtl provides their technical implementation.

AgentCtl enables organizations to establish consistent development environments across independently managed projects without requiring developers to abandon their preferred coding agents, development tools, or native operating environments.

The primary responsibilities of AgentCtl are:

- Workspace initialization and discovery.
- Organizational configuration management.
- Project configuration management.
- Plugin discovery, resolution, installation, and updates.
- Configuration composition across framework layers.
- Agent-specific environment assembly.
- Separation of personal and managed agent configurations.
- Declarative filesystem mappings.
- Centralized hook management.
- Policy validation.
- Environment diagnostics.
- Controlled agent startup.
- Configuration provenance and reproducibility.

AgentCtl is intentionally designed as an independent CLI application rather than a replacement for existing AI coding agents.

## 2. Architectural References

AgentCtl implements the contracts defined by the [DevForge Framework Specification](https://github.com/bechte/devforge-framework/blob/main/docs/SPECIFICATION.md).

Relevant framework concepts include:

- Repository Architecture.
- Three-Layer Configuration Model.
- Rule Development and Composition.
- Plugin Architecture.
- Central Plugin Marketplace.
- Governance and Ownership.
- Project Configuration and Dependency Resolution.
- Environment Assembly.
- Agent Integration.
- Policy Enforcement and Validation.
- Security and Trust Model.

Framework-level requirements take precedence over implementation-specific convenience features.

The configuration examples in this specification represent proposed implementation contracts. They are subject to refinement before publication as stable schemas.

The keywords MUST, MUST NOT, SHOULD, SHOULD NOT, and MAY describe normative requirements in accordance with RFC 2119.

## 3. Design Goals

### 3.1 Native Development

AgentCtl MUST support native development environments.

Developers MUST NOT be required to execute coding agents inside Docker containers solely to obtain a managed configuration environment.

Containerized or virtualized execution MAY be introduced as an additional security or deployment mechanism.

### 3.2 Agent Independence

AgentCtl MUST separate its internal configuration model from agent-specific configuration formats.

Support for additional coding agents SHOULD be implemented through adapters without requiring changes to the core configuration model.

### 3.3 Configuration Isolation

Managed agent environments MUST be separated from personal agent configurations.

Developers SHOULD be able to continue using their personal coding agents independently of AgentCtl-managed project environments.

### 3.4 Declarative Configuration

The desired environment MUST be described through version-controlled configuration manifests.

Manual configuration changes MUST NOT be required to reproduce a managed environment.

### 3.5 Reproducibility

Equivalent configuration inputs, resolved plugin artifacts, and supported adapter versions SHOULD produce equivalent managed configurations.

Reproducibility does not imply deterministic AI-generated software.

### 3.6 Minimal Repository Intrusion

AgentCtl SHOULD avoid unnecessary modifications to deliverable project repositories.

Proprietary organizational configurations and private engineering knowledge MUST NOT be unintentionally included in customer deliverables.

### 3.7 Explicit Governance

Mandatory policies MUST NOT be silently overridden or ignored.

Unsupported mandatory requirements MUST prevent compliant agent startup unless an independently validated enforcement mechanism satisfies the requirement.

### 3.8 Operational Transparency

Every installed plugin, generated configuration, filesystem mapping, and effective policy SHOULD be traceable to its source.

AgentCtl SHOULD explain configuration conflicts and validation failures in actionable terms.

## 4. Non-Goals

AgentCtl is not intended to provide:

- A new AI coding agent.
- An AI inference platform.
- A language model.
- A replacement for Git.
- A replacement for CI/CD infrastructure.
- A mandatory container runtime.
- A project management system.
- A centralized identity provider.
- An operating-system security sandbox.
- A complete plugin registry server.
- Autonomous Software Factory orchestration in its initial implementation.

AgentCtl MAY integrate with these systems through defined interfaces.

## 5. System Architecture

### 5.1 Component Overview

```mermaid
flowchart TD
    CLI["AgentCtl CLI"]

    CLI --> WM["Workspace Manager"]
    CLI --> CM["Configuration Manager"]
    CLI --> PM["Plugin Manager"]
    CLI --> HM["Hook Manager"]
    CLI --> PE["Policy Engine"]
    CLI --> DM["Diagnostics Manager"]
    CLI --> RM["Runtime Manager"]

    WM --> CR["Configuration Resolver"]
    CM --> CR
    PM --> CR

    PM --> MC["Marketplace Client"]
    PM --> CACHE["Artifact Cache"]

    CR --> ER["Effective Configuration"]

    ER --> HM
    ER --> PE
    ER --> AM["Adapter Manager"]

    AM --> CA["Codex Adapter"]
    AM --> CL["Claude Code Adapter"]

    CA --> CE["Managed Codex Environment"]
    CL --> CLE["Managed Claude Environment"]

    DM --> CE
    DM --> CLE

    RM --> CE
    RM --> CLE
```

### 5.2 Component Responsibilities

| Component | Responsibility |
|---|---|
| CLI | Command parsing, input validation, interaction, and exit status. |
| Workspace Manager | Workspace registration, discovery, and repository associations. |
| Configuration Manager | Loading, validating, and tracking configuration sources. |
| Configuration Resolver | Combining applicable configuration layers and plugin contributions. |
| Plugin Manager | Plugin discovery, dependency resolution, installation, and updates. |
| Marketplace Client | Access to trusted plugin catalogs and artifact registries. |
| Artifact Cache | Local storage of verified, immutable plugin artifacts. |
| Hook Manager | Hook composition, installation, validation, and execution integration. |
| Policy Engine | Evaluation of machine-readable requirements and enforcement capabilities. |
| Adapter Manager | Selection and execution of agent-specific adapters. |
| Filesystem Mapper | Creation and maintenance of managed links and generated files. |
| Diagnostics Manager | Configuration integrity, drift detection, and compliance checks. |
| Runtime Manager | Controlled agent startup and session lifecycle management. |
| Update Manager | Transactional configuration and dependency updates. |
| State Store | Local workspace metadata, installation state, and provenance. |

### 5.3 Internal Dependency Model

The core configuration model MUST NOT depend on native Codex or Claude Code configuration formats.

Agent adapters MUST depend on explicitly defined internal interfaces.

Marketplace transport implementations MUST be replaceable independently of dependency resolution.

Filesystem operations SHOULD be encapsulated to support platform-specific behavior, transaction management, and automated testing.

## 6. Repository Architecture

AgentCtl supports the repository responsibilities defined by the DevForge Framework.

A reference workspace consists of:

```text
workspace/
├── organization-devforge/
├── customer-project-config/
└── customer-project/
```

The repositories MAY be located in unrelated filesystem directories.

Physical proximity is not a requirement.

### 6.1 Organization Repository

The organization repository contains centrally maintained standards and trusted marketplace configuration.

```text
organization-devforge/
├── organization.yaml
├── policies/
├── instructions/
├── hooks/
├── validators/
├── integrations/
└── marketplace/
    ├── catalog.yaml
    ├── trusted-publishers.yaml
    └── revocations.yaml
```

AgentCtl treats the organization repository as the authoritative source of mandatory organizational requirements.

Its trusted identity and approved revision MUST be established independently of project-level configuration.

### 6.2 Private Project Configuration Repository

The private project configuration repository is the primary configuration root of an AgentCtl-managed workspace.

```text
customer-project-config/
├── project.yaml
├── devforge.lock.yaml
├── instructions/
│   ├── project.md
│   ├── frontend.md
│   └── backend.md
├── hooks/
├── policies/
├── integrations/
├── mappings/
└── adapters/
    ├── codex/
    └── claude-code/
```

This repository contains internal project-specific engineering knowledge and configuration.

It MUST be possible to manage this repository independently of the deliverable software repository.

### 6.3 Project Repository

The project repository contains deliverable software and project-owned documentation.

```text
customer-project/
├── frontend/
├── backend/
├── services/
├── tests/
├── specs/
│   ├── architecture/
│   └── domains/
├── AGENTS.md
└── README.md
```

AgentCtl MUST preserve existing project-owned configuration files.

Generated configurations MAY reference internal configuration sources, but internal artifacts MUST NOT be unintentionally committed into the project repository.

### 6.4 Multiple Project Repositories

A private project configuration repository MAY manage multiple deliverable repositories.

```text
workspace/
├── customer-project-config/
├── customer-frontend/
├── customer-backend/
└── customer-infrastructure/
```

All associated repositories MAY share the same managed agent configuration home.

Repository-specific and directory-specific instructions remain independently scoped.

## 7. Workspace Identity

### 7.1 Identity Source

A managed workspace is identified by the canonical absolute filesystem path of its private project configuration repository.

The identity MUST NOT be derived from:

- The current working directory of a subproject.
- The project display name alone.
- The current Git branch.
- The repository remote URL alone.
- The selected coding agent.

This allows multiple associated repositories and subprojects to share a consistent managed environment.

### 7.2 Canonical Path Resolution

AgentCtl MUST resolve the private configuration repository root before calculating the workspace identity.

The resolution process MUST:

1. Identify the private project configuration root.
2. Resolve the path to an absolute filesystem path.
3. Remove redundant path components.
4. Resolve symbolic links using operating-system filesystem semantics.
5. Apply platform-appropriate path canonicalization.
6. Serialize the canonical path using a documented encoding.
7. Calculate the workspace hash.

Raw shell `PWD` values MUST NOT be used without canonicalization.

The initial supported identity algorithm is proposed as:

```text
identitySource = canonicalAbsolutePath(privateProjectConfigRoot)

workspaceHash = lowercaseHex(
    SHA256(
        UTF8(identitySource)
    )
)
```

The complete SHA-256 hexadecimal representation SHOULD be used as the directory identifier.

Truncated hashes MAY be supported in user-facing output, but MUST NOT replace the full internal identity.

### 7.3 Example

```text
Private project configuration root:

/Users/developer/work/customer-project-config

Identity:

SHA256(
  "/Users/developer/work/customer-project-config"
)
```

The resulting hash is used consistently across AgentCtl and supported agent environments.

### 7.4 Identity Characteristics

The workspace identity is intentionally local to the filesystem location.

Consequently:

- Two clones at different locations have distinct identities.
- Developers using different filesystem paths have distinct local identities.
- Different subdirectories within the same private configuration repository share its identity.
- Renaming or moving the private configuration repository changes its identity.
- Resolving the same repository through a symbolic link SHOULD produce the same identity.

The workspace hash does not identify a project globally.

Logical project identity SHOULD be declared separately through the project manifest.

### 7.5 Workspace Relocation

AgentCtl SHOULD provide an explicit migration operation for relocated workspaces.

```bash
agentctl workspace migrate \
  --from /old/path/customer-project-config \
  --to /new/path/customer-project-config
```

Migration MUST validate both identities and detect conflicting target state.

Existing agent sessions and caches MUST NOT be migrated automatically when they may contain absolute path references or incompatible workspace metadata.

The initial implementation MAY require environment reconstruction and provide explicit, optional state migration.

### 7.6 Identity Security

A filesystem path hash is an organizational identifier, not a security mechanism.

It MUST NOT be used as an authentication token, encryption key, or authorization credential.

## 8. Local Filesystem Architecture

### 8.1 Personal Environments

Existing personal coding agent configurations remain unchanged.

Typical personal locations include:

```text
~/.codex/
~/.claude/
```

AgentCtl MUST NOT use these directories as the default destination for managed project configuration.

### 8.2 AgentCtl State

The proposed AgentCtl state root is:

```text
~/.devforge/
├── config.yaml
├── organizations/
├── workspaces/
│   └── <workspace-hash>/
│       ├── workspace.json
│       ├── desired-state.json
│       ├── installed-state.json
│       ├── provenance.json
│       ├── mappings.json
│       ├── diagnostics/
│       ├── transactions/
│       └── locks/
└── cache/
    ├── catalogs/
    └── artifacts/
        └── sha256/
```

Platform-specific standard application data directories MAY be supported through explicit configuration.

AgentCtl state MUST distinguish between:

- Declared configuration.
- Resolved desired state.
- Successfully installed state.
- Runtime-generated state.
- Diagnostic evidence.

### 8.3 Managed Codex Environments

```text
~/.codex-home/
└── <workspace-hash>/
    ├── config.toml
    ├── AGENTS.md
    ├── hooks.json
    ├── skills/
    └── ...
```

This directory represents the managed Codex configuration and runtime context.

The native Codex runtime may create additional files and directories.

AgentCtl MUST distinguish generated configuration from agent-owned mutable runtime state.

### 8.4 Managed Claude Code Environments

```text
~/.claude-home/
└── <workspace-hash>/
    ├── settings.json
    ├── CLAUDE.md
    ├── agents/
    ├── skills/
    └── ...
```

This directory represents the managed Claude Code configuration and runtime context.

The directory layout is illustrative. Actual supported files and discovery behavior MUST be verified by the corresponding adapter.

### 8.5 Combined Filesystem Model

```mermaid
flowchart LR
    O["Organization Repository"]
    P["Private Project Config Repository"]
    R["Project Repository"]

    P --> H["Canonical Root Path"]
    H --> S["SHA-256 Workspace Identity"]

    O --> A["AgentCtl"]
    P --> A
    R --> A

    S --> A

    A --> D["~/.devforge/workspaces/HASH"]
    A --> C["~/.codex-home/HASH"]
    A --> CL["~/.claude-home/HASH"]

    P --> M["Managed Filesystem Mappings"]
    M --> R

    C --> CE["Codex Runtime"]
    CL --> CLE["Claude Code Runtime"]
```

### 8.6 Agent Environment Ownership

AgentCtl owns generated configuration artifacts explicitly recorded in its installed-state manifest.

The coding agent owns runtime state such as session history, temporary caches, and other native operational files.

AgentCtl MUST NOT remove or overwrite agent-owned state during routine setup, repair, or update operations.

## 9. Workspace Registration and Discovery

### 9.1 Workspace Registration

A workspace is registered through initialization against a private project configuration repository.

```bash
cd customer-project-config

agentctl init
```

Initialization SHOULD:

1. Locate and validate the project manifest.
2. Resolve the canonical private configuration root.
3. Calculate the workspace identity.
4. Resolve the trusted organization configuration reference.
5. Validate associated repository locations.
6. Register workspace ownership and associations.
7. Initialize local state directories.

Initialization MUST NOT silently establish trust in an arbitrary organization source declared by an untrusted repository.

### 9.2 Workspace Metadata

Illustrative local registration metadata:

```json
{
  "schemaVersion": 1,
  "workspaceHash": "<sha256>",
  "projectId": "customer-project",
  "configurationRoot": "/work/customer-project-config",
  "organizationId": "example-organization",
  "repositories": [
    {
      "id": "application",
      "root": "/work/customer-project"
    }
  ]
}
```

Local registration information MUST NOT be committed into deliverable repositories.

### 9.3 Workspace Discovery

AgentCtl commands SHOULD work from both:

- The private project configuration repository.
- Any registered project repository or its subdirectories.

The discovery algorithm MUST:

1. Canonicalize the current working directory.
2. Evaluate explicitly supplied workspace selectors.
3. Identify registered configuration and project roots containing the current path.
4. Resolve the most specific unambiguous registered association.
5. Reject ambiguous workspace selection.

Explicit selection MAY be provided through:

```bash
agentctl --workspace /work/customer-project-config doctor
```

AgentCtl MUST NOT silently execute against an unrelated workspace.

### 9.4 Nested Workspaces

Nested repositories and overlapping workspace registrations require explicit handling.

If multiple workspaces claim the same effective working directory, AgentCtl MUST either resolve the association deterministically according to documented rules or require explicit workspace selection.

## 10. Configuration Contracts

### 10.1 Configuration Formats

The proposed primary configuration format is YAML.

All stable contracts SHOULD have machine-readable schemas.

The initial API version is proposed as:

```yaml
apiVersion: devforge.io/v1alpha1
```

Parsers MUST reject ambiguous or unsafe configuration constructs, including duplicate keys and unsupported executable YAML extensions.

Unknown fields SHOULD be rejected for stable schemas unless explicitly designated as extension fields.

### 10.2 Project Manifest

The private project configuration repository contains a `project.yaml` manifest.

```yaml
apiVersion: devforge.io/v1alpha1
kind: Project

metadata:
  id: customer-project
  name: Customer Project

spec:
  organization:
    source: organization-devforge

  repositories:
    - id: application
      path: ../customer-project

      scopes:
        - id: frontend
          path: frontend

        - id: backend
          path: backend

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

  instructions:
    - path: instructions/project.md

    - path: instructions/frontend.md
      scope:
        repository: application
        directory: frontend

    - path: instructions/backend.md
      scope:
        repository: application
        directory: backend
```

AgentCtl-specific configuration SHOULD use explicitly versioned extension contracts rather than silently extending framework-level schemas.

### 10.3 Organization Configuration

```yaml
apiVersion: devforge.io/v1alpha1
kind: Organization

metadata:
  id: example-organization

spec:
  marketplace:
    catalog: marketplace/catalog.yaml

  requiredPlugins:
    - id: security/core
      version: ">=2.0.0 <3.0.0"

  policies:
    - path: policies/security.yaml
      mandatory: true

    - path: policies/quality.yaml
      mandatory: true
```

The organization configuration is authoritative only when its source identity and revision have been established through trusted bootstrap configuration.

### 10.4 Local AgentCtl Configuration

Machine-specific configuration MUST be separated from portable project configuration.

```yaml
schemaVersion: 1

organizationSources:
  example-organization:
    path: /work/organization-devforge

runtime:
  codex:
    executable: codex

  claude-code:
    executable: claude

filesystem:
  mappingStrategy: symlink
```

Local configuration MUST NOT weaken mandatory organizational policies.

Executable resolution SHOULD use trusted absolute paths or validated executable discovery.

### 10.5 Lockfile

Resolved plugin dependencies MUST be recorded in a lockfile.

```yaml
apiVersion: devforge.io/v1alpha1
kind: EnvironmentLock

plugins:
  - id: security/core
    version: 2.2.1
    digest: "<sha256-artifact-digest>"

  - id: engineering/frontend-react
    version: 1.4.3
    digest: "<sha256-artifact-digest>"

  - id: engineering/backend-spring
    version: 2.1.0
    digest: "<sha256-artifact-digest>"
```

The complete lockfile contract SHOULD additionally record configuration revisions, trusted artifact sources, transitive dependencies, and adapter compatibility information.

Machine-specific absolute paths SHOULD NOT be part of a portable project lockfile.

## 11. Configuration Resolution and Rule Composition

### 11.1 Input Sources

The Configuration Resolver consumes:

1. Trusted organizational configuration.
2. Mandatory organizational plugins.
3. Private project configuration.
4. Selected project plugins.
5. Applicable project repository instructions.
6. Agent-specific adapter configuration.
7. Applicable runtime capability information.

### 11.2 Authority Model

The effective configuration MUST preserve the authority model defined by the DevForge Framework.

Lower-authority contributions MUST NOT weaken mandatory higher-authority requirements.

Plugin installation alone does not grant organizational policy authority.

### 11.3 Composition Strategies

| Contribution | Composition Strategy |
|---|---|
| Mandatory policies | Cumulative enforcement. |
| Denied capabilities | Union of applicable denials. |
| Allowed capabilities | Intersection of mandatory restrictions. |
| Required plugins | Dependency and version resolution. |
| Hooks | Ordered composition with explicit identity validation. |
| Validators | Union of applicable requirements. |
| Instructions | Scope-aware composition with source provenance. |
| Optional defaults | Explicit precedence rules. |
| MCP integrations | Identity-aware configuration resolution. |

AgentCtl MUST NOT implement mandatory policy resolution through generic last-write-wins merging.

### 11.4 Effective Configuration Model

The resolver produces an agent-independent effective configuration representation.

```text
EffectiveConfiguration
├── WorkspaceIdentity
├── OrganizationRevision
├── ProjectRevision
├── RepositoryScopes
├── ResolvedPlugins
├── Instructions
├── Policies
├── Hooks
├── Validators
├── Integrations
├── FilesystemMappings
├── AgentRequirements
└── Provenance
```

The effective configuration MUST be validated before adapter generation.

### 11.5 Scope Resolution

Rules and instructions MAY apply to:

- The entire organization.
- A project.
- A repository.
- A directory.
- A file pattern.
- A technology stack.
- An agent capability.
- A lifecycle event.

Directory scopes MUST be evaluated against normalized repository-relative paths.

Scoped rules MUST NOT be allowed to escape their declared repository boundaries.

### 11.6 Conflict Detection

AgentCtl MUST detect machine-readable conflicts, including:

- Incompatible version constraints.
- Duplicate identifiers with incompatible definitions.
- Missing mandatory dependencies.
- Contradictory structured policy requirements.
- Ambiguous filesystem mappings.
- Unsupported mandatory adapter capabilities.

Natural-language contradictions cannot be resolved reliably by deterministic configuration merging.

AgentCtl SHOULD preserve their provenance and MAY provide advisory semantic validation.

## 12. Plugin Management

### 12.1 Plugin Responsibilities

AgentCtl consumes plugins conforming to DevForge plugin contracts.

Plugin capabilities MAY include:

- Skills.
- Agent definitions.
- Instructions.
- Policies.
- Hooks.
- Validators.
- Integration definitions.
- Templates.
- Adapter-specific resources.

DevForge plugins are not necessarily equivalent to native Codex or Claude Code plugins.

### 12.2 Plugin Installation Lifecycle

```mermaid
flowchart LR
    D["Discover"]
    R["Resolve Dependencies"]
    F["Fetch Artifact"]
    V["Verify Integrity"]
    C["Cache Artifact"]
    I["Compose Contributions"]
    A["Generate Adapter Configuration"]
    T["Validate Installation"]

    D --> R --> F --> V --> C --> I --> A --> T
```

### 12.3 Dependency Resolution

The Plugin Manager MUST:

1. Collect required organizational and project dependencies.
2. Retrieve trusted release metadata.
3. Evaluate version constraints.
4. Resolve transitive dependencies.
5. Detect dependency cycles.
6. Reject revoked releases.
7. Validate framework and adapter compatibility.
8. Produce a deterministic resolution result.
9. Record resolved artifact identities.

An existing valid lockfile SHOULD be preferred during ordinary setup.

Dependency version upgrades require an explicit update operation.

### 12.4 Artifact Verification

Before installing an artifact, AgentCtl MUST verify:

- Its expected cryptographic digest.
- Its plugin identity.
- Its declared version.
- Its source trust.
- Applicable revocation status.
- Manifest validity.
- Applicable signature or provenance requirements.

A digest mismatch MUST prevent installation.

Transport security alone is not sufficient to establish artifact identity.

### 12.5 Artifact Cache

Verified artifacts SHOULD be cached by cryptographic digest.

```text
~/.devforge/cache/artifacts/sha256/
└── <digest>/
    ├── plugin.yaml
    ├── skills/
    ├── instructions/
    ├── hooks/
    └── validators/
```

Cached package contents MUST be treated as immutable by AgentCtl.

Mutable plugin runtime state MUST be stored separately.

Verification MUST account for possible local cache modification.

Read-only filesystem permissions alone do not establish tamper resistance against the executing user.

### 12.6 Safe Artifact Extraction

Archive extraction MUST reject:

- Absolute archive paths.
- Path traversal.
- Entries escaping the extraction root.
- Unsupported device files.
- Unsafe symbolic or hard links.
- Duplicate conflicting entries.
- Unreasonable archive expansion.
- Unsupported executable content.

Installation MUST NOT automatically execute arbitrary package installation scripts.

Executable hooks and validators require explicit trust according to organizational policy.

### 12.7 Plugin Removal

Removing a selected plugin MUST NOT remove a required organizational dependency.

Plugin removal MUST account for reverse dependencies.

Generated adapter configuration and mappings MUST be reconciled after successful removal.

Shared cached artifacts MUST NOT be deleted while referenced by other installed environments.

## 13. Marketplace Integration

### 13.1 Marketplace Client

AgentCtl provides a client abstraction for trusted DevForge marketplaces.

A marketplace may consist of:

- A version-controlled catalog.
- An artifact repository.
- An OCI registry.
- A package registry.
- An authenticated HTTPS service.

No dedicated marketplace server implementation is required for the initial AgentCtl release.

### 13.2 Client Interface

Conceptual internal interface:

```text
MarketplaceClient
├── loadCatalog()
├── searchPlugins(query)
├── getPluginMetadata(pluginId)
├── listReleases(pluginId)
├── getRelease(pluginId, version)
├── fetchArtifact(release)
├── getRevocations()
└── verifySourceTrust()
```

Transport-specific details MUST remain outside the core dependency resolver.

### 13.3 Marketplace Trust

Trusted marketplace sources MUST be established through approved configuration.

Project manifests MUST NOT silently introduce arbitrary artifact sources capable of bypassing organizational trust.

External plugin sources MAY be supported subject to organizational policy.

### 13.4 Offline Operation

AgentCtl MAY support offline setup and validation using previously verified catalogs and cached artifacts.

Offline operation MUST distinguish cached evidence from current remote verification.

Organizations MAY define a maximum permitted age for cached trust and revocation information.

If mandatory freshness requirements cannot be met, managed execution MUST be blocked.

### 13.5 Release Lifecycle

Publishing a new marketplace release MUST NOT automatically modify installed project environments.

AgentCtl SHOULD distinguish:

- Available updates.
- Recommended updates.
- Mandatory updates.
- Deprecated releases.
- Revoked releases.

Revoked releases MUST NOT be restored through rollback.

## 14. Filesystem Mapping Architecture

### 14.1 Purpose

Filesystem mappings expose private project configuration and resolved plugin resources through locations recognized by native coding agents.

Mappings are particularly relevant for monorepositories with directory-specific instructions.

### 14.2 Supported Mapping Strategies

AgentCtl SHOULD support the following strategies:

| Strategy | Behavior |
|---|---|
| Symbolic link | References an existing source file or directory. |
| Generated file | Produces a derived configuration artifact. |
| Managed copy | Copies approved content into a controlled destination. |
| Native configuration reference | Uses a supported agent-specific reference mechanism. |

Symbolic links are preferred for simple local mappings where supported and appropriate.

Generated files are preferred when multiple contributions must be composed into a single native configuration artifact.

### 14.3 Declarative Mapping Contract

Illustrative AgentCtl-specific mapping definition:

```yaml
apiVersion: agentctl.devforge.io/v1alpha1
kind: FilesystemMappings

mappings:
  - id: frontend-codex-instructions

    source:
      type: generated
      artifact: codex/frontend/AGENTS.md

    target:
      repository: application
      path: frontend/AGENTS.md

    strategy: symlink

    collisionPolicy: fail

    visibility: local-only

  - id: backend-claude-instructions

    source:
      type: generated
      artifact: claude/backend/CLAUDE.md

    target:
      repository: application
      path: backend/CLAUDE.md

    strategy: symlink

    collisionPolicy: fail

    visibility: local-only
```

The contract is proposed and requires schema validation before implementation.

### 14.4 Reference Project Layout

```text
customer-project-config/
├── project.yaml
├── devforge.lock.yaml
└── instructions/
    ├── frontend.md
    └── backend.md

customer-project/
├── frontend/
│   ├── src/
│   └── AGENTS.md
│       -> managed generated instructions
├── backend/
│   ├── src/
│   └── CLAUDE.md
│       -> managed generated instructions
├── specs/
└── README.md
```

Generated instruction artifacts MAY be stored within the AgentCtl workspace state rather than directly modifying the private configuration repository.

### 14.5 Source and Destination Validation

Before creating a mapping, AgentCtl MUST validate:

- The declared source exists.
- The source belongs to an approved configuration or artifact root.
- The destination belongs to an associated repository or managed agent home.
- Path traversal is not possible.
- Existing parent links do not redirect the destination outside permitted roots.
- The mapping does not introduce a cycle.
- The target does not conflict with user-owned content.

Validation MUST use filesystem-aware path operations rather than string-prefix comparisons alone.

### 14.6 Collision Handling

AgentCtl MUST NOT overwrite existing project-owned files or directories by default.

When a native instruction filename is already tracked in Git, the adapter MUST preserve the existing content.

Applicable alternatives include:

- Native instruction import mechanisms, where supported.
- Explicitly approved composition.
- Managed configuration references.
- An alternative supported discovery location.
- Reporting an unresolved configuration conflict.

If no compliant mapping is possible, environment assembly MUST fail rather than silently replace project files.

### 14.7 Managed Mapping Metadata

Every installed mapping MUST be recorded.

```json
{
  "id": "frontend-codex-instructions",
  "strategy": "symlink",
  "source": "/managed/generated/codex/frontend/AGENTS.md",
  "target": "/work/customer-project/frontend/AGENTS.md",
  "ownership": "agentctl",
  "sourceDigest": "<sha256>",
  "visibility": "local-only"
}
```

This metadata enables deterministic repair, drift detection, and cleanup.

### 14.8 Mapping Drift

AgentCtl MUST detect:

- Missing mappings.
- Broken symbolic links.
- Unexpected link destinations.
- Modified generated files.
- Source digest mismatches.
- Destination ownership conflicts.
- Mappings that have become tracked by Git.

Repair operations MUST only modify artifacts owned by AgentCtl.

### 14.9 Git Exclusion

Local-only mappings into Git working trees SHOULD be excluded using repository-local exclusion mechanisms, such as the path returned by:

```bash
git rev-parse --git-path info/exclude
```

AgentCtl MUST NOT assume that `.git` is always a physical directory.

Linked worktrees and submodules require Git-aware path resolution.

AgentCtl SHOULD avoid modifying tracked `.gitignore` files solely for internal configuration.

Git exclusions do not protect already tracked files and can be overridden by forced staging.

A Git exclusion mechanism is not a confidentiality boundary.

Server-side scanning and repository policies SHOULD provide independent protection against accidental disclosure.

## 15. Agent Adapter Architecture

### 15.1 Adapter Responsibilities

An adapter translates the effective DevForge configuration into a native coding agent environment.

Each adapter MUST define:

- Supported agent identification.
- Supported agent versions.
- Configuration discovery behavior.
- Configuration home selection.
- Instruction generation.
- Plugin capability mappings.
- Hook integration.
- MCP integration.
- Runtime launch behavior.
- Diagnostics and verification.
- Known limitations.

### 15.2 Adapter Interface

Conceptual interface:

```text
AgentAdapter
├── identify()
├── detectInstallation()
├── detectVersion()
├── getCapabilities()
├── validateRequirements(configuration)
├── planConfiguration(configuration)
├── generateConfiguration(plan)
├── planMappings(configuration)
├── validateEnvironment(environment)
├── verifyHookIntegration(environment)
├── buildLaunchSpecification(context)
└── migrateConfiguration(previousVersion)
```

Adapters MUST NOT silently discard unsupported mandatory contributions.

### 15.3 Capability Model

Capabilities SHOULD describe more than simple availability.

Illustrative representation:

```yaml
capabilities:
  instructions:
    supported: true
    scoped: true

  hooks:
    supported: true
    events:
      pre-tool-use:
        supported: true
        blocking: true
        verification: runtime-test-required

  configurationHome:
    supported: true

  securityIsolation:
    supported: false
```

Capability assertions MUST be specific to the tested agent version and execution mode.

The existence of a configuration field is not sufficient proof that its intended behavior is enforced.

### 15.4 Compatibility Matrix

AgentCtl SHOULD maintain a compatibility matrix containing:

- Native agent versions.
- Adapter versions.
- Supported configuration mechanisms.
- Supported instruction scopes.
- Hook events and blocking semantics.
- Supported plugin contributions.
- Authentication requirements.
- Known compatibility restrictions.
- Tested operating systems.

Unknown agent versions SHOULD produce a compatibility warning or require validation before compliant startup.

## 16. Codex Adapter

### 16.1 Configuration Home

The proposed Codex environment is located at:

```text
~/.codex-home/<workspace-hash>/
```

The Codex adapter is intended to select this directory through the native `CODEX_HOME` mechanism.

Illustrative launch:

```bash
CODEX_HOME="$HOME/.codex-home/$WORKSPACE_HASH" codex
```

AgentCtl MUST set this variable only for the managed child process and its descendants.

It MUST NOT permanently modify the developer's shell profile.

It MUST NOT replace the operating-system `HOME` variable by default.

The complete effect of `CODEX_HOME`, including authentication and discovery of additional resources, MUST be verified against supported Codex CLI versions.

### 16.2 Configuration Generation

The adapter SHOULD generate or manage applicable native configuration resources.

```text
~/.codex-home/<workspace-hash>/
├── config.toml
├── AGENTS.md
├── hooks.json
└── skills/
```

Actual directory and file support is dependent on Codex capabilities.

The adapter MUST distinguish:

- AgentCtl-generated resources.
- Approved native configuration contributions.
- Native runtime state.
- Externally managed configuration.

### 16.3 Instruction Discovery

Codex recognizes `AGENTS.md` as a repository instruction convention.

Its documented instruction discovery includes global guidance and directory-specific guidance along the repository-to-working-directory hierarchy.

AgentCtl SHOULD:

- Generate workspace-level instructions.
- Preserve applicable repository instructions.
- Generate scoped instruction contributions.
- Detect native override files and conflicting discovery behavior.
- Validate instruction size limits and truncation risks.

A generated global instruction file does not establish immutable policy enforcement.

Native instruction precedence MUST be considered when composing mandatory guidance.

### 16.4 Codex Hooks

The Codex adapter MAY integrate with supported native hook mechanisms, including native hook configuration files and configuration tables.

The adapter MUST verify:

- Supported hook events.
- Matcher syntax.
- Execution behavior.
- Blocking semantics.
- Native trust approval requirements.
- Configuration source precedence.
- Interaction with project and plugin hooks.

Codex may combine hooks from multiple native sources.

AgentCtl MUST account for independently discovered hooks and MUST NOT assume that a generated hook file represents the complete effective native hook configuration.

Automatic bypass of native hook trust mechanisms MUST NOT be the default.

### 16.5 Codex Authentication

Managed Codex environments require an appropriate authentication strategy.

AgentCtl MUST NOT blindly copy personal authentication files into all managed environments.

Supported authentication strategies MAY include:

- Native authentication within the managed environment.
- Authorized environment-provided credentials.
- Explicitly approved shared credential mechanisms.
- Organization-managed provider access.

Credential handling MUST be compatible with the supported Codex version and organizational security policy.

## 17. Claude Code Adapter

### 17.1 Configuration Home

The proposed Claude Code environment is located at:

```text
~/.claude-home/<workspace-hash>/
```

Claude Code documents `CLAUDE_CONFIG_DIR` as the mechanism for relocating user-level configuration and associated data.

Illustrative launch:

```bash
CLAUDE_CONFIG_DIR="$HOME/.claude-home/$WORKSPACE_HASH" \
  claude
```

AgentCtl MUST set this variable only for the managed child process and its descendants.

The global operating-system `HOME` variable remains unchanged.

### 17.2 Configuration Generation

The adapter SHOULD manage applicable native resources.

```text
~/.claude-home/<workspace-hash>/
├── settings.json
├── CLAUDE.md
├── agents/
└── skills/
```

Additional native state and configuration files may exist.

The adapter MUST verify which files are relocated through `CLAUDE_CONFIG_DIR` and which remain subject to separate native discovery mechanisms.

### 17.3 Configuration Sources

Claude Code supports multiple configuration scopes, including:

- User configuration.
- Shared project configuration.
- Project-local configuration.
- Managed organizational configuration.

AgentCtl MUST account for all applicable sources.

Relocating the user configuration directory does not necessarily disable project configuration, externally managed settings, or other native configuration mechanisms.

Externally imposed managed settings MUST be respected.

### 17.4 Instruction Discovery

The adapter SHOULD generate and compose applicable `CLAUDE.md` contributions using supported native discovery and import mechanisms.

It MUST preserve existing project-owned instructions.

Directory-specific instructions MUST be validated against actual Claude Code discovery behavior.

AgentCtl MUST NOT assume that Claude Code discovers instructions using exactly the same algorithm as Codex.

### 17.5 Claude Code Hooks

Claude Code hook configuration SHOULD be generated through supported settings and hook mechanisms.

The adapter MUST verify:

- Supported hook events.
- Matcher expressions.
- Invocation payloads.
- Exit behavior.
- Blocking behavior.
- Timeout semantics.
- Native trust requirements.
- Configuration precedence.
- Runtime configuration changes.

Where Claude Code can reload configuration during a session, AgentCtl MUST account for the possibility of configuration drift after startup.

### 17.6 Claude Code Authentication

The adapter MUST support an explicit authentication strategy.

Personal credentials and global account state MUST NOT be replicated without an approved mechanism.

Native account configuration, credential stores, and organization-managed authentication require version-specific validation.

## 18. Managed Agent Runtime

### 18.1 Runtime Launch Sequence

```mermaid
sequenceDiagram
    participant D as Developer
    participant C as AgentCtl
    participant V as Diagnostics Manager
    participant A as Agent Adapter
    participant R as Native Agent

    D->>C: agentctl start codex
    C->>C: Discover workspace
    C->>V: Validate installed environment
    V-->>C: Validation result

    alt Mandatory requirements satisfied
        C->>A: Build launch specification
        A-->>C: Executable, arguments, environment
        C->>R: Start native agent
        R-->>D: Interactive session
    else Invalid environment
        C-->>D: Block startup and explain failure
    end
```

### 18.2 Launch Context

A launch specification SHOULD contain:

```text
LaunchSpecification
├── Executable
├── Arguments
├── WorkingDirectory
├── EnvironmentVariables
├── EnvironmentRemovalList
├── WorkspaceIdentity
├── AgentConfigurationHome
└── ValidationResult
```

AgentCtl SHOULD use direct process execution APIs.

Shell interpolation of untrusted project paths or arguments MUST be avoided.

### 18.3 Working Directory

When starting an agent from a registered project repository, the native process SHOULD retain the requested working directory.

When starting from the private configuration repository, AgentCtl SHOULD select an explicitly configured default project repository or require a repository selection.

The private configuration repository remains the workspace identity root, regardless of the runtime working directory.

### 18.4 Environment Variables

AgentCtl MUST apply agent-specific configuration variables without modifying the parent process environment.

Inherited environment variables SHOULD be evaluated against applicable policy.

Variables capable of redirecting configuration, injecting executable code, changing credentials, or bypassing restrictions MUST be handled explicitly.

AgentCtl MUST NOT indiscriminately forward every inherited environment variable in a governed execution profile.

### 18.5 Native Argument Forwarding

Native agent arguments MAY be forwarded through an explicit separator.

```bash
agentctl start codex -- <native-agent-arguments>
```

Arguments that override mandatory configuration, disable hooks, bypass permissions, or otherwise weaken governed execution MUST be rejected or handled according to the active policy.

An unrestricted forwarding mechanism MUST NOT undermine mandatory requirements.

### 18.6 Process Lifecycle

AgentCtl SHOULD preserve native interactive terminal behavior.

It SHOULD support:

- Standard input and output forwarding.
- Terminal capabilities.
- Exit status propagation.
- Signal handling.
- Graceful termination.
- Child process cleanup.

Platform-specific process lifecycle behavior MUST be tested.

## 19. Hook Management

### 19.1 Hook Sources

Hooks MAY originate from:

- Organizational configuration.
- Mandatory plugins.
- Selected project plugins.
- Private project configuration.
- Project repository configuration.

The Hook Manager MUST preserve source identity, authority, scope, and mandatory status.

### 19.2 Hook Definition

Illustrative hook declaration:

```yaml
apiVersion: agentctl.devforge.io/v1alpha1
kind: Hook

metadata:
  id: governance/commit-message

spec:
  event: git.commit-msg

  mandatory: true

  execution:
    type: process
    executable: validators/commit-message
    arguments:
      - "${event.messageFile}"

  timeoutSeconds: 10

  failureMode: block

  order: 100
```

Variable references MUST be evaluated through a constrained, typed substitution mechanism.

They MUST NOT be treated as arbitrary shell expressions.

Executable paths MUST resolve to trusted content.

### 19.3 Abstract Hook Events

| Event | Intended Purpose |
|---|---|
| environment.setup | Validate environment assembly. |
| environment.validate | Execute diagnostic checks. |
| agent.start | Validate managed agent startup. |
| agent.pre-tool-use | Evaluate supported tool invocation restrictions. |
| agent.post-tool-use | Inspect supported tool execution results. |
| agent.stop | Execute session completion checks. |
| git.pre-commit | Validate pending changes. |
| git.commit-msg | Validate commit messages. |
| git.pre-push | Perform fast pre-push checks. |
| integration.validate | Represent independent CI validation requirements. |

Not every event is available through every native agent.

The adapter MUST report unsupported event mappings.

### 19.4 Hook Composition

Hooks MUST be composed using explicit identifiers and ordering semantics.

Mandatory hooks cannot be disabled by lower-authority configuration.

Duplicate hook identifiers with conflicting implementations MUST be rejected.

Where hooks require ordering, dependencies MUST be validated and cycles rejected.

AgentCtl MUST NOT depend on native parallel hook execution to provide a deterministic mandatory execution sequence.

### 19.5 Hook Dispatcher

AgentCtl SHOULD provide a deterministic dispatcher for hook chains it owns.

```mermaid
flowchart TD
    E["Native Hook Event"]
    D["AgentCtl Hook Dispatcher"]

    E --> D
    D --> P1["Mandatory Organization Hooks"]
    P1 --> P2["Mandatory Adopted Plugin Hooks"]
    P2 --> P3["Additional Applicable Hooks"]
    P3 --> R["Aggregated Result"]
    R --> N["Native Event Response"]
```

The dispatcher can control the ordering of its own handlers.

It cannot automatically control independently configured native hooks.

### 19.6 Execution Semantics

Hook execution MUST support:

- Explicit executable identity.
- Typed arguments.
- Defined working directory.
- Timeout.
- Structured input.
- Output limits.
- Failure classification.
- Redaction of sensitive information.
- Defined blocking or advisory behavior.

Blocking hooks MUST execute synchronously when the native event supports synchronous blocking.

Background hooks MUST NOT be used to claim prevention of an operation that has already proceeded.

### 19.7 Failure Behavior

Mandatory hook failures MUST result in the defined blocking behavior.

Failure conditions include:

- Non-successful execution.
- Timeout.
- Missing executable.
- Malformed result.
- Unsupported required event mapping.
- Failed integrity validation.

Advisory hook failures MAY be reported without blocking execution.

### 19.8 Hook Result Contract

Conceptual normalized result:

```json
{
  "hookId": "governance/commit-message",
  "status": "failed",
  "decision": "block",
  "code": "INVALID_COMMIT_MESSAGE",
  "message": "Commit message does not match the required convention.",
  "durationMs": 12
}
```

Adapters translate normalized hook decisions into native event responses.

Native exit codes and response formats MUST be interpreted according to the respective agent's contract.

## 20. Git Hook Integration

### 20.1 Supported Git Hooks

Initial Git integration SHOULD support:

- `pre-commit`
- `commit-msg`
- `pre-push`

### 20.2 Existing Git Hooks

AgentCtl MUST inspect existing hook configuration before installing managed hooks.

It MUST account for:

- Existing native hooks.
- `core.hooksPath`.
- Linked Git worktrees.
- Shared repository state.
- Existing hook management tools.

AgentCtl MUST NOT blindly replace an existing hook directory or hook manager.

### 20.3 Installation Strategy

AgentCtl MAY install a managed dispatcher into an approved hook location.

Existing hooks SHOULD be preserved through explicitly defined chaining when safe and compatible.

If existing hooks cannot be composed without changing their behavior, AgentCtl MUST report the conflict.

### 20.4 Verification

Git hook verification SHOULD include functional tests rather than file existence checks alone.

For example, the `commit-msg` integration SHOULD be tested against:

- A valid commit message.
- An invalid commit message.
- A missing validator.
- A validator execution failure.

The test MUST avoid creating unintended commits in the project repository.

### 20.5 Enforcement Limitations

Git hooks are bypassable through supported Git options, direct configuration changes, alternate execution paths, and other mechanisms.

Authoritative integration rules MUST be enforced independently through repository protections and CI where required.

## 21. Policy Engine

### 21.1 Responsibilities

The Policy Engine evaluates machine-readable framework requirements against the effective configuration and available enforcement mechanisms.

It MUST distinguish:

- Declared requirements.
- Applicable requirements.
- Configured enforcement mechanisms.
- Verified enforcement mechanisms.
- Unsupported capabilities.
- Unverified conditions.
- Actual policy violations.

### 21.2 Policy Evaluation

```mermaid
flowchart TD
    P["Applicable Policies"]
    C["Effective Configuration"]
    A["Adapter Capabilities"]
    X["External Enforcement Evidence"]

    P --> E["Policy Engine"]
    C --> E
    A --> E
    X --> E

    E --> R["Policy Evaluation Results"]

    R --> O["Compliant"]
    R --> W["Warnings"]
    R --> B["Blocking Violations"]
    R --> U["Unverified Requirements"]
```

Unverified mandatory requirements MUST NOT be treated as compliant.

### 21.3 Policy Contract

Illustrative framework-level policy:

```yaml
apiVersion: devforge.io/v1alpha1
kind: Policy

metadata:
  id: security/protected-secrets

spec:
  mandatory: true

  scope:
    type: organization

  requirement:
    description: Prevent unauthorized access to protected secrets

  enforcement:
    requiredCapabilities:
      - protected-resource-access-control

  failureMode: block
```

A policy requiring actual protection of secret files cannot be satisfied solely by natural-language instructions.

A command matcher that blocks obvious attempts to read `.env` files is insufficient to establish complete access protection.

Operating-system permissions, sandboxing, credential isolation, or equivalent independent enforcement may be necessary.

### 21.4 Policy Results

The Policy Engine SHOULD produce structured results.

```json
{
  "policyId": "security/protected-secrets",
  "authority": "organization",
  "mandatory": true,
  "status": "unverified",
  "severity": "blocking",
  "reason": "Required resource access controls cannot be verified."
}
```

### 21.5 Policy Exceptions

AgentCtl MUST NOT provide a generic command-line bypass for mandatory organizational policies.

Policy exceptions, where supported, MUST originate from an authorized governance mechanism and SHOULD include:

- Scope.
- Expiration.
- Approving authority.
- Reason.
- Affected policy.
- Auditable identity.

An exception MUST NOT be inferred from local developer preference.

## 22. MCP and External Integrations

### 22.1 Integration Model

MCP server definitions and other external integrations MAY originate from the framework configuration layers and approved plugins.

AgentCtl SHOULD compose these definitions into supported native agent configurations.

### 22.2 Integration Identity

Each integration MUST have a stable identifier.

Conflicting definitions for the same identifier MUST be resolved explicitly.

Project configuration MUST NOT silently replace a mandatory integration with an untrusted endpoint.

### 22.3 Integration Definition

Illustrative configuration:

```yaml
apiVersion: agentctl.devforge.io/v1alpha1
kind: Integration

metadata:
  id: project-knowledge

spec:
  type: mcp

  transport:
    type: stdio

    executable: approved-mcp-server

    arguments:
      - "--project"
      - customer-project

  credentials:
    references:
      - name: PROJECT_ACCESS_TOKEN
        source: environment

  trust:
    required: true
```

The actual native MCP representation is adapter-specific.

### 22.4 Credential References

Integration configuration SHOULD reference credentials without embedding their values.

AgentCtl MUST NOT distribute secrets through:

- Plugin artifacts.
- Project manifests.
- Lockfiles.
- Generated diagnostic reports.
- Version-controlled configuration.

### 22.5 Integration Validation

Diagnostics SHOULD distinguish:

- Valid configuration.
- Executable availability.
- Credential availability.
- Endpoint reachability.
- Authentication success.
- Capability availability.

Network connectivity tests and authenticated remote operations SHOULD be explicit and avoid unintended external side effects.

## 23. Setup and Environment Assembly

### 23.1 Setup Semantics

```bash
agentctl setup
```

Setup assembles the desired workspace environment using the declared configuration and existing valid dependency lock.

Setup MUST be idempotent.

Repeated execution with equivalent inputs SHOULD produce no unnecessary configuration changes.

### 23.2 Setup Algorithm

1. Discover the workspace.
2. Acquire the workspace mutation lock.
3. Load trusted organizational configuration.
4. Load and validate project configuration.
5. Inspect applicable repository instructions.
6. Resolve required plugin dependencies.
7. Verify marketplace and artifact trust.
8. Load or retrieve required artifacts.
9. Compose the effective configuration.
10. Validate mandatory policies.
11. Evaluate adapter compatibility.
12. Generate a filesystem and configuration change plan.
13. Detect ownership conflicts.
14. Stage generated configuration.
15. Install or reconcile managed filesystem mappings.
16. Install applicable hook integrations.
17. Validate the resulting environment.
18. Commit the successfully installed state.
19. Release the workspace lock.

If validation fails, setup MUST NOT report success.

### 23.3 Setup Without a Lockfile

If no lockfile exists, setup MAY perform initial dependency resolution.

The resulting lockfile MUST be written to the designated private project configuration location.

Creating or modifying a version-controlled lockfile MUST be reported explicitly.

### 23.4 Dry-Run Mode

```bash
agentctl setup --dry-run
```

Dry-run mode MUST produce a change plan without modifying the workspace, managed agent homes, repository mappings, or persistent dependency lock.

Network access and cache behavior during dry-run SHOULD be explicitly documented.

### 23.5 Repair Mode

```bash
agentctl setup --repair
```

Repair mode SHOULD reconcile drift against the existing declared and locked configuration.

It MUST NOT implicitly upgrade plugin dependencies.

It MUST NOT overwrite unowned files.

## 24. Diagnostics — Doctor

### 24.1 Purpose

```bash
agentctl doctor
```

Doctor is the central environment verification command.

It provides developers with an actionable report of environment integrity, configuration consistency, dependency status, and mandatory policy compliance.

Doctor MUST distinguish verification from remediation.

### 24.2 Diagnostic Categories

| Category | Examples |
|---|---|
| Workspace | Registration, identity, associated repositories. |
| Organization | Trusted source, revision, mandatory policies. |
| Configuration | Schema validity, composition, unresolved conflicts. |
| Dependencies | Lockfile consistency, missing plugins, version constraints. |
| Marketplace | Trust metadata, catalog freshness, release status. |
| Artifacts | Digest verification and local integrity. |
| Filesystem | Managed mappings, ownership, permissions, drift. |
| Agents | Executable availability, supported versions. |
| Agent Homes | Correct configuration home and generated resources. |
| Hooks | Installation, native registration, functional behavior. |
| Policies | Applicability and verified enforcement. |
| Integrations | Configuration and optional connectivity checks. |
| Git | Hook configuration, exclusions, accidental tracking. |

### 24.3 Diagnostic Statuses

Each check SHOULD return one of:

```text
PASS
WARN
FAIL
UNKNOWN
SKIPPED
```

`UNKNOWN` and `SKIPPED` MUST NOT be treated as successful verification of mandatory requirements.

### 24.4 Example Output

```text
DevForge AgentCtl — Environment Doctor

Workspace: customer-project
Identity: 39c7...a41d

PASS  Workspace registration
PASS  Organization configuration
PASS  Project manifest
PASS  Plugin lockfile
PASS  Artifact integrity
PASS  Codex configuration home
PASS  Claude Code configuration home
PASS  Managed filesystem mappings

WARN  React plugin update available

FAIL  Mandatory commit-message hook missing
      Run: agentctl setup --repair

UNKNOWN  Secret access protection
         Required OS enforcement not verified

Result: NON-COMPLIANT
Managed agent startup blocked.
```

### 24.5 Diagnostic Modes

```bash
agentctl doctor
agentctl doctor --quick
agentctl doctor --full
agentctl doctor --online
agentctl doctor --json
```

Proposed behavior:

- `--quick`: inexpensive local integrity and configuration checks.
- `--full`: comprehensive checks, including safe functional verification.
- `--online`: explicitly requests remote trust and marketplace freshness checks.
- `--json`: returns machine-readable diagnostic results.

These modes MAY be combined where their semantics are compatible.

Doctor MUST document which checks are not performed in each mode.

### 24.6 Functional Hook Verification

Hook verification SHOULD use controlled fixtures.

Functional verification MUST NOT:

- Modify production application files.
- Execute unintended business transactions.
- Access protected secrets.
- Create unintended Git commits.
- Trigger external deployment operations.

A generated hook configuration passing schema validation does not prove that native hook execution is functional.

### 24.7 Daily Validation

Regular execution of `agentctl doctor` SHOULD be part of managed development workflows.

Managed startup MUST perform at least the mandatory preflight checks required by organizational policy.

Organizations MAY require a recent successful full diagnostic run.

Scheduled diagnostic execution is optional and SHOULD be configurable.

## 25. Update Management

### 25.1 Update Semantics

```bash
agentctl update
```

An update operation evaluates newer trusted configuration revisions and compatible plugin releases.

Unlike setup, update MAY change the desired dependency resolution.

### 25.2 Update Preview

```bash
agentctl update --dry-run
```

The preview SHOULD identify:

- Current and proposed organizational revisions.
- Current and proposed plugin versions.
- Added and removed dependencies.
- New mandatory policies.
- Changed executable hooks.
- Deprecated or revoked releases.
- Required adapter updates.
- Configuration migration requirements.
- Expected filesystem changes.

### 25.3 Update Workflow

```mermaid
flowchart TD
    A["Update Requested"]
    B["Refresh Trusted Metadata"]
    C["Resolve Candidate State"]
    D["Validate Compatibility"]
    E["Stage Configuration"]
    F["Validate Candidate"]
    G["Activate Configuration"]
    H["Verify Installed State"]
    I["Commit Successful Update"]
    R["Recover or Roll Back"]

    A --> B --> C --> D --> E --> F
    F -->|Valid| G --> H
    H -->|Valid| I
    F -->|Invalid| R
    H -->|Invalid| R
```

### 25.4 Transactional Updates

AgentCtl SHOULD validate candidate configurations before activation.

A transaction journal MUST record mutations needed for recovery.

Single-file replacement SHOULD use atomic filesystem operations where supported.

Updates spanning multiple repositories and filesystems cannot be assumed to provide a single atomic transaction.

AgentCtl MUST explicitly manage partial activation and recovery.

### 25.5 Concurrent Sessions

AgentCtl MUST account for coding agents currently using managed configuration files.

The initial implementation SHOULD reject environment-changing operations while affected managed sessions are active unless a verified safe update strategy exists.

Native configuration hot-reload behavior MUST NOT be assumed to provide atomic updates.

### 25.6 Rollback

```bash
agentctl rollback
```

Rollback SHOULD restore the most recent valid installed configuration state.

It MUST revalidate:

- Current mandatory organizational requirements.
- Plugin revocation status.
- Artifact integrity.
- Configuration compatibility.

Rollback MUST NOT restore a configuration that is no longer authorized.

### 25.7 Daily Updates

Organizations MAY establish a daily update-check policy.

Daily update checks SHOULD NOT imply uncontrolled daily dependency upgrades.

The recommended distinction is:

- Automatically check for required updates.
- Report compatible optional updates.
- Apply permitted updates explicitly.
- Block managed execution when mandatory requirements are no longer satisfied.

## 26. State Management and Concurrency

### 26.1 State Model

AgentCtl distinguishes:

| State | Meaning |
|---|---|
| Declared | Configuration expressed by source manifests. |
| Resolved | Configuration after dependency and rule resolution. |
| Installed | Successfully activated local configuration. |
| Observed | Actual environment detected during diagnostics. |

Drift occurs when observed state differs from the intended installed state.

### 26.2 Configuration Fingerprint

AgentCtl SHOULD calculate a fingerprint over canonicalized effective configuration inputs.

The fingerprint SHOULD include:

- Organization configuration revision and content identity.
- Project configuration identity.
- Resolved plugin digests.
- Applicable repository instruction identities.
- Adapter versions.
- Mapping definitions.
- Schema versions.

The workspace path hash and configuration fingerprint are distinct concepts.

The workspace hash identifies where a local workspace belongs.

The configuration fingerprint identifies which effective configuration has been resolved.

### 26.3 Locking

Mutating operations MUST acquire appropriate workspace locks.

Shared artifact cache mutations additionally require cache-level coordination.

Locking MUST account for:

- Concurrent AgentCtl processes.
- Interrupted operations.
- Stale lock metadata.
- Active managed sessions.

A simple PID file alone is insufficient to establish reliable process ownership because process identifiers may be reused.

### 26.4 Recovery

AgentCtl SHOULD detect incomplete transactions during startup.

Recovery MUST avoid silently overwriting user-owned changes created after an interrupted transaction.

Unrecoverable ownership conflicts MUST be reported with explicit repair guidance.

## 27. Security and Trust

### 27.1 Security Model

AgentCtl is a configuration and governance tool.

It is not inherently a tamper-resistant security boundary.

The security model MUST distinguish:

- Configuration isolation.
- Artifact integrity.
- Policy compliance.
- Process isolation.
- Resource access control.
- Independent enforcement.

### 27.2 Configuration Isolation Versus Sandboxing

The following mechanisms provide configuration separation but do not inherently restrict filesystem access:

- Dedicated `CODEX_HOME`.
- Dedicated `CLAUDE_CONFIG_DIR`.
- Dedicated configuration directories.
- Generated instruction files.
- Symbolic links.
- Local hook configuration.

A coding agent running with the developer's operating-system permissions may still be capable of accessing personal files, other repositories, credentials, and unmanaged configuration.

### 27.3 Personal Configuration Leakage

AgentCtl SHOULD inspect relevant native discovery mechanisms for unintended configuration inheritance.

Potential sources include:

- Personal agent configuration.
- Parent-directory instruction files.
- System-managed settings.
- Project-local configuration.
- Environment variables.
- Native plugin discovery.
- Global Git configuration.
- Credential stores.

Externally managed security configuration MUST NOT be disabled merely because a clean agent environment is requested.

### 27.4 Executable Plugin Trust

Hooks, validators, skills containing scripts, and external integration definitions may introduce executable behavior.

AgentCtl MUST require appropriate trust before enabling executable plugin contributions.

Executable artifacts SHOULD run with the minimum permissions required.

### 27.5 Secrets

AgentCtl MUST NOT log or serialize credential values into:

- State reports.
- Lockfiles.
- Diagnostic output.
- Transaction journals.
- Effective configuration reports.

Credential references MAY be recorded without revealing their values.

### 27.6 Filesystem Permissions

Managed configuration directories containing private information SHOULD be accessible only to the appropriate local user and authorized processes.

Recommended POSIX defaults include restrictive directory and file permissions where applicable.

Windows implementations SHOULD use equivalent access control mechanisms.

These permissions do not prevent modification by the owning user.

### 27.7 Bypass Resistance

AgentCtl can block startup through its managed entry point.

It cannot inherently prevent a developer from launching a native coding agent directly.

Organizations requiring mandatory usage of managed environments MUST establish independent controls appropriate to their security requirements.

## 28. Command-Line Interface

### 28.1 Global Options

```text
agentctl [global-options] <command>

Global options:
  --workspace <path>
  --json
  --verbose
  --quiet
  --no-color
  --version
  --help
```

Exact option names and placement are proposed contracts.

### 28.2 Core Commands

| Command | Responsibility |
|---|---|
| `agentctl init` | Register and initialize a workspace. |
| `agentctl setup` | Assemble or reconcile the desired environment. |
| `agentctl doctor` | Validate managed environment integrity and compliance. |
| `agentctl status` | Display declared, resolved, and installed state. |
| `agentctl update` | Resolve and apply authorized configuration updates. |
| `agentctl rollback` | Restore a previously valid configuration. |
| `agentctl start <agent>` | Start a managed coding agent. |

### 28.3 Workspace Commands

```bash
agentctl workspace list
agentctl workspace info
agentctl workspace migrate
agentctl workspace remove
```

Workspace removal MUST preserve deliverable repositories and user-owned files.

Agent-owned session data SHOULD be preserved by default.

### 28.4 Plugin Commands

```bash
agentctl plugin search
agentctl plugin list
agentctl plugin info engineering/frontend-react

agentctl plugin install engineering/frontend-react
agentctl plugin update engineering/frontend-react
agentctl plugin remove engineering/frontend-react
```

Plugin mutation commands SHOULD update the declarative project configuration and resolved lockfile through a controlled operation.

They MUST NOT create undocumented local dependency overrides.

### 28.5 Marketplace Commands

```bash
agentctl marketplace list
agentctl marketplace refresh
agentctl marketplace search react
agentctl marketplace info engineering/frontend-react
```

Marketplace commands MUST respect organizational trust configuration.

### 28.6 Hook Commands

```bash
agentctl hooks list
agentctl hooks verify
agentctl hooks status
```

Hook commands MUST report source authority and applicable scope.

Mandatory hooks MUST NOT be disabled through ordinary CLI management commands.

### 28.7 Policy Commands

```bash
agentctl policy list
agentctl policy validate
agentctl policy explain security/protected-secrets
```

Policy explanations SHOULD identify the source requirement and the available enforcement evidence.

### 28.8 Configuration Commands

```bash
agentctl config inspect
agentctl config explain
agentctl config diff
```

These commands SHOULD expose a redacted effective configuration and its provenance.

### 28.9 Agent Commands

```bash
agentctl agent list
agentctl agent info codex
agentctl agent info claude-code
```

Agent commands SHOULD expose detected versions, adapter compatibility, and supported capabilities.

### 28.10 Runtime Commands

```bash
agentctl start codex
agentctl start claude
```

`claude` MAY be accepted as a CLI alias for the canonical adapter identifier `claude-code`.

## 29. Exit Codes and Machine-Readable Output

### 29.1 Exit Codes

The following exit codes are proposed for AgentCtl management commands.

| Code | Meaning |
|---|---|
| 0 | Successful operation. |
| 1 | Unclassified operational failure. |
| 2 | Invalid CLI arguments. |
| 10 | Invalid or unresolved workspace. |
| 11 | Invalid configuration. |
| 12 | Dependency resolution failure. |
| 13 | Artifact verification or trust failure. |
| 14 | Filesystem mapping conflict. |
| 15 | Unsupported mandatory adapter capability. |
| 16 | Mandatory policy violation or missing evidence. |
| 17 | Environment drift requiring repair. |
| 18 | Update or transaction failure. |
| 19 | Workspace locked or concurrent operation detected. |
| 20 | Mandatory remote verification unavailable. |

Warnings alone SHOULD NOT cause a nonzero exit status unless explicitly configured.

### 29.2 Native Agent Exit Codes

After successful managed startup, AgentCtl SHOULD propagate the native child process exit status.

Native process exit codes may overlap with AgentCtl management error codes.

Machine-readable launch results SHOULD therefore distinguish preflight failures from child-process termination.

### 29.3 JSON Output

```json
{
  "schemaVersion": 1,
  "command": "doctor",
  "workspace": "customer-project",
  "status": "non-compliant",
  "exitCode": 16,
  "checks": [
    {
      "id": "policy.secret-access",
      "status": "unknown",
      "mandatory": true,
      "message": "Required access protection cannot be verified."
    }
  ]
}
```

Machine-readable output SHOULD remain versioned independently of human-readable terminal formatting.

## 30. Observability and Provenance

### 30.1 Effective Configuration Provenance

AgentCtl SHOULD explain where effective contributions originate.

```text
Rule: governance/commit-message
Source: organization-devforge
Authority: mandatory organization policy
Scope: all project repositories
Enforcement: Git commit-msg hook and CI
Status: verified locally
```

Local verification and independent CI verification MUST remain distinct.

### 30.2 Logging

Diagnostic logs SHOULD include:

- Command identity.
- Workspace identity.
- Relevant configuration revisions.
- Operation outcome.
- Timing information.
- Structured error codes.

Sensitive configuration values and agent conversation content MUST NOT be logged by default.

### 30.3 Telemetry

The initial implementation SHOULD operate without mandatory external telemetry.

Optional telemetry, if introduced, MUST be explicitly documented and SHOULD be opt-in.

## 31. Implementation Architecture

### 31.1 Recommended Repository Structure

```text
devforge-agentcli/
├── README.md
├── LICENSE
├── docs/
│   ├── SPECIFICATION.md
│   └── adr/
├── schemas/
├── src/
│   ├── cli/
│   ├── workspace/
│   ├── configuration/
│   ├── resolution/
│   ├── plugins/
│   ├── marketplace/
│   ├── mappings/
│   ├── hooks/
│   ├── policies/
│   ├── adapters/
│   │   ├── codex/
│   │   └── claude-code/
│   ├── runtime/
│   ├── diagnostics/
│   ├── updates/
│   ├── security/
│   └── state/
├── tests/
│   ├── unit/
│   ├── integration/
│   ├── adapters/
│   ├── security/
│   └── fixtures/
└── examples/
```

The final structure MAY be adapted to the selected implementation language.

### 31.2 Implementation Language

The implementation language remains an architecture decision.

Suitable candidates include:

- Go.
- Rust.
- TypeScript.

A self-contained native executable, reliable filesystem operations, straightforward process management, cross-platform distribution, and maintainable dependency resolution are important selection criteria.

Go is the proposed initial preference due to its suitability for portable CLI applications.

This is a recommendation rather than a finalized requirement.

### 31.3 Core Architectural Constraints

The implementation SHOULD use:

- Explicit domain models.
- Typed configuration contracts.
- Dependency inversion for external integrations.
- Testable filesystem abstractions.
- Testable process execution abstractions.
- Deterministic configuration resolution.
- Structured diagnostic results.
- Adapter-specific compatibility boundaries.

CLI command handlers SHOULD orchestrate application services rather than contain configuration resolution or filesystem implementation logic directly.

## 32. Platform Compatibility

### 32.1 Initial Platforms

The initial implementation SHOULD prioritize:

- macOS on Apple Silicon and Intel.
- Linux on x86-64 and ARM64.

Windows support MAY be introduced after the initial native development implementation.

### 32.2 Platform Considerations

Platform-specific validation MUST account for:

- Filesystem case sensitivity.
- Symbolic link support.
- File ownership and permissions.
- Executable resolution.
- Path normalization.
- Unicode path handling.
- Process signal behavior.
- Terminal behavior.
- Atomic filesystem replacement.
- Git worktree discovery.

### 32.3 Windows

A future Windows implementation MUST explicitly address:

- Drive letters and UNC paths.
- Case-insensitive path semantics.
- Junctions and symbolic link permissions.
- Windows process execution behavior.
- Native credential storage.
- Application data directories.

Windows compatibility MUST NOT be claimed solely because the selected implementation language supports Windows compilation.

## 33. Testing Strategy

### 33.1 Unit Tests

Unit tests SHOULD verify:

- Workspace identity calculation.
- Path canonicalization.
- Manifest validation.
- Rule authority.
- Scope resolution.
- Dependency resolution.
- Hook ordering.
- Policy evaluation.
- Mapping plan generation.
- Configuration fingerprints.

### 33.2 Integration Tests

Integration tests SHOULD cover:

- Workspace initialization.
- Multi-repository association.
- Plugin artifact installation.
- Generated configuration.
- Symbolic link creation.
- Existing file collision handling.
- Git exclusions.
- Configuration updates.
- Rollback and recovery.
- Concurrent operation handling.

### 33.3 Adapter Contract Tests

Each adapter MUST have version-specific contract tests.

Tests SHOULD validate:

- Configuration home selection.
- Native configuration discovery.
- Scoped instruction discovery.
- Native hook invocation.
- Blocking hook behavior.
- Unsupported capability handling.
- Credential strategy.
- Runtime process environment.

Fixture-based tests alone are insufficient to establish native agent compatibility.

Actual native-agent integration testing is required for supported version claims.

### 33.4 Security Tests

Security-focused tests SHOULD include:

- Malicious archive traversal.
- Unsafe symbolic link targets.
- Destination path escapes.
- Untrusted marketplace metadata.
- Tampered artifact contents.
- Revoked plugin installation attempts.
- Duplicate policy identifiers.
- Mandatory restriction overrides.
- Unsafe native argument forwarding.
- Secret exposure in diagnostic output.
- Interrupted transaction recovery.

### 33.5 Reproducibility Tests

Equivalent configuration inputs SHOULD produce equivalent resolved configuration and generated artifacts.

Tests MUST distinguish deterministic configuration from machine-specific metadata and agent-owned runtime state.

## 34. Acceptance Criteria

### 34.1 Workspace Identity

- The configuration repository root determines the workspace hash.
- Starting from associated subdirectories resolves the same workspace.
- Starting through a symbolic link resolves the canonical workspace identity.
- Different checkout locations produce distinct local identities.
- Ambiguous workspace registration prevents implicit selection.

### 34.2 Clean Agent Environments

- Managed Codex and Claude Code environments use their designated workspace-specific configuration locations.
- Personal configuration directories are not modified by AgentCtl setup.
- Agent-specific environment variables are applied to the managed process.
- Global shell configuration is not modified.
- Agent-owned mutable runtime state is preserved during ordinary updates.

### 34.3 Configuration Composition

- Mandatory organizational requirements remain effective.
- Private project and repository contributions are correctly scoped.
- Incompatible structured requirements prevent successful assembly.
- Effective configuration provenance is available.
- Unsupported mandatory adapter capabilities block startup.

### 34.4 Plugin Management

- Plugins are resolved from trusted sources.
- Required organizational plugins cannot be removed.
- Compatible transitive dependencies are resolved.
- Verified artifact digests are recorded.
- Revoked artifacts cannot be newly installed.
- Ordinary setup preserves valid locked dependency versions.

### 34.5 Mapping Management

- Managed mappings reference approved sources.
- Existing project-owned files are preserved.
- Broken mappings are detected.
- Unauthorized destinations are rejected.
- Local-only generated artifacts receive appropriate Git exclusion handling.
- Cleanup removes only AgentCtl-owned artifacts.

### 34.6 Hook Management

- Mandatory hooks cannot be disabled by project configuration.
- Hook sources and ordering are traceable.
- Supported blocking hooks are functionally verified.
- Existing Git hook integrations are preserved or explicitly reconciled.
- Unsupported mandatory hooks prevent compliant execution.

### 34.7 Diagnostics

- Doctor reports configuration integrity and drift.
- Mandatory unknown or failed checks prevent compliant startup.
- Diagnostic results contain actionable error information.
- Machine-readable output is available.
- Credential values are excluded from reports.

### 34.8 Updates

- Optional updates do not silently change locked dependencies.
- Updates are previewable.
- Failed activation can be detected and recovered.
- Rollback respects current governance and revocations.
- Concurrent mutations are prevented.

## 35. Implementation Roadmap

### Phase 1 — Core Workspace Management

Deliver:

- CLI foundation.
- Workspace registration and discovery.
- Canonical path hashing.
- Local state management.
- Project manifest validation.
- Dedicated agent configuration homes.
- Basic Codex and Claude Code adapters.
- Managed agent startup.
- Initial doctor command.
- Basic filesystem mappings.

### Phase 2 — Configuration and Governance

Deliver:

- Three-layer configuration resolution.
- Rule composition and provenance.
- Scoped instruction generation.
- Mandatory policy validation.
- Hook dispatcher.
- Native agent hook integration.
- Git hook integration.
- Functional diagnostics.

### Phase 3 — Plugin Marketplace

Deliver:

- Marketplace client abstraction.
- Plugin catalog resolution.
- Dependency resolution.
- Artifact verification.
- Shared artifact cache.
- Lockfile management.
- Plugin installation and updates.
- Revocation handling.

### Phase 4 — Operational Maturity

Deliver:

- Transactional update management.
- Rollback and recovery.
- Advanced drift detection.
- Improved compatibility matrices.
- Integration validation.
- Platform expansion.
- Security hardening.
- Automated release distribution.

### Phase 5 — Software Factory Integration

Future capabilities MAY include:

- Non-interactive managed agent execution.
- Machine-readable execution contracts.
- Agent session orchestration interfaces.
- External workflow integration.
- Auditable validation events.
- Managed execution in remote environments.

The initial AgentCtl implementation MUST NOT depend on Software Factory availability.

## 36. Open Architecture Decisions

| Decision | Proposed Direction |
|---|---|
| Implementation language | Go preferred; final decision pending. |
| Workspace identity | SHA-256 of canonical private configuration repository path. |
| Managed Codex home | `~/.codex-home/<workspace-hash>/` |
| Managed Claude home | `~/.claude-home/<workspace-hash>/` |
| AgentCtl state root | `~/.devforge/` |
| Portable configuration | Versioned YAML manifests. |
| Local state representation | Structured JSON initially. |
| Schema validation | JSON Schema or equivalent. |
| Marketplace transport | Registry-independent abstraction. |
| Artifact format | Immutable, digest-addressable packages. |
| Artifact signing | Trusted provenance and signature verification. |
| Filesystem mappings | Symbolic links and generated files. |
| Credential sharing | Explicit, adapter-specific strategy. |
| Native plugin handling | Adapter-managed translation or approved native installation. |
| Hook dispatcher | Deterministic AgentCtl-owned execution chain. |
| External enforcement verification | Explicit evidence contracts. |
| Offline trust freshness | Organization-configurable requirements. |
| Windows support | Deferred beyond initial POSIX implementation. |
| Workspace migration | Explicit migration or reconstruction. |
| Agent version support | Tested compatibility matrix. |

These decisions SHOULD be documented through Architecture Decision Records before the corresponding contracts are stabilized.

## 37. Native Agent Reference Documentation

Native agent integration requirements are subject to the actual capabilities of supported agent versions.

The following documentation sources are relevant:

### Codex

- [Codex documentation](https://developers.openai.com/codex/)
- [Codex prompting guide and instruction discovery](https://developers.openai.com/cookbook/examples/gpt-5/codex_prompting_guide)
- [OpenAI plugin packaging documentation](https://developers.openai.com/plugins/build/plugins)

### Claude Code

- [Claude Code settings and configuration scopes](https://code.claude.com/docs/en/settings)
- [Claude Code documentation](https://code.claude.com/docs/en/overview)

Native configuration examples in this specification describe intended adapter behavior.

They MUST NOT be treated as proof of end-to-end compatibility.

Supported agent versions and verified behavior MUST be recorded during implementation.

## 38. Framework Compatibility

AgentCtl SHOULD identify the DevForge Framework specification version it implements.

A compatibility claim MUST distinguish between:

- Implemented framework contracts.
- Partially implemented requirements.
- Unsupported requirements.
- Verified native agent capabilities.
- Planned features.

AgentCtl MUST NOT advertise full framework conformance before the corresponding requirements have been implemented and validated.

## 39. License

Copyright © 2026 Stefan Bechtold.

Licensed under the [Apache License, Version 2.0](https://www.apache.org/licenses/LICENSE-2.0).

SPDX-License-Identifier: Apache-2.0

---

**DevForge AgentCtl — Reproducible, governed, and extensible AI development environments.**