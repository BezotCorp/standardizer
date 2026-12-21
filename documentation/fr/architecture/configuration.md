# Architecture de configuration

[Documentation](TOC.md) · [English](../../en/architecture/configuration.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## Responsabilité

L'architecture de configuration fournit une interprétation unique des schémas de configuration, des autorités, des
périmètres et de la provenance. Elle doit satisfaire le [contrat de configuration](../contracts/configuration.md) .

## Schéma et autorité

Les composants architecturaux établis sont `Authority` et `Settings` . Chaque autorité définit les propriétés qu'elle
accepte.

La validation doit intervenir avant de transmettre la configuration aux planificateurs de corrections. La configuration
personnelle ne doit pas être considérée comme une copie sans restriction de la configuration d'équipe, simplement dotée
d'une autorité inférieure.

## Résolution effective

`RepositoryConfiguration::resolve` représente la responsabilité unique de résolution des propriétés.

La résolution détermine :

- L'existence d'une déclaration applicable.
- L'autorité qui en est propriétaire.
- Le périmètre applicable.
- La valeur effective.
- L'origine de cette valeur.

Les déductions de compatibilité propres aux langages utilisent les déclarations résolues sans réimplémenter la priorité
générale des autorités.

## Statut administré

La détermination des fichiers administrés et la planification des corrections natives doivent découler des mêmes
conventions effectives.

Une interprétation distincte de l'autorité Rust propre au versionnement introduirait des décisions d'éligibilité
incohérentes. Un fichier administré peut ne nécessiter aucune correction tout en restant soumis à la politique
d'indexation applicable.

## Politique du répertoire local

`StandardizerDirectory` représente le propriétaire de la politique du répertoire `.standardizer` .

Ses responsabilités comprennent :

- L'organisation de la configuration locale et versionnée.
- Les règles communes d'exclusion du versionnement.
- La protection contre le suivi accidentel des données locales.
- L'identification du stockage transactionnel nécessitant une évaluation de confiance.

L'exécution des opérations Git utilise l'intégration de versionnement appropriée. Le stockage transactionnel ne doit pas
implémenter indépendamment la même politique d'exclusion.

## Consommateurs de la configuration

L'évaluation en ligne de commande, la planification des corrections, l'inventaire des projets et la présentation
graphique doivent consommer des valeurs effectives compatibles.

La présentation de configuration ne doit pas maintenir son propre résolveur de conventions.

## Emplacement du code source

Les répertoires suivants permettent de situer les responsabilités correspondantes dans le code de production. Leur
présence n'établit pas la conformité de l'implémentation à l'architecture cible.

- [`src/configuration`](../../../src/configuration)
