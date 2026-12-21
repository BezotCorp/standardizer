# Transaction Architecture

[Documentation](TOC.md) · [Français](../../fr/architecture/transactions.md)

## Responsibility

The transaction engine transforms a collection of prepared corrections into safely published repository changes and
associated versioning operations.

It provides recoverability across interruptions.

See [Transaction contract](../contracts/transactions.md) .

## Architectural Components

The established component names identify the following responsibilities:

| Component          | Responsibility                                             |
| ------------------ | ---------------------------------------------------------- |
| `Transaction`      | Coordinate transaction execution and lifecycle             |
| `TransactionEntry` | Individual persisted correction metadata                   |
| `TransactionStore` | Persist, load and validate transaction storage             |
| `TransactionPhase` | Interpret and advance global progress                      |
| `BinaryPatch`      | Represent and reconstruct content transformations          |
| `FilePublisher`    | Verify and publish a destination correction                |
| `TemporaryFile`    | Represent a prepared filesystem publication                |
| `TransactionHost`  | Connect external responsibilities to transaction execution |
| `CleanupWorker`    | Execute engine-authorized removals                         |

Concrete boundaries must preserve these responsibilities without requiring an additional abstraction for every
operation.

## Input and Output

The transaction receives prepared corrections.

It does not receive responsibility for determining Rust conventions, interpreting Cargo topology or checking formatter
semantics.

A publication outcome describes the actual result of applying or recognizing the prepared correction.

Versioning requirements remain associated with the relevant correction and are interpreted by the versioning boundary.

## Execution

```mermaid
flowchart TD
    Projection[Prepared corrections]
    Persistence[Persist and validate entries]
    Loading[Load current correction]
    Verification[Verify initial or expected state]
    Preparation[Reconstruct and synchronize temporary content]
    Publication[Native publication]
    Integrity[Verify expected destination state]
    Versioning[Versioning boundary]
    Completion[Complete transaction]

    Projection --> Persistence
    Persistence --> Loading
    Loading --> Verification
    Verification --> Preparation
    Preparation --> Publication
    Publication --> Integrity
    Integrity --> Versioning
    Versioning --> Completion
```

The diagram illustrates the responsibilities for a correction requiring publication. Global transaction markers govern
the complete collection; it does not define independently committed per-file transactions.

Already published results may bypass unnecessary reconstruction and publication.

## Phase Authority

The engine owns phase transitions.

A durable successor marker establishes when information required exclusively by the preceding phase can become eligible
for removal.

The cleanup worker must not advance phases or infer eligibility.

## Publication Independence

The publication mechanism verifies the prepared correction and actual filesystem state.

It must not call Rustfmt, Biome or language-specific validation.

The versioning host must not introduce formatter-specific behaviors to determine whether expected content is acceptable.

External state changes are returned to the conformance and recovery responsibilities for reconsideration.

## Progressive Resource Management

Correction payloads are persisted progressively.

Projected contents are released when the corresponding persistence operation no longer requires them.

The engine loads the patch associated with the current publication rather than retaining all transaction patches
unnecessarily.

Cleanup operates progressively on authorized obsolete data.

The exact lifetime of each persisted element must follow its recovery dependencies, not a generalized assumption that
all data belongs only to the phase in which it was created.

## Completion

The engine must ensure that deferred cleanup cannot affect another transaction.

The transaction must retain the information necessary to recover any interrupted operation until that obligation has
ended.

## Source Location

The following directories locate the corresponding production responsibilities. Their presence does not establish
implementation compliance with the target architecture.

- [`src/transactions`](../../../src/transactions)
