# Standardizer Documentation

[Documentation](../TOC.md) · [Français](../fr/README.md)

## Role in the Project

Standardizer is a technical conformance engine for development repositories. Its purpose is to apply shared development
conventions, use native ecosystem tools and preserve repository integrity throughout correction and recovery.

The reference defines the intended behavior and architecture independently of the current implementation.

## Directory Structure

- [`contracts/`](contracts/README.md) — What Standardizer must guarantee.
- [`architecture/`](architecture/README.md) — How responsibilities must be organized to satisfy the contracts.
- [`open_decisions.md`](open_decisions.md) — Questions requiring an explicit decision.
- [`implementation_reference.md`](implementation_reference.md) — Previous descriptive product documentation.

The existence of a contract does not establish that the current implementation satisfies it. The existence of an
implementation does not establish that its behavior is part of the approved contract.

## Reference Authority

This reference incorporates the latest explicit product decisions, followed by those established on December 19, 2026
and earlier decisions that remain applicable.

The [historical development records](../TOC.md) preserve the evolution of the product, including implementation
observations, superseded approaches and unresolved questions. They remain unchanged.

An implementation choice mentioned in a historical record is not automatically an approved functional decision.

## Maintaining the Reference

A functional or architectural decision must be reflected in the relevant reference document when it is approved.
Unresolved questions remain in the open decisions document until a decision is made.

The production implementation and test suite must be reviewed against this reference. A demonstrated discrepancy must be
identified precisely before corrective work is undertaken.

An issue describing a discrepancy should identify:

- The applicable contract or architectural responsibility.
- The observed production or test behavior.
- The evidence establishing the discrepancy.
- Its consequences.
- The expected behavior.
- The conditions under which the correction can be accepted.

Issues track implementation work. This documentation defines the reference against which that work is evaluated.
Contracts must not be weakened merely to accommodate the current implementation or make existing tests pass.

## Language Conventions

English is the reference language. The French documentation provides equivalent content and navigation. Changes to the
reference must maintain both language versions. Historical development records retain their original language and
content.

Documentation must be maintained with the change that affects it. Where no separate owner is identified, the repository
maintainer is responsible for the reference.

## Documentation

- [Table of contents](TOC.md) — Navigation through the documentation.
