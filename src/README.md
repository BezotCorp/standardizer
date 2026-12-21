# Standardizer Source Code

[Documentation](../documentation/en/TOC.md) · [Français](README.fr.md)

## Role in the Project

This directory contains the Standardizer production implementation. The functional contracts and target architecture
define the reference against which this implementation is evaluated.

## Directory Structure

- [`cli/`](cli/README.md) — Command-line operations.
- [`configuration/`](configuration/README.md) — Configuration and authority resolution.
- [`goals/conformance_goal/`](goals/conformance_goal/README.md) — Conformance and recovery orchestration.
- [`gui/`](gui/README.md) — Graphical presentation.
- [`project_files/`](project_files/) — Repository file representation.
- [`rust_projects/`](rust_projects/README.md) — Rust project discovery and native planning.
- [`tools/`](tools/README.md) — External tool integration.
- [`transactions/`](transactions/README.md) — Transaction persistence, publication and cleanup.
- [`versioning_system/`](versioning_system/README.md) — Versioning integration.

## Files

- [`main.rs`](main.rs) — Program entry point.
- [`durable_filesystem.rs`](durable_filesystem.rs) — Filesystem durability operations.
- [`native_correction.rs`](native_correction.rs) — Native correction representation.
- [`routing.rs`](routing.rs) — File routing.
- [`running_operation.rs`](running_operation.rs) — Operation coordination.

These locations identify existing production domains. They do not establish that their implementations satisfy the
approved reference.

## Documentation

- [Functional contracts](../documentation/en/contracts/TOC.md)
- [Target architecture](../documentation/en/architecture/TOC.md)
- [Open decisions](../documentation/en/open_decisions.md)
