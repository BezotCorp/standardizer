# Standardizer

[English](README.md)

This file is a French translation of the English documentation. If it becomes outdated, refer to the English version.

Standardizer évalue et corrige la conformité technique des dépôts Git. Il applique les conventions de développement
communes, intègre les outils natifs des écosystèmes et coordonne des corrections récupérables avec les protections du
dépôt.

## Installation

```sh
cargo install standardizer --locked
```

Standardizer nécessite Git et les outils de formatage externes applicables aux fichiers traités.

Les versions précompilées sont disponibles sur la
[page des releases GitHub](https://github.com/BezotCorp/standardizer/releases) .

## Utilisation

```sh
standardizer check
standardizer fix
standardizer resume
```

- `check` évalue la conformité sans corriger le dépôt.
- `fix` protège les données locales de Standardizer, reprend le travail interrompu et applique les corrections
  applicables.
- `resume` reprend une correction interrompue.

**Après une interruption, exécuter `standardizer resume` avant de modifier de nouveau le dépôt.**

Ne pas modifier le dépôt pendant l'exécution de `fix` ou `resume` .

Standardizer doit préserver les protections applicables du dépôt. Une correction réussie ne signifie pas nécessairement
que le répertoire de travail est propre.

## Configuration

Standardizer distingue les conventions d'équipe partagées des préférences locales du développeur.

- `.standardizer/team.json` — Conventions partagées et politiques applicables.
- `.standardizer/dev.json` — Préférences locales de versionnement.

Les deux fichiers sont facultatifs. Les conventions Rust appartiennent exclusivement à la configuration d'équipe.

## Gestion des outils

```sh
standardizer tools
standardizer tools status
```

La gestion des outils prend en charge leur découverte contextuelle et les opérations explicites d'installation. Les
outils externes restent responsables de leurs propres transformations.

## Organisation du projet

- [`src/`](src/README.fr.md) — Implémentation de production.
- [`tests/`](tests/) — Tests d'intégration.
- [`scripts/`](scripts/) — Scripts de développement et de validation.
- [`documentation/`](documentation/README.md) — Documentation produit et documents historiques.

## Développement

Initialiser l'environnement de développement avec :

```sh
./scripts/local/bootstrap.sh
```

Les prérequis de développement, les tests d'intégration et la préparation du paquet sont décrits dans la
[référence d'implémentation](documentation/fr/implementation_reference.md) .

Les tests d'intégration utilisent le crate publié
[`standardizer-prepare-test-repository`](https://github.com/BezotCorp/standardizer-prepare-test-repository) .

## Documentation

- [English documentation](documentation/en/TOC.md)
- [Documentation française](documentation/fr/TOC.md)
- [Contrats fonctionnels](documentation/fr/contracts/README.md)
- [Architecture cible](documentation/fr/architecture/README.md)
- [Décisions ouvertes](documentation/fr/open_decisions.md)

Les contrats et l'architecture cible décrivent le produit souhaité. Ils n'affirment pas que chaque comportement
correspondant a déjà été implémenté ou vérifié.

## Licence

Distribué sous la licence Apache, version 2.0. Voir [LICENSE](LICENSE) .
