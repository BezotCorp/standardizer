# Contrat de conformité

[Documentation](TOC.md) · [English](../../en/contracts/conformance.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## CNF-01 — Responsabilité du produit

Standardizer évalue et applique les conventions techniques de développement.

Ses responsabilités sont les suivantes :

- Identifier les conventions applicables.
- Déterminer les projets et fichiers éligibles.
- Identifier les écarts.
- Obtenir et préparer les corrections.
- Publier les corrections de manière sûre.
- Appliquer les politiques de versionnement.
- Reprendre les opérations interrompues.

Il ne doit pas reprendre les responsabilités des formateurs externes, des écosystèmes de langage ou des systèmes de
versionnement.

## CNF-02 — Évaluation

L'évaluation doit tenir compte de la configuration effective du projet. Les conventions déclarées, la configuration
native, la topologie des projets et la disponibilité des outils doivent être interprétées de manière cohérente.

Un écart de conformité doit être distingué d'un échec opérationnel. L'indisponibilité d'un outil nécessaire à une
convention applicable ne doit pas être présentée comme une conformité réussie.

## CNF-03 — Corrections natives

Les corrections de configuration native découlent des conventions d'équipe applicables. Elles doivent préserver la
configuration sans rapport avec ces conventions ainsi que son sens.

Le produit ne doit pas inventer de métadonnées de package, de dépendances ou de décisions de projet étrangères à la
correction pour permettre celle-ci. La création, la suppression et la modification des fichiers doivent être
représentées explicitement.

## CNF-04 — Responsabilité du formateur

Un formateur externe est responsable de sa propre transformation du contenu qui lui est confié.

Standardizer est responsable de lui fournir :

- Le contenu d'entrée éligible.
- Le contexte d'exécution applicable.
- L'outil et les arguments appropriés.

Standardizer doit interpréter le résultat de l'exécution et obtenir le contenu résultant par l'interface prise en
charge. Il ne doit pas implémenter un algorithme indépendant de formatage destiné à vérifier ou remplacer le travail du
formateur.

Une exécution réussie produisant un contenu modifié établit la correction à préparer. Une exécution réussie produisant
un contenu identique ne nécessite aucune publication. Un échec du formateur doit rester distinct de ces deux résultats.

## CNF-05 — Préparation sans publication

La préparation des corrections ne doit pas modifier les fichiers de destination originaux. Les projections des
formateurs sont obtenues sans écrire dans ces fichiers.

Les corrections natives et les transformations des formateurs concernant une même destination doivent être composées en
une seule correction projetée finale, et non en plusieurs entrées transactionnelles concurrentes pour un même chemin.

Le mécanisme exact permettant de transmettre aux outils externes une configuration native non encore publiée reste une
[décision ouverte](../open_decisions.md#od-03--projected-formatter-context) .

## CNF-06 — Intégrité de la publication

Le contenu attendu est établi pendant la projection. Le moteur transactionnel doit vérifier que le résultat publié
correspond à ce contenu préparé.

Il ne doit pas remplacer le résultat attendu par le contenu trouvé après publication. Une différence nécessite une
réévaluation de l'état, et non l'acceptation d'un résultat inattendu.

## CNF-07 — Absence de validation redondante du formatage

Lorsque la publication produit exactement le contenu obtenu à l'issue d'une exécution réussie du formateur, Standardizer
ne doit pas invoquer à nouveau ce formateur dans le seul but de remettre en question son résultat.

La vérification de l'intégrité et la sémantique du formatage sont des responsabilités différentes. La première établit
si le contenu attendu a été publié et reste applicable.

Si le contenu réel diverge, Standardizer doit évaluer son nouvel état et obtenir une nouvelle projection si nécessaire.
Il s'agit alors d'une nouvelle opération de conformité sur une entrée modifiée, et non d'une seconde validation d'un
résultat inchangé.

Cela n'empêche pas une évaluation indépendante au moyen de la commande ordinaire `check` .

## CNF-08 — Reprise et achèvement

Une projection complète ne doit pas être répétée uniquement parce que la publication, la synchronisation ou le nettoyage
a été interrompu.

Une préparation perdue, une projection incomplète ou une divergence détectée peuvent nécessiter une nouvelle projection.
Le comportement retenu de reprojection du dépôt entier ne doit pas être remplacé par une correction locale incomplète
sans établir que les conventions applicables restent satisfaites.

La correction doit accomplir toutes les responsabilités applicables de publication et de versionnement avant de signaler
son succès.

Voir [Architecture de conformité](../architecture/conformance.md) .
