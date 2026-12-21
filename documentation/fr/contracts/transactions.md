# Contrat des transactions

[Documentation](TOC.md) · [English](../../en/contracts/transactions.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## TX-01 — Objectif

Les transactions préservent les informations suffisantes pour reprendre les corrections interrompues et accomplir les
opérations applicables au dépôt. Elles ne constituent pas un système de versionnement supplémentaire et ne doivent pas
nécessiter de duplication permanente du dépôt ni de sauvegardes complètes.

Le mécanisme transactionnel doit rester indépendant des conventions de langage, des implémentations des formateurs et de
la représentation interne de Git.

Une transaction ne doit pas être considérée comme globalement atomique sur tous les fichiers du dépôt. L'intégrité des
publications individuelles et leur récupérabilité constituent les garanties recherchées.

## TX-02 — Représentation des corrections

Chaque correction persistée contient :

- Le chemin de destination.
- L'empreinte SHA-256 du contenu initial.
- L'empreinte SHA-256 du contenu attendu.
- Le patch binaire.
- Les informations nécessaires au versionnement ultérieur.

L'absence initiale et l'absence attendue doivent pouvoir être représentées. L'empreinte attendue est calculée à partir
du contenu projeté avant publication et reste immuable pour cette correction.

Les patches binaires peuvent contenir plusieurs plages de remplacement. Leur taille peut approcher celle du contenu
initial ou projeté lorsqu'une transformation concerne la majeure partie d'un fichier.

Une transaction ne doit contenir aucune correction concurrente pour une même destination.

## TX-03 — Phases globales

La progression transactionnelle est représentée par des fichiers marqueurs globaux vides.

| Ordre | Marqueur                 |
| ----- | ------------------------ |
| 1     | `preparing_in_memory`    |
| 2     | `prepared_in_memory`     |
| 3     | `persisting_transaction` |
| 4     | `transaction_persisted`  |
| 5     | `applying_changes`       |
| 6     | `changes_applied`        |
| 7     | `updating_versioning`    |
| 8     | `versioning_updated`     |
| 9     | `transaction_completed`  |

Une phase successeur doit être enregistrée durablement avant que les informations nécessaires exclusivement à la phase
précédente deviennent éligibles à la suppression.

Lorsque plusieurs marqueurs valides subsistent après une interruption, le plus avancé indique la phase enregistrée. La
présence d'un marqueur ne justifie pas l'acceptation de données de correction invalides, incomplètes ou corrompues.

Les renommages de répertoires et les journaux de progression mutables par fichier ne doivent pas remplacer le modèle
retenu de reprise par phases et par états de contenu.

## TX-04 — Persistance

L'ensemble des corrections doit être persisté et validé avant la modification des fichiers originaux correspondants.

La persistance doit tenir compte du nombre de corrections, de la cohérence des entrées, de l'unicité des destinations et
de la validité des patches. Une préparation incomplète ne doit pas être confondue avec une transaction entièrement
persistée.

Un format transactionnel qui ne peut pas être interprété en toute sécurité ne doit pas être rejoué.

## TX-05 — Publication

La séquence de publication requise est la suivante :

1. Examiner et vérifier l'état actuel de la destination.
2. Reconstruire le contenu attendu.
3. Vérifier le contenu reconstruit par rapport à l'empreinte attendue persistée.
4. Créer exclusivement un fichier temporaire de publication complet.
5. Préserver les permissions originales disponibles.
6. Synchroniser le fichier préparé.
7. Revérifier la destination et l'état initial applicable.
8. Publier au moyen de l'opération native du système de fichiers.
9. Vérifier l'état résultant de la destination.
10. Accomplir la synchronisation applicable des répertoires.

La création et la suppression doivent respecter les exigences équivalentes d'état et d'intégrité propres à leur
opération.

Les fichiers originaux ne doivent pas être écrasés par des écritures directes incrémentales. Un échec de publication
doit préserver les informations nécessaires à la reprise. Aucun repli silencieux vers l'écriture directe n'est autorisé.

## TX-06 — Vérification d'intégrité

L'empreinte attendue enregistrée ne doit jamais être remplacée par une empreinte calculée à partir d'un contenu publié
inattendu.

Une empreinte correspondante établit que le contenu attendu est présent, mais ne permet pas d'établir quel processus l'a
produit.

Le moteur transactionnel ne doit pas invoquer un formateur pour valider indépendamment la sémantique d'un contenu déjà
préparé. Sa responsabilité porte sur l'intégrité de publication, la vérification d'état et la reprise.

## TX-07 — Reprise

Avant la persistance durable, une préparation incomplète peut être abandonnée et recalculée lorsque cela est sûr. Après
la persistance durable, la reprise doit utiliser les données de correction enregistrées.

| État observé        | Interprétation requise                                               |
| ------------------- | -------------------------------------------------------------------- |
| État initial        | La correction préparée reste potentiellement applicable              |
| État attendu        | Le contenu attendu est présent ; aucune nouvelle écriture nécessaire |
| État divergent      | La correction obsolète ne doit pas être appliquée                    |
| Destination absente | Interpréter selon les états initial et attendu prévus                |

L'état du contenu et l'état du versionnement doivent être évalués indépendamment. La reprise doit reconsidérer les
entrées modifiées et les protections applicables avant d'appliquer une éventuelle correction de remplacement.

Les données transactionnelles corrompues ne doivent pas servir à reconstruire ou publier le contenu du dépôt.

## TX-08 — Reprise de conformité

Une transaction entièrement préparée ne nécessite pas de nouvelle projection simplement parce que sa publication ou son
nettoyage a été interrompu.

Une préparation perdue ou incomplète ainsi qu'une divergence détectée nécessitent une réévaluation et une nouvelle
projection lorsqu'elle est applicable. Pendant `fix` , les situations récupérables doivent être traitées
automatiquement.

Après une interruption, `resume` constitue le point d'entrée de reprise du développeur avant toute nouvelle modification
du dépôt.

Une reprise répétée ne doit pas répéter inutilement une publication ou une opération de versionnement déjà accomplie.
Les limites exactes des tentatives de reprise automatique ne sont pas établies.

## TX-09 — Modifications concurrentes

Le dépôt n'est pas censé être modifié simultanément à une correction. Les modifications concurrentes détectées doivent
néanmoins être interprétées avant la publication et le versionnement.

Les protections des fichiers non administrés restent applicables pendant la reprise. Pour les fichiers administrés, la
décision historique accepte une fenêtre de concurrence résiduelle entre la vérification finale de l'état et la
publication native.

Cette limite ne doit pas être étendue pour justifier l'ignorance d'une divergence effectivement observée par
Standardizer. Le mécanisme transactionnel ne doit pas prétendre fournir une isolation complète vis-à-vis des processus
non coopérants.

## TX-10 — Nettoyage progressif

Le nettoyage fait partie du cycle de vie transactionnel. Le moteur transactionnel constitue l'unique autorité qui
détermine les éléments persistés devenus inutiles.

Dès qu'une phase successeur a été enregistrée durablement, les éléments nécessaires exclusivement à la phase précédente
achevée peuvent être supprimés. Le ramasse-miettes doit effectuer progressivement les suppressions autorisées, si
possible en parallèle de la poursuite du traitement transactionnel.

Il ne doit prendre aucune décision indépendante relative à la validité des corrections. Les informations nécessaires à
la phase courante ou à une obligation de reprise restante doivent rester disponibles.

Le nettoyage ne doit pas attendre inutilement l'achèvement final pour supprimer les informations dont la durée de vie
est terminée. Cela n'autorise pas la suppression prématurée des patches ou des informations de versionnement encore
nécessaires à la reprise.

## TX-11 — Nettoyage final

Le marqueur final d'achèvement doit subsister jusqu'à la fin du nettoyage autorisé des corrections. Un nettoyage différé
ne doit jamais affecter les données d'une transaction ultérieure.

Une reprise répétée après une interruption pendant le nettoyage doit rester sûre.

Les fichiers temporaires de publication appartiennent au cycle de vie transactionnel et ne doivent pas dépendre
exclusivement de la terminaison du processus ou de la destruction d'un objet.

## TX-12 — Stockage non fiable

Les données transactionnelles persistées provenant d'une autre copie de travail ne doivent pas être considérées comme
fiables pour la reprise.

Le stockage local non marqué, inattendu ou non fiable ne doit pas être détruit ou rejoué silencieusement. La politique
exacte de reconnaissance et de reprise des données importées constitue une
[décision ouverte](../open_decisions.md#od-04--imported-and-untrusted-transaction-storage) .

## TX-13 — Consommation des ressources

Les charges utiles des corrections persistées ne doivent pas être conservées inutilement en mémoire. La persistance et
la publication doivent traiter progressivement les charges utiles individuelles lorsque cela est possible.

Des métadonnées compactes peuvent rester disponibles pour coordonner la transaction. L'architecture doit éviter les
copies inutiles du dépôt et les représentations complètes redondantes des patches.

Aucune limite fixe de mémoire, de durée d'exécution ou de rapport de taille de stockage n'est établie sans mesure.
