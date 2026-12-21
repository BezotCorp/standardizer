# Versionnement

[Documentation](../../documentation/fr/TOC.md) · [English](README.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## Rôle dans le projet

Interpréter l'état du versionnement du dépôt et exécuter les opérations natives éligibles.

Git reste responsable de son index et de ses verrous. Ce domaine doit préserver les protections du dépôt et ne doit pas
résoudre indépendamment les conventions de langage.

## Organisation du répertoire

- [`git/`](git/) — Intégration Git native.

## Fichiers

Les fichiers existants suivants situent les responsabilités principales. Il ne s'agit pas d'un audit.

- [`versioning.rs`](versioning.rs) — Frontière de versionnement.
- [`versioning_status.rs`](versioning_status.rs) — État du versionnement.
- [`git/git_repository.rs`](git/git_repository.rs) — Opérations sur le dépôt Git.
- [`git/git_transaction_host.rs`](git/git_transaction_host.rs) — Intégration transactionnelle Git.
- [`git/staging_request.rs`](git/staging_request.rs) — Demande d'indexation.
- [`git/staging_instruction.rs`](git/staging_instruction.rs) — Instruction d'indexation.

## Documentation

- [Contrat de versionnement](../../documentation/fr/contracts/versioning.md)
- [Architecture de versionnement](../../documentation/fr/architecture/versioning.md)
- [Contrat de configuration](../../documentation/fr/contracts/configuration.md)
