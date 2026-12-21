# Transaction Contract

[Documentation](TOC.md) · [Français](../../fr/contracts/transactions.md)

## TX-01 — Purpose

Transactions preserve sufficient information to recover interrupted corrections and complete applicable repository
operations.

They are not an additional versioning system.

They must not require permanent repository duplication or full backups.

The transaction mechanism must remain independent of language conventions, formatter implementations and the internal
representation of Git.

A transaction must not be considered globally atomic across all repository files.

Individual publication integrity and recoverability are the intended guarantees.

## TX-02 — Correction Representation

Each persisted correction contains:

- Destination path.
- Initial content SHA-256 digest.
- Expected content SHA-256 digest.
- Binary patch.
- Information required for subsequent versioning.

Initial and expected absence must be representable.

The expected digest is calculated from the projected content before publication and is immutable for that correction.

Binary patches may contain multiple replacement ranges.

Their size may approach the size of the original or projected content when a transformation affects most of a file.

A transaction must contain no competing corrections for the same destination.

## TX-03 — Global Phases

Transaction progress is represented by empty global marker files.

| Order | Marker                   |
| ----- | ------------------------ |
| 1     | `preparing_in_memory`    |
| 2     | `prepared_in_memory`     |
| 3     | `persisting_transaction` |
| 4     | `transaction_persisted`  |
| 5     | `applying_changes`       |
| 6     | `changes_applied`        |
| 7     | `updating_versioning`    |
| 8     | `versioning_updated`     |
| 9     | `transaction_completed`  |

A successor phase must be durably recorded before information required only by its predecessor becomes eligible for
removal.

When multiple valid phase markers remain after interruption, the most advanced marker identifies the recorded phase.

The presence of a marker must not justify accepting invalid, incomplete or corrupted correction data.

Directory renaming and mutable per-file progress journals must not replace the retained phase and content-based recovery
model.

## TX-04 — Persistence

The correction collection must be persisted and validated before the corresponding original files are modified.

Persistence must account for correction count, entry consistency, destination uniqueness and patch validity.

Incomplete preparation must not be mistaken for a complete persisted transaction.

A transaction format that cannot be interpreted safely must not be replayed.

## TX-05 — Publication

The required publication sequence is:

1. Inspect and verify the current destination state.
2. Reconstruct the expected content.
3. Verify the reconstructed content against the persisted expected digest.
4. Exclusively create a complete temporary publication file.
5. Preserve available original permissions.
6. Synchronize the prepared file.
7. Revalidate the destination and applicable initial state.
8. Publish using the native filesystem operation.
9. Verify the resulting destination state.
10. Complete applicable directory synchronization.

Creation and deletion must follow the equivalent state and integrity requirements for their operation.

Original files must not be overwritten through incremental direct writes.

Publication failures must preserve information required for recovery.

There must be no silent direct-write fallback.

## TX-06 — Integrity Verification

The recorded expected digest must never be replaced with a digest calculated from unexpected published content.

A matching digest establishes that the expected content is present.

It does not establish which process produced that content.

The transaction engine must not invoke a formatter to independently validate the semantics of already prepared content.

Its responsibility is publication integrity, state verification and recovery.

## TX-07 — Recovery

Before durable transaction persistence, incomplete preparation may be discarded and recomputed when it is safe to do so.

After durable persistence, recovery must use the recorded correction data.

| Observed state     | Required interpretation                                        |
| ------------------ | -------------------------------------------------------------- |
| Initial state      | The prepared correction remains potentially applicable         |
| Expected state     | The expected content is present; another write is unnecessary  |
| Divergent state    | The obsolete correction must not be applied                    |
| Absent destination | Interpret according to the planned initial and expected states |

Content state and versioning state must be evaluated independently.

Recovery must reconsider changed inputs and applicable protections before applying any replacement correction.

Corrupted transaction data must not be used to reconstruct or publish repository content.

## TX-08 — Conformance Recovery

A completely prepared transaction does not require a fresh projection merely because publication or cleanup was
interrupted.

Lost or incomplete preparation and detected divergence require reconsideration and fresh projection as applicable.

During `fix` , recoverable situations must be handled automatically.

Following an interruption, `resume` provides the developer's recovery entry point before further repository
modifications.

Repeated recovery must not unnecessarily repeat an already completed publication or versioning operation.

The exact limits of automatic recovery attempts are not established.

## TX-09 — Concurrent Modifications

The repository is not expected to be edited concurrently with correction.

Detected concurrent changes must nevertheless be interpreted before publication and versioning.

Non-administered file protections remain applicable during recovery.

For administered files, the historical decision accepts a residual concurrency window between final state verification
and native publication.

This limitation must not be extended to justify ignoring a divergence that Standardizer has actually observed.

The transaction mechanism must not claim complete isolation from non-cooperating processes.

## TX-10 — Progressive Cleanup

Cleanup is part of the transaction lifecycle.

The transaction engine is the sole authority determining which persisted elements are no longer required.

Once a successor phase has been durably recorded, elements required exclusively by the completed predecessor may be
removed.

The cleanup worker must progressively execute authorized removals while transaction processing continues where possible.

It must not make independent decisions about correction validity.

Information required by the current phase or any remaining recovery obligation must remain available.

Cleanup must not wait unnecessarily until final completion to remove information whose lifetime has already ended.

This does not authorize premature removal of patches or versioning information that recovery may still need.

## TX-11 — Final Cleanup

The final completion marker must remain until authorized correction cleanup has completed.

Deferred cleanup must never affect data belonging to a subsequent transaction.

Repeated recovery after interruption during cleanup must remain safe.

Temporary publication files belong to the transaction lifecycle rather than relying exclusively on process termination
or object destruction.

## TX-12 — Untrusted Storage

Persisted transaction data originating from another working copy must not be trusted for recovery.

Unmarked, unexpected or untrusted local storage must not be silently destroyed or replayed.

The exact recognition and recovery policy for imported storage is an
[open decision](../open_decisions.md#od-04--imported-and-untrusted-transaction-storage) .

## TX-13 — Resource Consumption

Persisted correction payloads must not be retained unnecessarily in memory.

Persistence and publication must process individual correction payloads progressively where possible.

Compact correction metadata may remain available to coordinate the transaction.

The architecture must avoid unnecessary repository copies and redundant complete patch representations.

No fixed memory bound, execution time or storage ratio is established without measurement.
