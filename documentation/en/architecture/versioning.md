# Versioning Architecture

[Documentation](TOC.md) · [Français](../../fr/architecture/versioning.md)

## Responsibility

The versioning layer integrates repository state and eligible versioning operations into the common correction pipeline.

See [Versioning contract](../contracts/versioning.md) .

## Versioning Boundary

Correction planning determines applicable content authority.

The versioning layer determines how the resulting correction can participate in repository versioning under that
authority.

The transaction engine must not interpret native Git index structures or language-specific convention rules.

The retained `TransactionHost` boundary supports the integration of versioning requirements with transaction execution.

## Git Integration

`GitRepository` represents native Git repository operations and repository state interpretation.

`GitTransactionHost` represents Git-specific participation in the transaction lifecycle.

The retained staging request and instruction responsibilities communicate an applicable versioning operation without
making the transaction engine a second Git implementation.

Git remains responsible for performing its own index operations.

## Staging Eligibility

Versioning decisions distinguish administered and non-administered files using authority established during conformance
resolution.

The versioning layer must not reconstruct Rust convention precedence to determine administration.

Eligible administered files use whole-file staging.

Ordinary corrections retain historical protection of unstaged, partially staged, ignored and untracked content.

The former separate native or never-stage native correction paths are not part of the retained authority model.

## Revalidation

Before native versioning execution, the adapter must evaluate relevant repository state against the requested operation.

Temporary Git index locks use the established retry mechanism.

Every repeated attempt must reconsider applicability.

The adapter must never remove Git-owned locks.

## Local Operational Data

`StandardizerDirectory` owns the local data protection policy.

Git integration resolves the actual repository exclusion location using Git's native repository information.

The common rules protect local data before untracking begins.

Untracking uses native index operations, including `git rm --cached` , without deleting local working-directory data.

Repeated attempts must obtain the currently tracked entries rather than assuming that the original collection remains
valid.

## Automatic Deletion Staging

The automatic deletion pass implements the effective configured policy.

It remains distinguishable from individual file publication and correction staging.

Its outstanding responsibility is recoverable independently through the transaction completion control information.

## Limits

Versioning execution must not claim atomic isolation from unrelated Git processes.

Any stronger synchronization mechanism would require an explicit architectural decision rather than implicit direct
index manipulation.

## Source Location

The following directories locate the corresponding production responsibilities. Their presence does not establish
implementation compliance with the target architecture.

- [`src/versioning_system`](../../../src/versioning_system)
