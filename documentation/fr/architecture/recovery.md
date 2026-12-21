# Architecture de reprise

[Documentation](TOC.md) · [English](../../en/architecture/recovery.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## Responsabilité

La reprise interprète l'état transactionnel persisté et l'état réel du dépôt après une interruption ou une divergence.
Elle est commune aux commandes de correction et de reprise explicite.

Voir [Contrat des commandes](../contracts/commands.md) et [Contrat des transactions](../contracts/transactions.md) .

## Point d'entrée

`Recovery::prepare` représente la préparation commune de la reprise.

`fix` et `resume` établissent la protection des données opérationnelles locales avant d'invoquer cette responsabilité.
La validation de la configuration ne doit pas empêcher cette protection préalable.

La reprise ne doit pas rejouer un stockage importé ou non fiable simplement parce que sa structure ressemble à celle
d'une transaction valide.

## Interprétation de l'état

La reprise prend en compte :

- La phase globale enregistrée.
- L'exhaustivité et la validité des entrées persistées.
- Les exigences de reprojection et de traitement des suppressions restantes.
- L'état réel des destinations.
- L'état réel du versionnement.
- Les obligations de nettoyage applicables.

Les informations de phase globale ne remplacent pas la vérification d'état.

## Interruption de la préparation

Si la transaction n'a pas atteint la persistance durable, une préparation incomplète peut être abandonnée lorsque cela
est sûr.

La projection nécessaire doit alors être reconstruite. Des entrées persistées incomplètes ne doivent jamais être
traitées comme un ensemble complet de corrections.

## Interruption de la publication

Pour chaque correction applicable :

```mermaid
flowchart TD
    State[Observer la destination actuelle]
    Expected{Etat attendu ?}
    Initial{Etat initial ?}
    Recognize[Reconnaître le résultat existant]
    Apply[Vérifier et appliquer la correction préparée]
    Reconsider[Ne pas appliquer la correction obsolète]
    Reproject[Demander une réévaluation et une nouvelle projection]

    State --> Expected
    Expected -->|Oui| Recognize
    Expected -->|Non| Initial
    Initial -->|Oui| Apply
    Initial -->|Non| Reconsider
    Reconsider --> Reproject
```

Les états initial et attendu peuvent représenter une absence. Reconnaître un résultat déjà publié peut nécessiter
l'accomplissement des obligations de synchronisation ou de versionnement restantes.

Cela ne nécessite pas de reformater un contenu attendu identique.

## Interruption du versionnement

La reprise doit évaluer l'état réel du versionnement indépendamment de celui du contenu.

Un fichier correspondant à son empreinte attendue peut encore nécessiter une opération de versionnement éligible. Un
état de l'index existant ou modifié extérieurement ne doit pas être écrasé par des hypothèses obsolètes.

## Divergence

Une correction dont les états initial et attendu ne correspondent plus à la destination ne peut pas être utilisée comme
si son entrée sous-jacente restait valide.

Le coordinateur de conformité doit réévaluer l'état concerné selon la configuration et les protections applicables. Le
modèle de reprojection retenu peut obtenir une nouvelle projection du dépôt entier.

Pendant un `fix` en cours, cela reste une responsabilité interne de reprise.

## Interruption de la finalisation

Une projection complète ne doit pas être répétée uniquement parce que la finalisation ou le nettoyage a été interrompu.

Les obligations restantes de nettoyage autorisé et de versionnement doivent être accomplies à partir de leurs
informations de contrôle persistées.

Le marqueur d'achèvement ne doit pas disparaître avant la fin de l'obligation de nettoyage qu'il représente.

## Nouvelles tentatives

Le verrouillage temporaire de l'index Git suit la politique de versionnement établie. Les autres situations récupérables
nécessitent un traitement différencié plutôt qu'une règle universelle de nouvelle tentative.

La reprise automatique ne doit pas devenir une boucle illimitée ni répéter silencieusement une correction obsolète. La
politique générale exacte de nouvelles tentatives reste ouverte.

## Emplacement du code source

Les répertoires suivants permettent de situer les responsabilités correspondantes dans le code de production. Leur
présence n'établit pas la conformité de l'implémentation à l'architecture cible.

- [`src/goals/conformance_goal`](../../../src/goals/conformance_goal)
- [`src/transactions`](../../../src/transactions)
