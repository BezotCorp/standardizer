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

`resume` completes an interrupted correction and computes a fresh projection when recovery requires it. If no recovery or reprojection is pending, it does not start a new correction.

### Administered files

A file is **administered** when at least one property declared in `.standardizer/team.json` directly governs its content: for Rust, the `Cargo.toml`, toolchain and Rustfmt files concerned by a [declared convention](#rust). Using a team property to run a tool on a file does not make it administered: formatting a `.rs` file with the team edition leaves it an ordinary file.

`fix` corrects the administered properties of such a file, keeps everything else, and **stages the whole file**, including personal modifications, partial staging and files that were not tracked yet. This also applies to an administered file that already conforms. Ignored files are corrected but never added.

### File protection

Every other file, including native files corrected by the developer configuration only, is protected. Standardizer does not stage:

- Untracked files.
- Tracked files with unstaged modifications.
- Partially staged files.
- Files whose content, type, executable mode or index entry changes unexpectedly during processing, when those changes can be detected.

Formatters only process tracked files matching the Git index. A native file corrected by the developer configuration is written whatever its state, and staged only if it matched the index beforehand; otherwise it is reported as `left unstaged`. If a formatter reports an error, no formatted source is staged.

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
    ├── .gitignore
    ├── entry_count
    ├── reprojection_required
    └── <phase marker>
```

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

The `reprojection_required` marker is independent of the transaction phase.
It records that the overall correction still requires completion, including
fresh projection when necessary and automatic deletion staging.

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

Before `transaction_persisted`, no planned file correction has been
published. Incomplete preparation data is discarded and the correction
is computed again. Local exclusion rules and Git index maintenance may
already have occurred.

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

A pending reprojection marker may remain after the transaction data has
been removed. It is cleared after the overall correction succeeds.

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

The graphical tool manager displays:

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

Rustfmt is managed through Rustup and belongs to the active Rust toolchain.

Standardizer does not distribute its own copy of Rustfmt or impose a specific Rustfmt version.

The tool manager detects the installed version dynamically, including after an external Rust toolchain update.

Unlike Biome, Rustfmt is a shared toolchain component. Reinstalling or uninstalling it can affect other projects and applications using the active Rust toolchain.

Rustfmt reinstallation removes the existing component before installing it again. If installation fails, Rustfmt may remain unavailable.

#### Operation confirmation

Reinstallation and uninstallation require explicit confirmation.

The graphical interface displays operation-specific warnings:

- Orange warnings for reinstallation.
- Red warnings for uninstallation.

Warnings distinguish between Standardizer-managed Biome installations and shared Rustup components.

For non-interactive command-line usage, confirmation can be provided explicitly:

```sh
standardizer tools reinstall biome --yes
standardizer tools uninstall biome --yes

standardizer tools reinstall rustfmt --yes
standardizer tools uninstall rustfmt --yes
```

The `--yes` option bypasses interactive confirmation but does not suppress operation warnings.

#### Help and version

`standardizer --help` (or `<command> --help`) prints usage, and `standardizer --version` prints the installed version.

## Configuration

Standardizer supports two optional JSON configuration files located at the root of the Git repository:

| File                      | Purpose                          |
| ------------------------- | -------------------------------- |
| `.standardizer/team.json` | Shared repository configuration  |
| `.standardizer/dev.json`  | Personal developer configuration |

Configuration properties are resolved individually in the following order:

1. Team configuration.
2. Developer configuration.
3. Default values.

Neither configuration file is required. All configuration properties are optional.

An empty configuration object is valid. Properties that are not declared use their native configuration or default behavior, as applicable.

Invalid JSON, unknown properties and unsupported values cause the operation to fail before applying corrections.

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

`.standardizer/team.json` is the only file of that directory meant to be shared. Everything else, including the developer configuration and transaction data, stays local and must not be committed.

When a `fix` can proceed, Standardizer:

- Adds these rules to the repository's local exclusions in `.git/info/exclude`, along with `/.standardizer/dev.json`:

  ```gitignore
  !/.standardizer/
  /.standardizer/*
  !/.standardizer/team.json
  ```

- Removes from the Git index every tracked file of `.standardizer` except `team.json`, without deleting the local files.
- Adds the same rules to the root `.gitignore`, when the repository uses `.standardizer`, so that every clone is protected. The file is created if needed and **staged as a whole**, including personal modifications, so that the protection is committed.

Existing lines are preserved and the rules are not duplicated. The first rule cancels a former exclusion of the whole directory, which would otherwise keep `team.json` from being shared.

Tracked transaction data is the exception. If either `.standardizer/prepared/` or `.standardizer/transactions/` contains tracked data, neither directory is trusted for recovery. Both storage locations are discarded after validation, and their tracked entries are removed from the Git index. Standardizer requests a fresh projection instead of applying transaction data originating from another working copy.

Standardizer does not rewrite Git history. Running `check` does not modify configuration files, `.gitignore`, Git exclusions or the Git index.

### Rust

All Rust conventions are optional. When a property is not declared, the native configuration of the project is left as it is.

```json
{
  "rust": {
    "edition": "2024",
    "toolchain": "stable",
    "rust_version": "1.85",
    "workspaces": {
      ".": {
        "members": ["products/*", "libraries/*"],
        "resolver": "3"
      },
      "legacy": {
        "edition": "2021",
        "members": ["applications/*"]
      }
    },
    "projects": {
      "libraries/old-parser": {
        "edition": "2021"
      }
    },
    "standalone": ["experiments/parser"]
  }
}
```

| Property       | Accepted values                          | Native configuration                                   |
| -------------- | ---------------------------------------- | ------------------------------------------------------ |
| `edition`      | `"2015"`, `"2018"`, `"2021"`, `"2024"`   | `edition` in Cargo manifests and Rustfmt configuration |
| `toolchain`    | A Rustup toolchain name                  | `channel` in `rust-toolchain.toml` or `rust-toolchain` |
| `rust_version` | `"major.minor"` or `"major.minor.patch"` | `rust-version` in Cargo manifests                      |
| `resolver`     | `"1"`, `"2"`, `"3"`                      | `resolver` of a workspace or independent package       |

These four properties can be declared for the language (`rust`), for a workspace (`rust.workspaces.<directory>`) and for a project (`rust.projects.<directory>`). `resolver` cannot be declared for a member project. Workspaces also accept `members`. Directories are relative to the repository root, `.` being the root itself; members are relative to their workspace and may be globs.

Dependencies and other languages are not supported: declaring `dependencies` or `typescript` is an error.

#### Priority

Each property is resolved on its own. Authority comes first, then specificity:

1. Team configuration: project, then workspace, then language.
2. Developer configuration: project, then workspace, then language.
3. Native configuration.

A team edition declared for the language therefore overrides a developer edition declared for one project. The team declares its own exceptions at project or workspace level. Reports state which configuration and level each value comes from.

`members` and `standalone` follow the same authority order, each list being taken whole from the first configuration that declares it.

#### Projects and workspaces

A Git repository is not assumed to be a Cargo workspace. Standardizer reads every `Cargo.toml` that is tracked, or untracked but not ignored: single packages, several or nested workspaces, and independent packages. Submodules, nested repositories, symbolic links, ignored directories, and untracked content of `target` and `node_modules` are not traversed, unless a directory is explicitly declared.

Native `members`, `exclude`, `package.workspace`, property inheritance and membership through path dependencies are respected, as Cargo applies them: `members` may contain globs, `exclude` entries are path prefixes.

- Declared `members` replace the native list. A missing workspace manifest is created when its members are declared.
- A `standalone` project is made independent: its literal `members` entry is removed, it is added to `exclude` when a glob or a path dependency would still include it, its `package.workspace` is removed, and it receives an empty `[workspace]` table when it lies under a workspace without being excluded. What it inherited from the workspace (package properties, dependencies, lints) is written into its manifest, relative paths being adjusted. This is refused when the workspace does not provide an inherited value, or when a relative path cannot be expressed.
- A shared `edition` or `rust-version` is written to `[workspace.package]` and members use `key.workspace = true`, including members that already declare the same value. Exceptions are written in the member.

Contradictory declarations, declared projects or members without a Cargo package, member globs matching a directory without a `Cargo.toml`, unreadable manifests, and incompatible versions are reported before anything is modified: an edition requiring a newer compiler than the `rust-version`, or an administered toolchain older than either. These checks use the values the package will have, whether administered, native, inherited or implicit. A value that cannot be interpreted while an administered one depends on it is an error.

#### Toolchains and formatting

Existing toolchain files keep their components, targets and profile. A missing `rust-toolchain.toml` is created at the directory where the convention is declared, or at the project when it differs from that directory.

The `edition` of an existing `rustfmt.toml` or `.rustfmt.toml` is corrected; the property is not added to files without it.

Rustfmt runs from the package directory with its toolchain, and with the administered edition or else the package's own. A source file outside any package also receives the administered edition; without one, Rustfmt uses its own configuration.

An administered toolchain is never downloaded. If it, or its Rustfmt, is not installed, the files that need it are not formatted and the command fails. A missing Rustfmt without an administered toolchain is only reported.

#### Limits

- Changing an edition or `rust-version` in a manifest does not migrate the source code and does not prove that it compiles. Use `cargo fix --edition` and your tests.
- `Cargo.lock` files are not updated after workspace changes.
- A project made standalone no longer receives the `[profile]`, `[patch]` and `[replace]` tables of its former workspace.
- Per-target `edition` keys and Rustfmt `style_edition` are not administered.
- A toolchain that is not installed cannot be checked against an edition.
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

The bootstrap script checks development prerequisites, installs Standardizer if necessary, prepares the test repository tool and activates the Git hooks.

The script can be run again safely.

The pre-commit hook runs Standardizer to check and fix conformance.

The pre-push hook runs the test suite in the native development environment.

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

A team-administered Cargo property may inherit its value from a workspace
when the shared property has sufficient configuration authority. A matching
value alone does not establish team authority over its source.

The same principle applies to inherited Rust toolchains. Standardizer
materializes the required toolchain at an appropriate scope when an existing
matching toolchain does not have sufficient authority.

Compatibility checks consider the effective Rust compiler, including native
toolchain selection when no toolchain is explicitly configured in Standardizer.
Installed compiler versions take precedence over numeric channel names.
An unavailable compiler is not automatically downloaded.

When a standalone project is already effectively excluded from a workspace,
the applicable exclusion remains subject to configuration authority.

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

Transaction destinations cannot target Git internals, transaction storage,
prepared content or the internal Rustfmt projection directory.

When formatting projection fails, ordinary source corrections are not
published. Native corrections explicitly marked as ineligible for staging
are also withheld. This prevents a failed projection from turning its own
corrections into apparent developer modifications on the next invocation.

These checks do not make transactions atomic across multiple files.
Concurrent modifications can still require a fresh projection.

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE).
