# Documentation de Standardizer

[Documentation](../TOC.md) · [English](../en/README.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## Rôle dans le projet

Standardizer est un moteur de conformité technique pour les dépôts de développement. Son objectif est d'appliquer les
conventions de développement communes, d'utiliser les outils natifs des écosystèmes et de préserver l'intégrité des
dépôts pendant la correction et la reprise.

Le référentiel définit le comportement et l'architecture souhaités indépendamment de l'implémentation actuelle.

## Organisation du répertoire

- [`contracts/`](contracts/README.md) — Ce que Standardizer doit garantir.
- [`architecture/`](architecture/README.md) — Organisation des responsabilités pour satisfaire les contrats.
- [`open_decisions.md`](open_decisions.md) — Questions nécessitant une décision explicite.
- [`implementation_reference.md`](implementation_reference.md) — Ancienne documentation descriptive du produit.

L'existence d'un contrat n'établit pas que l'implémentation actuelle le satisfait. L'existence d'une implémentation
n'établit pas que son comportement fait partie du contrat approuvé.

## Autorité du référentiel

Ce référentiel intègre les dernières décisions explicites du produit, puis celles établies le 19 décembre 2026 et les
décisions antérieures qui restent applicables.

Les [documents historiques de développement](../TOC.md) préservent l'évolution du produit, notamment les observations
d'implémentation, les approches remplacées et les questions non résolues. Ils restent inchangés.

Un choix d'implémentation mentionné dans un document historique ne constitue pas automatiquement une décision
fonctionnelle approuvée.

## Maintenance du référentiel

Une décision fonctionnelle ou architecturale doit être reflétée dans le document de référence pertinent lorsqu'elle est
approuvée. Les questions non résolues restent dans le document des décisions ouvertes jusqu'à leur résolution.

L'implémentation de production et la suite de tests doivent être examinées par rapport à ce référentiel. Un écart
démontré doit être identifié précisément avant d'entreprendre un travail correctif.

Une issue décrivant un écart devrait identifier :

- Le contrat ou la responsabilité architecturale applicable.
- Le comportement observé dans la production ou les tests.
- Les preuves établissant l'écart.
- Ses conséquences.
- Le comportement attendu.
- Les conditions d'acceptation de la correction.

Les issues suivent le travail d'implémentation. Cette documentation définit la référence permettant de l'évaluer. Les
contrats ne doivent pas être affaiblis uniquement pour s'adapter à l'implémentation actuelle ou faire réussir les tests
existants.

## Conventions linguistiques

L'anglais constitue la langue de référence. La documentation française fournit un contenu et une navigation équivalents.
Les modifications du référentiel doivent maintenir les deux versions linguistiques. Les documents historiques de
développement conservent leur langue et leur contenu d'origine.

La documentation doit être maintenue avec la modification qui l'affecte. Lorsqu'aucun responsable distinct n'est
identifié, la maintenance du référentiel relève du mainteneur du dépôt.

## Documentation

- [Table des matières](TOC.md) — Navigation dans la documentation.
