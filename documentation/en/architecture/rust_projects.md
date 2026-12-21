# Rust Project Architecture

[Documentation](TOC.md) · [Français](../../fr/architecture/rust_projects.md)

## Responsibility

The Rust project layer translates effective Rust conventions into native Rust and Cargo configuration.

It does not own transaction publication or Git staging.

See [Rust project contract](../contracts/rust_projects.md) .

## Discovery and Inventory

Project discovery establishes the native topology of independent packages, workspaces, members, exclusions and
standalone projects.

`RustInventory` represents the availability of configuration and topology information without requiring correction
planning.

It supports graphical presentation and contextual tool operations.

Topology discovery must not be unnecessarily duplicated between inventory, convention resolution and planning.

## Convention Resolution

`RustConvention` represents declarations and applicable deductions for a directory context.

`RustResolution` associates effective conventions and tool contexts with the relevant project locations and files.

Resolution retains property provenance and uses general configuration authority rather than inventing Rust-specific
authority comparisons.

Edition fallback must follow the eventual decision described in
[OD-01](../open_decisions.md#od-01--edition-fallback-and-native-authority) .

## Compatibility

`RustCompatibility` represents the common Rust compatibility rules concerning editions, resolvers and inheritance.

`EffectiveConventions` represents assessment of effective native values against applicable minimum releases and selected
toolchains.

Compatibility must be evaluated using the effective projected configuration, not isolated manifest fields.

## Native Planners

The retained planning responsibilities include:

| Responsibility     | Native concern                            |
| ------------------ | ----------------------------------------- |
| Manifest planning  | Cargo package and workspace configuration |
| Toolchain planning | Native toolchain configuration            |
| Rustfmt planning   | Applicable native Rustfmt configuration   |
| Topology planning  | Workspace membership and detachment       |

These responsibilities produce proposed corrections without publishing them.

Manifest planning must use native inheritance when applicable and retain literal values where inheritance is
unsupported.

Resolver corrections must account for Cargo's effective native resolver rather than unnecessarily writing redundant
configuration.

Membership changes must account for the effective native topology, including affected default members.

## Inherited Configuration

Detachment planning must identify inherited values and their originating workspace context.

Values must be materialized with relative paths interpreted according to their original meaning.

The planning operation must not claim preservation of native behavior that cannot be established.

Workspace-level profiles, patches and replacements remain an unresolved part of this responsibility.

## Tool Context

`RustContext` represents selected Rust execution context.

Tool resolution and execution consume this context through the common tool-management boundary.

Native planning must not independently locate or install Rust tools.

## Source Location

The following directories locate the corresponding production responsibilities. Their presence does not establish
implementation compliance with the target architecture.

- [`src/rust_projects`](../../../src/rust_projects)
