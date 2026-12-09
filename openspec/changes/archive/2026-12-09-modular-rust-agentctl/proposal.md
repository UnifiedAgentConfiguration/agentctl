# Modular Rust AgentCtl and OpenSpec documentation

## Why

The single-file implementation and broad prose draft obscured which CLI behaviors are supported. The current CLI needs a small, explicit contract and separate Rust responsibilities.

## What Changes

- Record the current CLI behavior as OpenSpec capability specs.
- Keep `main.rs` and command handlers thin.
- Separate terminal prompts, private manifest parsing, project checkout and template work, workspace mapping and state, and native agent runtime.
- Keep a runnable local example for observing symlink and workspace behavior.

## Scope

This change documents and structures `init`, `setup`, `start`, marketplace/plugin application, and diagnostics. It does not introduce organization policy composition or specification-tool provisioning.
