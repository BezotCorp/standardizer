# Contrat des outils externes

[Documentation](TOC.md) · [English](../../en/contracts/tools.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## TOL-01 — Frontière de responsabilité

Les outils externes restent responsables de leurs propres opérations. Standardizer intègre leurs interfaces prises en
charge plutôt que de réimplémenter leurs comportements.

Rustfmt assure le formatage Rust. Biome assure le formatage ou les autres transformations explicitement demandées. Git
assure les opérations de versionnement.

Standardizer détermine quand ces opérations sont applicables et comment leurs résultats participent à la conformité du
dépôt.

## TOL-02 — Résolution contextuelle

La sélection d'un outil doit tenir compte du contexte du fichier, du projet ou du workspace concerné.

La résolution, l'évaluation de la disponibilité et l'exécution doivent utiliser des informations contextuelles
compatibles. Un outil signalé comme disponible doit correspondre à celui qui serait réellement exécuté dans ce contexte.

La découverte des exécutables doit reposer sur une implémentation commune plutôt que sur des mécanismes de recherche
indépendants pour chaque consommateur.

## TOL-03 — Chaînes d'outils Rust explicites

Lorsqu'une chaîne d'outils Rust est explicitement sélectionnée, la découverte des exécutables utilise la résolution
spécifique à cette chaîne fournie par Rustup.

Lorsqu'aucune chaîne d'outils n'est explicitement sélectionnée, la découverte native reste applicable.

La politique d'exécution retenue désactive l'installation implicite de Rustup au moyen de `RUSTUP_AUTO_INSTALL=0` .

## TOL-04 — Installation des outils

La disponibilité d'un outil manquant et son installation constituent des responsabilités distinctes. L'évaluation de
conformité ne doit pas installer implicitement d'outils. Seul `fix` peut proposer leur installation pendant une
opération de conformité.

Les opérations explicites d'installation, de réinstallation et de désinstallation doivent cibler la chaîne d'outils
sélectionnée lorsqu'une chaîne d'outils est applicable.

## TOL-05 — Résultats d'exécution

L'intégration doit distinguer :

- L'exécution réussie sans transformation du contenu.
- L'exécution réussie avec transformation du contenu.
- L'exécutable indisponible.
- Le contexte d'exécution non pris en charge ou invalide.
- L'échec d'exécution de l'outil.

Une exécution échouée ne doit pas être interprétée comme une correction réussie. Une transformation réussie ne nécessite
pas que Standardizer implémente ou vérifie indépendamment la sémantique de formatage du formateur.

## TOL-06 — Contexte du projet

La configuration native des outils et les exclusions applicables doivent être respectées. L'exécution des outils pendant
la préparation des corrections ne doit pas modifier les fichiers de destination originaux.

La transmission aux outils de la configuration native projetée sans publication prématurée de cette configuration
constitue une question d'intégration ouverte.

Voir [OD-03](../open_decisions.md#od-03--projected-formatter-context) .
