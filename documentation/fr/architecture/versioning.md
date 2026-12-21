# Architecture de versionnement

[Documentation](TOC.md) · [English](../../en/architecture/versioning.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## Responsabilité

La couche de versionnement intègre l'état du dépôt et les opérations de versionnement éligibles dans le pipeline commun
de correction.

Voir [Contrat de versionnement](../contracts/versioning.md) .

## Frontière de versionnement

La planification des corrections détermine l'autorité applicable au contenu. La couche de versionnement détermine
comment la correction résultante peut participer au versionnement sous cette autorité.

Le moteur transactionnel ne doit pas interpréter les structures natives de l'index Git ou les règles de conventions
propres aux langages.

La frontière retenue de `TransactionHost` permet l'intégration des exigences de versionnement dans l'exécution
transactionnelle.

## Intégration Git

`GitRepository` représente les opérations Git natives et l'interprétation de l'état du dépôt. `GitTransactionHost`
représente la participation spécifique de Git au cycle de vie transactionnel.

Les responsabilités retenues de demande et d'instruction d'indexation communiquent une opération de versionnement
applicable sans transformer le moteur transactionnel en seconde implémentation de Git.

Git reste responsable de ses propres opérations sur l'index.

## Éligibilité à l'indexation

Les décisions de versionnement distinguent les fichiers administrés et non administrés à partir de l'autorité établie
pendant la résolution de conformité.

La couche de versionnement ne doit pas reconstruire la priorité des conventions Rust pour déterminer l'administration.

Les fichiers administrés éligibles sont indexés dans leur intégralité. Les corrections ordinaires conservent les
protections historiques des contenus non indexés, partiellement indexés, ignorés et non suivis.

Les anciennes voies de correction native distinctes ou interdisant systématiquement l'indexation native ne font pas
partie du modèle d'autorité retenu.

## Revérification

Avant l'exécution native du versionnement, l'adaptateur doit évaluer l'état pertinent du dépôt par rapport à l'opération
demandée.

Les verrous temporaires de l'index Git utilisent le mécanisme établi de nouvelle tentative. Chaque tentative doit
réexaminer son applicabilité.

L'adaptateur ne doit jamais supprimer les verrous appartenant à Git.

## Données opérationnelles locales

`StandardizerDirectory` possède la politique de protection des données locales.

L'intégration Git résout l'emplacement réel des exclusions du dépôt à partir des informations natives de Git. Les règles
communes protègent les données locales avant le début du retrait de l'index.

Le retrait utilise les opérations natives de l'index, notamment `git rm --cached` , sans supprimer les données locales
du répertoire de travail.

Les tentatives répétées doivent obtenir les entrées actuellement suivies plutôt que supposer que l'ensemble initial
reste valide.

## Indexation automatique des suppressions

Le traitement automatique des suppressions applique la politique effective configurée.

Il reste distinct de la publication des fichiers individuels et de l'indexation des corrections. Sa responsabilité
restante est récupérable indépendamment grâce aux informations de contrôle d'achèvement de la transaction.

## Limites

L'exécution du versionnement ne doit pas prétendre fournir une isolation atomique vis-à-vis des processus Git
indépendants.

Un mécanisme de synchronisation plus fort nécessiterait une décision architecturale explicite, et non une manipulation
directe implicite de l'index.

## Emplacement du code source

Les répertoires suivants permettent de situer les responsabilités correspondantes dans le code de production. Leur
présence n'établit pas la conformité de l'implémentation à l'architecture cible.

- [`src/versioning_system`](../../../src/versioning_system)
