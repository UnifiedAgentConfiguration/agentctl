# DevForge AgentCtl

AgentCtl connects a private project configuration to a local code checkout and prepares isolated Codex and Claude Code homes. The private configuration uses `project.yaml` and can supply Markdown templates in an `instructions/` tree. Setup records managed checkout files so a later `agentctl update` can remove files whose source was deleted from the private project.

## Install or update AgentCtl

The installers fetch the latest published [AgentCtl release](https://github.com/bechte/devforge-agentctl/releases/latest) by default. Run the same command again to update. Pass a tag such as `v0.3.0` to install that release instead.

On macOS or Linux, run the POSIX installer from any shell:

```sh
curl -fL https://github.com/bechte/devforge-agentctl/releases/latest/download/install.sh -o install.sh
sh install.sh
sh install.sh v0.3.0
```

It installs to `~/.local/bin/agentctl` by default. Use `--install-dir DIR` or `AGENTCTL_INSTALL_DIR` to choose another location. For bash or zsh, the installer adds `PATH` and workspace shell integration to the current user's profile if that integration is not already present. Open a new terminal afterward. Use `--no-shell-integration` to leave the profile unchanged.

On Windows, run the PowerShell installer (also usable from PowerShell 7 on macOS and Linux):

```powershell
Invoke-WebRequest https://github.com/bechte/devforge-agentctl/releases/latest/download/install.ps1 -OutFile install.ps1
./install.ps1
./install.ps1 v0.3.0
```

Use `-InstallDir DIR` to choose another location. On Windows the default is `%LOCALAPPDATA%\Programs\DevForge\bin`, which the installer adds to the user's `PATH`. It also adds workspace integration to the current user's PowerShell profile unless it already exists; use `-NoShellIntegration` to skip that change. From another Windows shell, invoke the script through `powershell -File install.ps1` or `pwsh -File install.ps1`.

After the first installation, update from any directory:

```text
agentctl upgrade
agentctl upgrade --tag v0.3.0
```

`upgrade` uses the installer embedded in the current binary and keeps that binary's installation directory. On Windows it starts the installer in a separate process, which replaces `agentctl.exe` after the current process exits. No workspace registration or project configuration is changed.

The installer verifies the release's SHA-256 sidecar and runs the downloaded binary's version command before replacing an existing installation. Public releases need no GitHub credentials. For private releases, obtain the scripts from an authenticated checkout and set `GH_TOKEN` or `GITHUB_TOKEN`; the POSIX installer also needs `jq` or `python3` to read private release metadata. Each release must contain a binary named `agentctl-<Rust target>` (with `.exe` on Windows) and a matching `.sha256` file. Tag pushes publish these assets and the installers through the release workflow.

## Set up a checkout

1. Run `agentctl init PRIVATE_DIR` and fill in the repository source in `project.yaml`.
2. Run `agentctl setup PRIVATE_DIR --target CODE_DIR --dry-run` against an existing checkout to preview copies, specification links, and native registration.
3. Run `agentctl setup PRIVATE_DIR --target CODE_DIR` to apply the configuration or clone a new checkout.
4. Run `agentctl doctor` from the checkout to check for drift.
5. Run `agentctl update` from the checkout to apply changes from the private project or repair missing managed files. Use `agentctl update --dry-run` to preview changes. Update uses the registered checkout; it does not select or clone another repository. AgentCtl stops if a managed destination was modified or replaced by an unowned file.

`agentctl workspace list` shows the private project and checkout paths, including whether either directory is missing. Run `agentctl workspace cleanup --dry-run` to preview stale registrations, then `agentctl workspace cleanup` to remove registrations whose private project or checkout no longer exists. Cleanup removes only machine-local workspace registrations; it leaves code checkouts, private projects, and agent homes untouched.

Run `agentctl workspace info` inside a registered project to see its paths, configured agents, and native executable locations. Running `agentctl` without arguments displays the grouped command help.

## Configure `project.yaml`

`agentctl init PRIVATE_DIR` creates a starting manifest, an `instructions/` directory, a `skills/` directory, and a specification directory. A project can select plugins for the whole checkout and standalone skills for the root or individual paths:

```yaml
kind: project
apiVersion: devforge@v0.0.1
id: example
name: Example
agents: [codex, claude-code]
marketplaces:
  - type: github
    source: organization/marketplace
    ref: v1.0.0
project:
  repository:
    type: github
    source: organization/example
  specification:
    path: openspec
    type: openspec
  plugins:
    - id: shared-tools@marketplace-name
  skills:
    - type: local
      source: ./skills
      name: project-context
  paths:
    - path: frontend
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

SSH remotes use the machine's Git and SSH configuration. Git-backed repositories and marketplaces can select a branch, tag, or commit with `ref`; marketplaces can also set `sparse`. A local repository or marketplace cannot set `ref`. A skill's `name` must match the name in its `SKILL.md` frontmatter. `organization` and `project.specification.version` are accepted as informational fields; AgentCtl does not yet resolve organization policies or install the specified tool version.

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

Then run `agentctl workspace load PROJECT_ID` to enter its registered checkout and export root-level `project.environmentVariables` plus `AGENTCTL_WORKSPACE_NAME`. Run `agentctl workspace unload` to restore the previous directory and environment values. Loading another workspace first unloads the current one. Without a project ID, `load` opens an arrow-key selector with the current workspace first and the rest sorted alphabetically. Path-specific environment variables remain tied to `agentctl start` from the matching path.

## Plugins and standalone skills

Declare native plugins under `project.plugins` using `plugin@native-marketplace-name`. Plugins and their bundled MCP servers, hooks, and skills are shared across starts for each repository and agent. Legacy path-level plugin entries produce a migration error.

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

AgentCtl finds each named `SKILL.md` in its source and copies the containing skill's files to `.agents/skills/` for Codex or `.claude/skills/` for Claude Code, at the repository root or configured path. Relative local sources resolve from `project.yaml`, so private project skills can live under `PRIVATE_DIR/skills/`. Root skills also apply under configured paths. Each path can add skills for that path and its descendants. Marketplace profiles are part of the wider Framework design; AgentCtl currently selects standalone skills directly in `project.yaml`.

## Private instruction templates

Place root templates under `instructions/` and path templates under matching subdirectories, such as `instructions/frontend/AGENTS.md`. Setup copies Markdown templates and appends scope rules to each resulting `AGENTS.md`. It also creates an `AGENTS.md` for a configured path with skills even when no path template exists. The rules allow skills from configured root plugins, root standalone skills, and standalone skills selected for that path. They explicitly exclude skills selected only for other paths, even when an agent can see them. Plugin IDs are listed because AgentCtl does not know the names of all skills bundled inside each plugin. These are instructions to the agent, not a hard runtime boundary. Where Claude Code is configured, AgentCtl writes a sibling `CLAUDE.md` containing `@AGENTS.md`. It keeps templates untouched and excludes managed checkout files and directories with Git-local `info/exclude`.

Start from a configured path with `cd CODE_DIR/frontend && agentctl start codex`. Git-backed skills use their installed cache during start. Skill selections and instructions guide agent behavior. Hard filesystem boundaries require a separately constrained execution environment.

See the [manifest contract](openspec/specs/project-manifest/spec.md) and [standalone skill contract](openspec/specs/standalone-skills/spec.md).
