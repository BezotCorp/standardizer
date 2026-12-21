# Coding point — 2026-12-18

## Initial state

Branch: `feat/centralized-tool-configuration`

Previous development record:
[2026-12-17](coding-point-17-12-2026.md).

The configuration authority model, common correction pipeline and transaction
protocol established during the previous development cycle remain applicable.

The current work concentrates on the implementation of transaction storage,
memory retention, file publication, recovery and cleanup.

## Objectives

- Reduce memory retention during transaction persistence and publication.
- Separate individual correction data from global transaction state.
- Centralize temporary publication files.
- Preserve recoverability after publication failures.
- Clarify filesystem requirements and portability limitations.
- Identify the remaining transaction validation work.

## Transaction memory management

### Initial implementation

The transaction representation retained binary patches alongside correction
metadata.

Keeping all persisted patches in memory was unnecessary once the correction
data had been written to storage.

The patch encoding path also required an additional complete encoded
representation before persistence.

These allocations increased memory retention during large correction runs.

### Retained approach

The transaction engine now consumes projected corrections progressively
during persistence.

For each correction, the engine computes the required digests and binary
patch, releases the corresponding projected contents and writes the
individual correction data.

Patch encoding writes replacement ranges directly to the destination file.

Loaded transaction entries no longer retain their binary patches.

Each patch is decoded and validated independently during transaction loading.
Publication loads the patch associated with the current correction.

This separates lightweight correction metadata from potentially large
binary payloads.

### Remaining limitations

The initial projection still retains the complete collection of planned
corrections in memory.

Patch decoding still requires a buffer containing the encoded patch,
in addition to allocations required by the decoded representation.

The publication path also reconstructs the complete projected content
before writing it.

The changes reduce unnecessary memory retention, but do not establish
a fixed memory consumption bound.

No quantitative memory benchmark has been performed for the resulting
implementation.

## Transaction storage

### Decision

Individual correction data and global transaction progress now use
separate directories.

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
    ├── .gitignore
    ├── entry_count
    ├── reprojection_required
    └── <phase marker>
