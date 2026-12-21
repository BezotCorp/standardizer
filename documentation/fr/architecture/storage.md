# Architecture du stockage transactionnel

[Documentation](TOC.md) · [English](../../en/architecture/storage.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## Responsabilité

Le stockage transactionnel représente les corrections préparées indépendamment de la progression globale de la
transaction.

Voir [Transactions](../contracts/transactions.md) .

## Organisation

L'organisation retenue est la suivante :

```text
.standardizer/
├── team.json
├── dev.json
├── prepared/
│   ├── 000000/
│   │   ├── path
│   │   ├── before.sha256
│   │   ├── after.sha256
│   │   ├── patch
│   │   ├── versioning
│   │   └── content
│   └── ...
└── transactions/
    ├── entry_count
    ├── reprojection_required
    ├── deletions_required
    └── <phase marker>
```

Ce diagramme comprend les éléments facultatifs et dépendants de la phase. Ils ne sont pas tous nécessaires
simultanément.

Le fichier `content` est un fichier temporaire de publication. Le répertoire transactionnel ne contient pas son propre
fichier d'exclusion Git.

## Corrections préparées

Chaque entrée numérotée représente une correction de destination. Elle contient les données nécessaires pour vérifier
l'état initial, reconstruire le contenu attendu et accomplir le versionnement ultérieur.

L'identité persistée du contenu attendu est immuable pour cette correction. Le fichier temporaire de publication n'est
ni une sauvegarde ni une version indépendante de la destination.

## État global

`entry_count` identifie le nombre de corrections attendu dans l'ensemble.

`reprojection_required` conserve une exigence restante d'obtention d'une nouvelle projection.

`deletions_required` conserve la responsabilité restante d'indexation automatique des suppressions, indépendamment de la
publication des corrections individuelles.

Les marqueurs globaux représentent la progression transactionnelle. Aucun enregistrement mutable de progression par
fichier n'est introduit.

## Validation du stockage

Le chargement doit valider la structure applicable du stockage et sa cohérence.

La validation comprend :

- Le nombre et la numérotation des entrées.
- L'unicité des destinations.
- Les métadonnées de correction requises.
- La structure des patches.
- La validité des chemins et des destinations.
- La compatibilité avec l'organisation de stockage prise en charge.

Les données inattendues ou incomplètes ne doivent pas être interprétées comme une correction persistée valide.

Les anciennes organisations transactionnelles incompatibles ne doivent pas être silencieusement interprétées selon
l'organisation retenue. Un mécanisme général de migration transactionnelle ne fait pas partie du périmètre actuel.

## Persistance et mémoire

La persistance écrit progressivement les informations de remplacement sans nécessiter la conservation en mémoire de tous
les patches encodés.

Le chargement valide les représentations individuelles des patches. La publication charge les données de correction
lorsqu'elles sont nécessaires.

La projection initiale peut conserver plusieurs corrections planifiées en mémoire. Aucune limite quantitative de mémoire
ne découle uniquement de la persistance progressive.

## Publication temporaire

La reconstruction produit un contenu complet de publication temporaire.

Un fichier temporaire interrompu peut être reconstruit à partir des informations de correction persistées valides
lorsque son cycle de vie permet son remplacement.

L'emplacement centralisé conserve les artefacts temporaires de publication dans le stockage transactionnel.
L'organisation retenue n'établit pas la prise en charge de la publication entre systèmes de fichiers.

## Cycle de vie

Le nettoyage du stockage suit les autorisations du moteur transactionnel. L'existence de données anciennes ne constitue
pas une autorisation suffisante de les supprimer.

Les marqueurs des phases précédentes et les autres éléments obsolètes deviennent éligibles à la suppression après
établissement durable de leur état successeur.

Les obligations de reprise restantes conservent leur stockage nécessaire indépendamment de la progression du nettoyage.
Le stockage importé non fiable nécessite la politique examinée dans
[OD-04](../open_decisions.md#od-04--imported-and-untrusted-transaction-storage) .

## Emplacement du code source

Les répertoires suivants permettent de situer les responsabilités correspondantes dans le code de production. Leur
présence n'établit pas la conformité de l'implémentation à l'architecture cible.

- [`src/transactions`](../../../src/transactions)
