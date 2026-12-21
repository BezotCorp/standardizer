# Contrat de portabilité

[Documentation](TOC.md) · [English](../../en/contracts/portability.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## PRT-01 — Plateformes cibles

Linux, Windows et macOS sont des plateformes cibles de Standardizer. Une garantie fonctionnelle ne doit pas être retirée
d'une plateforme simplement parce que son implémentation est moins commode ou incomplète.

Des implémentations propres à chaque plateforme peuvent être nécessaires pour satisfaire une même responsabilité
fonctionnelle.

## PRT-02 — Opérations natives du système de fichiers

La publication doit utiliser les mécanismes natifs du système de fichiers qui satisfont les garanties d'intégrité
requises.

Les écritures incrémentales directes dans les fichiers de destination originaux ne constituent pas une solution de repli
acceptable. Les liens physiques obligatoires ne font pas partie de l'architecture retenue.

Le modèle de publication temporaire centralisée exige actuellement que le fichier préparé et sa destination prennent en
charge l'opération native de publication sélectionnée.

Un échec de renommage entre systèmes de fichiers doit être signalé explicitement et préserver les données de transaction
récupérables. La prise en charge de la publication entre systèmes de fichiers n'est pas établie.

## PRT-03 — Durabilité

L'interruption d'un processus, celle du système d'exploitation et la perte soudaine d'alimentation constituent des
conditions de défaillance différentes. Une compilation réussie ou une exécution ordinaire des tests ne suffit pas à
établir la durabilité dans toutes ces conditions.

Les garanties de synchronisation des fichiers et des répertoires doivent être établies pour les combinaisons de
plateformes et de systèmes de fichiers pris en charge.

Un mécanisme de durabilité indisponible ne doit pas être présenté comme équivalent à un mécanisme implémenté et vérifié.

## PRT-04 — Sémantique du système de fichiers

L'implémentation doit prendre en compte les différences relatives aux éléments suivants :

- Représentation des chemins.
- Comportement natif du renommage et du remplacement.
- Liens symboliques.
- Permissions.
- Accessibilité des fichiers.
- Synchronisation des répertoires.
- Capacités des systèmes de fichiers.

Les comportements spécifiques aux plateformes doivent être distingués des politiques du produit. Le comportement de FAT
et exFAT reste à valider et ne constitue pas une garantie établie.

## PRT-05 — Scénarios propres aux plateformes

Un test ou une garantie peut être intrinsèquement restreint à une plateforme lorsque l'opération sous-jacente du système
d'exploitation ou du système de fichiers n'existe pas sur une autre plateforme.

Ces restrictions doivent être justifiées par l'opération testée. L'utilisation d'un script shell ne suffit pas, en
elle-même, à établir qu'un scénario fonctionnel est réservé à Unix.

Voir [Tests](testing.md) .

## PRT-06 — Validation

Les affirmations de portabilité doivent décrire le périmètre réel de validation. Une implémentation testée sous Linux ne
doit pas être présentée comme vérifiée sous Windows ou macOS sans preuve correspondante.

Les questions de durabilité restantes sont consignées dans
[OD-05](../open_decisions.md#od-05--platform-and-filesystem-durability) .
