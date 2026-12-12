# Project configuration TUI

**Contract version:** 1.0.0

## Purpose

`agentctl config [PROJECT_CONFIG_DIR] [--target DIR]` creates or edits a private project configuration, including when the selected directory is empty. It opens a full-screen interface with three tabs: **Project Settings**, **Marketplaces**, and **Project Paths**. Tab and Shift+Tab are reserved for switching these top-level tabs. Enter opens or confirms the selected item, while Esc goes back within the current view.

## Configuration sections

1. **Project Settings:** Information (ID, name, version), Agents, Environment variables, Specification, and Repository (including the machine-local target directory).
2. **Marketplaces:** add, edit, and remove marketplace definitions. Later UI steps will surface indexed profiles and artefacts here.
3. **Project Paths:** configure safe relative paths under the prepared target checkout.

Plugin, profile, and skill activation remain part of the project configuration contract and will be placed within these three tabs as their contents are rebuilt. Marketplace list position is a temporary UI identifier; the persisted plugin selector uses the native Marketplace name. The stored `plugins[].id` remains `plugin@native-marketplace`; profile scopes are global or path-specific, and skill scopes are represented by placement in `project.skills` or `project.paths[].skills`.

Project Settings sub-sections are Information (ID, name, version), Agents (Codex and Claude Code, with at least one active), Environment variables (key/value entries), Specification (Arc42 and ADR toggles/paths, spec-driven toggle and framework), and Repository (type, source, optional ref, and local target directory). The target is not stored in portable `project.yaml`.

When no `project.yaml` exists, config SHALL initialize values from defaults and create the private project structure. It SHALL create `instructions/`, `skills/`, `docs/arc42/`, and `docs/adrs/`, plus the selected OpenSpec or Spec Kit directory and its framework files, when saving. Existing configurations SHALL load their current values. Fixed `kind` and `apiVersion` are framework values rather than editable project choices.

## Data flow

On entry, config SHALL fetch metadata for each configured Marketplace and show an explicit loading, ready, or error state. Adding or changing a Marketplace source/ref SHALL refetch its metadata before dependent plugin/profile choices are offered. The editor SHALL not silently invent plugin IDs or Marketplace names when metadata is unavailable.

After repository type/source/ref or target changes, config SHALL offer to prepare or refresh the checkout. Project-path browsing SHALL use the actual checkout and reject selections outside it. A checkout error SHALL keep the editor open with the reason visible. F10 SHALL open the save dialog on every tab. Esc at the top-level navigation SHALL open the same dialog. The dialog SHALL offer `Save and apply`, `Save only`, `Exit without saving`, and `Continue editing`. Apply SHALL run the same managed reconciliation as `agentctl apply`. After the TUI exits, a concise terminal summary SHALL appear.

## Visual and interaction contract

Use the **Deep Petrol & Electric Lime** palette in `src/ui/theme.rs`: canvas `#07191F`, panel `#0C252D`, brighter header/footer chrome `#12323C`, inactive border `#1D4D58`, focused border `#2DA8B3`, lime `#A3E635`, violet inspector accent `#8B5CF6`, primary text `#E2F1F4`, secondary text `#7C9EA8`, selected row `#143A45`, and warm status yellow `#EAB308`. All colors SHALL be `Color::Rgb`.

The CONFIG header SHALL have the brighter chrome background and vertical padding. Its first row shows a green `>_`, separator, bold white `agentctl`, and a rounded `config` badge at the far right. A lime horizontal rule sits beneath this brand row; do not show a separate current-step text line in the header. Leave a small gap between the rule and tab navigation. The footer SHALL have the brighter chrome background, a lime top rule, inset keyboard hints, then a blank row before the workspace/status row. The workspace name and config directory are separated by a centered dot; a warm-yellow view status is right-aligned. The three content tabs are initially empty except for a short placeholder identifying the active view. Build later content without assuming a fixed split-pane layout.

Running commands SHALL show completed/current/pending steps at left and recent activity plus an electric-lime `Gauge` at right. The footer SHALL show context-dependent key badges at left and concise workspace/status information at right. Left/Back SHALL be shown wherever available. The UI closes before plain terminal output. There is no responsive one-column mode; a wide terminal is expected.

## Scenarios

### New project

- **WHEN** config starts
- **THEN** it shows the three tabs, and changing tabs updates the placeholder for the selected view

### Marketplace changed

- **WHEN** source or ref changes
- **THEN** its catalog is refetched and dependent plugin/profile lists reflect the new revision or a visible fetch error

### Repository changed

- **WHEN** a repository source and target are selected
- **THEN** config offers checkout preparation and later path selections use the local checkout

### Tab navigation

- **WHEN** Left/Right, Tab, or Shift+Tab is pressed
- **THEN** the selected tab changes and its placeholder is displayed
