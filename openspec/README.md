# agentctl OpenSpec

**Contract version:** 1.0.0

`config.yaml` selects the `spec-driven` schema. The supported behavior is in `specs/<capability>/spec.md`.

## Capabilities

- [Project manifest](specs/project-manifest/spec.md)
- [Workspace apply](specs/workspace-apply/spec.md)
- [Agent start](specs/agent-start/spec.md)
- [Marketplaces and plugins](specs/marketplaces-and-plugins/spec.md)
- [Marketplace profiles](specs/marketplace-profiles/spec.md)
- [Standalone skills](specs/standalone-skills/spec.md)
- [Diagnostics and output](specs/diagnostics-and-output/spec.md)

## Try the CLI

Build with `cargo build --release --locked` and inspect `target/release/agentctl --help`. Run `agentctl config PROJECT_CONFIG_DIR` in an interactive terminal to create or edit the project configuration, then run `agentctl apply PROJECT_CONFIG_DIR --target PROJECT_REPOSITORY_DIR`. From inside the checkout, run `agentctl start codex resume` or `agentctl start claude`.

The local example uses an isolated temporary home and no network marketplaces: `cargo build --locked && ./examples/demo/run-demo.sh`. It creates a private configuration and a Git checkout with two project paths, then prints their paths for inspection.
