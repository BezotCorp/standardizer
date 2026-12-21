# Rust Project Contract

[Documentation](TOC.md) · [Français](../../fr/contracts/rust_projects.md)

## RST-01 — Scope

Rust conventions cover:

- Selected Rust release or toolchain channel.
- Minimum supported Rust version.
- Rust edition.
- Cargo resolver compatibility.
- Workspace membership.
- Project-specific exceptions.
- Standalone project declarations.

Dependency administration, Cargo lockfile management and Rust source migrations are outside the current scope.

## RST-02 — Convention Schema

The team Rust configuration uses:

| Property      | Meaning                                    |
| ------------- | ------------------------------------------ |
| `version`     | Selected Rust release or toolchain channel |
| `min_version` | Explicit minimum Rust version              |
| `edition`     | Explicit Rust edition                      |

The former `toolchain` , `rust_version` and independently configured `resolver` properties are not the retained team
convention schema.

Each convention is resolved according to its applicable scope.

When an exact release supplies sufficient information and no explicit minimum is declared, the minimum version is
derived from that release.

The Cargo resolver is derived from the effective edition rather than administered as an independent team preference.

## RST-03 — Edition Support

Rust 2024 is the officially supported edition and the intended fallback.

Other editions remain available through an explicit edition declaration.

Standardizer must not interpret a minimum Rust version as unrestricted authority to migrate a project's edition.

The exact conditions under which the fallback applies, including its relationship with existing native declarations and
compatibility constraints, require a recorded decision.

See [OD-01](../open_decisions.md#od-01--edition-fallback-and-native-authority) .

## RST-04 — Native Configuration

Cargo manifests and native Rust tool configuration remain the effective configuration consumed by the Rust ecosystem.

Standardizer must materialize applicable conventions through the appropriate native files.

Native configuration remains relevant and must not be ignored merely because Standardizer supports a centralized
convention.

Missing native files may be created when the available configuration provides sufficient information.

Unrelated manifest content, comments and project metadata must be preserved.

## RST-05 — Native Inheritance

Shared package properties must use native Cargo inheritance where applicable.

Workspace package declarations and inherited member properties must be preferred over duplicating equivalent shared
values when the supported minimum release permits inheritance.

Project-specific exceptions must remain possible without duplicating unrelated workspace configuration.

Inheritance must not be generated when it is incompatible with the effective minimum Rust release.

## RST-06 — Workspace Discovery

Repository topology must support:

- Independent Cargo packages.
- Multiple workspaces.
- Nested workspaces.
- Repositories without a root Cargo manifest.
- Explicit workspace declarations and associations.
- Native workspace exclusions.
- Membership arising from path dependencies.
- Standalone Rust sources and applicable standalone project conventions.

Discovery must respect repository boundaries and applicable exclusions.

Workspace membership must reflect effective Cargo relationships rather than physical directory nesting alone.

## RST-07 — Workspace Materialization

Membership correction must preserve the consistency of native Cargo configuration, including affected member lists and
default members.

Detaching a project from its workspace requires consideration of configuration previously inherited from that workspace.

Inherited package properties, dependencies and lints must be materialized where their semantics can be preserved.

Relative paths must preserve their meaning when their reference directory changes.

A transformation must not silently discard effective configuration when its preservation cannot be established.

Workspace-level profiles, patches and replacements remain subject to
[OD-06](../open_decisions.md#od-06--workspace-level-semantics-during-detachment) .

## RST-08 — Effective Compatibility

Edition, minimum Rust version, toolchain and resolver compatibility must be evaluated against the effective projected
configuration.

Compatibility assessment must distinguish:

- Missing native declarations.
- Invalid administered values.
- Native values preventing an administered correction.
- Unrelated native values that do not affect the correction.

A convention must not result in a native configuration incompatible with its effective minimum Rust release.

## RST-09 — Toolchains

Toolchain selection must account for the applicable Rust conventions and native project context.

An explicitly selected unavailable toolchain must be reported as unavailable.

Standardizer must not silently substitute another toolchain or download the unavailable toolchain during selection.

See [Tools](tools.md) .
