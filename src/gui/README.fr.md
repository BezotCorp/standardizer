# Interface graphique

[Documentation](../../documentation/fr/TOC.md) · [English](README.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## Rôle dans le projet

Présenter le contexte du dépôt, les conventions effectives, l'édition de configuration et les opérations contextuelles
sur les outils.

L'interface doit consommer les responsabilités applicatives communes plutôt que dupliquer la logique métier.

## Fichiers

Les fichiers existants suivants situent les responsabilités principales. Il ne s'agit pas d'un audit.

- [`standardizer_gui.rs`](standardizer_gui.rs) — Point d'entrée graphique.
- [`configuration_editor.rs`](configuration_editor.rs) — Édition de configuration.
- [`conventions_view.rs`](conventions_view.rs) — Présentation des conventions.
- [`tools_panel.rs`](tools_panel.rs) — Gestion contextuelle des outils.

## Documentation

- [Architecture graphique](../../documentation/fr/architecture/graphical_interface.md)
- [Contrat de configuration](../../documentation/fr/contracts/configuration.md)
- [Contrat des outils](../../documentation/fr/contracts/tools.md)
