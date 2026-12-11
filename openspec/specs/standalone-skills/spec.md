# Standalone skills

**Contract version:** 1.0.0

## Purpose

Install explicitly selected skills from independent sources into the agent directories of a local checkout.

## Requirements

### Requirement: Resolve direct skill declarations

Each `project.skills` and `project.paths[].skills` entry SHALL declare `type`, `source`, and `name`. Type `github` SHALL use a public `owner/repo` source resolved over HTTPS. Type `remote` SHALL use a Git URL. Type `local` SHALL use an absolute directory or a directory relative to `project.yaml`. Git sources SHALL resolve to a recorded commit, using the default branch unless the source or a separate `ref` field specifies a revision. The two ref forms SHALL NOT be combined. Local skills SHALL NOT declare `ref`. AgentCtl SHALL use its own resolver.

AgentCtl SHALL search the source recursively for a `SKILL.md` whose frontmatter `name` matches the declaration and whose description is nonempty. If several files match, it SHALL report all candidate paths. If none match, it SHALL identify the declaration and source. AgentCtl SHALL read source files without modifying them.

#### Scenario: Resolve a nested skill

- **WHEN** a local skill source contains `packages/frontend/skills/review/SKILL.md` with frontmatter `name: review`
- **THEN** AgentCtl selects the containing skill directory and its assets

### Requirement: Apply repository-wide and path selections

Root skills SHALL apply to the root and all configured paths. Path declarations SHALL add skills for that path and its descendants. AgentCtl SHALL deduplicate identical declarations inherited from ancestors and reject conflicting identities for the same skill name.

Setup SHALL copy each selected skill directory's regular files, including its original `SKILL.md` and assets, into `.agents/skills/<name>/` for Codex and `.claude/skills/<name>/` for Claude Code at the root or path where the skill applies. An inherited skill SHALL remain installed at its ancestor scope. AgentCtl SHALL reject symlinked assets and unsafe destination paths.

#### Scenario: Inherit a repository skill

- **WHEN** the root declares `review` and `frontend` declares `frontend-workflow`
- **THEN** frontend instructions list both skills, and AgentCtl installs `frontend-workflow` under `frontend`

### Requirement: Verify managed copies and source identity

AgentCtl SHALL record source revisions and content digests in machine-local workspace state. Explicit setup and doctor SHALL check Git sources at their configured ref. Start SHALL verify the recorded Git revision and cached files without fetching. Doctor SHALL detect missing, modified, or stale copies and provide the path or manifest field to repair. Setup SHALL preserve tracked, unowned and locally modified files and SHALL only remove stale copies whose ownership and content it verifies.

#### Scenario: Start while a Git skill remote is unavailable

- **WHEN** setup previously installed a skill and its remote is currently unavailable
- **THEN** start validates the installed cache and launches the agent if the workspace is valid

#### Scenario: Local source asset changes

- **WHEN** a local source changes a skill asset after setup
- **THEN** doctor reports drift and setup can update an unchanged managed copy
