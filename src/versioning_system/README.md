# Versioning

[Documentation](../../documentation/en/TOC.md) · [Français](README.fr.md)

## Role in the Project

Interpret repository versioning state and execute eligible native versioning operations.

Git remains responsible for its index and locks. This domain must preserve repository protections and must not
independently resolve language conventions.

## Directory Structure

- [`git/`](git/) — Native Git integration.

## Files

The following existing files locate the principal responsibilities. This is not a compliance assessment.

- [`versioning.rs`](versioning.rs) — Versioning boundary.
- [`versioning_status.rs`](versioning_status.rs) — Versioning state.
- [`git/git_repository.rs`](git/git_repository.rs) — Git repository operations.
- [`git/git_transaction_host.rs`](git/git_transaction_host.rs) — Git transaction integration.
- [`git/staging_request.rs`](git/staging_request.rs) — Staging request.
- [`git/staging_instruction.rs`](git/staging_instruction.rs) — Staging instruction.

## Documentation

- [Versioning contract](../../documentation/en/contracts/versioning.md)
- [Versioning architecture](../../documentation/en/architecture/versioning.md)
- [Configuration contract](../../documentation/en/contracts/configuration.md)
