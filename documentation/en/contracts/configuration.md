# Configuration Contract

[Documentation](TOC.md) · [Français](../../fr/contracts/configuration.md)

## CFG-01 — Configuration Ownership

Standardizer separates shared team conventions from local developer preferences.

| File                      | Ownership | Purpose                                    |
| ------------------------- | --------- | ------------------------------------------ |
| `.standardizer/team.json` | Team      | Shared conventions and applicable policies |
| `.standardizer/dev.json`  | Developer | Local versioning preferences               |

Both files are optional.

An empty configuration object is valid.

Developer configuration accepts `versioning` only. Rust conventions belong to the team configuration.

Unsupported properties, invalid values and ambiguous configuration declarations must be reported rather than silently
ignored.

## CFG-02 — Authority

Properties are resolved independently.

Where multiple permitted configuration sources declare the same property, team authority takes precedence over developer
authority.

Native or default behavior applies in the absence of an applicable administered convention.

Within an authority, the most specific applicable scope takes precedence:

1. Project.
2. Workspace.
3. Language.

A more specific declaration of one property must not eliminate unrelated properties inherited from an applicable broader
scope.

## CFG-03 — Provenance

Effective property resolution must retain the origin of each value.

The product must distinguish declared values, derived values and native values where relevant.

Conformance reports must identify the applicable convention and its origin when explaining a deviation.

The graphical interface and correction planners must use the same effective resolution.

## CFG-04 — Administered Files

Property authority and file-level correction authority are distinct.

A file is administered when at least one team convention directly governs its content.

Only the applicable administered properties are subject to correction. Unrelated properties and content must be
preserved.

Using a convention as an external tool input does not make every file processed by that tool administered.

For example, selecting a Rust edition for Rustfmt does not grant authority over every Rust source file.

An already conforming file remains administered when a team convention directly governs its content.

All native configuration corrections under the retained configuration model are administered corrections.

The resulting versioning rules are defined in [Versioning](versioning.md) .

## CFG-05 — Local Operational Data

Only `.standardizer/team.json` is intended to be versioned.

Developer configuration, prepared corrections, transactions, locks and other local operational data must remain local.

The common Git exclusion rules are:

```gitignore
!/.standardizer/
/.standardizer/*
!/.standardizer/team.json
```

No separate rule for `dev.json` is required.

The same policy must be used for local Git exclusions and the versioned root `.gitignore` .

The transaction engine must not generate its own Git exclusion rules.

## CFG-06 — Protection Before Correction

Both `fix` and `resume` must establish local data protection before recovery and before reading project configuration.

Invalid project configuration must not prevent this protection.

Failure to install local exclusions must prevent the associated untracking operation.

Removing incorrectly tracked local data from versioning must preserve the corresponding working-directory content.

The root `.gitignore` is administered when Standardizer applies the mandatory protection rules.

`check` must not perform these mutations.

## CFG-07 — Invalid Configuration

An invalid configuration must prevent project corrections based on that configuration.

It must not be used to construct a partial interpretation of unsupported conventions.

The preliminary protection of local operational data remains applicable to correction commands.

## Scope

Remote organization configuration is not part of the current product scope.

The authority model must not require language-specific reimplementation of configuration source precedence.

See [Configuration architecture](../architecture/configuration.md) .
