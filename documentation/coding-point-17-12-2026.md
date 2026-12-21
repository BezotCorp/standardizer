# Coding point — 2026-12-17

## Initial state

Branch: `feat/centralized-tool-configuration`

Reference commits:

- `8374252501dd23f6d8617c1671787059daad3689`: repository configuration and versioning policies.
- `c4a8e70`: reference implementation preceding the current development cycle.

Standardizer is evolving from a repository formatting utility into a technical
conformance engine capable of enforcing shared development conventions.

The configuration model, Rust project discovery and native configuration
planners provide the foundations for this evolution. However, the correction
pipeline requires a common execution model to ensure consistent publication,
versioning and interruption recovery.

## Objectives

- Establish a consistent authority model for repository conventions.
- Materialize Rust conventions through native configuration files.
- Unify native corrections and formatter operations.
- Preserve repository integrity during correction and interruption.
- Restore a clear separation between Standardizer and Git responsibilities.
- Limit memory and storage consumption without compromising recovery.

## Configuration and authority

### Configuration sources

Configuration properties are resolved independently according to the following
authority order:

1. Team configuration.
2. Developer configuration.
3. Default or native behavior.

Within the same authority, the most specific applicable declaration takes
precedence: project, workspace, then language.

All configuration properties remain optional. Neither configuration file is
required, and an empty configuration object is valid.

The resolution model retains the origin of each resolved property. Its
architecture must allow additional configuration sources without requiring
changes to individual language planners.

No remote organization configuration is introduced within the current scope.

### Administered files

An initial approach considered staging only the changes associated with
administered properties. This would require separating technical corrections
from personal modifications within individual files.

This approach was rejected because it introduces selective staging semantics,
additional index manipulation and language-specific decisions into the
versioning layer.

The retained model separates configuration authority from versioning granularity:

- Authority is determined property by property.
- Publication and staging operate file by file.
- A file is administered when at least one team convention directly governs
  its content.
- Administered properties are corrected while unrelated properties are
  preserved.
- An eligible administered file is staged in its entirety, including existing
  personal modifications.
- An administered file that already conforms remains subject to this policy.
- Untracked administered files are eligible for staging unless ignored.
- Files without directly applicable team conventions retain the historical
  protection mechanisms.

Using an administered property as a tool input does not make the processed
file administered. For example, selecting a Rust edition for Rustfmt does
not grant authority over every Rust source file.

This distinction keeps the authority model independent of languages,
formatters and file types.

### Versioning policies

Automatic deletion staging is configured through
`versioning.automatic_deletions`.

| Policy                     | Behavior                                                        |
| -------------------------- | --------------------------------------------------------------- |
| `never`                    | Never stage deletions automatically.                            |
| `only_deletions_remaining` | Stage eligible deletions when no other unstaged changes remain. |
| `always`                   | Stage eligible deletions despite unrelated unstaged changes.    |

The historical behavior remains the default.

Existing conflict detection, deletion revalidation and protection of
previously staged changes remain applicable.

The versioning configuration is not tied to Git-specific terminology or
implementation details.

## Rust configuration

### Scope

The current development cycle covers:

- Edition.
- Toolchain.
- Minimum supported Rust version.
- Cargo resolver.
- Workspace membership.
- Project-specific conventions.
- Standalone projects.

Dependency administration, lockfile management and source migrations are
outside the current scope.

Unsupported configuration properties must be rejected explicitly rather
than accepted without effect.

### Native configuration

Cargo manifests and Rust tool configuration remain the effective configuration
consumed by the Rust ecosystem.

Shared properties should use native Cargo inheritance where applicable,
including `workspace.package` and inherited member properties.

Project-specific exceptions must remain possible without duplicating unrelated
workspace configuration.

When no convention is declared, native configuration remains authoritative.
In particular, Rust 2024 must not become an implicit Standardizer default.

Missing native files may be created when the available configuration provides
sufficient information. Package names, dependencies and unrelated values must
not be invented.

### Workspace topology

Repository discovery must support independent packages, multiple workspaces
and nested workspaces without requiring a root Cargo manifest.

Workspace membership must account for native declarations, exclusions,
explicit workspace associations and path dependencies.

Making a project standalone requires more than removing its membership
declaration. Inherited package properties, dependencies and lints must be
materialized where their semantics can be preserved.

Relative paths must be adjusted when their reference directory changes.

The preservation of workspace-level profiles, patches and replacements
requires further investigation.

### Effective compatibility

Edition, minimum Rust version and toolchain compatibility must be evaluated
against the effective projected configuration.

