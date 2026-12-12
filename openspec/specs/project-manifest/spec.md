# Private project manifest

**Contract version:** 1.0.0

## Purpose

Define the `project.yaml` contract. The private repository contains portable relative project paths and source references; the developer's checkout path is stored locally by apply.

## Requirements

### Requirement: Parse and emit the current project shape

AgentCtl SHALL emit `kind: project`, `apiVersion: uac@v1.0.0`, `id`, `name`, and an exact `version` (default `0.1.0`). `agents` SHALL contain objects with an `id` of `codex` or `claude-code`. Top-level `environmentVariables` SHALL hold scalar key/value entries. Top-level `specification` SHALL contain Arc42 (`arc42` and `path`), ADRs (`adrs` and `path`), and spec-driven (`spec-driven` and `framework`) entries. Their defaults are enabled, `docs/arc42`, `docs/adrs`, enabled, and `openspec`. Top-level `marketplaces` and `plugins` SHALL hold source and native plugin declarations. `project` SHALL contain `repository`, optional root `profiles` and `skills`, and optional `paths`; each path MAY contain `profiles` and `skills`.

The runtime MAY normalize this public structure internally. Existing manifests with string agents or `project.environmentVariables`, `project.specification`, `project.documentation`, and `project.plugins` SHALL remain readable. The config editor SHALL save the current public structure.

Enabled Arc42 and ADR directories SHALL be linked to each configured checkout project root. Enabling either SHALL add a root AGENTS.md rule identifying available ADR, Arc42, and specification locations and resolving conflicts in the order ADRs > Arc42 > specifications.

#### Scenario: Root project

- **WHEN** `project.paths` is absent or `[]`
- **THEN** the repository root is the only project root

#### Scenario: Monorepo

- **WHEN** `project.paths` contains `frontend` and `backend`
- **THEN** those paths are resolved relative to the code repository root and must exist there

#### Scenario: Project-wide plugin

- **WHEN** `plugins` declares `spring-boot@team-catalog`
- **THEN** apply installs it once in the managed agent home shared by all starts in that repository

### Requirement: Accept explicit Git and marketplace sources

`project.repository` SHALL be an object with `type` and `source`, following the marketplace source notation. `github` accepts `owner/repo`; `remote` accepts a Git URL; `local` accepts an absolute, home-relative, or private-root-relative directory. A Git-backed repository MAY set `ref` or include `#branchOrTagOrCommit` in `source`, but not both. A local repository SHALL NOT set `ref`. Marketplaces SHALL have no AgentCtl-assigned ID; their native name comes from the registered marketplace manifest. Each entry SHALL have one of `local`, `github`, or `remote` source types. A GitHub marketplace uses `owner/repo`; a remote marketplace uses a Git URL; a local marketplace uses an absolute, home-relative, or private-root-relative path. Git marketplace `ref` and `sparse` are optional; a ref MAY be in `source` or `ref`, but not both. `git@https://...` SHALL be rejected as invalid Git syntax.

#### Scenario: Remote marketplace at a branch

- **WHEN** a remote marketplace declares `source: https://host/owner/repo.git` and `ref: main`
- **THEN** AgentCtl passes that source and ref to the applicable native agent marketplace command

### Requirement: Omit unset optional source values

Config SHALL omit unset optional fields such as `ref` and `sparse` when serializing `project.yaml`. It SHALL NOT write YAML `null` values for these optional fields. This applies consistently to repository, Marketplace, and standalone skill declarations.

#### Scenario: Save a local repository without a ref

- **WHEN** a local repository has no ref value
- **THEN** the serialized repository contains its `type` and `source` but no `ref` key

### Requirement: Validate scopes, variables, and plugin references

Each Marketplace MAY set `agentctl: true` to opt in to profile metadata. `artefacts` SHALL be a list of one-key boolean objects for `agents`, `plugins`, `mcp`, and `skills`. Omitted kinds default to enabled. The `plugins` kind gates native plugin marketplace registration. The legacy `plugins: false` flag remains readable. Artifact kinds other than plugins classify available catalog material.

Project and path `profiles` SHALL contain `id: profile@marketplace-name` entries. The Marketplace name identifies a declared Marketplace; profile selection at root is global, while selection under a path is local to that path. Hook selections MAY remain in the private selection file.

Marketplace and plugin `agents` lists SHALL be subsets of declared agents. Omitting such a list applies it to all declared agents. A plugin `id` SHALL use the native `plugin@marketplace` selector; a separate `marketplace` field SHALL be rejected. During apply, the named marketplace SHALL exist among the native names registered for that agent. Each skill SHALL specify `type: github|remote|local`, a matching `source`, and the skill frontmatter `name`. Git skills MAY set a separate `ref` if `source` does not already contain one; local skills SHALL NOT set `ref`. A local skill source SHALL be absolute or relative to `project.yaml`. Environment variable keys SHALL be unique within their segment and valid process variable names; scalar values SHALL be converted to strings. Project and sparse paths SHALL be safe relative paths. `project.paths[].path` SHALL name a subdirectory.

#### Scenario: Plugin names an absent native marketplace

- **WHEN** a project plugin uses `frontend-react@team-market` but the configured sources register another native name
- **THEN** apply fails and names the plugin, missing native name, and names that were registered

### Requirement: Manifest example

The following is a representative manifest. `git@https://...` is intentionally excluded because it is not a Git URL.

#### Scenario: Read a monorepo configuration

- **WHEN** the private `project.yaml` contains the following structure
- **THEN** AgentCtl treats `frontend`, `backend`, and `playwright` as project paths of one code repository

```yaml
kind: project
apiVersion: uac@v1.0.0
id: project-example
name: Project Example
version: 1.0.0

agents:
  - id: codex
  - id: claude-code

environmentVariables:
  - key: DISABLE_TELEMETRY
    value: 1
  - key: DISABLE_ERROR_REPORTING
    value: 1
  - key: CLAUDE_CODE_ENABLE_TELEMETRY
    value: 0
  - key: CLAUDE_CODE_DISABLE_FEEDBACK_SURVEY
    value: 1
  - key: CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC
    value: 1

specification:
  - arc42: true
    path: docs/arc42
  - adrs: true
    path: docs/adrs
  - spec-driven: true
    framework: openspec

marketplaces:
  - type: github
    source: UnifiedAgentConfiguration/marketplace-dummy
    artefacts:
      - agents: false
      - plugins: false
      - mcp: false
    agentctl: true
  - type: github
    source: DietrichGebert/ponytail
    ref: v5.3.3
  - type: github
    source: GoogleChrome/modern-web-guidance

plugins:
  - id: ponytail@ponytail
  - id: modern-web-guidance@googlechrome

project:
  repository:
    type: github
    source: UnifiedAgentConfiguration/project-dummy
  profiles:
    - id: base@marketplace-dummy
  skills:
    - type: github
      source: wshobson/agents
      name: architecture-patterns
    - type: remote
      source: https://github.com/github/awesome-copilot
      name: git-commit
    - type: local
      source: ./skills
      name: hello-world
  paths:
    - path: frontend
      profiles:
        - id: react@marketplace-dummy
      skills:
        - type: github
          source: wshobson/agents
          name: tailwind-design-system
        - type: remote
          source: https://github.com/wshobson/agents
          name: modern-javascript-patterns
    - path: playwright
      profiles:
        - id: playwright@marketplace-dummy
      skills:
        - type: github
          source: openai/skills
          name: playwright
```
