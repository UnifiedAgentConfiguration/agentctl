# Shared project instructions

## Purpose

Demonstrate that one private instruction source is visible in both example modules.

## Requirements

### Requirement: Shared instructions stay visible

Both example modules SHALL use the same private `AGENTS.md` source.

#### Scenario: Edit the private instruction file

- **WHEN** the private `AGENTS.md` is changed after setup
- **THEN** the linked file in each example module shows the change
