# Conformité

[Documentation](../../../documentation/fr/TOC.md) · [English](README.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## Rôle dans le projet

Coordonner l'évaluation, la projection des corrections et la reprise autour du mécanisme transactionnel commun.

La conformité possède la préparation et la réévaluation des projections invalidées. La publication transactionnelle et
l'exécution native Git restent des responsabilités distinctes.

## Fichiers

Les fichiers existants suivants situent les responsabilités principales. Il ne s'agit pas d'un audit.

- [`conformance.rs`](conformance.rs) — Coordination de conformité.
- [`conformance_pipeline.rs`](conformance_pipeline.rs) — Pipeline de correction.
- [`projection.rs`](projection.rs) — Composition des corrections.
- [`native_conformance.rs`](native_conformance.rs) — Planification native de conformité.
- [`recovery.rs`](recovery.rs) — Préparation de la reprise.

## Documentation

- [Contrat des commandes](../../../documentation/fr/contracts/commands.md)
- [Contrat de conformité](../../../documentation/fr/contracts/conformance.md)
- [Architecture de conformité](../../../documentation/fr/architecture/conformance.md)
- [Architecture de reprise](../../../documentation/fr/architecture/recovery.md)
