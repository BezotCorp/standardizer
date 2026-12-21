# Architecture de l'interface graphique

[Documentation](TOC.md) · [English](../../en/architecture/graphical_interface.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## Responsabilité

L'interface graphique présente au développeur la configuration des projets, les conventions effectives et les opérations
de gestion des outils. Elle consomme les responsabilités communes de l'application plutôt que d'implémenter un système
de conformité distinct.

## Contexte du dépôt

`StandardizerGui` représente le point d'entrée de l'application graphique.

La sélection d'un dépôt doit permettre son ouverture depuis un répertoire applicable situé à l'intérieur de celui-ci.
L'interprétation du dépôt doit utiliser des frontières compatibles avec l'application en ligne de commande.

## Inventaire des projets

L'interface graphique consomme les informations d'inventaire Rust et de configuration effective sans nécessiter de
planification des corrections.

Les périmètres des projets et workspaces doivent refléter la topologie native découverte. L'interface ne doit pas
inventer son propre mécanisme de découverte.

## Présentation des conventions

`ConventionsView` représente la présentation des conventions effectives.

Elle doit distinguer, lorsque cela est pertinent, les informations déclarées, déduites et natives, ainsi qu'afficher
leur provenance applicable.

La couche de présentation ne doit pas résoudre indépendamment l'autorité ni déduire des valeurs incompatibles avec la
planification de production.

## Édition de la configuration

`ConfigurationEditor` représente l'édition des fichiers de configuration d'équipe et du développeur.

Les modifications doivent utiliser les mêmes schémas et responsabilités de validation que l'application en ligne de
commande. La configuration personnelle ne doit pas exposer de propriétés de conventions Rust non prises en charge.

L'enregistrement doit préserver l'intégrité des fichiers existants. L'approche retenue utilise une publication
temporaire sous le verrou de correction applicable et vérifie que le fichier de configuration n'a pas changé depuis son
observation pertinente.

L'interface graphique ne doit pas écraser silencieusement une configuration modifiée par un processus externe.

## Gestion des outils

`ToolsPanel` représente la présentation contextuelle de la disponibilité et les opérations explicites de gestion des
outils.

Le projet ou workspace sélectionné détermine le contexte applicable. Les opérations doivent déléguer aux responsabilités
communes de `ToolManager` et du contexte Rust.

L'interface graphique ne doit pas maintenir une découverte indépendante des exécutables ou de comportement
d'installation.

## Frontière

L'introduction d'une présentation graphique ne doit pas créer une seconde implémentation de configuration, de
découverte, de conformité ou de transaction.

## Emplacement du code source

Les répertoires suivants permettent de situer les responsabilités correspondantes dans le code de production. Leur
présence n'établit pas la conformité de l'implémentation à l'architecture cible.

- [`src/gui`](../../../src/gui)
