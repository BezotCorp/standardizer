# Graphical Interface Architecture

[Documentation](TOC.md) · [Français](../../fr/architecture/graphical_interface.md)

## Responsibility

The graphical interface presents project configuration, effective conventions and tool-management operations to the
developer.

It consumes the shared application responsibilities rather than implementing a separate conformance system.

## Repository Context

`StandardizerGui` represents the graphical application entry point.

Repository selection must support opening a repository from an applicable directory within it.

Repository interpretation must use compatible boundaries with the command-line application.

## Project Inventory

The graphical interface consumes Rust inventory and effective configuration information without requiring correction
planning.

Project and workspace scopes must reflect the discovered native repository topology.

The interface must not invent its own project discovery mechanism.

## Conventions Presentation

`ConventionsView` represents presentation of effective conventions.

It must distinguish declared, derived and native information where relevant and display applicable provenance.

The presentation layer must not independently resolve authority or derive configuration values inconsistent with
production planning.

## Configuration Editing

`ConfigurationEditor` represents editing of the team and developer configuration files.

Edits must use the same configuration schemas and validation responsibilities as the command-line application.

Developer configuration must not expose unsupported Rust convention properties.

Saving configuration must preserve existing file integrity.

The retained approach uses temporary publication under the applicable Standardizer correction lock and verifies that the
configuration file has not changed since its relevant observation.

The graphical interface must not silently overwrite an externally modified configuration.

## Tool Management

`ToolsPanel` represents contextual availability reporting and explicit tool-management operations.

The selected project or workspace determines the applicable tool context.

Tool operations must delegate to the common `ToolManager` and Rust context responsibilities.

The graphical interface must not maintain independent executable discovery or installation behavior.

## Boundary

Introducing graphical presentation must not create a second configuration, discovery, conformance or transaction
implementation.

## Source Location

The following directories locate the corresponding production responsibilities. Their presence does not establish
implementation compliance with the target architecture.

- [`src/gui`](../../../src/gui)
