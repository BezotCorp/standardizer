# Conformance

[Documentation](../../../documentation/en/TOC.md) · [Français](README.fr.md)

## Role in the Project

Coordinate assessment, correction projection and recovery around the shared transaction mechanism.

Conformance owns preparation and reconsideration of invalidated projections. Transaction publication and native Git
execution remain separate responsibilities.

## Files

The following existing files locate the principal responsibilities. This is not a compliance assessment.

- [`conformance.rs`](conformance.rs) — Conformance coordination.
- [`conformance_pipeline.rs`](conformance_pipeline.rs) — Correction pipeline.
- [`projection.rs`](projection.rs) — Correction composition.
- [`native_conformance.rs`](native_conformance.rs) — Native conformance planning.
- [`recovery.rs`](recovery.rs) — Recovery preparation.

## Documentation

- [Command contract](../../../documentation/en/contracts/commands.md)
- [Conformance contract](../../../documentation/en/contracts/conformance.md)
- [Conformance architecture](../../../documentation/en/architecture/conformance.md)
- [Recovery architecture](../../../documentation/en/architecture/recovery.md)
