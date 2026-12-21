# Projets Rust

[Documentation](../../documentation/fr/TOC.md) · [English](README.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## Rôle dans le projet

Découvrir la topologie Rust native, résoudre les conventions effectives et préparer les corrections de configuration
native.

La planification Rust doit préserver la sémantique native Cargo et ne possède ni la publication transactionnelle ni
l'indexation Git.

## Organisation du répertoire

- [`cargo/`](cargo/) — Structures natives Cargo.

## Fichiers

Les fichiers existants suivants situent les responsabilités principales. Il ne s'agit pas d'un audit.

- [`rust_inventory.rs`](rust_inventory.rs) — Inventaire des projets.
- [`rust_resolution.rs`](rust_resolution.rs) — Résolution des conventions effectives.
- [`rust_compatibility.rs`](rust_compatibility.rs) — Règles de compatibilité.
- [`manifest_planner.rs`](manifest_planner.rs) — Planification des manifests.
- [`inherited_values.rs`](inherited_values.rs) — Valeurs héritées.
- [`rust_context.rs`](rust_context.rs) — Contexte d'exécution Rust.

## Documentation

- [Contrat des projets Rust](../../documentation/fr/contracts/rust_projects.md)
- [Architecture des projets Rust](../../documentation/fr/architecture/rust_projects.md)
- [Décisions ouvertes](../../documentation/fr/open_decisions.md)
