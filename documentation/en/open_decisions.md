# Open Decisions

[Documentation](TOC.md) · [Français](../fr/open_decisions.md)

## Purpose

This document records questions that require an explicit functional or architectural decision.

It does not authorize implementation of the described options.

It is not a list of defects, implementation tasks or outstanding commits.

For each question, the established constraints remain applicable until the corresponding reference is updated.

A demonstrated implementation discrepancy belongs in an issue. A missing product decision belongs here.

## OD-01 — Edition Fallback and Native Authority

### Context

The December 17 record rejected an implicit Rust 2024 default.

The December 19 record introduced deduction of an edition from the minimum Rust version and applied that edition as a
convention.

That record explicitly identified this behavior as a decision made without prior specification.

The subsequent product clarification establishes Rust 2024 as the officially supported edition and intended fallback,
with explicit selection available for other editions.

The exact relationship between fallback, native edition and minimum Rust version remains to be determined.

### Established Constraints

- Rust 2024 is the officially supported edition.
- Other editions remain explicitly selectable.
- Effective native configuration must be compatible with the minimum Rust version and selected toolchain.
- A minimum Rust version must not silently authorize an unrelated source migration.

### Options

- **Use 2024 only when no effective edition exists** — Preserves existing native editions; requires precise absence
  handling
- **Use 2024 whenever team edition is absent** — Establishes a uniform default; may conflict with existing native
  choices or minimum versions
- **Use native edition for manifests and 2024 only as a tool fallback** — Separates tool execution defaults from
  configuration administration; requires a clear interpretation of effective edition
- **Require an explicit compatible edition when 2024 cannot apply** — Avoids an implicit historical edition choice;
  requires a clear diagnostic

These options may be combined, but no combination is selected here.

### Investigations

- Identify cases involving literal and inherited native editions.
- Identify cases involving an exact historical release or minimum.
- Distinguish tool execution fallback from native manifest administration.
- Determine which behavior is expected when 2024 is incompatible.
- Establish whether an existing native edition requires explicit team administration before modification.

### Related Reference

[Rust project contract](contracts/rust_projects.md) .

## OD-02 — Automatic Recovery and Retry Policy

### Context

An ongoing `fix` must automatically handle recoverable situations.

The December 18 implementation used three projection attempts when concurrent changes repeatedly invalidated
corrections.

That implementation choice does not establish a validated product-wide retry policy.

### Established Constraints

- Do not require manual `resume` during an ongoing recoverable `fix` .
- Do not repeatedly apply an obsolete correction.
- Do not continue indefinitely without meaningful progress.
- Preserve repository integrity when recovery cannot complete.
- The existing ten-second Git index-lock policy remains distinct.

### Options

- **Fixed attempt limit** — Predictable upper bound; may terminate recoverable work prematurely
- **Time-based recovery budget** — Bounds elapsed time; may be unsuitable for slow legitimate operations
- **Retry according to failure classification** — Avoids treating persistent and transient failures identically;
  requires precise classifications
- **Retry according to observable progress** — Can avoid arbitrary repeat counts; requires a reliable definition of
  progress

### Investigations

- Classify temporary Git locks, correction locks, content divergence, tool failures, permission failures and filesystem
  failures.
- Determine which conditions can change without user intervention.
- Evaluate the cost of fresh projection after repeated modifications.
- Distinguish retryable interruption from invalid persisted data.
- Define useful failure reporting when recovery cannot continue.

### Related References

- [Commands](contracts/commands.md)
- [Transactions](contracts/transactions.md)
- [Recovery architecture](architecture/recovery.md)

## OD-03 — Projected Formatter Context

### Context

Native configuration and formatter corrections share an in-memory projection.

An external formatter may depend on native configuration that has not yet been published.

The December 19 record retained in-memory Rustfmt projection with the original Rustfmt configuration, replacing
temporary projection files.

This does not resolve every case in which effective formatter context changes during the same correction operation.

### Established Constraints

- Original destination files must not be modified during preparation.
- Applicable native and formatter corrections must be composed.
- External formatters retain responsibility for formatting.
- A successfully prepared result must not be reformatted solely for redundant semantic validation after publication.
- Transaction execution must remain independent of formatter behavior.

### Options

- **Supply projected settings through native tool arguments** — Avoids premature publication; depends on supported tool
  interfaces
- **Supply projected configuration through a minimal isolated context** — May provide complete native settings;
  introduces temporary context lifecycle requirements
