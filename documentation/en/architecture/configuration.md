# Configuration Architecture

[Documentation](TOC.md) · [Français](../../fr/architecture/configuration.md)

## Responsibility

Configuration architecture provides a single interpretation of configuration schemas, authority, scope and provenance.

It must satisfy the [configuration contract](../contracts/configuration.md) .

## Schema and Authority

The established architectural anchors are `Authority` and `Settings` .

Each authority defines which properties it accepts.

Validation must occur before configuration is supplied to correction planners.

Developer configuration must not be treated as an unrestricted lower authority copy of team configuration.

## Effective Resolution

`RepositoryConfiguration::resolve` represents the single property resolution responsibility.

Resolution determines:

- Whether an applicable declaration exists.
- Which authority owns it.
- Which scope applies.
- Which value is effective.
- Where the value originates.

Language-specific compatibility deductions operate on the resolved declarations without reimplementing general authority
precedence.

## Administered Status

Administered file determination and native correction planning must derive from the same effective conventions.

A separate versioning-specific interpretation of Rust authority would introduce inconsistent eligibility decisions.

An administered file may require no content correction while still remaining subject to the applicable staging policy.

## Local Directory Policy

`StandardizerDirectory` represents the policy owner for the `.standardizer` directory.

Its responsibilities include:

- Local and versioned configuration layout.
- Common versioning exclusion rules.
- Protection against accidental tracking of local data.
- Identification of transaction storage requiring trust assessment.

Git-facing execution uses the appropriate versioning integration.

The transaction store must not independently implement the same directory exclusion policy.

## Configuration Consumers

CLI assessment, correction planning, project inventory and graphical configuration presentation must consume compatible
effective values.

Configuration presentation must not maintain an independent convention resolver.

## Source Location

The following directories locate the corresponding production responsibilities. Their presence does not establish
implementation compliance with the target architecture.

- [`src/configuration`](../../../src/configuration)
