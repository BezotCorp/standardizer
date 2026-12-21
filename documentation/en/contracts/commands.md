# Command Contract

[Documentation](TOC.md) · [Français](../../fr/contracts/commands.md)

## Purpose

Standardizer provides distinct operations for assessing repository conformance, correcting deviations and recovering
interrupted corrections.

All correction operations must share the same underlying execution and recovery guarantees.

## CMD-01 — Check

`standardizer check` assesses the repository without correcting it.

It must not:

- Modify repository files.
- Modify the Git index.
- Install local exclusion rules.
- Create correction transactions.
- Recover interrupted transactions.
- Install external tools or offer their installation.

The command reports detected deviations, invalid configuration and tool availability problems relevant to the
assessment.

Assessment must not be confused with successful correction.

## CMD-02 — Fix

`standardizer fix` assesses and corrects the repository according to the applicable conventions and versioning policies.

Its responsibilities include:

1. Protecting local Standardizer data.
2. Recovering an existing interrupted correction when necessary.
3. Resolving the applicable configuration.
4. Discovering eligible files and projects.
5. Preparing and publishing required corrections.
6. Applying eligible versioning operations.
7. Completing the associated cleanup.

An existing interrupted transaction must not require the user to invoke a separate recovery command before Standardizer
can continue an ongoing `fix` .

Recoverable divergence discovered during correction must be handled by the correction operation itself.

The product must attempt to accomplish its requested operation rather than systematically transferring recoverable
situations back to the developer.

## CMD-03 — Resume

`standardizer resume` is the explicit recovery entry point following an interrupted execution.

The intended developer procedure is to invoke it before making further repository modifications.

If modifications have already occurred, recovery must inspect actual repository state and reconsider corrections that
are no longer applicable.

Recovery must never assume that the repository remained unchanged while Standardizer was not running.

`resume` and `fix` must use the same recovery mechanism.

The exact behavior of `resume` when there is no interrupted operation must remain consistent with its recovery purpose.
It must not become an undocumented replacement for an ordinary `fix` .

## CMD-04 — Completion

Transaction completion and completion of the requested operation are different concepts.

Completing file publication does not establish that all required versioning operations or recovery obligations have been
completed.

A successful command result must accurately describe the completed operation.

An unrecoverable error must be reported without destroying information necessary to understand or recover the repository
state.

## CMD-05 — Concurrency

Developers must be discouraged from modifying the repository while correction is running.

Standardizer is not a collaborative editor.

This usage constraint does not remove its obligation to protect existing repository data or respond correctly to
detected divergence.

The correction mechanism must serialize cooperating Standardizer processes without assuming control over unrelated Git
processes.

See [Transactions](transactions.md) and [Versioning](versioning.md) .

## CMD-06 — External Tools

Only `fix` may offer installation of a missing tool as part of conformance execution.

Toolchain selection must never implicitly download a toolchain.

Explicit tool-management operations remain distinct from conformance operations.

See [Tools](tools.md) .
