# Décisions ouvertes

[Documentation](TOC.md) · [English](../en/open_decisions.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## Objectif

Ce document consigne les questions qui nécessitent une décision fonctionnelle ou architecturale explicite. Il n'autorise
pas l'implémentation des options décrites et ne constitue ni une liste de défauts, ni une liste de tâches, ni une liste
de commits restants.

Pour chaque question, les contraintes établies restent applicables jusqu'à la mise à jour du référentiel correspondant.

Un écart d'implémentation démontré relève d'une issue. Une décision produit manquante relève de ce document.

<a id="od-01--edition-fallback-and-native-authority"></a>

## OD-01 — Édition de repli et autorité de la configuration native

### Contexte

Le coding point du 17 décembre rejetait une valeur par défaut implicite Rust 2024. Celui du 19 décembre introduisait la
déduction d'une édition depuis la version minimale Rust et appliquait cette édition comme une convention.

Ce dernier document identifiait explicitement ce comportement comme une décision prise sans spécification préalable.

La clarification produit ultérieure établit Rust 2024 comme édition officiellement prise en charge et valeur de repli
souhaitée, tout en permettant la sélection explicite d'autres éditions.

La relation exacte entre la valeur de repli, l'édition native et la version minimale Rust reste à déterminer.

### Contraintes établies

- Rust 2024 est l'édition officiellement prise en charge.
- Les autres éditions restent explicitement sélectionnables.
- La configuration native effective doit être compatible avec la version minimale et la chaîne d'outils sélectionnée.
- Une version minimale de Rust ne doit pas autoriser silencieusement une migration de source sans rapport.

### Options

- **Utiliser 2024 uniquement en l'absence d'édition effective** : préserve les éditions natives existantes et nécessite
  une interprétation précise de l'absence.
- **Utiliser 2024 dès que l'édition d'équipe est absente** : établit une valeur uniforme, mais peut entrer en conflit
  avec les choix natifs ou versions minimales existants.
- **Utiliser l'édition native pour les manifests et 2024 uniquement comme repli des outils** : sépare les valeurs par
  défaut d'exécution de l'administration ; nécessite une interprétation claire de l'édition effective.
- **Exiger une édition compatible explicite lorsque 2024 ne peut pas s'appliquer** : évite le choix implicite d'une
  édition historique et nécessite un diagnostic clair.

Les options peuvent être combinées, mais aucune combinaison n'est sélectionnée ici.

### Investigations

- Identifier les cas d'éditions natives littérales et héritées.
- Identifier les cas de versions exactes ou minimales historiques.
- Distinguer le repli d'exécution des outils de l'administration des manifests natifs.
- Déterminer le comportement attendu lorsque 2024 est incompatible.
- Établir si une édition native existante exige une administration explicite de l'équipe avant sa modification.

### Référence associée

[Contrat des projets Rust](contracts/rust_projects.md) .

<a id="od-02--automatic-recovery-and-retry-policy"></a>

## OD-02 — Reprise automatique et politique de nouvelles tentatives

### Contexte

Un `fix` en cours doit traiter automatiquement les situations récupérables.

L'implémentation du 18 décembre utilisait trois tentatives de projection lorsque des modifications concurrentes
invalidaient répétitivement les corrections.

Ce choix d'implémentation n'établit pas une politique générale validée pour le produit.

### Contraintes établies

- Ne pas exiger de `resume` manuel pendant un `fix` en cours récupérable.
- Ne pas appliquer répétitivement une correction obsolète.
- Ne pas poursuivre indéfiniment sans progression significative.
- Préserver l'intégrité du dépôt lorsque la reprise ne peut pas s'achever.
- Maintenir distincte la politique existante de dix secondes pour le verrouillage de l'index Git.

### Options

- **Limite fixe de tentatives** : borne prévisible, mais peut interrompre prématurément une opération récupérable.
- **Budget de durée** : borne le temps écoulé, mais peut être inadapté aux opérations légitimement lentes.
- **Nouvelle tentative selon la classification de l'échec** : distingue les échecs persistants et transitoires ;
  nécessite des classifications précises.
- **Nouvelle tentative selon la progression observable** : peut éviter les nombres arbitraires de tentatives ; nécessite
  une définition fiable de la progression.

### Investigations

- Classifier les verrous temporaires Git, verrous de correction, divergences de contenu, échecs d'outils, de permissions
  et du système de fichiers.
- Déterminer les conditions susceptibles de changer sans intervention humaine.
- Évaluer le coût des nouvelles projections après des modifications répétées.
- Distinguer une interruption récupérable de données persistées invalides.
- Définir un signalement utile des échecs lorsque la reprise ne peut pas continuer.

### Références associées

- [Commandes](contracts/commands.md)
- [Transactions](contracts/transactions.md)
- [Architecture de reprise](architecture/recovery.md)

<a id="od-03--projected-formatter-context"></a>

## OD-03 — Contexte projeté des formateurs

### Contexte

La configuration native et les corrections des formateurs partagent une projection en mémoire.

Un formateur externe peut dépendre d'une configuration native qui n'a pas encore été publiée.

Le coding point du 19 décembre retenait la projection Rustfmt en mémoire avec la configuration Rustfmt originale, en
remplacement des fichiers temporaires de projection.

Cela ne résout pas tous les cas où le contexte effectif du formateur change pendant une même opération de correction.

### Contraintes établies

- Ne pas modifier les fichiers de destination originaux pendant la préparation.
- Composer les corrections natives et les transformations applicables des formateurs.
- Laisser aux formateurs externes la responsabilité du formatage.
- Ne pas reformater un résultat préparé avec succès uniquement pour le valider sémantiquement après publication.
- Maintenir l'exécution transactionnelle indépendante du comportement des formateurs.

### Options

- **Transmettre les paramètres projetés par les arguments natifs de l'outil** : évite une publication prématurée ;
  dépend des interfaces prises en charge.
- **Transmettre la configuration projetée dans un contexte isolé minimal** : peut fournir une configuration native
  complète ; introduit des exigences de cycle de vie du contexte temporaire.
- **Utiliser le contexte natif existant lorsqu'il est équivalent** : évite une préparation inutile ; l'équivalence doit
  être établie.
- **Séparer les étapes de correction dépendantes** : permet éventuellement à la configuration native de devenir
  effective avant formatage ; modifie les considérations relatives au cycle de vie et à la reprise.

Aucune option n'autorise la duplication du dépôt ou l'introduction d'un nouveau protocole d'indexation.

### Investigations

- Examiner les interfaces réelles de Rustfmt et Biome.
- Déterminer les modifications de configuration projetée qui influencent l'exécution.
- Établir l'interaction entre les exclusions originales et projetées.
- Déterminer les cas où le contexte natif existant suffit.
- Évaluer si plusieurs outils applicables nécessitent un ordre explicite de composition.
- Évaluer les conséquences sur l'intégrité et la reprise avant de modifier la frontière transactionnelle.

### Références associées

- [Contrat de conformité](contracts/conformance.md)
- [Contrat des outils](contracts/tools.md)
- [Architecture de conformité](architecture/conformance.md)

<a id="od-04--imported-and-untrusted-transaction-storage"></a>

## OD-04 — Stockage transactionnel importé et non fiable

### Contexte

Le stockage transactionnel doit appartenir à la copie de travail dont la correction interrompue est reprise.

Le coding point du 18 décembre décrivait l'abandon du stockage suivi. Celui du 19 décembre remplaçait ce comportement
par la préservation des données locales et un refus côté Git de rejouer le stockage présent à la fois sur disque et dans
HEAD.

Un chevauchement avec HEAD ne répond pas à lui seul à toutes les questions sur l'origine ou la validité actuelle des
données opérationnelles locales.

La politique précise de reconnaissance et de traitement du stockage importé n'a pas été établie par les discussions
produit ultérieures.

### Contraintes établies

- Ne pas rejouer des données transactionnelles provenant d'une autre copie de travail.
- Ne pas détruire les données locales simplement parce qu'elles étaient incorrectement suivies.
- Préserver le contenu du répertoire de travail lors du retrait de l'index.
- Préserver et signaler le stockage préparé inattendu ou dépourvu de marqueur.
- Ne pas faire dépendre la reprise d'hypothèses propres à un langage.
- Éviter de bloquer durablement et inutilement une correction légitime.

### Options

- **Conserver le refus conservateur lorsque le stockage chevauche HEAD** : empêche une catégorie de rejeu importé ; peut
  aussi bloquer une reprise locale valide.
- **Établir une provenance plus forte de la copie de travail** : distingue plus précisément l'origine du stockage ;
  introduit des exigences supplémentaires d'identité et de cycle de vie.
- **Isoler le stockage ambigu avant une nouvelle correction** : préserve les données douteuses ; nécessite des
  politiques d'isolation et de nettoyage résistantes aux interruptions.
- **Exiger une intervention explicite pour les cas ambigus** : limite les hypothèses automatiques ; augmente les
  interventions manuelles de reprise.

Ces alternatives sont destinées à l'évaluation, pas à l'approbation de changements du stockage.

### Investigations

- Examiner le stockage suivi, historiquement suivi et nouvellement créé localement.
- Distinguer la présence dans HEAD, dans l'index et dans le répertoire de travail.
- Examiner les changements de branche, les worktrees liés et les dépôts clonés.
- Déterminer si la reprise locale valide peut être distinguée des données importées sans ajouter un système interne de
  versionnement.
- Évaluer les interruptions entre protection, évaluation de la confiance et établissement d'une nouvelle correction.

### Références associées

- [Contrat de configuration](contracts/configuration.md)
- [Transactions](contracts/transactions.md)
- [Contrat de versionnement](contracts/versioning.md)

<a id="od-05--platform-and-filesystem-durability"></a>

## OD-05 — Durabilité des plateformes et systèmes de fichiers

### Contexte

Les plateformes cibles sont Linux, Windows et macOS.

Le coding point du 18 décembre indiquait une synchronisation des répertoires implémentée sous Unix et des garanties
équivalentes non Unix incomplètes.

Le modèle de publication temporaire centralisée introduit également une contrainte de frontière entre systèmes de
fichiers.

Il s'agit de limites d'implémentation et de validation, non d'une autorisation de retirer des garanties fonctionnelles
d'une plateforme.

### Contraintes établies

- Aucun repli vers des écritures directes incrémentales.
- Aucune exigence obligatoire de liens physiques.
- Préserver les informations transactionnelles récupérables après un échec de publication.
- Distinguer l'interruption d'un processus de celle du système d'exploitation ou de l'alimentation.
- Ne pas revendiquer une équivalence non vérifiée entre plateformes.

### Options

- **Conserver la publication centralisée sur le même système de fichiers** : conserve l'organisation actuelle du
  stockage, mais ne prend pas en charge tous les agencements entre systèmes de fichiers.
- **Introduire une publication temporaire locale à la destination lorsque nécessaire** : peut prendre en charge
  davantage d'agencements ; nécessite des règles explicites de cycle de vie et de reprise.
- **Utiliser des mécanismes natifs équivalents de durabilité** : préserve les garanties recherchées lorsque cela est
  techniquement possible ; nécessite des preuves propres aux plateformes.
- **Documenter une limite technique démontrée** : rend les garanties fidèles à la réalité ; nécessite une décision
  produit explicite sur le comportement pris en charge.

### Investigations

- Vérifier les garanties natives réelles de remplacement des fichiers sur les plateformes cibles.
- Déterminer les mécanismes disponibles de synchronisation des fichiers et répertoires.
- Évaluer la préservation des permissions et le comportement des liens symboliques.
- Vérifier les exigences de synchronisation des répertoires source et destination.
- Examiner FAT, exFAT et les comportements entre systèmes de fichiers.
- Distinguer les garanties des systèmes de fichiers locaux des hypothèses non établies relatives aux systèmes réseau ou
  autres agencements.
- Établir la durabilité démontrable pour chaque modèle de défaillance.

### Références associées

- [Contrat de portabilité](contracts/portability.md)
- [Architecture du stockage transactionnel](architecture/storage.md)

<a id="od-06--workspace-level-semantics-during-detachment"></a>

## OD-06 — Sémantique du workspace lors du détachement

### Contexte

Détacher un membre Cargo nécessite de préserver les propriétés de package, dépendances et lints hérités, ainsi que les
chemins relatifs applicables.

Les profils, patches et remplacements propres au workspace peuvent affecter un projet même après la matérialisation des
propriétés héritées ordinaires.

Les coding points des 17 et 18 décembre identifient ce problème sans établir une politique complète de transformation.

### Contraintes établies

- Ne pas supprimer silencieusement le comportement effectif du projet.
- Ne pas inventer de configuration ou de dépendances sans rapport.
- Préserver les valeurs héritées et la signification des chemins lorsque cela est applicable.
- Maintenir l'administration des dépendances et la gestion des lockfiles hors du périmètre actuel.

### Options

- **Matérialiser le comportement du workspace qui peut être préservé** : prend en charge davantage de détachements ;
  nécessite une analyse exacte de la sémantique Cargo.
- **Refuser le détachement lorsque la préservation ne peut pas être établie** : protège le comportement du projet ;
  réduit les corrections automatiques possibles.
- **Introduire des exceptions explicitement administrées** : autorise des changements de comportement intentionnels ;
  nécessite une nouvelle décision de configuration.

### Investigations

- Identifier la configuration Cargo qui reste dépendante du workspace.
- Déterminer la priorité et la signification des chemins après détachement.
- Identifier les cas où une représentation native équivalente est possible.
- Identifier les cas où l'équivalence ne peut pas être établie dans le périmètre.
- Évaluer l'effet sur les packages indépendants et les workspaces multiples.

### Référence associée

[Contrat des projets Rust](contracts/rust_projects.md) .

<a id="od-07--granularity-of-reprojection-after-divergence"></a>

## OD-07 — Granularité de la reprojection après divergence

### Contexte

Le coding point du 19 décembre retient la reprojection du dépôt entier après la perte de préparation, une projection
incomplète ou une divergence détectée.

Cela fournit une réévaluation cohérente des conventions du dépôt entier, mais peut répéter un travail dont les entrées
restent valides.

Le comportement produit souhaité consiste à invalider le travail obsolète sans abandonner inutilement le travail valide
au seul motif qu'une opération sans rapport a été interrompue.

### Contraintes établies

- Ne jamais appliquer une correction obsolète.
- Ne pas répéter une projection complète valide uniquement parce que la publication ou le nettoyage a été interrompu.
- Tenir compte des relations entre configuration, topologie et fichiers concernés.
- Ne pas introduire une reprise partielle susceptible de laisser des conventions applicables sans évaluation.

### Options

- **Conserver la reprojection du dépôt entier après divergence détectée** : modèle de validité simple ; peut répéter une
  préparation importante.
- **Reprojeter selon les dépendances affectées établies** : peut réduire les répétitions ; nécessite une identification
  fiable des dépendances.
- **Distinguer divergence globale de configuration et divergence de contenu isolée** : peut fournir une optimisation
  limitée ; nécessite des frontières de validité claires.

Le comportement de reprojection du dépôt entier reste la référence en l'absence d'une décision supplémentaire.

### Investigations

- Identifier les changements d'état invalidant la configuration effective.
- Identifier les dépendances de topologie native entre corrections planifiées.
- Distinguer les divergences de contenu de celles limitées à l'index.
- Déterminer le travail préparé pouvant rester valide.
- Mesurer le coût et la complexité des projections répétées.
- Évaluer si l'optimisation justifierait un état supplémentaire.

### Références associées

- [Contrat des transactions](contracts/transactions.md)
- [Architecture de reprise](architecture/recovery.md)

<a id="od-08--coordination-of-real-integration-scenarios"></a>

## OD-08 — Coordination des scénarios réels d'intégration

### Contexte

La suite de tests doit établir les garanties de production à l'aide de dépôts réels et de comportements réels des
dépendances.

Les scénarios de concurrence et d'interruption nécessitent une preuve fiable de l'interaction attendue avec la
production.

Les capacités existantes de préparation et la coordination par shell ne doivent pas être automatiquement remplacées par
une seconde application de test.

### Contraintes établies

- Utiliser le préparateur de dépôts publié partout où il est applicable.
- Ne pas recréer les dépendances externes dans les tests d'intégration.
- Ne pas étendre la visibilité de production pour les tests.
- Ne pas ajouter de simulateur générique ou d'infrastructure réutilisable sans responsabilité approuvée.
- L'utilisation du shell n'est pas interdite.
- Les restrictions de plateforme doivent être techniquement justifiées.

### Options

- **Coordonner par les états réels du dépôt et les opérations natives Git** : exerce l'intégration réelle ; peut
  nécessiter une synchronisation précise.
- **Utiliser les hooks natifs existants et l'observation externe** : peut exposer des frontières d'exécution utiles ; le
  comportement sur les plateformes doit être vérifié.
- **Étendre le préparateur publié avec une capacité approuvée séparément** : centralise la préparation des dépôts, sans
  transférer au crate des responsabilités d'exécution de test sans rapport.
- **Conserver une coordination propre à la plateforme lorsque cela est intrinsèquement nécessaire** : préserve les
  scénarios pertinents ; les différences doivent rester justifiées.

### Investigations

- Examiner les scénarios et garanties réels du préparateur.
- Identifier les interactions de production observables par l'état réel du dépôt.
- Déterminer où la coordination shell existante est déjà portable.
- Établir quels tests prouvent que l'interférence attendue a réellement eu lieu.
- Identifier les tests dont les scénarios ne correspondent plus à un contrat.
- Distinguer les couvertures manquantes des comportements synthétiques inutiles.

### Référence associée

[Contrat des tests](contracts/testing.md) .

## Résolution d'une décision ouverte

Une décision est résolue en enregistrant le comportement sélectionné dans les documents de contrats et d'architecture
applicables. La question correspondante peut alors être retirée de ce document.

Si l'implémentation diffère de la décision approuvée, le travail correctif est suivi dans une issue décrivant l'écart
observé et les conditions d'acceptation.

Les coding points historiques restent inchangés.

Ni une implémentation existante ni une attente de test existante ne suffisent à sélectionner une option sans
approbation.
