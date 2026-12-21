# Coding point — 2026-12-19

## Initial state

Branch: `feat/centralized-tool-configuration`

Previous development records:
[2026-12-17](coding-point-17-12-2026.md),
[2026-12-18](coding-point-18-12-2026.md).

This cycle consolidates responsibilities that had been implemented more than
once, replaces the Rust configuration schema, and makes tool resolution
contextual. Where this record contradicts an earlier one, this record applies.

## Superseded decisions

| Earlier decision                                                                       | Replaced by                                                                                           |
| -------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| `dev.json` accepts the same schema as `team.json`, with lower authority                | `dev.json` accepts `versioning` only; Rust conventions belong to the team                             |
| Rust properties `toolchain`, `rust_version`, `resolver`, `edition`                     | `version`, with the exceptions `min_version` and `edition`; the resolver is deduced                   |
| Authority comparisons when inheriting values or toolchain files                        | A single authority for Rust conventions; inheritance depends on the minimum release                   |
| `TrackedStorage` untracks local files during projection and discards delivered storage | `StandardizerDirectory::protect` runs first in `fix` and `resume` and preserves local data            |
| `TransactionStore` writes `transactions/.gitignore`                                    | The engine writes no Git rule; one rule set feeds `info/exclude` and the root `.gitignore`            |
| Extra local rule `/.standardizer/dev.json`                                             | Removed: the generic rules already exclude it                                                         |
| Native corrections from the developer configuration staged as `Native`, or `Never`     | Every native correction is administered; `Native`, `Never` and the `unstaged` instruction are removed |
| `resume` and `fix` dispatched separately, `Recovery::run`                              | `ConformancePipeline` dispatches both; `Recovery::prepare` is their single preparation                |
| `ToolManager`, `Rustfmt` and `RustfmtInstallation` each resolve Rustfmt                | `ToolManager::resolve` with a `ToolContext` is the single resolution                                  |
| `check` may offer to install Biome or Rustfmt                                          | Only `fix` offers installation                                                                        |
| Rustfmt projection files in `.standardizer/rustfmt-projection`                         | In-memory projection with the original Rustfmt configuration                                          |

## Responsibilities

| Responsibility                                                                      | Single implementation                                        |
| ----------------------------------------------------------------------------------- | ------------------------------------------------------------ |
| Policy of `.standardizer`: layout, rules, untracking, distrust of delivered storage | `configuration::StandardizerDirectory`                       |
| Configuration schemas per authority                                                 | `configuration::Authority`, `configuration::Settings`        |
| Property resolution (authority, then scope)                                         | `configuration::RepositoryConfiguration::resolve`            |
| Rust declarations and deductions for one directory                                  | `rust_projects::RustConvention`                              |
| Rust compatibility rules (editions, resolvers, inheritance)                         | `rust_projects::RustCompatibility`                           |
| Conventions per directory, tool context per file                                    | `rust_projects::RustResolution`                              |
| Configuration and topology without planning (GUI, tools)                            | `rust_projects::RustInventory`                               |
| Checks on effective values against releases and toolchains                          | `rust_projects::EffectiveConventions`                        |
| Explicit toolchain execution                                                        | `rust_projects::RustContext`                                 |
| Tool resolution, status and operations                                              | `tools::ToolManager` with `tools::ToolContext`               |
| `PATH` search                                                                       | `tools::ExecutableSearch`                                    |
| Preparation shared by `fix` and `resume`                                            | `goals::Recovery::prepare`                                   |
| Projection composed in memory                                                       | `goals::Conformance::project`, returning `goals::Projection` |

`Formatting` and `NativeVerdicts` were removed: their content is the
projection itself. `ToolProjection` (one tool, one file) and `PlannedChange`
(one change of a transaction) keep distinct responsibilities.

## `.standardizer`

`protect` runs before recovery and before the configuration is read:

1. Rules appended to `git rev-parse --git-path info/exclude`.
2. Every tracked path below `.standardizer` except `team.json` leaves the
   index with `git rm --cached`, in chunks, each attempt listing again what is
   still tracked, with the existing wait for a temporary index lock.

If exclusion installation fails, untracking is not attempted. Neither step
writes a transaction marker; an invalid project configuration does not
prevent the normal protection sequence.

Untracking only changes the index. Before recovery the Git adapter refuses to replay storage still present both on disk and in HEAD. Move imported storage aside before retrying. Unmarked prepared entries are preserved and reported.

## Recovery

A complete projection no longer requests a new projection merely because
publication or cleanup was interrupted. `deletions_required` keeps the
automatic Git deletion pass recoverable independently. Lost preparation,
incomplete projection and detected divergence still require a fresh
repository-wide projection. Rejected post-publication validation retains
the persisted entries for another validation attempt.

## Rust conventions

`RustConvention::resolve` resolves `version`, `min_version` and `edition`
separately from the most specific scope, then deduces:

- the minimum from a release `version` when `min_version` is absent;
- the edition, when absent, from the minimum;
- the resolver from the edition.

The deduced edition is applied like a declared one. This is a decision taken
without explicit specification: the alternative, deducing an edition only for
display, would leave the MSRV and edition incoherent.

`ManifestPlanner` writes the resolver to workspace roots and independent
packages only when the resolver Cargo would use differs, keeps literal values
below Rust 1.64, refuses manifests inheriting other entries below 1.64, and
prunes `default-members`. `EffectiveConventions` checks edition, resolver and
`rust-version` requirements against each package's effective minimum and the
toolchain that runs there.

## Tools

`RustContext::executables` resolves a selected toolchain with
`rustup which --toolchain`, and the native `PATH` candidates otherwise.
Commands run with `RUSTUP_AUTO_INSTALL=0`. Rustfmt install, reinstall and
uninstall pass `--toolchain` when one is selected.

## Graphical interface

`gui::StandardizerGui` opens a repository from any directory, lists scopes
from `RustInventory`, shows effective conventions (`ConventionsView`), edits
both configuration files (`ConfigurationEditor`, validated with
`Settings::from_value`, saved with `TemporaryFile` under `try_fix_lock` after
checking the file did not change) and manages tools (`ToolsPanel`) in the
context of the selected scope.

## Validation state

The product builds (`cargo build --locked`, `cargo check --all-targets`).
Tests and Clippy are run by the Git hooks and were not run manually during
this cycle.
