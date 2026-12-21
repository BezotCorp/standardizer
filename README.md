# Standardizer

Standardizer checks or fixes the conformance of files in a Git repository by dispatching them to `rustfmt` or Biome, and keeps native Rust configuration files aligned with the conventions a team declares.

## Installation

```sh
cargo install standardizer --locked
```

Standardizer requires Git and the formatting tools needed by the files being processed. Rust files use `rustfmt`; JavaScript, TypeScript, JSON, JSONC, CSS, GraphQL, Markdown and YAML files use Biome.

Formatting tools can be installed and managed directly through Standardizer using its command-line or graphical tool manager.

Rustfmt installation management requires Rustup. Rustup 1.28.1 or later is needed to guarantee that running Standardizer never downloads a toolchain.

## Usage

```sh
standardizer check
standardizer fix
standardizer resume
```

`check` reports non-conforming files without modifying files or the Git index, including missing native configuration files.

`fix` applies supported corrections, stages the eligible ones and handles file deletions according to the repository configuration. A successful `fix` may leave unstaged changes in the working tree.

**Do not modify the repository while `fix` or `resume` is running.** Standardizer reminds you when either command starts.

`resume` completes an interrupted correction. It prepares the repository exactly as `fix` does (protection of `.standardizer`, then recovery), under the same lock, and completes persisted corrections without a new repository-wide projection when possible. A lost, incomplete or divergent projection is recomputed because native corrections and formatter results may depend on other files. Without an interrupted correction it succeeds and changes nothing else. `fix` performs the same preparation, then corrects the whole repository.

### Administered files

