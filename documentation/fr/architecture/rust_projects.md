# Architecture des projets Rust

[Documentation](TOC.md) · [English](../../en/architecture/rust_projects.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## Responsabilité

La couche des projets Rust traduit les conventions Rust effectives en configuration native Rust et Cargo. Elle ne
possède pas la responsabilité de publication transactionnelle ou d'indexation Git.

Voir [Contrat des projets Rust](../contracts/rust_projects.md) .

## Découverte et inventaire

La découverte établit la topologie native des packages indépendants, workspaces, membres, exclusions et projets
indépendants.

`RustInventory` représente la disponibilité des informations de configuration et de topologie sans nécessiter de
planification des corrections. Il prend en charge la présentation graphique et les opérations contextuelles sur les
outils.

La découverte de la topologie ne doit pas être inutilement dupliquée entre l'inventaire, la résolution des conventions
et la planification.

## Résolution des conventions

`RustConvention` représente les déclarations et déductions applicables à un contexte de répertoire. `RustResolution`
associe les conventions effectives et les contextes d'outils aux emplacements et fichiers pertinents.

La résolution conserve la provenance des propriétés et utilise l'autorité générale de configuration sans inventer de
comparaisons d'autorité propres à Rust.

Le comportement de repli de l'édition doit suivre la décision future décrite dans
[OD-01](../open_decisions.md#od-01--edition-fallback-and-native-authority) .

## Compatibilité

`RustCompatibility` représente les règles communes de compatibilité Rust concernant les éditions, les résolveurs et
l'héritage.

`EffectiveConventions` représente l'évaluation des valeurs natives effectives selon les versions minimales et chaînes
d'outils sélectionnées applicables.

La compatibilité doit être évaluée à partir de la configuration projetée effective, et non de champs de manifest
considérés isolément.

## Planificateurs natifs

Les responsabilités de planification retenues comprennent :

| Responsabilité                     | Domaine natif                                  |
| ---------------------------------- | ---------------------------------------------- |
| Planification des manifests        | Configuration Cargo des packages et workspaces |
| Planification des chaînes d'outils | Configuration native des chaînes d'outils      |
| Planification Rustfmt              | Configuration native Rustfmt applicable        |
| Planification de la topologie      | Appartenance aux workspaces et détachement     |

Ces responsabilités produisent des corrections proposées sans les publier.

La planification des manifests doit utiliser l'héritage natif lorsqu'il est applicable et conserver des valeurs
littérales lorsque l'héritage n'est pas pris en charge.

Les corrections du résolveur doivent tenir compte du résolveur natif effectif de Cargo au lieu d'écrire une
configuration redondante. Les changements d'appartenance doivent tenir compte de la topologie native effective, y
compris des membres par défaut concernés.

## Configuration héritée

La planification du détachement doit identifier les valeurs héritées et le contexte du workspace dont elles proviennent.

Les valeurs doivent être matérialisées en interprétant les chemins relatifs selon leur signification originale.
L'opération ne doit pas prétendre préserver un comportement natif dont la préservation ne peut pas être établie.

Les profils, patches et remplacements propres au workspace restent une partie non résolue de cette responsabilité.

## Contexte des outils

`RustContext` représente le contexte d'exécution Rust sélectionné. La résolution et l'exécution des outils utilisent ce
contexte à travers la frontière commune de gestion des outils.

La planification native ne doit pas rechercher ni installer indépendamment les outils Rust.

## Emplacement du code source

Les répertoires suivants permettent de situer les responsabilités correspondantes dans le code de production. Leur
présence n'établit pas la conformité de l'implémentation à l'architecture cible.

- [`src/rust_projects`](../../../src/rust_projects)
