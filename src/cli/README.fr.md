# Interface en ligne de commande

[Documentation](../../documentation/fr/TOC.md) · [English](README.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## Rôle dans le projet

Interpréter les opérations en ligne de commande et exposer l'application à travers cette interface.

La répartition des commandes doit utiliser les responsabilités communes de conformité, de reprise et de gestion des
outils.

## Fichiers

Les fichiers existants suivants situent les responsabilités principales. Il ne s'agit pas d'un audit.

- [`command.rs`](command.rs) — Représentation des commandes.
- [`help.rs`](help.rs) — Aide en ligne de commande.
- [`tools_command.rs`](tools_command.rs) — Opérations explicites sur les outils.

## Documentation

- [Contrat des commandes](../../documentation/fr/contracts/commands.md)
- [Architecture de conformité](../../documentation/fr/architecture/conformance.md)
- [Contrat des outils](../../documentation/fr/contracts/tools.md)
