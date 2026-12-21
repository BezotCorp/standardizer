# Référence d'implémentation

[Documentation](TOC.md) · [English](../en/implementation_reference.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## Statut

Ce document conserve le contenu de l'ancien README produit collecté le 21 décembre 2026. Ses descriptions portent sur
les comportements d'implémentation et les procédures de développement consignés à cette date. Elles n'ont pas fait
l'objet d'une nouvelle validation indépendante du code source pendant cette réorganisation documentaire.

En particulier, ses descriptions relatives à la déduction d'édition, aux limites de tentatives et à l'évaluation de
confiance des transactions ne résolvent pas les décisions ouvertes correspondantes.

Les [contrats fonctionnels](contracts/README.md) , l'[architecture cible](architecture/README.md) et les
[décisions ouvertes](open_decisions.md) définissent le référentiel approuvé. Ce document descriptif ne les remplace pas.

Standardizer vérifie ou corrige la conformité des fichiers d'un dépôt Git en les confiant à Rustfmt ou Biome. Il
maintient également les fichiers de configuration native Rust en accord avec les conventions déclarées par une équipe.

## Installation

```sh
cargo install standardizer --locked
```

Standardizer nécessite Git et les outils de formatage correspondant aux fichiers traités. Rustfmt traite les fichiers
Rust ; Biome traite JavaScript, TypeScript, JSON, JSONC, CSS, GraphQL, Markdown et YAML.

Les outils de formatage peuvent être installés et gérés directement dans Standardizer, par son gestionnaire d'outils en
ligne de commande ou graphique.

La gestion de l'installation de Rustfmt nécessite Rustup. Rustup 1.28.1 ou ultérieur est nécessaire pour garantir que
l'exécution de Standardizer ne télécharge jamais de chaîne d'outils.

## Utilisation

```sh
standardizer check
standardizer fix
standardizer resume
```

`check` signale les fichiers non conformes sans modifier les fichiers ou l'index Git, y compris lorsque des fichiers de
configuration natifs sont manquants.

`fix` applique les corrections prises en charge, indexe celles qui sont éligibles et traite les suppressions selon la
configuration du dépôt. Un `fix` réussi peut laisser des modifications non indexées dans le répertoire de travail.

**Ne pas modifier le dépôt pendant l'exécution de `fix` ou `resume` .** Standardizer le rappelle au démarrage de chacune
de ces commandes.

`resume` achève une correction interrompue. Il prépare le dépôt comme `fix` , sous le même verrou, en protégeant
`.standardizer` avant la reprise. Il termine les corrections persistées sans nouvelle projection du dépôt entier lorsque
cela est possible. Une projection perdue, incomplète ou divergente est recalculée, car les corrections natives et les
résultats des formateurs peuvent dépendre d'autres fichiers. Sans correction interrompue, la commande réussit sans
modification supplémentaire. `fix` effectue la même préparation, puis corrige le dépôt entier.

### Fichiers administrés

Un fichier est administré lorsqu'au moins une propriété déclarée dans `.standardizer/team.json` gouverne directement son
contenu : pour Rust, les manifests Cargo et les fichiers de chaîne d'outils et Rustfmt concernés par une
[convention déclarée](#rust) .

L'utilisation d'une propriété d'équipe pour exécuter un outil sur un fichier ne rend pas ce fichier administré. Formater
un fichier `.rs` avec l'édition de l'équipe le laisse ordinaire.

`fix` corrige les propriétés administrées, conserve le reste et indexe le fichier entier, y compris les modifications
personnelles, l'indexation partielle et les fichiers jusque-là non suivis. Cela s'applique aussi aux fichiers
administrés déjà conformes. Les fichiers ignorés sont corrigés mais jamais ajoutés à l'index.

### Protection des fichiers

Tous les autres fichiers sont protégés. Standardizer n'indexe pas :

- Les fichiers non suivis.
- Les fichiers suivis contenant des modifications non indexées.
- Les fichiers partiellement indexés.
- Les fichiers dont le contenu, le type, le mode exécutable ou l'entrée d'index change de manière inattendue pendant le
  traitement, lorsque ces changements peuvent être détectés.

Les formateurs traitent uniquement les fichiers suivis correspondant à l'index Git. Toute correction native applique une
convention d'équipe ; les fichiers qu'elle concerne sont donc administrés. Si un formateur signale une erreur, aucune
source formatée n'est indexée et une correction native que le formateur n'a pas pu traiter n'est pas publiée.

Les fichiers sont indexés individuellement avec les commandes de Git. Standardizer n'écrit jamais dans l'index ni ne
crée lui-même de verrous Git. Un verrou temporaire de l'index est attendu pendant dix secondes au maximum, avec
revérification du fichier et de l'index avant chaque tentative. Standardizer ne le supprime jamais. Un fichier
administré n'est pas indexé lorsque son entrée d'index a changé pendant l'opération.

### Corrections et interruptions

Standardizer utilise un moteur transactionnel commun pour publier les corrections natives et les fichiers sources
formatés. Ce moteur est indépendant du langage, du formateur et du système de versionnement.

#### Préparation et stockage

`fix` calcule d'abord les modifications projetées en mémoire sans modifier les fichiers originaux. Les résultats des
formateurs sont obtenus par l'entrée standard après un passage en lecture seule sur les fichiers réels pour appliquer
les exclusions des formateurs.

Les modifications projetées sont ensuite persistées progressivement. Chaque patch binaire est calculé et écrit
séparément, ce qui permet de libérer de la mémoire les contenus initial et projeté correspondants.

Le stockage transactionnel se trouve à la racine du répertoire de travail :

```text
.standardizer/
├── prepared/
│   ├── 000000/
│   │   ├── path
│   │   ├── before.sha256
│   │   ├── after.sha256
│   │   ├── patch
│   │   ├── versioning
│   │   └── content
│   └── ...
└── transactions/
    ├── entry_count
    ├── reprojection_required
    ├── deletions_required
    └── <phase marker>
```

Les deux répertoires sont exclus de Git par les règles de `.standardizer` , installées avant leur création. Le moteur
transactionnel n'écrit lui-même aucune règle Git.

Les deux répertoires ont des responsabilités distinctes :

- `prepared/` contient les données de correction individuelles : chemin relatif, empreintes SHA-256 initiale et
  attendue, patch binaire et informations de versionnement.
- `transactions/` contient la progression transactionnelle globale, le nombre d'entrées et les informations de
  reprojection restantes.

Le fichier `content` existe uniquement lorsqu'une correction nécessite la préparation d'un fichier complet pour sa
publication. Il ne constitue pas une sauvegarde permanente.

Les patches binaires représentent une ou plusieurs plages de remplacement d'octets, indépendamment de l'encodage du
texte et des fins de ligne. Un fichier manquant est représenté explicitement par l'absence de son empreinte.

Standardizer ne conserve ni sauvegarde complète du dépôt ni historique de versionnement distinct. Un patch peut
néanmoins être aussi volumineux que le fichier qu'il modifie.

La projection initiale conserve les modifications planifiées en mémoire. La persistance progressive réduit la rétention
mémoire sans imposer de limite fixe. Les patches persistés sont chargés individuellement pendant la publication.

#### Progression transactionnelle

Les phases transactionnelles sont enregistrées par des fichiers marqueurs globaux vides :

| Marqueur                 | Signification                                                              |
| ------------------------ | -------------------------------------------------------------------------- |
| `preparing_in_memory`    | Calcul des corrections projetées.                                          |
| `prepared_in_memory`     | Projection prête à être persistée.                                         |
| `persisting_transaction` | Écriture des données individuelles de correction.                          |
| `transaction_persisted`  | Données persistées et chargées avec succès.                                |
| `applying_changes`       | Publication des corrections.                                               |
| `changes_applied`        | Phase de publication achevée.                                              |
| `updating_versioning`    | Enregistrement des corrections éligibles dans le système de versionnement. |
| `versioning_updated`     | Phase de versionnement achevée.                                            |
| `transaction_completed`  | Transaction achevée ; ses données peuvent être supprimées.                 |

Chaque nouveau marqueur est créé et synchronisé avant la suppression des marqueurs précédents. Si plusieurs marqueurs
subsistent après une interruption, le plus avancé détermine la phase enregistrée.

Le nombre d'entrées persistées, les chemins, les empreintes et la structure des patches sont vérifiés avant publication.
Le résultat de l'application d'un patch est vérifié par rapport à son empreinte attendue avant publication du fichier.

Les deux marqueurs de travail restant sont indépendants des phases :

- `reprojection_required` : préparation perdue, incomplète ou divergente ; une nouvelle projection est nécessaire. Les
  anciennes exécutions utilisaient ce marqueur pour tout travail restant et sont reprises de manière conservatrice par
  une nouvelle projection.
- `deletions_required` : le traitement automatique des suppressions Git n'est pas achevé. Une transaction terminée peut
  reprendre ce traitement sans exécuter les formateurs. La politique courante et l'éligibilité Git sont revérifiées.

#### Publication des fichiers

Standardizer compare le fichier actuel avec ses empreintes SHA-256 initiale et attendue.

Lorsqu'une publication est nécessaire, le patch binaire reconstruit le contenu attendu. Son empreinte est vérifiée avant
son écriture dans le fichier `content` dédié sous `.standardizer/prepared/` .

Le fichier préparé complet est synchronisé avec les permissions originales lorsqu'elles sont disponibles. La destination
et son contenu initial sont revérifiés immédiatement avant la publication.

Standardizer utilise le renommage natif du système de fichiers pour publier le fichier préparé. Lorsque cela est pris en
charge, les deux répertoires concernés sont synchronisés. Le contenu publié est vérifié par rapport à son empreinte
attendue.

Les suppressions sont traitées séparément après revérification de la destination.

Le répertoire de préparation et la destination doivent appartenir au même système de fichiers. La publication entre
systèmes de fichiers n'est pas prise en charge. Si le système signale une erreur de renommage entre systèmes de
fichiers, Standardizer signale la limite et conserve les données transactionnelles.

Il n'existe ni solution de repli par écriture directe potentiellement partielle dans le fichier original, ni exigence de
liens physiques.

La publication est atomique par fichier lorsque le système de fichiers fournit cette garantie. La transaction n'est pas
atomique sur plusieurs fichiers.

#### Reprise

**Après une interruption, exécuter `standardizer resume` avant de travailler de nouveau sur le dépôt.**

`fix` et `resume` partagent le même mécanisme de reprise. `fix` reprend les transactions interrompues avant de calculer
une nouvelle correction. `check` ne réalise aucune reprise.

Avant toute autre opération, `fix` et `resume` mettent l'index en accord avec la politique de `.standardizer` (voir
[Protection de `.standardizer`](#protection-de-standardizer) ). Cette opération précède la reprise et la lecture de la
configuration : ni une configuration invalide ni des données transactionnelles endommagées ne l'empêchent.

Si plusieurs marqueurs de phase coexistent, le plus avancé gouverne.

Avant `transaction_persisted` , aucune correction de fichier planifiée n'a été publiée. Les données de préparation
incomplètes sont abandonnées et la correction est recalculée.

Après persistance, la reprise utilise la phase enregistrée et l'état réel des destinations.

| Contenu actuel | Reprise pendant la publication                                   |
| -------------- | ---------------------------------------------------------------- |
| Initial        | Reconstruire et publier le contenu attendu.                      |
| Attendu        | Accepter le résultat existant sans nouvelle écriture.            |
| Autre          | Laisser le fichier inchangé et demander une nouvelle projection. |

Une préparation interrompue du fichier `content` peut être reconstruite depuis le patch persisté. Une empreinte attendue
correspondante établit l'existence du contenu attendu, et non le processus qui l'a produit.

Si la publication est achevée, la reprise vérifie les fichiers publiés avant de poursuivre le versionnement. Les
opérations de versionnement revérifient leur éligibilité lorsqu'elles sont répétées.

Une divergence détectée demande une nouvelle projection au lieu d'appliquer un patch obsolète. Le comportement décrit
dans l'ancien README limite les corrections à trois tentatives de projection par exécution lors de modifications
concurrentes. Ce nombre ne constitue pas une décision produit approuvée.

Un échec de publication conserve les données transactionnelles. Il convient de résoudre le problème signalé avant
d'exécuter de nouveau `standardizer resume` .

Les transactions utilisant l'ancienne organisation imbriquée ne sont pas migrées automatiquement. Leur reprise doit être
terminée avec la version de Standardizer qui les a créées.

#### Nettoyage

Le moteur transactionnel détermine quand les données persistées ne sont plus nécessaires. Un thread secondaire de
nettoyage supprime les fichiers et répertoires individuels désignés par le moteur ; il ne décide pas de la validité
d'une correction.

Après un versionnement réussi, le moteur enregistre `transaction_completed` avant de supprimer les entrées préparées. Le
marqueur final est supprimé après le nettoyage, avec synchronisation des répertoires lorsque cela est pris en charge.

Les données de préparation incomplètes peuvent être abandonnées avant toute publication planifiée. Le thread de
nettoyage se termine avant le démarrage d'une autre transaction.

Les marqueurs de travail restant peuvent subsister après suppression des données transactionnelles. Le marqueur de
suppression est retiré après la fin du traitement Git ; celui de reprojection est retiré après le succès de la
correction globale.

Si une transaction irrécupérable doit être abandonnée manuellement, arrêter toutes les opérations de Standardizer avant
de retirer `.standardizer/prepared/` et `.standardizer/transactions/` . Cette opération n'est pas un rollback : les
publications et modifications de l'index déjà effectuées ne sont pas annulées. Examiner le dépôt avant d'exécuter de
nouveau `fix` .

#### Concurrence et durabilité

Les opérations concurrentes `fix` et `resume` dans un même worktree Git sont sérialisées au moyen d'un verrou natif
stocké dans le répertoire de métadonnées Git du worktree. Une instance en attente analyse l'état du dépôt après
obtention du verrou.

Les worktrees Git indépendants peuvent être traités simultanément.

Cette synchronisation ne fournit pas de protection atomique contre les modifications d'applications externes ni contre
les processus de formatage qui survivent à l'interruption de Standardizer.

Une modification intervenant entre la vérification finale et la publication peut être écrasée. Des modifications des
répertoires parents pendant cet intervalle peuvent également compromettre la validation de la destination.

Ne pas modifier le dépôt pendant la correction ou la reprise.

La synchronisation des répertoires est réalisée sous Unix. L'ancien README la décrit comme non implémentée sur les
plateformes non Unix, dont Windows.

Le comportement du renommage natif et la durabilité dépendent du système d'exploitation et du système de fichiers. La
synchronisation des données ne protège pas de toutes les défaillances matérielles.

### Indexation automatique des suppressions

Par défaut, `fix` indexe automatiquement les suppressions non indexées lorsqu'elles sont les seules modifications non
indexées restantes du dépôt. Ce comportement est configurable par `versioning.automatic_deletions` .

Avec la politique par défaut, si une modification non indexée ou un fichier non suivi et non ignoré subsiste,
Standardizer n'indexe automatiquement aucune suppression.

Cette politique s'applique aussi aux suppressions intervenant pendant l'exécution.

| Modifications non indexées restantes | Indexation par défaut |
| ------------------------------------ | --------------------- |
| Suppressions uniquement              | Activée               |
| Suppressions et modifications        | Désactivée            |
| Suppressions et fichiers non suivis  | Désactivée            |
| Aucune suppression                   | Rien à indexer        |

Les suppressions précédemment indexées sont préservées. Les suppressions automatiquement indexées sont signalées
individuellement.

### Gestion des outils

Standardizer fournit des interfaces en ligne de commande et graphique pour gérer les outils de formatage.

```sh
standardizer tools
standardizer tools ui
standardizer tools status
```

Chaque opération sur un outil agit dans un contexte : dépôt, répertoire du projet et chaîne d'outils Rust sélectionnée
par les conventions.

`check` , `fix` , `tools status` , `tools install` , `tools reinstall` , `tools uninstall` et l'interface graphique
résolvent les outils par ce mécanisme unique. Le Rustfmt affiché correspond à celui qui est exécuté, installé ou
supprimé. La ligne de commande utilise le répertoire actuel ; l'interface graphique utilise le périmètre affiché.

`check` n'installe jamais d'outil et ne propose jamais d'installation. Lorsqu'un outil compatible manque, seul `fix`
propose son installation de manière interactive.

L'interface graphique affiche pour l'outil sélectionné :

- Les versions requise et active.
- La source et le chemin de l'exécutable actif.
- L'état et le chemin de l'installation gérée.
- Les actions d'installation, de réinstallation et de désinstallation.
- Le rafraîchissement manuel de l'état.

Les opérations disponibles dépendent de l'état d'installation.

#### Biome

```sh
standardizer tools install biome
standardizer tools reinstall biome
standardizer tools uninstall biome
```

Standardizer peut résoudre Biome depuis :

1. L'installation locale du projet.
2. L'installation gérée par Standardizer.
3. Le PATH système.

L'installation sélectionnée doit satisfaire les exigences de version minimale définies dans la configuration embarquée
des outils.

Standardizer gère son installation Biome indépendamment des installations externes. La réinstallation et la
désinstallation ne concernent que cette installation gérée. Les installations projet et système ne sont ni supprimées ni
remplacées.

#### Rustfmt

```sh
standardizer tools install rustfmt
standardizer tools reinstall rustfmt
standardizer tools uninstall rustfmt
```

Rustfmt est géré par Rustup et appartient à la chaîne d'outils du contexte, sélectionnée par les conventions ou par
Rustup nativement dans le répertoire.

Lorsqu'une chaîne d'outils est sélectionnée, Rustfmt est résolu explicitement avec `rustup which --toolchain` . Un
`rustc` ou `rustfmt` indépendant trouvé en premier dans le PATH ne peut donc pas s'y substituer.

Les proxies Rustup s'exécutent avec `RUSTUP_AUTO_INSTALL=0` : aucune chaîne d'outils n'est téléchargée.

Standardizer ne distribue pas sa propre copie de Rustfmt et n'impose pas de version spécifique à Rustfmt.

Contrairement à Biome, Rustfmt est un composant partagé d'une chaîne d'outils. Sa réinstallation ou désinstallation peut
affecter d'autres projets et applications qui utilisent cette chaîne.

La réinstallation de Rustfmt retire le composant existant avant de le réinstaller. Si l'installation échoue, Rustfmt
peut rester indisponible.

#### Confirmation des opérations

La réinstallation et la désinstallation nécessitent une confirmation explicite.

L'interface graphique affiche des avertissements propres à l'opération :

- Avertissements orange pour la réinstallation.
- Avertissements rouges pour la désinstallation.

Les avertissements distinguent les installations Biome gérées par Standardizer et les composants Rustup partagés. Les
mêmes avertissements apparaissent en ligne de commande et dans l'interface graphique.

Pour une utilisation non interactive en ligne de commande, la confirmation peut être fournie explicitement :

```sh
standardizer tools reinstall biome --yes
standardizer tools uninstall biome --yes

standardizer tools reinstall rustfmt --yes
standardizer tools uninstall rustfmt --yes
```

L'option `--yes` évite la confirmation interactive sans supprimer les avertissements.

### Interface graphique

`standardizer tools` ouvre l'interface graphique. Elle permet :

- D'ouvrir un dépôt depuis l'un de ses répertoires en utilisant la racine signalée par Git.
- De lister les périmètres découverts par Cargo : dépôt, workspaces et packages.
- D'afficher les conventions Rust effectives du périmètre sélectionné, déclarées et déduites, ainsi que leur origine,
  calculées par la même résolution que `fix` .
- D'éditer `team.json` et `dev.json` à leurs chemins prévus, à l'aide de champs pour les propriétés facultatives
  courantes et de JSON pour le reste. Un champ vide laisse la propriété absente. Le contenu est validé par le même
  analyseur que `fix` , puis enregistré par un fichier temporaire complet renommé en place, uniquement si le fichier n'a
  pas changé depuis son chargement et qu'aucune correction n'est en cours.
- De gérer les outils du périmètre sélectionné.

#### Aide et version

`standardizer --help` ou `<commande> --help` affiche l'aide ; `standardizer --version` affiche la version installée.

## Configuration

Standardizer prend en charge deux fichiers JSON facultatifs à la racine du dépôt Git, avec des schémas distincts.

| Fichier                   | Rôle                                                 | Propriétés acceptées |
| ------------------------- | ---------------------------------------------------- | -------------------- |
| `.standardizer/team.json` | Conventions d'équipe, versionnées et partagées       | `versioning`, `rust` |
| `.standardizer/dev.json`  | Préférences personnelles, locales et non versionnées | `versioning`         |

Les conventions qui structurent le dépôt appartiennent exclusivement à l'équipe : versions Rust, éditions, workspaces,
membres et projets indépendants. Déclarer `rust` dans `dev.json` constitue une erreur.

Une propriété acceptée par les deux fichiers est résolue dans la configuration d'équipe, puis personnelle, puis dans sa
valeur par défaut.

Aucun fichier n'est obligatoire. Toutes les propriétés sont facultatives et un objet vide est valide. Les propriétés non
déclarées utilisent la configuration native ou le comportement par défaut applicable.

Un JSON invalide, les propriétés dupliquées, les propriétés inconnues et les valeurs non prises en charge provoquent un
échec avant l'application des corrections.

### Versionnement

Les conventions de versionnement sont facultatives et regroupées sous `versioning` .

```json
{
  "versioning": {
    "automatic_deletions": "only_deletions_remaining"
  }
}
```

La propriété `automatic_deletions` accepte les valeurs suivantes :

- `never` : ne jamais indexer automatiquement les suppressions.
- `only_deletions_remaining` : indexer les suppressions uniquement lorsqu'aucune autre modification non indexée ni aucun
  fichier non suivi et non ignoré ne subsiste.
- `always` : indexer les suppressions éligibles malgré les modifications non indexées ou fichiers non suivis et non
  ignorés sans rapport.

La valeur par défaut est `only_deletions_remaining` . Toutes les politiques préservent les suppressions précédemment
indexées et maintiennent les vérifications de sécurité du dépôt.

`always` n'indexe pas les modifications sans rapport ni les fichiers non suivis. Une correction réussie peut donc
laisser le répertoire de travail modifié.

`never` n'empêche pas les développeurs d'indexer manuellement les suppressions.

Les propriétés sont résolues indépendamment entre sources. Un objet `versioning` vide n'écrase pas les propriétés
provenant d'une source de priorité inférieure. L'ancienne propriété racine `deletion` n'est plus prise en charge.

### Protection de `.standardizer`

`.standardizer/team.json` est le seul fichier de ce répertoire pouvant être versionné. Tout le reste, notamment la
configuration personnelle et les données transactionnelles, est local.

Une définition unique des règles alimente les deux destinations :

```gitignore
!/.standardizer/
/.standardizer/*
!/.standardizer/team.json
```

- `fix` et `resume` ajoutent d'abord ces règles aux exclusions locales (`git rev-parse --git-path info/exclude`), avant
  toute création de stockage Standardizer. Ils retirent ensuite de l'index, avec `git rm --cached` , tous les chemins
  suivis de `.standardizer` sauf `team.json` . Les fichiers locaux restent sur disque. Cela précède la reprise et la
  lecture de la configuration, ne dépend pas du contenu des fichiers et attend un verrou temporaire de l'index comme
  toute autre mise à jour.
- Lorsque le dépôt utilise `.standardizer` , les mêmes règles sont ajoutées au `.gitignore` racine par le mécanisme
  commun de projection et de publication, afin de protéger chaque clone. Le fichier est indexé dans son intégralité
  comme un fichier administré.

Les règles existantes, propres à Standardizer ou externes, sont préservées et ne sont pas dupliquées. La première règle
annule une ancienne exclusion du répertoire entier, qui empêcherait le partage de `team.json` . Standardizer ne crée
aucun autre fichier d'exclusion.

Le retrait du suivi modifie uniquement l'index. L'ancien README décrit un refus de l'adaptateur Git de rejouer le
stockage présent à la fois sur disque et dans HEAD, et suggère de déplacer le stockage importé avant une nouvelle
tentative. Cette politique de confiance reste soumise à une décision ouverte. Les entrées préparées sans marqueur sont
préservées et signalées.

Standardizer ne réécrit pas l'historique Git. `check` ne modifie rien : ni fichier, ni index, ni exclusion, ni stockage
transactionnel, ni installation d'outil.

### Rust

Toutes les conventions Rust sont facultatives et appartiennent à `team.json` . L'ancien README décrit la conservation de
la configuration native lorsqu'une propriété n'est pas déclarée.

```json
{
  "rust": {
    "version": "1.85.0",
    "workspaces": {
      ".": {
        "members": ["products/*", "libraries/*"]
      },
      "legacy": {
        "version": "1.80",
        "members": ["applications/*"]
      }
    },
    "projects": {
      "libraries/old-parser": {
        "edition": "2021"
      },
      "libraries/compat": {
        "min_version": "1.70"
      }
    },
    "standalone": ["experiments/parser"]
  }
}
```

- `version` : version (`"1.85"`, `"1.85.0"` ) ou canal (`"stable"`, `"beta"` , `"nightly"` ). Définit la chaîne d'outils
  (`channel` de `rust-toolchain.toml` ) et, pour une version numérique, la version minimale prise en charge.
- `min_version` : version (`"1.80"`, `"1.80.0"` ). Définit une exception de version minimale (`rust-version`).
- `edition` : `"2015"` , `"2018"` , `"2021"` , `"2024"` . Définit une exception d'édition.

Ces propriétés peuvent être déclarées pour le langage (`rust`), un workspace (`rust.workspaces.<directory>`) ou un
projet (`rust.projects.<directory>`). Chacune est résolue indépendamment depuis le niveau le plus spécifique.

Les workspaces acceptent aussi `members` . Les répertoires sont relatifs à la racine du dépôt, `.` désignant cette
racine. Les membres sont relatifs à leur workspace et peuvent être des globs. Les rapports indiquent le niveau d'origine
de chaque valeur et son caractère déduit.

Les anciennes propriétés `toolchain` , `rust_version` et `resolver` ne sont pas acceptées. Les dépendances et autres
langages ne sont pas pris en charge : déclarer `dependencies` ou `typescript` constitue une erreur.

#### Déductions

L'ancien README décrit des règles de compatibilité centralisées, appliquées de manière identique pour la planification,
la vérification et l'affichage :

- Une version numérique `version` constitue aussi la version minimale prise en charge, écrite dans `rust-version` , sauf
  déclaration de `min_version` . Un canal évolue : aucun `rust-version` n'en est déduit, mais `min_version` peut être
  déclaré. Une version minimale n'est jamais inventée.
- En l'absence de déclaration, l'édition est déduite comme la plus récente compatible avec la version minimale (2015 :
  1.0, 2018 : 1.31, 2021 : 1.56, 2024 : 1.85). Sans minimum, aucune édition n'est déduite. Cette description historique
  ne résout pas la décision ouverte relative à l'édition de repli.
- Le résolveur suit l'édition (`"1"` jusqu'à 2018, `"2"` pour 2021, `"3"` pour 2024). Il est écrit dans la racine du
  workspace, virtuel ou non, ou du package indépendant uniquement lorsque le résolveur natif que Cargo utiliserait
  diffère. Rust 1.80 ne reçoit donc jamais le résolveur 3.
- L'héritage de workspace (`key.workspace = true`) est utilisé lorsque le minimum est au moins 1.64 ou inconnu. Avec un
  minimum antérieur, les valeurs sont littérales et un manifest héritant d'autres propriétés est signalé, car ce Cargo
  ne pourrait pas le lire.
- `min_version` ne doit pas dépasser une `version` numérique. Une édition déclarée doit être prise en charge par la
  version minimale et la chaîne d'outils.

Changer une édition ne migre pas le code. L'ancien README décrit l'application d'une édition déduite comme celle d'une
édition déclarée.

#### Projets et workspaces

Un dépôt Git n'est pas supposé être un workspace Cargo. Standardizer lit chaque `Cargo.toml` suivi ou non suivi et non
ignoré : packages seuls, workspaces multiples ou imbriqués et packages indépendants.

Les sous-modules, dépôts imbriqués, liens symboliques, répertoires ignorés et contenus non suivis de `target` et
`node_modules` ne sont pas parcourus, sauf déclaration explicite d'un répertoire.

Les propriétés natives `members` , `exclude` , `package.workspace` , l'héritage et l'appartenance par dépendances de
chemin sont respectés selon Cargo. `members` accepte des globs ; les entrées `exclude` sont des préfixes de chemin.

- Les `members` déclarés remplacent la liste native. Un manifest de workspace manquant est créé lorsque ses membres sont
  déclarés.
- Un projet `standalone` est rendu indépendant : son entrée littérale dans `members` est retirée, il est ajouté à
  `exclude` lorsqu'un glob ou une dépendance par chemin l'inclurait encore, son `package.workspace` est retiré et une
  table `[workspace]` vide est créée s'il se trouve sous un workspace sans en être exclu. Les propriétés de package,
  dépendances et lints hérités sont matérialisés dans son manifest et leurs chemins relatifs ajustés. L'opération est
  refusée lorsque le workspace ne fournit pas une valeur héritée ou qu'un chemin relatif ne peut pas être exprimé.
- Une `edition` ou un `rust-version` partagé est écrit dans `[workspace.package]` . Les membres utilisent
  `key.workspace = true` lorsque leur minimum le permet, y compris ceux déclarant déjà la même valeur. Les exceptions
  sont écrites dans le membre.
- Les entrées `default-members` qui ne désignent plus un membre après modification de la liste déclarée ou détachement
  sont retirées. Un résultat vide ou un motif incluant des non-membres empêche la publication.
- Les chemins sont traités nativement : sous Unix, un antislash appartient au nom, les noms non UTF-8 sont découverts et
  seul le texte des chemins écrits dans un manifest doit être UTF-8. Les globs de membres sont comparés aux répertoires
  présents sur disque, pas uniquement à l'inventaire Git.

Les déclarations contradictoires, les projets ou membres déclarés sans package Cargo, les globs de membres correspondant
à un répertoire sans `Cargo.toml` , les manifests illisibles et les versions incompatibles sont signalés avant les
corrections de projet.

Ces vérifications incluent les éditions ou résolveurs exigeant une version supérieure au `rust-version` , et les chaînes
d'outils sélectionnées antérieures aux versions nécessaires. Elles utilisent les valeurs effectives du package :
administrées, natives, héritées ou implicites. Une valeur ininterprétable dont dépend une valeur administrée constitue
une erreur.

#### Chaînes d'outils et formatage

Les fichiers de chaîne d'outils existants conservent leurs composants, cibles et profil. Un `rust-toolchain.toml`
manquant est créé dans le répertoire de déclaration de la convention ou dans le projet lorsque celui-ci diffère.

L'`edition` d'un `rustfmt.toml` ou `.rustfmt.toml` existant est corrigée ; la propriété n'est pas ajoutée aux fichiers
qui en sont dépourvus.

Rustfmt s'exécute depuis le répertoire du package avec la chaîne d'outils sélectionnée, résolue explicitement, et avec
l'édition administrée ou celle du package. Une source extérieure à un package reçoit également l'édition administrée ; à
défaut, Rustfmt utilise sa configuration propre.

Une chaîne d'outils administrée n'est jamais téléchargée. Si elle ou son Rustfmt n'est pas installé, les fichiers qui en
dépendent ne sont pas formatés et la commande échoue. L'ancien README décrit un Rustfmt manquant sans chaîne d'outils
administrée comme uniquement signalé.

#### Limites

- Changer une édition ou un `rust-version` dans un manifest ne migre pas le code source et ne prouve pas qu'il compile.
  Utiliser `cargo fix --edition` et les tests du projet.
- Les fichiers `Cargo.lock` ne sont pas mis à jour après les modifications de workspace.
- Un projet rendu indépendant ne reçoit plus les tables `[profile]` , `[patch]` et `[replace]` de son ancien workspace.
- Les clés `edition` par cible et `style_edition` de Rustfmt ne sont pas administrées.
- Une chaîne d'outils non installée est vérifiée uniquement à partir de son nom : une version complète (`1.85.0`) est
  considérée fiable ; une version partielle ou un canal limite ce qui peut être vérifié.
- Les membres extérieurs au dépôt ne sont pas administrés.

## Données

Standardizer embarque des données binaires définissant le routage des fichiers et la configuration des outils.

Ces données sont générées depuis des sources RON versionnées avec
[`standardizer-generate-data`](https://github.com/BezotCorp/standardizer-generate-data) .

Le crate publié contient les données binaires générées et ne nécessite pas le générateur.

## Prise en main du développement

Après avoir cloné le dépôt, initialiser l'environnement de développement :

```sh
./scripts/local/bootstrap.sh
```

Le script vérifie les prérequis, installe Standardizer si nécessaire et active les hooks Git. Il peut être exécuté de
nouveau en toute sécurité.

Le hook pre-commit exécute Standardizer pour vérifier et corriger la conformité.

L'ancien README indique que la CI exécute la suite de tests complète sur les plateformes prises en charge et que les
pushes locaux n'exécutent pas automatiquement les tests.

Pour exécuter les tests localement, il indique d'installer au préalable la version 1.1.0 de
[`standardizer-prepare-test-repository`](https://github.com/BezotCorp/standardizer-prepare-test-repository/releases/tag/1.1.0)
. Le script de test n'installe ni ne met à jour les dépendances.

## Compilation

Compiler Standardizer avec Cargo :

```sh
cargo build --locked
```

Le script de compilation de développement génère automatiquement les données binaires lorsque cela est nécessaire. Bash
est requis pour les compilations de développement.

## Tests

Exécuter la suite de tests :

```sh
./scripts/tests/test-integration.sh
```

Exécuter Clippy :

```sh
cargo clippy --locked --all-targets -- -D warnings
```

L'ancien README indique une validation des compilations de production en CI sous Linux et Windows. Il décrit une suite
d'intégration couvrant :

- La résolution et la validation de configuration.
- Les workspaces Cargo, éditions Rust, chaînes d'outils et corrections administrées.
- La protection des fichiers locaux de `.standardizer` .
- Les fichiers suivis, non suivis et partiellement indexés.
- Les transactions interrompues et leur reprise.
- La préservation de l'index Git et du répertoire de travail.
- L'indexation automatique des suppressions.
- Les modifications concurrentes de fichiers et de l'index Git.
- Les exécutions concurrentes de Standardizer.
- Les opérations Git pendant le traitement.
- Les hooks Git.
- La disponibilité et les échecs des formateurs.
- L'intégrité du dépôt.

Les tests d'intégration utilisent des dépôts Git temporaires indépendants préparés par
[`standardizer-prepare-test-repository`](https://github.com/BezotCorp/standardizer-prepare-test-repository) .

Chaque test opère sur son propre dépôt préparé et peut modifier son état pour reproduire le scénario requis. Les tests
n'initialisent pas eux-mêmes les dépôts Git : cette responsabilité est déléguée au préparateur dédié.

Ces descriptions ne remplacent pas l'audit des tests par rapport au contrat.

## Intégrité du paquet

Cargo peut signaler le paquet publié comme modifié parce que les données binaires sont générées depuis les sources RON
versionnées et que le fichier `build.rs` réservé au développement est retiré avant l'empaquetage.

Ces modifications intentionnelles font partie de la préparation de production. Aucun code source du produit n'est
modifié.

L'intégration continue compile, teste et vérifie le paquet dans cet état de production préparé, au lieu de s'appuyer
uniquement sur la validation de l'environnement de développement.

Les vérifications d'intégrité garantissent que seules les modifications et les données générées attendues sont présentes
pendant la vérification et la publication du paquet.

## Cohérence de configuration

Standardizer rejette les propriétés JSON dupliquées dans les configurations d'équipe et personnelle, y compris dans les
objets imbriqués.

Les conventions Rust ont une autorité unique, la configuration d'équipe : une valeur est résolue depuis le niveau le
plus spécifique qui la déclare, puis les valeurs déduites en découlent.

Les vérifications de compatibilité tiennent compte du compilateur Rust effectif, résolu explicitement pour une chaîne
d'outils sélectionnée, et nativement dans les autres cas.

Les versions des compilateurs installés sont prioritaires sur les noms numériques de chaînes d'outils. Un compilateur
indisponible n'est pas téléchargé automatiquement.

## Intégrité transactionnelle

Les entrées transactionnelles persistées sont validées avant le début de la publication, y compris leurs instructions de
versionnement. Les identifiants d'objets Git invalides et les instructions d'indexation mal formées empêchent la
publication.

Lorsqu'une publication échoue, les fichiers publiés avec succès restent éligibles à l'indexation sous réserve de
validation et des protections de versionnement. La transaction reste incomplète et récupérable jusqu'à la fin de la
publication. La reprise reconnaît les fichiers déjà publiés sans les republier inutilement.

Le nettoyage transactionnel inspecte d'abord toutes les entrées préparées. Seuls les répertoires d'entrées à
numérotation canonique et les fichiers transactionnels réguliers reconnus sont éligibles à la suppression.

Les fichiers, répertoires et liens symboliques inattendus interrompent le nettoyage avant toute suppression d'entrée.

Les destinations transactionnelles ne peuvent pas cibler le stockage transactionnel, quelle que soit la casse de ses
noms. L'hôte Git refuse également les données internes de Git et les données locales de Standardizer.

Rustfmt lit sa configuration originale avec l'édition projetée fournie en ligne de commande. La projection reste en
mémoire.

Lorsqu'une projection de formatage échoue, les corrections ordinaires de sources ne sont pas publiées. Les corrections
natives qu'un formateur n'a pas pu traiter sont également retenues.

Cela empêche une projection échouée de transformer ses propres corrections en modifications apparentes du développeur
lors de l'exécution suivante.

Ces vérifications ne rendent pas les transactions atomiques sur plusieurs fichiers. Les modifications concurrentes
peuvent toujours nécessiter une nouvelle projection.

## Licence

Distribué sous la licence Apache, version 2.0. Voir [LICENSE](../../LICENSE) .
