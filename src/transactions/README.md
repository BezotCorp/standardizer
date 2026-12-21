# Transactions

[Documentation](../../documentation/en/TOC.md) · [Français](README.fr.md)

## Role in the Project

Persist prepared corrections, publish their expected content, coordinate recoverable progress and authorize cleanup.

The engine must remain independent of language conventions and formatter semantics. Native versioning operations remain
behind the transaction host boundary.

## Files

The following existing files locate the principal responsibilities. This is not a compliance assessment.

- [`transaction.rs`](transaction.rs) — Transaction lifecycle.
- [`transaction_store.rs`](transaction_store.rs) — Persistent transaction storage.
- [`transaction_entry.rs`](transaction_entry.rs) — Correction entry metadata.
- [`transaction_phase.rs`](transaction_phase.rs) — Global progress.
- [`binary_patch.rs`](binary_patch.rs) — Content reconstruction.
- [`file_publisher.rs`](file_publisher.rs) — Publication responsibility.
- [`temporary_file.rs`](temporary_file.rs) — Temporary publication file.
- [`transaction_host.rs`](transaction_host.rs) — External responsibility boundary.
- [`cleanup_worker.rs`](cleanup_worker.rs) — Authorized cleanup.

## Documentation

- [Transaction contract](../../documentation/en/contracts/transactions.md)
- [Transaction architecture](../../documentation/en/architecture/transactions.md)
- [Storage architecture](../../documentation/en/architecture/storage.md)
- [Recovery architecture](../../documentation/en/architecture/recovery.md)
- [Portability contract](../../documentation/en/contracts/portability.md)
