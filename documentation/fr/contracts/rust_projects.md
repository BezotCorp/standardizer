# Contrat des projets Rust

[Documentation](TOC.md) · [English](../../en/contracts/rust_projects.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## RST-01 — Périmètre

Les conventions Rust couvrent :

- La version de Rust ou le canal de la chaîne d'outils sélectionné.
- La version minimale de Rust prise en charge.
- L'édition Rust.
- La compatibilité du résolveur Cargo.
- L'appartenance aux workspaces.
- Les exceptions propres aux projets.
- Les déclarations de projets indépendants.

L'administration des dépendances, la gestion des fichiers Cargo.lock et les migrations du code source Rust ne font pas
partie du périmètre actuel.

## RST-02 — Schéma des conventions

La configuration Rust de l'équipe utilise :

| Propriété     | Signification                      |
| ------------- | ---------------------------------- |
| `version`     | Version ou canal Rust sélectionné  |
| `min_version` | Version minimale explicite de Rust |
| `edition`     | Édition Rust explicite             |

Les anciennes propriétés `toolchain` , `rust_version` et `resolver` configuré indépendamment ne font pas partie du
schéma retenu. Chaque convention est résolue selon son périmètre applicable.

Lorsqu'une version exacte fournit suffisamment d'informations et qu'aucune version minimale explicite n'est déclarée,
celle-ci est déduite de cette version.

Le résolveur Cargo est déduit de l'édition effective et non administré comme une préférence d'équipe indépendante.

## RST-03 — Prise en charge des éditions

Rust 2024 est l'édition officiellement prise en charge et constitue la valeur de repli souhaitée. Les autres éditions
restent disponibles au moyen d'une déclaration explicite.

Standardizer ne doit pas interpréter une version minimale de Rust comme une autorisation générale de changer l'édition
d'un projet.

Les conditions exactes d'application de la valeur de repli, notamment sa relation avec les déclarations natives
existantes et les contraintes de compatibilité, nécessitent une décision consignée.

Voir [OD-01](../open_decisions.md#od-01--edition-fallback-and-native-authority) .

## RST-04 — Configuration native

Les manifests Cargo et les fichiers de configuration des outils Rust restent la configuration effective consommée par
l'écosystème Rust.

Standardizer doit matérialiser les conventions applicables dans les fichiers natifs appropriés. La configuration native
reste pertinente et ne doit pas être ignorée au seul motif qu'une convention centralisée est prise en charge.

Les fichiers natifs manquants peuvent être créés lorsque la configuration disponible fournit suffisamment
d'informations. Le contenu sans rapport avec la correction, les commentaires et les métadonnées doivent être préservés.

## RST-05 — Héritage natif

Les propriétés partagées des packages doivent utiliser l'héritage natif Cargo lorsqu'il est applicable.

Les déclarations de package du workspace et les propriétés héritées de ses membres doivent être préférées à la
duplication de valeurs partagées équivalentes lorsque la version minimale prise en charge permet l'héritage.

Les exceptions propres à un projet doivent rester possibles sans dupliquer la configuration sans rapport du workspace.
Aucun héritage incompatible avec la version minimale effective de Rust ne doit être généré.

## RST-06 — Découverte des workspaces

La topologie du dépôt doit prendre en charge :

- Les packages Cargo indépendants.
- Les workspaces multiples.
- Les workspaces imbriqués.
- Les dépôts sans manifest Cargo racine.
- Les déclarations et associations explicites de workspaces.
- Les exclusions natives des workspaces.
- L'appartenance résultant de dépendances par chemin.
- Les sources Rust indépendantes et les conventions de projets indépendants applicables.

La découverte doit respecter les frontières du dépôt et les exclusions applicables. L'appartenance doit refléter les
relations Cargo effectives, et non uniquement l'imbrication physique des répertoires.

## RST-07 — Matérialisation des workspaces

La correction de l'appartenance doit préserver la cohérence de la configuration Cargo native, notamment les listes de
membres et les membres par défaut concernés.

Détacher un projet de son workspace nécessite d'examiner la configuration précédemment héritée de celui-ci. Les
propriétés de package, dépendances et lints hérités doivent être matérialisés lorsque leur sémantique peut être
préservée.

Les chemins relatifs doivent conserver leur signification lorsque leur répertoire de référence change. Une
transformation ne doit pas supprimer silencieusement une configuration effective dont la préservation ne peut pas être
établie.

Les profils, patches et remplacements propres au workspace restent soumis à
[OD-06](../open_decisions.md#od-06--workspace-level-semantics-during-detachment) .

## RST-08 — Compatibilité effective

La compatibilité de l'édition, de la version minimale de Rust, de la chaîne d'outils et du résolveur doit être évaluée
selon la configuration projetée effective.

L'évaluation doit distinguer :

- Les déclarations natives manquantes.
- Les valeurs administrées invalides.
- Les valeurs natives empêchant une correction administrée.
- Les valeurs natives sans incidence sur la correction.

Une convention ne doit pas aboutir à une configuration native incompatible avec sa version minimale effective de Rust.

## RST-09 — Chaînes d'outils

La sélection doit tenir compte des conventions Rust applicables et du contexte natif du projet. Une chaîne d'outils
explicitement sélectionnée mais indisponible doit être signalée comme telle.

Standardizer ne doit pas lui substituer silencieusement une autre chaîne d'outils ni télécharger la chaîne indisponible
pendant la sélection.

Voir [Outils](tools.md) .
