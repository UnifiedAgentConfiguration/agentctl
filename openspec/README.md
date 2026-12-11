# DevForge AgentCtl OpenSpec

`config.yaml` selects the `spec-driven` schema. The current supported behavior is in `specs/<capability>/spec.md`. The archived [design](changes/archive/2026-12-09-modular-rust-agentctl/design.md) explains the Rust module boundaries.

## Capabilities

- [Private project initialization](specs/private-project-initialization/spec.md)
- [Project manifest](specs/project-manifest/spec.md)
- [Workspace setup](specs/workspace-setup/spec.md)
- [Agent start](specs/agent-start/spec.md)
- [Marketplaces and plugins](specs/marketplaces-and-plugins/spec.md)
- [Standalone skills](specs/standalone-skills/spec.md)
- [Diagnostics and output](specs/diagnostics-and-output/spec.md)

## Try the CLI

Build with `cargo build --release --locked` and inspect `target/release/agentctl --help`. Run `agentctl init PROJECT_CONFIG_DIR`, fill `project.repository.source` in the generated `project.yaml` if needed, then run `agentctl setup PROJECT_CONFIG_DIR --target PROJECT_REPOSITORY_DIR`. From inside the checkout, run `agentctl start codex resume` or `agentctl start claude`.

The local example uses an isolated temporary home and no network marketplaces: `cargo build --locked && ./examples/demo/run-demo.sh`. It creates a private configuration and a Git checkout with two project paths, then prints their paths for inspection.
