# Versioning Contract

[Documentation](TOC.md) · [Français](../../fr/contracts/versioning.md)

## VER-01 — Ownership

Git remains responsible for creating, locking, interpreting and updating its index.

Standardizer must use native Git operations through its versioning boundary.

It must not directly manipulate the Git index or implement a second index-locking mechanism.

Standardizer-specific correction locks protect cooperating correction processes. They do not replace Git's
synchronization.

Conformance operations must not move HEAD or create commits.

## VER-02 — Repository State

Versioning decisions must account for the distinction between:

- Committed content.
- Staged content.
- Working-directory content.
- Untracked content.
- Ignored content.
- Deleted or conflicting files.

A file's current content must not be confused with the content selected for a future commit.

## VER-03 — Non-Administered Files

The historical protections for ordinary repository files remain applicable.

Ordinary formatter corrections apply to eligible versioned files without unstaged modifications.

Standardizer must preserve existing unstaged and partially staged personal modifications.

Untracked non-administered files must not be selected for ordinary automatic formatting or staging.

Ignored files must not be treated as ordinary correction targets.

A previous staging decision does not authorize inclusion of subsequently modified personal content.

These protections must also apply when recovering an interrupted correction.

## VER-04 — Administered Files

When a team convention directly administers a file, applicable properties may be corrected while unrelated content is
preserved.

An eligible administered file is staged as a whole.

This includes personal modifications already present in that file.

Selective property-level staging is not part of the retained model.

An administered file remains subject to this policy when it is already conforming.

Untracked administered files may be staged when eligible and not ignored.

Using conventions as tool context does not grant administered status to the files processed by the tool.

## VER-05 — Local Standardizer Files

Only `.standardizer/team.json` is intended to remain tracked.

The required protection sequence is:

1. Resolve the repository's actual local Git exclusion location.
2. Install the common local exclusion rules.
3. Remove incorrectly tracked local Standardizer entries from the index.

Untracking must preserve the corresponding local file content.

If installing exclusions fails, untracking must not proceed.

This protection is performed before recovery and configuration loading by `fix` and `resume` .

It must not create correction transaction markers.

The versioned root `.gitignore` receives the same protection rules through the ordinary administered correction
mechanism.

## VER-06 — Automatic Deletions

Automatic deletion staging is controlled by `versioning.automatic_deletions` .

| Policy                     | Behavior                                                           |
| -------------------------- | ------------------------------------------------------------------ |
| `never`                    | Do not stage deletions automatically                               |
| `only_deletions_remaining` | Stage eligible deletions when no unrelated unstaged changes remain |
| `always`                   | Stage eligible deletions despite unrelated unstaged changes        |

The historical default is `only_deletions_remaining` .

Relevant untracked content counts as an unrelated change when assessing whether only deletions remain.

These policies govern deletion staging, not authorization to delete existing working-directory content.

Deletion eligibility and repository state must be revalidated.

Conflicts and previously staged changes remain protected.

## VER-07 — Versioning After Publication

Publication and versioning are distinct responsibilities.

A successful filesystem correction does not itself establish that the correction is eligible for staging.

Before executing an applicable versioning operation, Standardizer must reconsider the recorded versioning requirements
against the actual repository state.

Content divergence and index divergence require separate interpretation.

Already completed versioning operations must not be repeated unnecessarily during recovery.

## VER-08 — Git Locking

Standardizer retains the established temporary Git index-lock retry policy:

- Maximum waiting period of ten seconds.
- Retry interval of fifty milliseconds.
- Revalidation before each attempt.
- No removal of Git-owned locks.

This policy applies to temporary Git index locking.

It does not establish the general retry policy for correction, reprojection or recovery.

## VER-09 — Concurrency Limitation

A repository state observation followed by a native Git command is not an atomic compare-and-swap operation.

Standardizer must not claim complete isolation from concurrent external Git operations.

The retained architecture protects repository data through applicable eligibility rules, state verification, native Git
operations and recovery.

It must not introduce grouped index manipulation to obtain a stronger guarantee that has not been approved.

## VER-10 — Repository Boundaries

Repository discovery and versioning operations must remain associated with the correct working copy and its actual Git
metadata.

Submodules, nested repositories and linked worktrees must not be treated as ordinary paths belonging to an unrelated
repository.

See [Versioning architecture](../architecture/versioning.md) .
