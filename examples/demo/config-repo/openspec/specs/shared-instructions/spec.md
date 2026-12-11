# Shared instructions

## Requirements

### Requirement: Copy and augment private instruction templates

The demo checkout SHALL use `instructions/AGENTS.md` from the private configuration as the root instruction template. AgentCtl SHALL append a table of active standalone skills to generated instructions. The private template SHALL remain unchanged.

#### Scenario: Update private guidance

- **WHEN** `instructions/AGENTS.md` changes after setup
- **THEN** doctor reports drift and setup updates the managed checkout copy
