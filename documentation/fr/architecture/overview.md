# Architecture cible

[Documentation](TOC.md) · [English](../../en/architecture/overview.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## Périmètre

Ce document décrit l'architecture souhaitée de Standardizer. Il ne constitue pas un inventaire de l'arborescence
actuelle et n'établit pas que chaque composant satisfait déjà la responsabilité qui lui est attribuée.

Les noms de composants utilisés dans ce référentiel identifient les rôles architecturaux et les repères établis dans les
documents de développement. Ils n'autorisent pas automatiquement l'ajout de modules, types ou interfaces.

## Objectif architectural

Standardizer est un coordinateur de conformité organisé autour de responsabilités indépendantes :

- Configuration et résolution des autorités.
- Découverte du dépôt et des projets.
- Planification spécialisée de conformité.
- Intégration des outils externes.
- Projection commune des corrections.
- Persistance et publication transactionnelles.
- Reprise et nettoyage.
- Versionnement du dépôt.
- Présentation destinée à l'utilisateur.

## Pipeline de correction

```mermaid
flowchart TD
    Command[Fix ou Resume]
    Protection[Protection des données locales]
    Recovery[Préparation de la reprise]
    Configuration[Configuration effective]
    Discovery[Découverte du dépôt et des projets]
    Planning[Planification des corrections natives]
    Tools[Outils externes contextualisés]
    Projection[Projection composée en mémoire]
    Persistence[Persistance transactionnelle]
    Publication[Publication et vérification d'intégrité]
    Versioning[Opérations de versionnement éligibles]
    Completion[Achèvement]

    Command --> Protection
    Protection --> Recovery
    Recovery --> Configuration
    Configuration --> Discovery
    Discovery --> Planning
    Discovery --> Tools
    Planning --> Projection
    Tools --> Projection
    Projection --> Persistence
    Persistence --> Publication
    Publication --> Versioning
    Versioning --> Completion
```

La reprise peut achever une transaction déjà persistée sans exécuter de nouvelle projection.

Le nettoyage progressif accompagne les phases transactionnelles et n'est pas limité à la fin de ce pipeline.

`check` utilise les responsabilités d'évaluation non mutatrices sans entrer dans le pipeline transactionnel de
correction ou de versionnement.

## Frontières de responsabilité

| Responsabilité              | Possède                                     | Ne possède pas                    |
| --------------------------- | ------------------------------------------- | --------------------------------- |
| Configuration               | Conventions effectives et provenance        | Publication des fichiers          |
| Découverte                  | Topologie native des projets                | Exécution du versionnement        |
| Planification native        | Corrections natives applicables             | Exécution transactionnelle        |
| Intégration des outils      | Exécution contextuelle                      | Reprise transactionnelle          |
| Projection                  | Contenu corrigé attendu                     | Publication                       |
| Moteur transactionnel       | Persistance, publication et état de reprise | Sémantique des langages et de Git |
| Adaptateur de versionnement | État du dépôt et opérations natives         | Conventions de langage            |
| Ramasse-miettes             | Suppressions autorisées                     | Décisions de validité             |
| Interface graphique         | Interaction utilisateur                     | Logique métier indépendante       |

## Direction des dépendances

La planification spécialisée produit des données de correction destinées au mécanisme transactionnel commun. Ce
mécanisme ne dépend pas du langage ou de l'outil ayant produit ces données.

L'exécution propre au versionnement reste derrière sa frontière de responsabilité. L'interface graphique et les
opérations en ligne de commande consomment les mêmes mécanismes de configuration effective, d'inventaire des projets et
de gestion des outils.

## Documents de référence

- [Configuration](configuration.md)
- [Pipeline de conformité](conformance.md)
- [Projets Rust](rust_projects.md)
- [Outils](tools.md)
- [Transactions](transactions.md)
- [Stockage](storage.md)
- [Reprise](recovery.md)
- [Versionnement](versioning.md)
- [Interface graphique](graphical_interface.md)

## Emplacement du code source

Les répertoires suivants permettent de situer les responsabilités correspondantes dans le code de production. Leur
présence n'établit pas la conformité de l'implémentation à l'architecture cible.

- [`src`](../../../src)
