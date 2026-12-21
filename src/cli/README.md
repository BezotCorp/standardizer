# Command-Line Interface

[Documentation](../../documentation/en/TOC.md) · [Français](README.fr.md)

## Role in the Project

Interpret command-line operations and expose the application through its command-line interface.

Command dispatch must use the shared conformance, recovery and tool-management responsibilities.

## Files

The following existing files locate the principal responsibilities. This is not a compliance assessment.

- [`command.rs`](command.rs) — Command representation.
- [`help.rs`](help.rs) — Command-line help.
- [`tools_command.rs`](tools_command.rs) — Explicit tool operations.

## Documentation

- [Command contract](../../documentation/en/contracts/commands.md)
- [Conformance architecture](../../documentation/en/architecture/conformance.md)
- [Tool contract](../../documentation/en/contracts/tools.md)
