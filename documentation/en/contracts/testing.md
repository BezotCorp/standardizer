# Testing Contract

[Documentation](TOC.md) · [Français](../../fr/contracts/testing.md)

## TST-01 — Purpose

Tests establish whether the production implementation satisfies the functional contracts of Standardizer.

A successful test suite is not sufficient if its scenarios do not exercise the intended production behavior.

Tests must not establish new product requirements independently of the approved reference.

## TST-02 — Production Boundaries

Tests must execute production behavior through its intended interfaces.

Production visibility must not be expanded solely to make implementation details accessible to tests.

Production behavior must not be altered to accommodate a synthetic test scenario.

Tests must respect the same Rust code quality conventions as the product, including the prohibition of `super` and
direct use of `libc` .

## TST-03 — Repository Preparation

The published `standardizer-prepare-test-repository` crate is the repository preparation tool.

Its existing capabilities must be examined and used wherever applicable.

Scenarios may introduce additional repository changes required to exercise a particular contract after preparation.

They must not duplicate repository preparation mechanisms already provided by the preparer.

New reusable preparation capabilities belong to an explicit architectural discussion rather than being introduced
independently into integration tests.

## TST-04 — Real Dependencies

Integration tests must exercise the production integration with real repositories and real external tools.

They must not recreate Git, Rustfmt or Biome behavior inside the test suite.

The purpose of these tests is not to verify that those dependencies implement their own responsibilities correctly.

The purpose is to verify that Standardizer uses their actual operations and handles the resulting repository state
according to its contracts.

Missing tool scenarios must establish actual unavailability in the selected execution context rather than inventing
unrelated tool behavior.

A repository modification can be introduced directly when the functional scenario concerns the modification itself,
without attributing it to a fictitious formatter.

A synthetic executable or dependency simulation must not be introduced as an implicit substitute for the real production
integration.

Any exceptional need for such a mechanism requires prior architectural agreement and a precise justification of what it
can establish.

## TST-05 — Test Infrastructure

Test infrastructure must remain proportionate to the production behavior being exercised.

Shell-based preparation and coordination are not prohibited.

Portability work must not automatically replace functioning shell-based scenarios with compiled Rust programs or generic
simulation frameworks.

New shared test modules, executable simulators, dynamically compiled helpers or additional preparation frameworks must
not be introduced without a justified and approved responsibility.

The objective is understandable tests that exercise real behavior, not a second application embedded in the test suite.

## TST-06 — Concurrency

A concurrency scenario must establish that the intended concurrent operation actually occurred during the relevant
production operation.

Starting two processes does not, by itself, establish the required interaction.

A test claiming to exercise transaction interruption must establish that the transaction reached a relevant state before
interruption.

Assertions must distinguish acceptable outcomes from scenarios in which the intended event never occurred.

Tests must not rely on arbitrary timing alone when that timing cannot establish the required condition.

The coordination mechanism must not change the production guarantee being tested.

## TST-07 — Repository Integrity

Tests covering repository protection must inspect actual repository state where applicable:

- Working-directory content.
- Git index content and status.
- Committed content.
- Untracked and ignored data.
- File existence and permissions.
- Applicable transaction state.

An output message alone must not establish preservation of repository data.

Content divergence and index divergence must be covered as distinct conditions.

## TST-08 — Recovery

Recovery validation must cover relevant interruption boundaries, including preparation, persistence, publication,
versioning and cleanup.

Scenarios must account for initial, expected, absent and divergent destination states.

Corrupted or incomplete persisted data must not be transformed into a valid correction merely to enable recovery.

Repeated recovery must be exercised where necessary to establish idempotence.

Tests must establish Standardizer's handling of real state transitions rather than inventing unsupported dependency
behavior.

## TST-09 — Rust Fixtures

Rust project fixtures must represent valid native structures when the scenario requires a valid Cargo project.

An intentionally invalid fixture must be relevant to the behavior under examination.

Tests of historical version compatibility must not accidentally require the corresponding historical toolchain to be
installed.

Tests requiring real formatter execution must use a deliberately available toolchain unless unavailable-tool handling is
the subject of the test.

No toolchain installation should be introduced implicitly to compensate for an unrelated fixture design.

## TST-10 — Portability

A multiplatform functional scenario should remain testable across the supported platforms.

Restrictions must correspond to intrinsic platform capabilities rather than an avoidable implementation detail of the
test.

Passing on one platform must not be reported as validated execution on another platform.

## TST-11 — Acceptance

Test changes must preserve or deliberately improve the connection between a scenario and its applicable contract.

Assertions must not be weakened merely to obtain a successful run.

The current test count and historical successful runs are not substitutes for an audit of scenario validity.

A defect in a test and a defect in production must be distinguished before corrective work is undertaken.
