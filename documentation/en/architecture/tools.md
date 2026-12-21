# Tool Architecture

[Documentation](TOC.md) · [Français](../../fr/architecture/tools.md)

## Responsibility

The tool layer provides contextual executable discovery, availability reporting, execution and explicit tool-management
operations.

Its contract is defined in [Tools](../contracts/tools.md) .

## Context

`ToolContext` represents the information needed to resolve and execute a tool for the applicable repository, project or
file.

Context must preserve the relevant selected Rust toolchain and native configuration requirements.

Context is supplied by the existing configuration and project resolution responsibilities.

## Common Resolution

`ToolManager::resolve` represents the common contextual resolution responsibility.

`ExecutableSearch` represents shared native executable discovery.

Tool status reporting, correction execution and graphical tool management must use compatible resolution.

Independent Rustfmt resolution mechanisms within each consumer are not part of the target architecture.

## Rust Context

Selected Rust toolchains use the applicable Rustup resolution mechanism, including `rustup which --toolchain` .

Native executable discovery remains applicable when no explicit toolchain is selected.

Execution must preserve the prohibition of implicit Rustup installation.

Explicit tool-management operations supply the selected toolchain when applicable.

## Formatter Execution

Formatting integrations obtain projected output through supported external tool interfaces.

Standard input is the retained mechanism for Rustfmt and Biome projection.

The tool layer must distinguish successful execution, unavailable tools and failed operations.

It must not own correction transaction phases, repository staging or recovery decisions.

## Configuration Context

Formatter execution needs the actual applicable project context.

Where native configuration is also being corrected, this may involve configuration not yet present on disk.

The target must preserve both context correctness and non-mutating projection.

The precise mechanism is not established by this architecture document.

See [OD-03](../open_decisions.md#od-03--projected-formatter-context) .

## Source Location

The following directories locate the corresponding production responsibilities. Their presence does not establish
implementation compliance with the target architecture.

- [`src/tools`](../../../src/tools)
