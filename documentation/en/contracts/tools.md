# External Tools Contract

[Documentation](TOC.md) · [Français](../../fr/contracts/tools.md)

## TOL-01 — Responsibility Boundary

External tools remain responsible for their own operations.

Standardizer integrates their supported interfaces rather than reimplementing their behavior.

Rustfmt provides Rust formatting.

Biome provides formatting or other explicitly requested transformations.

Git provides repository versioning operations.

Standardizer determines when these operations are applicable and how their results participate in repository
conformance.

## TOL-02 — Contextual Resolution

Tool selection must account for the context of the file, project or workspace concerned.

Resolution, availability assessment and execution must use compatible contextual information.

A tool reported as available must correspond to the tool that would actually be executed in that context.

Executable discovery must have a common implementation rather than independent search mechanisms for each consumer.

## TOL-03 — Explicit Rust Toolchains

When a Rust toolchain is explicitly selected, executable discovery uses Rustup's toolchain-specific resolution.

When no toolchain is explicitly selected, native executable discovery remains applicable.

The retained execution policy disables implicit Rustup installation through `RUSTUP_AUTO_INSTALL=0` .

## TOL-04 — Tool Installation

Missing tool availability and tool installation are separate concerns.

Conformance assessment must not install tools implicitly.

Only `fix` may offer installation during conformance execution.

Explicit installation, reinstallation and removal operations must target the selected toolchain when a toolchain is
applicable.

## TOL-05 — Execution Results

The integration must distinguish:

- Successful execution without content transformation.
- Successful execution with transformed content.
- Unavailable executable.
- Unsupported or invalid execution context.
- Failed tool execution.

A failed execution must not be interpreted as a successful correction.

A successful transformation does not require Standardizer to independently implement or verify the formatter's
formatting semantics.

## TOL-06 — Project Context

Native tool configuration and applicable exclusions must be respected.

Tool execution during correction preparation must not modify original destination files.

Providing projected native configuration to tools without prematurely publishing that configuration remains an open
integration question.

See [OD-03](../open_decisions.md#od-03--projected-formatter-context) .
