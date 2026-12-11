# Project configuration TUI

**Contract version:** 1.0.0

## Purpose

`agentctl config [PROJECT_CONFIG_DIR] [--target DIR]` is the interactive editor for a private project. It opens a full-screen, fixed two-column terminal interface. The left pane retains the ten-section navigation; the right pane contains the selected section's fields, collection, or inspector and may split into smaller panes while editing. Complex collection entries may open a second page. Only the pane receiving keys shows a selection highlight.

## Configuration sections

1. **Information:** project ID, name, and project version (default `0.1.0`).
2. **Agents:** Codex (`codex`) and Claude Code (`claude-code`), at least one active.
3. **Environment variables:** add, edit, and remove key/value entries.
4. **Specification:** Arc42 and ADR switches (both on by default) and private-directory paths (`docs/arc42`, `docs/adrs`); a spec-driven development switch (on by default) and framework choice (`openspec` or `speckit`). The public manifest stores these as three entries under top-level `specification`; the runtime derives the framework directory.
5. **Marketplaces:** add, edit, and remove type, source, ref, sparse, artifact kinds (`agents`, `plugins`, `mcp`, `skills`; all selected by default), and AgentCtl settings/profile capability. The editor displays a discovered name and catalog state. Marketplace list position is a temporary UI identifier; the persisted plugin selector uses the native Marketplace name.
6. **Plugins:** select a discovered Marketplace and its plugin ID; show the plugin name; optionally set a version constraint. The stored `plugins[].id` remains `plugin@native-marketplace` for compatibility.
7. **Repository:** type, source, optional ref, and a machine-local target directory. The target is not stored in portable `project.yaml`.
8. **Project paths:** select directories under the checked-out target only, store safe relative paths.
9. **Profiles:** group discovered profiles by Marketplace, show category/name without editing, and select global or individual path scopes. Forced profiles remain read-only. Hook selection follows the scope table.
10. **Skills:** type, source, optional Git ref, skill name discovered from `SKILL.md`, and global or path scope. Scope is represented by placement in `project.skills` or `project.paths[].skills`.

When no `project.yaml` exists, config SHALL initialize these values from defaults and create the private project structure before saving. Existing configurations SHALL load their current values. Fixed `kind` and `apiVersion` are framework values rather than editable project choices.

## Data flow

On entry, config SHALL fetch metadata for each configured Marketplace and show an explicit loading, ready, or error state. Adding or changing a Marketplace source/ref SHALL refetch its metadata before dependent plugin/profile choices are offered. The editor SHALL not silently invent plugin IDs or Marketplace names when metadata is unavailable.

After repository type/source/ref or target changes, config SHALL offer to prepare or refresh the checkout. Project-path browsing SHALL use the actual checkout and reject selections outside it. A checkout error SHALL keep the editor open with the reason visible. Finish SHALL require confirmation and offer `Save and apply`, `Save only`, or return to editing. Apply SHALL run the same managed reconciliation as `agentctl update`. After the TUI exits, a concise terminal summary SHALL appear.

## Visual and interaction contract

Use the **Deep Petrol & Electric Lime** palette in `src/ui/theme.rs`: canvas `#07191F`, panel `#0C252D`, inactive border `#1D4D58`, focused border `#2DA8B3`, lime `#A3E635`, primary text `#E2F1F4`, secondary text `#7C9EA8`, selected row `#143A45`. All colors SHALL be `Color::Rgb`.

The three-row header SHALL show a lime `>_` prompt, separator, bold `agentctl`, command badge, current step/status, and the current question. Containers SHALL use rounded borders and `Padding::new(2, 2, 1, 1)`. The fixed split panes SHALL have distinct backgrounds. Active rows use a lime `▸` or `▌` and bold text. Enabled checkboxes use lime `[✓]`; inactive choices use muted `[ ]`. Do not add explanatory notes inside the interface.

Running commands SHALL show completed/current/pending steps at left and recent activity plus an electric-lime `Gauge` at right. The footer SHALL show context-dependent key badges at left and concise workspace/status information at right. Left/Back SHALL be shown wherever available. The UI closes before plain terminal output. There is no responsive one-column mode; a wide terminal is expected.

## Scenarios

### New project

- **WHEN** config starts in a directory with no manifest
- **THEN** it shows all ten sections with defaults and saves a valid new manifest after confirmation

### Marketplace changed

- **WHEN** source or ref changes
- **THEN** its catalog is refetched and dependent plugin/profile lists reflect the new revision or a visible fetch error

### Repository changed

- **WHEN** a repository source and target are selected
- **THEN** config offers checkout preparation and later path selections use the local checkout

### Focus movement

- **WHEN** Enter or Right is pressed on a section in the left pane
- **THEN** focus moves to its right pane; the left highlight disappears and only the active right row is highlighted
