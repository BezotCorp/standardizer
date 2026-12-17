# Standardizer

Standardizer checks or fixes the conformance of files in a Git repository by dispatching them to `rustfmt` or Biome.

## Installation

```sh
cargo install standardizer --locked
```

Standardizer requires Git and the formatting tools needed by the files being processed. Rust files use `rustfmt`; JavaScript, TypeScript, JSON, JSONC, CSS, GraphQL, Markdown and YAML files use Biome.

Formatting tools can be installed and managed directly through Standardizer using its command-line or graphical tool manager.

Rustfmt installation management requires Rustup.

## Usage

```sh
standardizer check
standardizer fix
```

`check` reports non-conforming files without modifying files or the Git index.

`fix` applies supported corrections, stages the resulting changes and handles file deletions according to the repository configuration.

Both commands process tracked files whose working tree content matches the Git index.

### File protection

Standardizer preserves:

- Untracked files.
- Tracked files with unstaged modifications.
- Partially staged files.
- Files whose content, type, executable mode or index entry changes unexpectedly during processing, when those changes can be detected.

Files without unstaged modifications remain eligible for processing, including files that have not been explicitly staged.

Standardizer verifies file and index consistency before formatting and before staging corrections. These checks reduce the risk of including unrelated changes but do not provide atomic protection against concurrent modifications.

Concurrent `fix` operations in the same Git worktree are serialized using a
native file lock stored in the worktree's Git metadata directory. A waiting
instance analyzes the current repository state after acquiring the lock.

Independent Git worktrees can be processed concurrently.

Temporary Git index lock conflicts during staging are retried for up to ten
seconds, with file and index revalidation before each attempt. Standardizer
never removes Git's index lock.

This synchronization does not provide atomic protection against external
applications modifying files, or against formatter processes that survive
the interruption of Standardizer.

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

### Developer configuration protection

The developer configuration is intended to remain local to each developer and must not be committed.

When running `fix`, Standardizer:

- Adds `/.standardizer/dev.json` to the repository's local Git exclusions in `.git/info/exclude`.
- Preserves existing exclusion rules.
- Removes the developer configuration from the Git index if it is tracked, without deleting the local file.

Standardizer does not modify `.gitignore` or rewrite Git history.

The team configuration can be tracked and shared normally.

Running `check` does not modify configuration files, Git exclusions or the Git index.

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
- Developer configuration protection.
- Tracked, untracked and partially staged files.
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

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE).
