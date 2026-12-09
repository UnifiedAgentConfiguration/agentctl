# Rust module design

## Goals

Each command has an entry point that orchestrates domain modules. I/O boundaries and parsing are separate so a change to terminal prompts, YAML validation, Git checkout handling, symlink mapping, or native CLI invocation has one primary owner.

## Module boundaries

| Module | Responsibility |
| --- | --- |
| `main.rs` | Call the CLI entry point and return its exit code. |
| `cli/commands/*.rs` | Parse command-specific arguments, report steps, and coordinate operations. |
| `console/input.rs`, `console/init.rs`, `console/browser.rs` | Terminal I/O, guided initialization, and target directory selection. |
| `config/types.rs`, `config/source.rs`, `config/parser.rs` | Manifest model, Git/path source parsing, YAML loading, and validation. |
| `project/template.rs`, `project/checkout.rs` | Create the private starter files; clone or validate a checkout and locate its root. |
| `workspace/state.rs`, `workspace/mapping.rs`, `workspace/diagnostics.rs` | Machine-local state, symlink and Git exclusion mapping, and drift checks. |
| `runtime/home.rs`, `runtime/marketplaces.rs`, `runtime/plugins.rs`, `runtime/launch.rs` | Directory-specific agent homes, native registration, plugin installation, and native process launch. |

The CLI depends on these narrower modules. Manifest parsing does not depend on terminal input; workspace mapping does not choose CLI arguments; native runtime receives parsed configuration and workspace state.

## Data flow

`init` collects terminal answers and passes them to private template creation. `setup` loads and validates the manifest, selects or creates a Git checkout, maps private files into it, persists workspace state, prepares agent homes, and runs diagnostics. `start` resolves the invocation and project roots, loads registered configuration when present, prepares the selected agent home, and invokes the native binary with fixed isolation arguments and forwarded user arguments.

## Platform boundaries

Native process spawning uses Rust `std::process::Command`; symlink creation has Unix and Windows implementations. The executable does not require Python. Git and the chosen native agent CLI remain runtime dependencies. CI builds macOS, Linux, and Windows artifacts.
