# Outils externes

[Documentation](../../documentation/fr/TOC.md) · [English](README.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## Rôle dans le projet

Résoudre, exécuter et gérer les outils externes dans le contexte applicable au projet.

Les outils externes conservent la responsabilité de leurs propres transformations. Ce domaine ne possède ni la reprise
transactionnelle ni le versionnement.

## Organisation du répertoire

- [`tool_biome/`](tool_biome/) — Intégration Biome.
- [`tool_rustfmt/`](tool_rustfmt/) — Intégration Rustfmt.

## Fichiers

Les fichiers existants suivants situent les responsabilités principales. Il ne s'agit pas d'un audit.

- [`tool_manager.rs`](tool_manager.rs) — Gestion contextuelle des outils.
- [`tool_context.rs`](tool_context.rs) — Contexte des outils.
- [`executable_search.rs`](executable_search.rs) — Découverte des exécutables.
- [`formatter_process.rs`](formatter_process.rs) — Exécution des formateurs.
- [`tool_projection.rs`](tool_projection.rs) — Résultat projeté des outils.

## Documentation

- [Contrat des outils externes](../../documentation/fr/contracts/tools.md)
- [Architecture des outils](../../documentation/fr/architecture/tools.md)
- [Contrat de conformité](../../documentation/fr/contracts/conformance.md)