- **Use existing native context when equivalent** — Avoids unnecessary preparation; equivalence must be established
- **Separate dependent correction stages** — Can allow native configuration to become effective before formatting;
  changes lifecycle and recovery considerations

No option authorizes repository duplication or a new staging protocol.

### Investigations

- Inspect the actual Rustfmt and Biome interfaces.
- Determine which projected configuration changes affect execution.
- Establish how original and projected exclusion rules interact.
- Determine cases where existing native context is sufficient.
- Assess whether multiple applicable tools require an explicit composition order.
- Evaluate integrity and recovery implications before changing the transaction boundary.

### Related References

- [Conformance contract](contracts/conformance.md)
- [Tools contract](contracts/tools.md)
- [Conformance architecture](architecture/conformance.md)

## OD-04 — Imported and Untrusted Transaction Storage

### Context

Transaction storage must belong to the working copy whose interrupted correction is being recovered.

The December 18 record described discarding tracked storage.

The December 19 record superseded that behavior with local-data preservation and a Git-side refusal to replay storage
present both on disk and in HEAD.

A HEAD overlap does not by itself answer every question about the origin or current validity of local operational data.

The precise policy for recognizing and handling imported storage has not been established by the subsequent product
discussion.

### Established Constraints

- Do not replay transaction data originating from another working copy.
- Do not destroy local data merely because it was incorrectly tracked.
- Untracking must preserve working-directory content.
- Unexpected or unmarked prepared storage must be preserved and reported.
- Recovery must not depend on language-specific assumptions.
- Avoid unnecessary permanent obstruction of legitimate correction.

### Options

- **Retain conservative refusal when storage overlaps HEAD** — Prevents a class of imported replay; may also block valid
  local recovery
- **Establish stronger working-copy provenance** — Can distinguish storage origin more precisely; introduces additional
  identity and lifecycle requirements
- **Isolate ambiguous storage before starting a fresh correction** — Preserves questionable data; requires
  interruption-safe isolation and cleanup policies
- **Require explicit intervention for ambiguous cases** — Limits automated assumptions; increases manual recovery
  requirements

These are alternatives for evaluation, not approved changes to storage.

### Investigations

- Examine tracked, historically tracked and newly created local storage.
- Distinguish HEAD presence, index presence and working-directory presence.
- Examine branch changes, linked worktrees and cloned repositories.
- Determine whether valid local recovery can be distinguished from delivered data without adding an internal versioning
  mechanism.
- Evaluate interruption between protection, trust assessment and establishment of a fresh correction.

### Related References

- [Configuration contract](contracts/configuration.md)
- [Transactions](contracts/transactions.md)
- [Versioning contract](contracts/versioning.md)

## OD-05 — Platform and Filesystem Durability

### Context

The target platforms are Linux, Windows and macOS.

The December 18 record reported implemented Unix directory synchronization and incomplete equivalent non-Unix
guarantees.

The centralized temporary publication model also introduces a filesystem-boundary constraint.

These are implementation and validation limitations, not authorization to remove functional guarantees from a platform.

### Established Constraints

- No incremental direct-write fallback.
- No mandatory hard-link requirement.
- Preserve recoverable transaction information after publication failure.
- Distinguish process interruption from operating-system or power interruption.
- Do not claim unverified platform equivalence.

### Options

- **Maintain centralized same-filesystem publication** — Preserves the current storage organization; cannot support
  every cross-filesystem layout
- **Introduce destination-local temporary publication where required** — May support additional layouts; requires
  explicit lifecycle and recovery rules
- **Use equivalent platform-native durability mechanisms** — Preserves intended guarantees where technically possible;
  requires platform-specific evidence
- **Document a demonstrated technical limitation** — Makes guarantees truthful; requires an explicit product decision on
  supported behavior

### Investigations

- Verify actual native file replacement guarantees on target platforms.
- Determine available file and directory synchronization mechanisms.
- Evaluate permission preservation and symbolic-link behavior.
- Verify source and destination directory synchronization requirements.
- Examine FAT, exFAT and cross-filesystem behavior.
- Distinguish local filesystem guarantees from unsupported assumptions about network or other filesystem arrangements.
- Establish what durability can be demonstrated under each failure model.

### Related References

- [Portability contract](contracts/portability.md)
- [Transaction storage architecture](architecture/storage.md)

## OD-06 — Workspace-Level Semantics During Detachment

### Context

Detaching a Cargo member requires preservation of inherited package properties, dependencies, lints and applicable
relative paths.

