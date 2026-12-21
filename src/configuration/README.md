# Configuration

[Documentation](../../documentation/en/TOC.md) · [Français](README.fr.md)

## Role in the Project

Provide configuration schemas, authority resolution, provenance and local Standardizer data policy.

Configuration resolution must remain common to assessment, correction planning, versioning eligibility and graphical
presentation.

## Files

The following existing files locate the principal responsibilities. This is not a compliance assessment.

- [`authority.rs`](authority.rs) — Configuration authority.
- [`settings.rs`](settings.rs) — Configuration settings.
- [`repository_configuration.rs`](repository_configuration.rs) — Repository property resolution.
- [`standardizer_directory.rs`](standardizer_directory.rs) — Local data policy.

## Documentation

- [Configuration contract](../../documentation/en/contracts/configuration.md)
- [Configuration architecture](../../documentation/en/architecture/configuration.md)
