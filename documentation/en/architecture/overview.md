# Target Architecture

[Documentation](TOC.md) · [Français](../../fr/architecture/overview.md)

## Scope

This document describes the intended architecture of Standardizer.

It is not an inventory of the current source tree and does not establish that every component already satisfies its
assigned responsibility.

The component names used throughout this reference identify architectural roles and anchors from the established
development records. They do not automatically authorize additional modules, types or interfaces.

## Architectural Objective

Standardizer is a conformance coordinator built around independent responsibilities:

- Configuration and authority resolution.
- Repository and project discovery.
- Specialized conformance planning.
- External tool integration.
- Common correction projection.
- Transaction persistence and publication.
- Recovery and cleanup.
- Repository versioning.
- User-facing presentation.

## Correction Pipeline

```mermaid
flowchart TD
    Command[Fix or Resume]
    Protection[Local data protection]
    Recovery[Recovery preparation]
    Configuration[Effective configuration]
    Discovery[Repository and project discovery]
    Planning[Native correction planning]
    Tools[Contextual external tools]
    Projection[Composed in-memory projection]
    Persistence[Transaction persistence]
    Publication[File publication and integrity verification]
    Versioning[Eligible versioning operations]
    Completion[Completion]

    Command --> Protection
    Protection --> Recovery
    Recovery --> Configuration
    Configuration --> Discovery
    Discovery --> Planning
    Discovery --> Tools
    Planning --> Projection
    Tools --> Projection
    Projection --> Persistence
    Persistence --> Publication
    Publication --> Versioning
    Versioning --> Completion
```

Recovery may complete an already persisted transaction without executing a new projection.

Progressive cleanup accompanies the transaction phases and is not restricted to the end of this pipeline.

`check` uses the non-mutating assessment responsibilities without entering the correction transaction or versioning
pipeline.

## Responsibility Boundaries

| Responsibility      | Owns                                              | Does not own                  |
| ------------------- | ------------------------------------------------- | ----------------------------- |
| Configuration       | Effective conventions and provenance              | Filesystem publication        |
| Project discovery   | Native project topology                           | Versioning policy execution   |
| Native planning     | Applicable native corrections                     | Transaction execution         |
| Tool integration    | Contextual tool execution                         | Transaction recovery          |
| Projection          | Expected corrected content                        | Publication                   |
| Transaction engine  | Persistence, publication and recovery state       | Language and Git semantics    |
| Versioning adapter  | Repository state and native versioning operations | Language conventions          |
| Cleanup worker      | Authorized removals                               | Correction validity decisions |
| Graphical interface | User interaction                                  | Independent business logic    |

## Dependency Direction

Specialized planning produces correction data for the common transaction mechanism.

The transaction mechanism does not depend on the language or tool that produced its correction data.

Versioning-specific execution remains behind the versioning boundary.

The graphical interface and command-line operations consume the same effective configuration, project inventory and
tool-management logic.

## Reference Documents

- [Configuration](configuration.md)
- [Conformance pipeline](conformance.md)
- [Rust projects](rust_projects.md)
- [Tools](tools.md)
- [Transactions](transactions.md)
- [Storage](storage.md)
- [Recovery](recovery.md)
- [Versioning](versioning.md)
- [Graphical interface](graphical_interface.md)

## Source Location

The following directories locate the corresponding production responsibilities. Their presence does not establish
implementation compliance with the target architecture.

- [`src`](../../../src)
