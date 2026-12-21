# Architecture transactionnelle

[Documentation](TOC.md) · [English](../../en/architecture/transactions.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## Responsabilité

Le moteur transactionnel transforme un ensemble de corrections préparées en modifications du dépôt publiées de manière
sûre, accompagnées des opérations de versionnement associées.

Il fournit la récupérabilité après interruption.

Voir [Contrat des transactions](../contracts/transactions.md) .

## Composants architecturaux

Les noms de composants établis identifient les responsabilités suivantes :

| Composant          | Responsabilité                                                     |
| ------------------ | ------------------------------------------------------------------ |
| `Transaction`      | Coordonner l'exécution et le cycle de vie transactionnels          |
| `TransactionEntry` | Métadonnées individuelles des corrections persistées               |
| `TransactionStore` | Persister, charger et valider le stockage                          |
| `TransactionPhase` | Interpréter et faire progresser l'état global                      |
| `BinaryPatch`      | Représenter et reconstruire les transformations de contenu         |
| `FilePublisher`    | Vérifier et publier une correction de destination                  |
| `TemporaryFile`    | Représenter une publication préparée dans le système de fichiers   |
| `TransactionHost`  | Relier les responsabilités externes à l'exécution transactionnelle |
| `CleanupWorker`    | Effectuer les suppressions autorisées par le moteur                |

Les frontières concrètes doivent préserver ces responsabilités sans nécessiter une abstraction supplémentaire pour
chaque opération.

## Entrées et résultats

La transaction reçoit des corrections préparées. Elle ne reçoit pas la responsabilité de déterminer les conventions
Rust, d'interpréter la topologie Cargo ou de vérifier la sémantique des formateurs.

Un résultat de publication décrit le résultat effectif de l'application ou de la reconnaissance d'une correction
préparée.

Les exigences de versionnement restent associées à la correction pertinente et sont interprétées par la frontière de
versionnement.

## Exécution

```mermaid
flowchart TD
    Projection[Corrections préparées]
    Persistence[Persister et valider les entrées]
    Loading[Charger la correction courante]
    Verification[Vérifier l'état initial ou attendu]
    Preparation[Reconstruire et synchroniser le contenu temporaire]
    Publication[Publication native]
    Integrity[Vérifier l'état attendu de la destination]
    Versioning[Frontière de versionnement]
    Completion[Achever la transaction]

    Projection --> Persistence
    Persistence --> Loading
    Loading --> Verification
    Verification --> Preparation
    Preparation --> Publication
    Publication --> Integrity
    Integrity --> Versioning
    Versioning --> Completion
```

Le diagramme illustre les responsabilités d'une correction nécessitant une publication. Les marqueurs globaux de
transaction gouvernent l'ensemble complet ; il ne définit pas de transactions indépendamment commitées pour chaque
fichier.

Les résultats déjà publiés peuvent éviter une reconstruction et une publication inutiles.

## Autorité sur les phases

Le moteur possède la responsabilité des transitions de phase.

Un marqueur successeur durable établit le moment où les informations exclusivement nécessaires à la phase précédente
peuvent devenir éligibles à la suppression.

Le ramasse-miettes ne doit ni faire progresser les phases ni déduire cette éligibilité.

## Indépendance de la publication

Le mécanisme de publication vérifie la correction préparée et l'état réel du système de fichiers. Il ne doit pas appeler
Rustfmt, Biome ou une validation propre à un langage.

L'hôte de versionnement ne doit pas introduire de comportements spécifiques aux formateurs pour déterminer si le contenu
attendu est acceptable.

Les modifications externes d'état sont retournées aux responsabilités de conformité et de reprise pour réévaluation.

## Gestion progressive des ressources

Les données de correction sont persistées progressivement. Les contenus projetés sont libérés lorsque l'opération de
persistance correspondante n'en a plus besoin.

Le moteur charge le patch associé à la publication courante plutôt que de conserver inutilement tous les patches de la
transaction. Le nettoyage traite progressivement les données obsolètes dont la suppression est autorisée.

La durée de vie exacte de chaque élément persisté doit suivre ses dépendances de reprise, et non une hypothèse générale
selon laquelle une donnée n'appartient qu'à la phase pendant laquelle elle a été créée.

## Achèvement

Le moteur doit garantir qu'un nettoyage différé ne peut pas affecter une autre transaction.

La transaction doit conserver les informations nécessaires à la reprise de toute opération interrompue jusqu'à
l'accomplissement de cette obligation.

## Emplacement du code source

Les répertoires suivants permettent de situer les responsabilités correspondantes dans le code de production. Leur
présence n'établit pas la conformité de l'implémentation à l'architecture cible.

- [`src/transactions`](../../../src/transactions)
