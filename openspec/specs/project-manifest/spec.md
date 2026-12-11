# Private project manifest

## Purpose

Define the `project.yaml` contract. The private repository contains portable relative project paths and source references; the developer's checkout path is stored locally by setup.

## Requirements

### Requirement: Parse the current project shape

AgentCtl SHALL accept `kind: project`, `apiVersion: devforge@v0.0.1`, nonempty `id` and `name`, one or both agents (`codex`, `claude-code`), optional `marketplaces`, and a `project` with `repository`, `specification`, optional `environmentVariables`, project-wide `plugins`, `skills`, and optional `paths`. Each path MAY add `environmentVariables` and `skills`. Unknown fields and invalid values SHALL be rejected with a correction.

#### Scenario: Root project

- **WHEN** `project.paths` is absent or `[]`
- **THEN** the repository root is the only project root

#### Scenario: Monorepo

- **WHEN** `project.paths` contains `frontend` and `backend`
- **THEN** those paths are resolved relative to the code repository root and must exist there

#### Scenario: Project-wide plugin

- **WHEN** `project.plugins` declares `spring-boot@team-catalog`
- **THEN** setup installs it once in the managed agent home shared by all starts in that repository

#### Scenario: Legacy path plugin

- **WHEN** `project.paths[0].plugins` is present and nonempty
- **THEN** validation rejects it with a migration message and does not widen its scope silently

### Requirement: Accept explicit Git and marketplace sources

`project.repository` SHALL be an object with `type` and `source`, following the marketplace source notation. `github` accepts `owner/repo`; `remote` accepts a Git URL; `local` accepts an absolute, home-relative, or private-root-relative directory. A Git-backed repository MAY set `ref` or include `#branchOrTagOrCommit` in `source`, but not both. A local repository SHALL NOT set `ref`. Marketplaces SHALL have no AgentCtl-assigned ID; their native name comes from the registered marketplace manifest. Each entry SHALL have one of `local`, `github`, or `remote` source types. A GitHub marketplace uses `owner/repo`; a remote marketplace uses a Git URL; a local marketplace uses an absolute, home-relative, or private-root-relative path. Git marketplace `ref` and `sparse` are optional; a ref MAY be in `source` or `ref`, but not both. `git@https://...` SHALL be rejected as invalid Git syntax.

#### Scenario: Remote marketplace at a branch

- **WHEN** a remote marketplace declares `source: https://host/owner/repo.git` and `ref: main`
- **THEN** AgentCtl passes that source and ref to the applicable native agent marketplace command

### Requirement: Validate scopes, variables, and plugin references

Each Marketplace MAY set `agentctl: true` to opt in to profile metadata under the repository root's `.agentctl/` directory. The default is false. `plugins: false` disables plugin registration, which is enabled by default. These flags are valid for local, GitHub, and remote sources; at least one capability MUST remain enabled. Organization-wide settings use a Marketplace with `agentctl: true` and forced profiles. The top-level `organization` field is not part of this manifest.

Marketplace and plugin `agents` lists SHALL be subsets of declared agents. Omitting such a list applies it to all declared agents. A plugin `id` SHALL use the native `plugin@marketplace` selector; a separate `marketplace` field SHALL be rejected. During setup, the named marketplace SHALL exist among the native names registered for that agent. Each skill SHALL specify `type: github|remote|local`, a matching `source`, and the skill frontmatter `name`. A local skill source SHALL be absolute or relative to `project.yaml`. Environment variable keys SHALL be unique within their segment and valid process variable names; scalar values SHALL be converted to strings. Project and sparse paths SHALL be safe relative paths. `project.paths[].path` SHALL name a subdirectory.

#### Scenario: Plugin names an absent native marketplace

- **WHEN** a project plugin uses `frontend-react@team-market` but the configured sources register another native name
- **THEN** setup fails and names the plugin, missing native name, and names that were registered

### Requirement: Keep the unimplemented specification version explicit

`project.specification.version` MAY be recorded. AgentCtl SHALL report that specification-tool version installation is not implemented. It SHALL NOT silently affect setup.

#### Scenario: Manifest declares a specification version

- **WHEN** setup reads `project.specification.version`
- **THEN** it reports the version's current informational status

### Requirement: Manifest example

The following is a representative manifest. `git@https://...` is intentionally excluded because it is not a Git URL.

#### Scenario: Read a monorepo configuration

- **WHEN** the private `project.yaml` contains the following structure
- **THEN** AgentCtl treats `frontend`, `backend`, and `playwright` as project paths of one code repository

```yaml
kind: project
apiVersion: devforge@v0.0.1
id: config-project
name: Config Project
agents: [codex, claude-code]
marketplaces:
  - type: local
    source: ../devforge-marketplace
    agentctl: true
    plugins: false
  - type: github
    source: engineering/marketplace
    ref: v1.4.0
  - type: remote
    source: git@domain.tld:example/repo
    ref: v2.0.0
project:
  repository:
    type: remote
    source: git@github.com:bechte/devforge-example.git
  environmentVariables:
    - key: DISABLE_TELEMETRY
      value: 1
  specification:
    path: openspec
    type: openspec
    version: 1.15.0
  plugins:
    - id: spring-boot@github-marketplace
      version: "^2.1.0"
    - id: frontend-react@organization-marketplace
      version: "^1.4.0"
  skills:
    - type: local
      source: ./skills
      name: domain-context
  paths:
    - path: frontend
      environmentVariables:
        - key: SOME_PLUGIN_ENV_VARIABLE
          value: VALUE
      skills:
        - type: github
          source: owner/skills
          name: frontend-workflow
    - path: backend
    - path: playwright
```