A file is **administered** when at least one property declared in `.standardizer/team.json` directly governs its content: for Rust, the `Cargo.toml`, toolchain and Rustfmt files concerned by a [declared convention](#rust). Using a team property to run a tool on a file does not make it administered: formatting a `.rs` file with the team edition leaves it an ordinary file.

`fix` corrects the administered properties of such a file, keeps everything else, and **stages the whole file**, including personal modifications, partial staging and files that were not tracked yet. This also applies to an administered file that already conforms. Ignored files are corrected but never added.

### File protection

Every other file is protected. Standardizer does not stage:

- Untracked files.
- Tracked files with unstaged modifications.
- Partially staged files.
- Files whose content, type, executable mode or index entry changes unexpectedly during processing, when those changes can be detected.

Formatters only process tracked files matching the Git index. Every native correction applies a team convention, so the files it touches are administered. If a formatter reports an error, no formatted source is staged, and a native correction the formatter could not process is not published.

Files are staged one by one with Git's own commands. Standardizer never writes the index or creates Git locks itself. A temporary Git index lock is retried for up to ten seconds, with file and index revalidation before each attempt; Standardizer never removes it. An administered file is not staged if its index entry changed during the operation.

### Corrections and interruptions

Standardizer uses a common transaction engine to publish native corrections
and formatted source files. The engine is independent of the language,
formatter and versioning system.

#### Preparation and storage

`fix` first computes the projected changes in memory without modifying
their original files. Formatter results are obtained through standard input
after a read-only pass on the real files so that formatter exclusions apply.

The projected changes are then persisted progressively. Each binary patch
is computed and written separately, allowing the corresponding initial
and projected contents to be released from memory.

Transaction storage is located at the root of the working tree:

```text
.standardizer/
├── prepared/
│   ├── 000000/
│   │   ├── path
│   │   ├── before.sha256
│   │   ├── after.sha256
│   │   ├── patch
│   │   ├── versioning
│   │   └── content
│   └── ...
└── transactions/
    ├── entry_count
    ├── reprojection_required
    ├── deletions_required
    └── <phase marker>
```

Both are excluded from Git by the rules of `.standardizer`, installed before
either is created; the transaction engine itself writes no Git rule.

The two directories have distinct responsibilities:

- `prepared/` holds individual correction data: the relative destination
  path, initial and expected SHA-256 digests, binary patch and versioning
  information.
- `transactions/` holds global transaction progress, the entry count and
  pending reprojection information.

The `content` file exists only when a correction requires a complete file
to be prepared for publication. It is not a permanent backup.

Binary patches represent one or more ranges of byte replacements,
independently of text encoding and line endings. A missing file is
represented explicitly by its absent digest.

Standardizer does not maintain a complete backup of the repository or a
separate versioning history. A patch can nevertheless be as large as the
file it modifies.

The initial projection holds the planned changes in memory. Progressive
persistence reduces memory retention, but does not impose a fixed memory
limit. Persisted patches are loaded individually during publication.

#### Transaction progress

Transaction phases are recorded by empty global marker files:

| Marker                   | Meaning                                                       |
| ------------------------ | ------------------------------------------------------------- |
| `preparing_in_memory`    | Computing projected corrections.                              |
| `prepared_in_memory`     | Projection ready for persistence.                             |
| `persisting_transaction` | Writing individual correction data.                           |
| `transaction_persisted`  | Correction data persisted and loaded successfully.            |
| `applying_changes`       | Publishing corrections.                                       |
| `changes_applied`        | Publication phase completed.                                  |
| `updating_versioning`    | Recording eligible corrections through the versioning system. |
| `versioning_updated`     | Versioning phase completed.                                   |
| `transaction_completed`  | Transaction completed; its data may be removed.               |

Each new marker is created and synchronized before earlier markers are
removed. If several markers remain after an interruption, the most advanced
one determines the recorded phase.

The persisted entry count, paths, digests and patch structure are checked
before publication. The result of applying each patch is checked against
its expected digest before the corresponding file is published.

The two pending-work markers are independent of transaction phases:

- `reprojection_required`: preparation was lost, incomplete or divergent;
  a fresh projection is needed. Older runs used this marker for all pending
  work; they are recovered conservatively by making a fresh projection.
- `deletions_required`: the automatic Git deletion pass has not finished.
  A completed transaction can resume this pass without running formatters.
  The current deletion policy and Git eligibility are checked again.

#### File publication

Standardizer compares the current file with its initial and expected
SHA-256 digests.

When publication is necessary, the binary patch reconstructs the expected
content. Its digest is verified before it is written to the dedicated
`content` file under `.standardizer/prepared/`.

The complete prepared file is synchronized, with the original permissions
applied when available. The destination and its initial content are checked
again immediately before publication.

Standardizer uses the native filesystem rename operation to publish the
prepared file. Where supported, both affected directories are synchronized.
The published content is checked against its expected digest.

File deletions are performed separately after revalidating the destination.

The prepared directory and the destination must currently belong to the
same filesystem. Publication across different filesystems is not supported.
If the operating system reports a cross-filesystem rename error,
Standardizer reports the limitation and retains the transaction data.

There is no fallback to direct, potentially partial writes into the
original file, and no requirement for hard links.

Publication is atomic per file where the filesystem provides that guarantee.
The transaction is not atomic across multiple files.

#### Recovery

**After an interruption, run `standardizer resume` before working on the
repository again.**

`fix` and `resume` share the same recovery mechanism. `fix` recovers an
interrupted transaction before computing a fresh correction. `check`
does not perform recovery.

Before anything else, `fix` and `resume` bring the index in line with the
policy of `.standardizer` (see [Protection of `.standardizer`](#protection-of-standardizer)).
This runs before recovery and before the configuration is read: neither an
invalid configuration nor damaged transaction data prevents it.

If several phase markers coexist, the most advanced one governs.

Before `transaction_persisted`, no planned file correction has been
published. Incomplete preparation data is discarded and the correction
is computed again.

Once the transaction has been persisted, recovery uses its recorded phase
and the actual state of the destination files.

| Current content | Recovery during publication                              |
| --------------- | -------------------------------------------------------- |
| Initial         | Reconstruct and publish the expected content.            |
| Expected        | Accept the existing result without rewriting it.         |
| Anything else   | Leave the file unchanged and request a fresh projection. |

An interrupted preparation of a `content` file can be rebuilt from the
persisted patch. A matching expected digest establishes that the expected
content exists, not which process produced it.

If publication has already completed, recovery verifies the published
files before continuing versioning. Versioning operations revalidate their
eligibility when repeated.

A detected divergence requests a fresh projection rather than applying
an obsolete patch. Standardizer retries corrections when concurrent changes
are detected, with a limit of three projection attempts per correction run.

A failed publication retains the transaction data. Resolve the reported
problem before running `standardizer resume` again.

Transactions using the previous nested storage layout are not migrated
automatically. Complete their recovery with the Standardizer version
that created them.

#### Cleanup

The transaction engine determines when persisted data is no longer needed.
A secondary cleanup thread removes the individual files and directories
designated by the engine; it does not decide when a correction is valid.

After successful versioning, the engine records `transaction_completed`
before removing the prepared entries. The final phase marker is removed
after cleanup, with directory synchronization where supported.

Incomplete preparation data can also be discarded before any planned
file correction has been published.

The cleanup thread finishes before another transaction can start.

Pending-work markers may remain after transaction data has been removed.
The deletion marker is cleared after the Git deletion pass finishes; the
reprojection marker is cleared after the overall correction succeeds.

If an unrecoverable transaction must be abandoned manually, stop all
Standardizer operations before removing both `.standardizer/prepared/`
and `.standardizer/transactions/`. This is not a rollback: already
published files and Git index changes are not reverted. Inspect the
repository before running `fix` again.

#### Concurrency and durability

Concurrent `fix` and `resume` operations in the same Git worktree are
serialized using a native file lock stored in the worktree's Git metadata
directory. A waiting instance analyzes the current repository state after
acquiring the lock.

Independent Git worktrees can be processed concurrently.

This synchronization does not provide atomic protection against external
applications modifying files, or against formatter processes that survive
the interruption of Standardizer.

A modification occurring between the final verification and publication
may be overwritten. Changes to parent directories during this interval
may also compromise destination validation.

Do not modify the repository during correction or recovery.

Directory synchronization is performed on Unix platforms. It is not
currently implemented on non-Unix platforms, including Windows.

Native rename behavior and durability depend on the operating system
and filesystem. Synchronizing data does not protect against every
hardware failure.

### Automatic deletion staging

By default, `fix` automatically stages unstaged deletions when they are the only remaining unstaged changes in the repository. This behavior can be configured through `versioning.automatic_deletions`.

With the default policy, if any unstaged modification or non-ignored untracked file remains, Standardizer does not automatically stage any deletion.

This policy also applies to deletions occurring during execution.

| Remaining unstaged changes    | Default deletion staging |
| ----------------------------- | ------------------------ |
| Deletions only                | Enabled                  |
| Deletions and modifications   | Disabled                 |
| Deletions and untracked files | Disabled                 |
| No deletions                  | Nothing to stage         |

Previously staged deletions are preserved.

Automatically staged deletions are reported individually.

### Tool management

Standardizer provides both a command-line and a graphical interface for managing formatting tools.

```sh
standardizer tools
standardizer tools ui
standardizer tools status
```

Every tool operation acts in a **context**: the repository, the project directory and the Rust toolchain the conventions select there. `check`, `fix`, `tools status`, `tools install|reinstall|uninstall` and the graphical interface resolve tools through this single mechanism, so the Rustfmt displayed is the one that runs and the one an operation installs or removes. The command line uses the context of the current directory; the graphical interface uses the displayed scope.

`check` never installs a tool and never offers to. When a compatible tool is missing, only `fix` offers to install it, interactively.

The graphical interface displays, for the selected tool:

- Required and active versions.
- Active executable source and path.
- Managed installation status and path.
- Installation, reinstallation and uninstallation actions.
- Manual status refresh.

Available operations depend on the installation state of the selected tool.

#### Biome

```sh
standardizer tools install biome
standardizer tools reinstall biome
standardizer tools uninstall biome
```

Standardizer can resolve Biome from:

1. The project's local installation.
2. The Standardizer-managed installation.
3. The system PATH.

The selected installation must satisfy the minimum version requirements defined by Standardizer's embedded tool configuration.

Standardizer manages its own Biome installation independently of external installations.

Reinstallation and uninstallation only affect the Standardizer-managed copy. Project and system installations are not removed or replaced.

#### Rustfmt

```sh
standardizer tools install rustfmt
standardizer tools reinstall rustfmt
standardizer tools uninstall rustfmt
```

Rustfmt is managed through Rustup and belongs to the toolchain of the context: the one the conventions select, or else the one Rustup selects natively in the directory.

When a toolchain is selected, its Rustfmt is resolved explicitly with `rustup which --toolchain`, so a standalone `rustc` or `rustfmt` found first in `PATH` cannot stand in for it. Rustup proxies run with `RUSTUP_AUTO_INSTALL=0`: a toolchain is never downloaded.

Standardizer does not distribute its own copy of Rustfmt or impose a specific Rustfmt version.

Unlike Biome, Rustfmt is a shared toolchain component. Reinstalling or uninstalling it can affect other projects and applications using that toolchain.

Rustfmt reinstallation removes the existing component before installing it again. If installation fails, Rustfmt may remain unavailable.

#### Operation confirmation

Reinstallation and uninstallation require explicit confirmation.

The graphical interface displays operation-specific warnings:

- Orange warnings for reinstallation.
- Red warnings for uninstallation.

Warnings distinguish between Standardizer-managed Biome installations and shared Rustup components. The command line and the graphical interface show the same warnings.

For non-interactive command-line usage, confirmation can be provided explicitly:

```sh
standardizer tools reinstall biome --yes
standardizer tools uninstall biome --yes

standardizer tools reinstall rustfmt --yes
standardizer tools uninstall rustfmt --yes
```

The `--yes` option bypasses interactive confirmation but does not suppress operation warnings.

### Graphical interface

`standardizer tools` opens the graphical interface. It:

- Opens a repository from any of its directories, using the root Git reports.
- Lists the scopes the Cargo discovery finds: the repository, each workspace, each package.
- Shows the effective Rust conventions of the selected scope, declared and deduced, with their origin, computed by the same resolution as `fix`.
- Edits `team.json` and `dev.json` at their prescribed paths, as fields for the common optional properties and as JSON for the rest; an empty field leaves the property absent. Content is validated by the same parser as `fix`, and saved through a complete temporary file renamed in place, only if the file did not change since it was loaded and no correction is running.
- Manages the tools of the selected scope, as described above.

#### Help and version

`standardizer --help` (or `<command> --help`) prints usage, and `standardizer --version` prints the installed version.

## Configuration

Standardizer supports two optional JSON configuration files located at the root of the Git repository, with distinct schemas:

| File                      | Purpose                                      | Accepted properties  |
| ------------------------- | -------------------------------------------- | -------------------- |
| `.standardizer/team.json` | Team conventions, versioned and shared       | `versioning`, `rust` |
| `.standardizer/dev.json`  | Personal preferences, local, never versioned | `versioning`         |

Conventions that shape the repository (Rust releases, editions, workspaces, members, standalone projects) belong to the team alone: declaring `rust` in `dev.json` is an error. A property both files accept is taken from the team configuration first, then from the developer configuration, then from its default.

Neither configuration file is required. All configuration properties are optional. An empty configuration object is valid. Properties that are not declared use their native configuration or default behavior, as applicable.

Invalid JSON, duplicate properties, unknown properties and unsupported values cause the operation to fail before applying corrections.

### Versioning

Versioning conventions are optional and are grouped under the `versioning` property.

```json
{
  "versioning": {
    "automatic_deletions": "only_deletions_remaining"
  }
}
```

The `automatic_deletions` property supports the following values:

| Value                      | Behavior                                                                                                   |
| -------------------------- | ---------------------------------------------------------------------------------------------------------- |
| `never`                    | Never automatically stage deletions.                                                                       |
| `only_deletions_remaining` | Stage deletions only when no other unstaged changes or non-ignored untracked files remain.                 |
| `always`                   | Stage eligible deletions even when unrelated unstaged modifications or non-ignored untracked files remain. |

The default is `only_deletions_remaining`.

All policies preserve previously staged deletions and retain the existing repository safety checks.

The `always` policy does not stage unrelated modifications or untracked files. A successful correction may therefore leave the working tree dirty.

The `never` policy does not prevent developers from staging deletions manually.

Properties are resolved independently across configuration sources. An empty `versioning` object does not override properties defined by a lower-priority source.

The former root-level `deletion` property is no longer supported.

### Protection of `.standardizer`

`.standardizer/team.json` is the only file of that directory that may be versioned. Everything else it holds, including developer configuration and transaction data, is local.

A single definition of the rules feeds both destinations:

```gitignore
!/.standardizer/
/.standardizer/*
!/.standardizer/team.json
```

- `fix` and `resume` first append them to the local exclusions (`git rev-parse --git-path info/exclude`), before any Standardizer storage is created, then remove from the index, with `git rm --cached`, every tracked path of `.standardizer` except `team.json`. Local files stay on disk. This happens before recovery and before reading the configuration, does not depend on the content of the files, and waits for a temporary Git index lock like any other index update.
- When the repository uses `.standardizer`, the same rules are added to the root `.gitignore` through the common projection and publication mechanism, so that every clone is protected. The file is staged as a whole, like an administered file.

Existing rules, Standardizer's or foreign, are preserved and the rules are not duplicated. The first rule cancels a former exclusion of the whole directory, which would otherwise keep `team.json` from being shared. Standardizer creates no other exclusion file.

Untracking only changes the index. Before recovery the Git adapter refuses to replay storage still present both on disk and in HEAD. Move imported storage aside before retrying. Unmarked prepared entries are preserved and reported.

Standardizer does not rewrite Git history. `check` modifies nothing: no file, no index, no exclusion, no transaction storage, no tool installation.

### Rust

All Rust conventions are optional and belong to `team.json`. When a property is not declared, the native configuration of the project is left as it is.

```json
{
  "rust": {
    "version": "1.85.0",
    "workspaces": {
      ".": {
        "members": ["products/*", "libraries/*"]
      },
      "legacy": {
        "version": "1.80",
        "members": ["applications/*"]
      }
    },
    "projects": {
      "libraries/old-parser": {
        "edition": "2021"
      },
      "libraries/compat": {
        "min_version": "1.70"
      }
    },
    "standalone": ["experiments/parser"]
  }
}
```

| Property      | Accepted values                                                                   | Meaning                                                                                              |
| ------------- | --------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| `version`     | A release (`"1.85"`, `"1.85.0"`) or a channel (`"stable"`, `"beta"`, `"nightly"`) | The toolchain (`channel` of `rust-toolchain.toml`) and, for a release, the minimum supported release |
| `min_version` | A release (`"1.80"`, `"1.80.0"`)                                                  | Exception: the minimum supported release (`rust-version`)                                            |
| `edition`     | `"2015"`, `"2018"`, `"2021"`, `"2024"`                                            | Exception: the edition                                                                               |

These properties can be declared for the language (`rust`), for a workspace (`rust.workspaces.<directory>`) and for a project (`rust.projects.<directory>`), each resolved on its own from the most specific level. Workspaces also accept `members`. Directories are relative to the repository root, `.` being the root itself; members are relative to their workspace and may be globs. Reports state the level each value comes from, and whether it is deduced.

The former `toolchain`, `rust_version` and `resolver` properties are not accepted. Dependencies and other languages are not supported: declaring `dependencies` or `typescript` is an error.

#### Deductions

All compatibility rules live in one place and are applied the same way when planning, checking and displaying:

- A release `version` is also the minimum supported release, written as `rust-version`, unless `min_version` says otherwise. A channel moves: no `rust-version` is deduced from it, but `min_version` may still be declared. A minimum is never invented.
- The edition, unless declared, is the newest one the minimum supports (2015: 1.0, 2018: 1.31, 2021: 1.56, 2024: 1.85). Without a minimum, no edition is deduced.
- The resolver follows the edition (`"1"` up to 2018, `"2"` for 2021, `"3"` for 2024) and is written to a workspace root, virtual or not, or an independent package, only when the resolver Cargo would use differs. Rust 1.80 therefore never receives resolver 3.
- Workspace inheritance (`key.workspace = true`) is used only when the minimum is 1.64 or newer, or unknown. With an older minimum, values are written literally, and a manifest that inherits anything else from its workspace is reported, since that Cargo could not read it.
- `min_version` must not exceed a release `version`, and a declared edition must be supported by the minimum and by the toolchain.

Changing an edition does not migrate code: a deduced edition is applied like a declared one.

#### Projects and workspaces

A Git repository is not assumed to be a Cargo workspace. Standardizer reads every `Cargo.toml` that is tracked, or untracked but not ignored: single packages, several or nested workspaces, and independent packages. Submodules, nested repositories, symbolic links, ignored directories, and untracked content of `target` and `node_modules` are not traversed, unless a directory is explicitly declared.

Native `members`, `exclude`, `package.workspace`, property inheritance and membership through path dependencies are respected, as Cargo applies them: `members` may contain globs, `exclude` entries are path prefixes.

- Declared `members` replace the native list. A missing workspace manifest is created when its members are declared.
- A `standalone` project is made independent: its literal `members` entry is removed, it is added to `exclude` when a glob or a path dependency would still include it, its `package.workspace` is removed, and it receives an empty `[workspace]` table when it lies under a workspace without being excluded. What it inherited from the workspace (package properties, dependencies, lints) is written into its manifest, relative paths being adjusted. This is refused when the workspace does not provide an inherited value, or when a relative path cannot be expressed.
- A shared `edition` or `rust-version` is written to `[workspace.package]` and members use `key.workspace = true` when their minimum allows it, including members that already declare the same value. Exceptions are written in the member.
- `default-members` entries that no longer name a member after declared members change or a project becomes standalone are removed. An empty result or a pattern including non-members stops publication.
- Paths are handled as native paths: on Unix a backslash is part of a name, names that are not UTF-8 are discovered, and only path text written into a manifest must be UTF-8. Member globs are matched against the directories on disk, not only against Git's inventory.

Contradictory declarations, declared projects or members without a Cargo package, member globs matching a directory without a `Cargo.toml`, unreadable manifests, and incompatible versions are reported before anything is modified: an edition or a resolver requiring a newer release than the `rust-version`, or a selected toolchain older than any of them. These checks use the values the package will have, whether administered, native, inherited or implicit. A value that cannot be interpreted while an administered one depends on it is an error.

#### Toolchains and formatting

Existing toolchain files keep their components, targets and profile. A missing `rust-toolchain.toml` is created at the directory where the convention is declared, or at the project when it differs from that directory.

The `edition` of an existing `rustfmt.toml` or `.rustfmt.toml` is corrected; the property is not added to files without it.

Rustfmt runs from the package directory with the selected toolchain, resolved explicitly, and with the governed edition or else the package's own. A source file outside any package also receives the administered edition; without one, Rustfmt uses its own configuration.

An administered toolchain is never downloaded. If it, or its Rustfmt, is not installed, the files that need it are not formatted and the command fails. A missing Rustfmt without an administered toolchain is only reported.

#### Limits

- Changing an edition or `rust-version` in a manifest does not migrate the source code and does not prove that it compiles. Use `cargo fix --edition` and your tests.
- `Cargo.lock` files are not updated after workspace changes.
- A project made standalone no longer receives the `[profile]`, `[patch]` and `[replace]` tables of its former workspace.
- Per-target `edition` keys and Rustfmt `style_edition` are not administered.
- A toolchain that is not installed is checked from its name only: a full release (`1.85.0`) is trusted, a partial release or a channel only bounds what can be verified.
- Members outside the repository are not administered.

## Data

Standardizer embeds binary data defining file routing and tool configuration.

These data files are generated from version-controlled RON sources using [`standardizer-generate-data`](https://github.com/BezotCorp/standardizer-generate-data).

The published crate contains the generated binary data and does not require the data generator.

## Getting started

After cloning the repository, initialize the development environment:

```sh
./scripts/local/bootstrap.sh
```

The bootstrap script checks development prerequisites, installs Standardizer if necessary and activates the Git hooks.

The script can be run again safely.

The pre-commit hook runs Standardizer to check and fix conformance.

The CI runs the complete test suite across all supported platforms. Local pushes do not run tests automatically. To run tests locally, install version 1.1.0 of [`standardizer-prepare-test-repository`](https://github.com/BezotCorp/standardizer-prepare-test-repository/releases/tag/1.1.0) before running the test script. The test script never installs or updates dependencies.

## Building

Build Standardizer using Cargo:

```sh
cargo build --locked
```

The development build script automatically generates the binary data files when required. Bash is required for development builds.

## Testing

Run the test suite:

```sh
./scripts/tests/test-integration.sh
```

Run Clippy:

```sh
cargo clippy --locked --all-targets -- -D warnings
```

CI validates production builds on Linux and Windows.

The integration test suite covers:

- Configuration resolution and validation.
- Cargo workspaces, Rust editions, toolchains and administered corrections.
- Protection of the local files of `.standardizer`.
- Tracked, untracked and partially staged files.
- Interrupted transactions and their recovery.
- Git index and working tree preservation.
- Automatic deletion staging.
- Concurrent file and Git index modifications.
- Concurrent Standardizer executions.
- Git operations occurring during processing.
- Git hooks.
- Formatter availability and failures.
- Repository integrity.

Integration tests use independent temporary Git repositories prepared by [`standardizer-prepare-test-repository`](https://github.com/BezotCorp/standardizer-prepare-test-repository).

Each integration test operates on its own prepared repository and can modify its state to reproduce the required scenario.

Tests do not initialize Git repositories themselves. Repository preparation is delegated to the dedicated preparation tool.

## Package integrity

Cargo may report the published package as dirty because binary data files are generated from version-controlled RON sources and the development-only `build.rs` is removed before packaging.

These intentional changes are part of production preparation. No product source code is modified.

Continuous integration builds, tests and verifies the package in this prepared production state, rather than relying on validation of the development environment alone.

Integrity checks ensure that only the expected changes and generated artifacts are present during package verification and publication.

## Configuration consistency

Standardizer rejects duplicate JSON properties in both team and developer
configuration files, including properties inside nested objects.

Rust conventions have a single authority, the team configuration: a value
is resolved from the most specific level that declares it, then deduced
values follow from it.

Compatibility checks consider the effective Rust compiler, resolved
explicitly for a selected toolchain and natively otherwise. Installed
compiler versions take precedence over numeric toolchain names. An
unavailable compiler is not automatically downloaded.

## Transaction integrity

Persisted transaction entries are validated before publication begins,
including their versioning instructions. Invalid Git object identifiers
and malformed staging instructions prevent publication.

When publication fails, successfully published files remain eligible
for staging, subject to validation and versioning safeguards.
The transaction remains incomplete and recoverable until publication
has finished. Recovery recognizes already published files without
publishing them again unnecessarily.

Transaction cleanup first inspects all prepared entries. Only canonically
numbered entry directories and recognized regular transaction files are
eligible for removal. Unexpected files, directories and symbolic links
interrupt cleanup before any entry is removed.

Transaction destinations cannot target transaction storage, whatever the
case of its names; the Git host also refuses Git internals and local
Standardizer data. Rustfmt reads its original configuration with the projected
edition supplied on the command line. Projection stays in memory.

When formatting projection fails, ordinary source corrections are not
published. Native corrections a formatter could not process are also
withheld. This prevents a failed projection from turning its own
corrections into apparent developer modifications on the next invocation.

These checks do not make transactions atomic across multiple files.
Concurrent modifications can still require a fresh projection.

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE).