Workspace-level profiles, patches and replacements may affect a project even after ordinary inherited properties have
been materialized.

The December 17 and December 18 records identify this problem without establishing a complete transformation policy.

### Established Constraints

- Do not silently discard effective project behavior.
- Do not invent unrelated package configuration or dependencies.
- Preserve inherited values and path semantics where applicable.
- Dependency administration and lockfile management remain outside the current scope.

### Options

- **Materialize preservable workspace-level behavior** — Can support more detachments; requires accurate Cargo semantic
  analysis
- **Refuse detachment when preservation cannot be established** — Protects project behavior; limits automatic correction
- **Introduce explicitly administered exceptions** — Allows intentional behavior changes; requires a new configuration
  decision

### Investigations

- Identify Cargo configuration that remains workspace-dependent.
- Determine precedence and path semantics after detachment.
- Identify cases where equivalent native representation is possible.
- Identify cases where equivalence cannot be established within scope.
- Evaluate the effect on independent packages and multiple workspaces.

### Related Reference

[Rust project contract](contracts/rust_projects.md) .

## OD-07 — Granularity of Reprojection After Divergence

### Context

The December 19 record retains repository-wide reprojection after lost preparation, incomplete projection or detected
divergence.

This provides a consistent reconsideration of repository-wide conventions but may repeat work whose inputs remain valid.

The intended product behavior is to invalidate obsolete work without unnecessarily discarding valid work solely because
an unrelated operation was interrupted.

### Established Constraints

- Never apply an obsolete correction.
- Do not repeat a complete valid projection merely because publication or cleanup was interrupted.
- Account for relationships between configuration, topology and affected files.
- Do not introduce partial recovery that can leave applicable conventions unassessed.

### Options

- **Retain repository-wide reprojection for detected divergence** — Simple validity model; may repeat substantial
  preparation
- **Reproject according to established affected dependencies** — Can reduce repeated work; requires reliable dependency
  identification
- **Distinguish global configuration divergence from isolated content divergence** — May provide a limited optimization;
  requires clear validity boundaries

The retained repository-wide behavior remains the reference in the absence of a further decision.

### Investigations

- Identify state changes invalidating effective configuration.
- Identify native topology dependencies between planned corrections.
- Distinguish content divergence from index-only divergence.
- Determine which prepared work can remain valid.
- Measure the cost and complexity of repeated projection.
- Assess whether optimization would justify additional state.

### Related References

- [Transaction contract](contracts/transactions.md)
- [Recovery architecture](architecture/recovery.md)

## OD-08 — Coordination of Real Integration Scenarios

### Context

The test suite must establish production guarantees using real repositories and actual dependency behavior.

Concurrency and interruption scenarios require reliable evidence that the intended production interaction occurred.

Existing preparation capabilities and shell-based coordination must not be replaced automatically with a second test
application.

### Established Constraints

- Use the published repository preparer wherever applicable.
- Do not recreate external dependencies inside integration tests.
- Do not expand production visibility for testing.
- Do not add a simulation framework or reusable test infrastructure without an approved responsibility.
- Shell use is not prohibited.
- Platform restrictions must be technically justified.

### Options

- **Coordinate through real repository states and native Git operations** — Exercises actual integration; may require
  careful synchronization
- **Use existing native hooks and external observation** — Can expose useful execution boundaries; platform behavior
  must be verified
- **Extend the published preparer with a separately approved capability** — Centralizes repository preparation; must not
  transfer unrelated test execution responsibilities into the crate
- **Retain platform-specific coordination where intrinsically necessary** — Preserves meaningful scenarios; differences
  must remain justified

### Investigations

- Review actual preparer scenarios and guarantees.
- Identify production interactions that can be observed through real repository state.
- Determine where existing shell coordination is already portable.
- Establish which tests prove the intended interference actually occurred.
- Identify tests whose scenarios no longer correspond to a contract.
- Distinguish missing coverage from unnecessary synthetic behavior.

### Related Reference

[Testing contract](contracts/testing.md) .

## Resolving an Open Decision

A decision is resolved by recording the selected behavior in the applicable contract and architecture documents.

The corresponding open question can then be removed from this document.

If the implementation differs from the approved decision, corrective work is tracked through an issue containing the
observed discrepancy and its acceptance conditions.

The historical coding points remain unchanged.

Neither an existing implementation nor an existing test expectation is sufficient grounds for selecting an option
without approval.
