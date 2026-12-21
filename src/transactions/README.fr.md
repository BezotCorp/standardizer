# Transactions

[Documentation](../../documentation/fr/TOC.md) · [English](README.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## Rôle dans le projet

Persister les corrections préparées, publier leur contenu attendu, coordonner la progression récupérable et autoriser le
nettoyage.

Le moteur doit rester indépendant des conventions de langage et de la sémantique des formateurs. Les opérations de
versionnement natives restent derrière la frontière de l'hôte transactionnel.

## Fichiers

Les fichiers existants suivants situent les responsabilités principales. Il ne s'agit pas d'un audit.

- [`transaction.rs`](transaction.rs) — Cycle de vie transactionnel.
- [`transaction_store.rs`](transaction_store.rs) — Stockage transactionnel persistant.
- [`transaction_entry.rs`](transaction_entry.rs) — Métadonnées des corrections.
- [`transaction_phase.rs`](transaction_phase.rs) — Progression globale.
- [`binary_patch.rs`](binary_patch.rs) — Reconstruction du contenu.
- [`file_publisher.rs`](file_publisher.rs) — Responsabilité de publication.
- [`temporary_file.rs`](temporary_file.rs) — Fichier temporaire de publication.
- [`transaction_host.rs`](transaction_host.rs) — Frontière des responsabilités externes.
- [`cleanup_worker.rs`](cleanup_worker.rs) — Nettoyage autorisé.

## Documentation

- [Contrat des transactions](../../documentation/fr/contracts/transactions.md)
- [Architecture transactionnelle](../../documentation/fr/architecture/transactions.md)
- [Architecture du stockage](../../documentation/fr/architecture/storage.md)
- [Architecture de reprise](../../documentation/fr/architecture/recovery.md)
- [Contrat de portabilité](../../documentation/fr/contracts/portability.md)
