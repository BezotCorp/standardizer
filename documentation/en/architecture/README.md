# Target Architecture

[Documentation](../TOC.md) · [Français](../../fr/architecture/README.md)

## Role in the Project

The architecture defines how the product responsibilities must be organized to satisfy the functional contracts.

## Scope

It covers configuration resolution, project discovery, conformance orchestration, native planning, tool integration,
transaction persistence, publication, recovery, versioning and graphical presentation.

## Relationship with Production

The [system architecture](overview.md) establishes the correction pipeline and dependency boundaries. The specialized
documents describe the responsibilities of the corresponding domains and identify their source locations.

Component names identify established responsibilities. They do not automatically authorize new abstractions or establish
that the current implementation is compliant.

## Documentation

- [Table of contents](TOC.md) — Architectural reference.
- [Functional contracts](../contracts/README.md) — Required product guarantees.
- [Open decisions](../open_decisions.md) — Unresolved architectural and functional questions.