The validation model must distinguish:

- Missing properties.
- Invalid administered values.
- Native values that prevent an administered correction.
- Unrelated native values that do not affect the correction.

An unavailable administered toolchain must not result in a successful
conformance report.

Toolchain selection must not implicitly download missing toolchains.

## Architecture review

### Configuration and planning

The following components provide useful architectural boundaries:

| Component                                                 | Responsibility                                            |
| --------------------------------------------------------- | --------------------------------------------------------- |
| `RepositoryConfiguration`, `Settings`                     | Configuration loading and resolution.                     |
| `Authority`, `ConfigurationSource`, `Resolved`, `Scope`   | Property authority, provenance and contextual resolution. |
| `FileEntity`, `ProjectFile`, `FileLocation`, `Versioning` | File identity, location and versioning metadata.          |
| `RustLayout`, `RustResolution`, `CargoTopology`           | Rust project discovery and effective configuration.       |
| `ManifestPlanner`, `ToolchainPlanner`, `RustfmtPlanner`   | Native configuration planning.                            |

These responsibilities should remain distinct from correction publication
and versioning execution.

### Correction pipeline

Separate native correction and formatter execution paths were identified as
an obstacle to consistent interruption recovery.

The retained architecture uses a common execution pipeline:

```text
Configuration resolution
        |
Repository discovery
        |
Specialized correction planning
        |
In-memory projection
        |
Transaction persistence
        |
File publication
        |
Result validation
        |
Versioning
        |
Cleanup
```

Language-specific planners determine the required corrections.

The transaction engine is responsible for persistence, publication,
recovery and cleanup. It must not depend on Cargo, Rustfmt, Biome or Git
implementation details.

The versioning adapter determines how eligible corrections are recorded.

### Formatter configuration

Formatter output must be obtained without modifying original files during
preparation.

Standard input provides a suitable interface for obtaining projected output
from Rustfmt and Biome.

However, formatter execution also depends on native project configuration,
toolchain selection and exclusion rules.

A formatter may require configuration that has been projected but not yet
published. Supplying this context without prematurely modifying original
files remains an integration problem.

## Git responsibilities

### Findings

Direct index manipulation was introduced through an index lock abstraction
and grouped staging operations.

This creates several architectural problems:

- Standardizer assumes responsibilities belonging to Git.
- Grouped staging introduces a separate versioning execution path.
- Cleanup based on object destruction cannot handle abrupt termination.
- Cargo-specific dependency relationships influence staging policy.

### Decision

Git remains responsible for creating, locking and updating its index.

Standardizer must use native Git commands through a common versioning
mechanism.

The existing retry behavior for temporary Git index locks is retained:

- Maximum waiting period of ten seconds.
- Retry interval of fifty milliseconds.
- Revalidation of the operation before each attempt.
- No removal of Git-owned locks.

A Standardizer-specific lock may serialize cooperating correction processes,
but it must not replace Git's own synchronization mechanisms.

Revalidation followed by a Git command is not an atomic compare-and-swap
operation. Complete isolation from external Git operations is not guaranteed.

## Transaction design

### Objectives

An interrupted correction must leave sufficient information to determine
which operations remain necessary.

The design must avoid permanent repository duplication, full backups and
an additional internal versioning system.

Recovery must be independent of language-specific correction logic.

### Persisted correction data

Each correction is represented by:

- Its destination path.
- Its initial SHA-256 digest.
- Its expected SHA-256 digest.
- A binary patch.
- Information required for subsequent versioning.

The expected digest is calculated from the projected content before
publication. It must never be replaced with a digest observed after writing.

Initial and expected absence must be representable for file creation and
deletion.

A binary patch containing multiple replacement ranges was selected to avoid
storing complete file contents when only limited regions change.

A patch may nevertheless approach the size of the original or projected file
when a correction affects most of its content.

### Transaction phases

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

The next marker must be created and synchronized before the preceding
marker becomes eligible for removal.

If several markers coexist after an interruption, the most advanced marker
represents the recorded phase.

Per-file progress is determined from actual file contents and persisted
digests rather than additional mutable status files.

Directory renaming is not used to represent transaction phases.

### Publication

Direct writes into original files were rejected because interruption during
a write could leave incomplete content.

The retained publication sequence is:

1. Read and verify the current state.
2. Reconstruct the expected content.
3. Verify its projected digest.
4. Write the complete result into a temporary file.
5. Apply available original permissions.
6. Synchronize the prepared file.
7. Revalidate the destination.
8. Publish the prepared file.
9. Verify the published result.

