# Conformance Architecture

[Documentation](TOC.md) · [Français](../../fr/architecture/conformance.md)

## Responsibility

The conformance layer coordinates the assessment and correction of repository files.

Its contract is defined in [Conformance](../contracts/conformance.md) .

## Common Orchestration

`ConformancePipeline` is the common correction orchestration responsibility for `fix` and `resume` .

`Recovery::prepare` represents their common recovery preparation.

Recovery determines whether existing persisted work can be completed and whether a fresh projection is necessary.

The command dispatcher must not duplicate recovery or correction logic.

## Assessment

Assessment resolves configuration, discovers eligible files and interprets their native conformance.

The assessment path must remain usable without publishing corrections or installing tools.

The `check` operation uses these responsibilities without entering the mutating correction lifecycle.

## Native Planning

Specialized planners determine corrections based on effective conventions and native project semantics.

They produce proposed content or file operations.

They do not publish their own corrections or stage files.

## External Tool Projection

A tool projection represents the result of applying one external tool to one eligible input in its applicable context.

The established `ToolProjection` responsibility remains distinct from a persisted transaction correction.

The integration obtains projected output without modifying the original destination.

It must interpret tool execution success and failure independently of filesystem publication.

## Composition

`Conformance::project` and `Projection` represent the common composition responsibility.

All applicable corrections for a destination contribute to its final projected state.

```text
Initial destination
        |
Applicable native transformation
        |
Applicable tool transformation
        |
Final expected destination
        |
Single planned correction
```

This diagram illustrates composition when both transformation categories apply. It does not prescribe an additional
generic ordering protocol for every possible future tool.

An applicable formatter transformation must not disappear merely because a native correction already exists for the same
destination.

The projected configuration context problem remains open.

## Planned Corrections

`PlannedChange` represents a single final correction submitted to the transaction engine.

It contains the information necessary to establish initial and expected content and the applicable versioning
requirements.

The transaction engine must not repeat specialized native planning.

## Publication Boundary

Following successful projection, the transaction engine owns correction persistence and publication.

The conformance layer remains responsible for requesting a fresh projection when recovery establishes that the previous
projection is incomplete or no longer applicable.

A successful publication matching expected content does not need another formatter invocation solely for semantic
validation.

## Efficiency

Configuration, topology and tool resolution should not be repeated without a state change or execution requirement
justifying repetition.

This is an architectural objective, not permission to reuse observations whose validity can no longer be established.

## Source Location

The following directories locate the corresponding production responsibilities. Their presence does not establish
implementation compliance with the target architecture.

- [`src/goals/conformance_goal`](../../../src/goals/conformance_goal)
