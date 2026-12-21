# Conformance Contract

[Documentation](TOC.md) · [Français](../../fr/contracts/conformance.md)

## CNF-01 — Product Responsibility

Standardizer assesses and applies technical development conventions.

Its responsibilities are to:

- Identify applicable conventions.
- Determine eligible projects and files.
- Identify deviations.
- Obtain and prepare corrections.
- Publish corrections safely.
- Apply the applicable versioning policies.
- Recover interrupted operations.

It must not take over responsibilities belonging to external formatters, language ecosystems or versioning systems.

## CNF-02 — Assessment

Assessment must account for the effective configuration of the project.

Declared conventions, native configuration, project topology and tool availability must be interpreted consistently.

A deviation must be distinguished from an operational failure.

An unavailable tool required by an applicable convention must not be reported as successful conformance.

## CNF-03 — Native Corrections

Native configuration corrections are derived from applicable team conventions.

They must preserve unrelated configuration and its meaning.

The product must not invent unrelated package metadata, dependencies or project decisions to make a correction possible.

Creation, deletion and modification of files must be represented explicitly.

## CNF-04 — Formatter Responsibility

An external formatter is responsible for its own transformation of the content entrusted to it.

Standardizer is responsible for supplying:

- The eligible input content.
- The applicable execution context.
- The appropriate tool and arguments.

Standardizer must interpret the execution result and obtain the resulting content through the supported tool interface.

It must not implement an independent formatting algorithm intended to verify or replace the formatter's work.

A successful formatter execution producing modified content establishes the correction to prepare. Successful execution
producing identical content requires no content publication.

A formatter failure must remain distinguishable from either result.

## CNF-05 — Preparation without Publication

Correction preparation must not modify the original destination files.

Formatter projections are obtained without writing into those files.

Native corrections and formatter transformations applicable to the same destination must be composed into a single final
projected correction.

They must not produce competing transaction entries for the same path.

The exact mechanism for supplying not-yet-published native configuration to external tools is an
[open decision](../open_decisions.md#od-03--projected-formatter-context) .

## CNF-06 — Publication Integrity

Expected content is established during projection.

The transaction engine must verify that the published result corresponds to that prepared content.

It must not replace the expected result with whatever content happens to exist after publication.

A mismatch requires state reconsideration, not acceptance of an unexpected result.

## CNF-07 — No Redundant Formatting Validation

When publication produces exactly the content obtained from a successful formatter execution, Standardizer must not
invoke the formatter again solely to question that result.

Integrity verification and formatter semantics are different responsibilities.

Integrity verification establishes whether the expected content was published and remains applicable.

If the actual content diverges, Standardizer must evaluate its new state and obtain a fresh projection when required.

That is a new conformance operation on changed input, not a second validation of unchanged formatter output.

This does not prevent independent assessment by the ordinary `check` command.

## CNF-08 — Recovery and Completion

A complete projection must not be repeated solely because publication, synchronization or cleanup was interrupted.

Lost preparation, incomplete projection or detected divergence may require a fresh projection.

The retained repository-wide reprojection behavior must not be replaced with an incomplete local correction without
establishing that the applicable conventions remain satisfied.

Correction must finish all applicable publication and versioning responsibilities before reporting successful
completion.

See [Conformance architecture](../architecture/conformance.md) .
