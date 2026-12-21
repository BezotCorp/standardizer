# Code source de Standardizer

[Documentation](../documentation/fr/TOC.md) · [English](README.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## Rôle dans le projet

Ce répertoire contient l'implémentation de production de Standardizer. Les contrats fonctionnels et l'architecture cible
définissent le référentiel permettant d'évaluer cette implémentation.

## Organisation du répertoire

- [`cli/`](cli/README.fr.md) — Opérations en ligne de commande.
- [`configuration/`](configuration/README.fr.md) — Configuration et résolution des autorités.
- [`goals/conformance_goal/`](goals/conformance_goal/README.fr.md) — Orchestration de la conformité et de la reprise.
- [`gui/`](gui/README.fr.md) — Présentation graphique.
- [`project_files/`](project_files/) — Représentation des fichiers du dépôt.
- [`rust_projects/`](rust_projects/README.fr.md) — Découverte des projets Rust et planification native.
- [`tools/`](tools/README.fr.md) — Intégration des outils externes.
- [`transactions/`](transactions/README.fr.md) — Persistance, publication et nettoyage transactionnels.
- [`versioning_system/`](versioning_system/README.fr.md) — Intégration du versionnement.

## Fichiers

- [`main.rs`](main.rs) — Point d'entrée du programme.
- [`durable_filesystem.rs`](durable_filesystem.rs) — Opérations de durabilité du système de fichiers.
- [`native_correction.rs`](native_correction.rs) — Représentation des corrections natives.
- [`routing.rs`](routing.rs) — Routage des fichiers.
- [`running_operation.rs`](running_operation.rs) — Coordination des opérations.

Ces emplacements identifient les domaines de production existants. Ils n'établissent pas que leurs implémentations
satisfont le référentiel approuvé.

## Documentation

- [Contrats fonctionnels](../documentation/fr/contracts/TOC.md)
- [Architecture cible](../documentation/fr/architecture/TOC.md)
- [Décisions ouvertes](../documentation/fr/open_decisions.md)
