# Recovery Architecture

[Documentation](TOC.md) · [Français](../../fr/architecture/recovery.md)

## Responsibility

Recovery interprets persisted transaction state and the actual repository state following interruption or divergence.

It is shared by correction and explicit recovery commands.

See [Command contract](../contracts/commands.md) and [Transaction contract](../contracts/transactions.md) .

## Entry Point

`Recovery::prepare` represents common recovery preparation.

Both `fix` and `resume` establish local operational data protection before invoking the recovery responsibility.

Configuration validation must not prevent this preliminary protection.

Recovery must not replay imported or untrusted storage merely because its structure resembles a valid transaction.

## State Interpretation

Recovery considers:

- The recorded global phase.
- The completeness and validity of persisted entries.
- Outstanding reprojection and deletion requirements.
- Actual destination state.
- Actual versioning state.
- Applicable cleanup obligations.

Global phase information does not replace state verification.

## Preparation Interrupted

If the transaction did not reach durable persistence, incomplete preparation may be discarded when safe.

The required projection must then be reconstructed.

Incomplete persisted entries must never be treated as a complete correction collection.

## Publication Interrupted

For each applicable correction:

```mermaid
flowchart TD
    State[Observe current destination]
    Expected{Matches expected state?}
    Initial{Matches initial state?}
    Recognize[Recognize existing result]
    Apply[Verify eligibility and apply prepared correction]
    Reconsider[Do not apply obsolete correction]
    Reproject[Request state reconsideration and fresh projection]

    State --> Expected
    Expected -->|Yes| Recognize
    Expected -->|No| Initial
    Initial -->|Yes| Apply
    Initial -->|No| Reconsider
    Reconsider --> Reproject
```

Expected and initial states may represent absence.

Recognizing an already published result may require completing pending synchronization or versioning obligations.

It does not require reformatting identical expected content.

## Versioning Interrupted

Recovery must evaluate actual repository versioning state separately from content state.

A file matching its expected digest may still require an eligible versioning operation.

An existing or externally changed index state must not be overwritten from obsolete assumptions.

## Divergence

A correction whose initial and expected states no longer match the destination cannot be used as if its underlying input
remained valid.

The conformance coordinator must reconsider affected state using the applicable configuration and protections.

The retained reprojection model may obtain a fresh repository-wide projection.

During an ongoing `fix` , this remains an internal recovery responsibility.

## Finalization Interrupted

A complete projection must not be repeated solely because finalization or cleanup was interrupted.

Remaining authorized cleanup and versioning obligations must be completed using their persisted control information.

The completion marker must not disappear before the cleanup obligation it represents has ended.

## Retry Behavior

Temporary Git index locking follows its established versioning policy.

Other recoverable conditions require differentiated handling rather than a universal retry rule.

Automatic recovery must not become an unbounded loop or silently repeat an obsolete correction.

The exact general retry policy remains open.

## Source Location

The following directories locate the corresponding production responsibilities. Their presence does not establish
implementation compliance with the target architecture.

- [`src/goals/conformance_goal`](../../../src/goals/conformance_goal)
- [`src/transactions`](../../../src/transactions)
