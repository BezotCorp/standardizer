# External Tools

[Documentation](../../documentation/en/TOC.md) · [Français](README.fr.md)

## Role in the Project

Resolve, execute and manage external tools in the applicable project context.

External tools retain responsibility for their own transformations. This domain does not own transaction recovery or
versioning.

## Directory Structure

- [`tool_biome/`](tool_biome/) — Biome integration.
- [`tool_rustfmt/`](tool_rustfmt/) — Rustfmt integration.

## Files

The following existing files locate the principal responsibilities. This is not a compliance assessment.

- [`tool_manager.rs`](tool_manager.rs) — Contextual tool management.
- [`tool_context.rs`](tool_context.rs) — Tool context.
- [`executable_search.rs`](executable_search.rs) — Executable discovery.
- [`formatter_process.rs`](formatter_process.rs) — Formatter execution.
- [`tool_projection.rs`](tool_projection.rs) — Projected tool output.

## Documentation

- [External tools contract](../../documentation/en/contracts/tools.md)
- [Tool architecture](../../documentation/en/architecture/tools.md)
- [Conformance contract](../../documentation/en/contracts/conformance.md)
