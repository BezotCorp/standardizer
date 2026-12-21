# Contrat de configuration

[Documentation](TOC.md) · [English](../../en/contracts/configuration.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## CFG-01 — Propriété de la configuration

Standardizer sépare les conventions communes de l'équipe des préférences locales du développeur.

| Fichier                   | Propriétaire | Rôle                                 |
| ------------------------- | ------------ | ------------------------------------ |
| `.standardizer/team.json` | Équipe       | Conventions et politiques partagées  |
| `.standardizer/dev.json`  | Développeur  | Préférences locales de versionnement |

Les deux fichiers sont facultatifs. Un objet de configuration vide est valide.

La configuration personnelle accepte uniquement `versioning` . Les conventions Rust appartiennent à la configuration de
l'équipe. Les propriétés non prises en charge, les valeurs invalides et les déclarations ambiguës doivent être signalées
plutôt qu'ignorées silencieusement.

## CFG-02 — Autorité

Les propriétés sont résolues indépendamment. Lorsque plusieurs sources autorisées déclarent une même propriété, l'équipe
est prioritaire sur le développeur. En l'absence d'une convention administrée applicable, le comportement natif ou le
comportement par défaut s'applique.

Au sein d'une autorité, le périmètre applicable le plus spécifique est prioritaire :

1. Projet.
2. Workspace.
3. Langage.

La déclaration plus spécifique d'une propriété ne doit pas supprimer les autres propriétés héritées d'un périmètre
applicable plus général.

## CFG-03 — Provenance

La résolution effective doit conserver l'origine de chaque valeur et distinguer, lorsque cela est pertinent, les valeurs
déclarées, déduites et natives.

Les rapports de conformité doivent identifier la convention applicable et son origine lorsqu'ils expliquent un écart.
L'interface graphique et les planificateurs de corrections doivent utiliser la même résolution effective.

## CFG-04 — Fichiers administrés

L'autorité sur une propriété et l'autorité de correction d'un fichier sont distinctes. Un fichier est administré
lorsqu'au moins une convention d'équipe gouverne directement son contenu.

Seules les propriétés administrées applicables sont corrigées ; les autres propriétés et contenus doivent être
préservés. Utiliser une convention comme paramètre d'un outil externe ne rend pas administrés tous les fichiers traités
par cet outil. Par exemple, sélectionner une édition Rust pour Rustfmt ne confère pas d'autorité sur tous les fichiers
sources Rust.

Un fichier déjà conforme reste administré si une convention d'équipe gouverne directement son contenu. Toutes les
corrections de configuration native du modèle retenu sont des corrections administrées.

Les règles de versionnement correspondantes sont définies dans [Versionnement](versioning.md) .

## CFG-05 — Données opérationnelles locales

Seul `.standardizer/team.json` est destiné à être versionné. La configuration personnelle, les corrections préparées,
les transactions, les verrous et les autres données opérationnelles doivent rester locaux.

Les règles d'exclusion Git communes sont :

```gitignore
!/.standardizer/
/.standardizer/*
!/.standardizer/team.json
```

Aucune règle distincte pour `dev.json` n'est nécessaire. La même politique doit être utilisée pour les exclusions
locales et le fichier `.gitignore` versionné à la racine. Le moteur transactionnel ne doit pas produire ses propres
règles d'exclusion Git.

## CFG-06 — Protection préalable à la correction

`fix` et `resume` doivent établir la protection des données locales avant la reprise et la lecture de la configuration
du projet. Une configuration invalide ne doit pas empêcher cette protection.

Un échec d'installation des exclusions locales doit empêcher le retrait associé de l'index. Le retrait du versionnement
de données locales incorrectement suivies doit préserver leur contenu dans le répertoire de travail.

Le `.gitignore` racine est administré lorsque Standardizer y applique les règles de protection obligatoires. `check` ne
doit effectuer aucune de ces mutations.

## CFG-07 — Configuration invalide

Une configuration invalide doit empêcher les corrections du projet qui en dépendent. Elle ne doit pas servir à
construire une interprétation partielle de conventions non prises en charge.

La protection préalable des données opérationnelles locales continue de s'appliquer aux commandes de correction.

## Périmètre

La configuration distante d'organisation ne fait pas partie du périmètre actuel. Le modèle d'autorité ne doit pas
nécessiter une réimplémentation de la priorité des sources pour chaque langage.

Voir [Architecture de configuration](../architecture/configuration.md) .
