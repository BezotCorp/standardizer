# Architecture cible

[Documentation](../TOC.md) · [English](../../en/architecture/README.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## Rôle dans le projet

L'architecture définit comment les responsabilités du produit doivent être organisées pour satisfaire les contrats
fonctionnels.

## Périmètre

Elle couvre la résolution de configuration, la découverte des projets, l'orchestration de conformité, la planification
native, l'intégration des outils, la persistance transactionnelle, la publication, la reprise, le versionnement et la
présentation graphique.

## Relation avec la production

L'[architecture du système](overview.md) établit le pipeline de correction et les frontières de dépendance. Les
documents spécialisés décrivent les responsabilités des domaines correspondants et indiquent l'emplacement de leur code
source.

Les noms des composants identifient des responsabilités établies. Ils n'autorisent pas automatiquement de nouvelles
abstractions et n'établissent pas que l'implémentation actuelle est conforme.

## Documentation

- [Table des matières](TOC.md) — Référentiel architectural.
- [Contrats fonctionnels](../contracts/README.md) — Garanties requises du produit.
- [Décisions ouvertes](../open_decisions.md) — Questions architecturales et fonctionnelles non résolues.
