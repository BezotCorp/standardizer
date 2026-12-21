# Architecture de conformité

[Documentation](TOC.md) · [English](../../en/architecture/conformance.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## Responsabilité

La couche de conformité coordonne l'évaluation et la correction des fichiers du dépôt. Son contrat est défini dans
[Conformité](../contracts/conformance.md) .

## Orchestration commune

`ConformancePipeline` représente la responsabilité commune d'orchestration des corrections de `fix` et `resume` .
`Recovery::prepare` représente leur préparation commune à la reprise.

La reprise détermine si le travail persisté existant peut être achevé et si une nouvelle projection est nécessaire. Le
répartiteur de commandes ne doit pas dupliquer la logique de reprise ou de correction.

## Évaluation

L'évaluation résout la configuration, découvre les fichiers éligibles et interprète leur conformité native.

Elle doit rester utilisable sans publier de corrections ni installer d'outils. La commande `check` utilise ces
responsabilités sans entrer dans le cycle de vie mutateur de correction.

## Planification native

Les planificateurs spécialisés déterminent les corrections à partir des conventions effectives et de la sémantique
native des projets.

Ils produisent des propositions de contenu ou d'opérations sur les fichiers. Ils ne publient pas leurs propres
corrections et n'indexent pas de fichiers.

## Projection des outils externes

Une projection d'outil représente le résultat de l'application d'un outil externe à une entrée éligible dans son
contexte applicable.

La responsabilité établie de `ToolProjection` reste distincte d'une correction transactionnelle persistée. L'intégration
obtient le résultat projeté sans modifier la destination originale. Elle doit interpréter le succès ou l'échec de
l'exécution indépendamment de la publication dans le système de fichiers.

## Composition

`Conformance::project` et `Projection` représentent la responsabilité commune de composition. Toutes les corrections
applicables à une destination contribuent à son état projeté final.

```text
Destination initiale
        |
Transformation native applicable
        |
Transformation d'outil applicable
        |
Destination finale attendue
        |
Correction planifiée unique
```

Ce diagramme illustre la composition lorsque les deux catégories de transformations s'appliquent. Il ne prescrit pas de
protocole générique supplémentaire d'ordonnancement pour tous les futurs outils.

Une transformation applicable d'un formateur ne doit pas disparaître simplement parce qu'une correction native existe
déjà pour la même destination. La question du contexte de configuration projeté reste ouverte.

## Corrections planifiées

`PlannedChange` représente une correction finale unique transmise au moteur transactionnel. Elle contient les
informations nécessaires à l'établissement du contenu initial, du contenu attendu et des exigences applicables de
versionnement.

Le moteur transactionnel ne doit pas répéter la planification native spécialisée.

## Frontière de publication

Après une projection réussie, le moteur transactionnel possède la responsabilité de persistance et de publication des
corrections.

La couche de conformité reste responsable de demander une nouvelle projection lorsque la reprise établit que la
projection précédente est incomplète ou devenue inapplicable.

Une publication réussie correspondant au contenu attendu ne nécessite pas une nouvelle invocation du formateur dans le
seul but d'une validation sémantique.

## Efficacité

La résolution de la configuration, de la topologie et des outils ne devrait pas être répétée en l'absence d'un
changement d'état ou d'une exigence d'exécution qui la justifie.

Il s'agit d'un objectif architectural et non d'une autorisation de réutiliser des observations dont la validité ne peut
plus être établie.

## Emplacement du code source

Les répertoires suivants permettent de situer les responsabilités correspondantes dans le code de production. Leur
présence n'établit pas la conformité de l'implémentation à l'architecture cible.

- [`src/goals/conformance_goal`](../../../src/goals/conformance_goal)
