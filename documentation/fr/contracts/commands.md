# Contrat des commandes

[Documentation](TOC.md) · [English](../../en/contracts/commands.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## Objectif

Standardizer distingue l'évaluation de la conformité d'un dépôt, la correction des écarts et la reprise des corrections
interrompues. Toutes les opérations de correction doivent partager les mêmes mécanismes d'exécution et garanties de
reprise.

## CMD-01 — Check

`standardizer check` évalue la conformité du dépôt sans le corriger.

Cette commande ne doit pas :

- Modifier les fichiers du dépôt.
- Modifier l'index Git.
- Installer les règles d'exclusion locales.
- Créer de transactions de correction.
- Reprendre des transactions interrompues.
- Installer des outils externes ou proposer leur installation.

Elle signale les écarts détectés, les configurations invalides et les problèmes de disponibilité des outils pertinents
pour l'évaluation. Une évaluation ne doit pas être confondue avec une correction réussie.

## CMD-02 — Fix

`standardizer fix` évalue et corrige le dépôt conformément aux conventions et aux politiques de versionnement
applicables.

Ses responsabilités comprennent :

1. Protéger les données locales de Standardizer.
2. Reprendre une correction interrompue lorsque cela est nécessaire.
3. Résoudre la configuration applicable.
4. Découvrir les fichiers et projets éligibles.
5. Préparer et publier les corrections nécessaires.
6. Appliquer les opérations de versionnement éligibles.
7. Terminer le nettoyage associé.

L'existence d'une transaction interrompue ne doit pas imposer au développeur de lancer une commande de reprise distincte
pour poursuivre un `fix` en cours. Les divergences récupérables détectées pendant la correction doivent être traitées
par l'opération elle-même.

Le produit doit tenter d'accomplir l'opération demandée plutôt que de reporter systématiquement les situations
récupérables sur le développeur.

## CMD-03 — Resume

`standardizer resume` constitue le point d'entrée explicite de reprise après une interruption. Le développeur doit
l'utiliser avant d'apporter de nouvelles modifications au dépôt.

Si des modifications ont déjà été effectuées, la reprise doit examiner l'état réel du dépôt et remettre en question les
corrections devenues inapplicables. Elle ne doit jamais supposer que le dépôt est resté inchangé pendant l'arrêt de
Standardizer.

`resume` et `fix` doivent utiliser le même mécanisme de reprise. Le comportement de `resume` en l'absence d'une
opération interrompue doit rester cohérent avec son objectif de reprise et ne doit pas en faire un substitut non
documenté à `fix` .

## CMD-04 — Achèvement

L'achèvement d'une transaction et celui de l'opération demandée sont deux notions différentes. La fin de la publication
des fichiers ne prouve pas l'achèvement des opérations de versionnement ou des obligations de reprise.

Un résultat de succès doit refléter l'opération effectivement accomplie. Une erreur irrécupérable doit être signalée
sans détruire les informations nécessaires à la compréhension ou à la récupération de l'état du dépôt.

## CMD-05 — Concurrence

Le développeur doit être averti de ne pas modifier le dépôt pendant une correction. Standardizer n'est pas un éditeur
collaboratif.

Cette contrainte d'utilisation ne le dispense pas de protéger les données existantes du dépôt ni de réagir correctement
aux divergences détectées. Le mécanisme de correction doit sérialiser les processus Standardizer coopérants sans
supposer qu'il contrôle les processus Git indépendants.

Voir [Transactions](transactions.md) et [Versionnement](versioning.md) .

## CMD-06 — Outils externes

Seul `fix` peut proposer l'installation d'un outil manquant pendant une opération de conformité. La sélection d'une
chaîne d'outils ne doit jamais entraîner son téléchargement implicite.

Les opérations explicites de gestion des outils restent distinctes des opérations de conformité.

Voir [Outils](tools.md) .
