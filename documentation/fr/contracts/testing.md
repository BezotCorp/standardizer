# Contrat des tests

[Documentation](TOC.md) · [English](../../en/contracts/testing.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

## TST-01 — Objectif

Les tests établissent si l'implémentation de production satisfait les contrats fonctionnels de Standardizer.

Une suite de tests réussie ne suffit pas lorsque ses scénarios n'exercent pas le comportement de production attendu. Les
tests ne doivent pas établir de nouvelles exigences produit indépendamment du référentiel approuvé.

## TST-02 — Frontières de production

Les tests doivent exécuter le comportement de production par ses interfaces prévues. La visibilité du code de production
ne doit pas être étendue uniquement pour exposer des détails d'implémentation aux tests.

Le comportement de production ne doit pas être modifié pour s'adapter à un scénario synthétique. Les tests doivent
respecter les mêmes conventions de qualité Rust que le produit, notamment l'interdiction de `super` et de l'utilisation
directe de `libc` .

## TST-03 — Préparation des dépôts

Le crate publié `standardizer-prepare-test-repository` constitue l'outil de préparation des dépôts. Ses capacités
existantes doivent être examinées et utilisées partout où elles sont applicables.

Après la préparation, les scénarios peuvent introduire les modifications supplémentaires nécessaires pour exercer un
contrat particulier. Ils ne doivent pas dupliquer les mécanismes de préparation déjà fournis par le préparateur.

Les nouvelles capacités réutilisables de préparation doivent faire l'objet d'une discussion architecturale explicite
plutôt que d'être introduites indépendamment dans les tests d'intégration.

## TST-04 — Dépendances réelles

Les tests d'intégration doivent exercer l'intégration de production avec de véritables dépôts et de véritables outils
externes. Ils ne doivent pas recréer le comportement de Git, Rustfmt ou Biome dans la suite de tests.

L'objectif n'est pas de vérifier que ces dépendances remplissent correctement leurs propres responsabilités, mais
d'établir que Standardizer utilise leurs opérations réelles et traite l'état résultant du dépôt conformément à ses
contrats.

Les scénarios d'outil manquant doivent établir une indisponibilité réelle dans le contexte d'exécution sélectionné, sans
inventer de comportement sans rapport avec l'outil.

Une modification du dépôt peut être introduite directement lorsque le scénario fonctionnel porte sur cette modification
elle-même, sans l'attribuer à un formateur fictif.

Un exécutable synthétique ou une simulation de dépendance ne doit pas être introduit comme substitut implicite à
l'intégration réelle de production. Tout besoin exceptionnel d'un tel mécanisme nécessite un accord architectural
préalable et une justification précise de ce qu'il permet d'établir.

## TST-05 — Infrastructure de test

L'infrastructure de test doit rester proportionnée au comportement de production exercé. La préparation et la
coordination utilisant le shell ne sont pas interdites.

Les travaux de portabilité ne doivent pas remplacer automatiquement des scénarios shell fonctionnels par des programmes
Rust compilés ou des infrastructures génériques de simulation.

Les nouveaux modules partagés de tests, simulateurs d'exécutables, auxiliaires compilés dynamiquement ou mécanismes
supplémentaires de préparation ne doivent pas être introduits sans responsabilité justifiée et approuvée.

L'objectif est de disposer de tests compréhensibles exerçant des comportements réels, et non d'une seconde application
intégrée à la suite de tests.

## TST-06 — Concurrence

Un scénario de concurrence doit établir que l'opération concurrente attendue s'est effectivement produite pendant
l'opération de production pertinente. Démarrer deux processus ne suffit pas à établir l'interaction recherchée.

Un test d'interruption transactionnelle doit établir que la transaction a atteint un état pertinent avant son
interruption. Les assertions doivent distinguer les résultats acceptables des situations où l'événement attendu ne s'est
jamais produit.

Les tests ne doivent pas reposer uniquement sur des temporisations arbitraires lorsque celles-ci ne peuvent pas établir
la condition recherchée. Le mécanisme de coordination ne doit pas modifier la garantie de production examinée.

## TST-07 — Intégrité des dépôts

Les tests de protection des dépôts doivent examiner leur état réel lorsque cela est applicable :

- Contenu du répertoire de travail.
- Contenu et état de l'index Git.
- Contenu des commits.
- Données non suivies et ignorées.
- Existence et permissions des fichiers.
- État transactionnel applicable.

Un message de sortie ne suffit pas à établir la préservation des données du dépôt. La divergence de contenu et la
divergence de l'index doivent être couvertes en tant que conditions distinctes.

## TST-08 — Reprise

La validation de la reprise doit couvrir les frontières d'interruption pertinentes, notamment la préparation, la
persistance, la publication, le versionnement et le nettoyage.

Les scénarios doivent tenir compte des états initial, attendu, absent et divergent des destinations. Les données
persistées corrompues ou incomplètes ne doivent pas être transformées en corrections valides uniquement pour permettre
la reprise.

La reprise répétée doit être exercée lorsque cela est nécessaire pour établir l'idempotence. Les tests doivent établir
le traitement de transitions d'état réelles par Standardizer, et non inventer des comportements non pris en charge par
les dépendances.

## TST-09 — Jeux de données Rust

Les jeux de données des projets Rust doivent représenter des structures natives valides lorsque le scénario nécessite un
projet Cargo valide. Une structure volontairement invalide doit être pertinente pour le comportement examiné.

Les tests de compatibilité de versions historiques ne doivent pas exiger involontairement l'installation des chaînes
d'outils historiques correspondantes.

Les tests nécessitant l'exécution réelle d'un formateur doivent utiliser une chaîne d'outils volontairement disponible,
sauf lorsque leur objet est le traitement de l'indisponibilité. Aucune installation implicite ne doit compenser un
défaut sans rapport dans la conception du jeu de données.

## TST-10 — Portabilité

Un scénario fonctionnel multiplateforme doit rester testable sur les plateformes prises en charge. Les restrictions
doivent découler de capacités intrinsèques des plateformes, et non d'un détail évitable de l'implémentation du test.

Une réussite sur une plateforme ne doit pas être présentée comme une exécution validée sur une autre.

## TST-11 — Acceptation

Les modifications de tests doivent préserver ou améliorer délibérément la relation entre le scénario et son contrat
applicable. Les assertions ne doivent pas être affaiblies uniquement pour obtenir une exécution réussie.

Le nombre actuel de tests et les réussites antérieures ne remplacent pas un audit de la validité des scénarios. Un
défaut de test et un défaut du code de production doivent être distingués avant d'entreprendre un travail correctif.