Mandatory hard links were rejected because their availability is not
consistent across supported filesystems, particularly FAT and exFAT.

Native filesystem renaming is the preferred publication mechanism where
its guarantees are sufficient.

There must be no silent fallback to direct writes.

The exact organization of prepared files and platform-specific durability
guarantees remain subject to implementation and validation.

### Recovery

Recovery compares the current state with the persisted initial and expected
digests.

| Current state    | Interpretation                                                         |
| ---------------- | ---------------------------------------------------------------------- |
| Initial digest   | The correction remains to be applied.                                  |
| Expected digest  | The expected result is already present.                                |
| Different digest | The correction must be reconsidered.                                   |
| Absent file      | Interpret according to the planned creation, deletion or modification. |

A matching expected digest establishes that the expected content exists.
It does not establish which process produced it.

Before `transaction_persisted`, incomplete preparation may be discarded
and recomputed.

After persistence, recovery must use the recorded transaction data.

A divergent file must not receive an obsolete patch. Its current state
must be evaluated against the applicable conventions.

The normal recovery procedure is `standardizer resume`.

When `fix` encounters an interrupted transaction, it must use the same
recovery mechanism before continuing.

The `check` command remains non-mutating and does not perform recovery.

### Concurrency

Standardizer is not a collaborative editor. Repository modifications during
correction are unsupported and must be discouraged explicitly.

A residual concurrency window exists between final verification and file
publication.

For administered files, the risk of overwriting an external modification
during this interval is accepted rather than introducing complex
platform-specific synchronization mechanisms.

Historical protections remain applicable to non-administered files.

This decision does not remove the requirement to detect and reconsider
divergences observed before publication.

### Cleanup

Cleanup is a separate execution responsibility, but not a separate
transaction authority.

A secondary worker may remove only the files and directories explicitly
authorized by the transaction engine.

Earlier markers become eligible for removal after their successors have
been recorded durably.

Patches and digests remain available until the transaction no longer
requires them.

The final completion marker must be removed after the authorized cleanup
has completed.

Deferred cleanup must never affect data belonging to a subsequent
transaction.

## Protection of local configuration and transaction data

The `.standardizer/` directory contains shared configuration and local
operational data.

Only `.standardizer/team.json` is intended to be versioned.

The exclusion policy must be applied both to the local Git exclusions
and the versioned root `.gitignore`:

```gitignore
!/.standardizer/
/.standardizer/*
!/.standardizer/team.json
```

Applying the policy to the versioned ignore file protects subsequent clones.

The existing removal of incorrectly tracked developer configuration must
be extended to all local Standardizer data.

The root ignore file is administered when Standardizer applies these
mandatory protection rules and is therefore eligible for whole-file staging.

Persisted transaction data originating from another working copy must not
be trusted for recovery.

## Validation

The historical integration suite contains 53 tests covering established
repository behavior.

Subsequent development runs reported 86 and 103 successful tests.
A later implementation run reported 117 successful tests.

These results represent different intermediate implementations and do not
establish the validity of the final architecture.

The test suite requires review to ensure that its expectations match the
retained authority, publication and recovery contracts.

Reported validation limitations include:

- A Clippy module-inception exclusion.
- Rust formatting discrepancies.
- Missing Windows and macOS execution coverage.
- Incomplete validation of filesystem durability guarantees.

## Outstanding work

- [ ] Complete the common transaction execution path.
- [ ] Eliminate direct Git index manipulation and grouped staging.
- [ ] Integrate native corrections and formatter projections.
- [ ] Finalize temporary file publication and cleanup.
- [ ] Verify recovery at every transaction phase.
- [ ] Verify corrupted and incomplete transaction data handling.
- [ ] Validate workspace topology and effective Rust conventions.
- [ ] Preserve inherited configuration when detaching projects.
- [ ] Review historical and newly introduced tests.
- [ ] Validate Linux, Windows and macOS behavior.
- [ ] Validate relevant filesystem capabilities, including FAT and exFAT.
- [ ] Complete production documentation.

Tests must exercise production behavior without expanding production
visibility solely for testing purposes.

## Final state

The functional authority model and transaction protocol have been defined.

The principal architectural direction is a common correction engine with
native publication and independent versioning responsibilities.

Several implementation approaches have been rejected because they introduce
unnecessary coupling, platform restrictions or integrity risks.

The development cycle remains open. Intermediate test results are available,
but complete validation of the retained architecture has not been established.