```

### Prepared corrections

The `.standardizer/prepared/` directory contains numbered correction
entries.

Each entry contains the destination path, initial and expected digests,
binary patch and versioning information.

The optional `content` file contains the complete result prepared for
publication.

It is a temporary publication file, not a backup or an additional
persistent version of the destination.

### Global transaction state

The `.standardizer/transactions/` directory contains global transaction
progress and control information.

The existing nine transaction phases remain unchanged.

The entry count allows recovery to detect incomplete correction collections.
Entry numbering and destination uniqueness are validated during loading.

The reprojection marker records that completion of the persisted transaction
does not necessarily complete the overall conformance operation.

No additional phase journal or per-file status mechanism is introduced.

### Rationale

Separating these responsibilities makes the lifecycle of correction data
independent of the representation of global progress.

It also provides a dedicated location for temporary publication files
without creating temporary artifacts beside repository files.

The previous nested storage organization is superseded by this decision.

## File publication

### Centralized preparation

The complete reconstructed content is now written into the corresponding
prepared correction entry.

Its expected digest is verified before temporary file creation.

The temporary file is created exclusively, receives the available original
permissions and is synchronized before publication.

An existing incomplete temporary file may be removed and reconstructed
from the persisted correction data.

The destination and initial content are checked again before publication.

Native filesystem renaming publishes the prepared content.

The destination directory and, when distinct, the source directory are
synchronized on supported platforms.

The resulting destination content is verified against the expected digest.

### Temporary file lifecycle

Temporary file cleanup is no longer tied to object destruction.

A temporary file left by an interrupted process belongs to its persisted
correction entry and remains subject to transaction recovery and cleanup.

This makes its lifecycle explicit and avoids relying on destructors that
cannot execute after abrupt process termination.

### Filesystem boundaries

Centralized temporary files introduce a requirement that the prepared
directory and destination belong to the same filesystem.

Cross-filesystem renaming cannot provide the required native publication
operation.

An alternative approach would create temporary files on each destination
filesystem. This would require additional tracking and recovery rules for
temporary files outside the centralized transaction storage.

That approach is deferred to avoid expanding the current transaction
protocol before its existing guarantees have been validated.

The retained behavior is:

- Use native filesystem renaming.
- Report cross-filesystem rename errors explicitly.
- Preserve the transaction data when publication fails.
- Never fall back to direct writes into original files.

Cross-filesystem publication is outside the current validation scope.

### Portability

Mandatory hard links remain excluded from the implementation.

Directory synchronization is implemented on Unix platforms.

Equivalent directory synchronization is not currently implemented on
non-Unix platforms.

Linux, Windows and macOS remain target platforms, but successful
compilation does not establish equivalent durability guarantees.

Filesystem-specific behavior, including FAT and exFAT, requires execution
testing.

## Recovery and reprojection

### Shared recovery

The `fix` and `resume` commands use a common recovery mechanism.

An interrupted transaction is evaluated before a new correction proceeds.

When the transaction has not reached durable persistence, incomplete
preparation can be discarded and recomputed.

Once persisted, the correction data remains available for recovery.

### Divergence handling

A file matching its initial digest remains eligible for publication.

A file matching its expected digest does not require another write.

A file matching neither state is considered divergent and must be
reconsidered rather than receiving an obsolete patch.

Detected divergence requests a fresh projection.

The correction pipeline limits repeated projection attempts to three
when concurrent changes continue to invalidate the planned result.

This avoids both blind publication of stale results and unbounded
correction loops.

### Overall correction completion

Transaction completion and conformance completion are distinct.

The `reprojection_required` marker preserves the need to finish the
overall correction after individual transaction data has been removed.

This includes fresh projection when required and completion of the
automatic deletion staging policy.

The marker is removed after successful completion of the overall correction.

### Already published results

Recovery recognizes a destination that already contains the expected
content.

The publication path synchronizes the relevant directories when accepting
such a result, allowing recovery to repeat synchronization after an
interruption without rewriting the file.

The behavior of this path for absent destinations and missing parent
directories still requires validation.

### Storage compatibility

Transactions using the former nested prepared directory are not migrated
automatically.

Recovery rejects that storage organization rather than interpreting it
according to the new layout.

The current implementation is still within the same development cycle.
A general transaction migration mechanism is not introduced.

## Protection against tracked transaction data

Both prepared correction storage and global transaction storage are local
operational data.

If either directory contains tracked entries, the corresponding persisted
transaction cannot be trusted as belonging to the current working copy.

Recovery validates both storage locations before discarding their contents
and removing the tracked entries from the index.

A fresh projection is requested instead of applying the discarded data.

Ordinary local configuration remains protected by the established
`.standardizer/` exclusion and untracking policy.

The interruption window between discarding untrusted storage and durably
recording the reprojection requirement requires further review.

## Cleanup

### Responsibilities

The transaction engine remains the sole authority determining which
persisted elements may be removed.

The cleanup worker executes explicitly authorized filesystem removals.

It does not interpret transaction phases or determine correction validity.

### Current implementation

Earlier phase markers are removed after the next phase has been recorded.

Individual correction data is retained until the transaction reaches
completion, except when an incomplete preparation is discarded before
publication.

The cleanup worker processes prepared files and directories through a
bounded queue.

Directory removals are followed by parent directory synchronization on
supported platforms.

The worker completes before transaction storage is closed and before
another transaction can begin.

The final phase marker is removed after prepared correction cleanup.

### Remaining work

The current worker is primarily used during final cleanup.

Further overlap between authorized cleanup and transaction execution has
not yet been implemented.

Any optimization must preserve the marker ordering guarantees and must
not allow deferred cleanup to affect subsequent transactions.

The final cleanup sequence, including interruption during marker removal
and directory removal, requires dedicated validation.

## Architecture review

### Correction composition

Native corrections and formatter projections now use a common transaction
engine.

However, the current projection pipeline can skip formatter processing
for files that already have a native correction.

The desired behavior is to compose applicable corrections in memory and
produce a single final correction for each destination.

This avoids duplicate transaction entries without omitting an applicable
conformance operation.

### Projected formatter configuration

Rustfmt and Biome obtain projected results through standard input.

The remaining integration problem is ensuring that their execution
context reflects projected native configuration rather than only the
configuration currently present on disk.

Tool resolution and configuration discovery also require review to
identify repeated operations that can be avoided.

### Authority resolution

The determination of administered files and the planning of native
corrections contain overlapping convention and topology decisions.

Both responsibilities should derive from the same effective authority
resolution, including files that already conform.

This must not introduce a separate language-specific staging mechanism.

### Versioning integration

File publication and versioning use distinct transaction phases.

Local configuration untracking and automatic deletion staging still
occur outside individual correction publication.

Their interruption behavior and relationship to overall correction
completion require further review.

## Rust and Cargo findings

The remaining language-specific work includes:

- Workspace membership resolution and native exclusions.
- Explicit members and directory discovery restrictions.
- Implicit membership through path dependencies.
- Repeated dependency and topology discovery.
- Preservation of inherited configuration during project detachment.
- Effective edition, toolchain and minimum Rust version validation.

Materializing inherited package properties, dependencies and lints does
not preserve every workspace-level behavior.

Profiles, patches and replacements remain a known limitation when
detaching a project.

Cargo lockfile updates and source migrations remain outside the
current development scope.

## Validation

Compilation succeeded after the transaction storage and temporary
publication changes.

The successful compilation establishes that the modified components
integrate at the Rust type and compilation level.

It does not establish interruption safety, complete recovery correctness
or cross-platform durability.

The complete test suite has not been confirmed against the latest
storage organization.

No additional successful test count is claimed for this development
record.

### Test adaptation

Existing transaction fixtures require updates to reflect:

- The separate prepared and transaction directories.
- Persisted entry counts.
- Individual patch loading.
- Centralized temporary publication files.
- Reprojection after interrupted or divergent corrections.

Concurrency tests must distinguish content divergence from index
divergence and verify the applicable authority rules.

Tests must inspect actual repository content, Git index state and
transaction storage where relevant.

## Superseded decisions and implementation assumptions

The following entries update the previous development record without
changing its historical content.

| Previous reference                           | Current decision or status                                                                       |
| -------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| Transaction storage organization             | Prepared correction data and global transaction state use separate directories.                  |
| Progressive persistence as a design option   | Progressive patch persistence is implemented.                                                    |
| Temporary file location                      | Temporary publication content is centralized in prepared correction entries.                     |
| Temporary cleanup through object destruction | Cleanup is controlled by transaction recovery and the cleanup worker.                            |
| Recovery without fresh projection            | Recovery may request a new projection when the persisted correction cannot complete conformance. |
| Cross-filesystem publication                 | Explicitly deferred; the current implementation requires a common filesystem.                    |
| Directory durability                         | Unix directory synchronization is implemented; non-Unix guarantees remain incomplete.            |

The authority model, global phase ordering and prohibition of direct Git
index manipulation remain unchanged.

## Outstanding work

### Transaction engine

- [ ] Audit every phase transition and its durability requirements.
- [ ] Verify interruption during preparation and patch persistence.
- [ ] Verify interruption during temporary file reconstruction.
- [ ] Verify interruption before and after native publication.
- [ ] Verify synchronization failures after publication.
- [ ] Verify already published deletions and missing parent directories.
- [ ] Verify corrupted, missing and structurally invalid correction data.
- [ ] Verify patch results that do not match the expected digest.
- [ ] Review destination and parent directory validation.
- [ ] Review interruption while discarding tracked transaction storage.
- [ ] Complete marker-authorized cleanup behavior.
- [ ] Verify interruption during final cleanup.
- [ ] Verify repeated recovery and idempotence.
- [ ] Measure and review remaining memory consumption.

### Conformance pipeline

- [ ] Compose native corrections and formatter projections.
- [ ] Supply projected configuration to formatter execution.
- [ ] Unify authority determination and native correction planning.
- [ ] Review repeated tool and topology resolution.
- [ ] Audit versioning operations outside individual file publication.

### Rust and Cargo

- [ ] Complete workspace topology validation.
- [ ] Review membership, exclusions and path dependencies.
- [ ] Verify preservation of inherited configuration.
- [ ] Review effective convention compatibility checks.
- [ ] Resolve remaining defects within the established configuration scope.

### Product validation

- [ ] Adapt existing integration tests.
- [ ] Add missing interruption and recovery scenarios.
- [ ] Verify historical repository protection behavior.
- [ ] Validate Linux, Windows and macOS execution.
- [ ] Validate relevant filesystem capabilities.
- [ ] Complete documentation against the validated implementation.
- [ ] Run the complete production validation suite.

## Final state

The transaction engine now separates individual correction data from
global transaction progress.

Patch persistence and loading no longer require retaining all binary
patches in memory.

Temporary publication files are centralized and managed through the
transaction lifecycle.

The implementation compiles successfully.

The main remaining work concerns interruption safety, cleanup completion,
formatter composition, Rust topology correctness and comprehensive
validation.

The development cycle remains open.
