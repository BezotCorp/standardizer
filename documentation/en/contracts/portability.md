# Portability Contract

[Documentation](TOC.md) · [Français](../../fr/contracts/portability.md)

## PRT-01 — Target Platforms

Linux, Windows and macOS are target platforms for Standardizer.

A functional guarantee must not be removed from a platform merely because its current implementation is inconvenient or
incomplete.

Platform-specific implementations may be necessary to satisfy the same functional responsibility.

## PRT-02 — Native Filesystem Operations

Publication must use native filesystem mechanisms that satisfy the required integrity guarantees.

Direct incremental writes into original destination files are not an acceptable fallback.

Mandatory hard links are not part of the retained architecture.

The current centralized temporary publication model requires that the prepared file and its destination support the
selected native publication operation.

Cross-filesystem rename failures must be reported explicitly and must preserve recoverable transaction data.

Cross-filesystem publication support has not been established.

## PRT-03 — Durability

Process interruption, operating-system interruption and sudden loss of power are different failure conditions.

Successful compilation or ordinary test execution does not establish durability under all of these conditions.

File and directory synchronization guarantees must be established for the supported platform and filesystem
combinations.

An unavailable durability mechanism must not be described as equivalent to one that has been implemented and verified.

## PRT-04 — Filesystem Semantics

The implementation must account for relevant differences in:

- Path representation.
- Native renaming and replacement behavior.
- Symbolic links.
- Permissions.
- File accessibility.
- Directory synchronization.
- Filesystem capabilities.

Platform-specific behavior must be distinguished from product policy.

FAT and exFAT behavior remains a subject of validation rather than an established guarantee.

## PRT-05 — Platform-Specific Scenarios

A test or guarantee may have an intrinsic platform restriction when the underlying operating-system or filesystem
operation does not exist on another platform.

Such restrictions must be justified by the operation being tested.

The use of a shell script is not, by itself, sufficient evidence that the functional scenario is restricted to Unix.

See [Testing](testing.md) .

## PRT-06 — Validation

Portability claims must describe actual validation scope.

An implementation tested on Linux must not be presented as verified on Windows or macOS without corresponding evidence.

The remaining durability questions are recorded in
[OD-05](../open_decisions.md#od-05--platform-and-filesystem-durability) .
