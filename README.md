# agentctl

**Version:** 1.0.0

AgentCtl configures isolated Codex and Claude Code harnesses from a project configuration, declared Marketplaces, and a code checkout. Profiles can supply shared conventions, agent settings, and policy checks through AI and Git hooks. Setup records managed checkout files so a later `agentctl update` can reconcile them.

![agentctl — Unified Agent Configuration workspace assembly](assets/agentctl-big-picture.png)

## Install or update AgentCtl

The installers fetch the latest published [AgentCtl release](https://github.com/UnifiedAgentConfiguration/agentctl/releases/latest) by default. Run the same command again to update. Pass a tag such as `1.0.0` to install that release instead. AgentCtl release tags use version numbers without a `v` prefix.

On macOS or Linux, run the POSIX installer from any shell:

```sh
curl -fL https://github.com/UnifiedAgentConfiguration/agentctl/releases/latest/download/install.sh -o install.sh
sh install.sh
sh install.sh 1.0.0
```

It installs to `~/.local/bin/agentctl` by default. Use `--install-dir DIR` or `AGENTCTL_INSTALL_DIR` to choose another location. For bash or zsh, the installer adds `PATH` and workspace shell integration to the current user's profile if that integration is not already present. Open a new terminal afterward. Use `--no-shell-integration` to leave the profile unchanged.

On Windows, run the PowerShell installer (also usable from PowerShell 7 on macOS and Linux):

```powershell
Invoke-WebRequest https://github.com/UnifiedAgentConfiguration/agentctl/releases/latest/download/install.ps1 -OutFile install.ps1
./install.ps1
./install.ps1 1.0.0
```

Use `-InstallDir DIR` to choose another location. On Windows the default is `%LOCALAPPDATA%\Programs\agentctl\bin`, which the installer adds to the user's `PATH`. It also adds workspace integration to the current user's PowerShell profile unless it already exists; use `-NoShellIntegration` to skip that change. From another Windows shell, invoke the script through `powershell -File install.ps1` or `pwsh -File install.ps1`.

After the first installation, update from any directory:

```text
agentctl upgrade
agentctl upgrade --tag 1.0.0
```

`upgrade` uses the installer embedded in the current binary and keeps that binary's installation directory. On Windows it starts the installer in a separate process, which replaces `agentctl.exe` after the current process exits. No workspace registration or project configuration is changed.

The installer verifies the release's SHA-256 sidecar and runs the downloaded binary's version command before replacing an existing installation. Public releases need no GitHub credentials. For private releases, obtain the scripts from an authenticated checkout and set `GH_TOKEN` or `GITHUB_TOKEN`; the POSIX installer also needs `jq` or `python3` to read private release metadata. Each release must contain a binary named `agentctl-<Rust target>` (with `.exe` on Windows) and a matching `.sha256` file. Tag pushes publish these assets and the installers through the release workflow.

## Set up a checkout

1. Run `agentctl init PROJECT_CONFIG_DIR`. The interactive UI opens with an overview of basic project fields and confirms creation before writing the template.
2. Run `agentctl config PROJECT_CONFIG_DIR` to edit the complete `project.yaml`. It opens ten sections: Information, Agents, Environment variables, Specification, Marketplaces, Plugins, Repository, Project paths, Profiles, and Skills. If the manifest is absent, the editor starts with defaults. It fetches Marketplace metadata on entry and after a Marketplace changes. Choose a repository and target to prepare the checkout before selecting project paths. Finish offers Save and apply or Save only. Pass `--target DIR` to preselect a target.
3. Run `agentctl setup PROJECT_CONFIG_DIR --target PROJECT_REPOSITORY_DIR --dry-run` against an existing checkout to preview copies, specification links, and native registration.
4. Run `agentctl setup PROJECT_CONFIG_DIR --target PROJECT_REPOSITORY_DIR` to apply the configuration or clone a new checkout. In an interactive terminal, setup opens a profile scope table and a hook selector, then saves choices in the private project. Once the workspace is connected to a checkout, `setup` stops immediately with a warning; use `agentctl update` for subsequent configuration changes.
5. Run `agentctl doctor` from the checkout to check for drift.
6. Run `agentctl update` from the checkout to apply changes from the private project, refresh unpinned Git Marketplaces, or repair missing managed files. Use `agentctl update --dry-run` to preview changes. AgentCtl stops if a managed destination was modified or replaced by an unowned file.

Interactive init, config, setup, update, doctor, workspace cleanup, and workspace load use a full-screen terminal UI. Its two-column screens assume a sufficiently wide terminal; they do not reflow to one column. The bottom bar shows the available keys and current workspace status. The UI closes before the normal terminal summary is printed. `--json` and noninteractive commands retain their existing machine-readable or plain CLI behavior; config requires an interactive terminal. Workspace load updates the target before writing shell commands to stdout; the selector and completion message use stderr.

A teammate with a fresh machine can run `agentctl update PROJECT_CONFIG_DIR --target PROJECT_REPOSITORY_DIR` after checking out the private project. This registers and prepares a code checkout using the profile selections committed in `PROJECT_CONFIG_DIR/.agentctl/selections.yaml`; it does not ask the teammate to select profiles. Without `--target`, an interactive update from an unregistered private project opens the checkout directory browser. Commit the private selection file to share the lead developer's choices.

A Marketplace entry with `agentctl: true` can include `.agentctl/agents/codex/config.toml` and `.agentctl/agents/claude-code/settings.json`. Setup and update merge these files into the isolated local agent homes. Marketplace values override matching local values; other local values stay in place. JSON objects merge recursively. Use `<PROJECT CONFIG DIR>` and `<PROJECT REPOSITORY DIR>` in Marketplace values for the canonical paths. When several Marketplaces set the same value, the last declared one wins. The setup option remains `--target`.

`agentctl workspace list` shows the private project and checkout paths, including whether either directory is missing. Run `agentctl workspace cleanup --dry-run` to preview stale registrations, then `agentctl workspace cleanup` to remove registrations whose private project or checkout no longer exists. Cleanup removes only machine-local workspace registrations; it leaves code checkouts, private projects, and agent homes untouched.

Run `agentctl workspace info` inside a registered project to see its paths, configured agents, and native executable locations. Running `agentctl` without arguments displays the grouped command help.

## Configure `project.yaml`

`agentctl init PROJECT_CONFIG_DIR` creates a starting manifest, an `instructions/` directory, a `skills/` directory, and a specification directory. A project can select plugins for the whole checkout and standalone skills for the root or individual paths:

The runnable demo is in [`examples/demo/config-repo`](examples/demo/config-repo); [`project-full.example.yaml`](examples/demo/project-full.example.yaml) shows all manifest sections and scoped profiles.

```yaml
kind: project
apiVersion: uac@v1.0.0
id: example
name: Example
version: 1.0.0
agents:
  - id: codex
  - id: claude-code
environmentVariables:
  - key: DISABLE_TELEMETRY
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
    source: organization/marketplace
    agentctl: true
    artefacts:
      - agents: true
      - plugins: true
      - mcp: true
      - skills: true
plugins:
  - id: shared-tools@marketplace-name
project:
  repository:
    type: github
    source: organization/example
  profiles:
    - id: base@marketplace-name
  skills:
    - type: local
      source: ./skills
      name: project-context
  paths:
    - path: frontend
      profiles:
        - id: react@marketplace-name
      skills:
        - type: github
          source: owner/skills
          name: frontend-workflow
```

`project.repository.type`, `marketplaces[].type`, `project.skills[].type`, and `project.paths[].skills[].type` accept `github`, `remote`, or `local`:

| Type | Source | Example |
| --- | --- | --- |
| `github` | GitHub `owner/repo` shorthand | `owner/skills` |
| `remote` | Git URL, including HTTPS or SSH syntax | `https://host/owner/repo.git`, `git@host:owner/repo.git` |
| `local` | Directory path, absolute or relative to `project.yaml` | `./skills`, `/srv/marketplace` |

SSH remotes use the machine's Git and SSH configuration. Git-backed repositories and marketplaces can select a branch, tag, or commit with `ref`; marketplaces can also set `sparse`. A local repository or marketplace cannot set `ref`. A skill's `name` must match the name in its `SKILL.md` frontmatter. To distribute shared settings, configure a Marketplace with `agentctl: true` and a forced profile.

## Conformance profiles and policy hooks

Set `agentctl: true` on a Marketplace entry to load its `.agentctl/config.yaml`. Its named technology profiles act as conformance profiles: a central or project team can bundle conventions and hook-based checks. This works with local, GitHub, and remote Git marketplaces; the same entry can still provide native agent plugins. AgentCtl expects this layout at the Marketplace repository root:

```text
.agentctl/
  config.yaml
  profiles/
    java/
      profile.yaml
      AGENTS.md
      scripts/
        session-context.sh
        verify.sh
```

For a Marketplace containing profiles but no agent plugins, also set `plugins: false`. Plugin registration remains enabled by default; at least one of `agentctl` or `plugins` must be enabled. An organization-wide configuration is a normal Marketplace with `agentctl: true`; its forced profiles apply to the whole project.

```yaml
# .agentctl/config.yaml
apiVersion: agentctl.uac/v1.0.0
profiles: [java]
```

```yaml
# .agentctl/profiles/java/profile.yaml
id: java
name: Java
description: Java development rules and checks
activation: optional # or forced
assets: [scripts/session-context.sh, scripts/verify.sh]
aiHooks:
  - id: context
    event: SessionStart
    command: '"$AGENTCTL_PROFILE_ROOT/scripts/session-context.sh"'
    agents: [codex, claude-code] # optional
    matcher: startup             # optional native matcher
gitHooks:
  - id: verify
    event: pre-commit
    command: '"$AGENTCTL_PROFILE_ROOT/scripts/verify.sh"'
```

The optional `AGENTS.md` in a profile is merged into the managed `AGENTS.md` at the scope where the profile is active. Files listed under `assets` are copied to the managed checkout and exposed to hook commands through `AGENTCTL_PROFILE_ROOT`. `forced` profiles apply at the repository root automatically. In interactive setup, optional profiles can be selected for the root or a configured `project.paths[]` directory. Git hooks are selectable only at the root; AI hooks from a path profile run only when the agent's working directory is inside that path. Hook commands run in the target checkout.

Hooks run through `sh -c` on macOS and Linux, or `cmd /C` on Windows. Set `commandWindows` on a hook to override its command on Windows. Git hook arguments are forwarded to the command. Use platform-appropriate scripts or tools in `assets` for cross-platform profiles.

A Marketplace entry's optional `agents` list limits native plugin registration and generated AI hooks to those agents. Profile snippets and Git hooks remain project-level content.

Setup writes optional selections and individually accepted hook IDs to the private project's `.agentctl/selections.yaml`:

```yaml
apiVersion: agentctl.uac/v1.0.0
selections:
  - marketplace: organization/marketplace
    profile: java
    scope: frontend # use "." for the repository root
    hooks: [ai:context]
```

`update` reads this file without asking again. It fetches current Marketplace profiles, applies forced profiles and hooks, and updates previously selected optional profiles and accepted hooks. New optional profiles and hooks stay inactive until they are added to the private selection file. For native plugins, update refreshes already registered Git Marketplaces without a `ref`; a declared `ref` keeps the selected revision. Installed plugins are checked but not automatically upgraded. Setup and update refuse to overwrite unrelated checkout files or an existing Git hook configuration. Managed Git hooks use a worktree-specific `core.hooksPath` and are removed when no longer selected.

`forced` means AgentCtl installs the profile configuration automatically when its Marketplace is declared. Hook commands can check policies at supported events. A nonzero Git hook exit stops the corresponding Git operation; AI hook outcomes follow native agent semantics. Native agents may still require the user to trust project hooks before executing them. `agentctl doctor` checks installation and drift, not the result of every policy check. Git hooks are local checks and do not replace server-side branch protection.

Supported AI events are `SessionStart`, `SessionEnd`, `UserPromptSubmit`, `PreToolUse`, `PermissionRequest`, `PostToolUse`, `PreCompact`, `PostCompact`, `SubagentStart`, `SubagentStop`, `Stop`, and `Interrupt`. Supported Git events are `pre-commit`, `prepare-commit-msg`, `commit-msg`, `post-commit`, `pre-push`, `post-checkout`, `post-merge`, and `pre-merge-commit`. Hook event behavior and decision outputs are defined by the native agents; see the [Codex hook reference](https://learn.chatgpt.com/docs/hooks) and [Claude Code hook reference](https://code.claude.com/docs/en/hooks).

## Enter a workspace in your shell

Shell integration is needed because an external program cannot change its parent shell's directory or environment. Evaluate the matching initializer once per terminal session, or add it to your shell profile:

Run `agentctl workspace shell-init` to display instructions for all supported shells.

```bash
eval "$(agentctl workspace shell-init bash)" # bash
eval "$(agentctl workspace shell-init zsh)"  # zsh
```

```powershell
Invoke-Expression (agentctl workspace shell-init powershell | Out-String)
```

Then run `agentctl workspace load PROJECT_ID` to enter its registered checkout and export top-level `environmentVariables` plus `AGENTCTL_WORKSPACE_NAME`. Run `agentctl workspace unload` to restore the previous directory and environment values. Loading another workspace first unloads the current one. Without a project ID, `load` opens an arrow-key selector with the current workspace first and the rest sorted alphabetically. `agentctl start codex` or `agentctl start claude` uses the loaded workspace and launches from its checkout root. If no workspace is loaded, `start` opens the same selector; with shell integration, the selection also loads the workspace into the shell before launching the agent. Without shell integration, the selection applies to that start only. Path-specific environment variables still apply when `start` is invoked from a configured path inside the selected workspace.

## Plugins and standalone skills

Declare native plugins under `plugins` using `plugin@native-marketplace-name`. Plugins and their bundled MCP servers, hooks, and skills are shared across starts for each repository and agent. Path declarations accept profiles and skills; environment variables apply project-wide.

Declare standalone skills under `project.skills` or `project.paths[].skills`:

```yaml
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
```

AgentCtl finds each named `SKILL.md` in its source and copies the containing skill's files to `.agents/skills/` for Codex or `.claude/skills/` for Claude Code, at the repository root or configured path. Relative local sources resolve from `project.yaml`, so project configuration skills can live under `PROJECT_CONFIG_DIR/skills/`. Root skills also apply under configured paths. Each path can add skills for that path and its descendants.

## Private instruction templates

Place root templates under `instructions/` and path templates under matching subdirectories, such as `instructions/frontend/AGENTS.md`. Setup copies Markdown templates and appends scope rules to each resulting `AGENTS.md`. It also creates an `AGENTS.md` for a configured path with skills even when no path template exists. The rules allow skills from configured root plugins, root standalone skills, and standalone skills selected for that path. They explicitly exclude skills selected only for other paths, even when an agent can see them. Plugin IDs are listed because AgentCtl does not know the names of all skills bundled inside each plugin. These are instructions to the agent, not a hard runtime boundary. Where Claude Code is configured, AgentCtl writes a sibling `CLAUDE.md` containing `@AGENTS.md`. It keeps templates untouched and excludes managed checkout files and directories with Git-local `info/exclude`.

Start the agent with `agentctl start codex` after loading a workspace, or choose one when prompted. Git-backed skills use their installed cache during start. Skill selections and instructions guide agent behavior. Hard filesystem boundaries require a separately constrained execution environment.

See the [manifest contract](openspec/specs/project-manifest/spec.md) and [standalone skill contract](openspec/specs/standalone-skills/spec.md).
