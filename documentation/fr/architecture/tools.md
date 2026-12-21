# Architecture des outils

[Documentation](TOC.md) · [English](../../en/architecture/tools.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## Responsabilité

La couche des outils fournit la découverte contextuelle des exécutables, la présentation de leur disponibilité, leur
exécution et les opérations explicites de gestion.

Son contrat est défini dans [Outils](../contracts/tools.md) .

## Contexte

`ToolContext` représente les informations nécessaires pour résoudre et exécuter un outil pour le dépôt, le projet ou le
fichier applicable.

Le contexte doit préserver la chaîne d'outils Rust sélectionnée pertinente et les exigences de configuration native. Il
est fourni par les responsabilités existantes de résolution de la configuration et des projets.

## Résolution commune

`ToolManager::resolve` représente la responsabilité commune de résolution contextuelle. `ExecutableSearch` représente la
découverte native partagée des exécutables.

La présentation de l'état des outils, l'exécution des corrections et la gestion graphique doivent utiliser des
mécanismes de résolution compatibles.

Des mécanismes indépendants de résolution de Rustfmt dans chaque consommateur ne font pas partie de l'architecture
cible.

## Contexte Rust

Les chaînes d'outils Rust sélectionnées utilisent le mécanisme de résolution Rustup applicable, notamment
`rustup which --toolchain` .

La découverte native des exécutables reste applicable lorsqu'aucune chaîne d'outils explicite n'est sélectionnée.

L'exécution doit préserver l'interdiction de l'installation implicite de Rustup. Les opérations explicites de gestion
des outils fournissent la chaîne d'outils sélectionnée lorsqu'elle est applicable.

## Exécution des formateurs

Les intégrations de formatage obtiennent le résultat projeté à travers les interfaces prises en charge par les outils
externes. L'entrée standard constitue le mécanisme retenu pour les projections Rustfmt et Biome.

La couche des outils doit distinguer les exécutions réussies, les outils indisponibles et les opérations échouées. Elle
ne doit pas posséder la responsabilité des phases transactionnelles, de l'indexation du dépôt ou des décisions de
reprise.

## Contexte de configuration

L'exécution d'un formateur nécessite le contexte réel applicable du projet. Lorsque la configuration native est
également corrigée, cela peut impliquer une configuration qui n'existe pas encore sur disque.

La cible doit préserver à la fois l'exactitude du contexte et le caractère non mutateur de la projection.

Le mécanisme précis n'est pas établi par ce document d'architecture.

Voir [OD-03](../open_decisions.md#od-03--projected-formatter-context) .

## Emplacement du code source

Les répertoires suivants permettent de situer les responsabilités correspondantes dans le code de production. Leur
présence n'établit pas la conformité de l'implémentation à l'architecture cible.

- [`src/tools`](../../../src/tools)
