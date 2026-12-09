# Private project manifest

## Purpose

Define the `project.yaml` contract. The private repository contains portable relative module paths and source references; the developer's checkout path is stored locally by setup.

## Requirements

### Requirement: Parse the current project shape

AgentCtl SHALL accept `kind: project`, `apiVersion: devforge@v0.0.1`, nonempty `id` and `name`, one or both agents (`codex`, `claude-code`), optional `marketplaces`, and a `project` with `repository`, `specification`, optional `environmentVariables`, and optional `modules`. Unknown fields and invalid values SHALL be rejected with a correction.

#### Scenario: Root project

- **WHEN** `project.modules` is absent or `[]`
- **THEN** the repository root is the only project root

#### Scenario: Monorepo

- **WHEN** `project.modules` contains `frontend` and `backend`
- **THEN** those paths are resolved relative to the code repository root and must exist there

### Requirement: Accept explicit Git and marketplace sources

`project.repository` SHALL accept `owner/repo`, a Git URL, or a local `file://` Git URL, with an optional `#branchOrTagOrCommit`. Marketplaces SHALL have no AgentCtl-assigned ID; their native name comes from the registered marketplace manifest. Each entry SHALL have one of `local`, `github`, or `remote` source types. A GitHub marketplace uses `owner/repo`; a remote marketplace uses a Git URL; a local marketplace uses an absolute, home-relative, or private-root-relative path. Git marketplace `ref` and `sparse` are optional; a ref MAY be in `source` or `ref`, but not both. `git@https://...` SHALL be rejected as invalid Git syntax.

#### Scenario: Remote marketplace at a branch

- **WHEN** a remote marketplace declares `source: https://host/owner/repo.git` and `ref: main`
- **THEN** AgentCtl passes that source and ref to the applicable native agent marketplace command

### Requirement: Validate scopes, variables, and plugin references

Marketplace and plugin `agents` lists SHALL be subsets of declared agents. Omitting such a list applies it to all declared agents. A plugin `id` SHALL use the native `plugin@marketplace` selector. During setup, the named marketplace SHALL exist among the native names registered for that agent. Environment variable keys SHALL be unique within their segment and valid process variable names; scalar values SHALL be converted to strings. Module and sparse paths SHALL be safe relative paths.

#### Scenario: Plugin names an absent native marketplace

- **WHEN** a module plugin uses `frontend-react@team-market` but the configured sources register another native name
- **THEN** setup fails and names the plugin, missing native name, and names that were registered

### Requirement: Keep the two unimplemented fields explicit

`organization` and `project.specification.version` MAY be recorded. AgentCtl SHALL report that organization registry or policy resolution and specification-tool version installation are not implemented. They SHALL NOT silently affect setup.

#### Scenario: Manifest declares an organization and version

- **WHEN** setup reads both fields
- **THEN** it reports their current informational status

### Requirement: Manifest example

The following is a representative manifest. `git@https://...` is intentionally excluded because it is not a Git URL.

#### Scenario: Read a two-module configuration

- **WHEN** the private `project.yaml` contains the following structure
- **THEN** AgentCtl treats `frontend` and `backend` as modules of one code repository

```yaml
kind: project
apiVersion: devforge@v0.0.1
id: config-project
name: Config Project
agents: [codex, claude-code]
marketplaces:
  - type: local
    source: ~/.organization/marketplace
  - type: github
    source: organization-name/marketplace
  - type: remote
    source: https://domain.tld/example/repo.git
    ref: main
    sparse: .agents/plugins
project:
  repository: git@github.com:bechte/devforge-example.git
  environmentVariables:
    - key: DISABLE_TELEMETRY
      value: 1
  specification:
    path: openspec
    type: openspec
  modules:
    - path: frontend
      plugins:
        - id: frontend-react@organization-marketplace # native name from the marketplace manifest
          version: "^1.4.0"
          agents: [codex]
    - path: backend
      plugins: []
```
