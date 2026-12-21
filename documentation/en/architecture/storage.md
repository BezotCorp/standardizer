# Transaction Storage Architecture

[Documentation](TOC.md) · [Français](../../fr/architecture/storage.md)

## Responsibility

Transaction storage represents prepared corrections independently from global transaction progress.

See [Transactions](../contracts/transactions.md) .

## Layout

The retained layout is:

```text
.standardizer/
├── team.json
├── dev.json
├── prepared/
│   ├── 000000/
│   │   ├── path
│   │   ├── before.sha256
│   │   ├── after.sha256
│   │   ├── patch
│   │   ├── versioning
│   │   └── content
│   └── ...
└── transactions/
    ├── entry_count
    ├── reprojection_required
    ├── deletions_required
    └── <phase marker>
```

This diagram includes the relevant optional and phase-dependent elements. They are not all required to exist
simultaneously.

The `content` file is a temporary publication file.

The transaction directory does not contain its own Git exclusion file.

## Prepared Corrections

Each numbered entry represents one destination correction.

It contains the data required to verify initial state, reconstruct expected content and perform subsequent versioning.

Persisted expected content identity is immutable for that correction.

The temporary publication file is not a backup or an independent version of the destination.

## Global State

`entry_count` identifies the expected correction collection size.

`reprojection_required` preserves an outstanding requirement to obtain a fresh projection.

`deletions_required` preserves the outstanding automatic deletion staging responsibility independently of individual
correction publication.

Global marker files represent transaction progress.

Mutable per-file progress records are not introduced.

## Storage Validation

Loading must validate the applicable storage structure and consistency.

Validation includes:

- Entry count and numbering.
- Destination uniqueness.
- Required correction metadata.
- Patch structure.
- Path and destination validity.
- Compatibility with the supported storage organization.

Unexpected or incomplete data must not be interpreted as a valid persisted correction.

Former incompatible transaction organizations must not be silently interpreted according to the retained layout.

A general transaction migration mechanism is not part of the current scope.

## Persistence and Memory

Patch persistence writes replacement information progressively without requiring all encoded patches to remain in
memory.

Loading validates individual patch representations.

Publication loads the correction payload when required.

The initial projection may retain multiple planned corrections in memory.

No quantitative memory bound follows solely from progressive persistence.

## Temporary Publication

Reconstruction produces complete temporary publication content.

An interrupted temporary file may be reconstructed from valid persisted correction information when its lifecycle
permits replacement.

The centralized location keeps temporary publication artifacts within the transaction storage.

The retained layout does not establish cross-filesystem publication support.

## Lifecycle

Storage cleanup follows the transaction engine's authorization.

The existence of old data is not sufficient authorization to delete it.

Prior phase markers and other obsolete elements become eligible for removal after their successor state has been durably
established.

Pending recovery obligations retain their necessary storage independently of cleanup progress.

Untrusted imported storage requires the policy discussed in
[OD-04](../open_decisions.md#od-04--imported-and-untrusted-transaction-storage) .

## Source Location

The following directories locate the corresponding production responsibilities. Their presence does not establish
implementation compliance with the target architecture.

- [`src/transactions`](../../../src/transactions)
