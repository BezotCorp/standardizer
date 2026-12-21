# Contrat de versionnement

[Documentation](TOC.md) · [English](../../en/contracts/versioning.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## VER-01 — Propriété

Git reste responsable de la création, du verrouillage, de l'interprétation et de la mise à jour de son index.

Standardizer doit utiliser les opérations Git natives à travers sa frontière de versionnement. Il ne doit pas manipuler
directement l'index Git ni implémenter un second mécanisme de verrouillage de l'index.

Les verrous de correction propres à Standardizer protègent ses processus coopérants ; ils ne remplacent pas la
synchronisation de Git. Les opérations de conformité ne doivent pas déplacer HEAD ni créer de commits.

## VER-02 — État du dépôt

Les décisions de versionnement doivent tenir compte de la distinction entre :

- Contenu commité.
- Contenu indexé.
- Contenu du répertoire de travail.
- Contenu non suivi.
- Contenu ignoré.
- Fichiers supprimés ou en conflit.

Le contenu actuel d'un fichier ne doit pas être confondu avec le contenu sélectionné pour un futur commit.

## VER-03 — Fichiers non administrés

Les protections historiques des fichiers ordinaires restent applicables.

Les corrections ordinaires des formateurs concernent les fichiers versionnés éligibles sans modification non indexée.
Standardizer doit préserver les modifications personnelles non indexées et partiellement indexées.

Les fichiers non suivis et non administrés ne doivent pas être sélectionnés pour le formatage ou l'indexation
automatique ordinaires. Les fichiers ignorés ne doivent pas être traités comme des cibles ordinaires de correction.

Une décision d'indexation antérieure n'autorise pas l'inclusion de contenu personnel modifié ultérieurement. Ces
protections doivent aussi s'appliquer lors de la reprise d'une correction interrompue.

## VER-04 — Fichiers administrés

Lorsqu'une convention d'équipe administre directement un fichier, les propriétés applicables peuvent être corrigées en
préservant le contenu sans rapport.

Un fichier administré éligible est indexé dans son intégralité, y compris les modifications personnelles déjà présentes.
L'indexation sélective par propriété ne fait pas partie du modèle retenu.

Un fichier administré reste soumis à cette politique lorsqu'il est déjà conforme. Les fichiers administrés non suivis
peuvent être indexés lorsqu'ils sont éligibles et non ignorés.

L'utilisation d'une convention comme contexte d'un outil ne confère pas le statut administré aux fichiers traités.

## VER-05 — Fichiers locaux de Standardizer

Seul `.standardizer/team.json` est destiné à rester suivi.

La séquence de protection requise est la suivante :

1. Résoudre l'emplacement réel des exclusions Git locales du dépôt.
2. Installer les règles d'exclusion locales communes.
3. Retirer de l'index les entrées locales de Standardizer incorrectement suivies.

Le retrait de l'index doit préserver le contenu des fichiers locaux. Si l'installation des exclusions échoue, le retrait
ne doit pas être effectué.

Cette protection est réalisée par `fix` et `resume` avant la reprise et le chargement de la configuration. Elle ne doit
pas créer de marqueurs de transaction de correction.

Le `.gitignore` racine versionné reçoit les mêmes règles au moyen du mécanisme ordinaire de correction administrée.

## VER-06 — Suppressions automatiques

L'indexation automatique des suppressions est contrôlée par `versioning.automatic_deletions` .

| Politique                  | Comportement                                                                        |
| -------------------------- | ----------------------------------------------------------------------------------- |
| `never`                    | Ne jamais indexer automatiquement les suppressions                                  |
| `only_deletions_remaining` | Indexer les suppressions éligibles en l'absence d'autres modifications non indexées |
| `always`                   | Indexer les suppressions éligibles malgré les autres modifications non indexées     |

La valeur historique par défaut est `only_deletions_remaining` .

Le contenu non suivi pertinent compte comme modification sans rapport lors de l'évaluation des suppressions restantes.
Ces politiques gouvernent l'indexation des suppressions, et non l'autorisation de supprimer du contenu existant dans le
répertoire de travail.

L'éligibilité des suppressions et l'état du dépôt doivent être revérifiés. Les conflits et les modifications
précédemment indexées restent protégés.

## VER-07 — Versionnement après publication

La publication et le versionnement sont des responsabilités distinctes. Une correction réussie dans le système de
fichiers n'établit pas à elle seule son éligibilité à l'indexation.

Avant d'exécuter une opération de versionnement applicable, Standardizer doit réexaminer les exigences enregistrées de
versionnement par rapport à l'état réel du dépôt.

La divergence du contenu et celle de l'index nécessitent des interprétations distinctes. Les opérations déjà accomplies
ne doivent pas être répétées inutilement pendant la reprise.

## VER-08 — Verrouillage Git

Standardizer conserve la politique établie de nouvelle tentative en présence d'un verrou temporaire de l'index Git :

- Durée maximale d'attente de dix secondes.
- Intervalle de cinquante millisecondes.
- Revérification avant chaque tentative.
- Aucune suppression des verrous appartenant à Git.

Cette politique concerne le verrouillage temporaire de l'index Git. Elle n'établit pas la politique générale de nouvelle
tentative pour la correction, la reprojection ou la reprise.

## VER-09 — Limite de concurrence

L'observation de l'état du dépôt suivie d'une commande Git native ne constitue pas une opération atomique de comparaison
et d'échange.

Standardizer ne doit pas prétendre fournir une isolation complète vis-à-vis des opérations Git externes concurrentes.
L'architecture retenue protège les données par les règles d'éligibilité applicables, la vérification d'état, les
opérations Git natives et la reprise.

Elle ne doit pas introduire de manipulation groupée de l'index pour obtenir une garantie plus forte qui n'aurait pas été
approuvée.

## VER-10 — Frontières du dépôt

La découverte du dépôt et les opérations de versionnement doivent rester associées à la bonne copie de travail et à ses
véritables métadonnées Git.

Les sous-modules, dépôts imbriqués et worktrees liés ne doivent pas être traités comme des chemins ordinaires
appartenant à un autre dépôt.

Voir [Architecture de versionnement](../architecture/versioning.md) .
